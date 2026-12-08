#!/usr/bin/env python3
"""Shape the raw extraction into the IR the frontend consumes.

Input (intermediate, gitignored):   build/raw/{plain,tool}.json
Output (committed):                 mock/{content,page.plain,page.tool}.json

Rules encoded here
------------------
* one shared `content.json`; per-page files only carry layout and reference ids;
* `lists` unifies tool groups and categories (same shape, `kind` discriminates);
* `group_order` holds every group, including hidden ones, so the plain page can
  render a section for them while the graphical page filters them out;
* rich text is Markdown (`*_md`); the legacy copy button becomes `[📋](copy:…)`;
* every key is snake_case.
"""

from __future__ import annotations

import html as htmllib
import json
import re
from pathlib import Path

import handlist_min

HERE = Path(__file__).resolve().parent
FRONTEND = HERE.parent
BASE = FRONTEND.parent
RAW = FRONTEND / "../build/raw"
OUT = FRONTEND / "mock"


def md(source: str | None) -> str:
    """Convert the legacy inline HTML into the Markdown subset we render.

    Paragraph breaks become blank lines, `<br>` becomes a newline, and the copy
    buttons become `[📋](copy:…)` links. Source indentation is collapsed first so
    block-scalar whitespace does not leak into the text.
    """
    if not source:
        return ""

    PARA, BR = "\x00", "\x01"
    text = source.strip()
    # paragraph boundaries, then squeeze the source indentation
    text = re.sub(r"</p>\s*<p[^>]*>", PARA, text)
    text = re.sub(r"^\s*<p[^>]*>", "", text)
    text = re.sub(r"</p>\s*$", "", text)

    # inline markup first, so link labels may contain it
    text = re.sub(r"<b>(.*?)</b>", r"**\1**", text, flags=re.S)
    text = re.sub(r"<code>(.*?)</code>", r"`\1`", text, flags=re.S)
    text = re.sub(r"<br\s*/?>", BR, text)

    def link(match: re.Match[str]) -> str:
        attrs, label = match.group(1), match.group(2)
        copy = re.search(r"onclick=\"copy\('([^']*)'\)\"", attrs)
        href = re.search(r'href="([^"]*)"', attrs)
        if copy:
            return f"[{label}](copy:{copy.group(1)})"
        if href:
            return f"[{label}]({href.group(1)})"
        return label

    text = re.sub(r"<a\b([^>]*)>(.*?)</a>", link, text, flags=re.S)
    text = re.sub(r"<[^>]+>", "", text)
    text = htmllib.unescape(text)
    text = re.sub(r"[ \t\r\n]+", " ", text)
    # legacy line wraps leave spaces around CJK punctuation / bold markers
    text = re.sub(r"(?<=[，。；：、！？）】”]) +", "", text)
    text = re.sub(r" +(?=[，。；：、！？])", "", text)
    text = re.sub(r"(?<=[^\x00-\x7F]) +(?=\*\*)", "", text)
    text = re.sub(r"(?<=\*\*) +(?=[^\x00-\x7F])", "", text)
    text = text.replace(f" {BR} ", BR).replace(f" {BR}", BR).replace(f"{BR} ", BR)
    text = text.replace(f" {PARA} ", PARA).replace(f" {PARA}", PARA).replace(f"{PARA} ", PARA)
    text = text.replace(BR, "\n").replace(PARA, "\n\n")
    return text.strip()


def page_config(name: str) -> dict:
    return handlist_min.load(BASE / f"data/pages/{name}.handlist")


def footer_links(shared: list[dict], config: dict) -> list[dict]:
    items = list(shared) + list(config.get("footer") or [])
    links = []
    for item in items:
        link = {"label_md": item["text"]}
        if item["action"] == "side":
            link["side"] = item["target"]
        else:
            link["href"] = item["target"]
        links.append(link)
    return links


def page_titles(config: dict) -> tuple[str, str]:
    return config["title"]["page"], config["title"]["bar"]


def shape(plain: dict, tool: dict) -> tuple[dict, dict, dict]:
    sections = {section["id"]: section for section in plain["sections"]}
    lists: dict[str, dict] = {}
    order: list[str] = []

    for entry in plain["toc"]:
        gid = entry["id"]
        key = f"group:{gid}"
        order.append(key)
        section = sections.get(gid)
        if section is None:
            # present in the table of contents but not rendered by the legacy
            # build: this is the `non-index` group (hidden by design)
            lists[key] = {
                "kind": "group",
                "title": entry["title"],
                "single": False,
                "hidden": True,
                "ids": [],
                "cross": [],
                "cross_top": [],
                "cross_notes": {},
            }
            continue

        items = section["items"]
        lists[key] = {
            "kind": "group",
            "title": section["title"],
            "single": section["kind"] == "single",
            "hidden": False,
            "ids": [item["tool"] for item in items if item["role"] == "primary"],
            "cross": [item["tool"] for item in items if item["role"] == "cross"],
            "cross_top": [item["tool"] for item in items if item["role"] == "cross-top"],
            "cross_notes": {
                item["tool"]: md(item["note"])
                for item in items
                if item["role"] != "primary" and item.get("note")
            },
        }

    # group ids and category ids share one namespace in the source data (e.g.
    # `info` is both a group and a category), so keys are prefixed by kind
    for cid, title in tool["categoryTitles"].items():
        lists[f"category:{cid}"] = {
            "kind": "category",
            "title": title,
            "ids": tool["categoryMembers"].get(cid, []),
        }

    tools: dict[str, dict] = {}
    for tid, entry in plain["tools"].items():
        extra = tool["tools"].get(tid, {})
        record = {
            "id": tid,
            "title": entry["title"],
            "description_md": md(entry["description"]),
            "notice_md": md(entry["notice"]) or None,
            "links": [
                {
                    "href": link["href"],
                    "label_md": md(link["label"]),
                    "icon": link["icon"],
                    "route": link["route"],
                    "target": link["target"],
                }
                for link in entry["links"]
            ],
        }
        if extra.get("icon"):
            record["icon"] = extra["icon"]
        if extra.get("noIcon"):
            record["no_icon"] = True
        template = tool.get("templated", {}).get(tid)
        if template:
            # the link list is rendered as a tile matrix, sized by the template
            record["link_layout"] = "tiles"
            if template.get("icon_type") == "tool":
                record["tile_icon_type"] = "tool"
            if template.get("kind") == "downloads":
                # downloads go through the mirror route and get the 💾 mark
                record["links"] = [
                    {
                        **link,
                        "icon": "download",
                        "route": "mirror",
                        "href": link["href"].replace("/r2/", "/mirror/"),
                    }
                    for link in record["links"]
                ]
        tools[tid] = record

    content = {
        "lists": lists,
        "group_order": order,
        "tools": tools,
        "search": [{"text": text, "tool": tid} for text, tid in tool["all"].items()],
        "sides": {
            sid: {
                "title": side["title"],
                # sides parsed from the legacy HTML are converted; sides that come
                # from handlist are already Markdown
                "text_md": side["text"] if side.get("markdown") else md(side["text"]),
            }
            for sid, side in tool["sides"].items()
        },
    }

    # the plain page config is authored in handlist now, same as the processor reads it
    plain_handlist = handlist_min.load(BASE / "data/pages/tool-plain.handlist")
    page_plain = {
        "kind": "plain",
        "title": plain_handlist["title"]["page"],
        "bar": plain_handlist["title"]["bar"],
        "intro": {
            "title": plain_handlist["intro"]["title"],
            "text_md": plain_handlist["intro"]["text"],
        },
    }

    consts = handlist_min.load(BASE / "data/public/consts.handlist")
    shared_footer = handlist_min.load(BASE / "data/public/footer.handlist")
    tool_config = page_config("tool")
    tool_title, tool_bar = page_titles(tool_config)

    # The old page called side('drv') for a category item whose target is a tool
    # group: a dead click. The handlist authors it as `tool`, so keep the fixture
    # in sync with the processor's interpretation.
    views = tool["views"]
    group_ids = {key.removeprefix("group:") for key in content["lists"]}
    side_ids = set(content["sides"])
    for tab in views.values():
        for group in tab["groups"]:
            for item in group["items"]:
                action = item["action"]
                target = action.get("target")
                if action["kind"] == "side" and target not in side_ids and target in group_ids:
                    item["action"] = {"kind": "tool", "target": target}

    page_tool = {
        "kind": "tool",
        "page": {
            "title": tool_title,
            "brand": tool_bar,
            "image_root": consts["image_root"],
        },
        "board": tool["board"],
        "views": views,
        "footer": {
            "copyright_md": consts["copyright"],
            "links": footer_links(shared_footer, tool_config),
        },
    }

    return content, page_plain, page_tool


def unquote(key: str) -> str:
    quotes = ('"', "'")
    if len(key) >= 2 and key[0] == key[-1] and key[0] in quotes:
        return key[1:-1]
    return key


def build_consts() -> dict:
    """The build-time constants the frontend needs (see consts.handlist)."""
    consts = handlist_min.load(BASE / "data/public/consts.handlist")
    return {
        "icpreg": {
            "href": consts["icpreg"]["href"],
            "table": {unquote(k): v for k, v in consts["icpreg"]["table"].items()},
        },
        "noscript": {
            "home": consts["noscript"]["home"],
            "tool": consts["noscript"]["tool"],
        },
        "image_root": consts["image_root"],
    }


def main() -> None:
    plain = json.loads((RAW / "plain.json").read_text(encoding="utf-8"))
    tool = json.loads((RAW / "tool.json").read_text(encoding="utf-8"))
    content, page_plain, page_tool = shape(plain, tool)

    OUT.mkdir(parents=True, exist_ok=True)
    for name, data in (
        ("content.json", content),
        ("page.plain.json", page_plain),
        ("page.tool.json", page_tool),
        ("consts.json", build_consts()),
    ):
        path = OUT / name
        path.write_text(json.dumps(data, ensure_ascii=False, indent=1) , encoding="utf-8")
        print(f"  {name:18} {path.stat().st_size / 1024:6.1f} KiB")

    hidden = [gid for gid in content["group_order"] if content["lists"][gid].get("hidden")]
    print(
        f"  lists={len(content['lists'])} groups={len(content['group_order'])} "
        f"hidden={hidden} tools={len(content['tools'])} "
        f"search={len(content['search'])} sides={len(content['sides'])}"
    )


if __name__ == "__main__":
    main()
