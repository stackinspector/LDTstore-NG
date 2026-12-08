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
#[serde(deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
pub struct TileGroup {
    #[serde(default)]
    pub title: Option<String>,
    pub tiles: Vec<Tile>,
}

/// One tool in `tool/tools.handlist`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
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
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "LinkTitleType".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "integer",
            "enum": [1, 2, 3, 4]
        })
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
#[serde(deny_unknown_fields)]
pub struct TemplatedTiles {
    pub template: TileTemplate,
    pub tiles: TemplateTiles,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
pub struct Category {
    pub tool: CategoryTab,
    pub link: CategoryTab,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CategoryTab {
    pub title: String,
    pub content: Vec<CategoryGroup>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CategoryGroup {
    pub title: String,
    pub content: Vec<CategoryItem>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
pub struct Consts {
    pub copyright: String,
    /// Base URL for images (favicons, logos, wallpapers, icons).
    pub image_root: String,
    /// Base URL for the redirect routes (`r`, `r2`, `mirror`).
    pub redirect_root: String,
    pub link_titles: LinkTitles,
    pub mirror_title: String,
    pub icpreg: IcpReg,
    pub noscript: Noscript,
}

/// Registration records per domain, plus the common registration link.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct IcpReg {
    pub href: String,
    pub table: IndexMap<String, String>,
}

/// `<noscript>` texts, one per graphical page.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Noscript {
    pub home: String,
    pub tool: String,
}

/// Link labels from `public/consts.handlist`, keyed by the title variant.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LinkTitles {
    pub official: String,
    pub link: String,
    pub page_link: String,
    pub unofficial: String,
}

impl LinkTitles {
    pub fn get(&self, kind: LinkTitleType) -> &str {
        match kind {
            LinkTitleType::Official => &self.official,
            LinkTitleType::Link => &self.link,
            LinkTitleType::PageLink => &self.page_link,
            LinkTitleType::Unofficial => &self.unofficial,
        }
    }
}

/// `title:` of a page config: the document title and the heading text.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageTitles {
    pub page: String,
    pub bar: String,
}

/// One `public/footer.handlist` or page `footer:` entry.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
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

// ---------------------------------------------------------------------------
// build manifest (`public/build.handlist`)
// ---------------------------------------------------------------------------

/// The tar layout: one top-level directory per domain.
pub type BuildManifest = IndexMap<String, DomainBuild>;

/// One domain directory in the tar.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DomainBuild {
    /// URL path inside the domain -> page kind.
    #[serde(default)]
    pub page: IndexMap<String, PageKind>,
    /// Files copied from `<repo>/static/` into `<domain>/static/`.
    #[serde(default, rename = "static")]
    pub static_files: Vec<String>,
    /// URL path stem -> code bundle (`app` = `<stem>.css` + `<stem>.js`).
    #[serde(default)]
    pub code: IndexMap<String, CodeKind>,
    /// Runtime payload bundles: `app` = `<stem>/home.json` + `<stem>/tool.json`.
    #[serde(default)]
    pub data: IndexMap<String, DataKind>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum PageKind {
    Home,
    Tool,
    ToolPlain,
    Classic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum CodeKind {
    App,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum DataKind {
    App,
}

/// One `pages/*.handlist`: the page title and its extra footer entries.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageConfig {
    pub title: PageTitles,
    #[serde(default)]
    pub footer: Option<Vec<FooterItem>>,
}

// ---------------------------------------------------------------------------
// plain page
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlainPage {
    pub title: PageTitles,
    pub intro: PlainIntro,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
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
