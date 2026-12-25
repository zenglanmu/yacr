# Validation: mechanical UI round 95 — simple vertical `HOLE` feature (lane `hole`)

Branch: `solidworks/r95-hole` (worktree `/home/zenglanmu/sources/rust/yacr-worktrees/r95-hole`).

## Scope and honesty boundary

This lane adds the **first slice** of a real hole feature: one simple vertical
cylindrical cut into one selected exact `Body3d` solid, plus a mechanical tray
panel and ribbon entry. It is **not** a Hole Wizard. Deliberately not modelled
in this slice:

- no sketch point / centre-mark attachment, no face-normal selection, no
  non-vertical or inclined holes;
- no counterbore, countersink, tapped hole, clearance/fit or standard fastener
  size table;
- no multi-hole pattern, no hole callout, no feature-history row for the hole
  and no rebuild evaluator for it (the history row's single scalar cannot carry
  `x`/`y`/diameter).

The command is a geometric in-place edit. It replaces the target body row with
the subtractions result in one transaction / one undo step, and leaves every
other row (including sketches) untouched.

## Command semantics

Syntax:

```
HOLE <x> <y> <diameter> <depth|THROUGH>
```

- Selection: exactly one top-level exact `Body3d` solid (`SemanticGeometry::Body3d`,
  `BodyKind::Solid`, `BodyExact::Exact`, `AcDb3dSolid`, model space). No
  selection, a non-body, more than one distinct body, a block-instance ref, or a
  face/edge sub-element ref all refuse before the kernel or a transaction.
- Placement: the cutter circle is centred at world `(x, y)` on the selected
  body's top display-bounding plane `max.z` (`body_display_bounds`), with
  `normal = +Z`, `u_dir = +X`, `radius = diameter / 2`.
- Cut direction: world `-Z` (into the body).
- Blind hole: `depth` is a finite positive number and is the extrusion distance.
- Through hole: `THROUGH` (case-insensitive) cuts the body's display-bounding
  height plus the same margin `EXTRUDECUT` uses:
  `distance = |max.z - min.z| + max(|max.z - min.z| * 0.25, 1.0)`.
- Boolean: one kernel `ExtrudeProfile` (cutter) followed by one kernel
  `Boolean Subtract { left: target.brep, right: cutter }`.
- Result: a new `Body3d` stored into the **same** entity row (same id, layer,
  space, draw order and type key), one drawing revision, one undo entry. A
  `hole.applied` diagnostic reports the blind/through mode, diameter, centre,
  top z and cut distance.
- Carrier gates: no solid modeler refuses with the shared
  `unsupported-runtime: solid-modeler`; a running solid boolean refuses with
  `hole.kernel_busy: ...`; Viewer mode refuses with `PermissionDenied` through
  the existing `requires_work_mode` gate.

## Named refusals

| Code | Condition |
|---|---|
| `hole.invalid_payload` | missing/extra/malformed command arguments, or a non-`Hole` payload reaches the handler |
| `hole.coordinate` | `x` or `y` is not a finite number |
| `hole.diameter` | diameter is not finite or not `> 0` |
| `hole.depth` | blind depth is not finite, not `> 0`, or above the seam bound `1_000_000` |
| `hole.distance_invalid` | computed through-all distance leaves `(0, 1_000_000]` |
| `hole.target_empty` | target body has no display vertices |
| `hole.outside_body` | `(x, y)` is outside the body's XY display bounding box (inclusive bounds) |
| `hole.selection_required` | no selected row |
| `hole.not_a_solid` | selected row is not an exact solid body |
| `hole.selection_multiple` | more than one distinct body selected |
| `hole.not_addressable` | block-instance member or a face/edge sub-element ref |
| `hole.not_exact` | solid body has no exact B-rep |
| `hole.not_model_space` | body is in paper space |
| `hole.selection_changed` | ref names another document or a vanished entity |
| `hole.kernel_busy` | a solid boolean is running |
| `unsupported-runtime: solid-modeler` | no solid modeler injected |

The typed-argument layer in `cad-ui-core` mirrors the grammar and returns the
same `hole.invalid_payload` / `hole.coordinate` / `hole.diameter` / `hole.depth`
codes before dispatch. The UI (`hole.ts`) refuses non-finite/non-positive local
inputs before IPC and shows a host refusal string verbatim.

## Files changed

Rust (`cad-app`):

- `crates/cad-app/src/command_payload/payload_extra/hole.rs` — new `HoleInput { x, y, diameter, depth: Option<f64> }` (`None` = `THROUGH`).
- `crates/cad-app/src/command_payload/payload_extra.rs` — register/export the payload struct.
- `crates/cad-app/src/command_payload.rs` — new `CommandPayload::Hole(HoleInput)` variant.
- `crates/cad-app/src/lib.rs` — `mod app_hole`, root export of `HoleInput`.
- `crates/cad-app/src/command_id/extended.rs` — new `ExtendedCommandId::Hole`.
- `crates/cad-app/src/command_id/extended/selectors/selector.rs`, `selectors_all.rs`, `requires_work_mode.rs` — `HOLE` selector, table membership, Work-only flag.
- `crates/cad-app/src/app_chamfer_edge/solid_edit_target.rs` — `FaceEditWords.accepts_sub_elements`; `HOLE_WORDS` (refuses face sub-element refs); `hole_target`.
- `crates/cad-app/src/app_chamfer_edge.rs` — re-export `hole_target`, `HOLE_WORDS`.
- `crates/cad-app/src/app_hole.rs` — new command implementation.
- `crates/cad-app/src/app_dispatch_late.rs` — dispatch `ExtendedCommandId::Hole`.
- `crates/cad-app/src/tests/drawing/hole.rs` — new fake-modeler contract tests; `tests/drawing/mod.rs` registers them.

Rust (`cad-ui-core`):

- `crates/cad-ui-core/src/session/commands/command_table/io.rs` — `("HOLE", CommandId::Extended(ExtendedCommandId::Hole))`.
- `crates/cad-ui-core/src/session/commands/hole_grammar.rs` — new pure `parse_hole_argument` and `HOLE_SELECTOR`.
- `crates/cad-ui-core/src/session/commands.rs` — register/export the grammar.
- `crates/cad-ui-core/src/session/commands/argument_table.rs` — `HOLE` in `ARGUMENT_SELECTORS`.
- `crates/cad-ui-core/src/session/drawing_arguments/hole_argument.rs` — new typed dispatch; `drawing_arguments.rs` registers it.
- `crates/cad-ui-core/src/session/point_style/argument_command.rs` — route `HOLE` to the new adapter.
- `crates/cad-ui-core/src/session/tests/tests_commands/hole_arguments.rs` — new grammar/vocabulary tests; `tests_commands.rs` registers them.
- `crates/cad-ui-core/src/session/tests/tests_commands/extended_vocabulary.rs` — `Hole` added to the Work-only expectation list.
- `crates/cad-ui-core/src/session/commands/command_vocabulary` count test needs no explicit number update: adding an `ExtendedCommandId` variant grows `ExtendedCommandId::ALL` / `EXPECTED_LEN` by construction; the explicit `CommandId` count (`EXPECTED_COMMAND_COUNT = 360`) is unchanged.

UI (`apps/desktop-ui`):

- `src/domains/mechanical/hole.ts` — new `holeCommand` builder/validator.
- `src/domains/mechanical/HolePanel.tsx` — new tray panel (x, y, diameter, depth or THROUGH; local invalid gate; host refusal verbatim; one `cad_command` invoke).
- `src/domains/mechanical/tray.ts` — new `feature.hole` panel appended last.
- `src/domains/mechanical/ribbon.ts` — `mechanical.hole` row in the Features `mechanical.feature.cut` panel (`circle` icon, `SHELL_ACTIONS.hole`, `draw.kind.hole`/`draw.kind.hole.hint`).
- `src/domains/ui/slots.ts` — `TrayPanelKind` gains `'hole'`.
- `src/domains/ui/registry.ts` — tray kind whitelist gains `'hole'`.
- `src/domains/ui/tray-body.tsx` — `case 'hole': return <HolePanel />`.
- `src/ribbon/actions.ts` — `SHELL_ACTIONS.hole = 'hole'`.
- `src/chrome/panel-actions.ts` — `PANEL_ACTIONS.hole` focuses `feature.hole`.
- `src/commands/catalog.ts` — `HOLE` catalog row appended last.
- `src/commands/command-domains.ts` — `HOLE` in `MECHANICAL_COMMANDS`.
- `src/commands/argument-commands.ts` — `HOLE` typed-argument admission grammar appended last.
- `crates/cad-ui-core/i18n/{zh-CN,en}.json` — paired keys: `draw.kind.hole`, `draw.kind.hole.hint`, `mechanical.panel.hole`, `hole.hint`, `hole.x`, `hole.y`, `hole.diameter`, `hole.depth`, `hole.through`, `hole.invalid`, `hole.apply`.
- `test/mechanical-hole.test.ts` — new contract suite (builder/grammar, panel dispatch/refusal source contract, tray/ribbon/action/registry wiring, mechanical-domain admission, dual i18n keys and key-set equality, no new CSS/IPC/storage, line ceiling).
- `test/mechanical-help-center.test.ts`, `test/mechanical-help-simplified.test.ts`, `test/mechanical-simplified-commandmanager.test.ts` — Help Center row counts 156 → 157, explicit hints 33 → 34, visible hints 42 → 43, visible action list gains `action:hole`.
- `test/fixtures/mechanical-2024.json` — tray order appends `feature.hole`.
- `test/helpers-host-names-a.ts` — host vocabulary mirror gains `HOLE`.
- `test/zoom-argument.test.ts` — exact `ARGUMENT_COMMANDS` key list gains trailing `"HOLE"`.

No new CSS file was added; `HolePanel.tsx` reuses the existing `drawing-fields` classes and adds no `<style>` block. No new IPC channel, Tauri invocation or storage key was added; the panel uses the existing `cad_command` invoke exactly once.

## Evidence boundary

- Rust command tests use a **fake** `SolidModeler` that records the
  `ExtrudeProfile` and `Boolean Subtract` requests and returns a hand-built
  unit-box B-rep (with a changed shell id on the subtract so in-place
  replacement and undo are distinguishable). They pin the command layer, not a
  real solidkernel result.
- No real `solidcore`/kernel integration test was added or run for `HOLE`.
  Coplanarity of the cutter's top cap with the body's top face (`z = max.z`),
  hole boolean behaviour on curved/broken B-reps, display-only bounds versus
  exact top z, and performance are **NOT VERIFIED** against a real kernel.
- The UI tests are plain Node tests; no browser, DOM render, screenshot, GPU
  or pixel check was run. Panel behaviour is source-contract checked as in
  neighbouring panel suites.
- All validation in this lane is **NOT RUN** (see next section). No command
  below was executed in the `hole` lane.

## Suggested verification commands (run by the lead)

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r95-hole
cargo test -p cad-app hole --locked
cargo test -p cad-ui-core hole --locked
cargo test -p cad-ui-core command_vocabulary --locked
cargo test -p cad-ui-core extended_vocabulary --locked
cargo check -p cad-app --all-targets --locked
cargo check -p cad-ui-core --all-targets --locked
cargo clippy -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && node --test \
  test/mechanical-hole.test.ts \
  test/slot-panel.test.ts \
  test/zoom-argument.test.ts \
  test/mechanical-entrypoints.test.ts \
  test/mechanical-domain.test.ts \
  test/mechanical-help-center.test.ts \
  test/mechanical-help-simplified.test.ts \
  test/mechanical-simplified-commandmanager.test.ts \
  test/command-domains.test.ts)
(cd apps/desktop-ui && npm test)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
```

## Risk register for the integrator

1. **Not compiled in this lane.** The new Rust code was written against the
   current tree (main `99929150a`) without `cargo check`. Most likely
   resolution risks are the new `HOLE_SELECTOR` re-export path in
   `cad-ui-core` (`hole_grammar` → `commands`, mirroring `SLOT_SELECTOR`) and
   test-fixture visibility assumptions (`extrude_profile` helpers are
   `pub(crate)`, consumed by the sibling `drawing::hole` test module).
2. **Real kernel assumption.** The cutter starts exactly at `max.z` and
   extrudes along `-Z`. A real kernel may treat the coincident top cap
   differently from the fake modeler; a kernel test should confirm subtraction
   produces a valid body (and ideally a clean top/through boolean). If a kernel
   needs a pre-cut overshoot above the top, that is a deliberate semantics
   change (currently matching the round request's "at max.z" wording) and must
   be decided with the kernel result.
3. **No feature-history row.** `FEATUREEDIT`/rebuild of a chain containing a
   hole is not supported; because no row is recorded, the hole simply does not
   appear in applied history. Do not describe this slice as a full Hole Wizard
   or as rebuildable.
4. **Blind depth larger than the body height** is accepted by value checks; the
   cutter extends below the body and the boolean naturally cuts through. This
   is not clamped or refused; if the intended behaviour is a named refusal, it
   needs a separate decision.
5. **Through margin** is derived from display-mesh bounds exactly like
   `EXTRUDECUT`; very tall bodies can push the distance above the seam's
   `1_000_000` bound and refuse with `hole.distance_invalid`.
6. **UI Help Center counts** were updated for one new action row with an
   explicit hint (`action:hole`). If the lead adds a menu row or a second
   ribbon entry for the same action, deduplication keeps the first occurrence,
   but an additional new action token would require recounting.
7. **Grammar strictness:** like `SLOT`, the host decimal parser rejects
   exponent notation and the frontend mirrors that; this is intentional but
   worth noting if a user types `1e-2` as a depth.
8. **Tray kind name `hole`** is new in `TrayPanelKind`; it does not collide with
   the existing mechanical tree token `'hole'` (a separate string namespace for
   `FeatureOperation` tokens).
