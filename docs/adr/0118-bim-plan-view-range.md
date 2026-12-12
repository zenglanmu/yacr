# ADR 0118 — BIM plan view range: live cut, crop, native plan symbols and persistence

- Status: Accepted (2026-12-12)
- Context: BIM domain, `native-below` scene builder, View Control Bar
- Extends: ADR-0042 (BIM side tables), ADR-0115 (source-view restore)

## Context

Until now "plan" in this build meant one thing: move the camera to the 2D
orthographic top view (`PLAN`, `cad_set_view { preset: "plan" }`, or a derived
RVT source view). That is a **camera**, not Revit's floor plan.

Revit's plan view is a live derived view:

- The view has a **View Range** (`Top`, `Cut plane`, `Bottom`, `View depth`).
  Elements above the cut plane are hidden; elements between the cut and the view
  depth are drawn in projection; below the view depth is hidden. The cut plane is
  a view property (default ≈ 1.2 m above the associated level).
- Family geometry supplies the **cut appearance** (`Cuttable`, "When cut in
  Plan/RCP") and optional symbolic plan lines. Doors/windows normally show a
  family-defined swing/frame symbol; the host wall is cut by the opening.
- It is not a pre-baked 2D projection: changing the model or the view range
  regenerates the plan.

Our `MAKE2D` is a static copy with hidden-line removal; it is not the plan view
and would be both wrong and slow as a live view.

## Decision

1. `Viewport` gains `view_range: Option<cad_domain::ViewRange>`: `top`, `cut`,
   `bottom`, `depth` and an optional world-XY `crop`. It is **session view
   state**, never `cad-db` geometry, a revision, a history entry or a
   `ChangeSet`. It applies only in the 2D observation; a stored value never
   clips a 3D view.
2. Entering the plan observation (`PLAN`, a `cad_set_view` plan preset,
   `VIEWSOURCE`, `SWITCH2D3D` back to 2D, `RESETVIEW`) installs a default range
   when none is set: cut = active work-plane elevation + 1.2 m (converted into
   the document's source unit), top = cut + 1.2 m, bottom = the level, depth =
   the level - 1.2 m. This is our declared default, not a Revit template claim.
3. `VIEWRANGE TOP|CUT|BOTTOM|DEPTH <height>`, `VIEWRANGE SET <top> <cut> <bottom>
   <depth>`, `VIEWRANGE CROP <x1> <y1> <x2> <y2>|OFF` and `VIEWRANGE OFF` edit
   the range; a bare `VIEWRANGE` reports it. `cad_status.viewRange` exposes all
   fields additively (absent when unset). The command is BIM-only and
   Viewer-legal.
4. The scene builder receives the range through `DisplaySettings`
   (`plan_cut`/`plan_depth`/`plan_crop`, quantised so the version stays `Eq`):
   - everything above the cut and below the depth is clipped with
     `clip_delta`, and the crop is applied as four vertical clip planes;
   - the triangle/plane intersections are collected from the **display
     tessellation already built for this frame** (`section_segments`, shared with
     `MAKE2D`), joined into closed loops and appended as a neutral-grey outline
     plus an alpha poche mesh; open/holed loops keep the outline and are not
     filled;
   - the view is built as wireframe bodies, so the result is linework plus the
     cut contour rather than a shaded top face.
   A view range takes precedence over the document section plane.
5. Native `DOOR`/`WINDOW` elements get one derived plan symbol batch from their
   `Opening Data` and the host wall's stored baseline (door 90° leaf + swing
   arc, window two lines). Imported RVT rows have no such native psets and only
   get the geometric cut/contour.
6. The BIM tray gets a **View range** panel (top/cut/bottom/depth + crop) that
   sends the same commands; `ViewControlBar` keeps the compact cut field.
7. `tables/views.json` and `tables/scenes.json` rows gain an optional
   `view_range` block. `VIEW SAVE`/`SCENE SAVE` capture it and their restores
   apply it; `.ymodel` moves to **minor 60** (older readers refuse the unknown
   field).

## Honest boundaries

- `top`/`bottom` are stored, validated and exposed, but the renderer's actual
  clips are cut and view depth (the crop is the four vertical planes). Revit's
  primary-range separation above the cut is not fully reproduced.
- The contour/poche come from the display tessellation's plane intersection. It
  is not an exact B-rep section and has no hidden-line removal; a curved or
  coarse mesh shows its tessellation. Poche is skipped for open or holed loops.
- Imported RVT plans are approximations. `rvt` 0.27 exposes
  `native_symbol_cuts`/`native_wall_cuts` (door/window cut loops and host wall
  cuts) but not the family symbolic plan lines or `Cuttable` flag, so imported
  doors/windows get no symbol batch.
- View-specific V/G, automatic annotation/tags, family type symbols, schedules,
  phases and templates are not implemented. Document text (room/level labels)
  still draws as ordinary entities.
- The cut pass runs inside the existing scene preparation, not a separate
  background job. A large model therefore pays one extra tessellation traversal
  when the cut is set; there is no separate progress stream. The batch-level
  z-range skip keeps non-crossing batches cheap.
- Runtime evidence is Linux `native-below` only. Other carriers are compile /
  contract only until separately run.

## Consequences

- A 2D plan can now be a real section view (`VIEWRANGE CUT`) instead of only a
  top camera.
- `VIEWRANGE` joins the command vocabulary and the typed argument table; the
  count/gating contracts move by one.
- The next slices can add the rest of the view range, native family plan symbols
  and crop on this view model without changing the command's meaning.
