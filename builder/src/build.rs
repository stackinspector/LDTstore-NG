//! Build every artifact in memory.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{json, Value};

use ldtstore_data_processor::ir;
use ldtstore_data_processor::report::Problem;

use crate::deno;
use crate::tar;

/// The domain whose registration record is baked into the served pages. The
/// records themselves come from `data/public/consts.handlist`.
pub const REGISTRY: &str = "pc.wiki";

/// The classic page belongs to the legacy domain, so it carries that record.
pub const CLASSIC_REGISTRY: &str = "ldtstore.com.cn";

/// Build all artifacts; the entries are ready for [`crate::tar::write`].
pub fn build(root: &Path, data: &Path) -> Result<Vec<tar::Entry>, String> {
    let frontend = root.join("frontend");
    let output = ldtstore_data_processor::build(data).map_err(render_problems)?;

    let app_css = minify_css(&read(&frontend.join("src/styles/app.css"))?)?;
    let plain_css = minify_css(&read(&frontend.join("src/styles/plain.css"))?)?;
    let classic_css = minify_css(&read(&frontend.join("src/styles/classic.css"))?)?;

    let app_js = deno::bundle(&frontend.join("src/pages/island-app.tsx"), &frontend)?;

    let tool_page = json_value(&ir::AppRuntime::Tool(output.tool.clone()))?;
    let home_page = json_value(&ir::AppRuntime::Home(output.home.clone()))?;
    let content = json_value(&output.tool.content)?;
    let plain_page = json_value(&output.plain)?;
    let classic_page = json_value(&output.classic)?;

    let icp = |registry: &str| -> Option<Value> {
        output
            .consts
            .icpreg
            .table
            .get(registry)
            .map(|text| json!({ "text": text, "href": output.consts.icpreg.href }))
    };

    let mut jobs = Vec::new();
    let pages = [
        ("tool", &tool_page, &output.consts.noscript.tool),
        ("home", &home_page, &output.consts.noscript.home),
    ];
    for (dir, runtime, noscript) in pages {
        for (suffix, record) in [("", icp(REGISTRY)), ("-noreg", None)] {
            jobs.push(json!({
                "out": format!("{dir}/index{suffix}.html"),
                "page": "app",
                "runtime": runtime,
                "icp": record,
                "cssHref": "/assets/app.css",
                "dataSrc": format!("/data/{dir}.json"),
                "noscript": noscript,
            }));
        }
    }
    jobs.push(json!({
        "out": "plain.html",
        "page": "plain",
        "content": content,
        "pageData": plain_page,
        "css": plain_css,
        "roots": {
            "image": output.consts.image_root,
            "redirect": output.consts.redirect_root,
        },
    }));
    for (suffix, record) in [("", icp(CLASSIC_REGISTRY)), ("-noreg", None)] {
        jobs.push(json!({
            "out": format!("classic/index{suffix}.html"),
            "page": "classic",
            "pageData": classic_page,
            "icp": record,
            "css": classic_css,
            "roots": {
                "image": output.consts.image_root,
                "redirect": output.consts.redirect_root,
            },
        }));
    }

    let rendered: BTreeMap<String, String> = serde_json::from_slice(&deno::render(
        &frontend.join("render.tsx"),
        &frontend,
        &serde_json::to_vec(&json!({ "jobs": jobs })).map_err(|error| error.to_string())?,
    )?)
    .map_err(|error| format!("cannot parse renderer output: {error}"))?;

    let mut entries = vec![
        entry("assets/app.css", app_css.into_bytes()),
        entry("assets/app.js", app_js),
        entry(
            "data/tool.json",
            serde_json::to_vec(&tool_page).map_err(|error| error.to_string())?,
        ),
        entry(
            "data/home.json",
            serde_json::to_vec(&home_page).map_err(|error| error.to_string())?,
        ),
    ];
    for (path, html) in rendered {
        entries.push(entry(&path, html.into_bytes()));
    }
    Ok(entries)
}

fn entry(path: &str, data: Vec<u8>) -> tar::Entry {
    tar::Entry {
        path: path.to_owned(),
        data,
    }
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

fn json_value<T: serde::Serialize>(value: &T) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|error| error.to_string())
}

fn render_problems(problems: Vec<Problem>) -> String {
    problems
        .iter()
        .map(|problem| problem.to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

fn minify_css(css: &str) -> Result<String, String> {
    use lightningcss::stylesheet::{MinifyOptions, ParserOptions, PrinterOptions, StyleSheet};

    let mut sheet = StyleSheet::parse(css, ParserOptions::default())
        .map_err(|error| format!("css parse error: {error}"))?;
    sheet
        .minify(MinifyOptions::default())
        .map_err(|error| format!("css minify error: {error}"))?;
    let printed = sheet
        .to_css(PrinterOptions {
            minify: true,
            ..Default::default()
        })
        .map_err(|error| format!("css print error: {error}"))?;
    Ok(printed.code)
}
