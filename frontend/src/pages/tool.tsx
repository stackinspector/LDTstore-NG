/**
 * Document shell for the tool page.
 *
 * Everything visible is prerendered; the embedded JSON exists so the island can
 * hydrate with exactly the same props the server used (`#page-data` for the tile
 * grid, `#tools-data` for the tool sheets).
 */
import type { Tool, ToolPageContent } from "../types.ts";
import { ToolApp } from "../app/tool-app.tsx";

/** JSON safe to embed inside a <script> element. */
const embed = (value: unknown) => JSON.stringify(value).replaceAll("<", "\\u003c");

export function ToolPage(
  props: { content: ToolPageContent; tools: Record<string, Tool>; css: string },
) {
  return (
    <html lang="zh">
      <head>
        <meta charset="utf-8" />
        <meta name="viewport" content="width=device-width, initial-scale=1" />
        <meta name="color-scheme" content="dark" />
        <meta name="referrer" content="never" />
        <title>LDTools - LaodiTeachTips</title>
        <link
          rel="icon"
          href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'%3E%3Crect width='16' height='16' rx='4' fill='%23ffd75e'/%3E%3C/svg%3E"
        />
        <style dangerouslySetInnerHTML={{ __html: props.css }} />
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
        <script
          type="application/json"
          id="page-data"
          dangerouslySetInnerHTML={{ __html: embed(props.content) }}
        />
        <script
          type="application/json"
          id="tools-data"
          dangerouslySetInnerHTML={{ __html: embed(props.tools) }}
        />
        {/* TODO(builder): hashed filename from the content digest. */}
        <script type="module" src="/assets/tool.js" />
      </head>
      <body>
        <div id="app">
          <ToolApp content={props.content} tools={props.tools} />
        </div>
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
