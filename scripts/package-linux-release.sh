#!/usr/bin/env bash
# package-linux-release.sh — build and package the React/Tauri Linux host as a Flatpak.
#
# Pipeline (nothing is compiled inside the sandbox; the manifest only installs a
# prebuilt payload):
#   1. build the shared desktop UI (apps/desktop-ui: `npm ci` + `npm run build`);
#   2. build the release binary with `--features tauri/custom-protocol` so the
#      built `ui/dist` is embedded — without that feature the binary expects the
#      Vite dev server and cannot run standalone;
#   3. stage target/flatpak/payload/{bin/yacr,fonts/} (full catalogue via
#      scripts/fetch-fonts.sh by default; committed fonts/ only with
#      WITH_FONTS=0 or a prepared FONTS_DIR);
#   4. run flatpak-builder against packaging/flatpak/io.github.zenglanmu.yacr.yml;
#   5. export a single-file bundle to target/release/dist/.
#
# Env (defaults keep the repo environment working without hardcoding one mirror
# name into the script):
#   FLATPAK_REMOTE_DEPS   remote for `flatpak-builder --install-deps-from`
#                         (default: flathub-mirror — a local mirror of Flathub;
#                         use `flathub` or any configured remote elsewhere).
#   FLATPAK_REMOTE_BUILD  remote that must provide org.gnome.Platform//51 and
#                         org.gnome.Sdk//51 and is named in the install hint
#                         (default: flathub-mirror, same as above).
#   FLATPAK_GPG_KEY_ID    optional GPG key id/fingerprint. When set, the OSTree
#                         commit is signed by flatpak-builder and the public key
#                         is exported to <bundle>.gpg.
#   FLATPAK_GPG_HOMEDIR   GnuPG home holding that key
#                         (default: ${GNUPGHOME:-$HOME/.gnupg}).
#   WITH_FONTS    1 (default) to assemble the full CAD font catalogue into the
#                 payload with scripts/fetch-fonts.sh (mlightcad catalogue +
#                 committed fonts/; needs network); 0 for an offline build that
#                 ships only the committed fonts/.
#   FONTS_DIR     optional prepared font directory (must contain fonts.json).
#                 When set, the download is skipped and this directory is copied
#                 into the payload instead, so the packaging step itself needs no
#                 network. Overrides WITH_FONTS.
#   FONT_BASE_URL / FONT_FALLBACK_BASE_URL / FONT_RETRIES  passed through to
#                 scripts/fetch-fonts.sh.
#
# Every missing prerequisite is a hard, actionable failure: this script never
# falls back to a partial or unverified artifact. With FLATPAK_GPG_KEY_ID unset
# the bundle is produced UNSIGNED and the status line says so.
#
# Artifacts (under target/, which is gitignored):
#   target/flatpak/payload/                                     staged input
#   target/release/dist/yacr-<version>-linux-<arch>.flatpak
#   target/release/dist/yacr-<version>-linux-<arch>.flatpak.sha256
#   target/release/dist/yacr-<version>-linux-<arch>.flatpak.gpg  (signed only)
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export PATH="$HOME/.cargo/bin:$PATH"

APP_ID="io.github.zenglanmu.yacr"
RUNTIME_VERSION="51"
RUNTIME_REF="org.gnome.Platform//${RUNTIME_VERSION}"
SDK_REF="org.gnome.Sdk//${RUNTIME_VERSION}"
MANIFEST="packaging/flatpak/io.github.zenglanmu.yacr.yml"
UI_DIR="apps/desktop-ui"
TAURI_CONF="apps/app-linux/tauri.conf.json"
PAYLOAD="target/flatpak/payload"
BUILD="target/flatpak/build"
REPO="target/flatpak/repo"
DIST="target/release/dist"
REMOTE_DEPS="${FLATPAK_REMOTE_DEPS:-flathub-mirror}"
REMOTE_BUILD="${FLATPAK_REMOTE_BUILD:-flathub-mirror}"
FLATPAK_GPG_KEY_ID="${FLATPAK_GPG_KEY_ID:-}"
FLATPAK_GPG_HOMEDIR="${FLATPAK_GPG_HOMEDIR:-${GNUPGHOME:-$HOME/.gnupg}}"
WITH_FONTS="${WITH_FONTS:-1}"
FONTS_DIR="${FONTS_DIR:-}"
FONT_STAGE="target/flatpak/fonts"

ARCH="$(uname -m)"

die() {
    echo "error: $*" >&2
    exit 1
}

need() {
    command -v "$1" >/dev/null 2>&1 || die "$2"
}

export YACR_REPO_ROOT="$ROOT"
export YACR_SCRIPT_NAME="package-linux-release"
# shellcheck source=scripts/lib/font-package.sh
. "$ROOT/scripts/lib/font-package.sh"

# --- preflight -------------------------------------------------------------
need cargo "cargo not found; install the Rust toolchain (rust-toolchain.toml) or add \$HOME/.cargo/bin to PATH."
need npm "npm not found; install Node.js + npm (the React frontend is built with Vite)."
need node "node not found; install Node.js + npm (the React frontend is built with Vite)."
need flatpak "flatpak not found; install flatpak."
need flatpak-builder "flatpak-builder not found; install the distro package, or the org.flatpak.Builder app and put a flatpak-builder wrapper on PATH."
need python3 "python3 not found; it is used to read the version from ${TAURI_CONF}."
[ -f "$MANIFEST" ] || die "manifest missing: ${MANIFEST}"
[ -f "${UI_DIR}/package-lock.json" ] || die "${UI_DIR}/package-lock.json missing; 'npm ci' needs a committed lockfile."
[ -d fonts ] || die "committed fonts/ directory missing; the font package merges it into the payload."
if [ -n "$FLATPAK_GPG_KEY_ID" ]; then
    need gpg "FLATPAK_GPG_KEY_ID is set but gpg not found; install gnupg (it signs the OSTree commit)."
    need ostree "FLATPAK_GPG_KEY_ID is set but ostree not found; install ostree (it verifies the commit signature)."
fi

VERSION="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["version"])' "$TAURI_CONF")"
[ -n "$VERSION" ] || die "could not read the version from ${TAURI_CONF}"
NAME="yacr-${VERSION}-linux-${ARCH}"
BUNDLE="${DIST}/${NAME}.flatpak"

echo "==> yacr Linux release packaging"
echo "    root      : ${ROOT}"
echo "    app-id    : ${APP_ID} ${VERSION}"
echo "    arch      : ${ARCH}"
echo "    runtime   : ${RUNTIME_REF} (sdk ${SDK_REF})"
echo "    remotes   : deps=${REMOTE_DEPS} runtime=${REMOTE_BUILD}"
if [ -n "$FONTS_DIR" ]; then
    echo "    fonts     : prepared directory ${FONTS_DIR} (no download)"
else
    echo "    fonts     : ${WITH_FONTS} (1 = full catalogue via scripts/fetch-fonts.sh, 0 = committed fonts/ only)"
fi
echo "    cargo     : $(cargo --version)"
echo "    node/npm  : $(node --version) / $(npm --version)"
echo "    flatpak   : $(flatpak --version) / builder $(flatpak-builder --version)"

# --- prerequisites: runtime + SDK -----------------------------------------
# Checked in both installations: flatpak-builder builds with `--user`, but a
# system-wide runtime is usable too. The build must not depend on a silent
# network install, so a missing runtime/SDK is a hard failure with a hint.
have_ref() {
    local ref="$1"
    flatpak info --user "$ref" >/dev/null 2>&1 && return 0
    flatpak info --system "$ref" >/dev/null 2>&1 && return 0
    return 1
}

missing_refs=()
have_ref "$RUNTIME_REF" || missing_refs+=("$RUNTIME_REF")
have_ref "$SDK_REF" || missing_refs+=("$SDK_REF")
if [ "${#missing_refs[@]}" -gt 0 ]; then
    echo "error: required Flatpak runtime/sdk not installed: ${missing_refs[*]}" >&2
    echo "       install them from the '${REMOTE_BUILD}' remote, e.g.:" >&2
    echo "         flatpak install --user ${REMOTE_BUILD} ${RUNTIME_REF} ${SDK_REF}" >&2
    echo "       (or set FLATPAK_REMOTE_BUILD to the remote that carries them)" >&2
    exit 1
fi

# --- 1. fonts --------------------------------------------------------------
# Assembled once on the host and reused twice: the embedded UI bundle
# (X11/XWayland `dom-canvas` reads `/fonts/` from it) and `/app/fonts`.
rm -rf "$FONT_STAGE"
yacr_stage_fonts "$FONT_STAGE" "flatpak fonts" || die "font package staging failed"
export YACR_FONT_PACKAGE_DIR="${ROOT}/${FONT_STAGE}"

# --- 2. frontend -----------------------------------------------------------
echo "==> building the React frontend (${UI_DIR})"
(
    cd "$UI_DIR"
    npm ci
    npm run build
)
[ -f "${UI_DIR}/dist/index.html" ] || die "${UI_DIR}/dist/index.html missing after 'npm run build'"
[ -s "${UI_DIR}/dist/plugins/tch.js" ] \
    || die "${UI_DIR}/dist/plugins/tch.js missing after 'npm run build'; the Tianzheng vendor plugin would not be embedded (is the plugins/tch submodule initialized?)"
[ -s "${UI_DIR}/dist/plugins/ai-agent.js" ] \
    || die "${UI_DIR}/dist/plugins/ai-agent.js missing after 'npm run build'; the AI agent plugin would not be embedded (is the plugins/ai-agent submodule initialized?)"
[ -s "${UI_DIR}/dist/plugins/ai-agent.css" ] \
    || die "${UI_DIR}/dist/plugins/ai-agent.css missing after 'npm run build'; the AI agent plugin stylesheet would not be embedded (is the plugins/ai-agent submodule initialized?)"

# --- 3. release binary -----------------------------------------------------
# `tauri/custom-protocol` embeds ui/dist; a plain release build embeds the dev
# URL and would not run outside `npm run dev`.
echo "==> building the release binary (custom-protocol)"
cargo build --release --locked -p app-linux --bin yacr --features tauri/custom-protocol

BINARY="target/release/yacr"
[ -f "$BINARY" ] || die "release binary missing: ${BINARY}"

# Verify the built frontend is really embedded. Grepping for the dev URL is NOT a
# valid test: the embedded `tauri.conf.json` carries `build.devUrl` in both modes,
# so that string is always present. The discriminating signal is the hashed asset
# filenames that only exist inside a `custom-protocol` build.
mapfile -t DIST_ASSETS < <(find "${UI_DIR}/dist/assets" -maxdepth 1 -type f -printf '%f\n' | sort)
[ "${#DIST_ASSETS[@]}" -gt 0 ] || die "no built assets under ${UI_DIR}/dist/assets"
for asset in "${DIST_ASSETS[@]}"; do
    grep -aqF "$asset" "$BINARY" \
        || die "${BINARY} does not embed ${asset}; rebuild with --features tauri/custom-protocol."
done
grep -aqF 'tauri://localhost' "$BINARY" \
    || die "${BINARY} does not reference tauri://localhost; unexpected Tauri build configuration."
echo "    embedded assets verified: ${#DIST_ASSETS[@]} file(s)"

# --- 4. payload ------------------------------------------------------------
echo "==> staging the prebuilt payload in ${PAYLOAD}"
rm -rf "$PAYLOAD"
mkdir -p "${PAYLOAD}/bin" "${PAYLOAD}/fonts"
install -m755 "$BINARY" "${PAYLOAD}/bin/yacr"

if [ ! -f "${FONT_STAGE}/fonts.json" ]; then
    die "staged font package incomplete: ${FONT_STAGE}/fonts.json missing"
fi
cp -a -- "${FONT_STAGE}/." "${PAYLOAD}/fonts/"

[ -x "${PAYLOAD}/bin/yacr" ] || die "payload binary missing or not executable: ${PAYLOAD}/bin/yacr"
[ -f "${PAYLOAD}/fonts/fonts.json" ] || die "payload font package incomplete: ${PAYLOAD}/fonts/fonts.json missing"

# --- 5. flatpak-builder ----------------------------------------------------
echo "==> building the Flatpak (${MANIFEST})"
rm -rf "$BUILD" "$REPO"
BUILDER_ARGS=(
    --force-clean
    --user
    --install-deps-from="$REMOTE_DEPS"
    --repo="$REPO"
)
if [ -n "$FLATPAK_GPG_KEY_ID" ]; then
    # Sign the OSTree commit itself. `flatpak build-bundle --gpg-sign` only signs
    # the OCI path, so a normal single-file bundle must carry an already signed
    # commit (this is also what `flatpak install` verifies).
    BUILDER_ARGS+=(
        --gpg-sign="$FLATPAK_GPG_KEY_ID"
        --gpg-homedir="$FLATPAK_GPG_HOMEDIR"
    )
fi
flatpak-builder "${BUILDER_ARGS[@]}" "$BUILD" "$MANIFEST"

# --- 6. bundle -------------------------------------------------------------
echo "==> exporting ${BUNDLE}"
# Start from a clean dist: a cached `target/` may still hold an older bundle.
rm -rf "$DIST"
mkdir -p "$DIST"
PUBKEY="${BUNDLE}.gpg"
BUNDLE_ARGS=()
if [ -n "$FLATPAK_GPG_KEY_ID" ]; then
    echo "==> exporting the Flatpak signing public key to ${PUBKEY}"
    # Binary keyring data: this is what `flatpak build-bundle --gpg-keys` and
    # `flatpak install --gpg-file` consume.
    gpg --homedir "$FLATPAK_GPG_HOMEDIR" --export "$FLATPAK_GPG_KEY_ID" > "$PUBKEY"
    [ -s "$PUBKEY" ] || die "failed to export the signing key ${FLATPAK_GPG_KEY_ID} to ${PUBKEY}"
    # Embed the public key so a plain `flatpak install ./bundle` verifies the
    # commit signature instead of silently trusting an unverified source.
    BUNDLE_ARGS+=(--gpg-keys="$PUBKEY")
fi
flatpak build-bundle "${BUNDLE_ARGS[@]}" "$REPO" "$BUNDLE" "$APP_ID"
[ -s "$BUNDLE" ] || die "flatpak build-bundle produced no bundle: ${BUNDLE}"
( cd "$DIST" && sha256sum "$(basename "$BUNDLE")" > "$(basename "$BUNDLE").sha256" )

# --- 7. verify the signed commit -------------------------------------------
if [ -n "$FLATPAK_GPG_KEY_ID" ]; then
    # OSTree stores GPG commit signatures in detached metadata under
    # `ostree.gpgsigs`; `ostree show --print-signatures` is not available in all
    # supported versions, so assert the detached-metadata key instead.
    detached_keys="$(ostree --repo="$REPO" show --list-detached-metadata-keys \
        "app/${APP_ID}/${ARCH}/master")" \
        || die "cannot read the OSTree detached metadata from ${REPO}"
    printf '%s\n' "$detached_keys" | grep -qx 'ostree.gpgsigs' \
        || die "OSTree commit app/${APP_ID}/${ARCH}/master carries no GPG signature"
fi

echo
echo "artifact : ${BUNDLE}"
echo "size     : $(wc -c < "$BUNDLE") bytes"
echo "sha256   : $(cut -d' ' -f1 "${BUNDLE}.sha256")"
if [ -n "$FLATPAK_GPG_KEY_ID" ]; then
    echo "signing  : GPG-signed OSTree commit (key ${FLATPAK_GPG_KEY_ID})"
    echo "public key: ${PUBKEY}"
    echo "verify   : flatpak install --user --gpg-file=$(basename "$PUBKEY") $(basename "$BUNDLE")"
else
    echo "signing  : UNSIGNED (FLATPAK_GPG_KEY_ID is not set)"
fi
echo "install  : flatpak install --user ${BUNDLE}"
echo "run      : flatpak run ${APP_ID}"
echo
echo "note: a produced bundle is not acceptance evidence on its own; run the app"
echo "      and record the result separately."
