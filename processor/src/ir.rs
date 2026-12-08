//! Typed content IR: the only place the JavaScript-facing shapes are defined.
//!
//! `serde` produces the JSON the processor writes; `ts-rs` exports
//! `frontend/src/types.ts` from the very same definitions
//! (`TS_RS_EXPORT_DIR=../frontend/src cargo test`).

use indexmap::IndexMap;

pub use crate::public::TileSize;
use serde::Serialize;
use ts_rs::TS;

const EXPORT: &str = "types.ts";

// ---------------------------------------------------------------------------
// tools
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, export_to = "types.ts")]
pub enum LinkIcon {
    Link,
    Download,
}

#[derive(Debug, Clone, Copy, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, export_to = "types.ts")]
pub enum LinkRoute {
    R,
    R2,
    Mirror,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct Link {
    pub label_md: String,
    pub icon: LinkIcon,
    pub route: LinkRoute,
    pub target: String,
}

#[derive(Debug, Clone, Copy, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, export_to = "types.ts")]
pub enum TileActionKind {
    /// Redirect routes: the frontend prepends `redirect_root`.
    R,
    R2,
    Mirror,
    /// `target` is the path to open.
    Path,
    /// `target` is the subdomain name (`//<target>.pc.wiki/`).
    Subdomain,
    Tool,
    Category,
    Side,
    None,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct TileAction {
    pub kind: TileActionKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub target: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, export_to = "types.ts")]
pub enum LinkLayout {
    Tiles,
}

#[derive(Debug, Clone, Copy, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, export_to = "types.ts")]
pub enum IconType {
    Tool,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct Tool {
    pub id: String,
    pub title: String,
    pub description_md: String,
    pub notice_md: Option<String>,
    pub links: Vec<Link>,
    /// Icon file name; the frontend prepends `image_root` + `icon-tool/`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub link_layout: Option<LinkLayout>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tile_icon_type: Option<IconType>,
}

// ---------------------------------------------------------------------------
// lists
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, export_to = "types.ts")]
pub enum ListKind {
    Group,
    Category,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct ToolList {
    pub kind: ListKind,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub single: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub hidden: Option<bool>,
    pub ids: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub cross: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub cross_top: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    #[ts(type = "Record<string, string>")]
    pub cross_notes: Option<IndexMap<String, String>>,
}

// ---------------------------------------------------------------------------
// panels
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct SideTile {
    pub id: String,
    pub title: String,
    /// Icon file name; the frontend prepends `image_root` + `icon/`.
    pub icon: String,
    pub size: TileSize,
    pub action: TileAction,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct Side {
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub text_md: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tiles: Option<Vec<SideTile>>,
}

// ---------------------------------------------------------------------------
// content
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct SearchEntry {
    pub text: String,
    pub tool: String,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct Content {
    #[ts(type = "Record<string, ToolList>")]
    pub lists: IndexMap<String, ToolList>,
    pub group_order: Vec<String>,
    #[ts(type = "Record<string, Tool>")]
    pub tools: IndexMap<String, Tool>,
    pub search: Vec<SearchEntry>,
    #[ts(type = "Record<string, Side>")]
    pub sides: IndexMap<String, Side>,
}

// ---------------------------------------------------------------------------
// boards and category tabs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct TileLike {
    pub title: String,
    /// Icon file name; the frontend prepends `image_root` + `icon/`.
    pub icon: String,
    pub action: TileAction,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct Tile {
    pub id: String,
    pub title: String,
    /// Icon file name; the frontend prepends `image_root` + `icon/`.
    pub icon: String,
    pub size: TileSize,
    pub action: TileAction,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct BoardGroup {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub title: Option<String>,
    pub tiles: Vec<Tile>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct CategoryGroup {
    pub title: String,
    pub items: Vec<TileLike>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct CategoryTab {
    pub title: String,
    pub groups: Vec<CategoryGroup>,
}

// ---------------------------------------------------------------------------
// site roots and the SSR protocol
// ---------------------------------------------------------------------------

/// The two URL roots the frontend prepends (`data/public/consts.handlist`).
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct SiteRoots {
    pub image: String,
    pub redirect: String,
}

/// One SSR job sent to `frontend/render.tsx` by the builder.
#[allow(clippy::large_enum_variant)] // serialization protocol, never stored in bulk
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "page", rename_all = "lowercase")]
#[ts(export, export_to = "types.ts")]
pub enum RenderJob {
    App {
        out: String,
        runtime: AppRuntime,
        icp: Option<Icp>,
        css_href: String,
        js_src: String,
        data_src: String,
        noscript: String,
    },
    Plain {
        out: String,
        content: Content,
        page_data: PagePlain,
        css: String,
        roots: SiteRoots,
    },
    Classic {
        out: String,
        page_data: PageClassic,
        icp: Option<Icp>,
        css: String,
        roots: SiteRoots,
    },
}

/// The payload written to the renderer's stdin.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct RenderInput {
    pub jobs: Vec<RenderJob>,
}

// ---------------------------------------------------------------------------
// build-time constants
// ---------------------------------------------------------------------------

/// Values the frontend build needs that never reach the browser.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct BuildConsts {
    pub icpreg: IcpReg,
    pub noscript: Noscript,
    pub roots: SiteRoots,
}

/// Registration records per domain, plus the common registration link.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct IcpReg {
    pub href: String,
    #[ts(type = "Record<string, string>")]
    pub table: IndexMap<String, String>,
}

/// `<noscript>` texts, one per graphical page.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct Noscript {
    pub home: String,
    pub tool: String,
}

// ---------------------------------------------------------------------------
// pages
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct AppPage {
    pub title: String,
    pub brand: String,
    /// `image_root` / `redirect_root` from `data/public/consts.handlist`.
    pub roots: SiteRoots,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct FooterLink {
    pub label_md: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub side: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub href: Option<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct Footer {
    pub copyright_md: String,
    pub links: Vec<FooterLink>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct PageTool {
    pub page: AppPage,
    pub board: Vec<BoardGroup>,
    #[ts(type = "Record<string, CategoryTab>")]
    pub views: IndexMap<String, CategoryTab>,
    pub footer: Footer,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct PageHome {
    pub page: AppPage,
    pub board: Vec<BoardGroup>,
    #[ts(type = "Record<string, Side>")]
    pub sides: IndexMap<String, Side>,
    pub footer: Footer,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct PagePlain {
    /// document title (`title.page`)
    pub title: String,
    /// heading text (`title.bar`)
    pub bar: String,
    pub intro: PlainIntro,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct PlainIntro {
    pub title: String,
    pub text_md: String,
}

/// Every page document; `kind` is the discriminant of this enum.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "kind", rename_all = "lowercase")]
#[ts(export, export_to = "types.ts")]
pub enum Page {
    Tool(PageTool),
    Home(PageHome),
    Classic(PageClassic),
    Plain(PagePlain),
}

/// What the tool page island fetches: page layout plus shared content.
#[allow(dead_code)] // exported to TS, built by the frontend
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct ToolRuntime {
    #[serde(flatten)]
    pub content: Content,
    #[serde(flatten)]
    pub page: PageTool,
}

#[allow(dead_code, clippy::large_enum_variant)]
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "kind", rename_all = "lowercase")]
#[ts(export, export_to = "types.ts")]
pub enum AppRuntime {
    Tool(ToolRuntime),
    Home(PageHome),
}

// ---------------------------------------------------------------------------
// classic
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct ClassicButton {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub target: Option<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct ClassicText {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub footer: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub notice: Option<bool>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "type", rename_all = "lowercase")]
#[ts(export, export_to = "types.ts")]
pub enum ClassicSubNode {
    Button(ClassicButton),
    Text(ClassicText),
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "type", rename_all = "lowercase")]
#[ts(export, export_to = "types.ts")]
pub enum ClassicNode {
    Button(ClassicButton),
    Text(ClassicText),
    List(ClassicList),
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct ClassicList {
    pub id: String,
    pub text: String,
    pub content: Vec<ClassicSubNode>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct PageClassic {
    pub title: String,
    pub nodes: Vec<ClassicNode>,
}

// ---------------------------------------------------------------------------
// build-time values that also appear in the frontend
// ---------------------------------------------------------------------------

/// Registration record baked into a page's footer.
#[allow(dead_code)] // exported to TS, built by the frontend
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "types.ts")]
pub struct Icp {
    pub text: String,
    pub href: String,
}

#[allow(dead_code)]
const _EXPORT_MARKER: &str = EXPORT;
