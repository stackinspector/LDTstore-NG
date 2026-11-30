/** Hydration entry for the tool page. */
import { hydrate } from "preact";
import { ToolApp } from "../app/tool-app.tsx";
import type { ToolPageContent } from "../types.ts";

const root = document.getElementById("app");
const pageData = document.getElementById("page-data");

if (root && pageData?.textContent) {
  const content: ToolPageContent = JSON.parse(pageData.textContent);
  hydrate(<ToolApp content={content} />, root);
}
