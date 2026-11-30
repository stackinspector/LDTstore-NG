#!/usr/bin/env python3
"""One-off migration: rewrite HTML inside handlist block scalars as Markdown.

Only `key: |` block scalars are touched (that is where all the rich text lives).
The Markdown subset matches the renderer: blank line = paragraph, newline = line
break, `**bold**`, `` `code` ``, `[text](url)`, `[📋](copy:value)`.

Run from the repository root:  python3 tools/html-to-md.py
"""

from __future__ import annotations

import html as htmllib
import re
from pathlib import Path

TARGETS = [
    "data/home/sides.handlist",
    "data/public/sides.handlist",
    "data/tool/sides.handlist",
    "data/tool/tools.handlist",
]

BLOCK_START = re.compile(r"^(\s*)([\w-]+):\s*\|\s*$")


def md(source: str) -> str:
    PARA, BR = "\x00", "\x01"
    text = source.strip()
    text = re.sub(r"</p>\s*<p[^>]*>", PARA, text)
    text = re.sub(r"^\s*<p[^>]*>", "", text)
    text = re.sub(r"</p>\s*$", "", text)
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
    # source line wraps leave a space next to CJK punctuation; drop those
    text = re.sub(r"(?<=[，。；：、！？）】”]) +", "", text)
    text = re.sub(r" +(?=[，。；：、！？])", "", text)
    # ... and next to a bold marker when the neighbour is CJK
    text = re.sub(r"(?<=[^\x00-\x7F]) +(?=\*\*)", "", text)
    text = re.sub(r"(?<=\*\*) +(?=[^\x00-\x7F])", "", text)
    for sep in (BR, PARA):
        text = text.replace(f" {sep} ", sep).replace(f" {sep}", sep).replace(f"{sep} ", sep)
    return text.replace(BR, "\n").replace(PARA, "\n\n").strip()


def convert(path: Path) -> bool:
    lines = path.read_text(encoding="utf-8").split("\n")
    out: list[str] = []
    changed = False
    i = 0
    while i < len(lines):
        line = lines[i]
        match = BLOCK_START.match(line)
        if not match:
            out.append(line)
            i += 1
            continue

        indent = len(match.group(1)) + 2  # content sits two spaces deeper
        prefix = " " * indent
        out.append(line)
        i += 1
        block: list[str] = []
        while i < len(lines):
            body = lines[i]
            if body.strip() == "":
                block.append("")
                i += 1
                continue
            if len(body) - len(body.lstrip(" ")) < indent:
                break
            block.append(body[indent:])
            i += 1

        raw = "\n".join(block)
        if "<" not in raw:
            out.extend(prefix + row if row else "" for row in block)
            continue

        converted = md(raw)
        if converted != raw.strip():
            changed = True
        out.extend(prefix + row if row else "" for row in converted.split("\n"))

    if changed:
        path.write_text("\n".join(out).rstrip("\n") + "\n", encoding="utf-8")
    return changed


def main() -> None:
    for name in TARGETS:
        path = Path(name)
        print(f"{'rewrote' if convert(path) else 'unchanged'}  {name}")


if __name__ == "__main__":
    main()
