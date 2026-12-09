#!/usr/bin/env python3
"""Reject numbered split filenames such as ``commands-part2.test.ts``.

Usage:
    python3 scripts/check-file-naming.py [--root DIR]

A split is named for what it contains, not for the order in which the split
happened. Whole path segments matching ``part<digits>`` (case-insensitive) are
rejected; a name that merely contains the letters (e.g. ``department.rs``) is
not. The check runs over **tracked** files; a root without ``.git`` falls back
to walking the directory so the self-test can point it at a fixture tree.

Exit code is non-zero on any offender or unreadable path. Stdlib only.
"""
from __future__ import annotations

import pathlib
import re
import subprocess
import sys

DEFAULT_ROOT = pathlib.Path(__file__).resolve().parents[1]

# Directory segments never worth scanning, even if a mis-tracked build tree
# shows up. Defence in depth only: the tracked-file discovery already excludes
# build output.
SKIP_DIRS = frozenset({"node_modules", "dist", "dist-ui", "target", "vendor", ".git"})

# A whole path segment, split on the punctuation names conventionally use.
# ``commands-part2.test.ts`` -> the ``part2`` segment matches; ``department.rs``
# does not.
SPLIT_SEGMENT = re.compile(r"^part\d+$", re.IGNORECASE)


def _git_ls_files(root: pathlib.Path) -> list[pathlib.Path] | None:
    result = subprocess.run(
        ["git", "-C", str(root), "ls-files"],
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        return None
    return [root / line for line in result.stdout.splitlines() if line.strip()]


def _walk(root: pathlib.Path) -> list[pathlib.Path]:
    return [path for path in root.rglob("*") if path.is_file()]


def _files(root: pathlib.Path) -> list[pathlib.Path]:
    files = _git_ls_files(root) if (root / ".git").exists() else None
    if files is None:
        files = _walk(root)
    return sorted(files)


def _segments(rel: pathlib.PurePath) -> list[str]:
    segments: list[str] = []
    for part in rel.parts:
        segments.extend(re.split(r"[-_.]", part))
    return [segment for segment in segments if segment]


def check(root: pathlib.Path) -> int:
    offenders: list[str] = []
    for path in _files(root):
        try:
            rel = path.relative_to(root)
        except ValueError:
            rel = pathlib.PurePath(path.name)
        if any(part in SKIP_DIRS for part in rel.parts):
            continue
        if any(SPLIT_SEGMENT.match(segment) for segment in _segments(rel)):
            offenders.append(str(rel))

    if offenders:
        for rel in sorted(offenders):
            print(f"{rel}: numbered split name (part<digits>)")
        print(f"file-naming FAILED: {len(offenders)} numbered split file(s)")
        return 1

    print(f"file-naming OK: no part<digits> path segments under {root}")
    return 0


def main(argv: list[str] | None = None) -> int:
    argv = list(sys.argv[1:] if argv is None else argv)
    root = DEFAULT_ROOT
    index = 0
    while index < len(argv):
        arg = argv[index]
        if arg == "--root" and index + 1 < len(argv):
            root = pathlib.Path(argv[index + 1])
            index += 2
            continue
        if arg in {"-h", "--help"}:
            print(__doc__)
            return 0
        print(f"unknown argument: {arg}", file=sys.stderr)
        return 2
    if not root.is_dir():
        print(f"root is not a directory: {root}", file=sys.stderr)
        return 2
    return check(root)


if __name__ == "__main__":
    raise SystemExit(main())
