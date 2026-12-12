# Validation — BIM plan view range, crop, plan symbols and persistence (2026-12-12)

Status label: **Linux contract evidence + one Wayland GUI observation of the 2D plan entry.**
Windows / macOS / Android / Web are **NOT VERIFIED**. The GUI run is not pixel or performance
acceptance; the numeric view-range inputs were not reliably scriptable in this WebView session.

## What changed

- `Viewport.view_range: Option<ViewRange>` (`top`/`cut`/`bottom`/`depth` + optional crop) is
  session view state; no `cad-db` write, revision, history or `ChangeSet`.
- Entering a plan view installs a default range when none is set: cut = work-plane elevation +
  1.2 m (converted to the document's source unit), top = cut + 1.2 m, bottom = the level, depth =
  the level - 1.2 m.
- `VIEWRANGE TOP|CUT|BOTTOM|DEPTH <h>`, `SET <top> <cut> <bottom> <depth>`,
  `CROP <x1> <y1> <x2> <y2>|OFF` and `OFF` edit it; a bare `VIEWRANGE` reports it.
  `cad_status.viewRange` exposes all fields; the BIM tray has a View range panel and the View
  Control Bar keeps the compact cut field.
- The scene clips above the cut and below the depth, clips to the crop rectangle, draws the cut
  contour, and fills closed loops as poche. Native `DOOR`/`WINDOW` elements get derived plan
  symbols (door leaf + swing arc, window double line) from `Opening Data` + the host wall.
- `NamedView`/`Scene` rows carry an optional `view_range`; `VIEW`/`SCENE` save/restore follow it.
  `.ymodel` `FORMAT_MINOR` is now **60**.

## Contract evidence (commands run this round)

| Command | Result |
|---|---|
| `cargo test -p cad-app --lib --locked` | **3908 passed, 3 ignored** (view range set/clear/default/refusal, crop clip, cut contour, native door symbol + poche, architecture suite) |
| `cargo test -p cad-ui-core --lib --locked` | **1072 passed, 1 ignored** (VIEWRANGE grammar, view-range status projection, command vocabulary 327) |
| `cargo test -p cad-host --lib --locked` | **560 passed** (display-settings mapping including the plan range) |
| `cargo test -p cad-domain --lib --locked` | **307 passed** (ViewRange roundtrip, ordering refusal, NamedView `view_range`) |
| `cargo test -p cad-db --lib --locked` | **538 passed** (snapshot/view table codecs) |
| `cargo test -p cad-store-zip --test archive --test bim_minor --test views_minor --test scenes_minor --locked` | passed; the named-view range row stamps **minor 60** |
| `(cd apps/desktop-ui && npm test)` | passed (tsc + Node tests; VIEWRANGE grammar/document scope, tray panel list) |
| `cargo clippy -p cad-app -p cad-host -p cad-ui-core -p cad-domain -p cad-store-zip --all-targets --locked -- -D warnings` | passed |
| `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | passed |

## GUI observation (Linux Wayland, real GPU)

`target/debug/yacr --open fixtures/ifc/synthetic-wall-semantics.ifc` on the live GNOME Wayland
session (Vulkan Quadro P620) with `WEBKIT_FORCE_ACCESSIBILITY=1`; the BIM View tab's `平面`
button was pressed through AT-SPI and the status read `选择 2D 模型` with ViewCube `TOP`.

The BIM tray lists the new **视图范围** panel and the View Control Bar's cut field reads **1.2**,
confirming that entering the plan installed the default range. The panel's four fields and crop
inputs are present. This WebView session does not expose reliable editable-text events, so typing
a changed value through AT-SPI did not update React's controlled state; a scripted visual redraw
of a *changed* range is therefore not claimed. A human must type one value in the real UI for a
visual acceptance run.

## Not verified / boundaries

- The contour/poche are the display tessellation's plane intersection; not an exact B-Rep section
  and no hidden-line removal. Poche skips open or holed loops.
- `top`/`bottom` are stored/validated/shown, but the renderer's actual clips are cut, view depth and
  crop; Revit's primary-range separation above the cut is not fully reproduced.
- Imported RVT doors/windows get no family symbol (the native `Opening Data` psets do not exist);
  `rvt` 0.27 exposes cut loops/host cuts but not symbolic plan lines or `Cuttable` flags.
- View-specific V/G, automatic annotation/tags, family type symbols, schedules, phases and
  templates are not implemented; document TEXT/room/level labels still draw as entities.
- The cut/poche pass runs inside the existing scene preparation; no separate progress stream. The
  batch z-range skip keeps non-crossing batches cheap.
- Windows/macOS/Android/Web runtime, pixel and performance acceptance: **NOT VERIFIED**.
