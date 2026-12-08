/**
 * URL assembly lives in the frontend.
 *
 * The IR carries names and two roots (`image_root`, `redirect_root`) instead of
 * a fully qualified URL per entry: the prefixes are identical for hundreds of
 * records, so repeating them costs bandwidth and decompression time for no
 * benefit.
 */
import type { LinkRoute, SiteRoots, TileAction } from "../../../build/types.ts";

export type { SiteRoots };

export const iconUrl = (roots: SiteRoots, name: string): string =>
  `${roots.image}icon/${name}.webp`;

export const toolIconUrl = (roots: SiteRoots, name: string): string =>
  `${roots.image}icon-tool/${name}.webp`;

/** Tool links have no trailing slash; the redirect host takes care of the rest. */
export const linkHref = (roots: SiteRoots, route: LinkRoute, target: string): string =>
  `${roots.redirect}${route}/${target}`;

export const subdomainUrl = (name: string): string => `//${name}.pc.wiki/`;

/** Resolves a tile action to an href, or `null` for app interactions. */
export function actionHref(roots: SiteRoots, action: TileAction): string | null {
  const target = action.target ?? "";
  switch (action.kind) {
    case "r":
    case "r2":
    case "mirror":
      return target ? `${roots.redirect}${action.kind}/${target}/` : null;
    case "path":
      return target || null;
    case "subdomain":
      return target ? subdomainUrl(target) : null;
    default:
      return null;
  }
}
