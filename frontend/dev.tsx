/**
 * Development server.
 *
 * `deno task dev` runs this with `--watch`; every edit re-runs the prerender and
 * the island bundle, then the process restarts and serves the new bytes. No
 * watcher, no HMR channel, no bundler daemon.
 */
import { build } from "./build.tsx";

const files = await build();
const port = Number(Deno.env.get("PORT") ?? 8000);

const TYPES: Record<string, string> = {
  html: "text/html; charset=utf-8",
  js: "text/javascript; charset=utf-8",
  css: "text/css; charset=utf-8",
  json: "application/json; charset=utf-8",
};

Deno.serve({ port, hostname: "127.0.0.1" }, (request) => {
  const { pathname } = new URL(request.url);
  const key = pathname === "/" ? "tool/index.html" : pathname.replace(/^\//, "");
  const body = files.get(key);
  if (!body) return new Response("not found\n", { status: 404 });
  const ext = key.split(".").pop() ?? "";
  return new Response(body, {
    headers: {
      "content-type": TYPES[ext] ?? "application/octet-stream",
      "cache-control": "no-store",
    },
  });
});

console.log(`tool page  http://127.0.0.1:${port}/`);
console.log(`plain page http://127.0.0.1:${port}/plain.html`);
