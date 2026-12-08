//! Build the typed IR from the typed handlist model.

use indexmap::IndexMap;

use crate::consts as shared;
use crate::ir;
use crate::model::{FooterAction, FooterItem, LinkTitle, PageConfig};

// ---------------------------------------------------------------------------
// content
// ---------------------------------------------------------------------------

struct Group<'a> {
    id: String,
    title: String,
    single: bool,
    hidden: bool,
    no_icon: bool,
    cross_notice: Option<&'a str>,
    tools: Vec<&'a crate::model::Tool>,
}

fn groups(groups: &[crate::model::ToolGroup]) -> Vec<Group<'_>> {
    groups
        .iter()
        .map(|group| {
            let first = group.list.first();
            let id = match &group.name {
                Some(name) => name.clone(),
                None => first.expect("unnamed group has a tool").name.clone(),
            };
            let title = match &group.title {
                Some(title) => title.clone(),
                None => first.expect("unnamed group has a tool").title.clone(),
            };
            Group {
                hidden: id == "non-index",
                single: group.name.is_none() && group.list.len() == 1,
                no_icon: group.no_icon.unwrap_or(false),
                cross_notice: group.cross_notice.as_deref(),
                id,
                title,
                tools: group.list.iter().collect(),
            }
        })
        .collect()
}

pub fn content(
    tools: &[crate::model::ToolGroup],
    category: &crate::model::Category,
    tool_sides: &[crate::model::Side],
    public_sides: &[crate::model::Side],
) -> Result<ir::Content, String> {
    let groups = groups(tools);
    let all_tools: Vec<&crate::model::Tool> = groups
        .iter()
        .flat_map(|g| g.tools.iter().copied())
        .collect();

    let mut cross: IndexMap<&str, Vec<String>> = IndexMap::new();
    let mut cross_top: IndexMap<&str, Vec<String>> = IndexMap::new();
    let mut cross_notes: IndexMap<&str, IndexMap<String, String>> = IndexMap::new();
    for group in &groups {
        for tool in &group.tools {
            for target in tool.cross.iter().flatten() {
                cross.entry(target).or_default().push(tool.name.clone());
            }
            for target in tool.cross_top.iter().flatten() {
                cross_top.entry(target).or_default().push(tool.name.clone());
            }
            for (target, text) in tool.cross_notice.iter().flatten() {
                // the plain page bolded the target group's cross notice title
                let rendered = match groups
                    .iter()
                    .find(|g| g.id == *target)
                    .and_then(|g| g.cross_notice)
                {
                    Some(title) => format!("**{title}**\n{text}"),
                    None => text.clone(),
                };
                cross_notes
                    .entry(target)
                    .or_default()
                    .insert(tool.name.clone(), rendered);
            }
        }
    }

    let mut lists = IndexMap::new();
    let mut group_order = Vec::new();
    for group in &groups {
        let key = format!("group:{}", group.id);
        group_order.push(key.clone());
        lists.insert(
            key,
            ir::ToolList {
                kind: ir::ListKind::Group,
                title: group.title.clone(),
                single: Some(group.single),
                hidden: Some(group.hidden),
                ids: group.tools.iter().map(|t| t.name.clone()).collect(),
                cross: Some(cross.get(group.id.as_str()).cloned().unwrap_or_default()),
                cross_top: Some(
                    cross_top
                        .get(group.id.as_str())
                        .cloned()
                        .unwrap_or_default(),
                ),
                cross_notes: Some(
                    cross_notes
                        .get(group.id.as_str())
                        .cloned()
                        .unwrap_or_default(),
                ),
            },
        );
    }

    let mut category_titles: IndexMap<&str, &str> = IndexMap::new();
    for block in [&category.tool, &category.link] {
        for group in &block.content {
            for item in &group.content {
                if item.action != crate::model::TileAction::Category {
                    continue;
                }
                let name = item.name.as_deref().unwrap_or(&item.title);
                category_titles.entry(name).or_insert(&item.title);
            }
        }
    }
    let mut categories: Vec<(String, String, Vec<String>)> = Vec::new();
    for tool in &all_tools {
        for category_name in tool.category.iter().flatten() {
            match categories
                .iter_mut()
                .find(|(name, _, _)| name == category_name)
            {
                Some((_, _, members)) => members.push(tool.name.clone()),
                None => categories.push((
                    category_name.clone(),
                    category_titles
                        .get(category_name.as_str())
                        .copied()
                        .map(|t| t.to_owned())
                        .unwrap_or_else(|| category_name.clone()),
                    vec![tool.name.clone()],
                )),
            }
        }
    }
    categories.sort_by(|a, b| a.0.cmp(&b.0));
    for (id, title, members) in categories {
        lists.insert(
            format!("category:{id}"),
            ir::ToolList {
                kind: ir::ListKind::Category,
                title,
                single: None,
                hidden: None,
                ids: members,
                cross: None,
                cross_top: None,
                cross_notes: None,
            },
        );
    }

    let mut tool_map = IndexMap::new();
    let mut search = Vec::new();
    for group in &groups {
        for tool in &group.tools {
            let no_icon = group.no_icon || tool.no_icon.unwrap_or(false);
            tool_map.insert(
                tool.name.clone(),
                ir::Tool {
                    id: tool.name.clone(),
                    title: tool.title.clone(),
                    description_md: tool.description.clone().unwrap_or_default(),
                    notice_md: tool.notice.clone(),
                    links: tool_links(tool),
                    icon: if no_icon {
                        None
                    } else {
                        Some(shared::tool_icon_url(
                            tool.icon.as_deref().unwrap_or(&tool.name),
                        ))
                    },
                    no_icon: no_icon.then_some(true),
                    link_layout: tool.templated_tiles.as_ref().map(|_| ir::LinkLayout::Tiles),
                    tile_icon_type: tool
                        .templated_tiles
                        .as_ref()
                        .and_then(|block| block.template.icon_type)
                        .map(|_| ir::IconType::Tool),
                },
            );
            search.push(ir::SearchEntry {
                text: format!(
                    "{}{}",
                    tool.title,
                    tool.keywords.clone().unwrap_or_default()
                ),
                tool: tool.name.clone(),
            });
        }
    }
    search.sort_by(|a, b| a.text.cmp(&b.text));

    let mut sides = IndexMap::new();
    for side in tool_sides.iter().chain(public_sides.iter()) {
        sides.insert(side.name.clone(), side_ir(side));
    }

    Ok(ir::Content {
        lists,
        group_order,
        tools: tool_map,
        search,
        sides,
    })
}

// ---------------------------------------------------------------------------
// links
// ---------------------------------------------------------------------------

fn link(route: &str, target: &str, label: &str, icon: ir::LinkIcon) -> ir::Link {
    let href = match route {
        "r" => format!("{}{target}", shared::route_base("r")),
        "r2" => format!("{}{target}", shared::route_base("r2")),
        "mirror" => format!("{}{target}", shared::route_base("mirror")),
        other => panic!("unknown route {other}"),
    };
    ir::Link {
        href,
        label_md: label.to_owned(),
        icon,
        route: match route {
            "r" => ir::LinkRoute::R,
            "r2" => ir::LinkRoute::R2,
            _ => ir::LinkRoute::Mirror,
        },
        target: target.to_owned(),
    }
}

fn website_label(title: &LinkTitle) -> &str {
    match title {
        LinkTitle::Text(text) => text,
        LinkTitle::Type(kind) => shared::link_label(*kind),
    }
}

fn tool_links(tool: &crate::model::Tool) -> Vec<ir::Link> {
    let name = &tool.name;
    let mut links = Vec::new();
    if let Some(website) = &tool.website {
        links.push(link(
            "r2",
            name,
            website_label(website),
            ir::LinkIcon::Link,
        ));
    }
    for (key, title) in tool.websites.iter().flatten() {
        links.push(link(
            "r2",
            &format!("{name}-{key}"),
            website_label(title),
            ir::LinkIcon::Link,
        ));
    }
    for (key, title) in tool.downloads.iter().flatten() {
        links.push(link(
            "r2",
            &format!("{name}-d-{key}"),
            title,
            ir::LinkIcon::Download,
        ));
    }
    if tool.mirror.is_some() {
        links.push(link(
            "mirror",
            name,
            shared::mirror_title(),
            ir::LinkIcon::Download,
        ));
    }
    for (key, title) in tool.mirrors.iter().flatten() {
        links.push(link(
            "mirror",
            &format!("{name}-{key}"),
            title,
            ir::LinkIcon::Download,
        ));
    }

    if let Some(block) = &tool.templated_tiles {
        let (route, icon) = match block.template.kind {
            Some(crate::model::TemplateKind::Downloads) => ("mirror", ir::LinkIcon::Download),
            _ => ("r2", ir::LinkIcon::Link),
        };
        for (id, title) in template_tiles(&block.tiles) {
            links.push(link(
                route,
                &format!("{name}-{id}"),
                title.as_deref().unwrap_or(""),
                icon,
            ));
        }
    }
    links
}

/// A tile matrix lists ids (no captions) or id → caption pairs.
fn template_tiles(tiles: &crate::model::TemplateTiles) -> Vec<(String, Option<String>)> {
    match tiles {
        crate::model::TemplateTiles::Ids(ids) => ids.iter().map(|id| (id.clone(), None)).collect(),
        crate::model::TemplateTiles::Captions(map) => map
            .iter()
            .map(|(id, title)| (id.clone(), Some(title.clone())))
            .collect(),
    }
}

// ---------------------------------------------------------------------------
// board / category tabs
// ---------------------------------------------------------------------------

fn action_of(
    action: crate::model::TileAction,
    name: &str,
    path: Option<&str>,
    subdomain: Option<&str>,
) -> (Option<String>, ir::TileAction) {
    use crate::model::TileAction as In;
    let none = ir::TileAction {
        kind: ir::TileActionKind::None,
        target: None,
    };
    let target = |kind| ir::TileAction {
        kind,
        target: Some(name.to_owned()),
    };
    match action {
        In::R => (Some(shared::router_url("r", name)), none),
        In::R2 => (Some(shared::router_url("r2", name)), none),
        In::Mirror => (Some(shared::router_url("mirror", name)), none),
        In::Path => (
            Some(path.expect("path action needs a path").to_owned()),
            none,
        ),
        In::Subdomain => (
            Some(format!(
                "//{}.pc.wiki/",
                subdomain.expect("subdomain action needs a subdomain")
            )),
            none,
        ),
        In::Side => (None, target(ir::TileActionKind::Side)),
        In::Tool => (None, target(ir::TileActionKind::Tool)),
        In::Category => (None, target(ir::TileActionKind::Category)),
        In::None => (None, none),
    }
}

fn tile_action(tile: &crate::model::Tile) -> (Option<String>, ir::TileAction) {
    action_of(
        tile.action,
        tile.name.as_deref().unwrap_or_default(),
        tile.path.as_deref(),
        tile.subdomain.as_deref(),
    )
}

fn board_tile(tile: &crate::model::Tile) -> ir::Tile {
    let title = tile.title.clone().unwrap_or_default();
    let name = tile.name.clone().unwrap_or_else(|| title.clone());
    let (href, action) = tile_action(tile);
    ir::Tile {
        id: title.clone(),
        title,
        icon: Some(shared::icon_url(tile.icon.as_deref().unwrap_or(&name))),
        size: tile.tile,
        href,
        action,
    }
}

fn board(groups: &[crate::model::TileGroup]) -> Vec<ir::BoardGroup> {
    groups
        .iter()
        .map(|group| ir::BoardGroup {
            title: group.title.clone(),
            tiles: group.tiles.iter().map(board_tile).collect(),
        })
        .collect()
}

fn category_item(item: &crate::model::CategoryItem) -> ir::TileLike {
    let title = item.title.clone();
    let name = item.name.clone().unwrap_or_else(|| title.clone());
    let (href, action) = action_of(item.action, &name, None, item.subdomain.as_deref());
    ir::TileLike {
        title,
        icon: Some(shared::icon_url(item.icon.as_deref().unwrap_or(&name))),
        href,
        action,
    }
}

fn category_tab(tab: &crate::model::CategoryTab) -> ir::CategoryTab {
    ir::CategoryTab {
        title: tab.title.clone(),
        groups: tab
            .content
            .iter()
            .map(|group| ir::CategoryGroup {
                title: group.title.clone(),
                items: group.content.iter().map(category_item).collect(),
            })
            .collect(),
    }
}

fn views(category: &crate::model::Category) -> IndexMap<String, ir::CategoryTab> {
    let mut out = IndexMap::new();
    out.insert("tool".into(), category_tab(&category.tool));
    out.insert("link".into(), category_tab(&category.link));
    out
}

// ---------------------------------------------------------------------------
// sides
// ---------------------------------------------------------------------------

fn side_ir(side: &crate::model::Side) -> ir::Side {
    let mut tiles: Vec<ir::SideTile> = side.tiles.iter().flatten().map(side_tile).collect();
    if let Some(block) = &side.templated_tiles {
        let template = &block.template;
        for (id, title) in template_tiles(&block.tiles) {
            let title = title.unwrap_or_default();
            let (href, action) = action_of(template.action, &id, None, None);
            tiles.push(ir::SideTile {
                id: if title.is_empty() {
                    id.clone()
                } else {
                    title.clone()
                },
                title,
                icon: Some(shared::icon_url(template.icon.as_deref().unwrap_or(&id))),
                size: template.tile,
                href,
                action,
            });
        }
    }
    ir::Side {
        title: side.title.clone(),
        text_md: side.text.clone(),
        tiles: (!tiles.is_empty()).then_some(tiles),
    }
}

fn side_tile(tile: &crate::model::SideTile) -> ir::SideTile {
    let title = tile.title.clone().unwrap_or_default();
    let name = tile.name.as_deref().unwrap_or_default();
    let (href, action) = action_of(
        tile.action,
        name,
        tile.path.as_deref(),
        tile.subdomain.as_deref(),
    );
    ir::SideTile {
        id: if title.is_empty() {
            name.to_owned()
        } else {
            title.clone()
        },
        title,
        icon: Some(shared::icon_url(tile.icon.as_deref().unwrap_or(name))),
        size: tile.tile,
        href,
        action,
    }
}

// ---------------------------------------------------------------------------
// pages
// ---------------------------------------------------------------------------

fn footer(shared: &[FooterItem], page: Option<&Vec<FooterItem>>) -> ir::Footer {
    let links = shared
        .iter()
        .chain(page.into_iter().flatten())
        .map(|item| ir::FooterLink {
            label_md: item.text.clone(),
            side: (item.action == FooterAction::Side).then(|| item.target.clone()),
            href: (item.action == FooterAction::Href).then(|| item.target.clone()),
        })
        .collect();
    ir::Footer {
        copyright_md: shared::copyright().to_owned(),
        links,
    }
}

pub fn tool_page(
    major: &[crate::model::TileGroup],
    category: &crate::model::Category,
    config: &PageConfig,
    shared_footer: &[FooterItem],
) -> Result<ir::PageTool, String> {
    Ok(ir::PageTool {
        page: ir::AppPage {
            title: config.title.page.clone(),
            brand: config.title.bar.clone(),
        },
        board: board(major),
        views: views(category),
        footer: footer(shared_footer, config.footer.as_ref()),
    })
}

pub fn home_page(
    major: &[crate::model::TileGroup],
    sides: &[crate::model::Side],
    public_sides: &[crate::model::Side],
    config: &PageConfig,
    shared_footer: &[FooterItem],
) -> Result<ir::PageHome, String> {
    let mut side_map = IndexMap::new();
    for side in sides.iter().chain(public_sides.iter()) {
        side_map.insert(side.name.clone(), side_ir(side));
    }
    Ok(ir::PageHome {
        page: ir::AppPage {
            title: config.title.page.clone(),
            brand: config.title.bar.clone(),
        },
        board: board(major),
        sides: side_map,
        footer: footer(shared_footer, config.footer.as_ref()),
    })
}

fn classic_node(node: &crate::model::ClassicNode) -> ir::ClassicNode {
    match node {
        crate::model::ClassicNode::Button { text, target } => {
            ir::ClassicNode::Button(ir::ClassicButton {
                text: text.clone(),
                target: target.clone(),
            })
        }
        crate::model::ClassicNode::Text {
            text,
            footer,
            notice,
        } => ir::ClassicNode::Text(ir::ClassicText {
            text: text.clone(),
            footer: *footer,
            notice: *notice,
        }),
        crate::model::ClassicNode::List { id, text, content } => {
            ir::ClassicNode::List(ir::ClassicList {
                id: id.clone(),
                text: text.clone(),
                content: content
                    .iter()
                    .map(|node| match node {
                        crate::model::ClassicSubNode::Button { text, target } => {
                            ir::ClassicSubNode::Button(ir::ClassicButton {
                                text: text.clone(),
                                target: target.clone(),
                            })
                        }
                        crate::model::ClassicSubNode::Text {
                            text,
                            footer,
                            notice,
                        } => ir::ClassicSubNode::Text(ir::ClassicText {
                            text: text.clone(),
                            footer: *footer,
                            notice: *notice,
                        }),
                    })
                    .collect(),
            })
        }
    }
}

pub fn classic_page(root: &[crate::model::ClassicNode]) -> Result<ir::PageClassic, String> {
    Ok(ir::PageClassic {
        title: "LaodiTeachTips".into(),
        nodes: root.iter().map(classic_node).collect(),
    })
}

pub fn plain_page(plain: &crate::model::PlainPage) -> Result<ir::PagePlain, String> {
    Ok(ir::PagePlain {
        title: plain.title.page.clone(),
        bar: plain.title.bar.clone(),
        intro: ir::PlainIntro {
            title: plain.intro.title.clone(),
            text_md: plain.intro.text.clone(),
        },
    })
}
