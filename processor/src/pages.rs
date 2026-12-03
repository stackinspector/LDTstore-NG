//! Page builders: handlist values in, IR JSON out.
//!
//! Fixed-shape objects are written with `json!`; only the three keyed maps
//! (`lists`, `tools`, `sides`) and objects with optional fields are assembled
//! programmatically, because their shape genuinely depends on the data.

use std::collections::HashMap;

use handlist::Value;
use serde_json::{json, Map, Value as Json};

use crate::{
    as_str, entries, get, get_live, icon_url, route_url, seq, strings, text_of, tool_icon_url,
    MIRROR, R2,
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
            let id = match name {
                Some(name) => name.to_string(),
                None => as_str(first.expect("unnamed group has a tool"), "name")
                    .expect("tool name")
                    .to_string(),
            };
            let title = match as_str(group, "title") {
                Some(title) => title.to_string(),
                None => as_str(first.expect("unnamed group has a tool"), "title")
                    .expect("tool title")
                    .to_string(),
            };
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
                    .insert(name.to_string(), json!(rendered));
            }
        }
    }

    // groups in authored order, then categories sorted by id
    let mut lists = Map::new();
    let mut group_order = Vec::new();
    for group in &groups {
        let key = format!("group:{}", group.id);
        group_order.push(json!(key));
        lists.insert(
            key,
            json!({
                "kind": "group",
                "title": group.title,
                "single": group.single,
                "hidden": group.hidden,
                "ids": group.tools.iter().map(|t| json!(tool_name(t))).collect::<Vec<_>>(),
                "cross": cross
                    .remove(group.id.as_str())
                    .unwrap_or_default()
                    .into_iter()
                    .map(|n| json!(n))
                    .collect::<Vec<_>>(),
                "cross_top": cross_top
                    .remove(group.id.as_str())
                    .unwrap_or_default()
                    .into_iter()
                    .map(|n| json!(n))
                    .collect::<Vec<_>>(),
                "cross_notes": Json::Object(
                    cross_notes.remove(group.id.as_str()).unwrap_or_default()
                ),
            }),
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
            json!({
                "kind": "category",
                "title": title,
                "ids": members.iter().map(|m| json!(m)).collect::<Vec<_>>(),
            }),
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

            let mut record = json!({
                "id": name,
                "title": title,
                "description_md": as_str(tool, "description").unwrap_or_default(),
                "notice_md": as_str(tool, "notice"),
                "links": links,
            });
            if no_icon {
                record["no_icon"] = json!(true);
            } else {
                record["icon"] = json!(tool_icon_url(as_str(tool, "icon").unwrap_or(name)));
            }
            if let Some(layout) = layout {
                record["link_layout"] = json!(layout);
            }
            if let Some(icon_type) = icon_type {
                record["tile_icon_type"] = json!(icon_type);
            }
            tool_map.insert(name.to_string(), record);

            search.push((
                format!("{title}{}", as_str(tool, "keywords").unwrap_or_default()),
                name.to_string(),
            ));
        }
    }
    search.sort_by(|a, b| a.0.cmp(&b.0));

    let mut side_map = Map::new();
    for side in tool_sides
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

    Ok(json!({
        "lists": lists,
        "group_order": group_order,
        "tools": tool_map,
        "search": search
            .into_iter()
            .map(|(text, tool)| json!({ "text": text, "tool": tool }))
            .collect::<Vec<_>>(),
        "sides": side_map,
    }))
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
    json!({
        "href": href,
        "label_md": label,
        "icon": icon,
        "route": route,
        "target": target,
    })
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
        let (route, icon) = if as_str(template, "kind") == Some("downloads") {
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
        "r" | "r2" | "mirror" => (Some(route_url(action, name)), json!({ "kind": "none" })),
        "path" => (
            Some(path.expect("path action needs a path").to_string()),
            json!({ "kind": "none" }),
        ),
        "subdomain" => (
            Some(format!(
                "//{}.pc.wiki/",
                subdomain.expect("subdomain action needs a subdomain")
            )),
            json!({ "kind": "none" }),
        ),
        "side" | "tool" | "category" => (None, json!({ "kind": action, "target": name })),
        _ => (None, json!({ "kind": "none" })),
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
    let (href, action) = tile_link(item);
    json!({
        "id": title,
        "title": title,
        "icon": icon_url(as_str(item, "icon").unwrap_or(name)),
        "size": as_str(item, "tile").expect("tile size"),
        "href": href,
        "action": action,
    })
}

fn board(root: &Value) -> Json {
    root.as_seq()
        .expect("board is a list")
        .iter()
        .map(|group| {
            let mut block = json!({});
            // the title, when present, comes before the tiles
            if let Some(title) = as_str(group, "title") {
                block["title"] = json!(title);
            }
            block["tiles"] = Json::Array(seq(group, "tiles").iter().map(board_tile).collect());
            block
        })
        .collect::<Vec<_>>()
        .into()
}

fn view_item(item: &Value) -> Json {
    let title = as_str(item, "title").expect("item title");
    let name = as_str(item, "name").unwrap_or(title);
    let (href, action) = tile_link(item);
    json!({
        "title": title,
        "icon": icon_url(as_str(item, "icon").unwrap_or(name)),
        "href": href,
        "action": action,
    })
}

fn views(category: &Value) -> Json {
    let mut out = Map::new();
    for tab in ["tool", "link"] {
        let block = get(category, tab).expect("category tab");
        out.insert(
            tab.to_string(),
            json!({
                "title": as_str(block, "title").expect("tab title"),
                "groups": seq(block, "content")
                    .iter()
                    .map(|group| json!({
                        "title": as_str(group, "title").expect("group title"),
                        "items": seq(group, "content")
                            .iter()
                            .map(view_item)
                            .collect::<Vec<_>>(),
                    }))
                    .collect::<Vec<_>>(),
            }),
        );
    }
    Json::Object(out)
}

// ---------------------------------------------------------------------------
// sides
// ---------------------------------------------------------------------------

fn side_json(side: &Value) -> Json {
    let mut out = json!({ "title": as_str(side, "title").expect("side title") });
    if let Some(text) = as_str(side, "text") {
        out["text_md"] = json!(text);
    }

    let mut tiles: Vec<Json> = seq(side, "tiles").iter().map(side_tile).collect();
    if let Some(block) = get_live(side, "templated_tiles") {
        let template = get(block, "template").expect("templated_tiles.template");
        let size = as_str(template, "tile").expect("template tile");
        let action = as_str(template, "action").expect("template action");
        for (id, title) in template_tiles(block) {
            let title = title.unwrap_or_default();
            let (href, resolved) = resolve_action(action, &id, None, None);
            tiles.push(side_tile_parts(
                if title.is_empty() { &id } else { &title },
                &title,
                as_str(template, "icon").unwrap_or(&id),
                size,
                href,
                resolved,
            ));
        }
    }
    if !tiles.is_empty() {
        out["tiles"] = Json::Array(tiles);
    }
    out
}

fn side_tile(item: &Value) -> Json {
    let name = as_str(item, "name").unwrap_or_default();
    let title = as_str(item, "title").unwrap_or_default();
    let (href, action) = tile_link(item);
    side_tile_parts(
        if title.is_empty() { name } else { title },
        title,
        as_str(item, "icon").unwrap_or(name),
        as_str(item, "tile").expect("side tile size"),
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
    json!({
        "id": id,
        "title": title,
        "icon": icon_url(icon),
        "size": size,
        "href": href,
        "action": action,
    })
}

// ---------------------------------------------------------------------------
// page files
// ---------------------------------------------------------------------------

fn footer_links(pairs: &[(&str, &str, &str)]) -> Json {
    Json::Array(
        pairs
            .iter()
            .map(|(label, key, value)| {
                let mut link = json!({ "label_md": *label });
                link[*key] = json!(*value);
                link
            })
            .collect(),
    )
}

const COPYRIGHT: &str = "© 老弟一号工作室 × [Berylsoft](//r.ldt.pc.wiki/r/poweredby-1)";

pub fn tool_page(major: &Value, category: &Value) -> Result<Json, String> {
    Ok(json!({
        "kind": "tool",
        "page": { "title": "LDTools - LaodiTeachTips", "brand": "LDTools" },
        "board": board(major),
        "views": views(category),
        "footer": {
            "copyright_md": COPYRIGHT,
            "links": footer_links(&[
                ("关于本站", "side", "about"),
                ("LDTools站点说明", "side", "ldtools-about"),
            ]),
        },
    }))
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

    Ok(json!({
        "kind": "home",
        "page": { "title": "LaodiTeachTips", "brand": "LaodiTeachTips" },
        "board": board(major),
        "sides": side_map,
        "footer": {
            "copyright_md": COPYRIGHT,
            "links": footer_links(&[("关于本站/源代码", "side", "about")]),
        },
    }))
}

fn classic_node(raw: &Value, in_list: bool) -> Result<Json, String> {
    let kind = as_str(raw, "type").expect("classic node type");
    match kind {
        "button" => {
            let mut node = json!({
                "type": "button",
                "text": as_str(raw, "text").expect("button text"),
            });
            if let Some(target) = as_str(raw, "target") {
                node["target"] = json!(target);
            }
            Ok(node)
        }
        "text" => {
            let mut node = json!({
                "type": "text",
                "text": as_str(raw, "text").expect("text body"),
            });
            if get_live(raw, "footer")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                node["footer"] = json!(true);
            }
            if get_live(raw, "notice")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                node["notice"] = json!(true);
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
            let children = seq(raw, "content")
                .iter()
                .map(|child| classic_node(child, true))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(json!({
                "type": "list",
                "id": as_str(raw, "id").expect("list id"),
                "text": as_str(raw, "text").expect("list text"),
                "content": children,
            }))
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
    Ok(json!({
        "kind": "classic",
        "title": "LaodiTeachTips",
        "nodes": nodes,
    }))
}

pub fn plain_page(plain: &Value) -> Result<Json, String> {
    let intro = get(plain, "intro").expect("plain.intro");
    Ok(json!({
        "title": as_str(plain, "title").expect("plain title"),
        "intro": {
            "title": as_str(intro, "title").expect("intro title"),
            "text_md": as_str(intro, "text").expect("intro text"),
        },
    }))
}
