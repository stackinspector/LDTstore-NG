/**
 * The interactive part shared by the LDTools tool page and the LDTstore home
 * page: one bundle, two data payloads. `content.kind` selects the chrome — the
 * tool page has the tab bar, search and the settings gear, the home page is just
 * the board plus side panels.
 *
 * Rendered twice with the same props: by `renderToString` at build time and by
 * `hydrate` in the browser (the island fetches the same JSON).
 *
 * Vocabulary: a tile whose action is `tool` opens a **group** (a list of tools),
 * `category` opens a **category** (another list), `side` opens a **panel**
 * (text and/or tiles), and a **tool** is the leaf. A tool's detail expands *in
 * place* inside the list, as in the legacy page.
 */
import { useEffect, useRef, useState } from "preact/hooks";
import type {
  AppRuntime,
  CategoryTab,
  Icp,
  Side,
  SideTile,
  Tile,
  TileLike,
  Tool,
} from "../../../build/types.ts";
import { Markdown, MarkdownInline } from "../components/Markdown.tsx";
import {
  actionHref,
  iconUrl,
  linkHref,
  type Roots,
  subdomainUrl,
  toolIconUrl,
} from "../lib/urls.ts";
import { Icon } from "../components/Sprite.tsx";
import { hue, layoutBoard, packGroup } from "../lib/board.ts";

type View = "tiles" | "all";
type Tab = "tool" | "link";
type Sheet =
  | { kind: "tools"; title: string; ids: string[] }
  | { kind: "side"; side: Side }
  | { kind: "search" }
  | null;

const TABS: Tab[] = ["tool", "link"];

/** Coloured 128×128 icons live under a separate path from the white tile icons. */
function ToolPlate(props: { tool: Tool; roots: Roots }) {
  const src = toolIconUrl(props.roots, props.tool.icon ?? props.tool.id);
  return (
    <span class="tool-plate">
      <img src={src} alt="" loading="lazy" width={1} height={1} />
    </span>
  );
}

function TileCard(
  props: {
    tile: Tile;
    roots: Roots;
    style?: Record<string, string>;
    onOpen: (tile: Tile) => void;
  },
) {
  const { tile } = props;
  const className = `tile ${tile.size}`;
  const href = actionHref(props.roots, tile.action);
  const body = (
    <>
      <img class="tile-icon" src={iconUrl(props.roots, tile.icon)} alt="" loading="lazy" />
      <span class="tile-label">{tile.title}</span>
    </>
  );

  if (href) {
    return (
      <a class={className} style={props.style} href={href} target="_blank" rel="noopener">
        {body}
      </a>
    );
  }
  return (
    <button
      class={className}
      style={props.style}
      type="button"
      disabled={tile.action.kind === "none"}
      onClick={() => props.onOpen(tile)}
    >
      {body}
    </button>
  );
}

/** A side panel's tiles: the grey matrix, three units wide, sizes preserved. */
function SideTiles(props: { tiles: SideTile[]; roots: Roots }) {
  const tiles: Tile[] = props.tiles.map((tile, index) => ({
    ...tile,
    id: tile.title || `side-${index}`,
  }));
  const group = packGroup(undefined, tiles, 3);

  return (
    <div class="side-tiles">
      {group.cells.map((cell) => {
        const body = (
          <>
            <img src={iconUrl(props.roots, cell.tile.icon)} alt="" loading="lazy" />
            {cell.tile.title ? <span>{cell.tile.title}</span> : null}
          </>
        );
        const className = `side-tile${cell.tile.title ? "" : " notext"}`;
        const style = {
          gridColumn: `${cell.x + 1} / span ${cell.w}`,
          gridRow: `${cell.y + 1} / span ${cell.h}`,
        };
        const href = actionHref(props.roots, cell.tile.action);
        return href
          ? (
            <a
              key={cell.tile.id}
              class={className}
              style={style}
              href={href}
              target="_blank"
              rel="noopener"
            >
              {body}
            </a>
          )
          : <span key={cell.tile.id} class={className} style={style}>{body}</span>;
      })}
    </div>
  );
}

function Board(props: { content: AppRuntime; onOpen: (item: TileLike) => void; roots: Roots }) {
  const columns = layoutBoard(props.content.board);

  return (
    <div class="board">
      {columns.map((column) => (
        <div class="column">
          {column.groups.map((group) => (
            <section class="group">
              {group.title ? <h2 class="group-title">{group.title}</h2> : null}
              <div class="grid">
                {group.cells.map((cell) => (
                  <TileCard
                    tile={cell.tile}
                    roots={props.roots}
                    style={{
                      gridColumn: `${cell.x + 1} / span ${cell.w}`,
                      gridRow: `${cell.y + 1} / span ${cell.h}`,
                      "--h": `${hue(cell.tile.title)}`,
                    }}
                    onOpen={props.onOpen}
                  />
                ))}
              </div>
            </section>
          ))}
        </div>
      ))}
    </div>
  );
}

function AllApps(props: {
  views: Record<string, CategoryTab>;
  tab: Tab;
  onTab: (tab: Tab) => void;
  onOpen: (item: TileLike) => void;
  roots: Roots;
}) {
  const { views, tab, onTab, onOpen } = props;
  const active = views[tab] ?? { title: "", groups: [] };

  return (
    <div class="view">
      <div class="tabs" role="tablist">
        {TABS.map((key) => (
          <button
            type="button"
            role="tab"
            aria-selected={tab === key}
            onClick={() => onTab(key)}
          >
            {views[key].title}
          </button>
        ))}
      </div>
      <div class="all">
        {active.groups.map((group) => (
          <section class="all-group">
            <h3>{group.title}</h3>
            <ul>
              {group.items.map((item) => (
                <li>
                  {actionHref(props.roots, item.action)
                    ? (
                      <a
                        class="all-item"
                        href={actionHref(props.roots, item.action)!}
                        target="_blank"
                        rel="noopener"
                      >
                        <img
                          class="row-icon"
                          src={iconUrl(props.roots, item.icon)}
                          alt=""
                          loading="lazy"
                        />
                        <span class="all-title">{item.title}</span>
                      </a>
                    )
                    : (
                      <button
                        type="button"
                        class="all-item"
                        disabled={item.action.kind === "none"}
                        onClick={() => onOpen(item)}
                      >
                        <img
                          class="row-icon"
                          src={iconUrl(props.roots, item.icon)}
                          alt=""
                          loading="lazy"
                        />
                        <span class="all-title">{item.title}</span>
                        {item.action.target
                          ? <span class="all-name">{item.action.target}</span>
                          : null}
                      </button>
                    )}
                </li>
              ))}
            </ul>
          </section>
        ))}
      </div>
    </div>
  );
}

/** The legacy search: match the "title + keywords" index, list tool rows. */
function SearchResults(props: {
  query: string;
  search: { text: string; tool: string }[];
  tools: Record<string, Tool>;
  expanded: string | null;
  onToggle: (id: string) => void;
  roots: Roots;
}) {
  const needle = props.query.trim().toLowerCase();
  const seen = new Set<string>();
  const ids: string[] = [];
  for (const entry of props.search) {
    if (seen.has(entry.tool)) continue;
    if (entry.text.toLowerCase().includes(needle)) {
      seen.add(entry.tool);
      ids.push(entry.tool);
    }
  }

  if (!needle) return <p class="search-empty">输入关键字搜索工具名称与关键词。</p>;

  return (
    <div>
      <p class="search-summary">
        搜索「{props.query}」：{ids.length} 项
      </p>
      {ids.length === 0 ? <p class="search-empty">没有匹配的工具。</p> : (
        <ul class="tool-list">
          {ids.map((id) => {
            const tool = props.tools[id];
            if (!tool) return null;
            return (
              <ToolRow
                tool={tool}
                open={props.expanded === id}
                onToggle={() => props.onToggle(id)}
                roots={props.roots}
              />
            );
          })}
        </ul>
      )}
    </div>
  );
}

function ToolDetail(props: { tool: Tool; roots: Roots }) {
  const { tool } = props;
  return (
    <div class="tool-detail">
      {tool.description_md ? <Markdown md={tool.description_md} interactive /> : null}
      {tool.link_layout === "tiles" && tool.links.length
        ? (
          <div class="link-tiles">
            {tool.links.map((link) => (
              <a
                class="link-tile"
                href={linkHref(props.roots, link.route, link.target)}
                target="_blank"
                rel="noopener"
              >
                <img
                  src={tool.tile_icon_type === "tool"
                    ? toolIconUrl(props.roots, link.target)
                    : iconUrl(props.roots, link.target)}
                  alt=""
                  loading="lazy"
                />
                <span>
                  <MarkdownInline md={link.label_md} interactive />
                </span>
              </a>
            ))}
          </div>
        )
        : null}
      {tool.link_layout !== "tiles" && tool.links.length
        ? (
          <ul class="tool-links">
            {tool.links.map((link) => (
              <li>
                <a
                  href={linkHref(props.roots, link.route, link.target)}
                  target="_blank"
                  rel="noopener"
                  class={link.icon === "download" ? "dl" : undefined}
                >
                  <Icon name={link.icon === "download" ? "download" : "link"} class="link-icon" />
                  <span class="link-label">
                    <MarkdownInline md={link.label_md} interactive />
                  </span>
                  <span class="link-route">[{link.route}] {link.target}</span>
                </a>
              </li>
            ))}
          </ul>
        )
        : null}
      {tool.notice_md
        ? (
          <div class="tool-notice">
            <strong>注意事项</strong>
            <Markdown md={tool.notice_md} interactive />
          </div>
        )
        : null}
    </div>
  );
}

function ToolRow(props: { tool: Tool; open: boolean; onToggle: () => void; roots: Roots }) {
  const { tool, open, onToggle, roots } = props;
  return (
    <li class={`tool-row${open ? " open" : ""}`}>
      <button class="tool-head" type="button" aria-expanded={open} onClick={onToggle}>
        {tool.icon ? <ToolPlate tool={tool} roots={roots} /> : <span class="tool-plate empty" />}
        <span class="tool-name">{tool.title}</span>
        <span class="tool-id">{tool.id}</span>
        <Icon name="expand-right" class="chev" />
      </button>
      {open ? <ToolDetail tool={tool} roots={roots} /> : null}
    </li>
  );
}

export function App(props: { content: AppRuntime; icp: Icp | null }) {
  const { content, icp } = props;
  const roots: Roots = {
    image: content.page.image_root,
    redirect: content.page.redirect_root,
  };
  const tools = content.kind === "tool" ? content.tools : {};
  const [view, setView] = useState<View>("tiles");
  const [tab, setTab] = useState<Tab>("tool");
  const [query, setQuery] = useState("");
  const [sheet, setSheet] = useState<Sheet>(null);
  const [expanded, setExpanded] = useState<string | null>(null);
  const [internal, setInternal] = useState(false);
  const [menu, setMenu] = useState(false);
  const searchRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (sheet?.kind === "search") searchRef.current?.focus();
  }, [sheet]);

  // Internal names are a maintenance aid, not content: off by default, and
  // toggled through a root attribute so the prerendered markup stays identical.
  useEffect(() => {
    document.documentElement.toggleAttribute("data-internal", internal);
  }, [internal]);

  // Markdown renders copy buttons as `[data-copy]`; one delegated listener
  // replaces the legacy `onclick="copy('…')"` handlers.
  useEffect(() => {
    const onClick = (event: MouseEvent) => {
      const target = (event.target as HTMLElement | null)?.closest?.("[data-copy]");
      if (target) navigator.clipboard?.writeText(target.getAttribute("data-copy") ?? "");
    };
    document.addEventListener("click", onClick);
    return () => document.removeEventListener("click", onClick);
  }, []);

  const openSheet = (title: string, ids: string[]) => {
    setSheet({ kind: "tools", title, ids });
    setExpanded(ids.length === 1 ? ids[0] : null);
  };

  const openSide = (id: string) => {
    const side: Side | undefined = content.sides[id];
    if (side) setSheet({ kind: "side", side });
  };

  const open = (item: TileLike) => {
    const { kind, target } = item.action;
    if (!target) return;

    if (kind === "tool" || kind === "category") {
      if (content.kind !== "tool") return;
      const list = content.lists[`${kind === "tool" ? "group" : "category"}:${target}`];
      if (!list) return;
      openSheet(list.title, [...(list.cross_top ?? []), ...list.ids, ...(list.cross ?? [])]);
      return;
    }

    if (kind === "side") openSide(target);
  };

  const sheetLabel = sheet?.kind === "tools"
    ? sheet.title
    : sheet?.kind === "side"
    ? sheet.side.title
    : sheet?.kind === "search"
    ? "搜索"
    : "";

  useEffect(() => {
    if (!sheet) return;
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") setSheet(null);
    };
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, [sheet]);

  return (
    <>
      <header class="topbar">
        <a class="brand" href="/">
          <img src={`${roots.image}shared/laodi-64px.png`} alt="" />
          <span>{content.page.brand}</span>
        </a>
        {content.kind === "tool"
          ? (
            <>
              <div class="segmented" role="tablist" aria-label="视图">
                <button
                  type="button"
                  role="tab"
                  aria-selected={view === "tiles"}
                  onClick={() => setView("tiles")}
                >
                  主页
                </button>
                <button
                  type="button"
                  role="tab"
                  aria-selected={view === "all"}
                  onClick={() => setView("all")}
                >
                  分类
                </button>
              </div>
              <div class="actions">
                <button
                  class="icon-btn"
                  type="button"
                  aria-label="搜索"
                  title="搜索"
                  onClick={() => {
                    setQuery("");
                    setSheet({ kind: "search" });
                  }}
                >
                  <Icon name="search" />
                </button>
                <div class="menu">
                  <button
                    class="icon-btn"
                    type="button"
                    aria-label="设置"
                    aria-expanded={menu}
                    aria-pressed={internal}
                    onClick={() => setMenu((open) => !open)}
                  >
                    <Icon name="settings" />
                  </button>
                  {menu
                    ? (
                      <div class="popover">
                        <label class="check">
                          <input
                            type="checkbox"
                            checked={internal}
                            onChange={(event) =>
                              setInternal((event.target as HTMLInputElement).checked)}
                          />
                          显示内部名称
                        </label>
                      </div>
                    )
                    : null}
                </div>
                <a
                  class="icon-btn"
                  href={subdomainUrl("ldt")}
                  target="_blank"
                  rel="noopener"
                  aria-label="返回首页"
                  title="返回首页"
                >
                  <Icon name="home" />
                </a>
              </div>
            </>
          )
          : null}
      </header>

      <main>
        {content.kind === "tool" && view === "all"
          ? (
            <AllApps
              views={content.views}
              tab={tab}
              onTab={setTab}
              onOpen={open}
              roots={roots}
            />
          )
          : <Board content={content} onOpen={open} roots={roots} />}
      </main>

      <footer class="footer">
        <span>
          <MarkdownInline md={content.footer.copyright_md} interactive />
        </span>
        {content.footer.links.map((link) => (
          <>
            <span class="footer-sep">·</span>
            <button
              class="linklike"
              type="button"
              onClick={() => link.side && openSide(link.side)}
            >
              <MarkdownInline md={link.label_md} interactive />
            </button>
          </>
        ))}
        {icp
          ? (
            <>
              <span class="footer-sep">·</span>
              <a href={icp.href} target="_blank" rel="noopener">{icp.text}</a>
            </>
          )
          : null}
      </footer>

      <div class="scrim" data-open={sheet ? "" : undefined} onClick={() => setSheet(null)} />
      <div
        class="sheet"
        data-open={sheet ? "" : undefined}
        role="dialog"
        aria-modal="true"
        aria-label={sheetLabel}
      >
        <div class="sheet-head">
          <button class="icon-btn" type="button" aria-label="关闭" onClick={() => setSheet(null)}>
            ✕
          </button>
        </div>
        {sheet?.kind === "search"
          ? (
            <div class="sheet-body">
              <h2 class="sheet-title">搜索</h2>
              <input
                class="sheet-search"
                type="search"
                placeholder="搜索工具名称或关键词"
                value={query}
                ref={searchRef}
                onInput={(event) => setQuery((event.currentTarget as HTMLInputElement).value)}
              />
              {content.kind === "tool"
                ? (
                  <SearchResults
                    query={query}
                    search={content.search}
                    tools={content.tools}
                    expanded={expanded}
                    onToggle={(id) => setExpanded(expanded === id ? null : id)}
                    roots={roots}
                  />
                )
                : null}
            </div>
          )
          : null}
        {sheet?.kind === "side"
          ? (
            <div class="sheet-body side-body">
              <h2 class="sheet-title">{sheet.side.title}</h2>
              {sheet.side.text_md ? <Markdown md={sheet.side.text_md} interactive /> : null}
              {sheet.side.tiles ? <SideTiles tiles={sheet.side.tiles} roots={roots} /> : null}
            </div>
          )
          : null}
        {sheet?.kind === "tools"
          ? (
            <div class="sheet-body">
              <h2 class="sheet-title">{sheet.title}</h2>
              <p class="sheet-count">{sheet.ids.length} 项</p>
              <ul class="tool-list">
                {sheet.ids.map((id) => {
                  const tool = tools[id];
                  if (!tool) return null;
                  return (
                    <ToolRow
                      tool={tool}
                      open={expanded === id}
                      onToggle={() => setExpanded(expanded === id ? null : id)}
                      roots={roots}
                    />
                  );
                })}
              </ul>
            </div>
          )
          : null}
      </div>
    </>
  );
}
