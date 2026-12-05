//! Build the content IR from the authored handlist data.
//!
//! Input:  `ldtstore-ng/data/**/*.handlist`
//! Output: `ldtstore-ng/build/ir/{content,page.tool,page.home,page.classic,page.plain}.json`
//!
//! Both directions are typed: the handlist files deserialize into [`model`],
//! the JSON is serialized from [`ir`]. `--schema` prints the JSON Schema derived
//! from [`model`], and `cargo test` exports `frontend/src/types.ts` from [`ir`].

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use handlist::Value;

mod ir;
mod model;
mod pages;
mod public;

use pages::{classic_page, content, home_page, plain_page, tool_page};

fn main() -> ExitCode {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("processor sits inside ldtstore-ng");
    let mut data = base.join("data");
    let mut out = base.join("build/ir");
    let mut schema: Option<PathBuf> = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-d" | "--data" => data = args.next().map(PathBuf::from).unwrap_or(data),
            "-o" | "--out" => out = args.next().map(PathBuf::from).unwrap_or(out),
            "-s" | "--schema" => {
                schema = Some(
                    args.next()
                        .map(PathBuf::from)
                        .unwrap_or_else(|| base.join("data/schema")),
                )
            }
            other => {
                eprintln!("unknown argument: {other}");
                eprintln!("usage: ldtstore-data-processor [-d data] [-o out] [-s schema-dir]");
                return ExitCode::FAILURE;
            }
        }
    }

    let result = match schema {
        Some(dir) => write_schemas(&dir),
        None => run(&data, &out),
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
    let plain: model::PlainPage = load(&data.join("public/plain.handlist"))?;

    let content = content(&tools, &tool_category, &tool_sides, &public_sides)?;
    let page_tool = tool_page(&tool_major, &tool_category)?;
    let page_home = home_page(&home_major, &home_sides, &public_sides)?;
    let page_classic = classic_page(&classic)?;
    let page_plain = plain_page(&plain)?;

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
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    Ok(text + "\n")
}

fn load<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let source = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    handlist::from_str(&source).map_err(|e| format!("{}: {e}", path.display()))
}

/// Write the JSON Schema of every input file, derived from `model`.
fn write_schemas(dir: &Path) -> Result<(), String> {
    use schemars::schema_for;

    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let schemas: [(&str, String); 6] = [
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
    ];
    for (name, text) in schemas {
        let path = dir.join(name);
        std::fs::write(&path, text + "\n").map_err(|e| format!("{}: {e}", path.display()))?;
        println!("  {name}");
    }
    Ok(())
}

#[allow(dead_code)]
fn unused(_: Value) {}
