//! Page builders: handlist values in, IR JSON out.

use std::collections::HashMap;

use handlist::Value;
use serde_json::{Map, Value as Json};

use crate::{
    a, as_str, entries, get, get_live, icon_url, o, route_url, s, seq, strings, text_of,
    tool_icon_url, MIRROR, R2,
};

// ---------------------------------------------------------------------------
// groups of tools (content.json)
// ---------------------------------------------------------------------------

struct Group<'a> {
    id: String,
    title: String,
    single: bool,
    hidden: bool,
    no_icon: bool,
    cross_notice: Option<String>,
    tools: Vec<&'a Value>,
}

fn groups(tools: &[Value]) -> Vec<Group<'_>> {
    tools
        .iter()
        .map(|group| {
            let list = seq(group, "list");
            let name = as_str(group, "name");
            // a hidden group may be empty, in which case only its name identifies it
            let first = list.first();
            let id = name.map(str::to_string).unwrap_or_else(|| {
                as_str(first.expect("unnamed group has a tool"), "name")
                    .expect("tool name")
                    .to_string()
            });
            let title = as_str(group, "title")
                .map(str::to_string)
                .unwrap_or_else(|| {
                    as_str(first.expect("unnamed group has a tool"), "title")
                        .expect("tool title")
                        .to_string()
                });
            Group {
                hidden: id == "non-index",
                single: name.is_none() && list.len() == 1,
                no_icon: get_live(group, "no_icon")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                cross_notice: as_str(group, "cross_notice").map(str::to_string),
                id,
                title,
                tools: list.iter().collect(),
            }
        })
        .collect()
}

fn tool_name(tool: &Value) -> &str {
    as_str(tool, "name").expect("tool has a name")
}

// ---------------------------------------------------------------------------
// content.json
// ---------------------------------------------------------------------------

pub fn content(
    tools: &Value,
    category: &Value,
    tool_sides: &Value,
    public_sides: &Value,
) -> Result<Json, String> {
    let groups = groups(tools.as_seq().expect("tools is a list"));
    let all_tools: Vec<&Value> = groups
        .iter()
        .flat_map(|g| g.tools.iter().copied())
        .collect();

    // cross memberships: a tool names the groups it wants to appear in
    let notice_titles: HashMap<&str, &str> = groups
        .iter()
        .filter_map(|g| g.cross_notice.as_deref().map(|t| (g.id.as_str(), t)))
        .collect();
    let mut cross: HashMap<String, Vec<String>> = HashMap::new();
    let mut cross_top: HashMap<String, Vec<String>> = HashMap::new();
    let mut cross_notes: HashMap<String, Map<String, Json>> = HashMap::new();
    for group in &groups {
        for tool in &group.tools {
            let name = tool_name(tool);
            for target in strings(tool, "cross") {
                cross.entry(target).or_default().push(name.to_string());
            }
            for target in strings(tool, "cross_top") {
                cross_top.entry(target).or_default().push(name.to_string());
            }
            for (target, text) in entries(tool, "cross_notice") {
                let body = text_of(text).unwrap_or_default();
                // the plain page bolded the target group's cross notice title
                let rendered = match notice_titles.get(target) {
                    Some(title) => format!("**{title}**\n{body}"),
                    None => body,
                };
                cross_notes
                    .entry(target.to_string())
                    .or_default()
                    .insert(name.to_string(), Json::String(rendered));
            }
        }
    }

    // lists: groups in authored order, then categories sorted by id
    let mut lists = Map::new();
    let mut group_order = Vec::new();
    for group in &groups {
        let key = format!("group:{}", group.id);
        group_order.push(Json::String(key.clone()));
        lists.insert(
            key,
            o(vec![
                ("kind", s("group")),
                ("title", s(&group.title)),
                ("single", Json::Bool(group.single)),
                ("hidden", Json::Bool(group.hidden)),
                (
                    "ids",
                    a(group.tools.iter().map(|t| s(tool_name(t))).collect()),
                ),
                (
                    "cross",
                    a(cross
                        .remove(group.id.as_str())
                        .unwrap_or_default()
                        .into_iter()
                        .map(|n| s(&n))
                        .collect()),
                ),
                (
                    "cross_top",
                    a(cross_top
                        .remove(group.id.as_str())
                        .unwrap_or_default()
                        .into_iter()
                        .map(|n| s(&n))
                        .collect()),
                ),
                (
                    "cross_notes",
                    Json::Object(cross_notes.remove(group.id.as_str()).unwrap_or_default()),
                ),
            ]),
        );
    }

    let mut category_titles: HashMap<String, String> = HashMap::new();
    for tab in ["tool", "link"] {
        let block = get(category, tab).expect("category tab");
        for group in seq(block, "content") {
            for item in seq(group, "content") {
                if as_str(item, "action") != Some("category") {
                    continue;
                }
                let name = as_str(item, "name").expect("category name");
                category_titles
                    .entry(name.to_string())
                    .or_insert_with(|| as_str(item, "title").expect("category title").to_string());
            }
        }
    }
    let mut categories: Vec<(String, String, Vec<String>)> = Vec::new();
    for tool in &all_tools {
        for category_name in strings(tool, "category") {
            match categories
                .iter_mut()
                .find(|(name, _, _)| *name == category_name)
            {
                Some((_, _, members)) => members.push(tool_name(tool).to_string()),
                None => categories.push((
                    category_name.clone(),
                    category_titles
                        .get(&category_name)
                        .cloned()
                        .unwrap_or_else(|| category_name.clone()),
                    vec![tool_name(tool).to_string()],
                )),
            }
        }
    }
    categories.sort_by(|a, b| a.0.cmp(&b.0));
    for (id, title, members) in &categories {
        lists.insert(
            format!("category:{id}"),
            o(vec![
                ("kind", s("category")),
                ("title", s(title)),
                ("ids", a(members.iter().map(|m| s(m)).collect())),
            ]),
        );
    }

    // tools, in authored order
    let mut tool_map = Map::new();
    let mut search = Vec::new();
    for group in &groups {
        for tool in &group.tools {
            let name = tool_name(tool);
            let title = as_str(tool, "title").expect("tool title");
            let (links, layout, icon_type) = tool_links(name, tool);
            let no_icon = group.no_icon
                || get_live(tool, "no_icon")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
            let mut record = o(vec![
                ("id", s(name)),
                ("title", s(title)),
                (
                    "description_md",
                    s(as_str(tool, "description").unwrap_or_default()),
                ),
                (
                    "notice_md",
                    as_str(tool, "notice").map(s).unwrap_or(Json::Null),
                ),
                ("links", a(links)),
            ]);
            if no_icon {
                record
                    .as_object_mut()
                    .unwrap()
                    .insert("no_icon".into(), Json::Bool(true));
            } else {
                let icon = as_str(tool, "icon").unwrap_or(name);
                record
                    .as_object_mut()
                    .unwrap()
                    .insert("icon".into(), s(&tool_icon_url(icon)));
            }
            if let Some(layout) = layout {
                record
                    .as_object_mut()
                    .unwrap()
                    .insert("link_layout".into(), s(layout));
            }
            if let Some(icon_type) = icon_type {
                record
                    .as_object_mut()
                    .unwrap()
                    .insert("tile_icon_type".into(), s(icon_type));
            }
            tool_map.insert(name.to_string(), record);

            search.push(o(vec![
                (
                    "text",
                    s(&format!(
                        "{title}{}",
                        as_str(tool, "keywords").unwrap_or_default()
                    )),
                ),
                ("tool", s(name)),
            ]));
        }
    }
    search.sort_by(|a, b| a["text"].as_str().cmp(&b["text"].as_str()));

    let mut sides = Map::new();
    for side in tool_sides
        .as_seq()
        .into_iter()
        .flatten()
        .chain(public_sides.as_seq().into_iter().flatten())
    {
        sides.insert(
            as_str(side, "name").expect("side name").to_string(),
            side_json(side),
        );
    }

    Ok(o(vec![
        ("lists", Json::Object(lists)),
        ("group_order", a(group_order)),
        ("tools", Json::Object(tool_map)),
        ("search", a(search)),
        ("sides", Json::Object(sides)),
    ]))
}

// ---------------------------------------------------------------------------
// links
// ---------------------------------------------------------------------------

fn link(route: &str, target: &str, label: &str, icon: &str) -> Json {
    let href = match route {
        "r2" => format!("{R2}{target}"),
        "mirror" => format!("{MIRROR}{target}"),
        "r" => format!("{}{target}", crate::R),
        _ => panic!("unknown route {route}"),
    };
    o(vec![
        ("href", s(&href)),
        ("label_md", s(label)),
        ("icon", s(icon)),
        ("route", s(route)),
        ("target", s(target)),
    ])
}

fn website_label(value: &Value) -> String {
    match value {
        Value::Int(1) => "官方网站".into(),
        Value::Int(2) => "首发链接".into(),
        Value::Int(3) => "网页链接".into(),
        Value::Int(4) => "**非官方**页面".into(),
        other => text_of(other).unwrap_or_default(),
    }
}

fn tool_links(name: &str, tool: &Value) -> (Vec<Json>, Option<&'static str>, Option<&'static str>) {
    let mut links = Vec::new();
    if let Some(website) = get_live(tool, "website") {
        links.push(link("r2", name, &website_label(website), "link"));
    }
    for (key, title) in entries(tool, "websites") {
        links.push(link(
            "r2",
            &format!("{name}-{key}"),
            &website_label(title),
            "link",
        ));
    }
    for (key, title) in entries(tool, "downloads") {
        links.push(link(
            "r2",
            &format!("{name}-d-{key}"),
            &text_of(title).unwrap_or_default(),
            "download",
        ));
    }
    if get_live(tool, "mirror").is_some() {
        links.push(link("mirror", name, "镜像下载", "download"));
    }
    for (key, title) in entries(tool, "mirrors") {
        links.push(link(
            "mirror",
            &format!("{name}-{key}"),
            &text_of(title).unwrap_or_default(),
            "download",
        ));
    }

    let mut layout = None;
    let mut icon_type = None;
    if let Some(block) = get_live(tool, "templated_tiles") {
        let template = get(block, "template").expect("templated_tiles.template");
        let kind = as_str(template, "kind").unwrap_or("websites");
        let (route, icon) = if kind == "downloads" {
            ("mirror", "download")
        } else {
            ("r2", "link")
        };
        for (id, title) in template_tiles(block) {
            links.push(link(
                route,
                &format!("{name}-{id}"),
                title.as_deref().unwrap_or(""),
                icon,
            ));
        }
        layout = Some("tiles");
        if as_str(template, "icon_type") == Some("tool") {
            icon_type = Some("tool");
        }
    }

    (links, layout, icon_type)
}

/// `tiles:` is either a list of ids or a map of id → title.
fn template_tiles(block: &Value) -> Vec<(String, Option<String>)> {
    match get_live(block, "tiles") {
        Some(Value::Seq(items)) => items
            .iter()
            .filter_map(text_of)
            .map(|id| (id, None))
            .collect(),
        Some(Value::Map(map)) => map
            .iter()
            .map(|(id, title)| (id.clone(), text_of(title)))
            .collect(),
        _ => Vec::new(),
    }
}

// ---------------------------------------------------------------------------
// board / category tabs
// ---------------------------------------------------------------------------

fn resolve_action(
    action: &str,
    name: &str,
    path: Option<&str>,
    subdomain: Option<&str>,
) -> (Option<String>, Json) {
    match action {
        "r" | "r2" | "mirror" => (Some(route_url(action, name)), o(vec![("kind", s("none"))])),
        "path" => (
            Some(path.expect("path action needs a path").to_string()),
            o(vec![("kind", s("none"))]),
        ),
        "subdomain" => (
            Some(format!(
                "//{}.pc.wiki/",
                subdomain.expect("subdomain action needs a subdomain")
            )),
            o(vec![("kind", s("none"))]),
        ),
        "side" | "tool" | "category" => (None, o(vec![("kind", s(action)), ("target", s(name))])),
        _ => (None, o(vec![("kind", s("none"))])),
    }
}

fn tile_link(item: &Value) -> (Option<String>, Json) {
    resolve_action(
        as_str(item, "action").expect("tile action"),
        as_str(item, "name").unwrap_or_default(),
        as_str(item, "path"),
        as_str(item, "subdomain"),
    )
}

fn board_tile(item: &Value) -> Json {
    let title = as_str(item, "title").expect("tile title");
    let name = as_str(item, "name").unwrap_or(title);
    let icon = as_str(item, "icon").unwrap_or(name);
    let size = as_str(item, "tile").expect("tile size");
    let (href, action) = tile_link(item);
    o(vec![
        ("id", s(title)),
        ("title", s(title)),
        ("icon", s(&icon_url(icon))),
        ("size", s(size)),
        ("href", href.map(|h| s(&h)).unwrap_or(Json::Null)),
        ("action", action),
    ])
}

fn board(root: &Value) -> Json {
    a(root
        .as_seq()
        .expect("board is a list")
        .iter()
        .map(|group| {
            let mut block = Map::new();
            if let Some(title) = as_str(group, "title") {
                block.insert("title".into(), s(title));
            }
            block.insert(
                "tiles".into(),
                a(seq(group, "tiles").iter().map(board_tile).collect()),
            );
            Json::Object(block)
        })
        .collect())
}

fn view_item(item: &Value) -> Json {
    let title = as_str(item, "title").expect("item title");
    let name = as_str(item, "name").unwrap_or(title);
    let icon = as_str(item, "icon").unwrap_or(name);
    let (href, action) = tile_link(item);
    o(vec![
        ("title", s(title)),
        ("icon", s(&icon_url(icon))),
        ("href", href.map(|h| s(&h)).unwrap_or(Json::Null)),
        ("action", action),
    ])
}

fn views(category: &Value) -> Json {
    let mut out = Map::new();
    for tab in ["tool", "link"] {
        let block = get(category, tab).expect("category tab");
        out.insert(
            tab.into(),
            o(vec![
                ("title", s(as_str(block, "title").expect("tab title"))),
                (
                    "groups",
                    a(seq(block, "content")
                        .iter()
                        .map(|group| {
                            o(vec![
                                ("title", s(as_str(group, "title").expect("group title"))),
                                (
                                    "items",
                                    a(seq(group, "content").iter().map(view_item).collect()),
                                ),
                            ])
                        })
                        .collect()),
                ),
            ]),
        );
    }
    Json::Object(out)
}

// ---------------------------------------------------------------------------
// sides
// ---------------------------------------------------------------------------

fn side_json(side: &Value) -> Json {
    let mut out = Map::new();
    out.insert(
        "title".into(),
        s(as_str(side, "title").expect("side title")),
    );
    if let Some(text) = as_str(side, "text") {
        out.insert("text_md".into(), s(text));
    }

    let mut tiles = Vec::new();
    for tile in seq(side, "tiles") {
        tiles.push(side_tile(tile));
    }
    if let Some(block) = get_live(side, "templated_tiles") {
        let template = get(block, "template").expect("templated_tiles.template");
        let size = as_str(template, "tile").expect("template tile");
        let action = as_str(template, "action").expect("template action");
        let icon = as_str(template, "icon");
        for (id, title) in template_tiles(block) {
            let title = title.unwrap_or_default();
            let (href, resolved) = resolve_action(action, &id, None, None);
            tiles.push(side_tile_parts(
                if title.is_empty() { &id } else { &title },
                &title,
                icon.unwrap_or(&id),
                size,
                href,
                resolved,
            ));
        }
    }
    if !tiles.is_empty() {
        out.insert("tiles".into(), a(tiles));
    }
    Json::Object(out)
}

fn side_tile(item: &Value) -> Json {
    let name = as_str(item, "name").unwrap_or_default();
    let title = as_str(item, "title").unwrap_or_default();
    let icon = as_str(item, "icon").unwrap_or(name);
    let size = as_str(item, "tile").expect("side tile size");
    let (href, action) = tile_link(item);
    side_tile_parts(
        if title.is_empty() { name } else { title },
        title,
        icon,
        size,
        href,
        action,
    )
}

fn side_tile_parts(
    id: &str,
    title: &str,
    icon: &str,
    size: &str,
    href: Option<String>,
    action: Json,
) -> Json {
    o(vec![
        ("id", s(id)),
        ("title", s(title)),
        ("icon", s(&icon_url(icon))),
        ("size", s(size)),
        ("href", href.map(|h| s(&h)).unwrap_or(Json::Null)),
        ("action", action),
    ])
}

// ---------------------------------------------------------------------------
// page files
// ---------------------------------------------------------------------------

fn copyright() -> Json {
    s("© 老弟一号工作室 × [Berylsoft](//r.ldt.pc.wiki/r/poweredby-1)")
}

pub fn tool_page(major: &Value, category: &Value) -> Result<Json, String> {
    Ok(o(vec![
        ("kind", s("tool")),
        (
            "page",
            o(vec![
                ("title", s("LDTools - LaodiTeachTips")),
                ("brand", s("LDTools")),
            ]),
        ),
        ("board", board(major)),
        ("views", views(category)),
        (
            "footer",
            o(vec![
                ("copyright_md", copyright()),
                (
                    "links",
                    a(vec![
                        o(vec![("label_md", s("关于本站")), ("side", s("about"))]),
                        o(vec![
                            ("label_md", s("LDTools站点说明")),
                            ("side", s("ldtools-about")),
                        ]),
                    ]),
                ),
            ]),
        ),
    ]))
}

pub fn home_page(major: &Value, sides: &Value, public_sides: &Value) -> Result<Json, String> {
    let mut side_map = Map::new();
    for side in sides
        .as_seq()
        .into_iter()
        .flatten()
        .chain(public_sides.as_seq().into_iter().flatten())
    {
        side_map.insert(
            as_str(side, "name").expect("side name").to_string(),
            side_json(side),
        );
    }

    Ok(o(vec![
        ("kind", s("home")),
        (
            "page",
            o(vec![
                ("title", s("LaodiTeachTips")),
                ("brand", s("LaodiTeachTips")),
            ]),
        ),
        ("board", board(major)),
        ("sides", Json::Object(side_map)),
        (
            "footer",
            o(vec![
                ("copyright_md", copyright()),
                (
                    "links",
                    a(vec![o(vec![
                        ("label_md", s("关于本站/源代码")),
                        ("side", s("about")),
                    ])]),
                ),
            ]),
        ),
    ]))
}

fn classic_node(raw: &Value, in_list: bool) -> Result<Json, String> {
    let kind = as_str(raw, "type").expect("classic node type");
    match kind {
        "button" => {
            let mut node = o(vec![
                ("type", s("button")),
                ("text", s(as_str(raw, "text").expect("button text"))),
            ]);
            if let Some(target) = as_str(raw, "target") {
                node.as_object_mut()
                    .unwrap()
                    .insert("target".into(), s(target));
            }
            Ok(node)
        }
        "text" => {
            let mut node = o(vec![
                ("type", s("text")),
                ("text", s(as_str(raw, "text").expect("text body"))),
            ]);
            if get_live(raw, "footer")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                node.as_object_mut()
                    .unwrap()
                    .insert("footer".into(), Json::Bool(true));
            }
            if get_live(raw, "notice")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                node.as_object_mut()
                    .unwrap()
                    .insert("notice".into(), Json::Bool(true));
            }
            Ok(node)
        }
        "list" => {
            if in_list {
                return Err(format!(
                    "no recursive lists: {}",
                    as_str(raw, "id").unwrap_or("?")
                ));
            }
            let content = seq(raw, "content");
            let children = content
                .iter()
                .map(|child| classic_node(child, true))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(o(vec![
                ("type", s("list")),
                ("id", s(as_str(raw, "id").expect("list id"))),
                ("text", s(as_str(raw, "text").expect("list text"))),
                ("content", a(children)),
            ]))
        }
        other => Err(format!("unknown classic node type: {other}")),
    }
}

pub fn classic_page(root: &Value) -> Result<Json, String> {
    let nodes = root
        .as_seq()
        .expect("classic is a list")
        .iter()
        .map(|node| classic_node(node, false))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(o(vec![
        ("kind", s("classic")),
        ("title", s("LaodiTeachTips")),
        ("nodes", a(nodes)),
    ]))
}

pub fn plain_page(plain: &Value) -> Result<Json, String> {
    let intro = get(plain, "intro").expect("plain.intro");
    Ok(o(vec![
        ("title", s(as_str(plain, "title").expect("plain title"))),
        (
            "intro",
            o(vec![
                ("title", s(as_str(intro, "title").expect("intro title"))),
                ("text_md", s(as_str(intro, "text").expect("intro text"))),
            ]),
        ),
    ]))
}
