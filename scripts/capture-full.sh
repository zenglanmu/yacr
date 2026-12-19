#!/usr/bin/env bash
# capture-full.sh - real-file, in-app full-window capture contract.
#
# Opens a drawing in the real Linux `native-below` host and writes the
# `cad_capture_full` image (CAD readback + WebKitGTK WebView snapshot,
# composited in Rust) to a PNG. This does NOT use a system screenshot tool,
# does NOT read the desktop framebuffer and does NOT unlock the session.
#
# The image is the **app content area** (WebView size), not the OS title bar.
# X11/XWayland runs `dom-canvas`, where `cad_capture_full` is explicitly
# `unsupported-runtime: fullCapture`; this script therefore requires native
# Wayland (or an explicit `GDK_BACKEND=wayland`).
#
# Contract (used by docs and manual tests):
#   * exit 0 only when the app ran and the output file starts with the PNG
#     signature; the log carries `[probe] full capture: wrote=...`;
#   * exit 2 when no native Wayland display is available;
#   * exit 3 when the run ended without a valid PNG (see the log);
#   * the script never claims visual correctness; a human/observer still reviews
#     the PNG.
#
# Usage:
#   scripts/capture-full.sh [--dwg <path>] [--out <png>] [--at <seconds>]
#                           [--timeout <seconds>] [--no-build] [--no-maximize]
#                           [--no-open]
#
# --no-open captures the document-less start page (WebView snapshot alone).
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"

prog="$(basename "${BASH_SOURCE[0]}")"
root="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
cd "$root"

dwg="$root/fixtures/dwg/synthetic-four-lines.dwg"
out="/tmp/opencode/yacr-capture-full-$(date -u +%Y%m%dT%H%M%SZ).png"
at=12
timeout_s=180
do_build=1
maximize=1
open_drawing=1

usage() {
    sed -n '2,30p' "$0" | sed 's/^# \{0,1\}//'
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --dwg) dwg="${2:-}"; shift 2 ;;
        --out) out="${2:-}"; shift 2 ;;
        --at) at="${2:-}"; shift 2 ;;
        --timeout) timeout_s="${2:-}"; shift 2 ;;
        --no-build) do_build=0; shift ;;
        --no-maximize) maximize=0; shift ;;
        --no-open) open_drawing=0; shift ;;
        -h|--help) usage; exit 0 ;;
        *) echo "error: unknown argument: $1" >&2; usage >&2; exit 64 ;;
    esac
done

if ! [[ "$at" =~ ^[0-9]+$ ]]; then
    echo "error: --at must be a non-negative whole number of seconds" >&2
    exit 64
fi
if ! [[ "$timeout_s" =~ ^[0-9]+$ ]]; then
    echo "error: --timeout must be a non-negative whole number of seconds" >&2
    exit 64
fi
if [[ "$open_drawing" == 1 && ! -f "$dwg" ]]; then
    echo "error: drawing not found: $dwg" >&2
    exit 64
fi
mkdir -p "$(dirname "$out")"

# Native Wayland only: `cad_capture_full` has no `dom-canvas` implementation.
if [[ -n "${GDK_BACKEND:-}" && "${GDK_BACKEND}" != "wayland" ]]; then
    echo "error: GDK_BACKEND=$GDK_BACKEND selects a non-native carrier; cad_capture_full is Wayland-only" >&2
    echo "       unset GDK_BACKEND (native Wayland is preferred) or set GDK_BACKEND=wayland" >&2
    exit 2
fi
if [[ -z "${WAYLAND_DISPLAY:-}" || -z "${XDG_RUNTIME_DIR:-}" ]]; then
    echo "error: native Wayland is required (WAYLAND_DISPLAY and XDG_RUNTIME_DIR)" >&2
    echo "       X11/XWayland runs dom-canvas, whose cad_capture_full is explicitly unsupported" >&2
    exit 2
fi

if [[ "$do_build" == 1 ]]; then
    echo "[capture-full] building UI"
    (cd apps/desktop-ui && npm run build)
fi

log="${out%.png}.log"
export YACR_PROBE_CAPTURE_FULL="$out"
export YACR_PROBE_CAPTURE_FULL_AT="$at"
export YACR_PROBE_CAPTURE_FULL_EXIT=1
if [[ "$maximize" == 0 ]]; then
    export YACR_PROBE_NO_MAXIMIZE=1
else
    unset YACR_PROBE_NO_MAXIMIZE
fi

if [[ "$open_drawing" == 1 ]]; then
    echo "[capture-full] dwg=$dwg out=$out at=${at}s timeout=${timeout_s}s"
    run_args=(--open "$dwg")
else
    echo "[capture-full] no-open (start page) out=$out at=${at}s timeout=${timeout_s}s"
    run_args=()
fi
set +e
timeout "$timeout_s" cargo run --locked -p app-linux --bin yacr \
    --features tauri/custom-protocol -- "${run_args[@]}" >"$log" 2>&1
status=$?
set -e

if [[ ! -f "$out" ]]; then
    # A page that never painted is refused inside the host (`fullCapture.
    # snapshot_stalled`): the WebView snapshot would omit DOM overlays that are
    # mounted and measured (a floating QuickCalc/dialog), so no image is
    # written at all. Name that case instead of only dumping the log.
    if grep -q 'fullCapture.snapshot_stalled' "$log"; then
        echo "error: the WebView painted no frame before the capture, so the host" >&2
        echo "       refused to write a stale snapshot (floating windows would be missing);" >&2
        echo "       keep the app window in the foreground and rerun; see $log" >&2
        exit 3
    fi
    echo "error: no PNG written (exit=$status); see $log" >&2
    tail -40 "$log" >&2 || true
    exit 3
fi
signature="$(od -An -tx1 -N8 "$out" | tr -d ' \n')"
if [[ "$signature" != "89504e470d0a1a0a" ]]; then
    echo "error: $out is not a PNG (exit=$status); see $log" >&2
    exit 3
fi
if ! grep -q '\[probe\] full capture: wrote=' "$log"; then
    echo "error: PNG exists but the log has no full-capture success line; see $log" >&2
    exit 3
fi

bytes="$(wc -c <"$out" | tr -d ' ')"
echo "[capture-full] wrote=$out bytes=$bytes log=$log"
echo "[capture-full] manual visual review is still required; this only proves the run wrote a PNG."
