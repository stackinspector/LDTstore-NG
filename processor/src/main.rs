//! Build the content IR from the authored handlist data.
//!
//! Input:  `ldtstore-ng/data/**/*.handlist`
//! Output: `ldtstore-ng/build/ir/{content,page.tool,page.home,page.classic,page.plain}.json`
//!
//! Both directions are typed: the handlist files deserialize into [`model`],
//! the JSON is serialized from [`ir`].
//!
//! Commands:
//! - `build` (default): write `build/ir/*.json`
//! - `check`: validate every handlist file against the schema derived from
//!   [`model`] (via the handlist crate's schema support — no schema files stored)
//! - `schema <dir>`: write the schemas, but only to an explicit directory
//!
//! `cargo test` exports `build/types.ts` from [`ir`] (see `.cargo/config.toml`).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

mod consts;
mod ir;
mod model;
mod pages;
mod public;

use pages::{classic_page, content, home_page, plain_page, tool_page};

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
/// Write build/ir/*.json (the default when no subcommand is given).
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
/// Validate every handlist file against the schema derived from the model.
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
            run(&data, &out)
        }
        Command::Check(args) => {
            let data = args.data.unwrap_or_else(|| base.join("data"));
            check(&data)
        }
        Command::Schema(args) => write_schemas(&args.dir),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(data: &Path, out: &Path) -> Result<(), String> {
    let tools: Vec<model::ToolGroup> = load(&data.join("tool/tools.handlist"))?;
    let tool_major: Vec<model::TileGroup> = load(&data.join("tool/major.handlist"))?;
    let tool_category: model::Category = load(&data.join("tool/category.handlist"))?;
    let tool_sides: Vec<model::Side> = load(&data.join("tool/sides.handlist"))?;
    let home_major: Vec<model::TileGroup> = load(&data.join("home/major.handlist"))?;
    let home_sides: Vec<model::Side> = load(&data.join("home/sides.handlist"))?;
    let public_sides: Vec<model::Side> = load(&data.join("public/sides.handlist"))?;
    let classic: Vec<model::ClassicNode> = load(&data.join("legacy/classic.handlist"))?;
    let plain: model::PlainPage = load(&data.join("pages/tool-plain.handlist"))?;
    let consts: model::Consts = load(&data.join("public/consts.handlist"))?;
    let shared_footer: Vec<model::FooterItem> = load(&data.join("public/footer.handlist"))?;
    let tool_config: model::PageConfig = load(&data.join("pages/tool.handlist"))?;
    let home_config: model::PageConfig = load(&data.join("pages/home.handlist"))?;

    consts::init(consts);
    let content = content(&tools, &tool_category, &tool_sides, &public_sides)?;
    let page_tool = ir::Page::Tool(tool_page(
        &tool_major,
        &tool_category,
        &tool_config,
        &shared_footer,
    )?);
    let page_home = ir::Page::Home(home_page(
        &home_major,
        &home_sides,
        &public_sides,
        &home_config,
        &shared_footer,
    )?);
    let page_classic = ir::Page::Classic(classic_page(&classic)?);
    let page_plain = ir::Page::Plain(plain_page(&plain)?);

    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    for (name, value) in [
        ("content.json", to_json(&content)?),
        ("page.tool.json", to_json(&page_tool)?),
        ("page.home.json", to_json(&page_home)?),
        ("page.classic.json", to_json(&page_classic)?),
        ("page.plain.json", to_json(&page_plain)?),
    ] {
        let path = out.join(name);
        std::fs::write(&path, &value).map_err(|e| format!("{}: {e}", path.display()))?;
        println!("  {name:<18} {:.1} KiB", value.len() as f64 / 1024.0);
    }
    Ok(())
}

fn to_json<T: serde::Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_string_pretty(value).map_err(|e| e.to_string())
}

fn load<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let source = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    handlist::from_str(&source).map_err(|e| format!("{}: {e}", path.display()))
}

/// Validate every handlist file against the schema derived from `model`.
fn check(data: &Path) -> Result<(), String> {
    let mut files = 0;
    let mut errors = 0;

    let checks: Vec<(&str, Vec<PathBuf>)> = vec![
        ("tools", vec![data.join("tool/tools.handlist")]),
        (
            "tiles",
            vec![
                data.join("tool/major.handlist"),
                data.join("home/major.handlist"),
            ],
        ),
        ("category", vec![data.join("tool/category.handlist")]),
        (
            "sides",
            vec![
                data.join("tool/sides.handlist"),
                data.join("home/sides.handlist"),
                data.join("public/sides.handlist"),
            ],
        ),
        ("classic", vec![data.join("legacy/classic.handlist")]),
        ("plain", vec![data.join("pages/tool-plain.handlist")]),
        ("consts", vec![data.join("public/consts.handlist")]),
        ("footer", vec![data.join("public/footer.handlist")]),
        (
            "pages",
            vec![
                data.join("pages/tool.handlist"),
                data.join("pages/home.handlist"),
            ],
        ),
    ];

    // one validator per file kind, sharing the schema-building code with `schema`
    fn validate_group<T: schemars::JsonSchema>(
        paths: &[PathBuf],
        files: &mut usize,
        errors: &mut usize,
    ) -> Result<(), String> {
        let schema = schema_text::<T>()?;
        for path in paths {
            *files += 1;
            let source =
                std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
            let report = handlist::validate_json_schema(&source, &schema)
                .map_err(|e| format!("{}: {e}", path.display()))?;
            for error in report.errors() {
                *errors += 1;
                eprintln!(
                    "{}:{}: {}",
                    path.display(),
                    error.instance_path(),
                    error.message()
                );
            }
        }
        Ok(())
    }

    for (kind, paths) in checks {
        match kind {
            "tools" => validate_group::<Vec<model::ToolGroup>>(&paths, &mut files, &mut errors)?,
            "tiles" => validate_group::<Vec<model::TileGroup>>(&paths, &mut files, &mut errors)?,
            "category" => validate_group::<model::Category>(&paths, &mut files, &mut errors)?,
            "sides" => validate_group::<Vec<model::Side>>(&paths, &mut files, &mut errors)?,
            "classic" => {
                validate_group::<Vec<model::ClassicNode>>(&paths, &mut files, &mut errors)?
            }
            "plain" => validate_group::<model::PlainPage>(&paths, &mut files, &mut errors)?,
            "consts" => validate_group::<model::Consts>(&paths, &mut files, &mut errors)?,
            "footer" => validate_group::<Vec<model::FooterItem>>(&paths, &mut files, &mut errors)?,
            "pages" => validate_group::<model::PageConfig>(&paths, &mut files, &mut errors)?,
            _ => unreachable!(),
        }
    }

    if errors > 0 {
        return Err(format!("{files} file(s), {errors} error(s)"));
    }
    println!("checked {files} file(s), valid against schema");
    Ok(())
}

fn schema_text<T: schemars::JsonSchema>() -> Result<String, String> {
    serde_json::to_string(&schemars::schema_for!(T)).map_err(|e| e.to_string())
}

/// Write the JSON Schema of every input file, derived from `model`.
fn write_schemas(dir: &Path) -> Result<(), String> {
    use schemars::schema_for;

    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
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
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
        println!("  {name}");
    }
    Ok(())
}
