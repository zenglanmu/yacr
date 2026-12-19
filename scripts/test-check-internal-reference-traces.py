#!/usr/bin/env python3
"""Behavior contracts for scripts/check-internal-reference-traces.py.

The gate is exercised against a temporary fixture tree passed with --root, so
the real repository is never mutated. Covered: clean docs pass, every banned
category produces file:line output and exit 1, protocol magic constants and
fixture handles are allowed, generic non-TCH provenance wording is allowed,
optional plugin-doc scanning is opt-in, and undecodable files fail loudly.
Stdlib only.
"""
from __future__ import annotations

import pathlib
import subprocess
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
CHECK = ROOT / "scripts" / "check-internal-reference-traces.py"


class InternalReferenceTraceGateContracts(unittest.TestCase):
    def setUp(self) -> None:
        self._tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmp.cleanup)
        self.root = pathlib.Path(self._tmp.name)
        (self.root / "README.md").write_text("# Demo\n", encoding="utf-8")
        docs = self.root / "docs"
        docs.mkdir(parents=True, exist_ok=True)
        (docs / "clean.md").write_text(
            "# Clean\n\n"
            "TCH protocol magic constants: 0x59414E44 0x59414E52 0x59414E45 0x59414E53.\n"
            "Fixture handles: handle 0x572C6, block2d=0x2a0, unitId=0x270, flags 0x90.\n"
            "Real sample fixture: fixtures/test-tangent-real.dwg.\n"
            "The ARX command row names ObjectARX in its official description.\n"
            "Generic provenance: 四个逆向连接器：DWG、DGN、SKP、RVT。\n",
            encoding="utf-8",
        )

    def run_check(self, *args: str) -> subprocess.CompletedProcess:
        return subprocess.run(
            [sys.executable, str(CHECK), "--root", str(self.root), *args],
            capture_output=True,
            text=True,
            timeout=60,
        )

    def test_clean_tree_passes_with_magic_constants_and_fixture_handles(self) -> None:
        result = self.run_check()

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(
            result.stdout,
            "internal-reference-traces PASS: 2 file(s), 0 hits\n",
        )

    def test_banned_categories_report_file_and_line(self) -> None:
        banned = [
            "TDbPipeNode::dwgInFields（0x1787a0）",
            "RVA and Ghidra analysis",
            "反编译记录",
            "ExplodeOrDraw3d dispatch",
            "twt_kernal.arx module",
            "MiniCAD layout reference",
            "field offset this+0x1a8",
            "T30 读取入口 0x1787a0",
            "天正插件逆向细节",
        ]
        path = self.root / "docs" / "bad.md"
        path.write_text("\n".join(banned) + "\n", encoding="utf-8")

        result = self.run_check()

        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        for number in range(1, len(banned) + 1):
            self.assertIn(f"docs/bad.md:{number}: [", result.stdout)
        self.assertIn("internal-reference-traces FAILED: 9 hit(s) in 3 file(s)", result.stdout)

    def test_reverse_wording_outside_tch_context_is_not_a_hit(self) -> None:
        (self.root / "docs" / "clean.md").write_text(
            "DWG/DGN/SKP/RVT 逆向连接器的打开提示。\n", encoding="utf-8"
        )

        result = self.run_check()

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_plugin_docs_are_only_scanned_when_requested(self) -> None:
        plugin_docs = self.root / "plugins" / "tch" / "docs"
        plugin_docs.mkdir(parents=True, exist_ok=True)
        (plugin_docs / "trace.md").write_text("TDbPipeNode layout\n", encoding="utf-8")

        default_result = self.run_check()
        self.assertEqual(default_result.returncode, 0, default_result.stdout)
        self.assertIn("2 file(s)", default_result.stdout)

        opt_in = self.run_check("--include-plugin-docs")
        self.assertEqual(opt_in.returncode, 1, opt_in.stdout)
        self.assertIn("plugins/tch/docs/trace.md:1: [native-symbol]", opt_in.stdout)

    def test_undecodable_doc_is_a_hard_failure(self) -> None:
        (self.root / "docs" / "bad.md").write_bytes(b"\xff\xfe\x00bad")

        result = self.run_check()

        self.assertEqual(result.returncode, 1, result.stdout)
        self.assertIn("cannot be read as UTF-8", result.stdout)
        self.assertIn("1 unreadable file(s)", result.stdout)


if __name__ == "__main__":
    unittest.main()
