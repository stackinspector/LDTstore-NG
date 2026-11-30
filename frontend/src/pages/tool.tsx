/**
 * Document shell for the tool page.
 *
 * Everything visible is prerendered; the embedded JSON exists so the island can
 * hydrate with exactly the same props the server used (`#page-data` for the tile
 * grid, `#tools-data` for the tool sheets).
 */
import type { ToolRuntime } from "../types.ts";

/** Registration record baked into the HTML so scanners can read it without JS. */
export interface Icp {
  text: string;
  href: string;
}
import { ToolApp } from "../app/tool-app.tsx";
import { Sprite } from "../components/Sprite.tsx";

export function ToolPage(props: { content: ToolRuntime; icp: Icp | null; cssHref: string }) {
  return (
    <html lang="zh">
      <head>
        <meta charset="utf-8" />
        <meta name="viewport" content="width=device-width, initial-scale=1" />
        <meta name="color-scheme" content="dark" />
        <meta name="referrer" content="never" />
        <title>LDTools - LaodiTeachTips</title>
        <link rel="icon" type="image/png" href="//s0.ldt.pc.wiki/image/shared/laodi-64px.png" />
        <link rel="shortcut icon" href="//s0.ldt.pc.wiki/image/shared/laodi-64px.png" />
        <link rel="apple-touch-icon" href="//s0.ldt.pc.wiki/image/shared/laodi-512px.png" />
        {
          /* CSS is an external, cacheable file; the inline sprite below is what
            has to stay in the document (the <use> references resolve locally). */
        }
        <link rel="stylesheet" href={props.cssHref} />
        {
          /* The wallpaper depends on the weekday, so it cannot be baked into the
            CSS at build time. Two lines, no dependency on the island. */
        }
        <script
          dangerouslySetInnerHTML={{
            __html:
              "(()=>{var d=new Date().getDay();document.documentElement.style.setProperty('--wallpaper','url(//s0.ldt.pc.wiki/image/bg/'+d+'.webp)')})()",
          }}
        />
        {/* TODO(builder): hashed filename from the content digest. */}
        <script type="module" src="/assets/tool.js" />
      </head>
      <body>
        <Sprite />
        <div id="app">
          <ToolApp content={props.content} icp={props.icp} />
        </div>
        {/* the same value the footer renders, so hydration matches */}
        <script
          type="application/json"
          id="icp"
          dangerouslySetInnerHTML={{ __html: JSON.stringify(props.icp) }}
        />
        <noscript>
          <p class="noscript">
            这是标准版页面，需要 JavaScript 才能打开工具详情。也可以使用{" "}
            <a href="plain.html">简洁版</a>，它不需要 JavaScript。
          </p>
        </noscript>
      </body>
    </html>
  );
}
