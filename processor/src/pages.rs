//! Build the typed IR from the typed handlist model.

use indexmap::IndexMap;

use crate::ir;
use crate::model;

const ICON: &str = "//s0.ldt.pc.wiki/image/icon/";
const TOOL_ICON: &str = "//s0.ldt.pc.wiki/image/icon-tool/";
const R: &str = "//r.ldt.pc.wiki/r/";
const R2: &str = "//r.ldt.pc.wiki/r2/";
const MIRROR: &str = "//r.ldt.pc.wiki/mirror/";

fn icon_url(name: &str) -> String {
    format!("{ICON}{name}.webp")
}

fn tool_icon_url(name: &str) -> String {
    format!("{TOOL_ICON}{name}.webp")
}

fn router_url(action: &str, name: &str) -> String {
    match action {
        "r" => format!("{R}{name}/"),
        "r2" => format!("{R2}{name}/"),
        "mirror" => format!("{MIRROR}{name}/"),
        other => panic!("unknown route action: {other}"),
    }
}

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
    tools: Vec<&'a model::Tool>,
}

fn groups(groups: &[model::ToolGroup]) -> Vec<Group<'_>> {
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
    tools: &[model::ToolGroup],
    category: &model::Category,
    tool_sides: &[model::Side],
    public_sides: &[model::Side],
) -> Result<ir::Content, String> {
    let groups = groups(tools);
    let all_tools: Vec<&model::Tool> = groups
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
                if item.action != "category" {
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
                        .map(|t| t.to_string())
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
                    links: tool_links(tool)?,
                    icon: if no_icon {
                        None
                    } else {
                        Some(tool_icon_url(tool.icon.as_deref().unwrap_or(&tool.name)))
                    },
                    no_icon: no_icon.then_some(true),
                    link_layout: tool.templated_tiles.as_ref().map(|_| ir::LinkLayout::Tiles),
                    tile_icon_type: tool
                        .templated_tiles
                        .as_ref()
                        .and_then(|block| block.template.icon_type.as_deref())
                        .filter(|icon_type| *icon_type == "tool")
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
        "r" => format!("{R}{target}"),
        "r2" => format!("{R2}{target}"),
        "mirror" => format!("{MIRROR}{target}"),
        other => panic!("unknown route {other}"),
    };
    ir::Link {
        href,
        label_md: label.to_string(),
        icon,
        route: match route {
            "r" => ir::LinkRoute::R,
            "r2" => ir::LinkRoute::R2,
            _ => ir::LinkRoute::Mirror,
        },
        target: target.to_string(),
    }
}

fn website_label(title: &model::LinkTitle) -> Result<String, String> {
    match title {
        model::LinkTitle::Text(text) => Ok(text.clone()),
        model::LinkTitle::Type(1) => Ok("官方网站".into()),
        model::LinkTitle::Type(2) => Ok("首发链接".into()),
        model::LinkTitle::Type(3) => Ok("网页链接".into()),
        model::LinkTitle::Type(4) => Ok("**非官方**页面".into()),
        model::LinkTitle::Type(other) => Err(format!("unknown website link type: {other}")),
    }
}

fn tool_links(tool: &model::Tool) -> Result<Vec<ir::Link>, String> {
    let name = &tool.name;
    let mut links = Vec::new();
    if let Some(website) = &tool.website {
        links.push(link(
            "r2",
            name,
            &website_label(website)?,
            ir::LinkIcon::Link,
        ));
    }
    for (key, title) in tool.websites.iter().flatten() {
        links.push(link(
            "r2",
            &format!("{name}-{key}"),
            &website_label(title)?,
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
        links.push(link("mirror", name, "镜像下载", ir::LinkIcon::Download));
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
        let (route, icon) = match block.template.kind.as_deref() {
            Some("downloads") => ("mirror", ir::LinkIcon::Download),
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
    Ok(links)
}

/// A tile matrix lists ids (no captions) or id → caption pairs.
fn template_tiles(tiles: &model::TemplateTiles) -> Vec<(String, Option<String>)> {
    match tiles {
        model::TemplateTiles::Ids(ids) => ids.iter().map(|id| (id.clone(), None)).collect(),
        model::TemplateTiles::Captions(map) => map
            .iter()
            .map(|(id, title)| (id.clone(), Some(title.clone())))
            .collect(),
    }
}

// ---------------------------------------------------------------------------
// board / category tabs
// ---------------------------------------------------------------------------

fn action_of(
    action: &str,
    name: &str,
    path: Option<&str>,
    subdomain: Option<&str>,
) -> (Option<String>, ir::TileAction) {
    let none = ir::TileAction {
        kind: ir::TileActionKind::None,
        target: None,
    };
    let target = |kind| ir::TileAction {
        kind,
        target: Some(name.to_string()),
    };
    match action {
        "r" | "r2" | "mirror" => (Some(router_url(action, name)), none),
        "path" => (
            Some(path.expect("path action needs a path").to_string()),
            none,
        ),
        "subdomain" => (
            Some(format!(
                "//{}.pc.wiki/",
                subdomain.expect("subdomain action needs a subdomain")
            )),
            none,
        ),
        "side" => (None, target(ir::TileActionKind::Side)),
        "tool" => (None, target(ir::TileActionKind::Tool)),
        "category" => (None, target(ir::TileActionKind::Category)),
        _ => (None, none),
    }
}

fn tile_action(tile: &model::Tile) -> (Option<String>, ir::TileAction) {
    action_of(
        &tile.action,
        tile.name.as_deref().unwrap_or_default(),
        tile.path.as_deref(),
        tile.subdomain.as_deref(),
    )
}

fn board_tile(tile: &model::Tile) -> ir::Tile {
    let title = tile.title.clone().unwrap_or_default();
    let name = tile.name.clone().unwrap_or_else(|| title.clone());
    let (href, action) = tile_action(tile);
    ir::Tile {
        id: title.clone(),
        title,
        icon: Some(icon_url(tile.icon.as_deref().unwrap_or(&name))),
        size: tile_size(&tile.tile),
        href,
        action,
    }
}

fn board(groups: &[model::TileGroup]) -> Vec<ir::BoardGroup> {
    groups
        .iter()
        .map(|group| ir::BoardGroup {
            title: group.title.clone(),
            tiles: group.tiles.iter().map(board_tile).collect(),
        })
        .collect()
}

fn tile_size(value: &str) -> ir::TileSize {
    match value {
        "small" => ir::TileSize::Small,
        "wide" => ir::TileSize::Wide,
        "large" => ir::TileSize::Large,
        other => panic!("unknown tile size: {other}"),
    }
}

fn category_item(item: &model::CategoryItem) -> ir::TileLike {
    let title = item.title.clone();
    let name = item.name.clone().unwrap_or_else(|| title.clone());
    let (href, action) = action_of(&item.action, &name, None, item.subdomain.as_deref());
    ir::TileLike {
        title,
        icon: Some(icon_url(item.icon.as_deref().unwrap_or(&name))),
        href,
        action,
    }
}

fn category_tab(tab: &model::CategoryTab) -> ir::CategoryTab {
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

fn views(category: &model::Category) -> IndexMap<String, ir::CategoryTab> {
    let mut out = IndexMap::new();
    out.insert("tool".into(), category_tab(&category.tool));
    out.insert("link".into(), category_tab(&category.link));
    out
}

// ---------------------------------------------------------------------------
// sides
// ---------------------------------------------------------------------------

fn side_ir(side: &model::Side) -> ir::Side {
    let mut tiles: Vec<ir::SideTile> = side.tiles.iter().flatten().map(side_tile).collect();
    if let Some(block) = &side.templated_tiles {
        let template = &block.template;
        for (id, title) in template_tiles(&block.tiles) {
            let title = title.unwrap_or_default();
            let (href, action) = action_of(&template.action, &id, None, None);
            tiles.push(ir::SideTile {
                id: if title.is_empty() {
                    id.clone()
                } else {
                    title.clone()
                },
                title,
                icon: Some(icon_url(template.icon.as_deref().unwrap_or(&id))),
                size: tile_size(&template.tile),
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

fn side_tile(tile: &model::SideTile) -> ir::SideTile {
    let title = tile.title.clone().unwrap_or_default();
    let name = tile.name.as_deref().unwrap_or_default();
    let (href, action) = action_of(
        &tile.action,
        name,
        tile.path.as_deref(),
        tile.subdomain.as_deref(),
    );
    ir::SideTile {
        id: if title.is_empty() {
            name.to_string()
        } else {
            title.clone()
        },
        title,
        icon: Some(icon_url(tile.icon.as_deref().unwrap_or(name))),
        size: tile_size(&tile.tile),
        href,
        action,
    }
}

// ---------------------------------------------------------------------------
// pages
// ---------------------------------------------------------------------------

const COPYRIGHT: &str = "© 老弟一号工作室 × [Berylsoft](//r.ldt.pc.wiki/r/poweredby-1)";

fn footer(copyright: &str, links: Vec<ir::FooterLink>) -> ir::Footer {
    ir::Footer {
        copyright_md: copyright.to_string(),
        links,
    }
}

pub fn tool_page(
    major: &[model::TileGroup],
    category: &model::Category,
) -> Result<ir::PageTool, String> {
    Ok(ir::PageTool {
        kind: ir::ToolPageKind::Tool,
        page: ir::AppPage {
            title: "LDTools - LaodiTeachTips".into(),
            brand: "LDTools".into(),
        },
        board: board(major),
        views: views(category),
        footer: footer(
            COPYRIGHT,
            vec![
                ir::FooterLink {
                    label_md: "关于本站".into(),
                    side: Some("about".into()),
                    href: None,
                },
                ir::FooterLink {
                    label_md: "LDTools站点说明".into(),
                    side: Some("ldtools-about".into()),
                    href: None,
                },
            ],
        ),
    })
}

pub fn home_page(
    major: &[model::TileGroup],
    sides: &[model::Side],
    public_sides: &[model::Side],
) -> Result<ir::PageHome, String> {
    let mut side_map = IndexMap::new();
    for side in sides.iter().chain(public_sides.iter()) {
        side_map.insert(side.name.clone(), side_ir(side));
    }
    Ok(ir::PageHome {
        kind: ir::HomePageKind::Home,
        page: ir::AppPage {
            title: "LaodiTeachTips".into(),
            brand: "LaodiTeachTips".into(),
        },
        board: board(major),
        sides: side_map,
        footer: footer(
            COPYRIGHT,
            vec![ir::FooterLink {
                label_md: "关于本站/源代码".into(),
                side: Some("about".into()),
                href: None,
            }],
        ),
    })
}

fn classic_node(node: &model::ClassicNode) -> ir::ClassicNode {
    match node {
        model::ClassicNode::Button { text, target } => ir::ClassicNode::Button(ir::ClassicButton {
            text: text.clone(),
            target: target.clone(),
        }),
        model::ClassicNode::Text {
            text,
            footer,
            notice,
        } => ir::ClassicNode::Text(ir::ClassicText {
            text: text.clone(),
            footer: *footer,
            notice: *notice,
        }),
        model::ClassicNode::List { id, text, content } => ir::ClassicNode::List(ir::ClassicList {
            id: id.clone(),
            text: text.clone(),
            content: content
                .iter()
                .map(|node| match node {
                    model::ClassicSubNode::Button { text, target } => {
                        ir::ClassicSubNode::Button(ir::ClassicButton {
                            text: text.clone(),
                            target: target.clone(),
                        })
                    }
                    model::ClassicSubNode::Text {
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
        }),
    }
}

pub fn classic_page(root: &[model::ClassicNode]) -> Result<ir::PageClassic, String> {
    Ok(ir::PageClassic {
        kind: ir::ClassicPageKind::Classic,
        title: "LaodiTeachTips".into(),
        nodes: root.iter().map(classic_node).collect(),
    })
}

pub fn plain_page(plain: &model::PlainPage) -> Result<ir::PagePlain, String> {
    Ok(ir::PagePlain {
        title: plain.title.clone(),
        intro: ir::PlainIntro {
            title: plain.intro.title.clone(),
            text_md: plain.intro.text.clone(),
        },
    })
}
