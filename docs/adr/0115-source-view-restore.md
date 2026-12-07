# ADR 0115 — Open imported source views through a derived 2D camera

- Status: Accepted (2026-12-07)
- Context: BIM domain, RVT importer, project browser
- Extends: ADR-0042 (BIM side tables), `.ymodel` minor 58

## Context

RVT projects carry their own view tree. The importer records the tree's identity in
`tables/source-views.json` (minor 58, ADR-0042): `id`/`kind`/`name`/`number`/`parent`/`class`/
`is_3d`/`has_camera`/`source`/`restore`. Those rows are metadata only. A 3D view whose camera
**and target** are readable becomes a Yacr named view and its row restores through
`VIEW RESTORE`; every plan/section/drafting row is informational and has no command.

That leaves the most useful Revit views unopenable. On the local 2024 sample all 50+ plan views
carry a real `View.plane` but **no active crop region**, so they are exactly the rows the old
rule discarded. The named-view table is capped at **32** rows, while the same sample has **157**
source views, so "create a named view per source row" is not viable.

## Decision

1. `tables/source-views.json` rows gain an optional `view` block: a derived `ViewCamera` and
   `WorkPlane`. This moves the format to **minor 59**; a pre-59 reader refuses the unknown field
   instead of dropping it. A row carries **either** `restore` (named view) **or** `view`
   (derived camera), never both.
2. The importer derives the camera from the source view's own `View.plane`:
   - **Active crop:** target is the crop centre projected on the view plane; the orthographic
     scale is the crop extent fitted to an 800-logical-pixel reference.
   - **Crop off (the common plan case):** derivation is deferred until the decoded document
     bounds are known, then the bounds centre is projected onto the view plane and the bounds
     extent is fitted to the same 800-pixel reference. The source view's drawing scale is the
     fallback when no bounds exist.
   - The work plane is the source view's own plane (`origin` at the camera target, `u`/`v` from
     the view's right/up), so drawing in the opened plan lands on that level/plane.
3. `VIEWSOURCE <id>` applies the row's derived camera and work plane through the ordinary
   `ViewSnapshot` restore path. It is **view-only**: no document write, revision bump, undo entry
   or named-view row.
4. Camera-bearing 3D rows keep the existing named-view path (`restore` → `VIEW RESTORE`).
5. The project browser sends `VIEWSOURCE <id>` when `restore` is absent and the new
   `cad_status.sourceSurfaces[].hasView` is true. A row with neither stays informational.

## Honest boundaries

- The derived camera is **not** a Revit-authored camera. The source view range (cut plane, top/
   bottom clip), crop clipping, V/G overrides, annotation, sheet content, phases and templates
   are **not** applied. The opened view shows the imported preview geometry from the derived
   camera.
- The orthographic scale is fitted (800-logical-pixel reference); the source record carries no
  viewport size. It is a documented fallback, not a claim about the Revit zoom.
- A row with no readable plane, and every sheet/schedule/legend row, stays informational and
  refuses by name (`view.source.no_camera`); an unknown id is `view.source.unknown`.
- The source view's own plane is reused as the work plane. That is a foundation for plan
  authoring, not an authoring implementation.

## Consequences

- Hundreds of source views stay openable without touching the 32-row named-view budget.
- The format gains minor 59; the archive, domain, db, connector, session status, project browser
  and their contract tests all carry the new field.
- Linux has contract + real-sample decode evidence. Windows/macOS/Android/Web runtime remains
  NOT VERIFIED.
