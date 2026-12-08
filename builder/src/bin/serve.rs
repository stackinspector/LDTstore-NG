//! Preview server: watches the sources, rebuilds the tar in a child process
//! (`builder --stdout`) and serves the archive from memory.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::{Arc, RwLock};
use std::time::{Duration, SystemTime};

use ldtstore_builder::tar;

#[derive(argh::FromArgs)]
/// Watch the data/frontend sources, rebuild, and serve the tar in memory.
struct Args {
    /// data directory (default: <ldtstore-ng>/data)
    #[argh(option, short = 'd')]
    data: Option<PathBuf>,
    /// port (default: 8000)
    #[argh(option, long = "port", default = "8000")]
    port: u16,
}

type State = Arc<RwLock<Vec<tar::Entry>>>;

fn main() -> ExitCode {
    let args: Args = argh::from_env();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("builder sits inside ldtstore-ng")
        .to_path_buf();
    let data = args.data.unwrap_or_else(|| root.join("data"));

    match run(&root, &data, args.port) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(root: &Path, data: &Path, port: u16) -> Result<(), String> {
    let builder = builder_binary()?;
    let entries = rebuild(&builder, data)?;
    let state: State = Arc::new(RwLock::new(entries));

    watch(root, data, state.clone(), builder);

    let listener = TcpListener::bind(("127.0.0.1", port))
        .map_err(|error| format!("cannot bind 127.0.0.1:{port}: {error}"))?;
    eprintln!(
        "serving http://127.0.0.1:{port}/ (tar in memory, {} entries)",
        count(&state)
    );
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let state = state.clone();
        std::thread::spawn(move || {
            if let Err(error) = handle(stream, &state) {
                eprintln!("request failed: {error}");
            }
        });
    }
    Ok(())
}

fn watch(root: &Path, data: &Path, state: State, builder: PathBuf) {
    let watched = vec![
        data.to_path_buf(),
        root.join("frontend/src"),
        root.join("frontend/render.tsx"),
        root.join("frontend/deno.json"),
        root.join("build/types.ts"),
        root.join("static"),
    ];
    let data = data.to_path_buf();
    std::thread::spawn(move || {
        let mut last = fingerprint(&watched);
        loop {
            std::thread::sleep(Duration::from_millis(600));
            let now = fingerprint(&watched);
            if now == last {
                continue;
            }
            last = now;
            eprintln!("change detected, rebuilding");
            match rebuild(&builder, &data) {
                Ok(entries) => {
                    let count = entries.len();
                    *state.write().expect("state lock") = entries;
                    eprintln!("rebuilt: {count} entries");
                }
                Err(error) => eprintln!("rebuild failed: {error}"),
            }
        }
    });
}

fn builder_binary() -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("BUILDER") {
        return Ok(PathBuf::from(path));
    }
    let exe = std::env::current_exe().map_err(|error| format!("cannot find serve: {error}"))?;
    let dir = exe
        .parent()
        .ok_or_else(|| "serve has no parent directory".to_owned())?;
    let name = if cfg!(windows) {
        "builder.exe"
    } else {
        "builder"
    };
    let path = dir.join(name);
    if path.is_file() {
        Ok(path)
    } else {
        Err(format!(
            "builder binary not found next to serve ({}); run `cargo build --bins`",
            path.display()
        ))
    }
}

fn rebuild(builder: &Path, data: &Path) -> Result<Vec<tar::Entry>, String> {
    let output = Command::new(builder)
        .arg("build")
        .arg("--stdout")
        .arg("-d")
        .arg(data)
        .output()
        .map_err(|error| format!("cannot run {}: {error}", builder.display()))?;
    if !output.status.success() {
        return Err(format!(
            "builder failed:\n{}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    tar::read(&output.stdout)
}

fn count(state: &State) -> usize {
    state.read().expect("state lock").len()
}

// ---------------------------------------------------------------------------
// watching
// ---------------------------------------------------------------------------

fn fingerprint(paths: &[PathBuf]) -> String {
    let mut parts = Vec::new();
    for path in paths {
        visit(path, &mut parts);
    }
    parts.sort();
    parts.join("\n")
}

fn visit(path: &Path, out: &mut Vec<String>) {
    let Ok(metadata) = std::fs::metadata(path) else {
        return;
    };
    if metadata.is_dir() {
        let Ok(entries) = std::fs::read_dir(path) else {
            return;
        };
        let mut children: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .collect();
        children.sort();
        for child in children {
            visit(&child, out);
        }
    } else if metadata.is_file() {
        let modified = metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(SystemTime::UNIX_EPOCH).ok())
            .map(|duration| duration.as_nanos())
            .unwrap_or_default();
        out.push(format!(
            "{}:{}:{}",
            path.display(),
            metadata.len(),
            modified
        ));
    }
}

// ---------------------------------------------------------------------------
// http
// ---------------------------------------------------------------------------

fn handle(mut stream: TcpStream, state: &State) -> std::io::Result<()> {
    let mut buffer = [0u8; 8192];
    let read = stream.read(&mut buffer)?;
    let request = String::from_utf8_lossy(&buffer[..read]);
    let mut parts = request
        .lines()
        .next()
        .unwrap_or_default()
        .split_whitespace();
    let method = parts.next().unwrap_or_default();
    let target = parts.next().unwrap_or("/");
    let path = target.split(['?', '#']).next().unwrap_or("/");

    if method != "GET" && method != "HEAD" {
        return respond(
            &mut stream,
            method,
            405,
            "Method Not Allowed",
            "method not allowed",
        );
    }

    let entries = state.read().expect("state lock");
    let domains = domains(&entries);

    // `/domain` -> `/domain/` so relative URLs and the preview rewriting have a base.
    if path != "/" && !path.ends_with('/') {
        let key = path.trim_start_matches('/');
        let domain = key.split('/').next().unwrap_or_default();
        if domains.iter().any(|known| known == domain)
            && entries
                .iter()
                .any(|entry| entry.path == format!("{key}/index.html"))
        {
            drop(entries);
            write!(
                stream,
                "HTTP/1.1 301 Moved Permanently\r\nLocation: /{key}/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            )?;
            return Ok(());
        }
    }

    let (status, reason, content_type, body) = if path == "/" {
        (
            200,
            "OK",
            "text/html; charset=utf-8",
            index(&domains).into_bytes(),
        )
    } else {
        match lookup(&entries, path) {
            Some(entry) => {
                let content_type = content_type(&entry.path);
                let body = if entry.path.ends_with(".html") {
                    let domain = entry.path.split('/').next().unwrap_or_default();
                    rewrite_html(&entry.data, domain, &domains)
                } else {
                    entry.data.clone()
                };
                (200, "OK", content_type, body)
            }
            None => (
                404,
                "Not Found",
                "text/plain; charset=utf-8",
                b"not found".to_vec(),
            ),
        }
    };
    drop(entries);

    let head = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes())?;
    if method != "HEAD" {
        stream.write_all(&body)?;
    }
    Ok(())
}

fn respond(
    stream: &mut TcpStream,
    method: &str,
    status: u16,
    reason: &str,
    body: &str,
) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status} {reason}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    if method != "HEAD" {
        stream.write_all(body.as_bytes())?;
    }
    Ok(())
}

/// Top-level tar directories, i.e. the domains.
fn domains(entries: &[tar::Entry]) -> Vec<String> {
    let mut domains: Vec<String> = entries
        .iter()
        .filter_map(|entry| entry.path.split('/').next())
        .filter(|domain| !domain.is_empty())
        .map(str::to_owned)
        .collect();
    domains.sort();
    domains.dedup();
    domains
}

/// Preview rewriting: production links assume real hosts and absolute roots,
/// but the preview serves everything under `/<domain>/`.
fn rewrite_html(data: &[u8], domain: &str, domains: &[String]) -> Vec<u8> {
    let mut html = String::from_utf8_lossy(data).into_owned();
    // Root-relative first: cross-domain URLs are still protocol-relative at this
    // point, so they are not mistaken for site paths.
    for attr in ["href", "src", "data-src"] {
        html = prefix_root_relative(&html, attr, domain);
    }
    for other in domains {
        html = html.replace(&format!("//{other}/"), &format!("/{other}/"));
    }
    html.into_bytes()
}

/// Prefix `attr="/…"` with `/<domain>` unless it is protocol-relative (`//…`).
fn prefix_root_relative(html: &str, attr: &str, domain: &str) -> String {
    let needle = format!("{attr}=\"/");
    let replacement = format!("{attr}=\"/{domain}/");
    let mut out = String::with_capacity(html.len() + 64);
    let mut rest = html;
    while let Some(position) = rest.find(&needle) {
        out.push_str(&rest[..position]);
        let after = &rest[position + needle.len()..];
        // `data-src` contains `src=`; leave that one to its own attribute pass.
        let prefixed_attr = position > 0 && rest.as_bytes()[position - 1] == b'-';
        if prefixed_attr || after.starts_with('/') {
            out.push_str(&needle);
        } else {
            out.push_str(&replacement);
        }
        rest = after;
    }
    out.push_str(rest);
    out
}

fn lookup<'a>(entries: &'a [tar::Entry], path: &str) -> Option<&'a tar::Entry> {
    let key = path.trim_start_matches('/');
    let mut candidates = vec![key.to_owned()];
    if key.is_empty() || key.ends_with('/') {
        candidates.push(format!("{key}index.html"));
    } else {
        candidates.push(format!("{key}/index.html"));
    }
    candidates
        .iter()
        .find_map(|candidate| entries.iter().find(|entry| entry.path == *candidate))
}

fn index(domains: &[String]) -> String {
    let items = domains
        .iter()
        .map(|domain| format!("<li><a href=\"/{domain}/\">{domain}/</a></li>"))
        .collect::<String>();
    format!("<!DOCTYPE html><meta charset=\"utf-8\"><title>LDTstore build</title><ul>{items}</ul>")
}

fn content_type(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or_default() {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "png" => "image/png",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        _ => "application/octet-stream",
    }
}
