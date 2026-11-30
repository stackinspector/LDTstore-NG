/**
 * The plain ("简洁版") page: every piece of content is prerendered, no
 * JavaScript is shipped, and the view switches are CSS-only.
 *
 * The three switches are real checkboxes placed as the first children of
 * `<body>`, so the content rules use plain sibling combinators
 * (`#id:checked ~ .page ...`) instead of `:has()`. Their box is drawn by CSS,
 * which also stops the native control from following the *system* colour scheme
 * and rendering black on a light page.
 */
import type { Link, PlainContent, Section, SectionItem, Tool } from "../types.ts";
import { RichText } from "../components/RichText.tsx";

const ROLE_HINT: Record<SectionItem["role"], string | null> = {
  primary: null,
  cross: "[cross]",
  "cross-top": "[cross-top]",
};

const SWITCHES = [
  { id: "show-internal", label: "显示内部名称", checked: true },
  { id: "show-notice", label: "显示说明", checked: true },
  { id: "invert", label: "切换深色/浅色", checked: false },
];

function ToolLinks(props: { links: Link[] }) {
  if (props.links.length === 0) return null;
  return (
    <ul class="links">
      {props.links.map((link) => (
        <li>
          <a
            href={link.href}
            target="_blank"
            class={link.icon === "download" ? "dl" : undefined}
            dangerouslySetInnerHTML={{ __html: link.label }}
          />
          <code>[{link.route}] {link.target}</code>
        </li>
      ))}
    </ul>
  );
}

function ToolBody(props: { tool: Tool; note: string | null }) {
  const { tool, note } = props;
  return (
    <>
      {tool.description
        ? (
          <p>
            <RichText html={tool.description} />
          </p>
        )
        : null}
      <ToolLinks links={tool.links} />
      {tool.notice
        ? (
          <p class="tool-notice">
            <strong>注意事项</strong>
            <br />
            <RichText html={tool.notice} />
          </p>
        )
        : null}
      {note
        ? (
          <p class="cross-note">
            <RichText html={note} />
          </p>
        )
        : null}
    </>
  );
}

function SectionView(
  props: { section: Section; tools: Record<string, Tool>; usedIds: Set<string> },
) {
  const { section, tools, usedIds } = props;
  usedIds.add(section.id);
  return (
    <section id={section.id} class="section">
      <h2>
        {section.title} <i class="internal-name">{section.id}</i>
        {section.kind === "single" ? <span class="hint">[single]</span> : null}
        <a class="to-toc" href="#toc">[目录]</a>
      </h2>
      {section.items.map((item) => {
        const tool = tools[item.tool];
        if (!tool) throw new Error(`unknown tool: ${item.tool}`);
        // The section already owns the id for single-tool sections.
        const id = section.kind === "section" && item.role === "primary" && !usedIds.has(tool.id)
          ? tool.id
          : undefined;
        if (id) usedIds.add(id);
        const hint = ROLE_HINT[item.role];
        return (
          <article id={id}>
            {section.kind === "single" ? null : (
              <h3>
                {tool.title} <i class="internal-name">{tool.id}</i>
                {hint ? <span class="hint">{hint}</span> : null}
              </h3>
            )}
            <ToolBody tool={tool} note={item.note} />
          </article>
        );
      })}
    </section>
  );
}

export function PlainPage(props: { content: PlainContent; css: string }) {
  const { content, css } = props;
  const { page, toc, sections, tools } = content;
  const usedIds = new Set<string>(["toc"]);

  return (
    <html lang="zh">
      <head>
        <meta charset="utf-8" />
        <meta name="viewport" content="width=device-width, initial-scale=1" />
        <meta name="referrer" content="never" />
        <title>{page.title} · LaodiTeachTips</title>
        <link rel="icon" type="image/png" href="//s0.ldt.pc.wiki/image/shared/laodi-64px.png" />
        <link rel="shortcut icon" href="//s0.ldt.pc.wiki/image/shared/laodi-64px.png" />
        <link rel="apple-touch-icon" href="//s0.ldt.pc.wiki/image/shared/laodi-512px.png" />
        <style dangerouslySetInnerHTML={{ __html: css }} />
      </head>
      <body>
        {
          /* Each checkbox stays a sibling of `.page` (the CSS depends on it) and
            sits next to its own label, so the document still reads sensibly with
            no stylesheet at all. */
        }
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
            <h1>{page.title}</h1>
          </header>

          <section class="page-intro">
            <h2>{page.intro.title}</h2>
            <RichText html={page.intro.body} block />
          </section>

          <nav class="toc" id="toc">
            <h2>目录</h2>
            <ul>
              {toc.map((entry) => (
                <li>
                  <a href={`#${entry.id}`}>{entry.title}</a> <i class="internal-name">{entry.id}</i>
                </li>
              ))}
            </ul>
          </nav>

          {sections.map((section) => (
            <SectionView section={section} tools={tools} usedIds={usedIds} />
          ))}
        </div>
      </body>
    </html>
  );
}
