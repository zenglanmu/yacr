#!/usr/bin/env python3
"""Validate the workspace DAG and core integration boundaries (Python 3.11+).

Usage:
    python3 scripts/check-architecture.py [workspace-root]

`workspace-root` defaults to the repository the script lives in. It exists so the
guard contract test (`scripts/test-ui-migration-guards.py`) can point the check at
a temporary fixture workspace and mutate it without touching the real repo.

Two dependency views are kept deliberately separate:

* the **runtime graph** (ordinary `[dependencies]`, including target-specific
  ordinary tables) — used for `require_dependency` / `forbid_dependency`, cycle
  detection and the layer rules. Its semantics are unchanged.
* the **declared toolkit set** (ordinary + `build-dependencies` +
  `dev-dependencies`, each incl. target-specific tables) — used only by the
  toolkit ban, so an `iced` dependency cannot hide in a build script or a test
  target. Dependency renames
  (`x = { package = "iced", .. }`) and **workspace-inherited aliases**
  (`x.workspace = true`, defined in the selected root's
  `[workspace.dependencies]`) are both resolved to the real package name.
"""
from __future__ import annotations

import pathlib
import sys
import tomllib

_LIB_DIR = pathlib.Path(__file__).resolve().parent / "lib"
if str(_LIB_DIR) not in sys.path:
    sys.path.insert(0, str(_LIB_DIR))

# The `[patch.crates-io]` policy lives in `scripts/lib/check_architecture/` so a
# single code file stays under the 500-line bound; the entry script keeps the
# workspace DAG, the layer rules and `main()`.
from check_architecture.patch_policy import check_patch_policy  # noqa: E402

DEFAULT_ROOT = pathlib.Path(__file__).resolve().parents[1]

# Cargo tables. The runtime graph intentionally excludes build/dev deps so the
# layering/require/forbid rules keep their original meaning.
RUNTIME_TABLES = ("dependencies",)
ALL_TABLES = ("dependencies", "build-dependencies", "dev-dependencies")
# Toolkits that must not appear anywhere in the workspace.
TOOLKIT_PACKAGES = {"iced"}


def load_workspace_dependencies(root: pathlib.Path) -> dict:
    """Root `[workspace.dependencies]` (the aliases members inherit)."""
    workspace = tomllib.loads((root / "Cargo.toml").read_text())["workspace"]
    return workspace.get("dependencies", {})


def _workspace_alias_package(alias: str, workspace_dependencies: dict) -> str:
    """The real package name behind a `[workspace.dependencies]` alias entry."""
    entry = workspace_dependencies.get(alias)
    if isinstance(entry, dict):
        return entry.get("package", alias)
    return alias


def _dependency_names(section: dict, workspace_dependencies: dict) -> set[str]:
    """Package names declared in one dependency table.

    Resolves an explicit rename (`x = { package = "iced" }`) and an
    inherited workspace alias (`x.workspace = true`, whose real package is named
    in the selected root's `[workspace.dependencies]`) to the actual package name.
    """
    names: set[str] = set()
    for key, value in section.items():
        if not isinstance(value, dict):
            names.add(key)
        elif "package" in value:
            names.add(value["package"])
        elif value.get("workspace") is True:
            names.add(_workspace_alias_package(key, workspace_dependencies))
        else:
            names.add(key)
    return names


def _declared(
    manifest: dict, tables: tuple[str, ...], workspace_dependencies: dict
) -> set[str]:
    """Union of the named dependency tables, ordinary and target-specific."""
    names: set[str] = set()
    for table in tables:
        names |= _dependency_names(manifest.get(table, {}), workspace_dependencies)
    for target in manifest.get("target", {}).values():
        for table in tables:
            names |= _dependency_names(target.get(table, {}), workspace_dependencies)
    return names


def runtime_dependencies(
    manifest: dict, workspace_dependencies: dict | None = None
) -> set[str]:
    """Ordinary + target-ordinary deps (the historical `dependencies()` view)."""
    return _declared(manifest, RUNTIME_TABLES, workspace_dependencies or {})


def declared_dependencies(
    manifest: dict, workspace_dependencies: dict | None = None
) -> set[str]:
    """Ordinary + build + dev deps (incl. target tables), rename/alias-aware."""
    return _declared(manifest, ALL_TABLES, workspace_dependencies or {})


def load_packages(root: pathlib.Path) -> dict:
    workspace = tomllib.loads((root / "Cargo.toml").read_text())["workspace"]
    packages = {}
    for member in workspace["members"]:
        manifest = tomllib.loads((root / member / "Cargo.toml").read_text())
        packages[manifest["package"]["name"]] = manifest
    return packages


def check(root: pathlib.Path) -> int:
    packages = load_packages(root)
    manifest = tomllib.loads((root / "Cargo.toml").read_text())
    workspace_dependencies = manifest.get("workspace", {}).get("dependencies", {})
    check_patch_policy(root, manifest, workspace_dependencies)

    graph = {
        name: runtime_dependencies(manifest, workspace_dependencies) & packages.keys()
        for name, manifest in packages.items()
    }

    def require_dependency(package, dependency):
        assert package in packages, f"required package missing from workspace: {package}"
        assert dependency in graph[package], (
            f"{package} must depend on {dependency} (manifest dependency required)"
        )

    def forbid_dependency(package, dependency):
        assert package in packages, f"required package missing from workspace: {package}"
        assert dependency not in runtime_dependencies(
            packages[package], workspace_dependencies
        ), f"{package} must not depend on {dependency} (manifest dependency forbidden)"

    # Engine extraction boundaries: check declared package dependencies, not source
    # text, so violations have a stable, actionable manifest-level diagnostic.
    require_dependency("cad-engine", "cad-app")
    require_dependency("cad-engine", "cad-render-wgpu")
    forbidden_engine_dependencies = {
        "cad-host", "wgpu",
    }
    for dependency in sorted(forbidden_engine_dependencies):
        forbid_dependency("cad-engine", dependency)
    forbid_dependency("cad-app", "cad-engine")

    # Solid modelling adapter (ADR-0036 D1): `cad-kernel-solidcore` implements
    # the `SolidModeler` seam (`cad-kernel-adapter`) over the pinned kernel. It
    # sits on the neutral domain and the seam only: it must not reach the
    # database, the application/host layers, the renderer or any platform
    # binding, so the modeler stays a stateless content-in/content-out service.
    require_dependency("cad-kernel-solidcore", "cad-domain")
    require_dependency("cad-kernel-solidcore", "cad-kernel-adapter")
    forbidden_solidcore_dependencies = {
        "cad-db",
        "cad-app",
        "cad-host",
        "cad-ui-core",
        "cad-desktop-shell",
        "cad-render-wgpu",
        "tauri",
        "wgpu",
        "web-sys",
        "jni",
        "ndk",
        "android-activity",
    }
    for dependency in sorted(forbidden_solidcore_dependencies):
        forbid_dependency("cad-kernel-solidcore", dependency)

    # Mesh modelling adapter (ADR-0061): `cad-kernel-manifold` implements the
    # `MeshModeler` seam over the pinned `manifold-rust` kernel. Same shape as
    # the solid adapter: neutral domain + seam only, no database/app/host/UI/
    # renderer/platform edge, so it stays a stateless content-in/content-out
    # service.
    require_dependency("cad-kernel-manifold", "cad-domain")
    require_dependency("cad-kernel-manifold", "cad-kernel-adapter")
    forbidden_manifold_dependencies = {
        "cad-db",
        "cad-app",
        "cad-host",
        "cad-ui-core",
        "cad-desktop-shell",
        "cad-render-wgpu",
        "tauri",
        "wgpu",
        "web-sys",
        "jni",
        "ndk",
        "android-activity",
    }
    for dependency in sorted(forbidden_manifold_dependencies):
        forbid_dependency("cad-kernel-manifold", dependency)

    # The kernel **host** crate is a carrier-owned dependency: only a concrete
    # app host (`apps/app-*`) links it at runtime. No `cad-*` shared layer
    # may, because that would fold the pinned kernel into a reusable layer
    # instead of a carrier composition (ADR-0036 D1 / P1/C1).
    #
    # A **dev-dependency** stays allowed on purpose: `cad-cli-tools`'s
    # integration contract (`tests/solid_command.rs`) links the real modeler to
    # prove create/undo/tolerance behaviour, and its manifest carries an explicit
    # comment. The ban therefore checks the runtime graph only.
    for name in sorted(packages):
        if name in {"cad-kernel-solidcore", "cad-kernel-manifold"} or not name.startswith(
            "cad-"
        ):
            continue
        assert "cad-kernel-solidcore" not in runtime_dependencies(
            packages[name], workspace_dependencies
        ), (
            f"{name} must not depend on cad-kernel-solidcore at runtime "
            "(only a carrier app links the kernel; a dev-dependency for a "
            "contract test is allowed)"
        )
        assert "cad-kernel-manifold" not in runtime_dependencies(
            packages[name], workspace_dependencies
        ), (
            f"{name} must not depend on cad-kernel-manifold at runtime "
            "(only a carrier app links the mesh kernel; a dev-dependency for a "
            "contract test is allowed)"
        )

    # ymodel archive store (ADR-0037 D1/D11): `cad-store-zip` is the only
    # implementation of `cad_db::DocumentStore` — it turns a `DocumentSnapshot`
    # into `.ymodel` bytes and back. It sits above `cad-db` (the snapshot types
    # are the whole seam) and below every carrier: only the `apps/app-*` hosts may
    # link it, because a `cad-*` shared layer that could open a document would
    # drag the container format into the database/UI layers the ADR keeps
    # format-free. The ban is the mirror image of the `cad-kernel-solidcore` rule
    # above: there a carrier-owned dependency must not be named by a shared layer,
    # here a carrier-owned one must not be *required* by a shared layer.
    require_dependency("cad-store-zip", "cad-db")
    forbidden_store_dependencies = {
        "cad-app",
        "cad-host",
        "cad-ui-core",
        "cad-desktop-shell",
        "tauri",
        "web-sys",
        "jni",
        "ndk",
        "android-activity",
    }
    for dependency in sorted(forbidden_store_dependencies):
        forbid_dependency("cad-store-zip", dependency)

    for name in sorted(packages):
        if name == "cad-store-zip" or not name.startswith("cad-"):
            continue
        assert "cad-store-zip" not in runtime_dependencies(
            packages[name], workspace_dependencies
        ), (
            f"{name} must not depend on cad-store-zip at runtime "
            "(only an apps/app-* carrier opens or saves a .ymodel document)"
        )

    # Shared UI layer boundary: the platform-independent UI logic (`cad-ui-core`)
    # sits above the UI-free application/host contracts it consumes — it depends on
    # `cad-host` (the owner-thread session wraps `HostCore`) — and below every
    # concrete host/presenter. It must stay toolkit- and GPU-free: no UI
    # toolkit, no wgpu, no Tauri/GTK/portal, and no platform bindings.
    require_dependency("cad-ui-core", "cad-app")
    require_dependency("cad-ui-core", "cad-host")
    forbidden_ui_core_dependencies = {
        "wgpu",
        "tauri", "tauri-build", "gtk", "gdk", "gdkx11", "ashpd",
        "web-sys", "android-activity", "jni", "ndk",
    }
    for dependency in sorted(forbidden_ui_core_dependencies):
        forbid_dependency("cad-ui-core", dependency)

    # Desktop shell layer: `cad-desktop-shell` is the shared Tauri command/state
    # layer between `cad-ui-core` and the concrete `apps/app-*` hosts. It is the
    # **only** shared layer allowed to depend on `tauri`, and it must stay
    # toolkit-, portal- and GPU-free. `cad-app`/`cad-host`/`cad-platform` are
    # allowed (it names `cad_app` queue types); the renderer and engine are not
    # (telemetry stays app-side behind the `ShellTelemetry` seam).
    #
    # `app-windows` is the Windows desktop host (Tauri/WebView2 + native CAD
    # child HWND) and `app-macos` the macOS host (Tauri/WKWebView + native CAD
    # child NSView): like `app-linux`, both consume the shared command/state
    # layer, so the edge is required rather than merely allowed.
    #
    # `app-android` is the Android `native-below` carrier (P5): the native
    # `CadSession` owns `cad-db`, so its CAD commands (`cad_status`,
    # `cad_command`, the settings/layers reads, `probe_input`) are served by the
    # same shared registry — the edge is required, not optional. The JNI/NDK
    # bindings stay in that app (the `cad-*` platform-leak rule below).
    require_dependency("cad-desktop-shell", "cad-ui-core")
    require_dependency("app-linux", "cad-desktop-shell")
    require_dependency("app-windows", "cad-desktop-shell")
    require_dependency("app-macos", "cad-desktop-shell")
    require_dependency("app-android", "cad-desktop-shell")
    # `app-ios` is the iOS `native-below` carrier: native `CadSession` owns
    # `cad-db` and the shared command registry serves its IPC commands. Its
    # UIKit/objc2 bindings stay in that app (the platform-leak rule below).
    require_dependency("app-ios", "cad-desktop-shell")
    forbidden_desktop_shell_dependencies = {
        "gtk", "gdk", "gdkx11", "ashpd", "wgpu", "cad-render-wgpu", "cad-engine",
        "iced", "acadrust",
    }
    for dependency in sorted(forbidden_desktop_shell_dependencies):
        forbid_dependency("cad-desktop-shell", dependency)

    visited, active = set(), set()

    def visit(name):
        assert name not in active, f"dependency cycle at {name}"
        if name in visited:
            return
        active.add(name)
        for dependency in graph[name]:
            visit(dependency)
        active.remove(name)
        visited.add(name)

    for name, manifest in packages.items():
        visit(name)
        deps = runtime_dependencies(manifest, workspace_dependencies)
        # Every named dependency table, ordinary or target-specific, runtime,
        # build or dev: used by the bans that must not be evadable through a
        # build script or a test target.
        declared = declared_dependencies(manifest, workspace_dependencies)
        if name != "cad-connector-acadrust":
            assert "acadrust" not in deps, f"parser escaped importer: {name}"
        # The modelling kernel (ADR-0036 D1) is owned by `cad-kernel-solidcore`
        # alone, exactly as `acadrust` is owned by the importer: no other crate
        # may name the kernel, its portable record, its converter or its mesher,
        # so no kernel type can cross the `SolidModeler` seam. `acadrust` is
        # checked on runtime dependencies only (a build-time parser helper is a
        # deliberate carve-out); the kernel names are checked on **every**
        # declared table, because a kernel in a test or build target is still a
        # second consumer of the pin.
        if name != "cad-kernel-solidcore":
            escaped = declared & {
                "solidcore",
                "solidcore-ops",
                "solidcore-record",
                "solidcore-convert",
                "solidcore-tess",
            }
            assert not escaped, f"solid kernel escaped adapter: {name} -> {sorted(escaped)}"
        # The mesh kernel (ADR-0061) is owned by `cad-kernel-manifold` alone.
        # Every declared table is checked, exactly as for `solidcore`.
        if name != "cad-kernel-manifold":
            escaped = declared & {"manifold-rust"}
            assert not escaped, f"mesh kernel escaped adapter: {name} -> {sorted(escaped)}"
        # The cadkit DGN reader (and its neutral document model) is owned by
        # `cad-connector-dgn` only. `cadkit-core` is not a shared domain model: it
        # is the parser's document type, and leaking it into another crate would
        # create a second document authority beside `cad-db`.
        if name != "cad-connector-dgn":
            escaped = deps & {"cadkit-dgn", "cadkit-core"}
            assert not escaped, f"cadkit parser escaped importer: {name} -> {sorted(escaped)}"
        # The DGN reader and its neutral document model are only reachable from
        # the format adapter; no other package may import either crate directly.
        if name != "cad-connector-dgn":
            assert "cadkit-dgn" not in deps, f"DGN parser escaped importer: {name}"
            assert "cadkit-core" not in deps, f"DGN document model escaped importer: {name}"
        # Every package is banned from the toolkit, including build and dev
        # dependency tables (the runtime graph alone would miss a build-time
        # toolkit) and workspace-inherited aliases.
        toolkit = declared & TOOLKIT_PACKAGES
        assert not toolkit, f"UI/toolkit dependency leaked into {name}: {sorted(toolkit)}"
        if name != "cad-render-wgpu":
            assert "wgpu" not in deps, f"GPU dependency escaped renderer: {name}"
        if name.startswith("cad-") and name != "cad-render-wgpu":
            assert not deps & {"web-sys", "android-activity", "jni", "ndk"}, f"platform leaked into {name}"
        if name == "cad-domain":
            assert not graph[name], "domain depends on another CAD package"
        if name == "cad-db":
            assert graph[name] <= {"cad-domain"}, "database depends on a higher layer"
    # Cargo patch policy: only a tracked, pinned entry from `PATCH_LEDGERS`.
    # (The pre-check above has already validated it; no patch is the norm.)
    print(f"Architecture OK: {len(packages)} packages, acyclic and core boundaries intact")
    return 0


def main(argv: list[str] | None = None) -> int:
    argv = list(sys.argv[1:] if argv is None else argv)
    root = pathlib.Path(argv[0]).resolve() if argv else DEFAULT_ROOT
    try:
        return check(root)
    except AssertionError as error:
        print(f"architecture check FAILED: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
