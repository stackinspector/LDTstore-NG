//! Build the content IR from the authored handlist data.
//!
//! Input:  `ldtstore-ng/data/**/*.handlist`
//! Output: `ldtstore-ng/build/ir/{content,page.tool,page.home,page.classic}.json`
//!
//! The JSON is exactly what `frontend/src/types.ts` describes, so the frontend
//! build can be pointed here with `IR_DIR=../build/ir/`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use handlist::Value;
use serde_json::{Map, Value as Json};

mod pages;

use pages::{classic_page, content, home_page, plain_page, tool_page};

fn main() -> ExitCode {
    // defaults are anchored at the crate so the tool runs from any directory
    let base = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("processor sits inside ldtstore-ng");
    let mut data = base.join("data");
    let mut out = base.join("build/ir");
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-d" | "--data" => data = args.next().map(PathBuf::from).unwrap_or(data),
            "-o" | "--out" => out = args.next().map(PathBuf::from).unwrap_or(out),
            other => {
                eprintln!("unknown argument: {other}");
                eprintln!("usage: ldtstore-data-processor [-d data] [-o out]");
                return ExitCode::FAILURE;
            }
        }
    }

    match run(&data, &out) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(data: &Path, out: &Path) -> Result<(), String> {
    let tools = load(&data.join("tool/tools.handlist"))?;
    let tool_major = load(&data.join("tool/major.handlist"))?;
    let tool_category = load(&data.join("tool/category.handlist"))?;
    let tool_sides = load(&data.join("tool/sides.handlist"))?;
    let home_major = load(&data.join("home/major.handlist"))?;
    let home_sides = load(&data.join("home/sides.handlist"))?;
    let public_sides = load(&data.join("public/sides.handlist"))?;
    let classic = load(&data.join("legacy/classic.handlist"))?;
    let plain = load(&data.join("public/plain.handlist"))?;

    let content = content(&tools, &tool_category, &tool_sides, &public_sides)?;
    let page_tool = tool_page(&tool_major, &tool_category)?;
    let page_home = home_page(&home_major, &home_sides, &public_sides)?;
    let page_classic = classic_page(&classic)?;
    let page_plain = plain_page(&plain)?;

    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    for (name, value) in [
        ("content.json", &content),
        ("page.tool.json", &page_tool),
        ("page.home.json", &page_home),
        ("page.classic.json", &page_classic),
        ("page.plain.json", &page_plain),
    ] {
        let path = out.join(name);
        let text = format!(
            "{}\n",
            serde_json::to_string_pretty(value).map_err(|e| e.to_string())?
        );
        std::fs::write(&path, &text).map_err(|e| format!("{}: {e}", path.display()))?;
        println!("  {name:<18} {}", human(text.len()));
    }
    Ok(())
}

fn load(path: &Path) -> Result<Value, String> {
    let source = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    handlist::parse(&source).map_err(|e| format!("{}: {e}", path.display()))
}

fn human(bytes: usize) -> String {
    format!("{:.1} KiB", bytes as f64 / 1024.0)
}

// ---------------------------------------------------------------------------
// small helpers shared by the page builders
// ---------------------------------------------------------------------------

/// `map["key"]`
pub(crate) fn get<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    value.as_map()?.get(key)
}

/// key lookup that maps `null` to `None`
pub(crate) fn get_live<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    get(value, key).filter(|v| !v.is_null())
}

pub(crate) fn as_str<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    get_live(value, key)?.as_str()
}

/// strings or integers rendered as text (handlist has no implicit stringification)
pub(crate) fn text_of(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.clone()),
        Value::Int(i) => Some(i.to_string()),
        _ => None,
    }
}

pub(crate) fn seq<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    get_live(value, key).and_then(Value::as_seq).unwrap_or(&[])
}

pub(crate) fn entries<'a>(value: &'a Value, key: &str) -> Vec<(&'a str, &'a Value)> {
    match get_live(value, key).and_then(Value::as_map) {
        Some(map) => map.iter().map(|(k, v)| (k.as_str(), v)).collect(),
        None => Vec::new(),
    }
}

pub(crate) fn strings(value: &Value, key: &str) -> Vec<String> {
    seq(value, key).iter().filter_map(text_of).collect()
}

pub(crate) fn s(value: &str) -> Json {
    Json::String(value.to_string())
}

pub(crate) fn a(values: Vec<Json>) -> Json {
    Json::Array(values)
}

pub(crate) fn o(pairs: Vec<(&str, Json)>) -> Json {
    let mut map = Map::new();
    for (key, value) in pairs {
        map.insert(key.to_string(), value);
    }
    Json::Object(map)
}

pub(crate) fn icon_url(name: &str) -> String {
    format!("//s0.ldt.pc.wiki/image/icon/{name}.webp")
}

pub(crate) fn tool_icon_url(name: &str) -> String {
    format!("//s0.ldt.pc.wiki/image/icon-tool/{name}.webp")
}

pub(crate) const R: &str = "//r.ldt.pc.wiki/r/";
pub(crate) const R2: &str = "//r.ldt.pc.wiki/r2/";
pub(crate) const MIRROR: &str = "//r.ldt.pc.wiki/mirror/";

/// `{action}/{name}/` for the router-style routes.
pub(crate) fn route_url(action: &str, name: &str) -> String {
    match action {
        "r" => format!("{R}{name}/"),
        "r2" => format!("{R2}{name}/"),
        "mirror" => format!("{MIRROR}{name}/"),
        other => panic!("unknown tile action: {other}"),
    }
}
