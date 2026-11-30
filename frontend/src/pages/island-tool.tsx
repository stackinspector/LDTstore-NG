/** Hydration entry for the tool page: fetch the content, read the ICP, hydrate. */
import { hydrate } from "preact";
import { ToolApp } from "../app/tool-app.tsx";
import type { Icp } from "./tool.tsx";
import type { ToolRuntime } from "../types.ts";

const root = document.getElementById("app");

if (root) {
  const response = await fetch("/data/tool.json", { cache: "no-cache" });
  const content: ToolRuntime = await response.json();
  const icpBlob = document.getElementById("icp")?.textContent;
  const icp: Icp | null = icpBlob ? JSON.parse(icpBlob) : null;
  hydrate(<ToolApp content={content} icp={icp} />, root);
}
