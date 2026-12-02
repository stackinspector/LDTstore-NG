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

/** A tile in a tool's `websites_tile` matrix. */
export interface ToolTile {
  href: string;
  title: string;
  icon: string | null;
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
  /** `websites_tile`: a 3-column tile matrix inside the detail. */
  tiles?: ToolTile[];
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
  layout: Layout;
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

/** Column width in tile units; the board packs groups into these columns. */
export interface Layout {
  column_width: number;
}

export interface FooterLink {
  label_md: string;
  side: string;
}

export interface Footer {
  copyright_md: string;
  links: FooterLink[];
}

/** Runtime payload for the LDTstore home page (no tool lists, no search). */
export interface PageHome {
  kind: "home";
  page: AppPage;
  layout: Layout;
  board: BoardGroup[];
  sides: Record<string, Side>;
  footer: Footer;
}

export interface PagePlain {
  title: string;
  intro: { title: string; text_md: string };
}

/** What the tool page island fetches at runtime. */
export interface ToolRuntime extends Content, PageTool {
  kind: "tool";
  page: AppPage;
  layout: Layout;
  footer: Footer;
}

/** Anything the shared island can render. */
export type AppRuntime = ToolRuntime | PageHome;
