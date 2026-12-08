#!/usr/bin/env python3
"""Build the LDTstore home page mock from the authored handlist data.

Output: frontend/mock/page.home.json

Unlike the tool page generator this reads no legacy HTML: `data/home/major.handlist`
and `data/home/sides.handlist` already carry everything (order, size, action), and
the URL rules for the `r` router / `subdomain` links live here.
"""

from __future__ import annotations

import json
from pathlib import Path

import handlist_min

HERE = Path(__file__).resolve().parent
FRONTEND = HERE.parent
BASE = FRONTEND.parent
OUT = FRONTEND / "mock/page.home.json"

ROUTER = "//r.ldt.pc.wiki/r/{name}/"
CONSTS = handlist_min.load(BASE / "data/public/consts.handlist")
IMAGE_ROOT = CONSTS["image_root"]
ICON = f"{IMAGE_ROOT}icon/{{name}}.webp"

# The footer is page chrome rather than tile content; the processor will move it
# into a page-level handlist once the page model exists.
FOOTER = {
    "copyright_md": "© 老弟一号工作室 × [Berylsoft](//r.ldt.pc.wiki/r/poweredby-1)",
    "links": [{"label_md": "关于本站/源代码", "side": "about"}],
}


def href_of(item: dict) -> str | None:
    action = item["action"]
    if action == "r":
        return ROUTER.format(name=item["name"])
    if action == "path":
        return item["path"]
    if action == "subdomain":
        return f"//{item['subdomain']}.pc.wiki/"
    return None


def action_of(item: dict) -> dict:
    if item["action"] in ("side", "tool", "category"):
        return {"kind": item["action"], "target": item["name"]}
    return {"kind": "none"}


def tile_of(item: dict, *, board: bool = False) -> dict:
    """One tile. Board tiles carry a size; side-panel tiles use a fixed grid."""
    name = item.get("name", "")
    icon = item.get("icon", name)
    return {
        "id": item["title"] or name,
        "title": item.get("title", ""),
        "icon": ICON.format(name=icon) if icon else None,
        "size": item["tile"],
        "href": href_of(item),
        "action": action_of(item),
    }


def side_of(entry: dict) -> dict:
    side: dict = {"title": entry["title"]}
    if entry.get("text"):
        side["text_md"] = entry["text"]
    tiles = []
    if entry.get("tiles"):
        tiles = [tile_of(item) for item in entry["tiles"]]
    if entry.get("templated_tiles"):
        templated = entry["templated_tiles"]
        template = templated["template"]
        for name in templated["tiles"]:
            item = {
                "tile": template["tile"],
                "action": template["action"],
                "name": name,
                "title": "",
                "icon": template.get("icon", name),
            }
            tiles.append(tile_of(item))
    if tiles:
        side["tiles"] = tiles
    return side


def main() -> int:
    board = []
    for group in handlist_min.load(BASE / "data/home/major.handlist"):
        entry: dict = {}
        if group.get("title"):
            entry["title"] = group["title"]
        entry["tiles"] = [tile_of(item, board=True) for item in group["tiles"]]
        board.append(entry)

    sides = {}
    for entry in handlist_min.load(BASE / "data/home/sides.handlist"):
        sides[entry["name"]] = side_of(entry)
    # the footer links into the shared "about" panel
    for entry in handlist_min.load(BASE / "data/public/sides.handlist"):
        sides.setdefault(entry["name"], side_of(entry))

    consts = handlist_min.load(BASE / "data/public/consts.handlist")
    shared_footer = handlist_min.load(BASE / "data/public/footer.handlist")
    config = handlist_min.load(BASE / "data/pages/home.handlist")
    page_title = config["title"]["page"]
    bar_title = config["title"]["bar"]
    links = []
    for item in list(shared_footer) + list(config.get("footer") or []):
        link = {"label_md": item["text"]}
        if item["action"] == "side":
            link["side"] = item["target"]
        else:
            link["href"] = item["target"]
        links.append(link)

    payload = {
        "kind": "home",
        "page": {
            "title": page_title,
            "brand": bar_title,
            "image_root": consts["image_root"],
        },
        "board": board,
        "sides": sides,
        "footer": {"copyright_md": consts["copyright"], "links": links},
    }

    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(payload, ensure_ascii=False, indent=1) , encoding="utf-8")
    print(
        f"wrote {OUT}\n  board={[(g.get('title', '—'), len(g['tiles'])) for g in board]} "
        f"sides={list(sides)}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
