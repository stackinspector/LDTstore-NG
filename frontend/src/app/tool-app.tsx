/**
 * The interactive part of the tool page.
 *
 * It is rendered twice: once by `renderToString` at build time (so the tiles and
 * the "all apps" list exist without JavaScript) and once by `hydrate` in the
 * browser. Both calls must receive the same props, otherwise Preact logs a
 * hydration mismatch — the page therefore embeds its data as JSON and the island
 * reads exactly the same bytes.
 *
 * Vocabulary: a tile whose action is `tool` opens a **group** (a list of tools),
 * `category` opens a **category** (another list), and a **tool** itself is the
 * leaf with description, links and notice. Single-tool groups skip the list.
 */
import { useEffect, useState } from "preact/hooks";
import type { CategoryTab, Tile, TileLike, Tool, ToolPageContent } from "../types.ts";
import { RichText } from "../components/RichText.tsx";

type View = "tiles" | "all";
type Tab = "tool" | "link";
type Sheet =
  | { kind: "tool"; id: string }
  | { kind: "list"; title: string; ids: string[] }
  | null;

const TABS: Tab[] = ["tool", "link"];

function Icon(props: { src: string | null }) {
  if (!props.src) return null;
  return <img class="icon" src={props.src} alt="" loading="lazy" width={1} height={1} />;
}

function TileCard(props: { tile: Tile; feature?: boolean; onOpen: (tile: Tile) => void }) {
  const { tile } = props;
  const className = `tile${props.feature ? " tile-feature" : ""}`;
  const body = (
    <>
      <Icon src={tile.icon} />
      <span class="tile-label">{tile.title}</span>
    </>
  );

  if (tile.href) {
    return (
      <a class={className} href={tile.href} target="_blank" rel="noopener noreferrer">
        {body}
      </a>
    );
  }
  return (
    <button
      class={className}
      type="button"
      disabled={tile.action.kind === "none"}
      onClick={() => props.onOpen(tile)}
    >
      {body}
    </button>
  );
}

function Chip(props: { item: TileLike; onOpen: (item: TileLike) => void }) {
  return (
    <button class="chip" type="button" onClick={() => props.onOpen(props.item)}>
      <Icon src={props.item.icon} />
      <span>{props.item.title}</span>
    </button>
  );
}

function TilesView(props: { content: ToolPageContent; onOpen: (item: TileLike) => void }) {
  const { content, onOpen } = props;
  const [feature, ...side] = content.hero;
  return (
    <div class="view">
      <div class="hero">
        {feature ? <TileCard tile={feature} feature onOpen={onOpen} /> : null}
        <div class="hero-side">
          {side.map((tile) => <TileCard tile={tile} onOpen={onOpen} />)}
        </div>
      </div>

      {content.rows.map((row) => (
        <section class="row">
          <h2 class="section-title">{row.title}</h2>
          <div class="grid">
            {row.tiles.map((tile) => <TileCard tile={tile} onOpen={onOpen} />)}
          </div>
        </section>
      ))}

      <section class="row">
        <h2 class="section-title">分类</h2>
        <div class="chips">
          {content.categories.map((tile) => <Chip item={tile} onOpen={onOpen} />)}
        </div>
      </section>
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
                      <Icon src={item.icon} />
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
    <>
      <h2 class="sheet-title">{tool.title}</h2>
      <p class="sheet-id">{tool.id}</p>
      {tool.description
        ? (
          <p class="sheet-text">
            <RichText html={tool.description} />
          </p>
        )
        : null}
      {tool.links.length
        ? (
          <ul class="sheet-links">
            {tool.links.map((link) => (
              <li>
                <a href={link.href} target="_blank" rel="noopener noreferrer">
                  <span class="sheet-link-label">
                    <RichText html={link.label} />
                  </span>
                  <span class="sheet-link-route">[{link.route}] {link.target}</span>
                </a>
              </li>
            ))}
          </ul>
        )
        : null}
      {tool.notice
        ? (
          <p class="sheet-notice">
            <strong>注意事项</strong>
            <br />
            <RichText html={tool.notice} />
          </p>
        )
        : null}
    </>
  );
}

export function ToolApp(props: { content: ToolPageContent; tools: Record<string, Tool> }) {
  const { content, tools } = props;
  const [view, setView] = useState<View>("tiles");
  const [tab, setTab] = useState<Tab>("tool");
  const [query, setQuery] = useState("");
  const [sheet, setSheet] = useState<Sheet>(null);

  const open = (item: TileLike) => {
    const { kind, target } = item.action;
    if (!target) return;

    if (kind === "tool") {
      const group = content.toolGroups[target];
      if (!group) return;
      if (group.single && group.list.length === 1) {
        setSheet({ kind: "tool", id: group.list[0] });
      } else {
        setSheet({
          kind: "list",
          title: group.title,
          ids: [...group.crossTop, ...group.list, ...group.cross],
        });
      }
      return;
    }

    if (kind === "category") {
      setSheet({
        kind: "list",
        title: content.categoryTitles[target] ?? item.title,
        ids: content.categoryMembers[target] ?? [],
      });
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

  const sheetTitle = sheet === null
    ? ""
    : sheet.kind === "tool"
    ? tools[sheet.id]?.title ?? ""
    : sheet.title;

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
      </header>

      <main>
        {view === "tiles"
          ? <TilesView content={content} onOpen={open} />
          : <AllApps views={content.views} tab={tab} query={query} onTab={setTab} onOpen={open} />}
      </main>

      <div class="scrim" data-open={sheet ? "" : undefined} onClick={() => setSheet(null)} />
      <div
        class="sheet"
        data-open={sheet ? "" : undefined}
        role="dialog"
        aria-modal="true"
        aria-label={sheetTitle}
      >
        <div class="sheet-head">
          <button
            class="sheet-close"
            type="button"
            aria-label="关闭"
            onClick={() => setSheet(null)}
          >
            ✕
          </button>
        </div>
        <div class="sheet-body">
          {sheet?.kind === "tool" ? <ToolDetail tool={tools[sheet.id]} /> : null}
          {sheet?.kind === "list"
            ? (
              <>
                <h2 class="sheet-title">{sheet.title}</h2>
                <p class="sheet-id">{sheet.ids.length} 项</p>
                <ul class="sheet-links">
                  {sheet.ids.map((id) => (
                    <li key={id}>
                      <button
                        type="button"
                        class="sheet-row"
                        onClick={() => setSheet({ kind: "tool", id })}
                      >
                        <span>{tools[id]?.title ?? id}</span>
                        <span class="sheet-link-route">{id}</span>
                      </button>
                    </li>
                  ))}
                </ul>
              </>
            )
            : null}
        </div>
      </div>
    </>
  );
}
