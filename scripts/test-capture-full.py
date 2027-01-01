#!/usr/bin/env python3
"""Static contract for the in-app full-window capture path.

This is a **shape** gate, not a runtime/pixel test. It keeps the pieces that
must move together from drifting:

* the shared host-read row ``cad_capture_full`` and its Linux implementation;
* the env-gated ``YACR_PROBE_CAPTURE_FULL`` driver;
* the ``scripts/capture-full.sh`` real-run contract entry point;
* the docs that tell a tester to use the in-app path instead of a system
  screenshot for app-content-only evidence.

Runtime evidence (a real WebKitGTK snapshot and the composited PNG) is produced
by ``scripts/capture-full.sh`` and reviewed manually; this script never claims
it ran.
"""

from __future__ import annotations

import os
import stat
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def read(path: str) -> str:
    return (ROOT / path).read_text(encoding="utf-8")


def require(condition: bool, message: str, mismatches: list[str]) -> None:
    if not condition:
        mismatches.append(message)


def main() -> int:
    mismatches: list[str] = []

    registry = read("crates/cad-ui-core/src/session/registry.rs")
    require('cad_capture_full' in registry, "registry.rs: cad_capture_full row is missing", mismatches)
    require(
        "capture_full(reads)" in registry,
        "registry.rs: cad_capture_full must call host_read::capture_full(reads)",
        mismatches,
    )

    # The file-size split moved the capture adapter out of `host_read.rs` into
    # the host-read family module; keep pointing at the real definition.
    host_read = read("crates/cad-ui-core/src/session/host_read_bim.rs")
    require(
        "pub fn capture_full(" in host_read,
        "session/host_read_bim.rs: capture_full adapter is missing",
        mismatches,
    )

    capture = read("crates/cad-ui-core/src/capture.rs")
    for token in ("FULL_CAPTURE_KIND", "FULL_CAPTURE_UNSUPPORTED"):
        require(token in capture, f"capture.rs: {token} is missing", mismatches)

    linux_host = read("apps/app-linux/src/host/host_read.rs")
    for token in ("HostReadRequest::FullCapture", "complete_capture_png", "gtk_bridge::full_capture_png", "gtk_bridge::full_capture_ui_png"):
        require(token in linux_host, f"app-linux host_read.rs: {token} is missing", mismatches)

    gtk_capture = read("apps/app-linux/src/gtk_bridge/capture.rs")
    # The snapshot/composite half lives in `paint_wait.rs`, which capture.rs
    # pulls in with `include!` at compile time; check both the include edge and
    # the combined source so neither half can drift.
    gtk_paint_wait = read("apps/app-linux/src/gtk_bridge/paint_wait.rs")
    require(
        'include!("paint_wait.rs")' in gtk_capture,
        "gtk_bridge/capture.rs: include!(\"paint_wait.rs\") is missing",
        mismatches,
    )
    gtk_capture += gtk_paint_wait
    for token in (
        "WebViewExt",
        "SnapshotRegion::Visible",
        "SnapshotOptions::TRANSPARENT_BACKGROUND",
        "composite_over",
        "full_capture_ui_png",
    ):
        require(token in gtk_capture, f"gtk_bridge/capture.rs+paint_wait.rs: {token} is missing", mismatches)

    driver = read("apps/app-linux/src/evidence/full_capture.rs")
    for token in ("YACR_PROBE_CAPTURE_FULL", "YACR_PROBE_CAPTURE_FULL_AT", "complete_capture_png"):
        require(token in driver, f"evidence/full_capture.rs: {token} is missing", mismatches)

    script = ROOT / "scripts" / "capture-full.sh"
    require(script.is_file(), "scripts/capture-full.sh is missing", mismatches)
    if script.is_file():
        mode = script.stat().st_mode
        require(bool(mode & stat.S_IXUSR), "scripts/capture-full.sh is not executable", mismatches)
        text = script.read_text(encoding="utf-8")
        for token in (
            "YACR_PROBE_CAPTURE_FULL",
            "cad_capture_full",
            "native Wayland",
            "89504e470d0a1a0a",
            "--no-open",
        ):
            require(token in text, f"capture-full.sh: {token} is missing", mismatches)

    commands_doc = read("docs/commands.md")
    require(
        "## `cad_capture_full`" in commands_doc,
        "docs/commands.md: cad_capture_full section is missing",
        mismatches,
    )

    react_doc = read("docs/react-linux-app.md")
    require(
        "scripts/capture-full.sh" in react_doc,
        "docs/react-linux-app.md: capture-full.sh test contract is not documented",
        mismatches,
    )

    validation = read("docs/validation-capture-2026-12-08.md")
    for token in ("capture-full.sh", "fullCapture", "WebKitGTK"):
        require(token in validation, f"validation doc: {token} is missing", mismatches)

    if mismatches:
        print("capture-full contract FAILED:")
        for mismatch in mismatches:
            print(f"  - {mismatch}")
        return 1
    print("OK: capture-full contract intact")
    return 0


if __name__ == "__main__":
    sys.exit(main())
