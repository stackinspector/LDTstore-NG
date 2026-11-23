/**
 * The interactive part of the tool page.
 *
 * Rendered twice with the same props: by `renderToString` at build time and by
 * `hydrate` in the browser (the page embeds its data as JSON for that reason).
 *
 * Vocabulary: a tile whose action is `tool` opens a **group** (a list of tools),
 * `category` opens a **category** (another list), and a **tool** is the leaf.
 * A tool's detail expands *in place* inside the list (as the legacy page did),
 * it never pushes a second layer.
 */
import { useEffect, useState } from "preact/hooks";
import type { CategoryTab, Tile, TileLike, Tool, ToolPageContent } from "../types.ts";
import { RichText } from "../components/RichText.tsx";
import { hue, layoutBoard } from "../lib/board.ts";

type View = "tiles" | "all";
type Tab = "tool" | "link";
type Sheet = { title: string; ids: string[] } | null;

const TABS: Tab[] = ["tool", "link"];

/** Coloured 128×128 icons live under a separate path from the white tile icons. */
const toolIcon = (id: string) => `//s0.ldt.pc.wiki/image/icon-tool/${id}.webp`;

function ToolPlate(props: { id: string }) {
  return (
    <span class="tool-plate">
      <img src={toolIcon(props.id)} alt="" loading="lazy" width={1} height={1} />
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
  query: string;
  onTab: (tab: Tab) => void;
  onOpen: (item: TileLike) => void;
}) {
  const { views, tab, query, onTab, onOpen } = props;
  const needle = query.trim().toLowerCase();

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
        {views[tab].groups.map((group) => {
          const items = needle
            ? group.items.filter((item) =>
              item.title.toLowerCase().includes(needle) ||
              (item.action.target ?? "").toLowerCase().includes(needle)
            )
            : group.items;
          if (items.length === 0) return null;
          return (
            <section class="all-group">
              <h3>{group.title}</h3>
              <ul>
                {items.map((item) => (
                  <li>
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
                  </li>
                ))}
              </ul>
            </section>
          );
        })}
      </div>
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
      {tool.links.length
        ? (
          <ul class="tool-links">
            {tool.links.map((link) => (
              <li>
                <a href={link.href} target="_blank" rel="noopener">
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

function ToolRow(props: {
  tool: Tool;
  open: boolean;
  onToggle: () => void;
}) {
  const { tool, open, onToggle } = props;
  return (
    <li class={`tool-row${open ? " open" : ""}`}>
      <button class="tool-head" type="button" aria-expanded={open} onClick={onToggle}>
        <ToolPlate id={tool.id} />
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

export function ToolApp(props: { content: ToolPageContent; tools: Record<string, Tool> }) {
  const { content, tools } = props;
  const [view, setView] = useState<View>("tiles");
  const [tab, setTab] = useState<Tab>("tool");
  const [query, setQuery] = useState("");
  const [sheet, setSheet] = useState<Sheet>(null);
  const [expanded, setExpanded] = useState<string | null>(null);
  const [internal, setInternal] = useState(false);
  const [menu, setMenu] = useState(false);

  // Internal names are a maintenance aid, not content: off by default, and
  // toggled through a root attribute so the prerendered markup stays identical.
  useEffect(() => {
    document.documentElement.toggleAttribute("data-internal", internal);
  }, [internal]);

  const openSheet = (title: string, ids: string[]) => {
    setSheet({ title, ids });
    setExpanded(ids.length === 1 ? ids[0] : null);
  };

  const open = (item: TileLike) => {
    const { kind, target } = item.action;
    if (!target) return;

    if (kind === "tool") {
      const group = content.toolGroups[target];
      if (group) {
        openSheet(group.title, [...group.crossTop, ...group.list, ...group.cross]);
      }
      return;
    }

    if (kind === "category") {
      openSheet(
        content.categoryTitles[target] ?? item.title,
        content.categoryMembers[target] ?? [],
      );
    }
  };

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
            磁贴
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={view === "all"}
            onClick={() => setView("all")}
          >
            所有应用
          </button>
        </div>
        <label class="search">
          <svg viewBox="0 0 20 20" aria-hidden="true">
            <path
              d="M8.5 3a5.5 5.5 0 1 0 3.4 9.8l3.6 3.6 1.1-1.1-3.6-3.6A5.5 5.5 0 0 0 8.5 3Zm0 1.5a4 4 0 1 1 0 8 4 4 0 0 1 0-8Z"
              fill="currentColor"
            />
          </svg>
          <input
            id="q"
            type="search"
            placeholder="搜索工具"
            value={query}
            onInput={(event) => {
              setQuery((event.target as HTMLInputElement).value);
              setView("all");
            }}
          />
        </label>
        <div class="menu">
          <button
            class="icon-btn"
            type="button"
            aria-label="设置"
            aria-expanded={menu}
            aria-pressed={internal}
            onClick={() => setMenu((open) => !open)}
          >
            <svg viewBox="0 0 20 20" aria-hidden="true">
              <circle
                cx="10"
                cy="10"
                r="2.6"
                fill="none"
                stroke="currentColor"
                stroke-width="1.4"
              />
              <path
                d="M10 2.2v2.1M10 15.7v2.1M2.2 10h2.1M15.7 10h2.1M4.5 4.5l1.5 1.5M14 14l1.5 1.5M15.5 4.5L14 6M6 14l-1.5 1.5"
                stroke="currentColor"
                stroke-width="1.4"
                stroke-linecap="round"
              />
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
      </header>

      <main>
        {view === "tiles"
          ? <Board content={content} onOpen={open} />
          : <AllApps views={content.views} tab={tab} query={query} onTab={setTab} onOpen={open} />}
      </main>

      <div class="scrim" data-open={sheet ? "" : undefined} onClick={() => setSheet(null)} />
      <div
        class="sheet"
        data-open={sheet ? "" : undefined}
        role="dialog"
        aria-modal="true"
        aria-label={sheet?.title ?? ""}
      >
        <div class="sheet-head">
          <button class="icon-btn" type="button" aria-label="关闭" onClick={() => setSheet(null)}>
            ✕
          </button>
        </div>
        {sheet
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
