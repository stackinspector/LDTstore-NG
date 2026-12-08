/**
 * The classic page (legacy domain): plain HTML, no JavaScript at all.
 *
 * Buttons become links, texts become justified paragraphs, and lists collapse
 * with the native `<details>` element — the legacy page toggled them with
 * `onclick="detail(...)"`, which cannot work once scripts are gone.
 *
 * The CSS is inlined for the same reason as the plain page: one file that can be
 * saved or served on its own.
 */
import { MarkdownInline } from "../components/Markdown.tsx";
import type { Roots } from "../lib/urls.ts";
import type {
  ClassicList,
  ClassicNode,
  ClassicSubNode,
  Icp,
  PageClassic,
} from "../../../build/types.ts";

/** Buttons and texts only: lists do not nest, which the types enforce. */
function SubNodeView(props: { node: ClassicSubNode; roots: Roots }) {
  return <NodeView node={props.node} roots={props.roots} />;
}

function NodeView(props: { node: ClassicNode; roots: Roots }) {
  const { node, roots } = props;

  if (node.type === "button") {
    const label = <MarkdownInline md={node.text} />;
    return (
      <p>
        {node.target
          ? <a class="button" href={`${roots.redirect}r/${node.target}`}>{label}</a>
          : <span class="button button-nolink">{label}</span>}
      </p>
    );
  }

  if (node.type === "text") {
    const className = node.notice ? "notice" : node.footer ? "text text-detail-footer" : "text";
    return (
      <span class={className}>
        <MarkdownInline md={node.text} />
      </span>
    );
  }

  const list: ClassicList = node;
  return (
    <details class="list" id={list.id}>
      <summary class="button button-detail">
        <MarkdownInline md={list.text} />
      </summary>
      <div class="detail-container">
        {node.content.map((child, index) => <SubNodeView node={child} roots={roots} key={index} />)}
      </div>
    </details>
  );
}

export function ClassicPage(
  props: { page: PageClassic; icp: Icp | null; css: string; roots: Roots },
) {
  const { page, icp, roots } = props;
  // the notice sits right under the heading, outside the 300px button column
  const notices = page.nodes.filter((node) => node.type === "text" && node.notice);
  const body = page.nodes.filter((node) => !(node.type === "text" && node.notice));
  return (
    <html lang="zh">
      <head>
        <meta charset="utf-8" />
        <meta name="viewport" content="width=device-width, initial-scale=1" />
        <meta name="color-scheme" content="light" />
        <meta name="referrer" content="never" />
        <title>{page.title}</title>
        <link rel="icon" type="image/png" href={`${roots.image}shared/laodi-64px.png`} />
        <link rel="shortcut icon" href={`${roots.image}shared/laodi-64px.png`} />
        <link rel="apple-touch-icon" href={`${roots.image}shared/laodi-512px.png`} />
        <style dangerouslySetInnerHTML={{ __html: props.css }} />
      </head>
      <body>
        <h1>
          <img class="logo" src={`${roots.image}shared/laodi-64px.png`} alt={page.title} />
          <span>{page.title}</span>
        </h1>

        {notices.map((node, index) => <NodeView node={node} roots={roots} key={index} />)}

        <div class="button-container">
          {body.map((node, index) => <NodeView node={node} roots={roots} key={index} />)}
        </div>

        {icp
          ? (
            <div id="footer-container">
              <p>
                <a class="link hidden" href={icp.href} target="_blank" rel="noopener">
                  <span>{icp.text}</span>
                </a>
              </p>
            </div>
          )
          : null}
      </body>
    </html>
  );
}
