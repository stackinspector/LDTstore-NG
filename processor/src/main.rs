//! Build the content IR from the authored handlist data.
//!
//! Input:  `ldtstore-ng/data/**/*.handlist`
//! Output: `ldtstore-ng/build/ir/{content,page.tool,page.home,page.classic,page.plain}.json`
//!
//! Both directions are typed: the handlist files deserialize into [`model`],
//! the JSON is serialized from [`ir`].
//!
//! Commands:
//! - `build` (default): validate everything, then write `build/ir/*.json`
//! - `check`: schema + cross-file reference checks, no output
//! - `schema <dir>`: write the schemas, but only to an explicit directory
//!
//! `cargo test` exports `build/types.ts` from [`ir`] (see `.cargo/config.toml`).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use schemars::JsonSchema;

mod consts;
mod ir;
mod model;
mod pages;
mod public;
mod report;
mod validate;

use pages::{classic_page, content, home_page, plain_page, tool_page};
use report::{Problem, Source};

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
        Command::Check(args) => check(&args.data.unwrap_or_else(|| base.join("data"))),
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
}

const FILE_COUNT: usize = 13;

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
// commands
// ---------------------------------------------------------------------------

fn check(data: &Path) -> Result<(), Vec<Problem>> {
    load_dataset(data)?;
    println!("checked {FILE_COUNT} file(s), valid against schema and references");
    Ok(())
}

fn build(data: &Path, out: &Path) -> Result<(), Vec<Problem>> {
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
    };

    consts::init(dataset.consts);
    let content = content(
        &dataset.tools,
        &dataset.tool_category,
        &dataset.tool_sides,
        &dataset.public_sides,
    )
    .map_err(|message| vec![Problem::new(&data.join("tool/tools.handlist"), message)])?;
    let page_tool = ir::Page::Tool(
        tool_page(
            &dataset.tool_board,
            &dataset.tool_category,
            &dataset.tool_config,
            &dataset.shared_footer,
        )
        .map_err(|message| vec![Problem::new(&data.join("pages/tool.handlist"), message)])?,
    );
    let page_home = ir::Page::Home(
        home_page(
            &dataset.home_board,
            &dataset.home_sides,
            &dataset.public_sides,
            &dataset.home_config,
            &dataset.shared_footer,
        )
        .map_err(|message| vec![Problem::new(&data.join("pages/home.handlist"), message)])?,
    );
    let page_classic =
        ir::Page::Classic(classic_page(&dataset.classic).map_err(|message| {
            vec![Problem::new(&data.join("legacy/classic.handlist"), message)]
        })?);
    let page_plain = ir::Page::Plain(plain_page(&dataset.plain).map_err(|message| {
        vec![Problem::new(
            &data.join("pages/tool-plain.handlist"),
            message,
        )]
    })?);

    std::fs::create_dir_all(out).map_err(|e| vec![Problem::new(out, e.to_string())])?;
    for (name, value) in [
        ("content.json", to_json(&content)?),
        ("page.tool.json", to_json(&page_tool)?),
        ("page.home.json", to_json(&page_home)?),
        ("page.classic.json", to_json(&page_classic)?),
        ("page.plain.json", to_json(&page_plain)?),
        ("consts.json", to_json(&build_consts)?),
    ] {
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
