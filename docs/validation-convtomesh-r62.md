# Round 62 — `CONVTOMESH` bounded body-to-mesh conversion

Lane `convtomesh`, branch `r62/convtomesh` (based on `ccd0e0a53`). Date 2027-01-01.

## Delivered capability (bounded)

`CONVTOMESH` graduates from the Wave 19 named refusal
(`convtomesh.unsupported: 3D solids, surfaces and meshes are not modeled`) to a
real **bare, selection-driven** Work-only command:
`CommandId::Extended(ExtendedCommandId::ConvertToMesh)` (the name leaves
`RefusalId`/`REFUSAL_TABLE`; `ExtendedCommandId::ALL` grows by one and
`RefusalId::ALL` shrinks 296 → 295, so the vocabulary total is unchanged and
`COMMAND_TABLE.len() + REFUSAL_TABLE.len()` stays at its old value). No
`ARGUMENT_SELECTORS` row and no tool parameter are added.

For every selected **whole model-space** `Body3d` the command produces one new
`AcDbSubDMesh` row (`SemanticGeometry::Mesh`) and deletes the source body row,
in **one transaction / one undo step** for the whole command:

* triangles come from the body's stored display cache (`BodyDisplay::mesh`) when
  it is structurally usable; when it is empty and the body has an exact B-rep,
  the **shared** `cad_kernel_adapter::tessellate_exchange_with` seam evaluates
  that B-rep (the carrier-injected `SolidTessellator` when present, the neutral
  mesher otherwise) with `shape_relative_tolerance` and the shared
  `TessellationBudget::default()` (200 000 faces / 600 000 vertices);
* vertices, triangle indices, per-vertex normals and the colour/UV/texture/PBR
  fields present on the source mesh are copied verbatim; no retriangulation,
  welding, smoothing or invented geometry;
* `face_sources` is **cleared**: the display tessellation stamps
  `brep:face:<shell>/<face>` keys that name faces of the B-rep this command
  deletes, so the standalone mesh carries no face-edit identity;
* the new row keeps the source's layer, space, draw_order and full object
  display state (`entity_display_state`: colour, linetype, lineweight,
  transparency, …), written through `update_entity_display_state` so undo/redo
  restore the state on both sides;
* the result is a mesh object, **never an exact B-Rep**: no `Body3d`, no
  `BrepData` and no exact-geometry claim is written;
* `convtomesh.applied` diagnostics report the source id, the vertex/triangle
  counts and the source (`stored display mesh` or `exact B-rep tessellation`).

`CONVTONURBS` and `CONVTOSOLID` remain named refusals (`convtonurbs.unsupported` /
`convtosolid.unsupported`); `CONVTOSURFACE` likewise. A mesh is never converted
back to an exact B-Rep and `.ymodel` minor is unchanged (the existing `cad:Mesh`
persistence already carries the row).

### Rule table

| situation | behaviour |
|---|---|
| no selection | `convtomesh.selection_empty` (zero write) |
| `reference.document != command.document` | `convtomesh.foreign_document` |
| block member (`instance` non-empty) or face/edge `sub_element` | `convtomesh.not_addressable` |
| selected entity missing | `convtomesh.missing` |
| entity not in `SpaceId::Model` (paper space / block space) | `convtomesh.not_model_space` |
| row that is neither `Body3d` nor `Mesh` | `convtomesh.not_body` |
| `BodyKind::Wire` | `convtomesh.wire_body` |
| usable display mesh (Solid/Sheet/Unknown) | converted from `BodyDisplay::mesh` |
| empty display mesh + exact B-rep, complete tessellation | converted from the exact B-rep |
| empty display mesh + exact B-rep, `Unsupported`/`Failed`/`Partial` or empty facets | `convtomesh.no_tessellation` (an incomplete mesh is never written) |
| empty display mesh + `BodyExact::Unavailable` | `convtomesh.no_tessellation` |
| display mesh with triangles but structurally unusable and no exact B-rep | `convtomesh.invalid_mesh` (defensive; validated storage should not produce it) |
| `Mesh` row | skipped with `convtomesh.already_mesh`; a mesh-only selection is a no-op success (no transaction, no revision bump, no undo) |
| more than 200 000 triangles or 600 000 vertices in total | `convtomesh.budget`, zero writes, no truncation |
| any selected convertible body fails | whole command refused before the transaction, zero writes |
| Viewer mode | `PermissionDenied` before the handler (Work-only) |
| block member / sub-element / paper / foreign / non-body among several refs | whole command refused, zero writes |

All refusals are `CadError::InvalidInput` with the stable `<code>: detail`
prefix except the Viewer authorization gate (`CadError::PermissionDenied`).
Repeated selection refs for one entity convert once. After a successful
conversion `reconcile_selection` drops the deleted source refs (the fresh ids
are never retargeted onto, per the project's selection convention).

### Bounded / synchronous

The conversion is synchronous and bounded by the explicit triangle/vertex
budget (the shared tessellation budget's face/vertex shape). There is no
progress channel; the command is not routed through a background worker (the
same deliberate exception the existing `THICKEN`/`XEDGES`/`SLICE` body commands
take, with the explicit budget as the bound).

## Command wiring

* `crates/cad-app/src/app_convtomesh.rs` (new, 656 lines): handler + local
  helpers (`mesh_problem`, `tessellate_exact`, `body_mesh`,
  `check_total_budget`) + unit tests for `mesh_problem`.
* `crates/cad-app/src/lib.rs`: `mod app_convtomesh;`.
* `crates/cad-app/src/command_id/extended.rs`: `ConvertToMesh` variant.
* `crates/cad-app/src/command_id/extended/selectors_all.rs`: `ALL` entry
  (442 entries with the ActionRecorder names).
* `crates/cad-app/src/command_id/extended/selectors/selector.rs`:
  `"CONVTOMESH"`.
* `crates/cad-app/src/command_id/extended/selectors/requires_work_mode.rs`:
  Work-only.
* `crates/cad-app/src/app_dispatch_late.rs`: dispatch arm.
* `crates/cad-app/src/command_id/extended/refusal_names.rs`: `Convtomesh`
  removed; counts 296 → 295.
* `crates/cad-ui-core/src/session/commands/refusal_table.rs`: row removed;
  counts 296 → 295.
* `crates/cad-ui-core/src/session/commands/command_table/io.rs`: `("CONVTOMESH",
  Extended(ConvertToMesh))` row added next to `THICKEN`.
* `crates/cad-ui-core/src/session/tests/tests_commands/extended_vocabulary.rs`:
  `ConvertToMesh` in the expected Work-only list.
* `crates/cad-ui-core/src/session/tests/tests_commands/xclip.rs`: refusal count
  assertion 296 → 295.
* `crates/cad-app/src/tests/extended_refusal_names.rs`: refusal count 295.

Frontend:

* `apps/desktop-ui/src/commands/catalog.ts`: real catalog row
  (`draw.kind.convtomesh`, group `modify`, icon `dot`) next to `THICKEN`;
  `catalog-refusals.ts` row removed (header count 181 → 180).
* `apps/desktop-ui/src/commands/gating-selection.ts`:
  `CONVTOMESH: { count: 1, reasonKey: 'draw.kind.convtomesh.hint' }`.
* `apps/desktop-ui/src/commands/gating-document-scoped-tail.ts`: removed (a
  drawing alone is not the whole requirement; the selection row answers the
  no-document case with `plot.no_document`).
* `crates/cad-ui-core/i18n/{en,zh-CN}.json`: only the **value** of
  `draw.kind.convtomesh.hint` changed (no key added; key count stays 11550).
  The wording avoids the shared unavailable sentence and the batch-10
  development-wording scan.
* `apps/desktop-ui/test/convtomesh-command.test.ts` (new): catalog/refusal
  membership, real hint values, selection gating, bare-line admission with a
  selection and refusal without a document, and `CONVTONURBS`/`CONVTOSOLID`
  staying refusal rows.
* Existing tests updated: `extended-wave17.test.ts` (BATCH 180 → 179),
  `ui-copy-clean-batch7.test.ts` (KEYS 171 → 170, hint removed),
  `view3d.test.ts` (CONVTOMESH removed from the expected document-scoped list).
  `helpers-host-names-b.ts` keeps the name (still in the host vocabulary).

Docs:

* `docs/autocad-2026-command-coverage.md`: `CONVTOMESH` rows (alphabetical and
  numbered 202) describe the bounded conversion; status stays 部分实现 (the
  counts 698/283 are unchanged because a named refusal and a bounded partial
  implementation are both counted as 部分实现).
* `docs/compatibility.md`: the Wave 17-24 `CONVTOMESH` row rewritten; the
  `CONVTONURBS`/`CONVTOSOLID` rows stay named refusals.
* `docs/command-conformance/catalog.json`: only the `CONVTOMESH` `projectNote`
  updated. (`scripts/build-command-conformance-catalog.py` currently exits 1
  with `cannot resolve chrome command constant ABOUT_COMMAND` on the base commit
  as well — pre-existing, not caused by this lane; `catalog-status.json` is a
  2026-12-11 runtime snapshot and was not regenerated.)

## Tests (added / updated)

`crates/cad-app/src/tests/drawing/convtomesh.rs` (new, 757 lines) — registered
in `crates/cad-app/src/tests/drawing/mod.rs`:

1. `convtomesh_replaces_an_exact_box_with_a_mesh_row_preserving_layer_and_display_state`
   — display-mesh path: 8 vertices / 12 triangles copied, normals/colours kept,
   `face_sources` cleared, source row replaced with a fresh id, layer
   `LayerId(3)`, `SpaceId::Model`, `draw_order` 7 and explicit
   colour/transparency preserved, one undo step restores the body and its
   display state, redo restores the mesh, and `SelectionProperties` reports
   vertices 8 / triangles 12 for the produced row.
2. `convtomesh_reports_the_applied_diagnostic_and_drops_the_replaced_selection_refs`
   — `convtomesh.applied` diagnostic object/counts/source wording and selection
   reconciliation.
3. `convtomesh_tessellates_an_exact_box_that_has_no_display_mesh` — shared
   neutral tessellator produces 24 vertices / 12 triangles on the unit box,
   all inside `[0, 1]^3`, `face_sources` cleared, diagnostic names the exact
   B-rep tessellation.
4. `convtomesh_converts_multiple_bodies_in_one_transaction_and_one_undo_step`
   — three bodies (one duplicate ref) → 3 mesh rows, revision +1, one undo
   restores all sources, one redo restores all meshes.
5. `convtomesh_is_a_no_op_for_mesh_only_selections_and_skips_meshes_in_a_mixed_selection`
   — pure mesh selection: `CommandOutcome::none()`, no revision, no undo,
   `convtomesh.already_mesh`, row unchanged; mixed selection: body converted,
   mesh untouched, both diagnostics.
6. `convtomesh_refuses_untessellatable_and_unavailable_bodies_with_zero_writes`
   — `BodyExact::Unavailable` with no display triangles and an exact
   `Unsupported` surface both refuse `convtomesh.no_tessellation` with no
   revision/undo/row change.
7. `convtomesh_refuses_a_wire_body_by_name` — `convtomesh.wire_body`, zero
   writes.
8. `convtomesh_budget_refusal_writes_nothing_and_never_truncates` — a valid
   200 001-triangle display mesh plus a second small body selected: whole
   command refused `convtomesh.budget` (message contains 200000 and "nothing
   was written"), revision/row count/undo unchanged, source mesh still has all
   200 001 triangles.
9. `convtomesh_refuses_bad_selection_forms_with_zero_writes` — empty
   selection, non-body, mixed body+non-body, foreign document, block-member
   instance path, sub-element, missing entity — all named refusals with zero
   writes.
10. `convtomesh_refuses_a_paper_space_body_with_zero_writes` —
    `convtomesh.not_model_space` for a body in `SpaceId::Paper`.
11. `convtomesh_is_work_only_and_viewer_refuses_it` — work-mode flag true,
    Viewer gets `PermissionDenied`, no revision/undo change.
12. `mesh_problem_accepts_a_clean_triangle_mesh` and
    `mesh_problem_reports_structural_problems` (inside `app_convtomesh.rs`) —
    unit tests for empty/no-triangle, non-finite vertex/normal, out-of-range
    index, degenerate triangle, colour/UV length mismatch.

Frontend: `apps/desktop-ui/test/convtomesh-command.test.ts` (new, 3 tests) and
the updated `extended-wave17.test.ts` / `ui-copy-clean-batch7.test.ts` /
`view3d.test.ts` above.

## Validation status

* **cargo test / cargo check / clippy / npm test / npm run build: NOT RUN** —
  this lane is forbidden from running cargo/npm. All Rust contract tests and
  frontend tests listed above are **NOT RUN**; do not read this document as a
  passing test record.
* `rustfmt --edition 2021 --config skip_children=true` was run on every changed
  `.rs` file (new module, test module, cli-tools test, and the edited
  selector/table/test files).
* Python static gates run in this worktree:
  `check-i18n.py` → OK, 11550 keys, 2 catalogs, placeholders/static references
  consistent; `check-file-size.py` → OK (9419 files, limit 1000; new module
  656, new test 757, drawing test list 939); `check-file-naming.py` → OK;
  `check-command-docs.py` → OK, 0 mismatches (913/5/2/323 selectors, 72
  aliases, 920 canonical selectors — unchanged after `ExtendedCommandId` +1 /
  `RefusalId` −1); `check-architecture.py` → OK (42 packages);
  `test-check-command-docs.py` → OK (7 tests); `test-command-conformance.py`
  → OK.
* No GUI/GPU/pixel/real-device/native-carrier run. Display/pick/export of the
  produced `AcDbSubDMesh` row relies on the existing mesh paths (the command
  only inserts a normal validated `SemanticGeometry::Mesh` row); the
  registry-level evidence here is the property projection test plus the
  existing mesh tests, not a new render/export fixture. STL/OBJ export of the
  converted mesh is **NOT RUN**.
* `crates/cad-cli-tools/tests/solid_command/solid_command_convtomesh.rs` (new,
  127 lines; module registered in `tests/solid_command.rs`):
  `convtomesh_converts_a_real_solidcore_box_into_a_mesh_row_and_undoes` — builds
  a box with the real `SolidCoreModeler` (`BOX`), runs `CONVTOMESH`, asserts the
  produced `AcDbSubDMesh` carries the exact display vertex/triangle counts of
  the kernel box (24/12 for the six planar quads), bbox `[0,2]x[0,3]x[0,4]`,
  no `face_sources`, source row replaced, `AcDb3dSolid` count 1 → 0, one
  revision bump, `convtomesh.applied` diagnostic, selection ref dropped, and
  one `UNDO` restores the exact solid and removes the mesh. This test is
  **NOT RUN** (cargo forbidden in this lane); real solidcore/kernel runtime
  remains **NOT VERIFIED** until the integrator runs it.

## Explicit boundaries / not implemented

* No exact B-Rep is created or preserved by `CONVTOMESH`; the output row is a
  mesh and any later exact-solid operation must not treat it as one.
* A `Partial` tessellation (missing faces / open edges / dropped shells) is
  refused by name rather than written as an incomplete mesh.
* `face_sources` (face-edit identity) is not carried from a body's display
  cache; the new mesh is not face-addressable through the old body's keys.
* Mesh materials/UV/texture/PBR are copied only when the source display mesh
  already carries them; nothing is synthesized for a body (body display caches
  normally have no UV/PBR).
* Only top-level model-space rows are addressable: block members, sub-elements,
  paper-space bodies and other-document refs are declined with zero writes.
* Selection of a mixed body/mesh set converts the bodies and skips the meshes
  with `convtomesh.already_mesh`; a mesh-only selection is a no-op success (no
  revision, no undo).
* `CONVTONURBS`, `CONVTOSOLID`, `CONVTOSURFACE` stay named refusals.
* Synchronous, no progress channel; budget 200 000 triangles / 600 000 vertices
  per command, refused (not truncated) when exceeded.
* `.ymodel` minor unchanged; `ARGUMENT_SELECTORS` unchanged; no new tool
  parameter.
