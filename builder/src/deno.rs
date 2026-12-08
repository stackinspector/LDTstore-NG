//! Deno subprocesses: bundling the island and running the SSR script.

use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn deno() -> OsString {
    std::env::var_os("DENO").unwrap_or_else(|| OsString::from("deno"))
}

/// `deno bundle` writes the bundle to stdout; captured here, never to disk.
pub fn bundle(entry: &Path, cwd: &Path) -> Result<Vec<u8>, String> {
    let entry = entry
        .to_str()
        .ok_or_else(|| "island entry path is not UTF-8".to_owned())?;
    run(
        &[
            OsStr::new("bundle"),
            OsStr::new("--platform"),
            OsStr::new("browser"),
            OsStr::new("--minify"),
            OsStr::new("--quiet"),
            OsStr::new(entry),
        ],
        cwd,
        None,
    )
}

/// Run the SSR script with the JSON payload on stdin and read the JSON result.
pub fn render(script: &Path, cwd: &Path, input: &[u8]) -> Result<Vec<u8>, String> {
    let script = script
        .to_str()
        .ok_or_else(|| "render script path is not UTF-8".to_owned())?;
    run(
        &[OsStr::new("run"), OsStr::new("--quiet"), OsStr::new(script)],
        cwd,
        Some(input),
    )
}

fn run(args: &[&OsStr], cwd: &Path, input: Option<&[u8]>) -> Result<Vec<u8>, String> {
    let mut child = Command::new(deno())
        .args(args)
        .current_dir(cwd)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("cannot run deno: {error}"))?;

    if let Some(input) = input {
        let mut stdin = child.stdin.take().expect("stdin is piped");
        stdin
            .write_all(input)
            .map_err(|error| format!("cannot write to deno stdin: {error}"))?;
    }

    let output = child
        .wait_with_output()
        .map_err(|error| format!("deno did not finish: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "deno {} failed ({}):\n{}",
            args.first()
                .map(|arg| arg.to_string_lossy())
                .unwrap_or_default(),
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(output.stdout)
}
