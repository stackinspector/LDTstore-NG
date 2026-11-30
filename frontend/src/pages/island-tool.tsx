/** Hydration entry for the tool page: fetch the content, then hydrate. */
import { hydrate } from "preact";
import { ToolApp } from "../app/tool-app.tsx";
import type { ToolPageContent } from "../types.ts";

const root = document.getElementById("app");

if (root) {
  const response = await fetch("/data/page.json", { cache: "no-cache" });
  const content: ToolPageContent = await response.json();
  hydrate(<ToolApp content={content} />, root);
}
