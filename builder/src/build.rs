//! Build every artifact in memory.

use std::collections::BTreeMap;
use std::path::Path;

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

    let icp = |registry: &str| -> Option<ir::Icp> {
        output
            .consts
            .icpreg
            .table
            .get(registry)
            .map(|text| ir::Icp {
                text: text.clone(),
                href: output.consts.icpreg.href.clone(),
            })
    };

    let mut jobs = Vec::new();
    let app_pages = [
        (
            "tool",
            ir::AppRuntime::Tool(output.tool.clone()),
            output.consts.noscript.tool.clone(),
        ),
        (
            "home",
            ir::AppRuntime::Home(output.home.clone()),
            output.consts.noscript.home.clone(),
        ),
    ];
    for (dir, runtime, noscript) in app_pages {
        for (suffix, record) in [("", icp(REGISTRY)), ("-noreg", None)] {
            jobs.push(ir::RenderJob::App {
                out: format!("{dir}/index{suffix}.html"),
                runtime: runtime.clone(),
                icp: record,
                css_href: "/assets/app.css".to_owned(),
                data_src: format!("/data/{dir}.json"),
                noscript: noscript.clone(),
            });
        }
    }
    jobs.push(ir::RenderJob::Plain {
        out: "plain.html".to_owned(),
        content: output.tool.content.clone(),
        page_data: output.plain.clone(),
        css: plain_css,
        roots: output.consts.roots.clone(),
    });
    for (suffix, record) in [("", icp(CLASSIC_REGISTRY)), ("-noreg", None)] {
        jobs.push(ir::RenderJob::Classic {
            out: format!("classic/index{suffix}.html"),
            page_data: output.classic.clone(),
            icp: record,
            css: classic_css.clone(),
            roots: output.consts.roots.clone(),
        });
    }

    let input = ir::RenderInput { jobs };
    let stdout = deno::render(
        &frontend.join("render.tsx"),
        &frontend,
        &serde_json::to_vec(&input).map_err(|error| error.to_string())?,
    )?;
    let rendered: BTreeMap<String, String> = serde_json::from_slice(&stdout)
        .map_err(|error| format!("cannot parse renderer output: {error}"))?;

    let tool_runtime = ir::AppRuntime::Tool(output.tool.clone());
    let home_runtime = ir::AppRuntime::Home(output.home.clone());

    let mut entries = vec![
        entry("assets/app.css", app_css.into_bytes()),
        entry("assets/app.js", app_js),
        entry(
            "data/tool.json",
            serde_json::to_vec(&tool_runtime).map_err(|error| error.to_string())?,
        ),
        entry(
            "data/home.json",
            serde_json::to_vec(&home_runtime).map_err(|error| error.to_string())?,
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
