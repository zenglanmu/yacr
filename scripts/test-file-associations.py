#!/usr/bin/env python3
"""Cross-carrier OS file-association gate.

``packaging/mime/formats.json`` is the **single authority** for the set of file
types Yacr claims at the OS level (AGENTS.md iron rule 9: a capability that every
carrier exposes needs one carrier-independent contract plus a test that fails when
a single carrier drifts). The carriers do not read the JSON at build time -- a
``.desktop`` file, a shared-mime-info XML, an AppStream metainfo entry, a Tauri
Android ``bundle.fileAssociations`` list, a *committed* generated
``AndroidManifest.xml`` and a ``CFBundleDocumentTypes`` heredoc inside a shell
script cannot -- so every one of them is a hand transcription that silently rots.
This gate re-reads all of them on every run and compares them with the authority.

What it checks:

* **canonical sanity** -- extensions are unique, lowercase and dot-free; every
  ``mimeTypes[].extensions`` member is a canonical extension; every canonical
  extension has at least one MIME type; MIME types are not duplicated;
  ``sharedMimeInfo`` types are a subset of the advertised MIME types; the
  Windows object-code type ``application/x-coff`` is never declared (the
  Geomview coloured-OFF variant is ``application/x-geomview-coff``; see the
  ``$comment`` prose in the authority, which explains that choice and is not a
  declaration).
* **in-app pickers** -- the three Rust ``OPEN_EXTENSIONS`` arrays
  (``app-linux`` / ``app-windows`` / ``app-macos`` ``src/platform.rs``, the
  ``const`` definition only, never the ``#[cfg(test)]`` uses) must equal the
  canonical ``extensions`` array exactly, in order: a native carrier opens every
  format the authority associates. The **browser** picker makes a narrower
  claim -- ``WEB_OPEN_EXTENSIONS`` (``apps/desktop-ui/src/host/web-adapter-contract.ts``)
  must equal ``webOpenExtensions`` from the authority (the connector tail the
  DWG/DXF-only wasm bundle is compiled with) and that policy set must stay a
  subset of ``extensions``: a page may advertise less than the OS association,
  never more. ``apps/app-web/Cargo.toml`` must keep the Rust half of that
  contract -- a ``cad-app`` edge with ``default-features = false`` and no
  ``formats-*`` feature -- or the bundle silently regains every connector.
* **Linux** -- the ``.desktop`` ``MimeType=`` set equals the canonical MIME-type
  set and keeps its trailing ``;``; the Flatpak manifest installs the
  shared-mime-info XML at ``/app/share/mime/packages/<app-id>.xml`` and ships it
  as a source; the XML defines exactly the ``sharedMimeInfo`` types with exactly
  their declared globs and never redefines a type shared-mime-info already ships
  (``image/vnd.dwg``, ``image/vnd.dxf``, ``model/obj``, ``model/stl``); the
  AppStream metainfo ``<mediatype>`` list covers every canonical MIME type.
* **Android** -- ``bundle.fileAssociations`` has, for every canonical MIME type,
  exactly one association carrying that type and exactly that type's canonical
  extensions, every association declares the lowercase ``view`` intent action,
  one ``application/octet-stream`` association covers the whole canonical set,
  the union of all extensions is the canonical set, and the **committed**
  generated ``AndroidManifest.xml`` really contains the matching
  ``android:pathPattern`` / ``android:mimeType`` entries (a stale generated block
  is the failure this catches -- regenerating it is a separate step).
* **macOS** -- the ``CFBundleDocumentTypes`` block written by
  ``scripts/package-macos-release.sh`` covers every canonical extension.
* **Windows** -- there is no association to assert: the release artifact is a zip
  with no installer, so ``docs/windows-app.md`` must say explicitly that registry
  file associations are **NOT IMPLEMENTED** and that they can only be wired by an
  installer bundler. The gate asserts that honest boundary instead of inventing a
  carrier.

Exit codes: ``0`` every carrier agrees (``OK: 0 mismatches``), ``1`` at least one
carrier drifted (every mismatch is printed), ``2`` an input could not be read or
parsed -- a shape error is *never* reported as a pass (the anchors this gate
parses moved, so re-derive the gate, do not widen it by accident).

Stdlib only, no network, no writes. Paths resolve from ``__file__``, not the
current directory.
"""

from __future__ import annotations

import pathlib
import sys

_LIB_DIR = pathlib.Path(__file__).resolve().parent / "lib"
if str(_LIB_DIR) not in sys.path:
    sys.path.insert(0, str(_LIB_DIR))

# The authority model and the per-carrier checks live in
# `scripts/lib/test_file_associations/` so each code file stays under the
# 500-line bound; `main()` stays here and runs the checks in this order.
from test_file_associations.canonical_checks import (  # noqa: E402
    check_canonical,
    check_pickers,
    check_web_wasm_bundle,
)
from test_file_associations.carrier_checks import (  # noqa: E402
    check_android,
    check_linux,
    check_macos,
    check_windows,
)
from test_file_associations.model import (  # noqa: E402
    FORMATS,
    ShapeError,
    load_canonical,
    rel,
)


def main() -> int:
    try:
        canonical = load_canonical()
        problems: list[str] = []
        problems.extend(check_canonical(canonical))
        problems.extend(check_pickers(canonical))
        problems.extend(check_web_wasm_bundle())
        problems.extend(check_linux(canonical))
        problems.extend(check_android(canonical))
        problems.extend(check_macos(canonical))
        problems.extend(check_windows(canonical))
    except ShapeError as exc:
        print("file-associations FAILED: %s" % exc)
        return 2

    print(
        "authority: %s: %d extensions, %d mime types, %d shared-mime-info types"
        % (
            rel(FORMATS),
            len(canonical.extensions),
            len(canonical.types),
            len(canonical.shared_mime_info),
        )
    )
    print(
        "carriers: pickers (linux/windows/macos/web), linux (.desktop + flatpak "
        "manifest + mime xml + metainfo), android (conf + committed manifest), "
        "macos (Info.plist), windows (NOT IMPLEMENTED boundary)"
    )

    if problems:
        print("\nFAIL: %d mismatch(es)" % len(problems))
        for line in problems:
            print("  - " + line)
        return 1
    print("OK: 0 mismatches")
    return 0


if __name__ == "__main__":
    sys.exit(main())
