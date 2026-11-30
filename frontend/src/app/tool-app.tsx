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
import type { CategoryTab, Side, Tile, TileLike, Tool, ToolPageContent } from "../types.ts";
import { RichText } from "../components/RichText.tsx";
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

/** Home glyph from the legacy sprite (`fragment/icon.svg.html`). */
const HOME_PATH =
  "M32 18.451l-16-12.42-16 12.42v-5.064l16-12.42 16 12.42zM28 18v12h-8v-8h-8v8h-8v-12l12-9z";

/** Gear, drawn to match the weight of the legacy top-right icons. */
const GEAR_PATH =
  "M19.43 12.98c.04-.32.07-.64.07-.98s-.03-.66-.07-.98l2.11-1.65c.19-.15.24-.42.12-.64l-2-3.46" +
  "c-.12-.22-.39-.3-.61-.22l-2.49 1c-.52-.4-1.08-.73-1.69-.98l-.38-2.65C14.46 2.18 14.25 2 14 2h-4" +
  "c-.25 0-.46.18-.49.42l-.38 2.65c-.61.25-1.17.59-1.69.98l-2.49-1c-.23-.09-.49 0-.61.22l-2 3.46" +
  "c-.13.22-.07.49.12.64l2.11 1.65c-.04.32-.07.65-.07.98s.03.66.07.98l-2.11 1.65c-.19.15-.24.42-.12.64" +
  "l2 3.46c.12.22.39.3.61.22l2.49-1c.52.4 1.08.73 1.69.98l.38 2.65c.03.24.24.42.49.42h4c.25 0 .46-.18.49-.42" +
  "l.38-2.65c.61-.25 1.17-.59 1.69-.98l2.49 1c.23.09.49 0 .61-.22l2-3.46c.12-.22.07-.49-.12-.64l-2.11-1.65z" +
  "M12 15.5A3.5 3.5 0 1 1 12 8.5a3.5 3.5 0 0 1 0 7z";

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

function Board(props: { content: ToolPageContent; onOpen: (item: TileLike) => void }) {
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
  content: ToolPageContent;
  expanded: string | null;
  onToggle: (id: string) => void;
}) {
  const needle = props.query.trim().toLowerCase();
  const seen = new Set<string>();
  const ids: string[] = [];
  for (const [key, id] of Object.entries(props.content.all)) {
    if (seen.has(id)) continue;
    if (key.toLowerCase().includes(needle)) {
      seen.add(id);
      ids.push(id);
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
      {tool.description
        ? (
          <p>
            <RichText html={tool.description} />
          </p>
        )
        : null}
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
                  <span class="link-label">
                    <RichText html={link.label} />
                  </span>
                  <span class="link-route">[{link.route}] {link.target}</span>
                </a>
              </li>
            ))}
          </ul>
        )
        : null}
      {tool.notice
        ? (
          <p class="tool-notice">
            <strong>注意事项</strong>
            <br />
            <RichText html={tool.notice} />
          </p>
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
        {tool.noIcon ? <span class="tool-plate empty" /> : <ToolPlate tool={tool} />}
        <span class="tool-name">{tool.title}</span>
        <span class="tool-id">{tool.id}</span>
        <svg class="chev" viewBox="0 0 12 12" aria-hidden="true">
          <path d="M4 2l4 4-4 4" fill="none" stroke="currentColor" stroke-width="1.4" />
        </svg>
      </button>
      {open ? <ToolDetail tool={tool} /> : null}
    </li>
  );
}

export function ToolApp(props: { content: ToolPageContent }) {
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

  // The legacy rich text contains `onclick="copy('…')"` links; keep them working.
  useEffect(() => {
    (globalThis as Record<string, unknown>).copy = (text: string) =>
      navigator.clipboard?.writeText(text);
  }, []);

  const openSheet = (title: string, ids: string[]) => {
    setSheet({ kind: "tools", title, ids });
    setExpanded(ids.length === 1 ? ids[0] : null);
  };

  const openSide = (id: string) => {
    const side: Side | undefined = content.sides[id];
    if (side) setSheet({ kind: "side", title: side.title, text: side.text });
  };

  const open = (item: TileLike) => {
    const { kind, target } = item.action;
    if (!target) return;

    if (kind === "tool") {
      const group = content.toolGroups[target];
      if (group) openSheet(group.title, [...group.crossTop, ...group.list, ...group.cross]);
      return;
    }

    if (kind === "category") {
      openSheet(
        content.categoryTitles[target] ?? item.title,
        content.categoryMembers[target] ?? [],
      );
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
          <svg viewBox="0 0 32 32" aria-hidden="true">
            <path
              d="M31.008 27.231l-7.58-6.447c-0.784-0.705-1.622-1.029-2.299-0.998 1.789-2.096 2.87-4.815 2.87-7.787 0-6.627-5.373-12-12-12s-12 5.373-12 12 5.373 12 12 12c2.972 0 5.691-1.081 7.787-2.87-0.031 0.677 0.293 1.515 0.998 2.299l6.447 7.58c1.104 1.226 2.907 1.33 4.007 0.23s0.997-2.903-0.23-4.007zM12 20c-4.418 0-8-3.582-8-8s3.582-8 8-8 8 3.582 8 8-3.582 8-8 8z"
              fill="currentColor"
            />
          </svg>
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
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path d={GEAR_PATH} fill="currentColor" />
            </svg>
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
          <svg viewBox="0 0 32 32" aria-hidden="true">
            <path d={HOME_PATH} fill="currentColor" />
          </svg>
        </a>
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
              <RichText html={sheet.text} block />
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
