/**
 * Document shell shared by every page that loads the app bundle (LDTools and
 * the LDTstore home). Only the payload, the title and the footer differ.
 *
 * Everything visible is prerendered; `#app` carries `data-src` so the island
 * knows which JSON to fetch for hydration.
 */
import { App } from "../app/app.tsx";
import { Sprite } from "../components/Sprite.tsx";
import type { AppRuntime, Icp } from "../../../build/types.ts";

export interface AppPageProps {
  content: AppRuntime;
  icp: Icp | null;
  cssHref: string;
  /** Absolute or root-relative URL of the island bundle. */
  jsSrc: string;
  /** Runtime payload for the island; the prerender used the same object. */
  dataSrc: string;
  /** Shown when the island is unavailable (e.g. `file://`). */
  noscript?: string;
}

export function AppPage(props: AppPageProps) {
  const imageRoot = props.content.page.roots.image;
  return (
    <html lang="zh" data-page={props.content.kind}>
      <head>
        <meta charset="utf-8" />
        <meta name="viewport" content="width=device-width, initial-scale=1" />
        <meta name="color-scheme" content="dark" />
        <meta name="referrer" content="never" />
        <title>{props.content.page.title}</title>
        <link rel="icon" type="image/png" href={`${imageRoot}shared/laodi-64px.png`} />
        <link rel="shortcut icon" href={`${imageRoot}shared/laodi-64px.png`} />
        <link rel="apple-touch-icon" href={`${imageRoot}shared/laodi-512px.png`} />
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
              `(()=>{var d=new Date().getDay();document.documentElement.style.setProperty('--wallpaper','url(${imageRoot}bg/'+d+'.webp)')})()`,
          }}
        />
        {/* TODO(builder): hashed filename from the content digest. */}
        <script type="module" src={props.jsSrc} />
      </head>
      <body>
        <Sprite />
        <div id="app" data-src={props.dataSrc}>
          <App content={props.content} icp={props.icp} />
        </div>
        {/* the same value the footer renders, so hydration matches */}
        <script
          type="application/json"
          id="icp"
          dangerouslySetInnerHTML={{ __html: JSON.stringify(props.icp) }}
        />
        {props.noscript ? <noscript>{props.noscript}</noscript> : null}
      </body>
    </html>
  );
}
