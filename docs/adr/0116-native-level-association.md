# ADR 0116 — Native level association and level-move propagation

- Status: Accepted (2026-12-07)
- Context: BIM domain, native architecture commands, level manager
- Extends: ADR-0115 (source views), native `LEVEL`/`LEVELEDIT`

## Context

`LEVELEDIT ELEVATION` originally moved only the level datum: the datum LINE, its
label TEXT and the BIM `Level Data` psets. Native architecture elements carried no
level reference (`BimElement.level` is `None`), so a wall, slab, column, beam,
door or window did not follow its level. That differs from Revit, where an
element's base constraint is a level and moving that level moves the element.

Imported levels are a different store: `BimDefinition::Level` rows in
`tables/bim-definitions.json`, referenced by imported BIM elements. They have no
datum entity and the imported preview geometry has no per-level transform, so
they are not part of this native write path.

## Decision

1. Every native architecture element created at a level elevation carries an
   inline **`Level` pset**:
   - `Id`: the native level entity id (stable across rename),
   - `Name`: the level display name,
   - `BaseOffset`: the element's base z minus the level elevation (relative).
   The association is chosen by the creation elevation (work plane, selected
   LINE/profile, or member start) within `1e-6` document units of a native
   `level` element. No native level at that elevation means no association.
2. `LEVELEDIT ELEVATION` translates every associated native entity by the same
   z delta, in the **same revision and undo step** as the level datum:
   - LINE / polyline / text / point / circle / arc / ellipse / spline / mesh:
     translate the stored geometry;
   - `Body3d`: add the delta to the exact `BrepPlacement.translation.z` (or
     install an identity placement with that translation), translate the stored
     display mesh vertices and edge polylines, and drop the `kernel_record`
     sidecar so a later lift cannot reuse un-moved pcurves;
   - update the absolute psets: wall `Dimensions.BaseOffset`, beam/brace
     `Identity Data.StartZ/EndZ`. The relative `Level.BaseOffset` and the door/
     window `Sill` stay as they are.
   - A hosted door/window is included through its `Opening Data.Host` link even
     when an older opening predates the `Level` pset.
   - The room label (a plain TEXT beside the room boundary) moves when its exact
     generated text is still present.
   - An unsupported geometry variant refuses the whole edit (`leveledit.
     geometry_unsupported`) before anything is staged.
3. `LEVELEDIT NAME` updates the level datum and the `Level.Name` pset on every
   associated element; the entity rows are recorded as no-op patches so the
   mixed BIM/entity undo record remains paired.
4. `LEVELEDIT DELETE` refuses a level with associated components
   (`leveledit.in_use`), like Revit refusing to delete a level in use.
5. Imported `BimDefinition::Level` rows remain read-only in the level manager.

## Honest limits

- An element created before this association existed has no `Level` pset and does
  not follow a later level move. There is no automatic reassignment by proximity
  yet.
- Generic `MOVE`/`ERASE`/property edits do not update `Level.BaseOffset`; the
  relative value is a creation-time record, not a live constraint.
- Imported levels and their preview geometry are not moved. Doing that would need
  a definition write path and per-element transforms for the imported meshes.
- The room label is found by its generated text; a hand-edited room label is not
  moved.

## Consequences

- Moving a native level now matches the Revit base-constraint behavior for
  native walls, slabs, columns, framing, rooms and hosted openings.
- The document format does not change (BIM psets are open tokens); existing
  documents simply have elements without the new pset.
- The level manager hint and the architecture compatibility row state that native
  components follow and imported definitions are read-only.
