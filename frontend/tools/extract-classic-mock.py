#!/usr/bin/env python3
"""Build the classic page mock from the authored handlist.

Output: frontend/mock/page.classic.json

The classic page is fully static (no JavaScript): buttons, texts and lists.
Lists are rendered with <details>, so the legacy `onclick="detail(...)"`
behaviour becomes native.
"""

from __future__ import annotations

import json
from pathlib import Path

import handlist_min

HERE = Path(__file__).resolve().parent
FRONTEND = HERE.parent
BASE = FRONTEND.parent
OUT = FRONTEND / "mock/page.classic.json"




def node_of(raw: dict, *, in_list: bool = False) -> dict:
    kind = raw["type"]
    if kind == "button":
        node = {"type": "button", "text": raw["text"]}
        if raw.get("target"):
            node["target"] = raw["target"]
        return node
    if kind == "text":
        node = {"type": "text", "text": raw["text"]}
        if raw.get("footer"):
            node["footer"] = True
        if raw.get("notice"):
            node["notice"] = True
        return node
    if kind == "list":
        if in_list:
            # the original compiler rejects this too; a list never nests
            raise SystemExit(f"no recursive lists: {raw['id']}")
        return {
            "type": "list",
            "id": raw["id"],
            "text": raw["text"],
            "content": [node_of(child, in_list=True) for child in raw["content"]],
        }
    raise SystemExit(f"unknown classic node type: {kind}")


def main() -> int:
    nodes = [node_of(item) for item in handlist_min.load(BASE / "data/legacy/classic.handlist")]
    payload = {
        "kind": "classic",
        "title": "LaodiTeachTips",
        "nodes": nodes,
    }
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(payload, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"wrote {OUT}\n  nodes={[n['type'] for n in nodes]}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
