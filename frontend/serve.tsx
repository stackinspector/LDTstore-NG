/**
 * Serves the built site over HTTP so the island can run.
 *
 * ES modules do not load from `file://`, so opening `build/dist/tool/index.html`
 * directly gives you a page without JavaScript; this is the supported way to
 * preview a build.
 */
const root = new URL("../build/dist/", import.meta.url);
const port = Number(Deno.env.get("PORT") ?? 8001);

const TYPES: Record<string, string> = {
  html: "text/html; charset=utf-8",
  js: "text/javascript; charset=utf-8",
  css: "text/css; charset=utf-8",
  json: "application/json; charset=utf-8",
  png: "image/png",
  webp: "image/webp",
};

Deno.serve({ port, hostname: "127.0.0.1" }, async (request) => {
  const { pathname } = new URL(request.url);
  const key = pathname === "/" ? "tool/index.html" : pathname.replace(/^\//, "");
  try {
    const body = await Deno.readFile(new URL(key, root));
    const ext = key.split(".").pop() ?? "";
    return new Response(body, {
      headers: { "content-type": TYPES[ext] ?? "application/octet-stream" },
    });
  } catch {
    return new Response("not found\n", { status: 404 });
  }
});

console.log(`built site on http://127.0.0.1:${port}/`);
