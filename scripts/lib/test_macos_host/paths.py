"""Paths, pinned constants and small readers for `scripts/test-macos-host.py`.

Split out of the entry script so each code file stays under the 500-line bound.
`ROOT` is recomputed from this module's depth (`scripts/lib/test_macos_host/`),
so every path below still resolves to the repository root.
"""
from __future__ import annotations

import pathlib
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[3]
APP_DIR = ROOT / "apps" / "app-macos"
MANIFEST = APP_DIR / "Cargo.toml"
BUILD_RS = APP_DIR / "build.rs"
CONF = APP_DIR / "tauri.conf.json"
ICON = APP_DIR / "icons" / "icon.png"
WORKFLOW = ROOT / ".github" / "workflows" / "build.yml"

BIN_NAME = "yacr-macos"
MACOS_TARGET = 'cfg(target_os = "macos")'
FRONTEND_DIST = "../desktop-ui/dist"

# The OS-open wiring (check (g)): the event handler, the pure URL → path step and
# the two host files that queue/drain a launch-time open.
ENTRY = APP_DIR / "src" / "entry.rs"
OPEN_EVENT = APP_DIR / "src" / "open_event.rs"
HOST_MOD = APP_DIR / "src" / "host" / "mod.rs"
HOST_TICK = APP_DIR / "src" / "host" / "tick.rs"

# The macOS-only dependency set `apps/app-macos/Cargo.toml` must keep: the Tauri
# runtime, the renderer surface (built from raw `AppKitWindowHandle`s), the shared
# host/shell layers, and the Objective-C bindings for the child `NSView` plus the
# in-process `NSOpenPanel`.
MACOS_DEPENDENCIES = frozenset(
    {
        "tauri",
        "cad-render-wgpu",
        "raw-window-handle",
        "cad-desktop-shell",
        "cad-app",
        "cad-engine",
        "cad-host",
        "cad-platform",
        "cad-resources",
        "cad-db",
        # The carrier's `.ymodel` container linkage (ADR-0037 D1/D11): linked
        # only by an `apps/app-*` carrier, never by a shared `cad-*` layer.
        "cad-store-zip",
        # ADR-0061 P-MESH-1a/1b: the mesh kernel is carrier-owned composition,
        # injected by every `native-below` host (Linux, Windows, macOS, Android).
        # The shared layers see only the `MeshModeler` trait; without the
        # injection mesh boolean/repair refuses with
        # `unsupported-runtime: mesh-modeler` instead of approximating.
        "cad-kernel-manifold",
        "cad-domain",
        "serde_json",
        "objc2",
        "objc2-foundation",
        "objc2-app-kit",
    }
)
# The one target-independent dependency: launch options, wire protocol and i18n
# lookup must be testable on every host, so this table may not grow a platform dep.
PLAIN_DEPENDENCIES = frozenset({"cad-ui-core"})
# Objective-C binding crates are version-pinned to the family that
# `tauri`/`wry`/`tao` already put in `Cargo.lock`; a floating range would pull a
# second binding set into the metadata graph.
OBJC2_CRATES = ("objc2", "objc2-foundation", "objc2-app-kit")


def read(path: pathlib.Path) -> str:
    return path.read_text(encoding="utf-8")


def workspace_version() -> str:
    workspace = tomllib.loads(read(ROOT / "Cargo.toml"))
    return workspace["workspace"]["package"]["version"]
