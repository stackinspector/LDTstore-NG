/** Hydration entry shared by every app page: fetch the payload, read the ICP, hydrate. */
import { hydrate } from "preact";
import { App } from "../app/app.tsx";
import type { AppRuntime, Icp } from "../../../build/types.ts";

const root = document.getElementById("app");

if (root) {
  const response = await fetch(root.dataset.src ?? "/data/tool.json", { cache: "no-cache" });
  const content: AppRuntime = await response.json();
  const blob = document.getElementById("icp")?.textContent;
  const icp: Icp | null = blob ? JSON.parse(blob) : null;
  hydrate(<App content={content} icp={icp} />, root);
}
