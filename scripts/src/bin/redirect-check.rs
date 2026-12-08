//! Check the redirect tables against the redirect paths referenced by the
//! handlists.
//!
//! - A path referenced by a handlist but missing from its table is *dangling*:
//!   it is printed to stdout and the exit code is non-zero.
//! - A table entry nobody references is *unused*: its line is prefixed with
//!   `# ` (the whole-line comment marker the redirector understands).
//!
//! Table format (same parser rules as `caddy-http-redirector`): one `key target`
//! pair per line, whitespace separated; blank lines and lines starting with `#`
//! are ignored; duplicate keys are an error.
//!
//! Usage: `cargo run -p ldtstore-scripts --bin redirect-check [--dry-run]`

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ldtstore_data_processor::ir;
use ldtstore_data_processor::Output;

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<ExitCode, String> {
    let dry_run = std::env::args().skip(1).any(|arg| arg == "--dry-run");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("scripts sits inside ldtstore-ng")
        .to_path_buf();
    let data = root.join("data");
    let redirect = root.join("redirect");

    let output = ldtstore_data_processor::build(&data).map_err(problems)?;
    let redirect_root = output.consts.roots.redirect.clone();

    let mut references: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    collect_output(&output, &mut references);
    collect_inline(&data, &root, &redirect_root, &mut references)?;

    let tables = load_tables(&redirect)?;

    let mut dangling: Vec<(&String, &BTreeSet<String>)> = Vec::new();
    for (path, origins) in &references {
        let Some((scope, key)) = path.split_once('/') else {
            dangling.push((path, origins));
            continue;
        };
        let found = tables
            .get(scope)
            .is_some_and(|table| table.keys.contains_key(key));
        if !found {
            dangling.push((path, origins));
        }
    }

    let mut commented = 0usize;
    for (scope, table) in &tables {
        let unused: Vec<&str> = table
            .keys
            .iter()
            .filter(|(key, _)| !references.contains_key(&format!("{scope}/{key}")))
            .map(|(key, _)| key.as_str())
            .collect();
        if unused.is_empty() {
            continue;
        }
        for key in &unused {
            println!(
                "{}{scope}/{key} (unused)",
                if dry_run {
                    "would comment: "
                } else {
                    "commented: "
                }
            );
        }
        if dry_run {
            continue;
        }
        comment_out(&table.path, &table.content, &table.keys, &unused)?;
        commented += unused.len();
    }

    if dangling.is_empty() {
        println!(
            "redirect check: {} reference(s), 0 dangling, {commented} unused commented out",
            references.len()
        );
        return Ok(ExitCode::SUCCESS);
    }

    println!("redirect check: {} dangling reference(s)", dangling.len());
    for (path, origins) in &dangling {
        println!("dangling: {path}");
        for origin in origins.iter() {
            println!("  referenced by {origin}");
        }
    }
    Ok(ExitCode::FAILURE)
}

fn problems(problems: Vec<ldtstore_data_processor::report::Problem>) -> String {
    problems
        .iter()
        .map(|problem| problem.to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

/// References collected from the IR: links carry a route, tiles carry an action.
fn collect_output(output: &Output, references: &mut BTreeMap<String, BTreeSet<String>>) {
    for (id, tool) in &output.tool.content.tools {
        for link in &tool.links {
            insert(
                references,
                &format!("{}/{}", route(link.route), link.target),
                &format!("tool_link:{id}"),
            );
        }
    }
    for (name, side) in &output.tool.content.sides {
        collect_side(references, side, &format!("side:{name}"));
    }
    for (name, side) in &output.home.sides {
        collect_side(references, side, &format!("side:{name}"));
    }
    collect_board(references, &output.tool.page.board, "tool board");
    collect_board(references, &output.home.board, "home board");
    for tab in output.tool.page.views.values() {
        for group in &tab.groups {
            for item in &group.items {
                collect_action(references, &item.action, "category");
            }
        }
    }
    collect_classic(references, &output.classic.nodes);
}

fn collect_side(
    references: &mut BTreeMap<String, BTreeSet<String>>,
    side: &ir::Side,
    origin: &str,
) {
    for tile in side.tiles.iter().flatten() {
        collect_action(references, &tile.action, origin);
    }
}

fn collect_board(
    references: &mut BTreeMap<String, BTreeSet<String>>,
    board: &[ir::BoardGroup],
    origin: &str,
) {
    for group in board {
        for tile in &group.tiles {
            collect_action(references, &tile.action, origin);
        }
    }
}

fn collect_action(
    references: &mut BTreeMap<String, BTreeSet<String>>,
    action: &ir::TileAction,
    origin: &str,
) {
    let scope = match action.kind {
        ir::TileActionKind::R => "r",
        ir::TileActionKind::R2 => "r2",
        ir::TileActionKind::Mirror => "mirror",
        _ => return,
    };
    if let Some(target) = &action.target {
        insert(references, &format!("{scope}/{target}"), origin);
    }
}

fn collect_classic(refs: &mut BTreeMap<String, BTreeSet<String>>, nodes: &[ir::ClassicNode]) {
    for node in nodes {
        match node {
            ir::ClassicNode::Button(button) => classic_button(refs, button),
            ir::ClassicNode::List(list) => {
                for node in &list.content {
                    if let ir::ClassicSubNode::Button(button) = node {
                        classic_button(refs, button);
                    }
                }
            }
            ir::ClassicNode::Text(_) => {}
        }
    }
}

fn classic_button(refs: &mut BTreeMap<String, BTreeSet<String>>, button: &ir::ClassicButton) {
    if let Some(target) = &button.target {
        insert(refs, &format!("r/{target}"), "classic");
    }
}

fn route(route: ir::LinkRoute) -> &'static str {
    match route {
        ir::LinkRoute::R => "r",
        ir::LinkRoute::R2 => "r2",
        ir::LinkRoute::Mirror => "mirror",
    }
}

fn insert(references: &mut BTreeMap<String, BTreeSet<String>>, path: &str, origin: &str) {
    references
        .entry(path.to_owned())
        .or_default()
        .insert(origin.to_owned());
}

/// Redirect URLs written inside handlist text (copyright, descriptions, notices).
fn collect_inline(
    data: &Path,
    root: &Path,
    redirect_root: &str,
    references: &mut BTreeMap<String, BTreeSet<String>>,
) -> Result<(), String> {
    let mut files = Vec::new();
    walk(data, &mut files)?;
    for file in files {
        let text = std::fs::read_to_string(&file)
            .map_err(|error| format!("{}: {error}", file.display()))?;
        let origin = format!(
            "inline:{}",
            file.strip_prefix(root)
                .unwrap_or(&file)
                .display()
                .to_string()
                .replace('\\', "/")
        );
        let mut rest = text.as_str();
        while let Some(position) = rest.find(redirect_root) {
            let after = &rest[position + redirect_root.len()..];
            if let Some((scope, tail)) = after.split_once('/') {
                let scope_ok = !scope.is_empty()
                    && scope
                        .chars()
                        .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_');
                let key: String = tail
                    .chars()
                    .take_while(|ch| {
                        ch.is_ascii_alphanumeric() || *ch == '-' || *ch == '_' || *ch == '~'
                    })
                    .collect();
                if scope_ok && !key.is_empty() {
                    insert(references, &format!("{scope}/{key}"), &origin);
                }
            }
            rest = after;
        }
    }
    Ok(())
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("{}: {error}", dir.display()))?;
        let path = entry.path();
        if path.is_dir() {
            walk(&path, out)?;
        } else if path
            .extension()
            .is_some_and(|extension| extension == "handlist")
        {
            out.push(path);
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// redirect tables
// ---------------------------------------------------------------------------

struct Table {
    path: PathBuf,
    content: String,
    /// key -> line index (0-based, from `split_inclusive`).
    keys: BTreeMap<String, usize>,
}

fn load_tables(dir: &Path) -> Result<BTreeMap<String, Table>, String> {
    let entries = std::fs::read_dir(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let mut tables = BTreeMap::new();
    for entry in entries {
        let entry = entry.map_err(|error| format!("{}: {error}", dir.display()))?;
        let path = entry.path();
        let Some(scope) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if scope.starts_with('.') || !path.is_file() {
            continue;
        }
        let content = std::fs::read_to_string(&path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        let mut keys = BTreeMap::new();
        for (index, raw) in content.split_inclusive('\n').enumerate() {
            let line = raw.trim_end_matches('\n').trim_end_matches('\r');
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let fields: Vec<&str> = trimmed.split_whitespace().collect();
            if fields.len() != 2 {
                return Err(format!(
                    "{}:{}: expected `key target`, got {} field(s)",
                    path.display(),
                    index + 1,
                    fields.len()
                ));
            }
            let key = fields[0].to_owned();
            if keys.insert(key.clone(), index).is_some() {
                return Err(format!(
                    "{}:{}: duplicate key `{key}`",
                    path.display(),
                    index + 1
                ));
            }
        }
        tables.insert(
            scope.to_owned(),
            Table {
                path,
                content,
                keys,
            },
        );
    }
    Ok(tables)
}

/// Prefix the lines of `keys` with `# `, leaving comments/blank lines untouched.
fn comment_out(
    path: &Path,
    content: &str,
    keys: &BTreeMap<String, usize>,
    unused: &[&str],
) -> Result<(), String> {
    let mut lines = BTreeSet::new();
    for key in unused {
        if let Some(index) = keys.get(*key) {
            lines.insert(*index);
        }
    }
    let mut out = String::with_capacity(content.len() + lines.len() * 2);
    for (index, raw) in content.split_inclusive('\n').enumerate() {
        if lines.contains(&index) {
            out.push_str("# ");
        }
        out.push_str(raw);
    }
    std::fs::write(path, out).map_err(|error| format!("{}: {error}", path.display()))
}
