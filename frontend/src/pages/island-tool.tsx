/** Hydration entry for the tool page. */
import { hydrate } from "preact";
import { ToolApp } from "../app/tool-app.tsx";
import type { Tool, ToolPageContent } from "../types.ts";

const root = document.getElementById("app");
const pageData = document.getElementById("page-data");
const toolsData = document.getElementById("tools-data");

if (root && pageData?.textContent && toolsData?.textContent) {
  const content: ToolPageContent = JSON.parse(pageData.textContent);
  const tools: Record<string, Tool> = JSON.parse(toolsData.textContent);
  hydrate(<ToolApp content={content} tools={tools} />, root);
}
