/**
 * Build entry: prerender every page and bundle the islands, in memory.
 *
 * `deno task build` writes the result to `../build/dist/`; `dev.tsx` reuses the
 * same function and serves the map directly, so there is exactly one render
 * path and the dev server can never drift from the build.
 */
import { renderToString } from "preact-render-to-string";
import { PlainPage } from "./src/pages/plain.tsx";
import { ToolPage } from "./src/pages/tool.tsx";
import type { PlainContent, Tool, ToolPageContent } from "./src/types.ts";

const root = new URL("./", import.meta.url);
const encoder = new TextEncoder();

const doc = (html: string) => "<!DOCTYPE html>\n" + html + "\n";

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

export async function build(): Promise<Map<string, Bytes>> {
  const files = new Map<string, Bytes>();

  const plain: PlainContent = JSON.parse(await text("mock/plain.json"));
  const plainCss = await text("src/styles/plain.css");
  files.set(
    "plain.html",
    encoder.encode(doc(renderToString(<PlainPage content={plain} css={plainCss} />))),
  );

  const content: ToolPageContent = JSON.parse(await text("mock/tool.json"));
  const tools: Record<string, Tool> = plain.tools;
  const toolCss = await text("src/styles/fluent.css");
  files.set(
    "tool/index.html",
    encoder.encode(doc(renderToString(<ToolPage content={content} tools={tools} css={toolCss} />))),
  );

  files.set("assets/tool.js", await bundleIsland("src/pages/island-tool.tsx"));

  return files;
}

if (import.meta.main) {
  const outDir = new URL("../build/dist/", root);
  await Deno.remove(outDir, { recursive: true }).catch(() => {});
  const files = await build();
  let total = 0;
  for (const [path, bytes] of [...files].sort(([a], [b]) => a.localeCompare(b))) {
    const dest = new URL(path, outDir);
    await Deno.mkdir(new URL(".", dest), { recursive: true });
    await Deno.writeFile(dest, bytes);
    total += bytes.byteLength;
    console.log(`  ${path.padEnd(18)} ${(bytes.byteLength / 1024).toFixed(0)} KiB`);
  }
  console.log(`${files.size} files, ${(total / 1024).toFixed(0)} KiB -> build/dist/`);
}
