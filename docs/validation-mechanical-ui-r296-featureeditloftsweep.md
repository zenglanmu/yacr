# Validation: mechanical UI round 296 — `FEATUREEDIT` Loft/Sweep modes (NOT RUN)

Round 296, lane `featureeditloftsweep`. Worktree/branch:
`solidworks/r296-featureeditloftsweep` (base main `35d0233d5`).
**All verification commands below are NOT RUN** by this lane per the
lane contract (no cargo test/build/check, npm test/build/tsc, screenshots).

## Scope

`FEATUREEDIT` gains two non-numeric edit modes on the applied feature history
while the historical `FEATUREEDIT <order> <distance>` scalar path, its refusal
texts and its zero-write behavior are kept verbatim:

- `FEATUREEDIT <order> LOFT CLOSED|OPEN` (case-insensitive) sets the loft base
  row's `loft_closed` boolean and replays the target chain (downstream cuts
  recomputed, one transaction/undo/revision). A legacy loft row missing
  `loft_closed` is completed and rebuilt by this command.
- `FEATUREEDIT <order> SWEEP TWIST <deg> LAW <0|1|2>` sets the sweep base row's
  `sweep_twist` / `sweep_twist_law` and replays the chain. Both `TWIST` and
  `LAW` are required (no guessing of a missing legacy law); the twist must be
  finite and within `±SWEEP_TWIST_MAX_DEGREES` (3600, the shared `SWEEP` rule),
  and the law is the shared `SWEEP` law number `0` linear / `1` per segment /
  `2` eased. A legacy sweep row missing either setting is completed and rebuilt.
- Only a row whose operation matches the mode and which is the target's base
  row is accepted; any other row/type is refused with `feature.edit_unsupported`
  and zero writes.
- The numeric path still refuses Loft and Sweep rows with the exact historical
  messages `feature.edit_unsupported: loft has no editable distance or angle`
  and `feature.edit_unsupported: sweep has no editable distance or angle`.

## Change list

| File | Lines | Change |
| --- | ---: | --- |
| `crates/cad-app/src/feature_edit.rs` | 70 | Module docs; `FeatureEditInput.mode: Option<FeatureEditMode>` (`None` keeps the scalar path); new public `FeatureEditMode::{Loft{closed}, Sweep{twist,law}}`. |
| `crates/cad-app/src/lib.rs` | 625 | Re-export `FeatureEditMode` beside `FeatureEditInput`. |
| `crates/cad-app/src/app_extrude/body_display_bounds.rs` | 358 | `ensure_edit_base` / `prepare_mode_edit`; `feature_edit` validates the mode before any drawing/kernel work, edits only the matching base row on a cloned history, reuses `rebuild_feature_chain`, commits the same one transaction/undo/publish path, updates the row field after commit. New `feature.edited` messages for the modes; old numeric message preserved byte-for-byte. |
| `crates/cad-app/src/feature_rebuild.rs` | 592 | Documentation only; the existing numeric-edit Loft/Sweep refusal branches remain for direct callers. |
| `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs` | 909 | `parse_featureedit_argument` handles the old two-token form plus LOFT and SWEEP forms; old parser refusals preserved. Keywords case-insensitive; invalid mode/keyword/twist/law return `feature.edit_invalid:*`. |
| `crates/cad-ui-core/src/session/tests/tests_commands/feature_history_arguments.rs` | 256 | New parser tests: accepted scalar/loft/sweep forms (case-insensitive, boundary twist ±3600, law 0/1/2), malformed/missing LAW/unknown law/non-finite/out-of-range order errors, old scalar refusal texts. |
| `apps/desktop-ui/src/commands/argument-bom-grammar.ts` | 677 | `isFeatureEditArgument` mirrors the parser: LOFT CLOSED/OPEN and SWEEP TWIST/LAW with shared ±3600 twist range and law 0..2. |
| `apps/desktop-ui/test/argument-bom.test.ts` | 576 | FEATUREEDIT accepted/refused cases for both new forms; admitted/refused command-line entries. |
| `crates/cad-app/src/tests/drawing/mod.rs` | 786 | Registers `feature_edit_loft_sweep`; module comments updated. |
| `crates/cad-app/src/tests/drawing/feature_edit_loft_sweep.rs` | 966 | New host contract tests (6 tests) with fake modeler. |
| `AGENTS.md` | — | Feature-history clause updated: Loft CLOSED/OPEN and Sweep TWIST/LAW modes, legacy-row completion, numeric refusal kept. |

Old `FeatureEditInput` struct literals were updated with `mode: None` (no
assertions or behaviors changed): `crates/cad-cli-tools/tests/solid_blind_cut_rebuild.rs`,
`solid_feature_edit_cut.rs`, `solid_feature_edit_shell.rs`, `solid_shell_opening.rs`,
`solid_extrude_cut_symmetric.rs`, `solid_revolve_rebuild.rs`,
`crates/cad-app/tests/extrude_cut_rebuild.rs`,
`crates/cad-app/src/tests/drawing/shell_opening_history.rs`,
`crates/cad-app/src/tests/drawing/extrude_profile/rebuild_chain.rs` (4),
`extrude_profile/midplane.rs` (2), `extrude_profile/feature_edit.rs` (3),
`revolve_base_rebuild.rs`, `feature_sweep_rebuild.rs`, `feature_loft_rebuild.rs` (2).
No existing test was relaxed.

## Diagnostics and errors

- Success keeps the diagnostic code `feature.edited`:
  - numeric: unchanged text
    `FEATUREEDIT: rebuilt <op> order <n> at <value> and re-ran downstream rows                      (one revision)`.
  - loft: `FEATUREEDIT: rebuilt loft order <n> as CLOSED|OPEN and re-ran downstream rows (one revision)`.
  - sweep: `FEATUREEDIT: rebuilt sweep order <n> with twist <deg> and law <0|1|2> and re-ran downstream rows (one revision)`.
- Parser refusals (`feature.edit_invalid:*`): malformed LOFT/SWEEP shape, missing
  TWIST/LAW, unknown loft mode, non-numeric twist, twist outside ±3600, law
  outside 0/1/2, non-u32 order. Old scalar texts unchanged.
- Host refusals: wrong row type or non-base row → `feature.edit_unsupported:*`
  (zero writes); non-finite/out-of-range twist → `sweep.twist_range:*`; unknown
  law → `sweep.twist_law:*`; missing order → `feature.edit_missing:*`.
  All validation runs before drawing lookup, kernel work and transaction.

## Test matrix (new host file `feature_edit_loft_sweep.rs`)

1. `loft_feature_edit_closes_and_reopens_and_replays_a_downstream_cut` — real
   `LOFT` (3 profiles, open) → add cut row → `LOFT CLOSED` success (row flag,
   one revision/undo, cut replay calls, geometry changes) → `LOFT OPEN` success
   (flag, cut replay, geometry equals original open B-rep) → Undo restores the
   closed geometry.
2. `loft_feature_edit_completes_a_legacy_row_and_survives_suppress_rollback` —
   legacy row with `loft_closed = None` edited to CLOSED; then suppress cut,
   unsuppress cut, `ROLLBACK 0`, `ROLLFORWARD`; row flag and closed geometry
   stay correct and the analytic loft base never calls the modeler.
3. `sweep_feature_edit_sets_twist_and_law_and_changes_the_geometry` — real
   multi-segment `SWEEP` (0/0) → edit 90/law 1 (fields, diagnostic, one
   revision/undo, cut replay, geometry differs) → 90/law 2 (geometry differs
   from law 1) → 90/law 1 (deterministic) → 0/0 (restores original geometry).
4. `sweep_feature_edit_completes_legacy_settings_and_survives_suppress_rollback`
   — both settings cleared then completed by 45/2; suppress/unsuppress cut,
   `ROLLBACK 0`, `ROLLFORWARD` keep the settings and geometry; a row missing
   only the law is completed by 30/0.
5. `feature_edit_modes_refuse_wrong_rows_and_invalid_sweep_values_without_writing`
   — numeric Loft/Sweep exact old texts; Sweep mode on Loft, Loft mode on Sweep,
   wrong operation rows, missing orders, NaN/±inf/±3600.1 twist, law 3; asserts
   revision, undo depth, history rows, geometry and modeler call log unchanged.
6. `edited_loft_and_sweep_rows_round_trip_through_the_history_table` — after an
   edit, `feature_history::to_json` emits `loft_closed` / `sweep_twist` /
   `sweep_twist_law`, `from_json` and `live_rows` retain them; legacy rows
   omitted the keys before the edit.

Parser/frontend test additions:
- `cad-ui-core`: 2 new tests in `feature_history_arguments.rs`.
- frontend: extended `FEATUREEDIT` selector rows in `argument-bom.test.ts`
  (scalar accepted/refused preserved; LOFT/SWEEP accepted; unknown mode,
  missing/unknown law, NaN/inf/out-of-range twist, malformed order shapes refused).

## Persistence

No new row keys, command id, schema, dependency, i18n key or `.ymodel` minor.
`loft_closed`, `sweep_twist`, `sweep_twist_law` already exist and are written
by `feature_history::to_json`; the edited session row values therefore save and
open through the existing table path. `.ymodel` minor remains 101; a legacy row
missing the keys is opened as before and only gains them after the new edit.

## Main-control verification commands (NOT RUN here)

```bash
cargo test -p cad-app --lib feature
cargo test -p cad-app --lib feature_edit
cargo test -p cad-ui-core --lib feature
cargo check -p cad-app --all-targets --locked
# 10-crate clippy (repo standard):
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
```

## Risks / notes

- `FeatureEditInput` is an exhaustive public struct without serde derives; the
  added `mode` field requires the `mode: None` update in every in-repo
  constructor (all updated here). Any out-of-tree literal would fail to compile
  rather than silently change meaning.
- The mode forms ignore `value`; the parser sets it to `0.0`.
- Law keywords are numeric `0|1|2` only (matching the historical row values);
  no `LINEAR|EQUAL|EASE` aliases are accepted.
- Like the existing numeric `FEATUREEDIT`, the new modes rebuild the full target
  chain and do not rewrite suppression/rollback markers. Suppression and rollback
  tests verify the subsequent commands replay the edited row correctly.
- Undo reverts the drawing geometry through the existing `DrawingUndoRecord`;
  session-side row fields are not part of that undo channel (pre-existing
  behavior, covered by asserting geometry only after Undo).
- Numeric guards remain `f64`-exact as the shared `SWEEP` validation
  (`sweep.twist_law` accepts exactly 0/1/2); parser `u8` parse enforces the same.

## 主控验证（2026-12-29）

- 主控验证：`cad-app --lib feature_edit_loft_sweep` 6 passed、`--lib feature_edit` 15、`--lib feature_loft` 9、`--lib feature_sweep` 12、`cad-ui-core --lib feature` 6、`cad-app --lib` 5693 / 3 ignored、`cad-ui-core --lib` 1664 / 1 ignored、10-crate clippy、fmt、`npm test` 6853 / 0 failed、`npm run build` OK、门禁（i18n 11127、file-size 7599、architecture 42、file-naming、command-docs 0 mismatches）全部通过；本轮无截图。
