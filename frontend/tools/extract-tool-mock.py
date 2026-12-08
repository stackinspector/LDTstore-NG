#!/usr/bin/env python3
"""Derive the tool-page mock (tiles + category groups) from the legacy build.

Tools themselves are already in `build/raw/plain.json`; this adds the tile grid and
the two category tabs, so the graphical prototype renders real content.

Input:  ../ldtstore-homepage/snapshot/prod/tool/index.html
Output: build/raw/tool.json (intermediate)
"""

from __future__ import annotations

import json
import re
import sys
import handlist_min
from html.parser import HTMLParser
from pathlib import Path

HERE = Path(__file__).resolve().parent
FRONTEND = HERE.parent
BASE = FRONTEND.parent
DEFAULT_INPUT = FRONTEND.parents[1] / "snapshot/prod/tool/index.html"
RAW = FRONTEND / "../build/raw"
IMAGE_ROOT = handlist_min.load(BASE / "data/public/consts.handlist")["image_root"]


def image_url(src: str) -> str:
    """Rewrite a legacy snapshot image URL onto the current `image_root`."""
    match = re.search(r"/image/(.*)$", src)
    return f"{IMAGE_ROOT}{match.group(1)}" if match else src
DEFAULT_OUTPUT = RAW / "tool.json"

VOID = {"br", "hr", "img", "input", "link", "meta", "use", "source", "col"}


class Node:
    def __init__(self, tag: str, attrs: dict[str, str]):
        self.tag = tag
        self.attrs = attrs
        self.children: list["Node | str"] = []

    def find_all(self, tag: str) -> list["Node"]:
        out = []
        for child in self.children:
            if isinstance(child, Node):
                if child.tag == tag:
                    out.append(child)
                out.extend(child.find_all(tag))
        return out

    def find(self, tag: str) -> "Node | None":
        found = self.find_all(tag)
        return found[0] if found else None

    def text(self) -> str:
        return "".join(
            child if isinstance(child, str) else child.text() for child in self.children
        ).strip()

    @property
    def classes(self) -> list[str]:
        return self.attrs.get("class", "").split()


class Tree(HTMLParser):
    def __init__(self) -> None:
        super().__init__(convert_charrefs=True)
        self.root = Node("#root", {})
        self.stack = [self.root]

    def handle_starttag(self, tag, attrs):
        node = Node(tag, dict(attrs))
        self.stack[-1].children.append(node)
        if tag not in VOID:
            self.stack.append(node)

    def handle_startendtag(self, tag, attrs):
        self.stack[-1].children.append(Node(tag, dict(attrs)))

    def handle_endtag(self, tag):
        # the legacy markup closes <img>, and keeps </div> balanced enough for us
        for i in range(len(self.stack) - 1, 0, -1):
            if self.stack[i].tag == tag:
                del self.stack[i:]
                return

    def handle_data(self, data):
        if data.strip():
            self.stack[-1].children.append(data)


def action_of(node: Node) -> dict:
    onclick = node.attrs.get("onclick")
    if onclick:
        m = re.match(r"(\w+)\('([^']*)'\)", onclick)
        if m:
            return {"kind": m.group(1), "target": m.group(2)}
    return {"kind": "none"}


def main(argv: list[str]) -> int:
    source = Path(argv[0]) if argv else DEFAULT_INPUT
    output = Path(argv[1]) if len(argv) > 1 else DEFAULT_OUTPUT
    html = source.read_text(encoding="utf-8")

    def template(name: str) -> str:
        m = re.search(rf'<template id="{name}">(.*?)</template>', html, re.S)
        assert m, name
        return m.group(1)

    parser = Tree()
    parser.feed(template("major-tiles"))
    root = parser.root

    def find_class(node: Node, cls: str) -> Node | None:
        if cls in node.classes:
            return node
        for child in node.children:
            if isinstance(child, Node):
                found = find_class(child, cls)
                if found:
                    return found
        return None


    # category membership, so a `category` tile can open the right list
    data = re.search(r"window\.__DATA__=(\{.*?\})</script>", html, re.S)
    category_members: dict[str, list[str]] = {}
    category_titles: dict[str, str] = {}
    tool_groups: dict[str, dict] = {}
    if data:
        parsed = json.loads(data.group(1)).get("tool", {})
        for name, value in parsed.get("category", {}).items():
            category_members[name] = value.get("list", [])
            category_titles[name] = value.get("title", name)
        for name, value in parsed.get("index", {}).items():
            # every tile with action `tool` opens this list, not a single tool
            tool_groups[name] = {
                "title": value.get("title", name),
                "single": bool(value.get("single")),
                "list": value.get("list", []),
                "cross": value.get("cross_list", []),
                "crossTop": value.get("cross_top_list", []),
            }

    # category tabs
    parser = Tree()
    parser.feed(template("major-category"))
    root = parser.root

    cat_parents: dict[int, Node] = {}

    def index_cat_parents(node: Node) -> None:
        for child in node.children:
            if isinstance(child, Node):
                cat_parents[id(child)] = node
                index_cat_parents(child)

    index_cat_parents(root)

    def wrapping_href(node: Node) -> str | None:
        current = cat_parents.get(id(node))
        while current is not None:
            if current.tag == "a" and current.attrs.get("href"):
                return current.attrs["href"]
            current = cat_parents.get(id(current))
        return None

    def parse_tab(container_id: str) -> list[dict]:
        container = find_class(root, container_id) if container_id.startswith("tool") else None
        if container is None:
            container = next(
                (n for n in root.find_all("div") if n.attrs.get("id") == container_id), None
            )
        assert container, container_id
        out = []
        for group in [n for n in container.find_all("div") if "category-group" in n.classes]:
            title_node = next(
                (n for n in group.find_all("div") if "category-group-title" in n.classes), None
            )
            items = []
            for item in [n for n in group.find_all("div") if "category-item" in n.classes]:
                img = item.find("img")
                items.append(
                    {
                        "title": item.text(),
                        "icon": image_url(img.attrs.get("src")) if img else None,
                        "href": wrapping_href(item),
                        "action": action_of(item),
                    }
                )
            out.append({"title": title_node.text() if title_node else "", "items": items})
        return out

    views = {
        "tool": {"title": "工具部分", "groups": parse_tab("tool-list")},
        "link": {"title": "站内菜单", "groups": parse_tab("link-list")},
    }

    # The tile board is authored in data/tool/major.handlist: group order, tile
    # order and each tile's size (`tile: small|wide|large`) all come from there.
    board = []
    for group in handlist_min.load(BASE / "data/tool/major.handlist"):
        tiles = []
        for item in group["tiles"]:
            name = item.get("name")
            action = item["action"]
            href = None
            if action == "r":
                href = f"//r.ldt.pc.wiki/r/{name}/"
                resolved = {"kind": "none"}
            elif action == "path":
                href = item["path"]
                resolved = {"kind": "none"}
            elif action == "side":
                resolved = {"kind": "side", "target": name}
            elif action in ("tool", "category"):
                resolved = {"kind": action, "target": name}
            else:
                raise SystemExit(f"unknown tile action {action!r}: {item['title']}")
            icon = item.get("icon", name)
            tiles.append({
                "id": item["title"],
                "title": item["title"],
                "icon": f"{IMAGE_ROOT}icon/{icon}.webp",
                "size": item["tile"],
                "href": href,
                "action": resolved,
            })
        board.append({"title": group["title"], "tiles": tiles})

    # ---- everything below feeds the tool list, the side panels and search ----

    # search index: "title + keywords" -> tool id (the legacy search behaviour)
    all_map = {}
    if data:
        all_map = json.loads(data.group(1)).get("tool", {}).get("all", {})

    # side panels ("说明", "关于本站") are prerendered templates in the old page
    sides = {}
    for m in re.finditer(r'<template id="side-([^"]+)">(.*?)</template>', html, re.S):
        name, body = m.group(1), m.group(2)
        title = re.search(r'<div class="title">(.*?)</div>', body, re.S)
        text = re.search(r'<div class="text( small)?">(.*?)</div>', body, re.S)
        if not title or not re.sub(r"<[^>]+>", "", title.group(1)).strip():
            continue
        sides[name] = {
            "title": re.sub(r"<[^>]+>", "", title.group(1)).strip(),
            "text": text.group(2).strip() if text else "",
        }

    # the "about" panel is authored in data/public/sides.handlist; take it from
    # there so both pages show the same text
    for entry in handlist_min.load(BASE / "data/public/sides.handlist"):
        sides[entry["name"]] = {
            "title": entry["title"],
            "text": entry.get("text", ""),
            "markdown": True,
        }

    # per-tool extras: whether it has an icon
    no_icon: set[str] = set()
    tool_icons: dict[str, str] = {}
    for m in re.finditer(r'<template id="tool-([^"]+)">(.*?)</template>', html, re.S):
        tid, body = m.group(1), m.group(2)
        title_m = re.search(r'<div class="item-title">(.*?)</div>', body, re.S)
        if title_m and "<img" not in title_m.group(1):
            no_icon.add(tid)
        icon_m = re.search(r'<div class="item-title">.*?<img src="([^"]+)"', body, re.S)
        if icon_m:
            tool_icons[tid] = image_url(icon_m.group(1))

    # `templated_tiles`: the tool's links are rendered as a 3-column matrix.
    # The authored list lives in data/tool/tools.handlist; only the template
    # metadata is needed here (the links themselves come from the plain page).
    templated: dict[str, dict] = {}
    icons: dict[str, str] = {}
    for group in handlist_min.load(BASE / "data/tool/tools.handlist"):
        for item in group.get("list", []):
            if not isinstance(item, dict):
                continue
            if item.get("icon"):
                icons[item["name"]] = f"{IMAGE_ROOT}icon-tool/{item['icon']}.webp"
            block = item.get("templated_tiles")
            if not block:
                continue
            template = block["template"]
            templated[item["name"]] = {
                "icon_type": template.get("icon_type"),
                "kind": template.get("kind", "websites"),
                "size": template["tile"],
                "tiles": block["tiles"],
            }

    tools_payload = json.loads((RAW / "plain.json").read_text(encoding="utf-8"))["tools"]
    for tid, tool in tools_payload.items():
        tool.pop("note", None)
        if tid in no_icon:
            tool["noIcon"] = True
        if tid in tool_icons:
            tool["icon"] = tool_icons[tid]
        # the authored handlist overrides the icon even when the legacy page did
        # not use it (e.g. vcrt-latest -> vcrtpack)
        if tid in icons:
            tool["icon"] = icons[tid]

    payload = {
        "board": board,
        "views": views,
        "tools": tools_payload,
        "templated": templated,
        "toolGroups": tool_groups,
        "categoryMembers": category_members,
        "categoryTitles": category_titles,
        "all": all_map,
        "sides": sides,
        "categoryMembers": category_members,
        "categoryTitles": category_titles,
    }
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps(payload, ensure_ascii=False, indent=2) , encoding="utf-8")

    print(f"wrote {output}")
    print(
        f"  board={[ (g['title'], len(g['tiles'])) for g in board ]} "
        f"views=tool:{len(views['tool']['groups'])} "
        f"link:{len(views['link']['groups'])}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
