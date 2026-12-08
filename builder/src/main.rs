//! Build the static site into a deterministic tar, entirely in memory.
//!
//! The processor runs as a library, CSS goes through lightningcss, the island
//! is bundled by `deno bundle` and the pages are rendered by the SSR script.
//! Only the finished tar is written out.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ldtstore_builder::{build, git, tar};

#[derive(argh::FromArgs)]
/// Build LDTstore pages into a deterministic tar.
struct Args {
    #[argh(subcommand)]
    command: Option<Command>,
}

#[derive(argh::FromArgs)]
#[argh(subcommand)]
enum Command {
    Build(BuildArgs),
}

#[derive(argh::FromArgs, Default)]
#[argh(subcommand, name = "build")]
/// Build the tar (the default when no subcommand is given).
struct BuildArgs {
    /// data directory (default: <ldtstore-ng>/data)
    #[argh(option, short = 'd')]
    data: Option<PathBuf>,
    /// output tar (default: <ldtstore-ng>/build/dist.tar)
    #[argh(option, short = 'o')]
    out: Option<PathBuf>,
    /// write the tar to stdout (used by the serve binary)
    #[argh(switch)]
    stdout: bool,
}

fn main() -> ExitCode {
    let args: Args = argh::from_env();
    let args = match args.command {
        Some(Command::Build(args)) => args,
        None => BuildArgs::default(),
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("builder sits inside ldtstore-ng")
        .to_path_buf();
    let data = args.data.clone().unwrap_or_else(|| root.join("data"));

    match run(&root, &data, &args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(root: &Path, data: &Path, args: &BuildArgs) -> Result<(), String> {
    let mut entries = build::build(root, data)?;
    let mtime = git::mtime(root);
    let archive = tar::write(&mut entries, mtime)?;

    if args.stdout {
        std::io::stdout()
            .write_all(&archive)
            .map_err(|error| format!("cannot write the tar: {error}"))?;
        eprintln!(
            "built {} entries, {:.1} KiB",
            entries.len(),
            archive.len() as f64 / 1024.0
        );
        return Ok(());
    }

    let out = args
        .out
        .clone()
        .unwrap_or_else(|| root.join("build/dist.tar"));
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("{}: {error}", parent.display()))?;
    }
    std::fs::write(&out, &archive).map_err(|error| format!("{}: {error}", out.display()))?;
    println!(
        "{}: {} entries, {:.1} KiB, mtime {mtime}",
        out.display(),
        entries.len(),
        archive.len() as f64 / 1024.0
    );
    for entry in &entries {
        println!(
            "  {:<22} {:>7.1} KiB",
            entry.path,
            entry.data.len() as f64 / 1024.0
        );
    }
    Ok(())
}
