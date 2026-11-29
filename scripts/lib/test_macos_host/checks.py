"""Pure wiring checks for `scripts/test-macos-host.py`.

Split out of the entry script so each code file stays under the 500-line bound.
Every rule stays a pure function over file text so the entry script's self-tests
can still mutate a copy and prove the check fails.
"""
from __future__ import annotations

import json
import re
import tomllib

from .paths import (
    BIN_NAME,
    FRONTEND_DIST,
    MACOS_DEPENDENCIES,
    MACOS_TARGET,
    OBJC2_CRATES,
    PLAIN_DEPENDENCIES,
)


def dependency_names(table: dict) -> set[str]:
    """Package names in one dependency table (rename- and alias-aware)."""
    names: set[str] = set()
    for key, value in table.items():
        if isinstance(value, dict) and isinstance(value.get("package"), str):
            names.add(value["package"])
        else:
            names.add(key)
    return names


def manifest_problems(text: str) -> list[str]:
    """Checks (a)-(c): target gating, the binary name and the CAD dependency set."""
    problems: list[str] = []
    try:
        manifest = tomllib.loads(text)
    except tomllib.TOMLDecodeError as error:
        return [f"Cargo.toml: invalid TOML: {error}"]

    if manifest.get("package", {}).get("name") != "app-macos":
        problems.append("Cargo.toml: package.name must be 'app-macos'")

    # (b) the binary name is a cross-crate contract (cad-platform fixtures) and a
    # per-target artifact-path guard (the Linux host is `yacr`).
    bins = manifest.get("bin") or []
    names = [entry.get("name") for entry in bins if isinstance(entry, dict)]
    if BIN_NAME not in names:
        problems.append(f"Cargo.toml: [[bin]] name = \"{BIN_NAME}\" is required (got {names})")
    for entry in bins:
        if isinstance(entry, dict) and entry.get("name") == BIN_NAME:
            if entry.get("path") != "src/main.rs":
                problems.append(
                    f"Cargo.toml: the '{BIN_NAME}' binary must keep path = \"src/main.rs\""
                )

    # (a) `tauri` may only be a macOS-target dependency; anywhere else it would
    # make the non-macOS (host/wasm) checks compile a Tauri app.
    macos_table = manifest.get("target", {}).get(MACOS_TARGET, {}).get("dependencies", {})
    if "tauri" not in macos_table:
        problems.append(
            f"Cargo.toml: `tauri` must live under [target.'{MACOS_TARGET}'.dependencies]"
        )
    if "tauri" in manifest.get("dependencies", {}):
        problems.append("Cargo.toml: `tauri` must not be an unconditional dependency")
    if "tauri" in manifest.get("build-dependencies", {}):
        problems.append("Cargo.toml: `tauri` must not be a build-dependency (only `tauri-build`)")
    for key in manifest.get("target", {}):
        if key == MACOS_TARGET:
            continue
        table = manifest["target"][key]
        # (c) a non-macOS target table must not pull a CAD crate or Tauri.
        for name in sorted(dependency_names(table.get("dependencies", {}))):
            if name.startswith("cad-") or name == "tauri":
                problems.append(
                    f"Cargo.toml: non-macOS target '{key}' must not depend on '{name}'"
                )
        # (a) ... and `tauri` may not appear there either.
        if "tauri" in table.get("dependencies", {}):
            problems.append(f"Cargo.toml: `tauri` must stay macOS-only (found under '{key}')")

    if "tauri-build" not in manifest.get("build-dependencies", {}):
        problems.append("Cargo.toml: `tauri-build` must be a build-dependency")

    # (c) the target-independent table stays UI-framework-free.
    plain = dependency_names(manifest.get("dependencies", {}))
    if plain != PLAIN_DEPENDENCIES:
        problems.append(
            "Cargo.toml: [dependencies] must be exactly "
            f"{sorted(PLAIN_DEPENDENCIES)} (got {sorted(plain)})"
        )

    # The macOS table must keep the contract set: a dropped layer silently turns
    # a compile error into a missing seam at runtime.
    macos_names = dependency_names(macos_table)
    for missing in sorted(MACOS_DEPENDENCIES - macos_names):
        problems.append(
            f"Cargo.toml: the macOS target table is missing the required dependency '{missing}'"
        )
    for extra in sorted(name for name in macos_names if name.startswith("cad-")):
        if extra not in MACOS_DEPENDENCIES:
            problems.append(
                f"Cargo.toml: unexpected CAD dependency '{extra}' in the macOS target table"
            )
    for crate in OBJC2_CRATES:
        entry = macos_table.get(crate)
        if not isinstance(entry, dict) or not isinstance(entry.get("version"), str):
            problems.append(
                f"Cargo.toml: '{crate}' must be pinned to an exact version string "
                "(matching the objc2 family already in Cargo.lock)"
            )
    return problems


def build_rs_problems(text: str) -> list[str]:
    """Check (d): the Tauri context is generated for a macOS target only."""
    problems: list[str] = []
    call = "tauri_build::build()"
    calls = text.count(call)
    if calls == 0:
        return ["build.rs: must call tauri_build::build() for a macOS target"]
    if calls > 1:
        problems.append("build.rs: tauri_build::build() must be called exactly once")
    gate = text.find("CARGO_CFG_TARGET_OS")
    if gate == -1:
        problems.append("build.rs: the call must be gated on CARGO_CFG_TARGET_OS")
    elif gate > text.find(call):
        problems.append("build.rs: tauri_build::build() must sit inside the target-os gate")
    if '"macos"' not in text:
        problems.append('build.rs: the gate must compare the target os with "macos"')
    if re.search(r"^\s*tauri_build::build\(\)", text, re.MULTILINE) and gate == -1:
        problems.append("build.rs: an unconditional tauri_build::build() breaks non-macOS gates")
    return problems


def conf_problems(text: str, version: str) -> list[str]:
    """Check (e): shared React bundle, wasm CSP, no window, no automatic Tauri bundling."""
    problems: list[str] = []
    try:
        conf = json.loads(text)
    except json.JSONDecodeError as error:
        return [f"tauri.conf.json: invalid JSON: {error}"]

    if conf.get("identifier") != "io.github.zenglanmu.yacr":
        problems.append("tauri.conf.json: identifier must be 'io.github.zenglanmu.yacr'")
    if conf.get("productName") != "Yacr":
        problems.append("tauri.conf.json: productName must be 'Yacr'")
    if conf.get("version") != version:
        problems.append(f"tauri.conf.json: version must match the workspace ({version})")

    build = conf.get("build", {})
    if build.get("frontendDist") != FRONTEND_DIST:
        problems.append(
            f"tauri.conf.json: build.frontendDist must be '{FRONTEND_DIST}' "
            "(the one shared React bundle, not a per-host copy)"
        )
    if not str(build.get("devUrl", "")).startswith("http://localhost"):
        problems.append("tauri.conf.json: build.devUrl must name the local Vite dev server")

    app = conf.get("app", {})
    if app.get("windows") != []:
        problems.append(
            "tauri.conf.json: app.windows must stay empty — the host builds the window "
            "and the child webview in code (src/host/init.rs)"
        )
    csp = str(app.get("security", {}).get("csp", ""))
    for fragment in (
        "default-src 'self'",
        "script-src 'self' 'wasm-unsafe-eval' blob:",
        "style-src 'self' 'unsafe-inline'",
        "connect-src 'self' ipc: http://ipc.localhost",
    ):
        if fragment not in csp:
            problems.append(
                f"tauri.conf.json: CSP must keep '{fragment}' (chrome + IPC; "
                "`wasm-unsafe-eval` is required by the wasm CAD session bundles)"
            )

    bundle = conf.get("bundle", {})
    if bundle.get("active") is not False:
        problems.append(
            "tauri.conf.json: bundle.active must stay false — release packaging is "
            "done manually by scripts/package-macos-release.sh (event-gated artifact), "
            "not by Tauri's automatic bundler"
        )
    icons = bundle.get("icon") or []
    if "icons/icon.png" not in icons:
        problems.append("tauri.conf.json: bundle.icon must name 'icons/icon.png'")
    return problems


def job_block(text: str, key: str) -> str | None:
    """Return one top-level job's text (2-space key) up to the next job."""
    match = re.search(rf"^  {re.escape(key)}\s*:\s*$", text, re.MULTILINE)
    if match is None:
        return None
    rest = text[match.end():]
    if rest.startswith("\n"):
        rest = rest[1:]
    end = len(rest)
    for following in re.finditer(r"^  [A-Za-z0-9_-]+\s*:", rest, re.MULTILINE):
        end = following.start()
        break
    return rest[:end]


def workflow_problems(text: str) -> list[str]:
    """Check (f): `macos-check` builds the embedded frontend before the compile."""
    block = job_block(text, "macos-check")
    if block is None:
        return ["build.yml: the required 'macos-check' job is missing"]
    problems: list[str] = []

    compile_at = block.find("cargo check -p app-macos --all-targets --locked")
    if compile_at == -1:
        return ["build.yml: macos-check must run `cargo check -p app-macos --all-targets --locked`"]

    # `tauri::generate_context!` embeds frontendDist, so the bundle must exist
    # before the Rust host is type-checked; a compile-first order is a hard failure
    # on a clean runner (missing-dist panic), not a silent pass.
    for fragment, label in (
        ("actions/setup-node@v4", "Node setup"),
        ("apps/desktop-ui", "the apps/desktop-ui working directory"),
        ("npm ci", "a reproducible install"),
        ("npm test", "the frontend test run"),
        ("npm run build", "the Vite bundle build"),
    ):
        index = block.find(fragment)
        if index == -1:
            problems.append(f"build.yml: macos-check is missing {label} ('{fragment}')")
        elif index > compile_at:
            problems.append(
                f"build.yml: macos-check must build the frontend ('{fragment}') "
                "before `cargo check -p app-macos` (generate_context! embeds it)"
            )
    # The compile gate must stay a real check, never an empty success or a run.
    for forbidden, label in (
        ("--release", "a release build"),
        ("cargo test", "executed tests (this job is compile-only)"),
        ("cargo run", "a host run"),
    ):
        if forbidden in block:
            problems.append(f"build.yml: macos-check must not perform {label} ('{forbidden}')")
    if "macos-check.log" not in block:
        problems.append("build.yml: macos-check must tee its log to 'macos-check.log'")
    return problems


def open_event_problems(entry: str, pure: str, host_mod: str, tick: str) -> list[str]:
    """Check (g): the OS-open half of the file associations is wired.

    `CFBundleDocumentTypes` only makes Yacr a *candidate*. macOS delivers the
    chosen file as `RunEvent::Opened { urls }` (an AppKit open event), never as a
    process argument, so an unhandled event silently opens the welcome page — the
    association exists on paper but does nothing. The URL → path step is pure code
    unit-tested on the development host; the queue exists because a double-click
    **launch** delivers the event before the CAD session is created on the first
    tick.
    """
    problems: list[str] = []
    for fragment, label in (
        ("tauri::RunEvent::Opened", "handle `tauri::RunEvent::Opened`"),
        ("crate::open_event::file_url_to_path", "convert the file URL to a local path"),
        ("crate::host::open_event::dispatch", "hand the path to the host open queue"),
    ):
        if fragment not in entry:
            problems.append(f"entry.rs: must {label} (missing '{fragment}')")
    if "pub fn file_url_to_path" not in pure:
        problems.append(
            "open_event.rs: must define the pure `file_url_to_path` URL → path step"
        )
    if "mod open_event;" not in host_mod:
        problems.append("host/mod.rs: must declare `mod open_event;`")
    if "super::open_event::drain()" not in tick:
        problems.append(
            "host/tick.rs: must drain queued OS opens (`super::open_event::drain()`) so a "
            "launch-time event is not lost before the session exists"
        )
    return problems
