/**
 * Provisional view model (v0) for the LDTools plain page.
 *
 * This file is the *draft interface* that the Rust data processor will have to
 * emit; it was derived from the golden snapshot (`snapshot/prod/tool/plain.html`)
 * by `tools/extract-plain-mock.py`, not invented. Expect it to grow when the
 * graphical pages are designed (categories, search index, tiles, ...).
 *
 * Design rules for the eventual IR:
 *  - no `Option`-shaped fields that the UI has to reinterpret: use `null`;
 *  - no untagged unions: every variant carries a literal discriminant;
 *  - no maps where order is meaningful: order is array order;
 *  - every URL is already resolved: the UI never concatenates URL fragments.
 *
 * Once the Rust side exists, these declarations are replaced by `ts-rs` output
 * and this file becomes a re-export.
 */

/** What a link points at, which decides its icon. */
export type LinkIcon = "link" | "download";

/** The URL scheme segment, kept because it is shown to the reader verbatim. */
export type LinkRoute = "r" | "r2" | "mirror";

export interface Link {
  /** Fully resolved, absolute or protocol-relative URL. */
  href: string;
  /** Rich text: may contain inline markup such as `<b>`. */
  label: string;
  icon: LinkIcon;
  route: LinkRoute;
  /** The resource name, shown next to the route so links can be typed by hand. */
  target: string;
}

/** A tile in a tool's `websites_tile` matrix (rendered 3-up inside a detail). */
export interface ToolTile {
  href: string;
  title: string;
  icon: string | null;
}

export interface Tool {
  id: string;
  title: string;
  /** Rich text. Empty string when the tool has no description yet. */
  description: string;
  /** Rich text, or `null`. */
  notice: string | null;
  links: Link[];
  /** `no_icon` in the source data: render the row without an icon plate. */
  noIcon?: boolean;
  /** `icon` in the source data: overrides the icon file name. */
  icon?: string;
  /** `websites_tile` in the source data: a 3-column tile matrix in the detail. */
  tiles?: ToolTile[];
}

/** A side panel ("说明", "关于本站"): prerendered rich text. */
export interface Side {
  title: string;
  text: string;
}

export type ItemRole = "primary" | "cross" | "cross-top";

export interface SectionItem {
  /** Key into `PlainContent.tools`. */
  tool: string;
  role: ItemRole;
  /** Rich text shown after the tool: the note attached to a cross reference. */
  note: string | null;
}

export interface Section {
  id: string;
  title: string;
  /** `single`: the section *is* one tool, so its title is not repeated. */
  kind: "single" | "section";
  items: SectionItem[];
}

export interface TocEntry {
  id: string;
  title: string;
}

export interface PlainContent {
  page: {
    title: string;
    intro: { title: string; body: string };
  };
  toc: TocEntry[];
  sections: Section[];
  tools: Record<string, Tool>;
}

/* ------------------------------------------------------------------ *
 * Tool page (main screen + "all apps") — provisional, same rules as above.
 * ------------------------------------------------------------------ */

/**
 * Tile footprint in board units, as specified by the design slide:
 * `small` = 1x1, `wide` = 2x1, `large` = 2x2.
 */
export type TileSize = "small" | "wide" | "large";

export interface TileAction {
  /**
   * `tool`: open the tool sheet; `category`: open a category sheet;
   * `side`: open a text panel; `link`: navigate (`href`); `none`: inert.
   */
  kind: "tool" | "category" | "side" | "link" | "none";
  /** Tool id / category id, when the action needs one. */
  target?: string;
}

/** Anything that renders as a tile or a chip. */
export interface TileLike {
  title: string;
  icon: string | null;
  /** Set when the entry navigates (e.g. 返回主站 → //ldt.pc.wiki/). */
  href?: string | null;
  action: TileAction;
}

export interface Tile extends TileLike {
  /** Internal name; empty for pure links. */
  id: string;
  size: TileSize;
  /** Set when the tile navigates instead of opening a sheet. */
  href: string | null;
}

export interface TileGroup {
  title: string;
  tiles: Tile[];
}

export interface CategoryGroup {
  title: string;
  items: TileLike[];
}

export interface CategoryTab {
  title: string;
  groups: CategoryGroup[];
}

/**
 * A tool group: what a tile with action `tool` opens. `single` groups skip the
 * list and open the tool itself; `cross` / `crossTop` are the cross-category
 * memberships described in docs/roadmap.md.
 */
export interface ToolGroupInfo {
  title: string;
  single: boolean;
  list: string[];
  cross: string[];
  crossTop: string[];
}

/** One labelled block of tiles on the board. */
export interface BoardGroup {
  title: string;
  tiles: Tile[];
}

export interface ToolPageContent {
  /** The board exactly as specified by the design slide. */
  board: BoardGroup[];
  /** Category shortcuts shown as chips. */
  categories: Tile[];
  views: { tool: CategoryTab; link: CategoryTab };
  /** Group id → membership, for the group sheet. */
  toolGroups: Record<string, ToolGroupInfo>;
  /** Category id → tool ids, for the category sheet. */
  categoryMembers: Record<string, string[]>;
  /** Category id → display title. */
  categoryTitles: Record<string, string>;
  /** Search index: "title + keywords" → tool id, as in the legacy page. */
  all: Record<string, string>;
  /** Side panels by id (`ldtools-about`, `about`). */
  sides: Record<string, Side>;
  /** Tool records, enriched with `noIcon` / `tiles`. */
  tools: Record<string, Tool>;
}
