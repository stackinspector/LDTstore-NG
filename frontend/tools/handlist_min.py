"""Minimal reader for the handlist subset used by the mock generators.

**Temporary.** The Rust data-processor will parse handlist with the real
implementation; this module exists so the mock generators can read the authored
data without depending on another repository. It is deliberately strict: only
maps, lists, plain scalars, `|` block scalars and comments are accepted, and
anything else raises, so a misread can never slip into the fixtures silently.
"""

from __future__ import annotations

import re
from pathlib import Path


class HandlistError(ValueError):
    """The file uses something outside the supported subset."""


def _indent(raw: str) -> int:
    return len(raw) - len(raw.lstrip(" "))


class _Reader:
    def __init__(self, text: str) -> None:
        self.lines = text.split("\n")
        self.i = 0

    def _skip(self) -> None:
        while self.i < len(self.lines):
            raw = self.lines[self.i]
            if raw.strip() == "" or raw.lstrip().startswith("#"):
                self.i += 1
                continue
            return

    def peek(self) -> tuple[int, str] | None:
        self._skip()
        if self.i >= len(self.lines):
            return None
        raw = self.lines[self.i]
        return _indent(raw), raw.strip()

    def block(self, indent: int):
        current = self.peek()
        if current is not None and current[1].startswith("-"):
            return self.list(indent)
        return self.map(indent)

    def scalar(self, key_indent: int) -> str:
        """Collect a `|` block started on the line after the key."""
        rows: list[str] = []
        while self.i < len(self.lines):
            raw = self.lines[self.i]
            if raw.strip() == "":
                rows.append("")
                self.i += 1
                continue
            if _indent(raw) <= key_indent:
                break
            rows.append(raw)
            self.i += 1
        while rows and rows[-1] == "":
            rows.pop()
        if not rows:
            return ""
        cut = min(_indent(row) for row in rows if row.strip())
        return "\n".join(row[cut:] if row.strip() else "" for row in rows)

    def _value(self, raw_value: str, key_indent: int):
        if raw_value == "|":
            return self.scalar(key_indent)
        if raw_value == "null":
            return None
        if raw_value == "true":
            return True
        if raw_value == "false":
            return False
        if raw_value == "":
            self._skip()
            current = self.peek()
            if current is None or current[0] <= key_indent:
                return None
            return self.block(current[0])
        return re.sub(r"\s+#.*$", "", raw_value)

    def map(self, indent: int) -> dict:
        out: dict = {}
        while True:
            current = self.peek()
            if current is None or current[0] != indent or current[1].startswith("-"):
                return out
            key_indent = _indent(self.lines[self.i])
            line = current[1]
            if ":" not in line:
                raise HandlistError(f"expected `key: value`, got {line!r}")
            key, value = line.split(":", 1)
            self.i += 1
            out[key.strip()] = self._value(value.strip(), key_indent)

    def list(self, indent: int) -> list:
        items: list = []
        while True:
            current = self.peek()
            if current is None or current[0] != indent or not current[1].startswith("-"):
                return items
            rest = current[1][1:].strip()
            key_indent = _indent(self.lines[self.i])
            self.i += 1
            if not rest:
                raise HandlistError("a list item must start with `key: value`")
            if ":" not in rest:
                items.append(rest)
                continue
            key, value = rest.split(":", 1)
            item: dict = {key.strip(): self._value(value.strip(), key_indent + 2)}
            while True:
                nxt = self.peek()
                if nxt is None or nxt[0] != indent + 2 or nxt[1].startswith("-"):
                    break
                line = nxt[1]
                if ":" not in line:
                    raise HandlistError(f"expected `key: value`, got {line!r}")
                key, value = line.split(":", 1)
                self.i += 1
                item[key.strip()] = self._value(value.strip(), indent + 2)
            items.append(item)


def load(path: str | Path):
    reader = _Reader(Path(path).read_text(encoding="utf-8"))
    current = reader.peek()
    if current is None:
        return None
    value = reader.block(current[0])
    if reader.peek() is not None:
        raise HandlistError("trailing content after the root node")
    return value
