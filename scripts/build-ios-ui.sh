#!/usr/bin/env bash
# build-ios-ui.sh — build the **shared React chrome** for the iOS host.
#
# `apps/desktop-ui` is one React tree for every host (AGENTS.md). For iOS it is
# built with the runtime switched to `ios` (`YACR_RUNTIME=ios`, injected by
# `vite.config.mjs`): the page runs inside the Tauri iOS WKWebView, the Tauri
# IPC bridge **is** present, and the iOS carrier is `native-below` — the native
# Rust `CadSession` owns `cad-db` and presents on the Metal `UIView` below the
# WKWebView. The wasm `dom-canvas` session is never instantiated and no `canvas/`
# wasm artifact is built or shipped.
#
# What this script produces (all **generated**, git-ignored):
#
#   apps/app-ios/dist/            the chrome bundle: `index.html`, `assets/*`,
#                                 `plugins/tch.js`, **no `canvas/` wasm**
#   apps/app-ios/font-assets/     the CAD font package every native host ships
#                                 (`fonts.json`, faces, license texts); Tauri's
#                                 `bundle.resources` copies it into the app bundle
#
# The iOS artifact has its **own** directory on purpose: the desktop hosts'
# `apps/desktop-ui/dist`, Web's `apps/app-web/dist-ui` and Android's
# `apps/app-android/dist` must never be overwritten.
#
# This script is also the Tauri `build.beforeBuildCommand` of
# `apps/app-ios/src-tauri/tauri.conf.json`, which is why it resolves the repo
# root from `BASH_SOURCE`.
#
# Honesty rules: no silent skip — missing `node_modules`, a missing build
# script, a missing/empty artifact, a leaked `canvas/` wasm directory or an
# empty font package is a loud non-zero exit. A successful build is artifact
# evidence only — not runtime, device, GPU or pixel evidence.
#
# Usage:
#   bash scripts/build-ios-ui.sh
#
# Environment:
#   NPM          npm binary to use (default: `npm` on PATH)
#   WITH_FONTS   1 (default) full mlightcad catalogue (network) |
#                0 committed `fonts/` only (offline)
#   FONTS_DIR    prepared font directory to copy instead of downloading
#   FONT_BASE_URL / FONT_FALLBACK_BASE_URL / FONT_RETRIES
#                passed through to `scripts/fetch-fonts.sh`
set -euo pipefail

REPO_ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)"
readonly REPO_ROOT
YACR_SCRIPT_NAME="$(basename -- "${BASH_SOURCE[0]}")"

readonly UI_DIR="$REPO_ROOT/apps/desktop-ui"
readonly OUT_DIR="$REPO_ROOT/apps/app-ios/dist"
readonly FONT_ASSETS="$REPO_ROOT/apps/app-ios/font-assets"
readonly NPM_BIN="${NPM:-npm}"

export YACR_REPO_ROOT="$REPO_ROOT"
# shellcheck source=scripts/lib/font-package.sh
. "$REPO_ROOT/scripts/lib/font-package.sh"

die() {
  printf '%s: %s\n' "$YACR_SCRIPT_NAME" "$*" >&2
  exit 1
}

report_artifact() {
  local artifact="$1"
  local label="$2"
  [ -s "$artifact" ] || die "expected artifact missing or empty: $artifact"
  local bytes
  bytes="$(wc -c < "$artifact")"
  printf '  %-28s %s bytes\n' "$label" "$bytes"
}

printf '==> cwd=%s (invoked as %s)\n' "$(pwd -P)" "${BASH_SOURCE[0]}"

# --- preconditions ---------------------------------------------------------

[ -f "$UI_DIR/package.json" ] || die "UI package manifest missing: $UI_DIR/package.json"
[ -d "$UI_DIR/node_modules" ] \
  || die "dependencies not installed: $UI_DIR/node_modules (run 'npm ci' in $UI_DIR; this script installs nothing)"
command -v "$NPM_BIN" >/dev/null 2>&1 || die "$NPM_BIN not found on PATH (set NPM)"
grep -qF '"build:ios"' "$UI_DIR/package.json" \
  || die "$UI_DIR/package.json has no build:ios script (this entry point would build nothing)"
grep -qF -- '--outDir ../app-ios/dist' "$UI_DIR/package.json" \
  || die "$UI_DIR/package.json build:ios must write ../app-ios/dist (never the desktop dist/)"

# --- 1. no wasm session on this carrier ------------------------------------

# iOS is `native-below`: the native `CadSession` owns the document and the wasm
# `dom-canvas` session is never instantiated. Vite copies `public/**` verbatim,
# so a previously generated `apps/desktop-ui/public/canvas/` would leak a large
# unused wasm blob into the app bundle. Remove it before the build; section 3
# asserts the bundle carries no `canvas/`.
if [ -e "$UI_DIR/public/canvas" ]; then
  printf '==> dropping unused dom-canvas artifacts (native-below carrier)\n'
  rm -rf -- "$UI_DIR/public/canvas"
fi

# --- 2. the chrome bundle --------------------------------------------------

printf '==> React chrome, runtime=ios (npm run build:ios)\n'
(
  cd "$UI_DIR"
  "$NPM_BIN" run build:ios
) || die "npm run build:ios failed; no iOS bundle was produced"

# --- 3. artifact guards ----------------------------------------------------

[ -d "$OUT_DIR" ] || die "build reported success but $OUT_DIR does not exist"
[ -s "$OUT_DIR/index.html" ] || die "bundle entry missing or empty: $OUT_DIR/index.html"
[ ! -e "$OUT_DIR/canvas" ] \
  || die "unexpected $OUT_DIR/canvas: the native iOS bundle must not ship the wasm session"
[ -s "$OUT_DIR/plugins/tch.js" ] \
  || die "vendor plugin missing or empty: $OUT_DIR/plugins/tch.js (is the plugins/tch submodule initialized?)"

asset_count=0
while IFS= read -r -d '' asset; do
  [ -s "$asset" ] || die "emitted asset is empty: $asset"
  asset_count=$((asset_count + 1))
done < <(find "$OUT_DIR/assets" -maxdepth 1 -type f -name '*.js' -print0 2>/dev/null || true)
[ "$asset_count" -ge 1 ] || die "no emitted JS asset in $OUT_DIR/assets (the chrome bundle is missing)"

grep -qF 'unsupported-runtime: ' "$OUT_DIR/assets"/*.js \
  || die "the built bundle has no canvas transport marker; it was probably not built with YACR_RUNTIME=ios"

# --- 4. the font package ---------------------------------------------------

printf '==> CAD font package (apps/app-ios/font-assets)\n'
rm -rf "$FONT_ASSETS"
yacr_stage_fonts "$FONT_ASSETS" "ios font assets" || die "font package staging failed"
[ -s "$FONT_ASSETS/fonts.json" ] \
  || die "font package reported success but $FONT_ASSETS/fonts.json is missing or empty"
font_faces="$(yacr_font_package_faces "$FONT_ASSETS")"
[ "${font_faces:-0}" -gt 0 ] \
  || die "font package reported success but no font face landed in $FONT_ASSETS"

# --- report ----------------------------------------------------------------

printf 'bundle in %s\n' "$OUT_DIR"
report_artifact "$OUT_DIR/index.html" "index.html"
[ ! -e "$OUT_DIR/canvas" ] || die "bundle still carries canvas/ after the artifact guards"
report_artifact "$OUT_DIR/plugins/tch.js" "plugins/tch.js"
printf '  %-28s %s file(s)\n' "assets/*.js" "$asset_count"
printf 'fonts in %s\n' "$FONT_ASSETS"
report_artifact "$FONT_ASSETS/fonts.json" "fonts/fonts.json"
printf '  %-28s %s face(s)\n' "fonts faces" "$font_faces"
printf 'note: a built bundle is not runtime, device, GPU or pixel evidence, and not an iOS acceptance.\n'
