/**
 * Build entry: prerender every page and bundle the islands, in memory.
 *
 * `deno task build` writes the result to `../build/dist/`; `dev.tsx` reuses the
 * same function and serves the map directly, so there is exactly one render
 * path and the dev server can never drift from the build.
 *
 * The content IR is read from `IR_DIR` (default `mock/`). Once the Rust
 * data-processor exists it emits the same three files into `build/ir/`, and the
 * build is pointed there; `mock/` then stays as the checked-in fixture the
 * processor is tested against.
 */
import { renderToString } from "preact-render-to-string";
import { AppPage } from "./src/pages/app-page.tsx";
import { ClassicPage } from "./src/pages/classic.tsx";
import { PlainPage } from "./src/pages/plain.tsx";
import type {
  AppRuntime,
  BuildConsts,
  Content,
  Icp,
  PageClassic,
  PageHome,
  PagePlain,
  PageTool,
} from "../build/types.ts";

const root = new URL("./", import.meta.url);
const encoder = new TextEncoder();

const doc = (html: string) => "<!DOCTYPE html>\n" + html + "\n";

/**
 * The 备案号 must be present in the served HTML — a regulator's scanner does
 * not run JavaScript, and on the legacy domain an ICP injected by JS nearly
 * cost the registration. So each page is emitted twice: with the record of the
 * build's own domain baked in, and without one (for hosts that need none).
 * The records themselves live in `data/public/consts.handlist`.
 */
const REGISTRY = "pc.wiki";

/**
 * Conservative CSS minifier — a stopgap.
 *
 * It only removes comments and collapses whitespace; real optimisation
 * (colour shortening, rule merging, calc folding) needs a real tool. The Rust
 * builder should use lightningcss and delete this function.
 *
 * Written by hand because the frontend build deliberately has no bundler or
 * npm dependencies, and `deno bundle` only handles JavaScript.
 *
 * Comments are dropped and whitespace is collapsed, but quoted strings are put
 * aside first (they hold data URIs) and whitespace around `+ - * /` is left
 * alone (calc() requires spaces around + and -).
 */
function minifyCss(css: string): string {
  const punct = "{};:,>~";
  let out = "";
  let space = false;
  let i = 0;
  while (i < css.length) {
    const ch = css[i];
    // comments are skipped; an apostrophe inside one must not start a string
    if (ch === "/" && css[i + 1] === "*") {
      const end = css.indexOf("*/", i + 2);
      i = end === -1 ? css.length : end + 2;
      space = true;
      continue;
    }
    if (ch === '"' || ch === "'") {
      let j = i + 1;
      while (j < css.length) {
        if (css[j] === "\\") {
          j += 2;
          continue;
        }
        if (css[j] === ch) {
          j++;
          break;
        }
        j++;
      }
      if (space && out !== "" && !punct.includes(out.at(-1)!)) out += " ";
      space = false;
      out += css.slice(i, j);
      i = j;
      continue;
    }
    if (/\s/.test(ch)) {
      space = true;
      i++;
      continue;
    }
    if (punct.includes(ch)) {
      if (ch === "}" && out.endsWith(";")) out = out.slice(0, -1);
      space = false;
      out += ch;
      i++;
      continue;
    }
    if (space && out !== "" && !punct.includes(out.at(-1)!)) out += " ";
    space = false;
    out += ch;
    i++;
  }
  return out;
}

async function text(path: string): Promise<string> {
  return await Deno.readTextFile(new URL(path, root));
}

/** `deno bundle` is the only external step; it stands in for a bundler. */
async function bundleIsland(path: string): Promise<Bytes> {
  const entry = new URL(path, root);
  const { code, stdout, stderr } = await new Deno.Command(Deno.execPath(), {
    args: ["bundle", "--platform", "browser", "--minify", "--quiet", entry.pathname],
    stdout: "piped",
    stderr: "piped",
  }).output();
  if (!code) return stdout;
  throw new Error(`deno bundle failed for ${path}:\n${new TextDecoder().decode(stderr)}`);
}

export type Bytes = Uint8Array<ArrayBuffer>;

/** Directory holding `content.json` / `page.*.json`; override with `IR_DIR`. */
export function irDir(): string {
  const dir = Deno.env.get("IR_DIR") ?? "mock";
  return dir.endsWith("/") ? dir : `${dir}/`;
}

export async function build(): Promise<Map<string, Bytes>> {
  const files = new Map<string, Bytes>();
  const ir = irDir();

  const buildConsts: BuildConsts = JSON.parse(await text(`${ir}consts.json`));
  const content: Content = JSON.parse(await text(`${ir}content.json`));
  const pagePlain: PagePlain = JSON.parse(await text(`${ir}page.plain.json`));
  const plainCss = minifyCss(await text("src/styles/plain.css"));
  files.set(
    "plain.html",
    encoder.encode(
      doc(
        renderToString(
          <PlainPage
            content={content}
            page={pagePlain}
            css={plainCss}
            imageRoot={buildConsts.image_root}
          />,
        ),
      ),
    ),
  );

  const pageTool: PageTool = JSON.parse(await text(`${ir}page.tool.json`));
  const pageHome: PageHome = JSON.parse(await text(`${ir}page.home.json`));
  // `kind` is the discriminant of the generated AppRuntime union, so it is
  // added explicitly here instead of living in the page payloads.
  const tool: AppRuntime = { kind: "tool", ...content, ...pageTool };
  const home: AppRuntime = { kind: "home", ...pageHome };
  const appCss = minifyCss(await text("src/styles/app.css"));

  // CSS is a shared, cacheable file (the builder will hash the name later).
  files.set("assets/app.css", encoder.encode(appCss));

  const pages: { dir: string; payload: AppRuntime; noscript: string }[] = [
    {
      dir: "tool",
      payload: tool,
      noscript: buildConsts.noscript.tool,
    },
    {
      dir: "home",
      payload: home,
      noscript: buildConsts.noscript.home,
    },
  ];

  // each page is emitted twice: with the registration of its own domain, and
  // without one (mirrors / domains that hold no record)
  const icpFor = (registry: string): Icp | null => {
    const text = buildConsts.icpreg.table[registry];
    return text ? { text, href: buildConsts.icpreg.href } : null;
  };

  const variants = (registry: string): { suffix: string; icp: Icp | null }[] => [
    { suffix: "", icp: icpFor(registry) },
    { suffix: "-noreg", icp: null },
  ];

  for (const page of pages) {
    for (const variant of variants(REGISTRY)) {
      files.set(
        `${page.dir}/index${variant.suffix}.html`,
        encoder.encode(
          doc(
            renderToString(
              <AppPage
                content={page.payload}
                icp={variant.icp}
                cssHref="/assets/app.css"
                dataSrc={`/data/${page.dir}.json`}
                noscript={page.noscript}
              />,
            ),
          ),
        ),
      );
    }
  }

  // The island fetches this at runtime instead of parsing an inlined <script>
  // blob, which also removes any need for `</script>`-safe escaping.
  // classic: static HTML, no bundle, and it carries the ldtstore.com.cn record
  const pageClassic: PageClassic = JSON.parse(await text(`${ir}page.classic.json`));
  const classicCss = minifyCss(await text("src/styles/classic.css"));
  for (const variant of variants("ldtstore.com.cn")) {
    files.set(
      `classic/index${variant.suffix}.html`,
      encoder.encode(
        doc(
          renderToString(
            <ClassicPage
              page={pageClassic}
              icp={variant.icp}
              css={classicCss}
              imageRoot={buildConsts.image_root}
            />,
          ),
        ),
      ),
    );
  }

  files.set("data/tool.json", encoder.encode(JSON.stringify(tool)));
  files.set("data/home.json", encoder.encode(JSON.stringify(pageHome)));
  files.set("assets/app.js", await bundleIsland("src/pages/island-app.tsx"));

  return files;
}

/** Where `buildToDisk` writes; also what the dev server serves. */
export const DIST = new URL("../build/dist/", root);

/** Build once and write the result to `build/dist/`. */
export async function buildToDisk(): Promise<Map<string, Bytes>> {
  console.log(`  ir ${irDir()}`);
  await Deno.remove(DIST, { recursive: true }).catch(() => {});
  const files = await build();
  let total = 0;
  for (const [path, bytes] of [...files].sort(([a], [b]) => a.localeCompare(b))) {
    const dest = new URL(path, DIST);
    await Deno.mkdir(new URL(".", dest), { recursive: true });
    await Deno.writeFile(dest, bytes);
    total += bytes.byteLength;
    console.log(`  ${path.padEnd(18)} ${(bytes.byteLength / 1024).toFixed(0)} KiB`);
  }
  console.log(`${files.size} files, ${(total / 1024).toFixed(0)} KiB -> build/dist/`);
  return files;
}

if (import.meta.main) {
  await buildToDisk();
}
