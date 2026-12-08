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

    let (status, content_type, body) = if method != "GET" && method != "HEAD" {
        (
            405,
            "text/plain; charset=utf-8",
            b"method not allowed".to_vec(),
        )
    } else {
        let entries = state.read().expect("state lock");
        if path == "/" {
            (
                200,
                "text/html; charset=utf-8",
                index(&entries).into_bytes(),
            )
        } else {
            match lookup(&entries, path) {
                Some(entry) => (200, content_type(&entry.path), entry.data.clone()),
                None => (404, "text/plain; charset=utf-8", b"not found".to_vec()),
            }
        }
    };

    let reason = match status {
        200 => "OK",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "",
    };
    write!(
        stream,
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    if method != "HEAD" {
        stream.write_all(&body)?;
    }
    Ok(())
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

fn index(entries: &[tar::Entry]) -> String {
    let mut paths: Vec<&str> = entries
        .iter()
        .map(|entry| entry.path.as_str())
        .filter(|path| path.ends_with(".html"))
        .collect();
    paths.sort();
    let items = paths
        .iter()
        .map(|path| format!("<li><a href=\"/{path}\">{path}</a></li>"))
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
