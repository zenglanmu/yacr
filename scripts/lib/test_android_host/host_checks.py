"""Host, manifest, config and carrier checks for `scripts/test-android-host.py`.

Split out of the entry script so each code file stays under the 500-line bound.
Every check is the same pure function the entry script calls, in the same order.
"""
from __future__ import annotations

import json
import re
import tomllib

from .paths import (
    APP_DIR,
    CARGO,
    CONF,
    GEN_ANDROID,
    HOST_RS,
    LIB_RS,
    MARKER,
    REFUSAL_RS,
    ROOT,
    SHELL_ONLY_COMMANDS,
    SRC_TAURI,
    UI_PACKAGE,
    UI_SCRIPT,
    read,
    workspace_version,
)


def check_workspace_member() -> list[str]:
    problems: list[str] = []
    members = tomllib.loads(read(ROOT / "Cargo.toml"))["workspace"]["members"]
    if "apps/app-android/src-tauri" not in members:
        problems.append("Cargo.toml: workspace member must be 'apps/app-android/src-tauri'")
    if "apps/app-android" in members:
        problems.append("Cargo.toml: the retired 'apps/app-android' member must be gone")
    return problems


def check_manifest() -> list[str]:
    problems: list[str] = []
    if not CARGO.is_file():
        return [f"missing {CARGO.relative_to(ROOT)}"]
    manifest = tomllib.loads(read(CARGO))
    if manifest.get("package", {}).get("name") != "app-android":
        problems.append("src-tauri/Cargo.toml: package.name must be 'app-android'")

    lib = manifest.get("lib", {})
    if lib.get("name") != "app_android":
        problems.append("src-tauri/Cargo.toml: [lib] name must be 'app_android' (WRY_ANDROID_LIBRARY)")
    crate_type = set(lib.get("crate-type", []))
    for required in ("staticlib", "cdylib", "rlib"):
        if required not in crate_type:
            problems.append(f"src-tauri/Cargo.toml: [lib] crate-type must include '{required}'")
    if "bin" in manifest or "[[bin]]" in read(CARGO):
        problems.append("src-tauri/Cargo.toml: an Android host has no binary; drop [[bin]]")

    # `tauri` must be Android-only: a host/wasm check of this member must not try to
    # compile a Tauri app, which is what keeps the workspace gates green.
    target_tables = manifest.get("target", {})
    android_table = target_tables.get('cfg(target_os = "android")', {})
    if "tauri" not in android_table.get("dependencies", {}):
        problems.append("src-tauri/Cargo.toml: `tauri` must live under [target.'cfg(target_os = \"android\")'.dependencies]")
    if "tauri" in manifest.get("dependencies", {}):
        problems.append("src-tauri/Cargo.toml: `tauri` must not be an unconditional dependency")
    if "tauri-build" not in manifest.get("build-dependencies", {}):
        problems.append("src-tauri/Cargo.toml: `tauri-build` must be a build-dependency")

    # Iron rule 8 used to forbid every `cad-*` crate here because the wasm session was
    # the only authority. The native-below carrier changes that: the native renderer
    # now owns the document, so `cad-*` dependencies are expected. This file does not
    # pin their names or placement (that is the Rust lane's/registry's contract); it
    # only keeps the Android-only `tauri` scoping above so host/wasm checks still
    # compile the documented empty shell.
    if "custom-protocol" not in manifest.get("features", {}):
        problems.append("src-tauri/Cargo.toml: the `custom-protocol` feature must stay declared (the CLI needs it)")

    # NDK linker floor: `ndk-sys`'s `nativewindow` feature emits an unconditional
    # `-lnativewindow`, and the NDK only ships that stub from API 26 while this
    # host's minSdk is 24. The ANativeWindow entry points the host actually uses
    # (`from_surface`, `ptr`/`width`/`height`, Clone/Drop) are exported by
    # `libandroid.so` at API 24, so the feature stays off unless the floor rises.
    ndk = android_table.get("dependencies", {}).get("ndk")
    ndk_features = ndk.get("features", []) if isinstance(ndk, dict) else []
    min_sdk = 24
    if CONF.is_file():
        min_sdk = (
            json.loads(read(CONF))
            .get("bundle", {})
            .get("android", {})
            .get("minSdkVersion", 24)
        )
    if "nativewindow" in ndk_features and min_sdk < 26:
        problems.append(
            "src-tauri/Cargo.toml: the ndk `nativewindow` feature links -lnativewindow, "
            f"whose NDK stub starts at API 26 (minSdk is {min_sdk}); drop the feature "
            "or raise minSdk to 26"
        )
    return problems


def check_config() -> list[str]:
    problems: list[str] = []
    if not CONF.is_file():
        return [f"missing {CONF.relative_to(ROOT)}"]
    conf = json.loads(read(CONF))
    if conf.get("identifier") != "io.github.zenglanmu.yacr":
        problems.append("tauri.conf.json: identifier must be 'io.github.zenglanmu.yacr'")
    if conf.get("productName") != "Yacr":
        problems.append("tauri.conf.json: productName must be 'Yacr'")
    version = workspace_version()
    if conf.get("version") != version:
        problems.append(f"tauri.conf.json: version must match the workspace ({version})")

    build = conf.get("build", {})
    if build.get("frontendDist") != "../dist":
        problems.append("tauri.conf.json: build.frontendDist must be '../dist' (the Android UI bundle)")
    before = str(build.get("beforeBuildCommand", ""))
    if "scripts/build-android-ui.sh" not in before:
        problems.append("tauri.conf.json: build.beforeBuildCommand must run scripts/build-android-ui.sh")

    windows = conf.get("app", {}).get("windows", [])
    if not windows:
        problems.append(
            "tauri.conf.json: app.windows must declare one window "
            "(tauri::app::setup builds mobile webviews from app.windows; an empty array shows nothing)"
        )

    csp = str(conf.get("app", {}).get("security", {}).get("csp", ""))
    for fragment in ("default-src 'self'", "script-src 'self' 'wasm-unsafe-eval' blob:", "worker-src 'self'",
                     "connect-src 'self' ipc: http://ipc.localhost", "img-src 'self' data: blob:",
                     "style-src 'self' 'unsafe-inline'"):
        if fragment not in csp:
            problems.append(f"tauri.conf.json: CSP must keep '{fragment}' (wasm session + IPC)")

    bundle = conf.get("bundle", {})
    if bundle.get("active") is not True:
        problems.append("tauri.conf.json: bundle.active must be true")
    if bundle.get("android", {}).get("minSdkVersion") != 24:
        problems.append("tauri.conf.json: bundle.android.minSdkVersion must be 24")
    icons = bundle.get("icon") or []
    if not icons:
        problems.append("tauri.conf.json: bundle.icon must name the shared repo icon")
    for icon in icons:
        if not (SRC_TAURI / icon).is_file():
            problems.append(f"tauri.conf.json: icon '{icon}' does not exist under src-tauri/")
    return problems


def has_native_cad_dependency() -> bool:
    """Whether the Android crate now carries the shared native CAD crates."""
    manifest = tomllib.loads(read(CARGO))
    tables = [manifest.get("dependencies", {})]
    tables.extend(table.get("dependencies", {}) for table in manifest.get("target", {}).values())
    return any(name.startswith("cad-") for deps in tables for name in deps)


def check_sources() -> list[str]:
    problems: list[str] = []
    for path in (LIB_RS, HOST_RS, REFUSAL_RS):
        if not path.is_file():
            problems.append(f"missing {path.relative_to(ROOT)}")
    if problems:
        return problems

    lib = read(LIB_RS)
    if 'cfg(target_os = "android")' not in lib:
        problems.append("src/lib.rs: the host module must be gated on cfg(target_os = \"android\")")

    host = read(HOST_RS)
    if "mobile_entry_point" not in host:
        problems.append(
            "src/host.rs: run() must carry #[cfg_attr(mobile, tauri::mobile_entry_point)] "
            "(the generated Kotlin glue calls the `start_app` symbol it emits)"
        )
    native_carrier = has_native_cad_dependency()
    registered = re.findall(r"#\[tauri::command\]\s*pub fn (\w+)", host)
    if not native_carrier:
        # Before the shared native crates land, the wasm-backed carrier must keep its
        # two shell-only reports (the exact old contract). Once the native renderer
        # owns the document, the shared registry owns the command set and these reports
        # are no longer the whole story.
        for command in SHELL_ONLY_COMMANDS:
            if command not in registered:
                problems.append(
                    f"src/host.rs: the shell-only report '{command}' must stay a #[tauri::command]"
                )
    handler = re.search(r"generate_handler!\[([^\]]*)\]", host)
    if handler is None:
        problems.append("src/host.rs: the invoke handler must be generated")
        names = ()
    else:
        names = tuple(name.strip() for name in handler.group(1).split(",") if name.strip())
        if not names:
            problems.append("src/host.rs: generate_handler! must register the carrier's command set")
        if not native_carrier:
            for command in SHELL_ONLY_COMMANDS:
                if command not in names:
                    problems.append(f"src/host.rs: generate_handler! must keep registering '{command}'")
        elif "register_commands" in host:
            # Native carrier: the shared registry handler IS registered, by name
            # through `cad_desktop_shell::commands::register_commands()`, and the
            # local `generate_handler!` deliberately holds only this crate's two
            # shell reports (a `generate_handler!` list cannot splice another
            # closure in). Both reports must still be present in that local list.
            for command in SHELL_ONLY_COMMANDS:
                if command not in names:
                    problems.append(
                        f"src/host.rs: the local handler must keep registering '{command}'"
                    )
        elif set(names).issubset(SHELL_ONLY_COMMANDS):
            problems.append(
                "src/host.rs: the native carrier depends on cad-* but registers only the "
                f"shell reports (got {names}); register the shared command set"
            )
    if "process::exit" not in host:
        problems.append("src/host.rs: the webgl2 refusal must end the process")

    refusal = read(REFUSAL_RS)
    if f'"{MARKER}"' not in refusal:
        problems.append(f"src/refusal.rs: the stable marker line must stay '{MARKER}'")
    if not re.search(r"WEBGL2_EXIT_CODE:\s*i32\s*=\s*6", refusal):
        problems.append("src/refusal.rs: the webgl2 refusal exit code must be 6")
    if "unsupported-runtime: " not in refusal:
        problems.append("src/refusal.rs: the marker prefix must stay 'yacr: unsupported-runtime: '")
    return problems


def check_ui_bundle_wiring() -> list[str]:
    problems: list[str] = []
    package = json.loads(read(UI_PACKAGE))
    scripts = package.get("scripts", {})
    android = str(scripts.get("build:android", ""))
    if "YACR_RUNTIME=android" not in android:
        problems.append("apps/desktop-ui/package.json: build:android must set YACR_RUNTIME=android")
    if "--outDir ../app-android/dist" not in android:
        problems.append("apps/desktop-ui/package.json: build:android must write ../app-android/dist")
    if "--emptyOutDir" not in android:
        problems.append("apps/desktop-ui/package.json: build:android must pass --emptyOutDir (no stale files)")
    desktop = str(scripts.get("build", ""))
    if "outDir" in desktop:
        problems.append("apps/desktop-ui/package.json: the desktop build must keep writing apps/desktop-ui/dist")

    apk_package = json.loads(read(APP_DIR / "package.json"))
    cli = apk_package.get("devDependencies", {}).get("@tauri-apps/cli")
    if cli is None:
        problems.append("apps/app-android/package.json: @tauri-apps/cli must be a devDependency")
    if "tauri" not in apk_package.get("scripts", {}):
        problems.append("apps/app-android/package.json: the 'tauri' script is required (Gradle calls `npm run tauri …`)")

    script = read(UI_SCRIPT)
    for fragment in ("apps/app-android/dist", "build:android", "no wasm session on this carrier"):
        if fragment not in script:
            problems.append(f"scripts/build-android-ui.sh: must keep '{fragment}'")
    # Android is `native-below` (ADR 0027): the bundle must not carry or build the
    # wasm `dom-canvas` session. Dropping this guard would silently put a large
    # unused blob back into every APK.
    for forbidden in ('bash "$REPO_ROOT/scripts/build-canvas-wasm.sh"', "app_web_bg.wasm"):
        if forbidden in script:
            problems.append(
                f"scripts/build-android-ui.sh: must not reference '{forbidden}' "
                "(the Android carrier is native; the wasm session is not bundled)"
            )
    return problems


def check_gesture_bar_inset() -> list[str]:
    """The edge-to-edge gesture pill is the host's fact, published as a CSS var.

    `enableEdgeToEdge()` draws the system gesture bar **over** the page, so the page
    must reserve room for it. `env(safe-area-inset-bottom)` inside the WebView does
    not report that height (it is the *display cutout* area), so the Activity reads
    `WindowInsets` and publishes `--yacr-safe-bottom`; `mobile.css` is the only
    consumer. Both halves are pinned here because either one alone silently returns
    the pill to the middle of the command field (measured 2026-10-28).
    """
    problems: list[str] = []
    activity = GEN_ANDROID / "app" / "src" / "main" / "java" / "io" / "github" / "zenglanmu" / "yacr" / "MainActivity.kt"
    if not activity.is_file():
        return [f"missing {activity.relative_to(ROOT)} (the host must publish the gesture-bar inset)"]
    kotlin = read(activity)
    if "enableEdgeToEdge()" not in kotlin:
        problems.append("MainActivity.kt: the host is edge-to-edge; keep enableEdgeToEdge() and the inset publisher")
    if "Type.navigationBars()" not in kotlin:
        problems.append("MainActivity.kt: the bottom inset must come from WindowInsets.Type.navigationBars()")
    if "'--yacr-safe-bottom'" not in kotlin:
        problems.append("MainActivity.kt: the inset must be published as the CSS property '--yacr-safe-bottom'")
    if "evaluateJavascript" not in kotlin:
        problems.append("MainActivity.kt: the inset must reach the page through the WebView's JavaScript bridge")
    css = read(ROOT / "apps" / "desktop-ui" / "src" / "mobile.css")
    if "var(--yacr-safe-bottom, 0px)" not in css:
        problems.append("apps/desktop-ui/src/mobile.css: .mobile-commandbar must consume var(--yacr-safe-bottom, 0px)")
    return problems


def check_native_carrier() -> list[str]:
    """The Kotlin half of the native-below carrier (P5).

    Pixels come from the native wgpu renderer on a `SurfaceView` **behind** the
    transparent WebView. The four `native*` symbols are the frozen Kotlin <-> Rust
    contract; the surface lifecycle and asset extraction are the only native
    responsibilities the Activity owns. Static wiring only: no APK is built and no
    device/emulator is run here.
    """
    problems: list[str] = []
    app = GEN_ANDROID / "app"
    activity = app / "src" / "main" / "java" / "io" / "github" / "zenglanmu" / "yacr" / "MainActivity.kt"
    if not activity.is_file():
        return [f"missing {activity.relative_to(ROOT)}"]
    kotlin = read(activity)

    for signature in (
        "external fun nativeSurfaceCreated(surface: Surface, width: Int, height: Int): Long",
        "external fun nativeSurfaceResized(handle: Long, width: Int, height: Int)",
        "external fun nativeSurfaceDestroyed(handle: Long)",
        "external fun nativeAssetsReady(fontsDir: String, imagesDir: String)",
    ):
        if signature not in kotlin:
            problems.append(f"MainActivity.kt: frozen JNI symbol missing: `{signature}`")

    for fragment in (
        "SurfaceView(this)",
        "setZOrderOnTop(false)",
        "setZOrderMediaOverlay(false)",
        "holder.addCallback(",
        "fun surfaceCreated(holder: SurfaceHolder)",
        "fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int)",
        "fun surfaceDestroyed(holder: SurfaceHolder)",
        "addOnAttachStateChangeListener",
        "setBackgroundColor(Color.TRANSPARENT)",
        "ASSET_EXTRACT_MARKER",
        "copyFlatFontAssets",
        "nativeAssetsReady(fontsDir.absolutePath, imagesDir.absolutePath)",
        "runOnUiThread",
    ):
        if fragment not in kotlin:
            problems.append(f"MainActivity.kt: native carrier wiring missing '{fragment}'")
    # The extraction marker is versioned: bumping it is how an existing install
    # re-extracts the assets after the bundled font package changes (v2 added the
    # Noto Sans CJK SC fallback, v3 ships the full mlightcad catalogue). The old
    # unversioned marker must not return.
    if '".yacr-assets-v3-complete"' not in kotlin:
        problems.append(
            "MainActivity.kt: ASSET_EXTRACT_MARKER must be the versioned "
            "'.yacr-assets-v3-complete' so existing installs re-extract the full catalogue"
        )
    if ".yacr-assets-complete" in kotlin:
        problems.append(
            "MainActivity.kt: the unversioned '.yacr-assets-complete' marker must stay retired"
        )
    if "setZOrderOnTop(true)" in kotlin:
        problems.append("MainActivity.kt: an on-top SurfaceView would cover the React chrome")
    # A trackpad/`SurfaceView` pinch must never scale the page: the CAD zoom is the
    # DOM two-contact pinch the page already implements. All three WebView zoom
    # settings stay off, in one named method so this contract can pin them.
    if "private fun disableWebViewPageZoom(webView: WebView)" not in kotlin:
        problems.append(
            "MainActivity.kt: page zoom must be disabled in a named "
            "'disableWebViewPageZoom(webView: WebView)' method (the DOM pinch is the CAD route)"
        )
    for call in (
        "setSupportZoom(false)",
        "setBuiltInZoomControls(false)",
        "setDisplayZoomControls(false)",
    ):
        if call not in kotlin:
            problems.append(f"MainActivity.kt: WebView page zoom must be off: missing '{call}'")
    if not re.search(r"onWebViewCreate[\s\S]{0,400}disableWebViewPageZoom\(webView\)", kotlin):
        problems.append(
            "MainActivity.kt: onWebViewCreate must call disableWebViewPageZoom(webView) "
            "before the page can be pinched"
        )
    # Wry calls onWebViewCreate before setContentView(webview), so the surface must be
    # inserted after attach, at index 0 of the WebView's parent, not from the hook.
    if not re.search(r"parent\.addView\(\s*surface,\s*0,", kotlin, re.S):
        problems.append("MainActivity.kt: insert the SurfaceView at index 0 of the WebView parent")

    gradle = read(app / "build.gradle.kts")
    if not re.search(r'ndkVersion\s*=\s*"29\.0\.13846066"', gradle):
        problems.append('build.gradle.kts: ndkVersion must be the documented "29.0.13846066"')
    # The APK's font assets are *generated*: `scripts/build-android-ui.sh` stages the
    # shared package (full catalogue by default) into `apps/app-android/font-assets`,
    # and the Gradle project exposes that directory. The directory must NOT be
    # required to exist in a clean checkout — only the build creates it.
    if 'assets.srcDir("../../../../font-assets")' not in gradle:
        problems.append(
            'build.gradle.kts: the generated font package must be an assets srcDir: '
            'assets.srcDir("../../../../font-assets")'
        )
    script = read(UI_SCRIPT)
    for fragment in (
        'scripts/lib/font-package.sh',
        'apps/app-android/font-assets',
        "yacr_stage_fonts",
        "WITH_FONTS",
    ):
        if fragment not in script:
            problems.append(
                f"scripts/build-android-ui.sh: must keep '{fragment}' "
                "(the APK font package comes from the shared staging policy)"
            )

    for theme_name in ("values", "values-night"):
        theme = read(app / "src" / "main" / "res" / theme_name / "themes.xml")
        if "@android:color/transparent" not in theme:
            problems.append(
                f"res/{theme_name}/themes.xml: windowBackground must be transparent over the native surface"
            )
    theme = read(app / "src" / "main" / "res" / "values" / "themes.xml")
    if "unsupported on Android" not in theme:
        problems.append(
            "res/values/themes.xml: document that WebView-level transparency is used because "
            "Tauri's window `transparent` is unsupported on Android"
        )

    manifest = read(app / "src" / "main" / "AndroidManifest.xml")
    config_changes = re.search(r'android:configChanges="([^"]*)"', manifest)
    if config_changes is None:
        problems.append("AndroidManifest.xml: configChanges must stay declared (rotation keeps the surface alive)")
    else:
        declared = set(config_changes.group(1).split("|"))
        for flag in ("orientation", "screenSize", "smallestScreenSize", "uiMode"):
            if flag not in declared:
                problems.append(f"AndroidManifest.xml: configChanges must keep '{flag}'")
    return problems


def check_generated_project_and_ignores() -> list[str]:
    problems: list[str] = []
    gradle = GEN_ANDROID / "app" / "build.gradle.kts"
    if not gradle.is_file():
        problems.append("src-tauri/gen/android: the generated Gradle project must be committed")
    else:
        text = read(gradle)
        if "io.github.zenglanmu.yacr" not in text:
            problems.append("gen/android/app/build.gradle.kts: namespace must be io.github.zenglanmu.yacr")
        if not re.search(r"minSdk\s*=\s*24", text):
            problems.append("gen/android/app/build.gradle.kts: minSdk must be 24")

    # Deterministic release packaging: the incubated Gradle configuration cache
    # is disabled for this generated project. Kotlin Gradle Plugin 2.2.x could not
    # serialize `:app:compileUniversalReleaseKotlin`
    # ("error writing value of type ... ExistingNamedDomainObjectProvider",
    # "Configuration cache entry discarded due to serialization error"), which
    # failed the CI `android-release` APK build *before* signing (run
    # 42568875800, 2026-11-09; a plain rerun passed, so it is intermittent — the
    # package step must not depend on that). Re-enable only after KGP/Gradle fix
    # the serialization, with a fresh successful release run as evidence.
    gradle_properties = GEN_ANDROID / "gradle.properties"
    if gradle_properties.is_file():
        properties = read(gradle_properties)
        if not re.search(r"^org\.gradle\.configuration-cache=false$", properties, re.MULTILINE):
            problems.append(
                "gen/android/gradle.properties: 'org.gradle.configuration-cache=false' is "
                "required — KGP 2.2.x configuration-cache serialization failures break the "
                "release APK build (see the comment in that file)"
            )
    else:
        problems.append("src-tauri/gen/android/gradle.properties must be committed")

    ignore_rules = read(ROOT / ".gitignore")
    for rule in ("apps/app-android/dist/", "apps/app-android/node_modules/"):
        if rule not in ignore_rules:
            problems.append(f".gitignore: must ignore '{rule}'")
    return problems
