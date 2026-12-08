/**
 * SSR entry used by the Rust builder.
 *
 * Reads a job list as JSON from stdin and writes `{ "<path>": "<html>" }` to
 * stdout — the documents never touch disk. The CSS was minified by the Rust
 * side and is passed in (inlined for plain/classic, linked for the app pages).
 */
import { renderToString } from "preact-render-to-string";

import { AppPage } from "./src/pages/app-page.tsx";
import { ClassicPage } from "./src/pages/classic.tsx";
import { PlainPage } from "./src/pages/plain.tsx";
// The job/protocol types are generated from `processor/src/ir.rs`
// (`RenderInput` / `RenderJob`), so the Rust builder and this script cannot drift.
import type { RenderInput } from "../build/types.ts";

const doc = (html: string) => "<!DOCTYPE html>\n" + html + "\n";

const input: RenderInput = await new Response(Deno.stdin.readable).json();
const out: Record<string, string> = {};

for (const job of input.jobs) {
  if (job.page === "app") {
    out[job.out] = doc(
      renderToString(
        <AppPage
          content={job.runtime}
          icp={job.icp}
          cssHref={job.css_href}
          jsSrc={job.js_src}
          dataSrc={job.data_src}
          noscript={job.noscript}
        />,
      ),
    );
  } else if (job.page === "plain") {
    out[job.out] = doc(
      renderToString(
        <PlainPage
          content={job.content}
          page={job.page_data}
          css={job.css}
          roots={job.roots}
        />,
      ),
    );
  } else {
    out[job.out] = doc(
      renderToString(
        <ClassicPage
          page={job.page_data}
          icp={job.icp}
          css={job.css}
          roots={job.roots}
        />,
      ),
    );
  }
}

Deno.stdout.write(new TextEncoder().encode(JSON.stringify(out)))
