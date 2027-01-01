# Round 62 — 3DALIGN bounded 3D rigid alignment (lane align3d)

## Scope

`3DALIGN` graduated out of the Wave 11 named refusals
(`3dalign.unsupported: 3D alignment is not modeled; use the 2D ALIGN path`) to a
**real bounded, Work-only** alignment command. It reuses the 2D ALIGN capture and
transform pipeline; no new `ARGUMENT_SELECTORS` or frontend argument/tool count
was added, and `.ymodel` minor is unchanged.

## Input and transform rules

* **Selection / capture** — `3DALIGN` starts `draw.align3d`
  (`DrawToolKind::Align3D`, appended last in `DrawToolKind::ALL`, 81 → 82,
  `PointArity::Exact(6)`, pre-selection required). The six free points are
  captured in ALIGN's interleaved order: source1, dest1, source2, dest2, source3,
  dest3 (prompt copy reuses ALIGN's six `tool.prompt.align.*` keys; the new chip
  label is the single new key `tool.draw.align3d`).
* **Payload** — the host regroups the intent (`DrawIntent::Align3D { sources,
  dests }`) into `CommandPayload::Points` with exactly six points, three source
  points followed by three destination points (the same grouped shape the 2D
  ALIGN three-pair form uses). Selection comes from the session selection
  snapshot, exactly like ALIGN's `Points` forms.
* **Frames** — for each triple: `u1 = normalize(p2 − p1)`,
  `u3 = normalize((p2 − p1) × (p3 − p1))`, `u2 = u3 × u1` (right-handed);
  destination frame `V` likewise.
* **Rotation / translation** — `R = V·Uᵀ` (det = +1), `t = q1 − R·p1`; the map is
  `x ↦ R·x + t`. It maps source 1/2/3 onto destination 1/2/3 exactly for a
  congruent triple. It is a **rigid proper motion**: three point pairs never
  scale (AutoCAD offers the Scale prompt only for two pairs; same precedent as
  2D ALIGN) and there is no reflection.
* **Mirror-order pairs** — in full 3D, a "mirror-order" triangle pair is a valid
  proper 180° rotation about the shared first edge (the source is rotated, not
  reflected), so 3DALIGN accepts it; the 2D ALIGN `align.mirrored` refusal is
  specific to its planar (+Z) subset. `3dalign.mirrored` remains only as a
  defensive check for a left-handed (non-proper) frame, which the right-handed
  construction cannot produce.
* **Write** — in place (no copies) through the shared
  `Application::transform_selection` funnel: one transaction, one undo step,
  Redo returns the same transform; layer/space/draw_order/type key preserved.
  Kinds supported are exactly `transform_geometry`'s proper-similarity kinds
  (LINE/CIRCLE/ARC/ELLIPSE/SPLINE/POLYLINE/POINT/TEXT/MTEXT/INSERT/HATCH/Table/
  MLeader/Body3d/… — same surface as ROTATE3D). A selected untransformable kind
  (e.g. Opaque) refuses the **whole** command, never a partial write.
* **Identity** — point pairs equal to their destinations give
  `3dalign.unchanged`: no ChangeSet, no revision bump, no undo entry.

## Named refusals (all zero-write: no revision bump, no history, no geometry change)

| Code | Case |
| --- | --- |
| `3dalign.points` | payload is not exactly six typed points / not a `Points` payload |
| `3dalign.selection` | empty selection; foreign or missing entity reference |
| `3dalign.non_finite` | any coordinate is NaN/infinite |
| `3dalign.source_degenerate` | first two source points coincide or the source triple is collinear |
| `3dalign.dest_degenerate` | first two destination points coincide or the destination triple is collinear |
| `3dalign.non_congruent` | corresponding side lengths differ (three pairs never scale), including with `AlignScale` on |
| `3dalign.unsupported_geometry` | a selected geometry kind the shared transform funnel cannot transform exactly |
| `3dalign.mirrored` | defensive left-handed-frame check (unreachable via the right-handed construction) |
| Viewer mode | `CadError::PermissionDenied` (`ThreeDAlign` now `requires_work_mode`) |

## Rules inherited from ALIGN / the edit commands

* **Block-member refs** — like ALIGN, a block-member reference edits the block
  definition's member entity as a whole and emits the diagnostic
  `drawing.align3d.instance`; the INSERT placement row is untouched.
* **Paper-space refs** — like ALIGN/ROTATE3D, the shared funnel has no extra
  model-space-only filter: a selected paper-space row transforms in place and
  keeps its `SpaceId::Paper(layout)`.
* **Sub-element refs** — the shared `drawing.align3d.sub_element` diagnostic and
  whole-entity behaviour are inherited unchanged.

## NOT IMPLEMENTED (declared boundaries)

* The one-pair and two-pair `3DALIGN` forms (use the 2D ALIGN path).
* Scaling (three pairs are rigid) and reflection-copy semantics.
* Non-coplanar pick input from the bare interactive chrome: GUI clicks still
  resolve on the current drawing plane like every other capture; arbitrary 3D
  points arrive through the host/API `cad_tool_point` path and the `Points`
  payload (the command layer is fully 3D).
* Typed command-line coordinates for `3DALIGN` (`ARGUMENT_SELECTORS` untouched).

## Changed files

* `crates/cad-app/src/app_drawing/align3d.rs` (new; command handler, frame math,
  named refusals) + `app_drawing/mod.rs`, `app_drawing/align.rs` (doc pointer).
* `crates/cad-app/src/draw_tool/kind/{definition,point_arity,label,command}.rs`
  (`DrawToolKind::Align3D`, key `align3d`, label `3DALIGN`, arity 6, command
  mapping, ALL 81 → 82 appended last).
* `crates/cad-app/src/draw_tool/{intent,intent_points}.rs`,
  `host/{draw_intent_edit,draw_intent_map}.rs` (intent + host payload).
* `crates/cad-app/src/app_dispatch.rs` (removed from Wave 11 refusals),
  `app_dispatch_late.rs` (dispatch), `app_extended_w11_refusals.rs` (reason arm
  and docs 23 → 22), `command_id/extended.rs` (doc),
  `command_id/extended/selectors/requires_work_mode.rs` (Work-only).
* `crates/cad-app/src/render_scene/overlay/preview/preview_overlay.rs`
  (cursor/chain preview list).
* `crates/cad-ui-core/src/session/commands/routing.rs`
  (`ThreeDAlign` → `BeginDraw(Align3D)`).
* `crates/cad-ui-core/i18n/en.json`, `zh-CN.json` (new `tool.draw.align3d`;
  `draw.kind.3dalign.hint` updated).
* `apps/desktop-ui/src/cad/{tool-prompt-steps,tool-ready-prompts}.ts`
  (`draw.align3d` prompt entries reusing `tool.prompt.align.*`).
* Tests: `crates/cad-app/src/tests/drawing/align3d.rs` +
  `align3d/{fixture,rigid_3d_frame,refusals_leave_the_document_unchanged}.rs`,
  `host/tests/align/align3d.rs` (+ `host/tests/align.rs`),
  `crates/cad-app/src/draw_tool/tests.rs`, `tests/keys.rs`,
  `tests/drawing/hatch_pick.rs`, `tests/extended_w11.rs`,
  `crates/cad-ui-core/src/session/tests/tests_align.rs`,
  `apps/desktop-ui/test/{curve-edit-tools,extended-wave11}.test.ts`.
* Docs: `docs/autocad-2026-command-coverage.md` (3DALIGN row),
  `docs/compatibility.md` (3DALIGN row + section intro),
  `docs/command-conformance/specs/3dalign.json` (start-tool + workflow
  requirements replacing the refusal requirement).

## Tests added (names)

cad-app (`tests::drawing::align3d`):

* `align3d_three_pairs_transform_line_circle_arc_insert_and_body_in_place`
* `align3d_transform_is_orthonormal_with_determinant_one_and_maps_the_pairs`
* `align3d_maps_a_mirror_order_triangle_by_a_proper_3d_rotation`
* `align3d_identity_point_pairs_are_a_named_no_op`
* `align3d_three_pairs_never_scales_even_when_align_scale_is_true`
* `align3d_refuses_wrong_point_shapes_and_empty_selection_by_name`
* `align3d_refuses_non_finite_and_degenerate_triangles_without_write`
* `align3d_refuses_a_non_congruent_pair_without_write`
* `align3d_refuses_a_foreign_reference_without_write`
* `align3d_refuses_untransformable_geometry_and_writes_nothing`
* `viewer_mode_refuses_3dalign_without_writing`
* `align3d_block_member_edits_the_block_definition_with_the_align_diagnostic`
* `align3d_paper_space_row_transforms_in_place_like_align`

cad-app host (`host::tests::align`):

* `align3d_capture_takes_six_picks_and_builds_the_grouped_points_payload`
* `align3d_is_work_only_and_refused_in_viewer`

cad-ui-core (`session::tests::tests_align`):

* `three_d_align_selector_routes_to_the_align3d_draw_capture`

Updated existing assertions: `DrawToolKind::ALL.len()` 81 → 82 and the appended
tail offsets in `draw_tool/tests/keys.rs`; SLICE no longer last in
`tests/drawing/hatch_pick.rs` (now followed by 3DALIGN);
`tests/extended_w11.rs` REFUSALS 23 → 22 (ThreeDAlign removed).

## Evidence / NOT RUN

Ran in this worktree (Linux, 2027-01-01):

* `rustfmt --edition 2021 --config skip_children=true` on every touched `.rs`
  file: **OK**.
* `python3 scripts/check-file-size.py`: **OK** (9419 tracked code files ≤ 1000;
  new files are untracked at that run and are 35–346 lines each).
* `python3 scripts/check-file-naming.py`: **OK**.
* `python3 scripts/check-i18n.py`: **OK** (11551 keys, 2 catalogs, placeholders
  consistent, static references resolve).
* `python3 scripts/check-command-docs.py`: **OK (0 mismatches)**.
* `python3 scripts/check-architecture.py`: **OK (42 packages)**.
* JSON parse of `en.json`, `zh-CN.json`, `specs/3dalign.json`: **OK**.

NOT RUN (per lane policy):

* `cargo test` / `cargo check` / `cargo build` / `cargo clippy` / `cargo fmt
  --check`: **NOT RUN** — no compilation or runtime evidence for this change.
* `npm test` / `tsc` / frontend build: **NOT RUN** — the frontend prompt tests
  were edited but not executed.
* Command-conformance harness (browser/native): **NOT RUN**. Consequence:
  `docs/command-conformance/status.json` and `status.md` still hold the R61
  refusal run for `3dalign.unsupported` and are **stale** until the harness is
  re-run against the new spec (which now has `3dalign.command` start-tool and
  `3dalign.create` workflow requirements). The catalog builder was attempted and
  fails in this worktree on an unrelated missing constant (`ABOUT_COMMAND`), so
  `catalog.json` was not regenerated; its 3DALIGN `projectNote` was updated by
  hand to the new numbered coverage row (status remains `partial`). Re-run
  `python3 scripts/build-command-conformance-catalog.py` once the builder's
  `ABOUT_COMMAND` lookup is fixed.
* GUI / GPU / 真机 / Windows / macOS / Android / Web: **NOT VERIFIED**.

## Merge notes (counts / snapshots / i18n / refusals / assertions)

* `DrawToolKind::ALL` 81 → 82 (Align3D appended last; no pre-existing index
  moved). Sync points updated: `point_arity.rs` (`ALL` type + list, `key`,
  `from_key`), `label.rs` (`label`, `arity`, `requires_selection`), `command.rs`,
  `definition.rs`, `preview_overlay.rs` exhaustive match, `draw_tool/tests.rs`
  arity match, `keys.rs` length + tail offsets, `hatch_pick.rs` last-slice
  assertions.
* `DrawToolKind` no new `ToolParameter`; `AlignPairs`/`AlignScale` remain
  ALIGN-only. `ARGUMENT_SELECTORS`, command table and frontend tool-parameter
  tables untouched.
* Refusal-list counts: cad-app Wave 11 `REFUSALS` 23 → 22 and the Wave 11 module
  doc count; no `RefusalId::ALL` change (3DALIGN was never a `RefusalId`).
* Work mode: `ExtendedCommandId::ThreeDAlign.requires_work_mode()` is now true;
  Viewer mode answers `PermissionDenied` instead of `Unsupported`
  (`tests/extended_w11.rs` no longer asserts Viewer-legal for it).
* i18n: one new key `tool.draw.align3d` in both `crates/cad-ui-core/i18n`
  catalogs (`en.json`, `zh-CN.json`); `draw.kind.3dalign.hint` rewritten in both;
  no new prompt keys (ALIGN's `tool.prompt.align.*` are reused) — nothing else to
  sync.
* Frontend: `extended-wave11.test.ts` now exempts 3DALIGN from the
  "unavailable hint" assertion and checks the new 3D description;
  `curve-edit-tools.test.ts` pins `TOOL_STEP_PROMPTS['draw.align3d']` and the
  six step prompts. If the lead wants 3DALIGN in the concept instructor/help
  tables too, that was left untouched.
* Snapshots: conformance `status.json` / `status.md` are stale (see above);
  `catalog.json`'s 3DALIGN note was hand-synced and needs a real regeneration;
  no save-format snapshot / `.ymodel` minor change.
