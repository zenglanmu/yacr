# Round 63 — XLINE/RAY construct-line semantics: validation

Lane: `xline-ray-io`. Base: `main ed4ba29e4` (worktree branch
`r63/xline-ray-io`).

## What changed

- **Domain**: `cad_domain::ConstructLine { base, direction, ray }` — the retained
  true semantics of an `XLINE`/`RAY`. `direction` is always normalized to a unit
  vector; `base` is the source base point (the start point of a `RAY`); `ray`
  distinguishes `AcDbRay` from `AcDbXline`. A non-finite base/direction or a
  direction shorter than `1e-12` is refused; `transformed()` applies a
  `Transform3` (base via the full affine map, direction via the linear part,
  re-normalized) and refuses a collapsing direction.
- **Database**: `DrawingDatabase::entity_construct_lines` side table keyed by
  `EntityId`, written only through `DrawingDatabaseBuilder::set_entity_construct_line`
  (refuses an unknown entity, a non-construct `type_key`, and a `ray` flag that
  disagrees with the `type_key`). Read accessor:
  `DrawingDatabase::entity_construct_line`. The entity row's geometry is still
  the finite clipped `SemanticGeometry::Line` — display/pick/snap/measure/TRIM
  are unchanged.
- **Persistence**: the optional `construct` key on the `cad:Element` payload
  (`{base, direction, ray}`, points via the shared `{"x","y","z"}` codec), omitted
  when absent so ordinary element rows and earlier archives keep their shape.
  `.ymodel` `FORMAT_MINOR` is now **132**; the writer stamps 132 only for a
  document carrying a construct record, and the read gate refuses a lower-minor
  archive carrying one with `unsupported_minor` naming the `construct` key.
- **Create command**: `XLINE`/`RAY` store the original `base` and the unit
  direction `through − base` (plus the session `ELEV` on the base, matching the
  elevated display row) in the same transaction / undo step as the entity. The
  `drawing.xline` / `drawing.ray` diagnostic now reports that the base and
  direction are stored, that display/pick/measure still use the finite clipped
  segment, and that export writes a real `XLINE`/`RAY`.
- **Transform / copy / undo / delete**: `DrawingTransaction::transform_entity`
  updates the retained record with the same affine transform
  (MOVE/ROTATE/SCALE/MIRROR3D/ALIGN/3D transforms all go through it); COPY,
  MOVE's array copies and MIRROR copies carry a transformed record to the new
  ids; erase deletes the record with the row. Undo/redo patches carry the record
  in their captured `EntityDisplayState` (the `publish_candidate` helper fills
  both sides when either side holds a record); a display-only update (colour etc.)
  does not clear an existing record.
- **Import** (`cad-connector-acadrust`): source `EntityType::XLine`/`Ray`
  still produce the finite clipped display `Line` with the same clip box, and now
  also record the source `base_point`/`direction` as a construct record (when
  finite and non-degenerate). The `import.construct_line` completeness reasons
  now say the *display* is a finite segment while base/direction are retained;
  the class capability remains `Partial` because the display is still clipped.
  `AcDbXline`/`AcDbRay` type keys are unchanged.
- **Export**: a stored `AcDbXline`/`AcDbRay` with a construct record writes a real
  acadrust `EntityType::XLine`/`Ray` (base/direction from the record, transformed
  by the accumulated INSERT placement for block members) in DXF and DWG, reported
  `Exact`. An entity with a construct type key but **no record** (old archive or
  a copy path that does not carry it) writes the finite `LINE` and reports the
  stable `export.xline_not_written` / `export.ray_not_written` conversion. An
  ordinary `AcDbLine` is unchanged.
- **Docs**: `docs/autocad-2026-command-coverage.md` (`XLINE`/`RAY` rows),
  `docs/compatibility.md` (`RAY / XLINE` row), command/payload docs.

## Boundary (declared, not a defect)

- True infinite-line geometry is still **not** stored or rendered. The display,
  pick, snap, measure and TRIM paths keep using the finite segment clipped to the
  model bounds at creation/import time; zooming out does not extend it.
- **Export precedence**: when a construct record is present it is authoritative for
  the exported `XLINE`/`RAY` (base/direction come from the record, not from the
  finite display endpoints). The generic affine transform hook
  (`DrawingTransaction::transform_entity`), COPY/MOVE-array/MIRROR keep the record
  in sync, but edits that rewrite only the finite `Line` without going through
  that hook (TRIM/EXTEND/grips on the clipped segment) do not recompute the
  record, so the exported construct line follows the stored record. The export
  test `a_construct_record_writes_a_real_xline_and_ray_in_dxf_and_dwg` pins this
  precedence (its display segment differs from the record).
- Not all copy-like paths carry the construct record: clipboard copy/paste,
  `ARRAYPATH`, site split, assembly pattern, paste-block and similar ad-hoc
  inserts create a new row with the same `type_key` but no record. Export of such
  a row writes a finite `LINE` and diagnoses
  `export.xline_not_written`/`export.ray_not_written` (never silent).
- DWG export remains experimental; round-trip evidence below is the upstream
  `acadrust::DwgReader` reading back our own output, **not** AutoCAD/ODA
  compatibility.
- No GUI/GPU/pixel evidence; no real-device evidence.

## Tests added / updated (names)

- `cad-domain`: `construct_line::tests::*` — normalization, non-finite/degenerate
  refusal, translation/rotation/mirror transform, singular transform refusal.
- `cad-db`: `drawing/construct_line.rs` —
  `a_construct_record_round_trips_through_the_snapshot_payload`,
  `an_ordinary_document_has_no_construct_tier`,
  `the_builder_refuses_a_record_whose_ray_flag_does_not_match_the_type_key`,
  `a_corrupt_construct_payload_is_refused_strictly`,
  `transform_entity_moves_the_base_and_turns_the_direction_with_the_geometry`,
  `a_display_only_update_keeps_the_record_and_delete_restore_round_trips_it`.
  Element-row descriptor test (`the_encoded_row_matches_the_descriptor`) updated
  for the `construct` field kind/absence.
- `cad-store-zip`: `tests/construct_line_minor.rs` — 132 stamping, ordinary doc
  lower tier, round-trip payload, minor-131 refusal naming `construct`/`132`,
  minor-131 archive without the key still opens. The 30 existing
  `assert_eq!(FORMAT_MINOR, 131)` pins were updated to 132.
- `cad-app`: `tests/drawing/construction_line.rs` — new tests
  `creation_keeps_the_original_base_and_unit_direction_for_both_construct_classes`,
  `the_construct_record_survives_a_snapshot_reopen`,
  `undo_and_redo_keep_the_construct_record_exact`,
  `copy_rotate_and_erase_sync_the_construct_record`; the existing diagnostic
  assertions now check `XLINE` instead of `LINE`.
- `cad-connector-acadrust`: `tests/dxf.rs`
  `construct_lines_import_as_partial_capabilities_not_verified` extended to assert
  the retained record; export tests
  `a_construct_line_without_a_construct_record_stays_a_line_and_names_the_loss`
  (renamed/reworded from `a_construct_line_class_name_export_records_a_named_approximation_and_stays_a_line`)
  and `a_construct_record_writes_a_real_xline_and_ray_in_dxf_and_dwg`, plus
  `an_imported_construct_line_round_trips_as_xline_and_ray` (DXF XLINE/RAY import
  → construct record → export to DXF and DWG → read back base/direction/kind).

## Verification

Allowed verification for this lane per the task: read/glob/grep, `python3` static
gates, and `rustfmt --edition 2021 --config skip_children=true` on changed `.rs`.
**cargo test / cargo check / cargo clippy / npm were NOT RUN** (prohibited for
this lane). Therefore:

- `python3 scripts/check-file-size.py` — PASS (9452 files, limit 1000 lines).
- `python3 scripts/check-architecture.py` — PASS (42 packages, acyclic).
- `rustfmt` parsed and formatted every changed `.rs` (syntax valid).
- **Compilation of the changes: NOT RUN.** Test results: **NOT RUN**.

On the main control merge, run at least:
`cargo test -p cad-domain construct_line --locked`,
`cargo test -p cad-db construct_line --locked`,
`cargo test -p cad-store-zip construct_line_minor --locked`,
`cargo test -p cad-app construction_line --locked`,
`cargo test -p cad-connector-acadrust construct_line --locked`, plus the export
DXF/DWG test names above, then `cargo check --workspace --all-targets --locked`
and the full gate suite.
