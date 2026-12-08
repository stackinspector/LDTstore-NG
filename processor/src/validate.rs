//! Cross-file semantic checks that JSON Schema cannot express.
//!
//! Everything here points at a JSON Pointer in the parsed file, so the
//! diagnostics can show the offending line.

use crate::model::{Category, Side, TemplateTiles, TileAction, TileGroup, ToolGroup};
use crate::pages::template_tiles;
use crate::report::{Problem, Source};

pub struct Data<'a> {
    pub tools_source: &'a Source,
    pub tools: &'a [ToolGroup],
    pub tool_board_source: &'a Source,
    pub tool_board: &'a [TileGroup],
    pub tool_sides_source: &'a Source,
    pub tool_sides: &'a [Side],
    pub public_sides_source: &'a Source,
    pub public_sides: &'a [Side],
    pub home_board_source: &'a Source,
    pub home_board: &'a [TileGroup],
    pub home_sides_source: &'a Source,
    pub home_sides: &'a [Side],
    pub category_source: &'a Source,
    pub category: &'a Category,
    pub manifest_source: &'a Source,
    pub manifest: &'a crate::model::BuildManifest,
}

struct Targets<'a> {
    groups: &'a [&'a str],
    sides: &'a [&'a str],
    categories: &'a [&'a str],
}

pub fn check(data: &Data<'_>) -> Vec<Problem> {
    let mut problems = Vec::new();
    let groups = check_tools(&mut problems, data.tools_source, data.tools);

    let categories = category_ids(data.tools);
    let visible: Vec<&str> = groups
        .iter()
        .copied()
        .filter(|id| *id != "non-index")
        .collect();

    let tool_sides = side_ids(data.tool_sides, data.public_sides);
    let home_sides = side_ids(data.home_sides, data.public_sides);
    let all_sides = side_ids(data.tool_sides, data.home_sides);
    let all_sides = {
        let mut all = all_sides;
        for side in data.public_sides {
            if !all.contains(&side.name.as_str()) {
                all.push(side.name.as_str());
            }
        }
        all
    };

    check_board(
        &mut problems,
        data.tool_board_source,
        data.tool_board,
        &Targets {
            groups: &visible,
            sides: &tool_sides,
            categories: &categories,
        },
    );
    check_board(
        &mut problems,
        data.home_board_source,
        data.home_board,
        &Targets {
            groups: &visible,
            sides: &home_sides,
            categories: &categories,
        },
    );
    check_sides(
        &mut problems,
        data.tool_sides_source,
        data.tool_sides,
        &Targets {
            groups: &visible,
            sides: &tool_sides,
            categories: &categories,
        },
    );
    check_sides(
        &mut problems,
        data.home_sides_source,
        data.home_sides,
        &Targets {
            groups: &visible,
            sides: &home_sides,
            categories: &categories,
        },
    );
    check_sides(
        &mut problems,
        data.public_sides_source,
        data.public_sides,
        &Targets {
            groups: &visible,
            sides: &all_sides,
            categories: &categories,
        },
    );
    check_category(
        &mut problems,
        data.category_source,
        data.category,
        &Targets {
            groups: &visible,
            sides: &tool_sides,
            categories: &categories,
        },
    );
    check_manifest(&mut problems, data.manifest_source, data.manifest);
    problems
}

// ---------------------------------------------------------------------------
// build manifest
// ---------------------------------------------------------------------------

fn check_manifest(
    problems: &mut Vec<Problem>,
    source: &Source,
    manifest: &crate::model::BuildManifest,
) {
    use crate::model::{CodeKind, DataKind, PageKind};

    let mut app_pages = 0usize;
    let mut code_app_domains: Vec<&str> = Vec::new();
    let mut data_app_domains: Vec<&str> = Vec::new();

    for (domain, config) in manifest {
        let base = format!("/{}", escape_pointer(domain));
        for (path, kind) in &config.page {
            let pointer = format!("{base}/page/{}", escape_pointer(path));
            if path.is_empty() || path.starts_with('/') || path.contains("..") {
                problems.push(source.at(&pointer, "page path must be a relative path"));
            }
            if matches!(kind, PageKind::Home | PageKind::Tool) {
                app_pages += 1;
            }
        }
        for stem in config.code.keys() {
            let pointer = format!("{base}/code/{}", escape_pointer(stem));
            if stem.is_empty() || stem.starts_with('/') || stem.contains("..") {
                problems.push(source.at(&pointer, "code path must be a relative path"));
            }
        }
        for stem in config.data.keys() {
            let pointer = format!("{base}/data/{}", escape_pointer(stem));
            if stem.is_empty() || stem.starts_with('/') || stem.contains("..") {
                problems.push(source.at(&pointer, "data path must be a relative path"));
            }
        }
        for name in &config.static_files {
            let pointer = format!("{base}/static");
            if name.is_empty() || name.starts_with('/') || name.contains("..") {
                problems.push(source.at(
                    &pointer,
                    format!("static file `{name}` must be a file name relative to static/"),
                ));
            }
        }
        if config.code.values().any(|kind| *kind == CodeKind::App) {
            code_app_domains.push(domain);
        }
        if config.data.values().any(|kind| *kind == DataKind::App) {
            data_app_domains.push(domain);
        }
    }

    if app_pages > 0 && code_app_domains.is_empty() {
        problems.push(source.at("", "no domain provides `code: app`"));
    } else if code_app_domains.len() > 1 {
        problems.push(source.at(
            "",
            format!(
                "`code: app` is provided by more than one domain: {}",
                code_app_domains.join(", ")
            ),
        ));
    }

    if app_pages > 0 && data_app_domains.is_empty() {
        problems.push(source.at("", "no domain provides `data: app`"));
    } else if data_app_domains.len() > 1 {
        problems.push(source.at(
            "",
            format!(
                "`data: app` is provided by more than one domain: {}",
                data_app_domains.join(", ")
            ),
        ));
    }
}

// ---------------------------------------------------------------------------
// tools
// ---------------------------------------------------------------------------

fn check_tools<'a>(
    problems: &mut Vec<Problem>,
    source: &Source,
    groups: &'a [ToolGroup],
) -> Vec<&'a str> {
    // first pass: every group id, so cross references may point forward
    let mut ids: Vec<&str> = Vec::new();
    for (i, group) in groups.iter().enumerate() {
        let pointer = format!("/{i}");
        let id = match group.name.as_deref() {
            Some(name) => name,
            None => match group.list.first() {
                Some(tool) => tool.name.as_str(),
                None => {
                    problems
                        .push(source.at(&pointer, "group needs a `name` or a non-empty `list`"));
                    continue;
                }
            },
        };
        if ids.contains(&id) {
            problems.push(source.at(&pointer, format!("duplicate group id `{id}`")));
        }
        ids.push(id);
    }

    // second pass: tools and the references they make
    let mut seen_tools: Vec<&str> = Vec::new();
    for (i, group) in groups.iter().enumerate() {
        for (j, tool) in group.list.iter().enumerate() {
            let base = format!("/{i}/list/{j}");
            if seen_tools.contains(&tool.name.as_str()) {
                problems.push(source.at(
                    &format!("{base}/name"),
                    format!("duplicate tool name `{}`", tool.name),
                ));
            }
            seen_tools.push(&tool.name);

            for (key, targets) in [("cross", &tool.cross), ("cross_top", &tool.cross_top)] {
                for target in targets.iter().flatten() {
                    check_reference(
                        problems,
                        source,
                        &format!("{base}/{key}"),
                        key,
                        target,
                        &ids,
                    );
                }
            }
            for target in tool.cross_notice.iter().flatten().map(|(target, _)| target) {
                check_reference(
                    problems,
                    source,
                    &format!("{base}/cross_notice"),
                    "cross_notice",
                    target,
                    &ids,
                );
            }
        }
    }
    ids
}

fn check_reference(
    problems: &mut Vec<Problem>,
    source: &Source,
    pointer: &str,
    key: &str,
    target: &str,
    ids: &[&str],
) {
    if target == "non-index" {
        problems.push(source.at(
            pointer,
            format!("`{key}` target `{target}` is a hidden group"),
        ));
    } else if !ids.contains(&target) {
        problems.push(source.at(pointer, format!("`{key}` target `{target}` is not a group")));
    }
}

fn category_ids(tools: &[ToolGroup]) -> Vec<&str> {
    let mut ids = Vec::new();
    for tool in tools.iter().flat_map(|group| group.list.iter()) {
        for category in tool.category.iter().flatten() {
            if !ids.contains(&category.as_str()) {
                ids.push(category.as_str());
            }
        }
    }
    ids
}

// ---------------------------------------------------------------------------
// tiles
// ---------------------------------------------------------------------------

fn check_board(
    problems: &mut Vec<Problem>,
    source: &Source,
    groups: &[TileGroup],
    targets: &Targets<'_>,
) {
    for (i, group) in groups.iter().enumerate() {
        for (j, tile) in group.tiles.iter().enumerate() {
            check_action(
                problems,
                source,
                &format!("/{i}/tiles/{j}"),
                Action {
                    action: tile.action,
                    name: tile.name.as_deref(),
                    path: tile.path.as_deref(),
                    subdomain: tile.subdomain.as_deref(),
                },
                targets,
            );
        }
    }
}

fn check_sides(
    problems: &mut Vec<Problem>,
    source: &Source,
    sides: &[Side],
    targets: &Targets<'_>,
) {
    for (i, side) in sides.iter().enumerate() {
        for (j, tile) in side.tiles.iter().flatten().enumerate() {
            check_action(
                problems,
                source,
                &format!("/{i}/tiles/{j}"),
                Action {
                    action: tile.action,
                    name: tile.name.as_deref(),
                    path: tile.path.as_deref(),
                    subdomain: tile.subdomain.as_deref(),
                },
                targets,
            );
        }
        let Some(block) = &side.templated_tiles else {
            continue;
        };
        match block.template.action {
            TileAction::Path | TileAction::Subdomain => problems.push(source.at(
                &format!("/{i}/templated_tiles/template/action"),
                "templated tiles need an action that uses only their ids",
            )),
            _ => {
                let base = format!("/{i}/templated_tiles/tiles");
                let pointers: Vec<String> = match &block.tiles {
                    TemplateTiles::Ids(ids) => {
                        (0..ids.len()).map(|k| format!("{base}/{k}")).collect()
                    }
                    TemplateTiles::Captions(map) => map
                        .keys()
                        .map(|id| format!("{base}/{}", escape_pointer(id)))
                        .collect(),
                };
                for ((id, _), pointer) in template_tiles(&block.tiles).into_iter().zip(pointers) {
                    check_action(
                        problems,
                        source,
                        &pointer,
                        Action {
                            action: block.template.action,
                            name: Some(id),
                            path: None,
                            subdomain: None,
                        },
                        targets,
                    );
                }
            }
        }
    }
}

fn check_category(
    problems: &mut Vec<Problem>,
    source: &Source,
    category: &Category,
    targets: &Targets<'_>,
) {
    for (tab, content) in [("tool", &category.tool), ("link", &category.link)] {
        for (i, group) in content.content.iter().enumerate() {
            for (j, item) in group.content.iter().enumerate() {
                check_action(
                    problems,
                    source,
                    &format!("/{tab}/content/{i}/content/{j}"),
                    Action {
                        action: item.action,
                        name: item.name.as_deref(),
                        path: None,
                        subdomain: item.subdomain.as_deref(),
                    },
                    targets,
                );
            }
        }
    }
}

struct Action<'a> {
    action: TileAction,
    name: Option<&'a str>,
    path: Option<&'a str>,
    subdomain: Option<&'a str>,
}

fn check_action(
    problems: &mut Vec<Problem>,
    source: &Source,
    pointer: &str,
    action: Action<'_>,
    targets: &Targets<'_>,
) {
    let at = format!("{pointer}/action");
    let target = action.name.unwrap_or_default();
    let target_at = if action.name.is_some() {
        format!("{pointer}/name")
    } else {
        at.clone()
    };
    match action.action {
        TileAction::Path => {
            if action.path.unwrap_or_default().is_empty() {
                problems.push(source.at(&at, "`path` action needs a `path`"));
            }
        }
        TileAction::Subdomain => {
            if action.subdomain.unwrap_or_default().is_empty() {
                problems.push(source.at(&at, "`subdomain` action needs a `subdomain`"));
            }
        }
        TileAction::Side => {
            if target.is_empty() {
                problems.push(source.at(&at, "`side` action needs a `name` (the side id)"));
            } else if !targets.sides.contains(&target) {
                problems.push(source.at(
                    &target_at,
                    format!("`side` target `{target}` is not a side on this page"),
                ));
            }
        }
        TileAction::Tool => {
            if target.is_empty() {
                problems.push(source.at(&at, "`tool` action needs a `name` (the tool group id)"));
            } else if !targets.groups.contains(&target) {
                problems.push(source.at(
                    &target_at,
                    format!("`tool` target `{target}` is not a tool group"),
                ));
            }
        }
        TileAction::Category => {
            if target.is_empty() {
                problems.push(source.at(&at, "`category` action needs a `name` (the category id)"));
            } else if !targets.categories.contains(&target) {
                problems.push(source.at(
                    &target_at,
                    format!("`category` target `{target}` is not a category"),
                ));
            }
        }
        TileAction::R | TileAction::R2 | TileAction::Mirror | TileAction::None => {}
    }
}

fn escape_pointer(key: &str) -> String {
    key.replace('~', "~0").replace('/', "~1")
}

fn side_ids<'a>(sides: &'a [Side], extra: &'a [Side]) -> Vec<&'a str> {
    let mut ids: Vec<&str> = sides.iter().map(|side| side.name.as_str()).collect();
    for side in extra {
        if !ids.contains(&side.name.as_str()) {
            ids.push(side.name.as_str());
        }
    }
    ids
}
