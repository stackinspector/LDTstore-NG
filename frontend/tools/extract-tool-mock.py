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
from html.parser import HTMLParser
from pathlib import Path

HERE = Path(__file__).resolve().parent
FRONTEND = HERE.parent
DEFAULT_INPUT = FRONTEND.parents[1] / "snapshot/prod/tool/index.html"
RAW = FRONTEND / "../build/raw"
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


def tile_of(node: Node) -> dict:
    classes = node.classes
    size = classes[1] if len(classes) > 1 else "s2"
    img = node.find("img")
    heading = next((node.find(t) for t in ("h1", "h2", "h3", "h4", "h5") if node.find(t)), None)
    parent_link = node.attrs.get("href")
    return {
        "id": (img.attrs.get("alt") if img else None) or (heading.text() if heading else ""),
        "title": heading.text() if heading else "",
        "icon": img.attrs.get("src") if img else None,
        "size": size,
        "href": parent_link,
        "action": action_of(node),
    }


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

    def tiles_of(container: Node) -> list[dict]:
        return [tile_of(n) for n in container.find_all("div") if "tile" in n.classes]

    def link_href(node: Node) -> str | None:
        parent = None
        for candidate in root.find_all("a"):
            if node in candidate.children:
                parent = candidate
                break
        return parent.attrs.get("href") if parent else None

    vertical = find_class(root, "tile-grid-vertical")
    middle = find_class(root, "tile-grid-middle")
    assert vertical and middle

    parents: dict[int, Node] = {}

    def index_parents(node: Node) -> None:
        for child in node.children:
            if isinstance(child, Node):
                parents[id(child)] = node
                index_parents(child)

    index_parents(root)

    def inside(node: Node, ancestor: Node) -> bool:
        current = parents.get(id(node))
        while current is not None:
            if current is ancestor:
                return True
            current = parents.get(id(current))
        return False

    left = []
    for node in vertical.find_all("div"):
        if "tile" in node.classes:
            tile = tile_of(node)
            tile["href"] = link_href(node)
            left.append(tile)

    groups = []
    current = None
    for child in middle.children:
        if not isinstance(child, Node):
            continue
        if "title" in child.classes:
            current = {"title": child.text(), "tiles": []}
            groups.append(current)
        elif "tile" in child.classes and current is not None:
            tile = tile_of(child)
            tile["href"] = link_href(child)
            current["tiles"].append(tile)

    # the remaining tiles are direct children of the <template>
    loose = []
    for node in root.find_all("div"):
        if "tile" not in node.classes:
            continue
        if inside(node, vertical) or inside(node, middle):
            continue
        tile = tile_of(node)
        tile["href"] = link_href(node)
        loose.append(tile)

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
                        "icon": img.attrs.get("src") if img else None,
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

    # The legacy grid let nine tiles flow after the middle column.  Eight of them
    # are category shortcuts; `other-tool` actually belongs to the "工具下载"
    # group whose title was emitted without any tile of its own.
    download = [t for t in loose if t["action"].get("target") == "other-tool"]
    categories = [t for t in loose if t["action"].get("target") != "other-tool"]
    for group in groups:
        if group["title"] == "工具下载":
            group["tiles"].extend(download)
    groups = [g for g in groups if g["tiles"]]


    # The board is specified by the design slide (演示文稿1.pptx): four groups of
    # tiles with an explicit size per tile. Coordinates in that slide (1.16in
    # unit, 0.16in gutter) map 1:1 onto "small" (1x1), "wide" (2x1), "large" (2x2).
    board_spec = [
        ("关于", [
            ("PCWiki Beta", "large"),
            ("测试文档", "wide"),
            ("简洁版", "large"),
            ("站点说明、赞助", "wide"),
        ]),
        ("工具集合", [
            ("图吧工具箱", "small"), ("卡吧工具箱", "small"),
            ("Dism++", "small"), ("工具站推荐", "small"),
        ]),
        ("站点链接", [
            ("系统镜像", "small"), ("官网驱动", "small"),
            ("天梯图与数据", "small"), ("教程集合", "small"),
        ]),
        ("工具下载", [
            ("配置检测", "wide"), ("CPU工具", "small"), ("内存工具", "small"),
            ("显卡工具", "small"), ("硬盘工具", "small"), ("系统安装", "small"),
            ("稳定性测试", "small"), ("外设工具", "small"), ("其他工具", "small"),
        ]),
    ]

    by_title = {t["title"]: t for t in [*left, *(tt for g in groups for tt in g["tiles"]), *categories]}
    board = []
    for group_title, entries in board_spec:
        tiles = []
        for tile_title, size in entries:
            tile = dict(by_title[tile_title])
            tile["size"] = size
            tiles.append(tile)
        board.append({"title": group_title, "tiles": tiles})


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

    # per-tool extras: whether it has an icon, and its websites_tile matrix
    no_icon: set[str] = set()
    tool_icons: dict[str, str] = {}
    tile_links: dict[str, list[dict]] = {}
    for m in re.finditer(r'<template id="tool-([^"]+)">(.*?)</template>', html, re.S):
        tid, body = m.group(1), m.group(2)
        title_m = re.search(r'<div class="item-title">(.*?)</div>', body, re.S)
        if title_m and "<img" not in title_m.group(1):
            no_icon.add(tid)
        icon_m = re.search(r'<div class="item-title">.*?<img src="([^"]+)"', body, re.S)
        if icon_m:
            tool_icons[tid] = icon_m.group(1)
        tiles = [
            {"href": t.group(1), "icon": t.group(2)}
            for t in re.finditer(
                r'<a target="_blank" class="tile-link" href="([^"]+)"><div class="tile[^"]*"><img src="([^"]+)"',
                body,
            )
        ]
        if tiles:
            tile_links[tid] = tiles

    # websites_tile carries the labels; the legacy markup has no text in these
    # tiles. The data processor will read this from `tools.handlist`.
    DRV_LABELS = [
        "英特尔", "AMD", "英伟达（新）", "英伟达（旧）", "华硕", "微星", "华擎",
        "铭瑄", "映泰", "寄嘉", "七彩虹", "影驰", "梅捷", "圣旗", "昂达",
    ]
    for tile, label in zip(tile_links.get("drv", []), DRV_LABELS, strict=False):
        tile["title"] = label

    tools_payload = json.loads((RAW / "plain.json").read_text(encoding="utf-8"))["tools"]
    for tid, tool in tools_payload.items():
        tool.pop("note", None)
        if tid in no_icon:
            tool["noIcon"] = True
        if tid in tool_icons:
            tool["icon"] = tool_icons[tid]
        if tid in tile_links:
            tiles = [
                {"href": t["href"], "icon": t["icon"], "title": t.get("title", "")}
                for t in tile_links[tid]
            ]
            tool["tiles"] = tiles
            # the plain page flattens these tiles into ordinary links; drop the
            # duplicates so the detail shows the matrix once
            covered = {t["href"].rstrip("/").rsplit("/", 1)[-1] for t in tiles}
            tool["links"] = [l for l in tool["links"] if l["target"] not in covered]

    payload = {
        "board": board,
        "views": views,
        "tools": tools_payload,
        "toolGroups": tool_groups,
        "categoryMembers": category_members,
        "categoryTitles": category_titles,
        "all": all_map,
        "sides": sides,
        "categoryMembers": category_members,
        "categoryTitles": category_titles,
    }
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps(payload, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")

    print(f"wrote {output}")
    print(
        f"  hero={len(left)} groups={[ (g['title'], len(g['tiles'])) for g in groups ]} "
        f"categories={len(categories)} views=tool:{len(views['tool']['groups'])} "
        f"link:{len(views['link']['groups'])}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
