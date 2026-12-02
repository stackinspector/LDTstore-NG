"""Minimal reader for the handlist subset used by the mock generators.

**Temporary.** The Rust data-processor will parse handlist with the real
implementation; this module exists so the mock generators can read the authored
data without depending on another repository. It is deliberately strict: only
maps, lists, plain scalars and comments are accepted, and anything else raises,
so a misread can never slip into the fixtures silently.
"""

from __future__ import annotations

from pathlib import Path


class HandlistError(ValueError):
    """The file uses something outside the supported subset."""


def _lines(text: str) -> list[tuple[int, str]]:
    out: list[tuple[int, str]] = []
    for number, raw in enumerate(text.split("\n"), start=1):
        if not raw.strip() or raw.lstrip().startswith("#"):
            continue
        indent = len(raw) - len(raw.lstrip(" "))
        out.append((indent, raw.strip()))
    return out


def _split(line: str) -> tuple[str, str]:
    if ":" not in line:
        raise HandlistError(f"expected `key: value`, got {line!r}")
    key, value = line.split(":", 1)
    return key.strip(), value.strip()


def _block(lines: list[tuple[int, str]], i: int, indent: int):
    return _list(lines, i, indent) if lines[i][1].startswith("-") else _map(lines, i, indent)


def _list(lines: list[tuple[int, str]], i: int, indent: int):
    items: list = []
    while i < len(lines) and lines[i][0] == indent and lines[i][1].startswith("-"):
        rest = lines[i][1][1:].strip()
        i += 1
        if not rest:
            raise HandlistError("a list item must start with `key: value`")
        if ":" not in rest:
            items.append(rest)
            continue
        key, value = _split(rest)
        item: dict = {key: value}
        while i < len(lines) and lines[i][0] == indent + 2 and not lines[i][1].startswith("-"):
            key, value = _split(lines[i][1])
            i += 1
            if value:
                item[key] = value
            elif i < len(lines) and lines[i][0] > indent + 2:
                item[key], i = _block(lines, i, lines[i][0])
            else:
                item[key] = None
        items.append(item)
    return items, i


def _map(lines: list[tuple[int, str]], i: int, indent: int):
    out: dict = {}
    while i < len(lines) and lines[i][0] == indent and not lines[i][1].startswith("-"):
        key, value = _split(lines[i][1])
        i += 1
        if value:
            out[key] = value
        elif i < len(lines) and lines[i][0] > indent:
            out[key], i = _block(lines, i, lines[i][0])
        else:
            out[key] = None
    return out, i


def load(path: str | Path):
    lines = _lines(Path(path).read_text(encoding="utf-8"))
    if not lines:
        return None
    value, i = _block(lines, 0, lines[0][0])
    if i != len(lines):
        raise HandlistError(f"unexpected content at line {i + 1}")
    return value
