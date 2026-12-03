/**
 * Content IR v1 — the shape the frontend renders and the data processor must
 * eventually reproduce.
 *
 * Rules:
 *  - one shared `Content`; page files only carry layout and reference ids;
 *  - `lists` unifies tool groups and categories (`kind` discriminates);
 *  - `group_order` is the plain page's document order and **includes hidden
 *    groups** (hidden = no tile board entry, but still searchable and still a
 *    section on the plain page);
 *  - rich text is Markdown, in `*_md` fields;
 *  - every key is snake_case.
 */

export type LinkIcon = "link" | "download";
export type LinkRoute = "r" | "r2" | "mirror";

export interface Link {
  /** Fully resolved URL. */
  href: string;
  /** Markdown label; may contain `**bold**`. */
  label_md: string;
  icon: LinkIcon;
  route: LinkRoute;
  /** Resource name, shown as the internal name next to the link. */
  target: string;
}

export interface Tool {
  id: string;
  title: string;
  description_md: string;
  notice_md: string | null;
  links: Link[];
  /** `icon` override from the source data (already a full URL). */
  icon?: string;
  /** `no_icon`: render the row without an icon plate. */
  no_icon?: boolean;
  /** Render the link list as a 3-column tile matrix (`templated_tiles`). */
  link_layout?: "tiles";
  /** `icon_type: tool` — matrix icons live under `icon-tool/`, not `icon/`. */
  tile_icon_type?: "tool";
}

export type ListKind = "group" | "category";

/**
 * One list of tools. Groups are rendered as sections (plain) or drawers
 * (graphical); categories are only ever drawers.
 */
export interface ToolList {
  kind: ListKind;
  title: string;
  /** The group is presented as a single tool (title not repeated). */
  single?: boolean;
  /** Hidden from the tile board, still present in `group_order` and search. */
  hidden?: boolean;
  /** Primary memberships, in order. */
  ids: string[];
  /** Cross-category memberships rendered inside this group. */
  cross?: string[];
  /** Cross memberships pinned to the top of this group. */
  cross_top?: string[];
  /** Per-tool note attached to a cross membership, in Markdown. */
  cross_notes?: Record<string, string>;
}

/** A tile shown inside a side panel: grey matrix, three units wide. */
export interface SideTile {
  title: string;
  icon: string | null;
  href: string | null;
  size: TileSize;
  action: TileAction;
}

export interface Side {
  title: string;
  text_md?: string;
  tiles?: SideTile[];
}

export interface Content {
  lists: Record<string, ToolList>;
  /** Plain page document order; includes hidden groups. */
  group_order: string[];
  tools: Record<string, Tool>;
  /** Search index: "title + keywords" → tool id (legacy behaviour). */
  search: { text: string; tool: string }[];
  sides: Record<string, Side>;
}

export type TileActionKind = "tool" | "category" | "side" | "none" | "link";

export interface TileAction {
  kind: TileActionKind;
  target?: string;
}

/** Anything that renders as a tile or a category row. */
export interface TileLike {
  title: string;
  icon: string | null;
  /** Set when the entry navigates (e.g. 返回主站 → //ldt.pc.wiki/). */
  href?: string | null;
  action: TileAction;
}

export type TileSize = "small" | "wide" | "large";

export interface Tile extends TileLike {
  id: string;
  size: TileSize;
}

export interface BoardGroup {
  /** Omitted on pages whose columns have no captions (LDTstore home). */
  title?: string;
  tiles: Tile[];
}

export interface CategoryTab {
  title: string;
  groups: { title: string; items: TileLike[] }[];
}

export interface PageTool {
  kind: "tool";
  page: AppPage;
  board: BoardGroup[];
  views: { tool: CategoryTab; link: CategoryTab };
  footer: Footer;
}

/** Page chrome shared by every page that uses the app bundle. */
/** Registration record rendered into the page footer. */
export interface Icp {
  text: string;
  href: string;
}

export interface AppPage {
  /** Document title. */
  title: string;
  /** Label next to the logo in the header. */
  brand: string;
}

export interface FooterLink {
  label_md: string;
  /** Opens a side panel (tool / home pages). */
  side?: string;
  /** Plain link (pages with no JavaScript, e.g. classic). */
  href?: string;
}

export interface Footer {
  copyright_md: string;
  links: FooterLink[];
}

/** Runtime payload for the LDTstore home page (no tool lists, no search). */
export interface PageHome {
  kind: "home";
  page: AppPage;
  board: BoardGroup[];
  sides: Record<string, Side>;
  footer: Footer;
}

export interface PagePlain {
  title: string;
  intro: { title: string; text_md: string };
}

/**
 * Classic page nodes.
 *
 * Derived from the original compiler (`ldtstore/build/build.ts`). Two deliberate
 * differences are recorded there and here:
 *  - `text.footer` is **optional** (it used to be required);
 *  - a list's content is `(ClassicButton | ClassicText)[]` — **lists never
 *    nest**, so the restriction is part of the type, not just a runtime check.
 */
export interface ClassicButton {
  type: "button";
  text: string;
  /** Omitted (or null in the source) renders a button that goes nowhere. */
  target?: string;
}

export interface ClassicText {
  type: "text";
  text: string;
  /** Small print inside a list; was a required field in the original schema. */
  footer?: boolean;
  /** Bold line under the page heading. */
  notice?: boolean;
}

export interface ClassicList {
  type: "list";
  id: string;
  text: string;
  /** Buttons and texts only: nesting lists is explicitly not allowed. */
  content: (ClassicButton | ClassicText)[];
}

export type ClassicNode = ClassicButton | ClassicText | ClassicList;

/** Fully static page for the legacy domain (no JavaScript at all). */
export interface PageClassic {
  kind: "classic";
  title: string;
  nodes: ClassicNode[];
}

/** What the tool page island fetches at runtime. */
export interface ToolRuntime extends Content, PageTool {
  kind: "tool";
}

/** Anything the shared island can render. */
export type AppRuntime = ToolRuntime | PageHome;
