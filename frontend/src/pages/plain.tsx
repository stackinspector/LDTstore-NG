/**
 * The plain ("简洁版") page: every piece of content is prerendered, no
 * JavaScript is shipped, and the view switches are CSS-only.
 *
 * It renders *every* group in `group_order`, including hidden ones — a hidden
 * group has no tile-board entry, but its tools still belong on the plain page
 * (that is the whole point of `non-index`).
 *
 * The three switches are real checkboxes placed as the first children of
 * `<body>`, each next to its own label, so the document stays readable with no
 * stylesheet at all.
 */
import type { Content, Link, PagePlain, SiteRoots, Tool, ToolList } from "../../../build/types.ts";
import { Markdown, MarkdownInline } from "../components/Markdown.tsx";
import { linkHref } from "../lib/urls.ts";

const ROLE_HINT = {
  primary: null,
  cross: "[cross]",
  "cross-top": "[cross-top]",
} as const;

const SWITCHES = [
  { id: "show-internal", label: "显示内部名称", checked: true },
  { id: "show-notice", label: "显示说明", checked: true },
  { id: "invert", label: "切换深色/浅色", checked: false },
];

function ToolLinks(props: { links: Link[]; roots: SiteRoots }) {
  if (props.links.length === 0) return null;
  return (
    <ul class="links">
      {props.links.map((link) => (
        <li>
          <a
            href={linkHref(props.roots, link.route, link.target)}
            target="_blank"
            class={link.icon === "download" ? "dl" : undefined}
          >
            <MarkdownInline md={link.label_md} />
          </a>
          <code>[{link.route}] {link.target}</code>
        </li>
      ))}
    </ul>
  );
}

function ToolBody(props: { tool: Tool; note?: string; roots: SiteRoots }) {
  const { tool, note } = props;
  return (
    <>
      {tool.description_md ? <Markdown md={tool.description_md} /> : null}
      <ToolLinks links={tool.links} roots={props.roots} />
      {tool.notice_md
        ? (
          <div class="tool-notice">
            <strong>注意事项</strong>
            <Markdown md={tool.notice_md} />
          </div>
        )
        : null}
      {note
        ? (
          <div class="cross-note">
            <Markdown md={note} />
          </div>
        )
        : null}
    </>
  );
}

const groupId = (key: string) => key.replace(/^group:/, "");

function Section(
  props: {
    id: string;
    list: ToolList;
    tools: Record<string, Tool>;
    usedIds: Set<string>;
    roots: SiteRoots;
  },
) {
  const { id, list, tools, usedIds } = props;
  usedIds.add(id);

  const entries = [
    ...(list.cross_top ?? []).map((tool) => ({ tool, role: "cross-top" as const })),
    ...list.ids.map((tool) => ({ tool, role: "primary" as const })),
    ...(list.cross ?? []).map((tool) => ({ tool, role: "cross" as const })),
  ];

  return (
    <section id={id} class="section">
      <h2>
        {list.title} <i class="internal-name">{id}</i>
        {list.single ? <span class="hint">[single]</span> : null}
        <a class="to-toc" href="#toc">[目录]</a>
      </h2>
      {entries.map(({ tool: toolId, role }) => {
        const tool = tools[toolId];
        if (!tool) throw new Error(`unknown tool: ${toolId}`);
        // single sections already own the id on the <section>
        const anchor = !list.single && role === "primary" && !usedIds.has(tool.id)
          ? tool.id
          : undefined;
        if (anchor) usedIds.add(anchor);
        const hint = ROLE_HINT[role];
        return (
          <article id={anchor}>
            {list.single ? null : (
              <h3>
                {tool.title} <i class="internal-name">{tool.id}</i>
                {hint ? <span class="hint">{hint}</span> : null}
              </h3>
            )}
            <ToolBody tool={tool} note={list.cross_notes?.[toolId]} roots={props.roots} />
          </article>
        );
      })}
    </section>
  );
}

export function PlainPage(
  props: { content: Content; page: PagePlain; css: string; roots: SiteRoots },
) {
  const { content, page, roots } = props;
  const usedIds = new Set<string>(["toc"]);

  return (
    <html lang="zh">
      <head>
        <meta charset="utf-8" />
        <meta name="viewport" content="width=device-width, initial-scale=1" />
        <meta name="referrer" content="never" />
        <title>{page.title}</title>
        <link rel="icon" type="image/png" href={`${roots.image}shared/laodi-64px.png`} />
        <link rel="shortcut icon" href={`${roots.image}shared/laodi-64px.png`} />
        <link rel="apple-touch-icon" href={`${roots.image}shared/laodi-512px.png`} />
        <style dangerouslySetInnerHTML={{ __html: props.css }} />
      </head>
      <body>
        {SWITCHES.map((item) => (
          <>
            <input class="switch" type="checkbox" id={item.id} checked={item.checked} />
            <label class="switch-label" for={item.id}>
              <span class="box" aria-hidden="true" />
              {item.label}
            </label>
          </>
        ))}

        <div class="page">
          <header class="page-header">
            <h1>{page.bar}</h1>
          </header>

          <section class="page-intro">
            <h2>{page.intro.title}</h2>
            <Markdown md={page.intro.text_md} />
          </section>

          <nav class="toc" id="toc">
            <h2>目录</h2>
            <ul>
              {content.group_order.map((key) => (
                <li>
                  <a href={`#${groupId(key)}`}>{content.lists[key].title}</a>{" "}
                  <i class="internal-name">{groupId(key)}</i>
                </li>
              ))}
            </ul>
          </nav>

          {content.group_order.map((key) => (
            <Section
              id={groupId(key)}
              list={content.lists[key]}
              tools={content.tools}
              usedIds={usedIds}
              roots={roots}
            />
          ))}
        </div>
      </body>
    </html>
  );
}
