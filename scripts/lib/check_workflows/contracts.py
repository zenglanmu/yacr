"""Contract tables and fragment lists for `scripts/check-workflows.py`.

Split out of the entry script so each code file stays under the 500-line bound.
The tables are the same objects the entry script (and its contract tests) import;
nothing here is a second authority.
"""
from __future__ import annotations

import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[3]
WORKFLOW_DIR = ROOT / ".github" / "workflows"
WORKFLOW_SUFFIXES = (".yml", ".yaml")

# Required (genuine) job key -> command fragments that must appear inside it.
REQUIRED_JOBS: dict[str, tuple[str, ...]] = {
    "linux-app": (
        "cargo check -p app-linux --all-targets --locked",
        # Tauri/GTK native prerequisites plus the React test + build the native
        # gate must run before `tauri::generate_context!` embeds `ui/dist`.
        "libwebkit2gtk-4.1-dev",
        "apps/desktop-ui",
        "npm test",
        "npm run build",
        "actions/upload-artifact",
        "linux-app.log",
    ),
    "core-quality": (
        "cargo fmt --all -- --check",
        "cargo clippy",
        "check-architecture.py",
        # Tauri v2 denies core-plugin commands without a capability file; the
        # chrome only needs the `cad_event` listen/unlisten pair.
        "python3 scripts/check-tauri-capabilities.py",
        "check-fixture-manifest.py",
        "check-file-size.py",
        # The committed CJK fallback's bytes/catalogue entry/OFL text.
        "python3 scripts/check-font-assets.py",
        # Both Web bundles stage the same committed package and the JS preload
        # runs before the wasm session starts.
        "python3 scripts/test-web-font-package.py",
        # The command/alias docs gate: §2/§2b (docs/shortcuts.md) and the
        # 测量选择子 section (docs/autocad-2026-command-coverage.md) are re-checked
        # against the cad-ui-core tables, and its self-test proves the check can fail.
        "python3 scripts/check-command-docs.py",
        "python3 scripts/test-check-command-docs.py",
        "cargo check --workspace --all-targets --locked",
        # core-quality also compiles app-linux (clippy + workspace check), so it
        # needs the same Tauri/GTK prerequisites and the frontend dist — and it
        # runs the React tests and the retained platform-neutral node contract.
        "libwebkit2gtk-4.1-dev",
        "apps/desktop-ui",
        "npm test",
        "npm run build",
        "node --test scripts/test-web-pixels.mjs",
        # The Android host's static wiring contract (layout, Android-only `tauri`,
        # the two shell-only commands, the webgl2 refusal, the UI bundle path).
        "python3 scripts/test-android-host.py",
        # The iOS host's static wiring contract (native-below, signing-disabled
        # workflow/unsigned IPA script, no wasm canvas, target-gated tauri).
        "python3 scripts/test-ios-host.py",
        "test-ui-migration-guards.py",
        "test-release-workflows.py",
        # The static landing page + manual R2/Pages deployment contract.
        "python3 scripts/test-landing-site.py",
    ),
    "windows-check": (
        "cargo check -p app-windows --all-targets --locked",
        "actions/upload-artifact",
    ),
    "macos-check": (
        "cargo check -p app-macos --all-targets --locked",
        "actions/setup-node@v4",
        "apps/desktop-ui",
        "npm run build",
        "actions/upload-artifact",
        "macos-check.log",
    ),
    "wasm-check": (
        "cargo check --workspace --lib --target wasm32-unknown-unknown --locked",
        "cargo check -p app-web --target wasm32-unknown-unknown --locked",
    ),
    "i18n-contracts": (
        "python3 scripts/check-i18n.py",
    ),
    "shader-validation": (
        "cargo test -p cad-render-wgpu --test wgsl_validation --locked",
    ),
    "linux-host-smoke": (
        # The real host runs (not just compiles) under a headless compositor.
        "scripts/host-smoke-linux.sh",
        "scripts/test-host-smoke-check.py",
        "weston",
        "mesa-vulkan-drivers",
        # The embedded UI must exist before the release host compiles.
        "apps/desktop-ui",
        "npm run build",
        "cargo build --release -p app-linux --bin yacr --features tauri/custom-protocol",
        # Pure contract tests for the two failure classes this gate exists for.
        "cargo test -p app-linux --lib",
        "cargo test -p cad-render-wgpu --lib native_presenter",
    ),
    "android-check": (
        # The **real** Android host (a Tauri 2 WebView carrier around the wasm
        # `dom-canvas` session) is compiled for an Android target. `tauri::
        # generate_context!` embeds `frontendDist`, so the Android UI bundle must be
        # built first; dropping either half must be reported, not silently accepted.
        "apps/desktop-ui",
        "scripts/build-android-ui.sh",
        "cargo check --target aarch64-linux-android -p app-android --locked",
    ),
    # Release packaging jobs (re-enabled 2026-11-01): event-gated artifact
    # builders for the current React/Tauri hosts. They never run on a routine
    # push/PR and never publish; when credentials exist they sign the artifact
    # they build with repository self-signed material (Windows PFX / Android
    # Windows falls back to a `*-unsigned` artifact when its PFX is absent; the
    # Android release job fails closed without a keystore.
    "linux-release": (
        "refs/tags/v",
        "workflow_dispatch",
        "scripts/package-linux-release.sh",
        "flatpak-builder",
        "actions/upload-artifact",
        "*.flatpak",
        # Optional OSTree/GPG commit signing.
        "FLATPAK_GPG_KEY_ID",
        "--gpg-sign",
        ".flatpak.gpg",
    ),
    "windows-release": (
        "refs/tags/v",
        "workflow_dispatch",
        "scripts/package-windows-release.sh",
        "actions/setup-node@v4",
        "actions/upload-artifact",
        "*.zip",
        # Repository-PFX Authenticode signing of the staged executables, then
        # local verification and the shared zip/checksum finalizer.
        "WINDOWS_SELF_SIGNED_PFX_BASE64",
        "Import-PfxCertificate",
        "signtool",
        "yacr-dev-codesign.cer",
        "finalize-windows-release.sh",
        "Get-AuthenticodeSignature",
    ),
    "macos-release": (
        "refs/tags/v",
        "workflow_dispatch",
        "scripts/package-macos-release.sh",
        "actions/setup-node@v4",
        "aarch64-apple-darwin",
        "actions/upload-artifact",
        "*.tar.gz",
        # Ad-hoc codesign (or an explicit identity), verified after packaging.
        "MACOS_SIGN_IDENTITY",
        "codesign --verify --strict",
    ),
    "android-release": (
        "refs/tags/v",
        "workflow_dispatch",
        "scripts/build-android.sh",
        "--release",
        "ndk;29.0.13846066",
        "actions/upload-artifact",
        "*.apk",
        # Aligned APK signed with the repository keystore, then verified locally.
        "ANDROID_KEYSTORE_BASE64",
        "Fail if the release keystore is not configured",
        "apksigner",
        "SIGNING.txt",
        "app-universal-release.apk",
    ),
    "ios-release": (
        "refs/tags/v",
        "workflow_dispatch",
        "scripts/build-ios.sh",
        "--release",
        "aarch64-apple-ios",
        "actions/upload-artifact",
        "*.ipa",
        "yacr-ios-release-unsigned",
        "Fail if Cargo.lock was rewritten",
    ),
    "web-build": (
        # The real wasm CAD bundle (ADR 0024): pinned CLI install, script build,
        # artifact upload that web-smoke and web-deploy consume. The same job also
        # builds the shared React chrome bundle (`web-ui-dist`) that web-deploy
        # publishes: one wasm build, two bundles, no cross-use.
        "bash scripts/build-web.sh",
        "wasm32-unknown-unknown",
        "wasm-bindgen",
        "apps/app-web/dist",
        "actions/upload-artifact",
        "web-dist",
        "npm ci",
        "bash scripts/build-web-ui.sh",
        "apps/app-web/dist-ui",
        "web-ui-dist",
    ),
    "web-smoke": (
        # The bundle this run built must be served and driven in a browser; CI has
        # no GPU, so the job name and the smoke log both label software rendering.
        "actions/download-artifact",
        "web-dist",
        "scripts/serve-web.py",
        "scripts/web-smoke.cjs",
        "playwright",
    ),
    "web-deploy": (
        # Publishes the uploaded chrome artifact only; the deploy script validates
        # every bundle file (`BUNDLE_KIND=ui`) before wrangler sees it.
        "actions/download-artifact",
        "web-ui-dist",
        "apps/app-web/dist-ui",
        "BUNDLE_KIND",
        "scripts/deploy-cloudflare-pages.sh",
        "CLOUDFLARE_API_TOKEN",
        "SKIP_BUILD",
    ),
}

# Jobs that are capability- or event-gated: they must carry an explicit `if:`
# guard so that when the condition is absent GitHub reports SKIPPED, never a pass.
# `android-check` is capability-gated (no Android device/toolchain by default) and
# `web-deploy` is event-gated (only `v*` tags or a manual dispatch may publish).
GATED_JOBS: tuple[str, ...] = (
    "android-check",
    "web-deploy",
    "linux-release",
    "windows-release",
    "macos-release",
    "android-release",
    "ios-release",
)

# `if:` fragment each gated job must retain (the capability/event switch).
GATED_JOB_IF: dict[str, str] = {
    "android-check": "vars.ANDROID_CI_ENABLED",
    "web-deploy": "refs/tags/v",
    "linux-release": "refs/tags/v",
    "windows-release": "refs/tags/v",
    "macos-release": "refs/tags/v",
    "android-release": "refs/tags/v",
    "ios-release": "refs/tags/v",
}

# No platform release job is retired any more (2026-11-01): the four release
# jobs are real artifact builders gated to a `v*` tag or a manual dispatch. The
# retirement machinery stays in the checker so a future backslide into an
# `if: false` stub is still caught; the tuple is intentionally empty.
RETIRED_JOBS: tuple[str, ...] = ()

RETIRED_MARKER = "RETIRED"
HARD_DISABLE_RE = re.compile(r"^    if:\s*false\s*(?:#.*)?$", re.MULTILINE)
MUTABLE_GATE_RE = re.compile(r"\bvars\.")
# A retired job must not reference repository credentials: a disabled publish job
# has no reason to touch a secret, and a stray `secrets.…` is the signature of a
# publish path that was not really retired.
SECRETS_RE = re.compile(r"\bsecrets\.")
TRUE_CONTINUE_ON_ERROR = re.compile(r"continue-on-error\s*:\s*true\b", re.IGNORECASE)

# --- browser bundle, smoke and deploy entry points ---------------------------
#
# The wasm CAD session in `apps/app-web` was revived (ADR 0024), so
# `scripts/build-web.sh` builds a real bundle, `scripts/web-smoke.cjs` drives it in
# a browser, and `scripts/deploy-cloudflare-pages.sh` publishes exactly the
# validated bundle. What this checker pins is the **script-level** contract so a
# silent regression back to a stub, a dropped wasm-bindgen pin check, a smoke that
# never asserts the status line, or a deploy that publishes an unvalidated
# directory fails.

BUILD_WEB_SCRIPT = "scripts/build-web.sh"
WASM_TOOLCHAIN_SCRIPT = "scripts/lib/wasm-toolchain.sh"
BUILD_WEB_OUT_DIR = "apps/app-web/dist"
WEB_SMOKE_SCRIPT = "scripts/web-smoke.cjs"
DEPLOY_SCRIPT = "scripts/deploy-cloudflare-pages.sh"

# Fragments `build-web.sh` must keep. The pin check and the cargo/wasm-bindgen
# invocations live in the shared toolchain library (both wasm entry points use
# them), so this script has to source it and call its steps in the documented
# order rather than carry a second copy.
BUILD_WEB_FRAGMENTS: tuple[str, ...] = (
    "set -euo pipefail",
    WASM_TOOLCHAIN_SCRIPT,
    "yacr_init_wasm_toolchain",
    "yacr_build_app_web_wasm",
    "yacr_bindgen_web",
    BUILD_WEB_OUT_DIR,
)

# Fragments the shared toolchain library must keep: the exact wasm-bindgen and
# wasm-opt pin comparisons, the wasm32 size-profile build, the `--target web`
# post-processing and the Cloudflare Pages per-file ceiling.
WASM_TOOLCHAIN_FRAGMENTS: tuple[str, ...] = (
    "wasm-bindgen",
    "Cargo.toml",
    "--version",
    "wasm32-unknown-unknown",
    "build -p app-web",
    "--profile",
    "--locked",
    "wasm-opt",
    "-Oz",
    "skip-pass=merge-similar-functions",
    "26214400",
    "--target web",
    "--no-typescript",
    "app_web_bg.wasm",
)

# The declared bundle directory, e.g. `readonly OUT_DIR="$REPO_ROOT/apps/app-web/dist"`.
BUILD_WEB_OUT_DIR_RE = re.compile(
    r'^readonly OUT_DIR="\$REPO_ROOT/(?P<dir>[^"]+)"\s*$', re.MULTILINE
)
# ... and the run report must print that same variable, not a hard-coded copy.
BUILD_WEB_REPORT_RE = re.compile(r"""printf 'artifacts in %s\\n' "\$OUT_DIR\"""")

# Fragments the smoke must keep: it has to load the built bundle, wait for the
# typed `start: ok` status, read the document status through the page handle, and
# label software rendering instead of implying GPU evidence.
WEB_SMOKE_FRAGMENTS: tuple[str, ...] = (
    "playwright",
    "#cad-status",
    "start: ok",
    "__YACR_CANVAS__",
    "synthetic-four-lines.dwg",
    "webgl2",
    "software",
    "process.exitCode",
)

# Fragments the deploy entry point must keep. The artifact list is spelled out so
# a missing/partial bundle is refused before wrangler runs; the credential names
# and the wrangler invocation are the publish contract itself. The reported URL
# is the project's own `pages.dev` hostname: the deploy entry point must not grow
# a custom-domain attach/detach path again.
DEPLOY_FRAGMENTS: tuple[str, ...] = (
    "set -euo pipefail",
    "CLOUDFLARE_API_TOKEN",
    "CLOUDFLARE_ACCOUNT_ID",
    "SKIP_BUILD",
    # Fonts are not in either bundle: the deploy assembles the full CDN package
    # at the site root and the page loads it lazily after a document opens.
    "SKIP_FONTS",
    "scripts/fetch-fonts.sh",
    "BUNDLE_KIND",
    "index.html",
    "main.js",
    "worker.js",
    "style.css",
    "pkg/app_web.js",
    "pkg/app_web_bg.wasm",
    "canvas/app_web.js",
    "canvas/app_web_bg.wasm",
    "canvas/bootstrap.js",
    # The Tianzheng vendor plugin is part of the shared chrome bundle; a site
    # without it would silently lose vendor-derived geometry.
    "plugins/tch.js",
    BUILD_WEB_OUT_DIR,
    "wrangler",
    "pages deploy",
    "$PROJECT.pages.dev",
)

# A custom domain is Cloudflare-side configuration. The repository deployment
# path is the project's `pages.dev` hostname only, so reintroducing a domain
# attach switch (or its API call) is a contract error rather than a nice-to-have.
CUSTOM_DOMAIN_RE = re.compile(r"CF_PAGES_DOMAIN|/projects/\$PROJECT/domains")
