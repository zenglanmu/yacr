#!/usr/bin/env python3
"""Static wiring contracts for the native **macOS host** (`apps/app-macos`).

The host is a real Tauri 2 desktop app: a transparent WKWebView (the shared
React chrome) composited **above** an in-process child `NSView` that a wgpu
**Metal** presenter draws into (ADR 0023 composition direction, same model as
`app-windows`). Nothing here builds, links, runs or screenshots it: the only
available acceptance is `cargo check -p app-macos --target
aarch64-apple-darwin --all-targets` and the GitHub `macos-check` compile gate.
Runtime, Metal-GPU, DPI, z-order and packaging behaviour is **NOT VERIFIED**.

What this file pins is the wiring that keeps such a compile gate honest:

  (a) `tauri` is reachable **only** for a macOS target, so host/wasm check gates
      keep compiling the documented empty shell instead of a host that cannot
      exist there;
  (b) the binary stays `yacr-macos` (referenced by the `cad-platform`
      font/image fixtures, and distinct from the Linux `yacr` artifact path);
  (c) no `cad-*` crate is listed for a non-macOS target, and the
      target-independent `[dependencies]` table stays the UI-framework-free
      `cad-ui-core` only (the macOS seam lives in the macOS table);
  (d) `build.rs` gates `tauri_build::build()` on the **target** os, so a Linux
      host check and the wasm `--lib` gate never generate a Tauri context;
  (e) `tauri.conf.json` points `frontendDist` at the one shared React bundle
      (`../desktop-ui/dist`) and keeps the wasm-capable CSP, with `windows: []`
      (the window is built in code) and `bundle.active: false` (Tauri's automatic
      bundler stays off; release packaging is the manual, event-gated script);
  (f) `.github/workflows/build.yml`'s `macos-check` builds the frontend
      **before** `cargo check -p app-macos`, because `tauri::generate_context!`
      embeds `frontendDist` at compile time — exactly like `linux-app`;
  (g) the **open half** of the OS file associations is wired: `CFBundleDocumentTypes`
      only makes Yacr a candidate, macOS delivers the document as
      `RunEvent::Opened { urls }` (never a process argument), so `entry.rs` must
      convert the file URL to a path and hand it to the host queue, and the tick
      must drain that queue (a launch-time event arrives before the CAD session
      exists; dropping it opens the welcome page instead of the document).

Every rule is a pure function over file text so the built-in self-tests can
mutate a copy and prove the check really fails (a guard that cannot fail is not
a guard). Standard library only; this runs in the `core-quality` job on Linux,
where no macOS SDK exists.
"""

from __future__ import annotations

import pathlib
import sys

_LIB_DIR = pathlib.Path(__file__).resolve().parent / "lib"
if str(_LIB_DIR) not in sys.path:
    sys.path.insert(0, str(_LIB_DIR))

# The pure checks and their mutation self-tests live in
# `scripts/lib/test_macos_host/` so each code file stays under the 500-line bound;
# `main()` stays here and runs the real files, then the self-tests.
from test_macos_host.checks import (  # noqa: E402
    build_rs_problems,
    conf_problems,
    manifest_problems,
    open_event_problems,
    workflow_problems,
)
from test_macos_host.paths import (  # noqa: E402
    BUILD_RS,
    CONF,
    ENTRY,
    HOST_MOD,
    HOST_TICK,
    ICON,
    MANIFEST,
    OPEN_EVENT,
    ROOT,
    WORKFLOW,
    read,
    workspace_version,
)
from test_macos_host.self_tests import self_test_problems  # noqa: E402


def real_file_problems() -> list[str]:
    problems: list[str] = []
    for path in (MANIFEST, BUILD_RS, CONF, ENTRY, OPEN_EVENT, HOST_MOD, HOST_TICK):
        if not path.is_file():
            problems.append(f"missing {path.relative_to(ROOT)}")
    if problems:
        return problems
    if not ICON.is_file():
        problems.append(f"missing {ICON.relative_to(ROOT)} (bundle.icon source)")

    problems.extend(manifest_problems(read(MANIFEST)))
    problems.extend(build_rs_problems(read(BUILD_RS)))
    problems.extend(conf_problems(read(CONF), workspace_version()))
    problems.extend(
        open_event_problems(
            read(ENTRY), read(OPEN_EVENT), read(HOST_MOD), read(HOST_TICK)
        )
    )
    if WORKFLOW.is_file():
        problems.extend(workflow_problems(read(WORKFLOW)))
    else:
        problems.append(f"missing {WORKFLOW.relative_to(ROOT)}")
    return problems

def main() -> int:
    problems = real_file_problems()
    problems.extend(self_test_problems())
    if problems:
        print("macos-host: FAILED", file=sys.stderr)
        for problem in problems:
            print(f"  - {problem}", file=sys.stderr)
        return 1
    print(
        "macos-host OK: macOS-only tauri target table, `yacr-macos` binary, no CAD dep "
        "outside the macOS table, target-gated tauri-build, shared frontendDist + wasm CSP, "
        "manual packaging (bundle.active false), macos-check builds the frontend "
        "before the compile, OS open events (RunEvent::Opened) converted and queued "
        "(self-tests pass)"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
