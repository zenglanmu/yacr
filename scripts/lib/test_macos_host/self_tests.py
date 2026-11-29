"""Mutation self-tests for `scripts/test-macos-host.py`.

Split out of the entry script so each code file stays under the 500-line bound.
Each mutation is applied to a copy of a real file; every one must be reported.
"""
from __future__ import annotations

import re

from .checks import (
    build_rs_problems,
    conf_problems,
    manifest_problems,
    open_event_problems,
    workflow_problems,
)
from .paths import (
    BIN_NAME,
    BUILD_RS,
    CONF,
    ENTRY,
    FRONTEND_DIST,
    HOST_MOD,
    HOST_TICK,
    MANIFEST,
    OPEN_EVENT,
    ROOT,
    WORKFLOW,
    read,
    workspace_version,
)


def self_test_problems() -> list[str]:
    """Mutate each contract in turn; every mutation must be reported."""
    problems: list[str] = []
    manifest = read(MANIFEST)
    build_rs = read(BUILD_RS)
    conf = read(CONF)
    workflow = read(WORKFLOW)
    entry = read(ENTRY)
    pure_open = read(OPEN_EVENT)
    host_mod = read(HOST_MOD)
    tick = read(HOST_TICK)
    version = workspace_version()

    mutations: tuple[tuple[str, list[str]], ...] = (
        (
            "tauri made an unconditional dependency",
            manifest_problems(
                manifest.replace("[dependencies]\ncad-ui-core", "[dependencies]\ntauri.workspace = true\ncad-ui-core")
            ),
        ),
        (
            "tauri moved into a non-macOS target table",
            manifest_problems(
                manifest.replace(
                    "[target.'cfg(target_os = \"macos\")'.dependencies]",
                    "[target.'cfg(target_os = \"linux\")'.dependencies]\ntauri.workspace = true\n\n"
                    "[target.'cfg(target_os = \"macos\")'.dependencies]",
                )
            ),
        ),
        (
            "a CAD crate added to a non-macOS target table",
            manifest_problems(
                manifest.replace(
                    "[dependencies]\ncad-ui-core",
                    "[target.'cfg(target_os = \"windows\")'.dependencies]\ncad-app.workspace = true\n\n"
                    "[dependencies]\ncad-ui-core",
                )
            ),
        ),
        (
            "binary renamed",
            manifest_problems(manifest.replace(f'name = "{BIN_NAME}"', 'name = "yacr"')),
        ),
        (
            "mesh kernel dependency dropped",
            manifest_problems(manifest.replace("cad-kernel-manifold.workspace = true\n", "")),
        ),
        (
            "build.rs gate removed",
            build_rs_problems(
                build_rs.replace(
                    'if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {',
                    "if true {",
                )
            ),
        ),
        (
            "build.rs gated on the wrong os",
            build_rs_problems(build_rs.replace('== Ok("macos")', '== Ok("linux")')),
        ),
        (
            "frontendDist pointed at a per-host copy",
            conf_problems(conf.replace(FRONTEND_DIST, "../dist"), version),
        ),
        (
            "wasm CSP dropped",
            conf_problems(conf.replace(" 'wasm-unsafe-eval'", ""), version),
        ),
        (
            "packaging turned back on",
            conf_problems(conf.replace('"active": false', '"active": true'), version),
        ),
        (
            "frontend build removed from macos-check",
            workflow_problems(
                re.sub(r"      - name: Test and build the React frontend[\s\S]*?npm run build\n", "", workflow)
            ),
        ),
        (
            "frontend built after the compile",
            workflow_problems(
                workflow.replace(
                    "      - name: Test and build the React frontend (apps/desktop-ui)",
                    "      - name: macOS host debug compilation (arm64)\n        shell: bash\n"
                    "        run: cargo check -p app-macos --all-targets --locked 2>&1 | tee macos-check.log\n"
                    "      - name: Test and build the React frontend (apps/desktop-ui)",
                )
            ),
        ),
        (
            "OS open event dropped",
            open_event_problems(
                entry.replace("tauri::RunEvent::Opened", "tauri::RunEvent::Exiting"),
                pure_open,
                host_mod,
                tick,
            ),
        ),
        (
            "file URL opened without converting it",
            open_event_problems(
                entry.replace("crate::open_event::file_url_to_path", "unused"),
                pure_open,
                host_mod,
                tick,
            ),
        ),
        (
            "launch-time queue never drained",
            open_event_problems(
                entry,
                pure_open,
                host_mod,
                tick.replace("super::open_event::drain()", "super::open_event::ignored()"),
            ),
        ),
    )
    for label, found in mutations:
        if not found:
            problems.append(f"self-test: mutation not detected ({label})")
    return problems
