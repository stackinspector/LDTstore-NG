//! Command line front end for the data processor library.
//!
//! Commands:
//! - `build` (default): validate everything, then write `build/ir/*.json`
//! - `check`: schema + cross-file reference checks, no output
//! - `schema <dir>`: write the schemas, but only to an explicit directory
//!
//! `cargo test` exports `build/types.ts` from `ir` (see `.cargo/config.toml`).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ldtstore_data_processor::{self as processor, ir, model, report::Problem};

/// Build the content IR from the authored handlist data.
#[derive(argh::FromArgs)]
struct Args {
    #[argh(subcommand)]
    command: Option<Command>,
}

#[derive(argh::FromArgs)]
#[argh(subcommand)]
enum Command {
    Build(BuildArgs),
    Check(CheckArgs),
    Schema(SchemaArgs),
}

#[derive(argh::FromArgs, Default)]
#[argh(subcommand, name = "build")]
/// Validate the data and write build/ir/*.json (the default when no subcommand
/// is given).
struct BuildArgs {
    /// data directory (default: ldtstore-ng/data)
    #[argh(option, short = 'd')]
    data: Option<PathBuf>,
    /// output directory (default: ldtstore-ng/build/ir)
    #[argh(option, short = 'o')]
    out: Option<PathBuf>,
}

#[derive(argh::FromArgs, Default)]
#[argh(subcommand, name = "check")]
/// Validate the data: schema per file, then cross-file references.
struct CheckArgs {
    /// data directory (default: ldtstore-ng/data)
    #[argh(option, short = 'd')]
    data: Option<PathBuf>,
}

#[derive(argh::FromArgs)]
#[argh(subcommand, name = "schema")]
/// Write the JSON Schema of every input file; the output directory is required.
struct SchemaArgs {
    /// destination directory (mandatory: schemas are not stored in the repo)
    #[argh(positional)]
    dir: PathBuf,
}

fn main() -> ExitCode {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("processor sits inside ldtstore-ng");
    let args: Args = argh::from_env();

    // no subcommand means "build", which keeps `cargo run --release` working
    let result = match args.command.unwrap_or(Command::Build(BuildArgs::default())) {
        Command::Build(args) => {
            let data = args.data.unwrap_or_else(|| base.join("data"));
            let out = args.out.unwrap_or_else(|| base.join("build/ir"));
            build(&data, &out)
        }
        Command::Check(args) => {
            let data = args.data.unwrap_or_else(|| base.join("data"));
            processor::check(&data).map(|()| {
                println!(
                    "checked {} file(s), valid against schema and references",
                    processor::FILE_COUNT
                )
            })
        }
        Command::Schema(args) => write_schemas(&args.dir),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(problems) => {
            for problem in &problems {
                eprintln!("{problem}");
            }
            match problems.len() {
                1 => eprintln!("error: 1 problem"),
                n => eprintln!("error: {n} problems"),
            }
            ExitCode::FAILURE
        }
    }
}

fn build(data: &Path, out: &Path) -> Result<(), Vec<Problem>> {
    let output = processor::build(data)?;
    let entries = [
        ("content.json", to_json(&output.tool.content)?),
        (
            "page.tool.json",
            to_json(&ir::Page::Tool(output.tool.page.clone()))?,
        ),
        (
            "page.home.json",
            to_json(&ir::Page::Home(output.home.clone()))?,
        ),
        (
            "page.classic.json",
            to_json(&ir::Page::Classic(output.classic.clone()))?,
        ),
        (
            "page.plain.json",
            to_json(&ir::Page::Plain(output.plain.clone()))?,
        ),
        ("consts.json", to_json(&output.consts)?),
    ];

    std::fs::create_dir_all(out).map_err(|e| vec![Problem::new(out, e.to_string())])?;
    for (name, value) in entries {
        let path = out.join(name);
        std::fs::write(&path, &value).map_err(|e| vec![Problem::new(&path, e.to_string())])?;
        println!("  {name:<18} {:.1} KiB", value.len() as f64 / 1024.0);
    }
    Ok(())
}

fn to_json<T: serde::Serialize>(value: &T) -> Result<String, Vec<Problem>> {
    serde_json::to_string_pretty(value)
        .map_err(|error| vec![Problem::new(Path::new("serialize"), error.to_string())])
}

// ---------------------------------------------------------------------------
// schemas
// ---------------------------------------------------------------------------

/// Write the JSON Schema of every input file, derived from `model`.
fn write_schemas(dir: &Path) -> Result<(), Vec<Problem>> {
    use schemars::schema_for;

    std::fs::create_dir_all(dir).map_err(|e| vec![Problem::new(dir, e.to_string())])?;
    let schemas: [(&str, String); 9] = [
        (
            "tools.schema.json",
            serde_json::to_string_pretty(&schema_for!(Vec<model::ToolGroup>)).unwrap(),
        ),
        (
            "tiles.schema.json",
            serde_json::to_string_pretty(&schema_for!(Vec<model::TileGroup>)).unwrap(),
        ),
        (
            "category.schema.json",
            serde_json::to_string_pretty(&schema_for!(model::Category)).unwrap(),
        ),
        (
            "sides.schema.json",
            serde_json::to_string_pretty(&schema_for!(Vec<model::Side>)).unwrap(),
        ),
        (
            "classic.schema.json",
            serde_json::to_string_pretty(&schema_for!(Vec<model::ClassicNode>)).unwrap(),
        ),
        (
            "plain.schema.json",
            serde_json::to_string_pretty(&schema_for!(model::PlainPage)).unwrap(),
        ),
        (
            "consts.schema.json",
            serde_json::to_string_pretty(&schema_for!(model::Consts)).unwrap(),
        ),
        (
            "footer.schema.json",
            serde_json::to_string_pretty(&schema_for!(Vec<model::FooterItem>)).unwrap(),
        ),
        (
            "pages.schema.json",
            serde_json::to_string_pretty(&schema_for!(model::PageConfig)).unwrap(),
        ),
    ];
    for (name, text) in schemas {
        let path = dir.join(name);
        std::fs::write(&path, text).map_err(|e| vec![Problem::new(&path, e.to_string())])?;
        println!("  {name}");
    }
    Ok(())
}
