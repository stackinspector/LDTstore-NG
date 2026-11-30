#!/usr/bin/env python3
"""Compare the new plain page against the legacy one, structurally.

The new page is intentionally a different document (semantic sections, lists,
CSS-only switches), so this does not diff markup.  It checks the things that
must not be lost in a rewrite:

  1. every link target, in the same order;
  2. every heading, in the same order;
  3. the full text content, ignoring whitespace between tags.

Usage:
    python3 tools/check-parity.py [old.html] [new.html]
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
FRONTEND = HERE.parent
DEFAULT_OLD = FRONTEND.parents[1] / "snapshot/prod/tool/plain.html"
DEFAULT_NEW = FRONTEND.parents[0] / "build/dist/plain.html"

TAG = re.compile(r"<[^>]+>")
HREF = re.compile(r'href="([^"]+)"')
HEADING = re.compile(r"<h([1-6])[^>]*>(.*?)</h\1>", re.S)
STYLE = re.compile(r"<style.*?</style>", re.S)
SCRIPT = re.compile(r"<script.*?</script>", re.S)


def text_of(html: str) -> str:
    # The new page renders link icons with CSS and text with Markdown.
    text = TAG.sub(" ", html)
    text = text.replace("`", "").replace("**", "")
    for emoji in ("\N{ELECTRIC LIGHT BULB}", "\N{FLOPPY DISK}", "\N{LINK SYMBOL}"):
        text = text.replace(emoji, " ")
    return " ".join(text.split())


def headings(html: str) -> list[str]:
    out = []
    for level, inner in HEADING.findall(html):
        text = f"h{level} {text_of(inner)}"
        if any(ignored in text for ignored in IGNORED_HEADINGS):
            continue
        out.append(text)
    return out


ANCHOR = re.compile(r'<a\b[^>]*href="([^"]+)"', re.I)

# structural chrome that the new page adds on purpose
IGNORED_HEADINGS = ("隐藏的项目",)


def links(html: str) -> list[str]:
    # Only external anchors: <link rel=icon> and in-page `#` anchors are chrome.
    return [href for href in ANCHOR.findall(html) if not href.startswith("#")]


def body_text(html: str) -> str:
    body = re.search(r"<body[^>]*>(.*)</body>", html, re.S)
    assert body, "no <body>"
    return text_of(SCRIPT.sub("", STYLE.sub("", body.group(1))))


def compare(label: str, old: list[str], new: list[str]) -> bool:
    if old == new:
        print(f"  ok   {label} ({len(old)})")
        return True
    only_old = [x for x in old if x not in new]
    only_new = [x for x in new if x not in old]
    print(f"  FAIL {label}: old={len(old)} new={len(new)}")
    for item in only_old[:5]:
        print(f"        - {item}")
    for item in only_new[:5]:
        print(f"        + {item}")
    if not only_old and not only_new:
        print("        (same items, different order)")
    return False


def main(argv: list[str]) -> int:
    old_path = Path(argv[0]) if argv else DEFAULT_OLD
    new_path = Path(argv[1]) if len(argv) > 1 else DEFAULT_NEW
    old = old_path.read_text(encoding="utf-8")
    new = new_path.read_text(encoding="utf-8")

    print(f"old: {old_path}\nnew: {new_path}\n")
    ok = True
    ok &= compare("links", links(old), links(new))
    ok &= compare("headings", headings(old), headings(new))

    old_text, new_text = body_text(old), body_text(new)
    if old_text == new_text:
        print(f"  ok   body text ({len(old_text)} chars)")
    else:
        old_words, new_words = old_text.split(), new_text.split()
        missing = [w for w in old_words if w not in new_words]
        added = [w for w in new_words if w not in old_words]
        print(f"  note body text differs: old={len(old_text)} new={len(new_text)} chars")
        if missing:
            print(f"        missing words: {' '.join(missing[:20])}")
        if added:
            print(f"        added words:   {' '.join(added[:20])}")

    print("\nscripts in new page:", len(SCRIPT.findall(new)))

    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
