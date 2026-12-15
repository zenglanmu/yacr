#!/usr/bin/env python3
"""Static wiring contracts for the native **iOS host** (`apps/app-ios`).

The host is a Tauri 2 **`native-below`** carrier (same authority model as
Android): the shared React chrome runs in the iOS WKWebView while the native
Rust `CadSession` owns `cad-db` and `cad-render-wgpu` presents with Metal on a
child `UIView` layered beneath the WKWebView. The wasm `dom-canvas` session does
not run and the iOS UI bundle must carry no `canvas/` wasm.

Nothing here builds, links, signs, installs or runs the app: the real compile /
unsigned IPA evidence comes from `.github/workflows/ios.yml` (`ios-ui` +
`ios-unsigned` on `macos-latest`). On-device runtime, Metal presentation, the
document picker and pixel output are **NOT VERIFIED**.

What this file pins (pure text checks over the tracked files):

  * the standard Tauri mobile lib layout (`src-tauri/`, `[lib]` staticlib/
    cdylib/rlib, no binary) with `tauri` and the CAD crates scoped to
    `target_os = "ios"`, and `objc2*` pinned to the lock family;
  * `build.rs` gating `tauri_build::build()` on the target os `ios`;
  * `tauri.conf.json`: shared React bundle (`../dist`), the iOS UI build hook,
    one `main` window (transparent for DOM-on-top), the wasm-capable CSP, the
    iOS 15 floor, the staged `font-assets` resources;
  * `src/lib.rs` / `src/entry.rs` / `src/host/*`: the mobile entry point, the
    native `CadSession` composition (archive/mesh modeler/recovery), the plugin
    manager, the `MainEventsCleared`/`UiKitWindowHandle` Metal surface below the
    WebView, and the UIDocumentPicker-based open / Documents-based save;
  * `apps/desktop-ui`: `ios` is a native-below runtime (starts `unknown` like
    Android), `build:ios` writes its own `apps/app-ios/dist` directory, and
    `scripts/build-ios-ui.sh` rejects any leaked `canvas/` wasm directory;
  * `scripts/build-ios.sh` and `.github/workflows/ios.yml`: the unsigned IPA
    path disables signing explicitly (`CODE_SIGNING_ALLOWED=NO ...`), rejects a
    signed bundle, packages `Payload/*.app` into `.ipa`, and uploads the
    artifact — no secret/signing material and no `continue-on-error`.

Standard library only; runs in `core-quality` on Linux. A guard that cannot
fail is not a guard: the mutation self-tests below prove the checks reject
tampering.
"""
from __future__ import annotations

import json
import pathlib
import re
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[1]
APP = ROOT / "apps" / "app-ios"
SRC_TAURI = APP / "src-tauri"
WORKFLOW = ROOT / ".github" / "workflows" / "ios.yml"
UI_RUNTIME = ROOT / "apps" / "desktop-ui" / "src" / "host" / "runtime.ts"
UI_PKG = ROOT / "apps" / "desktop-ui" / "package.json"
BUILD_UI = ROOT / "scripts" / "build-ios-ui.sh"
BUILD_IOS = ROOT / "scripts" / "build-ios.sh"
DOC = ROOT / "docs" / "ios-app.md"


def read(path: pathlib.Path) -> str:
    return path.read_text(encoding="utf-8")


def workspace_version() -> str:
    manifest = tomllib.loads(read(ROOT / "Cargo.toml"))
    return manifest["workspace"]["package"]["version"]


def manifest_problems(text: str) -> list[str]:
    problems: list[str] = []
    try:
        manifest = tomllib.loads(text)
    except tomllib.TOMLDecodeError as error:
        return [f"Cargo.toml: invalid TOML: {error}"]
    if manifest.get("package", {}).get("name") != "app-ios":
        problems.append("Cargo.toml: package.name must be 'app-ios'")
    lib = manifest.get("lib", {})
    if lib.get("name") != "app_ios":
        problems.append("Cargo.toml: [lib] name must be 'app_ios'")
    crate_type = set(lib.get("crate-type", []))
    for required in ("staticlib", "cdylib", "rlib"):
        if required not in crate_type:
            problems.append(f"Cargo.toml: [lib] crate-type must include '{required}'")
    if "bin" in manifest or "[[bin]]" in text:
        problems.append("Cargo.toml: the iOS host is a library called by the Xcode project; no [[bin]]")
    if "custom-protocol" not in manifest.get("features", {}):
        problems.append("Cargo.toml: the `custom-protocol` feature must stay declared")

    ios_table = manifest.get("target", {}).get('cfg(target_os = "ios")', {})
    ios_deps = ios_table.get("dependencies", {})
    if "tauri" not in ios_deps:
        problems.append('Cargo.toml: `tauri` must live under [target.\'cfg(target_os = "ios")\'.dependencies]')
    if "tauri" in manifest.get("dependencies", {}):
        problems.append("Cargo.toml: `tauri` must not be an unconditional dependency")
    if "tauri-build" not in manifest.get("build-dependencies", {}):
        problems.append("Cargo.toml: `tauri-build` must be a build-dependency")
    for crate in ("cad-desktop-shell", "cad-host", "cad-render-wgpu", "cad-kernel-manifold", "cad-store-zip"):
        if crate not in ios_deps:
            problems.append(f"Cargo.toml: iOS target table is missing '{crate}'")
    for crate in ("objc2", "objc2-foundation", "objc2-ui-kit", "objc2-core-foundation"):
        entry = ios_deps.get(crate)
        if not isinstance(entry, dict) or not isinstance(entry.get("version"), str) or not entry["version"].startswith("="):
            problems.append(f"Cargo.toml: '{crate}' must be pinned to an exact version string")
    # The native-below host must not pull the wasm/dom-canvas carrier crates.
    for key in ("dependencies",):
        if "app-web" in manifest.get(key, {}):
            problems.append("Cargo.toml: app-ios must not depend on app-web (native-below carrier)")
    return problems


def build_rs_problems(text: str) -> list[str]:
    problems: list[str] = []
    calls = re.findall(r"^\s*tauri_build::build\(\);", text, re.MULTILINE)
    if len(calls) != 1:
        return ["build.rs: must call tauri_build::build() exactly once"]
    gate = text.find("CARGO_CFG_TARGET_OS")
    call = re.search(r"^\s*tauri_build::build\(\);", text, re.MULTILINE).start()
    if gate == -1 or gate > call:
        problems.append("build.rs: tauri_build::build() must be gated on CARGO_CFG_TARGET_OS")
    if '"ios"' not in text:
        problems.append('build.rs: the gate must compare the target os with "ios"')
    return problems


def conf_problems(text: str) -> list[str]:
    problems: list[str] = []
    try:
        conf = json.loads(text)
    except json.JSONDecodeError as error:
        return [f"tauri.conf.json: invalid JSON: {error}"]
    if conf.get("identifier") != "io.github.zenglanmu.yacr":
        problems.append("tauri.conf.json: identifier must be 'io.github.zenglanmu.yacr'")
    if conf.get("productName") != "Yacr":
        problems.append("tauri.conf.json: productName must be 'Yacr'")
    if conf.get("version") != workspace_version():
        problems.append(f"tauri.conf.json: version must match the workspace ({workspace_version()})")
    build = conf.get("build", {})
    if build.get("frontendDist") != "../dist":
        problems.append("tauri.conf.json: build.frontendDist must be '../dist' (the iOS UI bundle)")
    if "scripts/build-ios-ui.sh" not in str(build.get("beforeBuildCommand", "")):
        problems.append("tauri.conf.json: build.beforeBuildCommand must run scripts/build-ios-ui.sh")
    windows = conf.get("app", {}).get("windows", [])
    if not windows:
        problems.append("tauri.conf.json: app.windows must declare the mobile main window")
    elif windows[0].get("label") != "main":
        problems.append("tauri.conf.json: app.windows[0].label must be 'main'")
    csp = str(conf.get("app", {}).get("security", {}).get("csp", ""))
    for fragment in (
        "default-src 'self'",
        "script-src 'self' 'wasm-unsafe-eval' blob:",
        "worker-src 'self'",
        "connect-src 'self' ipc: http://ipc.localhost",
        "img-src 'self' data: blob:",
        "style-src 'self' 'unsafe-inline'",
    ):
        if fragment not in csp:
            problems.append(f"tauri.conf.json: CSP must keep '{fragment}' (chrome + plugins + IPC)")
    bundle = conf.get("bundle", {})
    if bundle.get("active") is not True:
        problems.append("tauri.conf.json: bundle.active must be true")
    if bundle.get("iOS", {}).get("minimumSystemVersion") != "15.0":
        problems.append("tauri.conf.json: bundle.iOS.minimumSystemVersion must be 15.0")
    if "icons/icon.png" not in (bundle.get("icon") or []):
        problems.append("tauri.conf.json: bundle.icon must name 'icons/icon.png'")
    resources = bundle.get("resources")
    if not isinstance(resources, dict) or "../font-assets" not in resources:
        problems.append("tauri.conf.json: bundle.resources must copy ../font-assets into the bundle")
    return problems


def workflow_problems(text: str) -> list[str]:
    problems: list[str] = []
    for fragment in (
        "uses: actions/checkout@v4",
        "submodules: recursive",
        "setup-node@v4",
        "scripts/build-ios-ui.sh",
        "scripts/build-ios.sh",
        "aarch64-apple-ios",
        "ios-ui-dist",
        "ios-font-assets",
        "actions/upload-artifact@v4",
        "yacr-ios-release-unsigned",
        "*.ipa",
        "NOT VERIFIED",
    ):
        if fragment not in text:
            problems.append(f"ios.yml: missing required fragment {fragment!r}")
    if "secrets." in text:
        problems.append("ios.yml: must not read repository secrets (unsigned artifact only)")
    if re.search(r"continue-on-error\s*:\s*true", text):
        problems.append("ios.yml: must not set continue-on-error: true")
    return problems


def build_script_problems(text: str) -> list[str]:
    problems: list[str] = []
    for fragment in (
        "CODE_SIGNING_ALLOWED=NO",
        "CODE_SIGNING_REQUIRED=NO",
        'CODE_SIGN_IDENTITY=""',
        'DEVELOPMENT_TEAM=""',
        "xcodebuild",
        "archive",
        "_CodeSignature",
        "embedded.mobileprovision",
        "Payload",
        "zip -qry",
        ".ipa",
        "shasum -a 256",
        "UNSIGNED",
        "NOT VERIFIED",
    ):
        if fragment not in text:
            problems.append(f"build-ios.sh: missing required fragment {fragment!r}")
    if "continue-on-error" in text:
        problems.append("build-ios.sh: must not swallow failures")
    return problems


def source_problems() -> list[str]:
    problems: list[str] = []
    lib = read(SRC_TAURI / "src" / "lib.rs")
    for fragment in (
        'cfg(target_os = "ios")',
        "pub mod host;",
        "pub mod ios_surface;",
        "NON_IOS_DIAGNOSTIC",
        "NOT IMPLEMENTED for this target",
    ):
        if fragment not in lib:
            problems.append(f"src/lib.rs: missing {fragment!r}")
    entry = read(SRC_TAURI / "src" / "entry.rs")
    for fragment in (
        "#[cfg_attr(mobile, tauri::mobile_entry_point)]",
        "tauri::generate_context!()",
        "MainEventsCleared",
        "register_commands_with_vendor",
        "plugins::configure_startup",
    ):
        if fragment not in entry:
            problems.append(f"src/entry.rs: missing {fragment!r}")
    host_mod = read(SRC_TAURI / "src" / "host" / "mod.rs")
    for fragment in (
        'pub const WINDOW_LABEL: &str = "main";',
        'pub const WEBVIEW_LABEL: &str = "main";',
        "IosCadSurface",
        "IosReleaseOpener",
    ):
        if fragment not in host_mod:
            problems.append(f"src/host/mod.rs: missing {fragment!r}")
    init = read(SRC_TAURI / "src" / "host" / "init.rs")
    for fragment in (
        "get_window(WINDOW_LABEL)",
        "get_webview(WEBVIEW_LABEL)",
        "with_webview",
        "note_webview_handles",
        "bundled_font_dir",
        "StartDocument::Empty",
    ):
        if fragment not in init:
            problems.append(f"src/host/init.rs: missing {fragment!r}")
    if "add_child" in init or "WindowBuilder::new" in init:
        problems.append("src/host/init.rs: must use the Tauri-created mobile window (no second window/webview)")
    session = read(SRC_TAURI / "src" / "host" / "tick_session.rs")
    for fragment in (
        "CadSession::new",
        "set_document_archive",
        "ManifoldMeshModeler::new",
        "set_persistence",
        "HostCapabilities",
    ):
        if fragment not in session:
            problems.append(f"src/host/tick_session.rs: missing {fragment!r}")
    surface = read(SRC_TAURI / "src" / "ios_surface.rs") + read(
        SRC_TAURI / "src" / "ios_surface" / "install.rs"
    )
    for fragment in ("UiKitWindowHandle", "UiKitDisplayHandle", "insertSubview_belowSubview", "UIView"):
        if fragment not in surface:
            problems.append(f"src/ios_surface*: missing {fragment!r}")
    if "AppKitWindowHandle" in surface:
        problems.append("src/ios_surface*: must use UiKitWindowHandle (not AppKitWindowHandle)")
    platform = read(SRC_TAURI / "src" / "platform.rs") + read(
        SRC_TAURI / "src" / "platform" / "load_config.rs"
    ) + read(SRC_TAURI / "src" / "platform" / "save.rs")
    for fragment in (
        "UIDocumentPickerViewController",
        "IosOpenDialogLabels",
        "NSHomeDirectory",
        "app_documents_dir",
        "safe_save_name",
        "bundled_font_dir",
    ):
        if fragment not in platform:
            problems.append(f"src/platform*: missing {fragment!r}")
    release = read(SRC_TAURI / "src" / "host" / "release.rs")
    if "UIApplication" not in release or "openURL" not in release:
        problems.append("src/host/release.rs: must open the fixed release URL via UIApplication.openURL")
    return problems


def ui_problems() -> list[str]:
    problems: list[str] = []
    runtime = read(UI_RUNTIME)
    for fragment in ("'ios'", "runtime === 'web' ? 'dom-canvas' : 'unknown'"):
        if fragment not in runtime:
            problems.append(f"runtime.ts: missing {fragment!r} (ios is native-below, unknown initially)")
    pkg = json.loads(read(UI_PKG))
    build_ios = str(pkg.get("scripts", {}).get("build:ios", ""))
    if "YACR_RUNTIME=ios" not in build_ios or "--outDir ../app-ios/dist" not in build_ios:
        problems.append("package.json: build:ios must build YACR_RUNTIME=ios into ../app-ios/dist")
    script = read(BUILD_UI)
    for fragment in ("apps/app-ios/dist", "apps/app-ios/font-assets", "build:ios", "no wasm session"):
        if fragment not in script:
            problems.append(f"build-ios-ui.sh: missing {fragment!r}")
    if "build-canvas-wasm.sh" in script or "app_web_bg.wasm" in script:
        problems.append("build-ios-ui.sh: the native-below iOS bundle must not build/ship the wasm session")
    if "[ ! -e \"$OUT_DIR/canvas\" ]" not in script:
        problems.append("build-ios-ui.sh: must reject a leaked canvas/ wasm directory")
    return problems


def real_problems() -> list[str]:
    problems: list[str] = []
    members = tomllib.loads(read(ROOT / "Cargo.toml"))["workspace"]["members"]
    if "apps/app-ios/src-tauri" not in members:
        problems.append("Cargo.toml: workspace member must include 'apps/app-ios/src-tauri'")
    mandatory = [
        SRC_TAURI / "Cargo.toml",
        SRC_TAURI / "build.rs",
        SRC_TAURI / "tauri.conf.json",
        SRC_TAURI / "capabilities" / "default.json",
        SRC_TAURI / "icons" / "icon.png",
        SRC_TAURI / "Info.ios.plist",
        WORKFLOW,
        BUILD_UI,
        BUILD_IOS,
        DOC,
    ]
    for path in mandatory:
        if not path.is_file():
            problems.append(f"missing {path.relative_to(ROOT)}")
    if problems:
        return problems
    problems.extend(manifest_problems(read(SRC_TAURI / "Cargo.toml")))
    problems.extend(build_rs_problems(read(SRC_TAURI / "build.rs")))
    problems.extend(conf_problems(read(SRC_TAURI / "tauri.conf.json")))
    problems.extend(workflow_problems(read(WORKFLOW)))
    problems.extend(build_script_problems(read(BUILD_IOS)))
    problems.extend(source_problems())
    problems.extend(ui_problems())
    return problems


def self_test_problems() -> list[str]:
    """Prove the key checks reject tampering (a guard must be able to fail)."""
    problems: list[str] = []
    manifest = read(SRC_TAURI / "Cargo.toml")
    if not manifest_problems(manifest.replace('target_os = "ios"', 'target_os = "macos"', 1)):
        problems.append("self-test: moving the iOS target table to macOS was not rejected")
    if not manifest_problems(manifest.replace('name = "app_ios"', 'name = "wrong"')):
        problems.append("self-test: wrong [lib] name was not rejected")
    conf = read(SRC_TAURI / "tauri.conf.json")
    if not conf_problems(conf.replace("../dist", "../desktop-ui/dist")):
        problems.append("self-test: wrong frontendDist was not rejected")
    workflow = read(WORKFLOW)
    if not workflow_problems(workflow.replace("scripts/build-ios.sh", "true")):
        problems.append("self-test: dropping build-ios.sh from ios.yml was not rejected")
    if not workflow_problems(workflow.replace("      - uses: actions/checkout@v4", "      - uses: actions/checkout@v4\n        continue-on-error: true", 1)):
        problems.append("self-test: continue-on-error in ios.yml was not rejected")
    build = read(BUILD_IOS)
    if not build_script_problems(build.replace("CODE_SIGNING_ALLOWED=NO", "CODE_SIGNING_ALLOWED=YES")):
        problems.append("self-test: re-enabling signing was not rejected")
    if not build_script_problems(build.replace("_CodeSignature", "signature")):
        problems.append("self-test: dropping the unsigned verification was not rejected")
    return problems


def main() -> int:
    problems = real_problems() + self_test_problems()
    if problems:
        print("ios-host: FAILED", file=sys.stderr)
        for problem in problems:
            print(f"  - {problem}", file=sys.stderr)
        return 1
    print(
        "ios-host OK: workspace member, iOS-only tauri/CAD target table, target-gated tauri-build, "
        "native-below CadSession + UiKit metal surface below WKWebView, document picker + sandbox "
        "Documents save, ios runtime bundle without canvas wasm, signing-disabled xcodebuild IPA "
        "workflow (self-tests pass)"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
