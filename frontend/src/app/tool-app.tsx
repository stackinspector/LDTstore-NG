/**
 * The interactive part of the tool page.
 *
 * Rendered twice with the same props: by `renderToString` at build time and by
 * `hydrate` in the browser (the page embeds its data as JSON for that reason).
 *
 * Vocabulary: a tile whose action is `tool` opens a **group** (a list of tools),
 * `category` opens a **category** (another list), `side` opens a **text panel**
 * (说明 / 关于本站), and a **tool** is the leaf. A tool's detail expands *in
 * place* inside the list, as in the legacy page.
 */
import { useEffect, useRef, useState } from "preact/hooks";
import type { CategoryTab, Side, Tile, TileLike, Tool, ToolRuntime } from "../types.ts";
import { Markdown, MarkdownInline } from "../components/Markdown.tsx";
import { Icon } from "../components/Sprite.tsx";
import { hue, layoutBoard } from "../lib/board.ts";

type View = "tiles" | "all";
type Tab = "tool" | "link";
type Sheet =
  | { kind: "tools"; title: string; ids: string[] }
  | { kind: "side"; title: string; text: string }
  | { kind: "search" }
  | null;

const TABS: Tab[] = ["tool", "link"];

/** Coloured 128×128 icons live under a separate path from the white tile icons. */
const toolIcon = (id: string) => `//s0.ldt.pc.wiki/image/icon-tool/${id}.webp`;

function ToolPlate(props: { tool: Tool }) {
  const src = props.tool.icon ?? toolIcon(props.tool.id);
  return (
    <span class="tool-plate">
      <img src={src} alt="" loading="lazy" width={1} height={1} />
    </span>
  );
}

function TileCard(
  props: { tile: Tile; style?: Record<string, string>; onOpen: (tile: Tile) => void },
) {
  const { tile } = props;
  const className = `tile ${tile.size}`;
  const body = (
    <>
      {tile.icon ? <img class="tile-icon" src={tile.icon} alt="" loading="lazy" /> : null}
      <span class="tile-label">{tile.title}</span>
    </>
  );

  if (tile.href) {
    return (
      <a class={className} style={props.style} href={tile.href} target="_blank" rel="noopener">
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

function Board(props: { content: ToolRuntime; onOpen: (item: TileLike) => void }) {
  const columns = layoutBoard(props.content.board);

  return (
    <div class="board">
      {columns.map((column) => (
        <div class="column">
          {column.groups.map((group) => (
            <section class="group">
              <h2 class="group-title">{group.title}</h2>
              <div class="grid">
                {group.cells.map((cell) => (
                  <TileCard
                    tile={cell.tile}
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
  views: { tool: CategoryTab; link: CategoryTab };
  tab: Tab;
  onTab: (tab: Tab) => void;
  onOpen: (item: TileLike) => void;
}) {
  const { views, tab, onTab, onOpen } = props;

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
        {views[tab].groups.map((group) => (
          <section class="all-group">
            <h3>{group.title}</h3>
            <ul>
              {group.items.map((item) => (
                <li>
                  {item.href
                    ? (
                      <a class="all-item" href={item.href} target="_blank" rel="noopener">
                        {item.icon
                          ? <img class="row-icon" src={item.icon} alt="" loading="lazy" />
                          : null}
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
                        {item.icon
                          ? <img class="row-icon" src={item.icon} alt="" loading="lazy" />
                          : null}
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
  content: ToolRuntime;
  expanded: string | null;
  onToggle: (id: string) => void;
}) {
  const needle = props.query.trim().toLowerCase();
  const seen = new Set<string>();
  const ids: string[] = [];
  for (const entry of props.content.search) {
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
            const tool = props.content.tools[id];
            if (!tool) return null;
            return (
              <ToolRow
                tool={tool}
                open={props.expanded === id}
                onToggle={() => props.onToggle(id)}
              />
            );
          })}
        </ul>
      )}
    </div>
  );
}

function ToolDetail(props: { tool: Tool }) {
  const { tool } = props;
  return (
    <div class="tool-detail">
      {tool.description_md ? <Markdown md={tool.description_md} interactive /> : null}
      {tool.tiles
        ? (
          <div class="link-tiles">
            {tool.tiles.map((tile) => (
              <a class="link-tile" href={tile.href} target="_blank" rel="noopener">
                {tile.icon ? <img src={tile.icon} alt="" loading="lazy" /> : null}
                <span>{tile.title}</span>
              </a>
            ))}
          </div>
        )
        : null}
      {tool.links.length
        ? (
          <ul class="tool-links">
            {tool.links.map((link) => (
              <li>
                <a
                  href={link.href}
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

function ToolRow(props: { tool: Tool; open: boolean; onToggle: () => void }) {
  const { tool, open, onToggle } = props;
  return (
    <li class={`tool-row${open ? " open" : ""}`}>
      <button class="tool-head" type="button" aria-expanded={open} onClick={onToggle}>
        {tool.no_icon ? <span class="tool-plate empty" /> : <ToolPlate tool={tool} />}
        <span class="tool-name">{tool.title}</span>
        <span class="tool-id">{tool.id}</span>
        <Icon name="expand-right" class="chev" />
      </button>
      {open ? <ToolDetail tool={tool} /> : null}
    </li>
  );
}

export function ToolApp(props: { content: ToolRuntime }) {
  const { content } = props;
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

  // The ICP record depends on the domain, so it is filled in at runtime, exactly
  // like the legacy `icpreg.ts` fragment did.
  useEffect(() => {
    const host = location.hostname;
    const record = host.endsWith("ldtstore.com.cn")
      ? "鲁ICP备2021014114号"
      : host.endsWith("pc.wiki")
      ? "鲁ICP备2023022036号"
      : null;
    const mount = document.getElementById("icpreg");
    const dot = document.getElementById("icp-dot");
    if (mount && record) {
      mount.textContent = record;
      mount.setAttribute("href", "https://beian.miit.gov.cn/");
      mount.removeAttribute("hidden");
      dot?.removeAttribute("hidden");
    }
  }, []);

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
    if (side) setSheet({ kind: "side", title: side.title, text: side.text_md });
  };

  const open = (item: TileLike) => {
    const { kind, target } = item.action;
    if (!target) return;

    if (kind === "tool" || kind === "category") {
      const list = content.lists[`${kind === "tool" ? "group" : "category"}:${target}`];
      if (!list) return;
      openSheet(list.title, [...(list.cross_top ?? []), ...list.ids, ...(list.cross ?? [])]);
      return;
    }

    if (kind === "side") openSide(target);
  };

  const sheetLabel = sheet?.kind === "tools" || sheet?.kind === "side"
    ? sheet.title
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
          <img src="//s0.ldt.pc.wiki/image/shared/laodi-64px.png" alt="" />
          <span>LDTools</span>
        </a>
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
                      onChange={(event) => setInternal((event.target as HTMLInputElement).checked)}
                    />
                    显示内部名称
                  </label>
                </div>
              )
              : null}
          </div>
          <a
            class="icon-btn"
            href="//ldt.pc.wiki/"
            target="_blank"
            rel="noopener"
            aria-label="返回首页"
            title="返回首页"
          >
            <Icon name="home" />
          </a>
        </div>
      </header>

      <main>
        {view === "tiles"
          ? <Board content={content} onOpen={open} />
          : <AllApps views={content.views} tab={tab} onTab={setTab} onOpen={open} />}
      </main>

      <footer class="footer">
        <span>
          © 老弟一号工作室{" "}
          <a href="//r.ldt.pc.wiki/r/poweredby-3" target="_blank" rel="noopener">@CarrotGeball</a>
          {" × "}
          <a href="//r.ldt.pc.wiki/r/poweredby-1" target="_blank" rel="noopener">Berylsoft</a>
        </span>
        <span class="footer-sep">·</span>
        <button class="linklike" type="button" onClick={() => openSide("about")}>关于本站</button>
        <span class="footer-sep">·</span>
        <button class="linklike" type="button" onClick={() => openSide("ldtools-about")}>
          LDTools站点说明
        </button>
        <span class="footer-sep" id="icp-dot" hidden>·</span>
        <a id="icpreg" hidden target="_blank" rel="noopener"></a>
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
              <SearchResults
                query={query}
                content={content}
                expanded={expanded}
                onToggle={(id) => setExpanded(expanded === id ? null : id)}
              />
            </div>
          )
          : null}
        {sheet?.kind === "side"
          ? (
            <div class="sheet-body side-body">
              <h2 class="sheet-title">{sheet.title}</h2>
              <Markdown md={sheet.text} interactive />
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
                  const tool = content.tools[id];
                  if (!tool) return null;
                  return (
                    <ToolRow
                      tool={tool}
                      open={expanded === id}
                      onToggle={() => setExpanded(expanded === id ? null : id)}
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
