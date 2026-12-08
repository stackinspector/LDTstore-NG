//! Build the tar in memory, following `data/public/build.handlist`.
//!
//! Every domain becomes a top-level directory: its pages (rendered by the SSR
//! script), its `static/` copies, its code bundles and the runtime data the app
//! pages fetch.

use std::collections::BTreeMap;
use std::path::Path;

use ldtstore_data_processor::ir;
use ldtstore_data_processor::model::{CodeKind, DataKind, PageKind};
use ldtstore_data_processor::report::Problem;

use crate::deno;
use crate::tar;

/// Build all artifacts; the entries are ready for [`crate::tar::write`].
pub fn build(root: &Path, data: &Path) -> Result<Vec<tar::Entry>, String> {
    let frontend = root.join("frontend");
    let output = ldtstore_data_processor::build(data).map_err(render_problems)?;

    let app_css = minify_css(&read(&frontend.join("src/styles/app.css"))?)?;
    let plain_css = minify_css(&read(&frontend.join("src/styles/plain.css"))?)?;
    let classic_css = minify_css(&read(&frontend.join("src/styles/classic.css"))?)?;

    let app_js = deno::bundle(&frontend.join("src/pages/island-app.tsx"), &frontend)?;

    // Where the app bundle lives (`s0.ldt.pc.wiki` in the authored manifest).
    let (code_domain, code_stem) = app_code_provider(&output.manifest)?;
    let css_href = format!("//{code_domain}/{code_stem}.css");
    let js_src = format!("//{code_domain}/{code_stem}.js");

    let (data_domain, data_stem) = app_data_provider(&output.manifest)?;

    let tool_data = encode(&ir::AppRuntime::Tool(output.tool.clone()))?;
    let home_data = encode(&ir::AppRuntime::Home(output.home.clone()))?;

    let mut entries = Vec::new();
    let mut jobs = Vec::new();

    for (domain, config) in &output.manifest {
        for (stem, code) in &config.code {
            match code {
                CodeKind::App => {
                    entries.push(entry(
                        &format!("{domain}/{stem}.css"),
                        app_css.clone().into_bytes(),
                    ));
                    entries.push(entry(&format!("{domain}/{stem}.js"), app_js.clone()));
                }
            }
        }

        for (stem, data) in &config.data {
            match data {
                DataKind::App => {
                    entries.push(entry(
                        &format!("{domain}/{stem}/home.json"),
                        home_data.clone(),
                    ));
                    entries.push(entry(
                        &format!("{domain}/{stem}/tool.json"),
                        tool_data.clone(),
                    ));
                }
            }
        }

        for name in &config.static_files {
            let source = root.join("static").join(name);
            let bytes =
                std::fs::read(&source).map_err(|error| format!("{}: {error}", source.display()))?;
            entries.push(entry(&format!("{domain}/{name}"), bytes));
        }

        let icp = icp_for(domain, &output.consts);

        for (path, page) in &config.page {
            let out = format!("{domain}/{path}");
            match page {
                PageKind::Home => jobs.push(ir::RenderJob::App {
                    out,
                    runtime: ir::AppRuntime::Home(output.home.clone()),
                    icp: icp.clone(),
                    css_href: css_href.clone(),
                    js_src: js_src.clone(),
                    data_src: format!("//{data_domain}/{data_stem}/home.json"),
                    noscript: output.consts.noscript.home.clone(),
                }),
                PageKind::Tool => jobs.push(ir::RenderJob::App {
                    out,
                    runtime: ir::AppRuntime::Tool(output.tool.clone()),
                    icp: icp.clone(),
                    css_href: css_href.clone(),
                    js_src: js_src.clone(),
                    data_src: format!("//{data_domain}/{data_stem}/tool.json"),
                    noscript: output.consts.noscript.tool.clone(),
                }),
                PageKind::ToolPlain => jobs.push(ir::RenderJob::Plain {
                    out,
                    content: output.tool.content.clone(),
                    page_data: output.plain.clone(),
                    css: plain_css.clone(),
                    roots: output.consts.roots.clone(),
                }),
                PageKind::Classic => jobs.push(ir::RenderJob::Classic {
                    out,
                    page_data: output.classic.clone(),
                    icp: icp.clone(),
                    css: classic_css.clone(),
                    roots: output.consts.roots.clone(),
                }),
            }
        }
    }

    let input = ir::RenderInput { jobs };
    let stdout = deno::render(
        &frontend.join("render.tsx"),
        &frontend,
        &serde_json::to_vec(&input).map_err(|error| error.to_string())?,
    )?;
    let rendered: BTreeMap<String, String> = serde_json::from_slice(&stdout)
        .map_err(|error| format!("cannot parse renderer output: {error}"))?;
    for (path, html) in rendered {
        entries.push(entry(&path, html.into_bytes()));
    }
    Ok(entries)
}

/// Find the one domain that provides the `app` code bundle.
fn app_code_provider(
    manifest: &ldtstore_data_processor::model::BuildManifest,
) -> Result<(&str, &str), String> {
    let mut found: Vec<(&str, &str)> = Vec::new();
    for (domain, config) in manifest {
        for (stem, code) in &config.code {
            if *code == CodeKind::App {
                found.push((domain.as_str(), stem.as_str()));
            }
        }
    }
    match found.as_slice() {
        [(domain, stem)] => Ok((domain, stem)),
        [] => Err("no domain provides `code: app`".to_owned()),
        _ => Err(format!(
            "`code: app` is provided by more than one domain: {}",
            found
                .iter()
                .map(|(domain, _)| *domain)
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// Find the one domain that provides the `app` data payloads.
fn app_data_provider(
    manifest: &ldtstore_data_processor::model::BuildManifest,
) -> Result<(&str, &str), String> {
    let mut found: Vec<(&str, &str)> = Vec::new();
    for (domain, config) in manifest {
        for (stem, data) in &config.data {
            if *data == DataKind::App {
                found.push((domain.as_str(), stem.as_str()));
            }
        }
    }
    match found.as_slice() {
        [(domain, stem)] => Ok((domain, stem)),
        [] => Err("no domain provides `data: app`".to_owned()),
        _ => Err(format!(
            "`data: app` is provided by more than one domain: {}",
            found
                .iter()
                .map(|(domain, _)| *domain)
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// Legacy ICP matching: the first table key that suffixes the hostname wins.
fn icp_for(domain: &str, consts: &ir::BuildConsts) -> Option<ir::Icp> {
    consts
        .icpreg
        .table
        .iter()
        .find(|(key, _)| domain.ends_with(key.as_str()))
        .map(|(_, text)| ir::Icp {
            text: text.clone(),
            href: consts.icpreg.href.clone(),
        })
}

fn entry(path: &str, data: Vec<u8>) -> tar::Entry {
    tar::Entry {
        path: path.to_owned(),
        data,
    }
}

fn encode<T: serde::Serialize>(value: &T) -> Result<Vec<u8>, String> {
    serde_json::to_vec(value).map_err(|error| error.to_string())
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
