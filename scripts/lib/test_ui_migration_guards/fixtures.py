"""The minimal workspace fixture for the architecture guard contract.

Split out of `scripts/test-ui-migration-guards.py` so each code file stays under
the 500-line bound. `ARCH_MEMBERS` is the same mapping: the member manifests a
throwaway workspace needs to satisfy every require/forbid rule of
`scripts/check-architecture.py`.
"""
from __future__ import annotations

# Minimal member set that satisfies every require/forbid rule of the guard.
ARCH_MEMBERS: dict[str, str] = {
    "crates/cad-domain": (
        '[package]\nname = "cad-domain"\nversion = "0.1.0"\n'
    ),
    "crates/cad-db": (
        '[package]\nname = "cad-db"\nversion = "0.1.0"\n\n'
        '[dependencies]\ncad-domain = { path = "../cad-domain" }\n'
    ),
    "crates/cad-app": (
        '[package]\nname = "cad-app"\nversion = "0.1.0"\n'
    ),
    "crates/cad-host": (
        '[package]\nname = "cad-host"\nversion = "0.1.0"\n'
    ),
    "crates/cad-platform": (
        '[package]\nname = "cad-platform"\nversion = "0.1.0"\n'
    ),
    "crates/cad-engine": (
        '[package]\nname = "cad-engine"\nversion = "0.1.0"\n\n'
        '[dependencies]\ncad-app = { path = "../cad-app" }\n'
        'cad-render-wgpu = { path = "../cad-render-wgpu" }\n'
    ),
    "crates/cad-render-wgpu": (
        '[package]\nname = "cad-render-wgpu"\nversion = "0.1.0"\n\n'
        '[dependencies]\nwgpu = "=30.0.1"\n'
    ),
    "crates/cad-connector-acadrust": (
        '[package]\nname = "cad-connector-acadrust"\nversion = "0.1.0"\n\n'
        '[dependencies]\nacadrust = "0.6.3"\n'
    ),
    "crates/cad-kernel-adapter": (
        '[package]\nname = "cad-kernel-adapter"\nversion = "0.1.0"\n\n'
        '[dependencies]\ncad-domain = { path = "../cad-domain" }\n'
    ),
    "crates/cad-kernel-solidcore": (
        '[package]\nname = "cad-kernel-solidcore"\nversion = "0.1.0"\n\n'
        '[dependencies]\ncad-domain = { path = "../cad-domain" }\n'
        'cad-kernel-adapter = { path = "../cad-kernel-adapter" }\n'
    ),
    "crates/cad-kernel-manifold": (
        '[package]\nname = "cad-kernel-manifold"\nversion = "0.1.0"\n\n'
        '[dependencies]\ncad-domain = { path = "../cad-domain" }\n'
        'cad-kernel-adapter = { path = "../cad-kernel-adapter" }\n'
    ),
    "crates/cad-store-zip": (
        '[package]\nname = "cad-store-zip"\nversion = "0.1.0"\n\n'
        '[dependencies]\ncad-db = { path = "../cad-db" }\n'
    ),
    "crates/cad-ui-core": (
        '[package]\nname = "cad-ui-core"\nversion = "0.1.0"\n\n'
        '[dependencies]\ncad-app = { path = "../cad-app" }\n'
        'cad-host = { path = "../cad-host" }\n'
    ),
    "crates/cad-desktop-shell": (
        '[package]\nname = "cad-desktop-shell"\nversion = "0.1.0"\n\n'
        '[dependencies]\ncad-ui-core = { path = "../cad-ui-core" }\n'
    ),
    "apps/app-linux": (
        '[package]\nname = "app-linux"\nversion = "0.1.0"\n\n'
        '[dependencies]\ncad-desktop-shell = { path = "../../crates/cad-desktop-shell" }\n'
    ),
    "apps/app-windows": (
        '[package]\nname = "app-windows"\nversion = "0.1.0"\n\n'
        '[dependencies]\ncad-desktop-shell = { path = "../../crates/cad-desktop-shell" }\n'
    ),
    "apps/app-macos": (
        '[package]\nname = "app-macos"\nversion = "0.1.0"\n\n'
        '[dependencies]\ncad-desktop-shell = { path = "../../crates/cad-desktop-shell" }\n'
    ),
    "apps/app-android": (
        '[package]\nname = "app-android"\nversion = "0.1.0"\n\n'
        '[dependencies]\ncad-desktop-shell = { path = "../../crates/cad-desktop-shell" }\n'
    ),
    "apps/app-ios": (
        '[package]\nname = "app-ios"\nversion = "0.1.0"\n\n'
        '[dependencies]\ncad-desktop-shell = { path = "../../crates/cad-desktop-shell" }\n'
    ),
}
