#!/usr/bin/env python3
"""Validate local markdown links resolve within the repository."""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LINK_RE = re.compile(r"\[[^\]]+\]\(([^)]+)\)")


def iter_markdown_files() -> list[Path]:
    files: list[Path] = []
    for path in ROOT.rglob("*.md"):
        if any(part in {".git", "target", "node_modules"} for part in path.parts):
            continue
        files.append(path)
    return sorted(files)


def main() -> int:
    missing: list[tuple[Path, str, Path]] = []
    for md in iter_markdown_files():
        text = md.read_text(encoding="utf-8", errors="ignore")
        for match in LINK_RE.finditer(text):
            link = match.group(1).strip()
            if not link or link.startswith(("http://", "https://", "mailto:", "#")):
                continue
            if link.startswith("<") and link.endswith(">"):
                link = link[1:-1]
            path_part = link.split("#", 1)[0].split("?", 1)[0]
            if not path_part:
                continue
            target = (md.parent / path_part).resolve()
            if not target.exists():
                missing.append((md.relative_to(ROOT), link, target))
    if missing:
        for md, link, target in missing:
            print(f"Missing link target: {md}: {link}")
        return 1
    print("Documentation link check passed.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
