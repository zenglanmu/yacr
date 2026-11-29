"""Paths, pinned constants and small readers for `scripts/test-android-host.py`.

Split out of the entry script so each code file stays under the 500-line bound.
`ROOT` is recomputed from this module's depth (`scripts/lib/test_android_host/`),
so every path below still resolves to the repository root.
"""
from __future__ import annotations

import pathlib
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[3]
APP_DIR = ROOT / "apps" / "app-android"
SRC_TAURI = APP_DIR / "src-tauri"
CONF = SRC_TAURI / "tauri.conf.json"
CARGO = SRC_TAURI / "Cargo.toml"
LIB_RS = SRC_TAURI / "src" / "lib.rs"
HOST_RS = SRC_TAURI / "src" / "host.rs"
REFUSAL_RS = SRC_TAURI / "src" / "refusal.rs"
GEN_ANDROID = SRC_TAURI / "gen" / "android"
UI_PACKAGE = ROOT / "apps" / "desktop-ui" / "package.json"
UI_SCRIPT = ROOT / "scripts" / "build-android-ui.sh"
# The single authority for OS-level file associations (AGENTS.md iron rule 9).
FORMATS = ROOT / "packaging" / "mime" / "formats.json"

# The DWG provider mime names this carrier has always pinned. They are asserted
# here *in addition* to the JSON-derived check so that dropping one from
# `packaging/mime/formats.json` cannot quietly shrink the "Open with" filter set
# without this file objecting too.
DWG_MIME_TYPES = (
    "image/vnd.dwg",
    "application/acad",
    "application/dwg",
    "application/x-dwg",
    "application/autocad_dwg",
)

# The shell-only reports `apps/desktop-ui/src/host/invoke.ts` still sends to Tauri on
# this carrier. They stay registered; the full CAD command set is generated from the
# shared registry and its exact membership is owned there, not pinned in this file.
SHELL_ONLY_COMMANDS = ("canvas_session_status", "canvas_runtime_failed")
MARKER = "yacr: unsupported-runtime: webgl2"


def read(path: pathlib.Path) -> str:
    return path.read_text(encoding="utf-8")


def workspace_version() -> str:
    workspace = tomllib.loads(read(ROOT / "Cargo.toml"))
    return workspace["workspace"]["package"]["version"]
