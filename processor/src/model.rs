//! Typed model of the authored handlist data.
//!
//! This is the single source of truth for the input shape: the processor
//! deserializes into these types, and `--schema` derives the JSON Schema used by
//! `handlist check --schema` from the same definitions.

use indexmap::IndexMap;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_repr::Deserialize_repr;

pub use crate::public::TileSize;

/// What a tile does when clicked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum TileAction {
    R,
    R2,
    Mirror,
    Path,
    Subdomain,
    Side,
    Tool,
    Category,
    None,
}

/// Mirror availability, as authored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum MirrorType {
    Active,
    Locked,
    Synced,
}

/// Where a tile matrix keeps its icons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum IconType {
    Tool,
}

/// What a tile matrix links to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum TemplateKind {
    Websites,
    Downloads,
}

// ---------------------------------------------------------------------------
// tool pages
// ---------------------------------------------------------------------------

/// One entry of `tool/major.handlist`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct Tile {
    pub tile: TileSize,
    pub action: TileAction,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub subdomain: Option<String>,
}

/// A board group; entries without a title have no caption.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct TileGroup {
    #[serde(default)]
    pub title: Option<String>,
    pub tiles: Vec<Tile>,
}

/// One tool in `tool/tools.handlist`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct Tool {
    pub name: String,
    pub title: String,
    #[serde(default)]
    pub no_icon: Option<bool>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub notice: Option<String>,
    #[serde(default)]
    pub category: Option<Vec<String>>,
    #[serde(default)]
    pub cross: Option<Vec<String>>,
    #[serde(default)]
    pub cross_top: Option<Vec<String>>,
    #[serde(default)]
    pub keywords: Option<String>,
    #[serde(default)]
    pub cross_notice: Option<IndexMap<String, String>>,
    #[serde(default)]
    pub website: Option<LinkTitle>,
    #[serde(default)]
    pub websites: Option<IndexMap<String, LinkTitle>>,
    #[serde(default)]
    pub downloads: Option<IndexMap<String, String>>,
    #[serde(default)]
    pub mirror: Option<MirrorType>,
    #[serde(default)]
    pub mirrors: Option<IndexMap<String, String>>,
    #[serde(default)]
    pub templated_tiles: Option<TemplatedTiles>,
}

/// A tool group; a group without a `name` is presented as its single tool.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ToolGroup {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub cross_notice: Option<String>,
    #[serde(default)]
    pub no_icon: Option<bool>,
    #[serde(default)]
    pub list: Vec<Tool>,
}

/// Predefined link titles, authored as the integers 1-4.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize_repr)]
#[repr(u8)]
pub enum LinkTitleType {
    Official = 1,
    Link = 2,
    PageLink = 3,
    Unofficial = 4,
}

// integer enum: the schema has to say 1-4, not the derived string form
impl JsonSchema for LinkTitleType {
    fn schema_name() -> String {
        "LinkTitleType".to_owned()
    }

    fn json_schema(_: &mut schemars::gen::SchemaGenerator) -> schemars::schema::Schema {
        schemars::schema::SchemaObject {
            instance_type: Some(schemars::schema::InstanceType::Integer.into()),
            enum_values: Some(vec![1.into(), 2.into(), 3.into(), 4.into()]),
            ..Default::default()
        }
        .into()
    }
}

/// `website` / `websites` values: a predefined link type or free text.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum LinkTitle {
    Type(LinkTitleType),
    Text(String),
}

/// A tool's or panel's tile matrix.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct TemplatedTiles {
    pub template: TileTemplate,
    pub tiles: TemplateTiles,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct TileTemplate {
    pub tile: TileSize,
    pub action: TileAction,
    #[serde(default)]
    pub icon: Option<String>,
    /// `tool` means the icons live under `icon-tool/`
    #[serde(default)]
    pub icon_type: Option<IconType>,
    /// `websites` (default) or `downloads`
    #[serde(default)]
    pub kind: Option<TemplateKind>,
}

/// Either a list of ids (no captions) or a map of id → caption.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum TemplateTiles {
    Ids(Vec<String>),
    Captions(IndexMap<String, String>),
}

/// One panel in `tool/sides.handlist` or `home/sides.handlist`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct Side {
    pub name: String,
    pub title: String,
    #[serde(default)]
    pub text: Option<String>,
    /// Small-text styling hint; not consumed yet.
    #[serde(default)]
    #[allow(dead_code)]
    pub text_small: Option<bool>,
    #[serde(default)]
    pub tiles: Option<Vec<SideTile>>,
    #[serde(default)]
    pub templated_tiles: Option<TemplatedTiles>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SideTile {
    pub tile: TileSize,
    pub action: TileAction,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub subdomain: Option<String>,
}

/// `tool/category.handlist`: the two tabs of the category view.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct Category {
    pub tool: CategoryTab,
    pub link: CategoryTab,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CategoryTab {
    pub title: String,
    pub content: Vec<CategoryGroup>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CategoryGroup {
    pub title: String,
    pub content: Vec<CategoryItem>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CategoryItem {
    #[serde(default)]
    pub name: Option<String>,
    pub title: String,
    pub action: TileAction,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub subdomain: Option<String>,
}

// ---------------------------------------------------------------------------
// shared constants and page configuration
// ---------------------------------------------------------------------------

/// `public/consts.handlist`: copyright, URL prefixes and link labels.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct Consts {
    pub copyright: String,
    pub routes: Vec<Route>,
    pub link_titles: Vec<LinkTitleLabel>,
    pub mirror_title: String,
}

/// One `routes:` entry; the lists keep the authored order.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Route {
    Icon { icon: String },
    ToolIcon { tool_icon: String },
    R { r: String },
    R2 { r2: String },
    Mirror { mirror: String },
}

impl Route {
    pub fn key(&self) -> &'static str {
        match self {
            Route::Icon { .. } => "icon",
            Route::ToolIcon { .. } => "tool_icon",
            Route::R { .. } => "r",
            Route::R2 { .. } => "r2",
            Route::Mirror { .. } => "mirror",
        }
    }

    pub fn value(&self) -> &str {
        match self {
            Route::Icon { icon } => icon,
            Route::ToolIcon { tool_icon } => tool_icon,
            Route::R { r } => r,
            Route::R2 { r2 } => r2,
            Route::Mirror { mirror } => mirror,
        }
    }
}

/// One `link_titles:` entry, keyed by the link title variant.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum LinkTitleLabel {
    Official { official: String },
    Link { link: String },
    PageLink { page_link: String },
    Unofficial { unofficial: String },
}

impl LinkTitleLabel {
    pub fn key(&self) -> &'static str {
        match self {
            LinkTitleLabel::Official { .. } => "official",
            LinkTitleLabel::Link { .. } => "link",
            LinkTitleLabel::PageLink { .. } => "page_link",
            LinkTitleLabel::Unofficial { .. } => "unofficial",
        }
    }

    pub fn value(&self) -> &str {
        match self {
            LinkTitleLabel::Official { official } => official,
            LinkTitleLabel::Link { link } => link,
            LinkTitleLabel::PageLink { page_link } => page_link,
            LinkTitleLabel::Unofficial { unofficial } => unofficial,
        }
    }
}

impl LinkTitleType {
    /// The key used by `public/consts.handlist` for this title.
    pub fn key(self) -> &'static str {
        match self {
            LinkTitleType::Official => "official",
            LinkTitleType::Link => "link",
            LinkTitleType::PageLink => "page_link",
            LinkTitleType::Unofficial => "unofficial",
        }
    }
}

/// One `public/footer.handlist` or page `footer:` entry.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct FooterItem {
    pub text: String,
    pub action: FooterAction,
    pub target: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum FooterAction {
    Side,
    Href,
}

/// One `pages/*.handlist`: the page title and its extra footer entries.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct PageConfig {
    pub title: Vec<PageTitle>,
    #[serde(default)]
    pub footer: Option<Vec<FooterItem>>,
}

/// `title:` is authored as a list of single-key entries.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum PageTitle {
    Page { page: String },
    Bar { bar: String },
}

impl PageConfig {
    pub fn page_title(&self) -> &str {
        self.title
            .iter()
            .find_map(|title| match title {
                PageTitle::Page { page } => Some(page.as_str()),
                PageTitle::Bar { .. } => None,
            })
            .expect("page config needs a `page` title")
    }

    pub fn bar_title(&self) -> &str {
        self.title
            .iter()
            .find_map(|title| match title {
                PageTitle::Bar { bar } => Some(bar.as_str()),
                PageTitle::Page { .. } => None,
            })
            .expect("page config needs a `bar` title")
    }
}

// ---------------------------------------------------------------------------
// plain page
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize, JsonSchema)]
pub struct PlainPage {
    pub title: String,
    pub intro: PlainIntro,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct PlainIntro {
    pub title: String,
    pub text: String,
}

// ---------------------------------------------------------------------------
// classic page
// ---------------------------------------------------------------------------

/// A root node of `legacy/classic.handlist`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ClassicNode {
    Button {
        text: String,
        #[serde(default)]
        target: Option<String>,
    },
    Text {
        text: String,
        #[serde(default)]
        footer: Option<bool>,
        #[serde(default)]
        notice: Option<bool>,
    },
    List {
        id: String,
        text: String,
        content: Vec<ClassicSubNode>,
    },
}

/// A list only contains buttons and texts: lists never nest, which the type
/// rules out (and the legacy compiler rejected at runtime).
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ClassicSubNode {
    Button {
        text: String,
        #[serde(default)]
        target: Option<String>,
    },
    Text {
        text: String,
        #[serde(default)]
        footer: Option<bool>,
        #[serde(default)]
        notice: Option<bool>,
    },
}
