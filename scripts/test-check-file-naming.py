#!/usr/bin/env python3
"""Self-test for ``check-file-naming.py`` (stdlib only)."""

from __future__ import annotations

import pathlib
import subprocess
import sys
import tempfile

SCRIPT = pathlib.Path(__file__).with_name("check-file-naming.py")


def run(root: pathlib.Path) -> int:
    return subprocess.run(
        [sys.executable, str(SCRIPT), "--root", str(root)],
        capture_output=True,
        text=True,
    ).returncode


def write(root: pathlib.Path, rel: str) -> None:
    path = root / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("", encoding="utf-8")


def main() -> int:
    with tempfile.TemporaryDirectory() as directory:
        root = pathlib.Path(directory)

        write(root, "tests/command-suggestions.test.ts")
        write(root, "crates/example/department.rs")
        write(root, "tests/extended-wave2.test.ts")
        assert run(root) == 0, "ordinary names must pass"

        write(root, "tests/commands-part2.test.ts")
        assert run(root) == 1, "a part2 segment must fail"

        (root / "tests/commands-part2.test.ts").unlink()
        write(root, "crates/example/part3.rs")
        assert run(root) == 1, "a leading part3 segment must fail"

        (root / "crates/example/part3.rs").unlink()
        write(root, "crates/example/Part2.rs")
        assert run(root) == 1, "the match is case-insensitive"

    print("check-file-naming self-test OK")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
