#!/usr/bin/env python3
"""Static contracts for the Tauri 2 **Android host** (`apps/app-android`).

The host is a Tauri 2 WebView carrier with a **native `native-below`** CAD surface:
the shared React chrome runs in the Android WebView and the native Rust
`CadSession` owns the document, presenting through a `SurfaceView` layered beneath
the WebView (ADR 0027; the wasm `dom-canvas` session does not run on Android).
Nothing in this file builds an APK or runs a device;
that is `scripts/build-android.sh` plus a real emulator/device run. What it pins
is the wiring that makes such a run honest:

  * the standard Tauri mobile layout (`src-tauri/`, `[lib]` crate-type, no `main`);
  * `tauri` reachable **only** for an Android target, so host/`wasm32` checks keep
    compiling the documented empty shell instead of a host that cannot exist there;
  * `tauri.conf.json`: identifier, product name, workspace version, the Android UI
    bundle as `frontendDist`, the `beforeBuildCommand` that builds it, the bundle
    Android floor, the wasm-capable CSP;
  * the Android UI bundle writes its **own** directory (`apps/app-android/dist`)
    and never the desktop `apps/desktop-ui/dist`;
  * `app-android/package.json` keeps the pinned CLI and the `tauri` script the
    generated Gradle `rust` plugin invokes (`npm run tauri android
    android-studio-script`);
  * the native side is a **native-below** carrier: the Activity owns a `SurfaceView`
    under the transparent WebView and bridges its lifecycle to the native wgpu
    renderer through the frozen JNI symbols. The shared command set is registered by
    the native host (the command registry, not this file, owns its exact membership);
    the two shell-only reports stay present because the chrome still sends them;
  * the SAF document contract: `DocumentPicker.kt` launches `ACTION_OPEN_DOCUMENT` /
    `ACTION_CREATE_DOCUMENT` and does every read/write through `ContentResolver`,
    while `MainActivity` exposes the five `document*` instance-JNI entry points Rust
    calls (plus `onNewIntent` for external "Open with"). `bundle.fileAssociations`
    declares the **full importer set** from `packaging/mime/formats.json` (plus an
    `application/octet-stream` wildcard) so tauri-build can inject the VIEW intent
    filters;
  * the refusal contract: marker text, marker first, exit code `6` for `webgl2`;
  * the edge-to-edge gesture-bar inset: the Activity reads `WindowInsets` and
    publishes `--yacr-safe-bottom` on the page, and `mobile.css` is the consumer of
    that exact property name (the two halves of one contract, in two languages);
  * the generated Gradle project is committed, pinned to the documented NDK, exposes
    the **generated** full CAD font package (apps/app-android/font-assets, staged by
    `scripts/build-android-ui.sh` via the shared `scripts/lib/font-package.sh`), and
    its build outputs are ignored;
  * the NDK linker floor: `ndk`'s `nativewindow` feature is off while minSdk is 24,
    because it emits `-lnativewindow` and the NDK only ships that stub from API 26.

Every check reports one problem string; `main` prints them and exits non-zero.
Standard library only: this runs in the `core-quality` job, not on a runner with
the Android SDK.
"""

from __future__ import annotations

import pathlib
import sys

_LIB_DIR = pathlib.Path(__file__).resolve().parent / "lib"
if str(_LIB_DIR) not in sys.path:
    sys.path.insert(0, str(_LIB_DIR))

# The checks live in `scripts/lib/test_android_host/` so each code file stays
# under the 500-line bound; `main()` stays here and runs them in this order.
from test_android_host.document_checks import (  # noqa: E402
    check_document_picker_wiring,
    self_test_file_associations,
)
from test_android_host.host_checks import (  # noqa: E402
    check_config,
    check_generated_project_and_ignores,
    check_gesture_bar_inset,
    check_manifest,
    check_native_carrier,
    check_sources,
    check_ui_bundle_wiring,
    check_workspace_member,
)


def main() -> int:
    problems: list[str] = []
    for check in (
        check_workspace_member,
        check_manifest,
        check_config,
        check_sources,
        check_ui_bundle_wiring,
        check_gesture_bar_inset,
        check_native_carrier,
        check_document_picker_wiring,
        self_test_file_associations,
        check_generated_project_and_ignores,
    ):
        try:
            problems.extend(check())
        except Exception as error:  # noqa: BLE001 - a broken file must be reported, not crash
            problems.append(f"{check.__name__}: {error}")
    if problems:
        print("android-host: FAILED", file=sys.stderr)
        for problem in problems:
            print(f"  - {problem}", file=sys.stderr)
        return 1
    print("android-host OK: src-tauri layout, conf, Android-only tauri, shell reports, refusal contract, "
          "gesture-bar inset publisher, native SurfaceView/JNI carrier, SAF document picker/read slot, "
          "full importer file associations (formats.json + octet-stream wildcard), "
          "pinned NDK + generated full font package, "
          "deterministic Gradle (configuration cache disabled)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
