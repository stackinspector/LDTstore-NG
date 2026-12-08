//! Load, validate and turn the handlist data into the IR, in memory.

use std::path::Path;

use schemars::JsonSchema;

use crate::ir;
use crate::model;
use crate::pages::{classic_page, content, home_page, plain_page, tool_page};
use crate::report::{Problem, Source};
use crate::validate;

pub const FILE_COUNT: usize = 14;

/// The IR produced from one data directory.
pub struct Output {
    /// Shared content plus the LDTools page.
    pub tool: ir::ToolRuntime,
    pub home: ir::PageHome,
    pub classic: ir::PageClassic,
    pub plain: ir::PagePlain,
    /// Build-time values (registration records, `<noscript>` texts, roots).
    pub consts: ir::BuildConsts,
    /// The tar layout (`public/build.handlist`).
    pub manifest: model::BuildManifest,
}

// ---------------------------------------------------------------------------
// loading
// ---------------------------------------------------------------------------

macro_rules! data_files {
    ($($field:ident: $rel:literal),* $(,)?) => {
        struct Files {
            $($field: Source,)*
        }

        impl Files {
            fn load(data: &Path) -> Result<Self, Vec<Problem>> {
                let mut problems = Vec::new();
                $(
                    let $field = match Source::load(&data.join($rel)) {
                        Ok(source) => Some(source),
                        Err(problem) => {
                            problems.push(problem);
                            None
                        }
                    };
                )*
                if problems.is_empty() {
                    Ok(Self { $($field: $field.expect("loaded"),)* })
                } else {
                    Err(problems)
                }
            }
        }
    };
}

data_files! {
    tools: "tool/tools.handlist",
    tool_board: "tool/major.handlist",
    tool_category: "tool/category.handlist",
    tool_sides: "tool/sides.handlist",
    home_board: "home/major.handlist",
    home_sides: "home/sides.handlist",
    public_sides: "public/sides.handlist",
    classic: "legacy/classic.handlist",
    plain: "pages/tool-plain.handlist",
    consts: "public/consts.handlist",
    shared_footer: "public/footer.handlist",
    tool_config: "pages/tool.handlist",
    home_config: "pages/home.handlist",
    manifest: "public/build.handlist",
}

struct Dataset {
    tools: Vec<model::ToolGroup>,
    tool_board: Vec<model::TileGroup>,
    tool_category: model::Category,
    tool_sides: Vec<model::Side>,
    home_board: Vec<model::TileGroup>,
    home_sides: Vec<model::Side>,
    public_sides: Vec<model::Side>,
    classic: Vec<model::ClassicNode>,
    plain: model::PlainPage,
    consts: model::Consts,
    shared_footer: Vec<model::FooterItem>,
    tool_config: model::PageConfig,
    home_config: model::PageConfig,
    manifest: model::BuildManifest,
}

fn load_dataset(data: &Path) -> Result<Dataset, Vec<Problem>> {
    let files = Files::load(data)?;

    let mut problems = Vec::new();
    problems.extend(schema_problems::<Vec<model::ToolGroup>>(&files.tools));
    problems.extend(schema_problems::<Vec<model::TileGroup>>(&files.tool_board));
    problems.extend(schema_problems::<model::Category>(&files.tool_category));
    problems.extend(schema_problems::<Vec<model::Side>>(&files.tool_sides));
    problems.extend(schema_problems::<Vec<model::TileGroup>>(&files.home_board));
    problems.extend(schema_problems::<Vec<model::Side>>(&files.home_sides));
    problems.extend(schema_problems::<Vec<model::Side>>(&files.public_sides));
    problems.extend(schema_problems::<Vec<model::ClassicNode>>(&files.classic));
    problems.extend(schema_problems::<model::PlainPage>(&files.plain));
    problems.extend(schema_problems::<model::Consts>(&files.consts));
    problems.extend(schema_problems::<Vec<model::FooterItem>>(
        &files.shared_footer,
    ));
    problems.extend(schema_problems::<model::PageConfig>(&files.tool_config));
    problems.extend(schema_problems::<model::PageConfig>(&files.home_config));
    problems.extend(schema_problems::<model::BuildManifest>(&files.manifest));
    if !problems.is_empty() {
        return Err(problems);
    }

    let dataset = Dataset {
        tools: parse(&files.tools)?,
        tool_board: parse(&files.tool_board)?,
        tool_category: parse(&files.tool_category)?,
        tool_sides: parse(&files.tool_sides)?,
        home_board: parse(&files.home_board)?,
        home_sides: parse(&files.home_sides)?,
        public_sides: parse(&files.public_sides)?,
        classic: parse(&files.classic)?,
        plain: parse(&files.plain)?,
        consts: parse(&files.consts)?,
        shared_footer: parse(&files.shared_footer)?,
        tool_config: parse(&files.tool_config)?,
        home_config: parse(&files.home_config)?,
        manifest: parse(&files.manifest)?,
    };

    let problems = validate::check(&validate::Data {
        tools_source: &files.tools,
        tools: &dataset.tools,
        tool_board_source: &files.tool_board,
        tool_board: &dataset.tool_board,
        tool_sides_source: &files.tool_sides,
        tool_sides: &dataset.tool_sides,
        public_sides_source: &files.public_sides,
        public_sides: &dataset.public_sides,
        home_board_source: &files.home_board,
        home_board: &dataset.home_board,
        home_sides_source: &files.home_sides,
        home_sides: &dataset.home_sides,
        category_source: &files.tool_category,
        category: &dataset.tool_category,
        manifest_source: &files.manifest,
        manifest: &dataset.manifest,
    });
    if problems.is_empty() {
        Ok(dataset)
    } else {
        Err(problems)
    }
}

/// The schema of one file kind, with every violation located in the source.
fn schema_problems<T: JsonSchema>(source: &Source) -> Vec<Problem> {
    let schema = match serde_json::to_string(&schemars::schema_for!(T)) {
        Ok(schema) => schema,
        Err(error) => return vec![source.problem(None, format!("cannot build schema: {error}"))],
    };
    let report = match handlist::validate_json_schema(&source.text, &schema) {
        Ok(report) => report,
        Err(error) => return vec![source.problem(None, error.to_string())],
    };
    report
        .errors()
        .iter()
        .map(|error| {
            let (message, pointer, key) = describe_schema_error(error);
            let message = if pointer.is_empty() || message.contains(" (at ") {
                message
            } else {
                format!("{message} (at {pointer})")
            };
            if key {
                source.at_key(&pointer, message)
            } else {
                source.at(&pointer, message)
            }
        })
        .collect()
}

/// Turn the jsonschema phrasing into something closer to the handlist author's
/// vocabulary, and point unknown fields at their key instead of the object.
fn describe_schema_error(error: &handlist::SchemaError) -> (String, String, bool) {
    let message = error.message();
    let pointer = error.instance_path();

    if let Some(rest) = message.strip_prefix("Additional properties are not allowed ('") {
        if let Some((key, _)) = rest.split_once('\'') {
            return (
                format!("unknown field `{key}`"),
                format!("{pointer}/{}", escape_pointer(key)),
                true,
            );
        }
    }
    if let Some(rest) = message.strip_prefix('"') {
        if let Some((field, tail)) = rest.split_once('"') {
            if tail.starts_with(" is a required property") {
                return (
                    format!("missing required field `{field}`"),
                    pointer.to_owned(),
                    false,
                );
            }
        }
    }
    (message.to_owned(), pointer.to_owned(), false)
}

fn escape_pointer(key: &str) -> String {
    key.replace('~', "~0").replace('/', "~1")
}

fn parse<T: serde::de::DeserializeOwned>(source: &Source) -> Result<T, Vec<Problem>> {
    handlist::from_str(&source.text)
        .map_err(|error| vec![Problem::from_error(&source.path, &source.text, &error)])
}

// ---------------------------------------------------------------------------
// public API
// ---------------------------------------------------------------------------

/// Validate the data; prints nothing, returns every problem it found.
pub fn check(data: &Path) -> Result<(), Vec<Problem>> {
    load_dataset(data)?;
    Ok(())
}

/// Validate the data and build the IR in memory.
pub fn build(data: &Path) -> Result<Output, Vec<Problem>> {
    let dataset = load_dataset(data)?;
    let build_consts = ir::BuildConsts {
        icpreg: ir::IcpReg {
            href: dataset.consts.icpreg.href.clone(),
            table: dataset.consts.icpreg.table.clone(),
        },
        noscript: ir::Noscript {
            home: dataset.consts.noscript.home.clone(),
            tool: dataset.consts.noscript.tool.clone(),
        },
        roots: ir::SiteRoots {
            image: dataset.consts.image_root.clone(),
            redirect: dataset.consts.redirect_root.clone(),
        },
    };

    crate::consts::init(dataset.consts);

    let content = content(
        &dataset.tools,
        &dataset.tool_category,
        &dataset.tool_sides,
        &dataset.public_sides,
    )
    .map_err(|message| vec![Problem::new(&data.join("tool/tools.handlist"), message)])?;
    let page_tool = tool_page(
        &dataset.tool_board,
        &dataset.tool_category,
        &dataset.tool_config,
        &dataset.shared_footer,
    )
    .map_err(|message| vec![Problem::new(&data.join("pages/tool.handlist"), message)])?;
    let page_home = home_page(
        &dataset.home_board,
        &dataset.home_sides,
        &dataset.public_sides,
        &dataset.home_config,
        &dataset.shared_footer,
    )
    .map_err(|message| vec![Problem::new(&data.join("pages/home.handlist"), message)])?;
    let page_classic = classic_page(&dataset.classic)
        .map_err(|message| vec![Problem::new(&data.join("legacy/classic.handlist"), message)])?;
    let page_plain = plain_page(&dataset.plain).map_err(|message| {
        vec![Problem::new(
            &data.join("pages/tool-plain.handlist"),
            message,
        )]
    })?;

    Ok(Output {
        tool: ir::ToolRuntime {
            content,
            page: page_tool,
        },
        home: page_home,
        classic: page_classic,
        plain: page_plain,
        consts: build_consts,
        manifest: dataset.manifest,
    })
}
