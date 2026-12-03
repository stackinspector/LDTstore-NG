/**
 * Preview server: build to `build/dist/`, then serve that directory.
 *
 * `deno task dev` runs this under `--watch`, so an edit re-runs the build and
 * restarts the server. Serving the real artifact tree (instead of an in-memory
 * map) means the preview and `deno task build` can never disagree.
 *
 * `/` is a small index of every page in the build — the deployment root is the
 * LDTstore home page, which would otherwise be hard to find locally.
 */
import { buildToDisk, DIST } from "./build.tsx";

await buildToDisk();
const port = Number(Deno.env.get("PORT") ?? 8000);

const TYPES: Record<string, string> = {
  html: "text/html; charset=utf-8",
  js: "text/javascript; charset=utf-8",
  css: "text/css; charset=utf-8",
  json: "application/json; charset=utf-8",
  png: "image/png",
  webp: "image/webp",
};

/** Every prerendered page, main variants first. */
async function pages(): Promise<string[]> {
  const found: string[] = [];
  async function walk(dir: string) {
    for await (const entry of Deno.readDir(new URL(dir, DIST))) {
      const path = dir ? `${dir}/${entry.name}` : entry.name;
      if (entry.isDirectory) await walk(path);
      else if (entry.name.endsWith(".html")) found.push(path);
    }
  }
  await walk("");
  return found.sort((a, b) =>
    a.includes("-noreg") === b.includes("-noreg")
      ? a.localeCompare(b)
      : a.includes("-noreg")
      ? 1
      : -1
  );
}

const LABELS: Record<string, string> = {
  "home/index.html": "LDTstore 首页",
  "home/index-noreg.html": "LDTstore 首页（无备案号）",
  "tool/index.html": "LDTools 图形页",
  "tool/index-noreg.html": "LDTools 图形页（无备案号）",
  "plain.html": "LDTools 简洁版",
  "classic/index.html": "classic（ldtstore.com.cn）",
  "classic/index-noreg.html": "classic（无备案号）",
};

function indexHtml(found: string[]): string {
  const items = found.map((path) => {
    const label = LABELS[path] ?? path;
    return `<li><a href="/${path}">${label}</a> <code>/${path}</code></li>`;
  }).join("\n      ");
  return `<!DOCTYPE html>
<html lang="zh"><head><meta charset="utf-8"><title>预览</title>
<style>
  body { margin: 0; padding: 48px; background: #0b0d12; color: #e8eaf0;
         font: 15px/1.7 "Noto Sans SC", system-ui, sans-serif; }
  h1 { font-size: 20px; margin: 0 0 20px; }
  ul { padding-left: 18px; }
  li { margin: 6px 0; }
  a { color: #ffe5be; text-decoration: none; }
  a:hover { opacity: .75; }
  code { margin-left: 8px; color: #7b8090; font-size: 12px; }
  p { margin-top: 24px; color: #7b8090; font-size: 13px; }
</style></head>
<body>
  <h1>本地预览</h1>
  <ul>
      ${items}
  </ul>
  <p>产物目录 build/dist/；本页只在开发服务器上存在，不会进入构建。</p>
</body></html>`;
}

Deno.serve({ port, hostname: "127.0.0.1" }, async (request) => {
  const { pathname } = new URL(request.url);
  if (pathname === "/" || pathname === "/index.html") {
    const found = await pages();
    return new Response(indexHtml(found), {
      headers: { "content-type": "text/html; charset=utf-8", "cache-control": "no-store" },
    });
  }
  try {
    const body = await Deno.readFile(new URL(pathname.slice(1), DIST));
    const ext = pathname.split(".").pop() ?? "";
    return new Response(body, {
      headers: {
        "content-type": TYPES[ext] ?? "application/octet-stream",
        "cache-control": "no-store",
      },
    });
  } catch {
    return new Response("not found\n", { status: 404 });
  }
});

console.log(`preview    http://127.0.0.1:${port}/`);
console.log(`  · LDTstore 首页   /home/index.html`);
console.log(`  · LDTools 图形页  /tool/index.html`);
console.log(`  · LDTools 简洁版  /plain.html`);
