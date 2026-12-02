#!/usr/bin/env python3
"""Derive the frontend mock data from the golden snapshot of the old plain page.

This is a one-off provenance tool, not part of the build.  It exists so that
the first version of the new front end renders *real* content instead of
invented fixtures, and so that the shape of the intermediate can be traced
back to a concrete source.

Input:  ../ldtstore-homepage/snapshot/prod/tool/plain.html
Output: build/raw/plain.json (intermediate)

The output is a *view-oriented* model (tools de-duplicated, sections ordered,
links resolved), which is also the first draft of the interface the Rust data
processor will have to produce.  Expect it to change once the graphical pages
are designed.
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
FRONTEND = HERE.parent
DEFAULT_INPUT = FRONTEND.parents[1] / "snapshot/prod/tool/plain.html"
DEFAULT_OUTPUT = FRONTEND / "../build/raw/plain.json"

H2 = re.compile(r'<h2 id="([^"]+)">(.*?)</h2>', re.S)
H3 = re.compile(r'<h3 id="([^"]+)">(.*?)</h3>', re.S)
P = re.compile(r"<p>(.*?)</p>", re.S)
LINK = re.compile(
    r'<span><a target="_blank" href="([^"]+)">(.*?)</a> <i>\[([a-z0-9]+)\] ([^<]+)</i><br></span>',
    re.S,
)
HINT = re.compile(r'<i class="hint">\[(cross-top|cross|single)\]</i>')
TOC_ITEM = re.compile(r'<p><a href="#([^"]+)">(.*?)</a> <i>([^<]+)</i></p>', re.S)

ICONS = {"\U0001f517": "link", "\U0001f4be": "download"}  # 🔗 💾


def strip_tags(html: str) -> str:
    return re.sub(r"<[^>]+>", "", html)


def parse_header(header: str) -> tuple[str, str, str | None]:
    """`标题 <i>name</i> <i class="hint">[single]</i> <a class="toc">` -> parts."""
    hint_match = HINT.search(header)
    hint = hint_match.group(1) if hint_match else None
    bare = re.sub(r'<a class="toc".*?</a>', "", header, flags=re.S)
    bare = HINT.sub("", bare).strip()
    match = re.match(r"^(.*?)\s*<i>(.*?)</i>\s*$", bare, re.S)
    assert match, f"unparsable header: {header!r}"
    return match.group(1).strip(), match.group(2).strip(), hint


def parse_links(html: str) -> list[dict]:
    links = []
    for href, label, route, target in LINK.findall(html):
        icon = "link"
        for emoji, kind in ICONS.items():
            if label.startswith(emoji):
                label, icon = label[len(emoji) :], kind
                break
        links.append({"href": href, "label": label, "icon": icon, "route": route, "target": target})
    return links


def parse_body(body: str) -> dict:
    """Parse one tool body: description, links, notice, and any trailing note."""
    description = None
    notice = None
    links: list[dict] = []
    leftovers: list[str] = []
    cursor = 0

    for match in P.finditer(body):
        pre = body[cursor : match.start()].strip()
        if pre:
            leftovers.append(pre)
        cursor = match.end()
        inner = match.group(1).strip()

        if inner.startswith("<span><a "):
            links.extend(parse_links(inner))
        elif inner.startswith("<b>注意事项</b>"):
            notice = re.sub(r"^<b>注意事项</b><br>", "", inner)
        elif description is None:
            description = inner
        else:
            leftovers.append(inner)

    tail = body[cursor:].strip()
    if tail:
        leftovers.append(tail)

    return {
        "description": description or "",
        "notice": notice,
        "links": links,
        # cross references carry a note that the old generator emitted as a bare
        # text node after the tool body
        "note": "\n".join(leftovers) if leftovers else None,
    }


def main(argv: list[str]) -> int:
    source = Path(argv[0]) if argv else DEFAULT_INPUT
    output = Path(argv[1]) if len(argv) > 1 else DEFAULT_OUTPUT
    html = source.read_text(encoding="utf-8")
    # The legacy page ships its toggle script inline; it is page chrome, not
    # content, and must not leak into a tool's trailing "note".
    html = re.sub(r"<script.*?</script>", "", html, flags=re.S)

    # page intro ("说明")
    intro_block = re.search(r'<h2 class="notice">(.*?)</h2>\s*<p class="notice">(.*?)</p>', html, re.S)
    intro_title = intro_block.group(1).strip() if intro_block else "说明"
    intro_body = intro_block.group(2).strip() if intro_block else ""

    # table of contents
    toc_region = re.search(r'<h2 id="toc">.*?</h2>(.*?)<h2 id=', html, re.S).group(1)
    toc = [
        {"id": ident, "title": strip_tags(title).strip()}
        for ident, title, _ in TOC_ITEM.findall(toc_region)
    ]

    # sections
    headers = list(H2.finditer(html))
    tools: dict[str, dict] = {}
    sections: list[dict] = []

    for index, match in enumerate(headers):
        section_id, header = match.group(1), match.group(2)
        if section_id == "toc":
            continue
        end = headers[index + 1].start() if index + 1 < len(headers) else len(html)
        body = html[match.end() : end]
        title, _, hint = parse_header(header)

        if hint == "single":
            content = parse_body(body)
            tools[section_id] = {
                "id": section_id,
                "title": title,
                "description": content["description"],
                "notice": content["notice"],
                "links": content["links"],
            }
            sections.append(
                {
                    "id": section_id,
                    "title": title,
                    "kind": "single",
                    "items": [{"tool": section_id, "role": "primary", "note": None}],
                }
            )
            continue

        items = []
        entries = list(H3.finditer(body))
        for entry_index, entry in enumerate(entries):
            tool_id, entry_header = entry.group(1), entry.group(2)
            entry_end = entries[entry_index + 1].start() if entry_index + 1 < len(entries) else len(body)
            entry_body = body[entry.end() : entry_end]
            tool_title, _, entry_hint = parse_header(entry_header)
            role = {"cross": "cross", "cross-top": "cross-top"}.get(entry_hint or "", "primary")
            content = parse_body(entry_body)

            if tool_id in tools:
                assert tools[tool_id]["description"] == content["description"], tool_id
            else:
                tools[tool_id] = {
                    "id": tool_id,
                    "title": tool_title,
                    "description": content["description"],
                    "notice": content["notice"],
                    "links": content["links"],
                }

            items.append({"tool": tool_id, "role": role, "note": content["note"]})

        sections.append({"id": section_id, "title": title, "kind": "section", "items": items})

    payload = {
        "page": {"title": "LDTools", "intro": {"title": intro_title, "body": intro_body}},
        "toc": toc,
        "sections": sections,
        "tools": tools,
    }

    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps(payload, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")

    occurrences = sum(len(s["items"]) for s in sections)
    print(f"wrote {output}")
    print(
        f"  sections={len(sections)} toc={len(toc)} tools={len(tools)} "
        f"occurrences={occurrences} "
        f"cross={sum(1 for s in sections for i in s['items'] if i['role'] == 'cross')} "
        f"links={sum(len(t['links']) for t in tools.values())}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
