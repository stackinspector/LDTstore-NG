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
import type { AppRuntime, Content, Icp, PageClassic, PagePlain } from "../build/types.ts";
import type { Roots } from "./src/lib/urls.ts";

type Job =
  | {
    out: string;
    page: "app";
    runtime: AppRuntime;
    icp: Icp | null;
    cssHref: string;
    dataSrc: string;
    noscript: string;
  }
  | {
    out: string;
    page: "plain";
    content: Content;
    pageData: PagePlain;
    css: string;
    roots: Roots;
  }
  | {
    out: string;
    page: "classic";
    pageData: PageClassic;
    icp: Icp | null;
    css: string;
    roots: Roots;
  };

const doc = (html: string) => "<!DOCTYPE html>\n" + html + "\n";

const input: { jobs: Job[] } = await new Response(Deno.stdin.readable).json();
const out: Record<string, string> = {};

for (const job of input.jobs) {
  if (job.page === "app") {
    out[job.out] = doc(
      renderToString(
        <AppPage
          content={job.runtime}
          icp={job.icp}
          cssHref={job.cssHref}
          dataSrc={job.dataSrc}
          noscript={job.noscript}
        />,
      ),
    );
  } else if (job.page === "plain") {
    out[job.out] = doc(
      renderToString(
        <PlainPage
          content={job.content}
          page={job.pageData}
          css={job.css}
          roots={job.roots}
        />,
      ),
    );
  } else {
    out[job.out] = doc(
      renderToString(
        <ClassicPage
          page={job.pageData}
          icp={job.icp}
          css={job.css}
          roots={job.roots}
        />,
      ),
    );
  }
}

console.log(JSON.stringify(out));
