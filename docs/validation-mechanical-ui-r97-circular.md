# Round 97 — Circular component pattern (`COMPONENTPATTERN CIRCULAR`)

Status: **NOT RUN** (source/test/docs only; all verification is performed by the lead).
Branch: `solidworks/r97-circular` (worktree `/home/zenglanmu/sources/rust/yacr-worktrees/r97-circular`).

## Syntax and semantics

`COMPONENTPATTERN CIRCULAR <count> <angle_deg> <cx> <cy> <cz>` is the first
circular slice of the official SolidWorks Circular Component Pattern, defined on
top of the round-95 `COMPONENTPATTERN LINEAR <count> <dx> <dy> <dz>`.

- Selection/validation/copy semantics are identical to `LINEAR`: copies the
  selected top-level model-space `INSERT` components of the command's document;
  an empty selection, a non-`INSERT`, a non-model-space entity, a sub-element
  reference or a block-instance member is refused by name; repeated refs are
  deduplicated; the sources are retained; every copy is a fresh id that inherits
  the source layer, space, block definition and attribute values and appends
  after the current model-space draw order; all copies commit in one transaction
  / one undo step; `Viewer` mode is refused by `PermissionDenied`.
- Rotation axis: world **Z** axis through the point `(cx, cy, cz)`.
- `count` = total instances including the retained source, integer `2..=64`.
- `angle_deg`: finite, non-zero, `|angle_deg| <= 360`.
- `cx`, `cy`, `cz`: finite.
- Equal spacing (SolidWorks):
  - `spacing = angle_deg / count` when `||angle_deg| - 360| <= 1e-9`;
  - `spacing = angle_deg / (count - 1)` otherwise.
- Copy `i` (`1..count`) is placed by
  `rotate = Transform3::rotation_axis(WorldAxis::Z, (i * spacing).to_radians(), center)`
  and `copy.transform = rotate.matrix_mul(&source.transform)` — the source
  placement happens first and the world-space rotation is applied afterwards
  (`R * source`; not the reverse). Example: source at `(10, 0, 0)`, center at
  the origin, `90°` → copy origin at `(0, 10, 0)`.
- Payload `ComponentPatternInput { count, mode: ComponentPatternMode }` where
  `ComponentPatternMode::{Linear { offset }, Circular { angle_deg, center }}`.
  The LINEAR path keeps the existing rule `source.transform * T(i * offset)`
  and its rejection codes/diagnostic text unchanged.
- Diagnostic: `componentpattern.applied`, message prefixed
  `COMPONENTPATTERN CIRCULAR:` (LINEAR stays `COMPONENTPATTERN LINEAR:`).

## Rejection codes

- `componentpattern.payload` — missing/incorrect `ComponentPatternInput`.
- `componentpattern.count` — count not in `2..=64`.
- `componentpattern.offset` — LINEAR offset non-finite or zero (unchanged).
- `componentpattern.angle` — circular angle non-finite, zero, or `|angle| > 360`
  (and a non-finite computed rotation step).
- `componentpattern.center` — circular center has a non-finite coordinate.
- `componentpattern.selection` — empty selection.
- `componentpattern.not_component` — foreign document, missing entity,
  sub-element/instance member, non-`INSERT` or non-model-space entity.
- `componentpattern.cap` — produced copies exceed `MAX_ARRAY_ENTITIES`.
- `componentpattern.transform` — composed placement is non-finite.
- Viewer mode: `CadError::PermissionDenied` (existing work-mode gate).

Session parser (`crates/cad-ui-core/src/session/assembly_arguments.rs`):
`componentpattern.argument` now names both forms, and the local refusals are
`componentpattern.count`, `componentpattern.offset`,
`componentpattern.angle`, `componentpattern.center`.

## Changed files

- `crates/cad-app/src/command_payload/payload_extra/component_pattern.rs` —
  `ComponentPatternMode` + `ComponentPatternInput { count, mode }`.
- `crates/cad-app/src/command_payload.rs` / `crates/cad-app/src/lib.rs` —
  re-export `ComponentPatternMode`.
- `crates/cad-app/src/app_assembly.rs` — mode-branched `component_pattern`
  handler with shared `component_pattern_sources` helper, mode validation,
  spacing rule and step transform helper.
- `crates/cad-app/src/tests/assembly.rs` — LINEAR `ComponentPatternInput`
  construction updated to the new shape; `assembly_app_with` fixture helper.
- `crates/cad-app/src/tests/assembly_circular.rs` (new) — circular placement,
  spacing (full/partial/negative), offset center, multi-source/duplicate
  refs/attributes, undo, argument/selection refusals, viewer refusal.
- `crates/cad-app/src/tests/mod.rs` — registers `mod assembly_circular;`.
- `crates/cad-ui-core/src/session/assembly_arguments.rs` — parser accepts
  LINEAR and CIRCULAR; helpers for count and the shared argument message.
- `crates/cad-ui-core/src/session/tests/tests_commands/assembly_arguments.rs` —
  new payload shape, circular success/refusal and session-line cases.
- `crates/cad-app/src/command_id/ids.rs`,
  `crates/cad-ui-core/src/session/commands/argument_table.rs`,
  `crates/cad-ui-core/src/session/commands/command_table/base.rs` — comments
  only.
- `apps/desktop-ui/src/commands/argument-commands.ts` — COMPONENTPATTERN
  parse accepts LINEAR and CIRCULAR (the parse already lived here, not in
  `argument-assembly-grammar.ts`; key order/count of `ARGUMENT_COMMANDS` is
  unchanged).
- `apps/desktop-ui/src/domains/mechanical/component-pattern.ts` — adds
  `componentPatternCircularCommand(count, angle, cx, cy, cz)`.
- `apps/desktop-ui/src/domains/mechanical/ComponentPatternPanel.tsx` — mode
  select (linear/circular), circular fields (count, angle, center X/Y/Z),
  local validation, one shared `cad_command` invoke, verbatim refusal.
- `crates/cad-ui-core/i18n/{en,zh-CN}.json` — paired keys
  `componentpattern.mode`, `componentpattern.mode.linear`,
  `componentpattern.mode.circular`, `componentpattern.hint.circular`,
  `componentpattern.invalid.circular`, `componentpattern.angle`,
  `componentpattern.center_x`, `componentpattern.center_y`,
  `componentpattern.center_z`.
- `apps/desktop-ui/test/mechanical-component-pattern.test.ts` — circular
  builder/refusals, panel mode wiring, grammar and i18n key assertions.

## Lead verification commands

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r97-circular
cargo fmt --all -- --check
cargo test -p cad-app --locked component_pattern_circular -- --test-threads=1
cargo test -p cad-app --locked component_pattern -- --test-threads=1
cargo test -p cad-ui-core --locked assembly_arguments -- --test-threads=1
cargo check -p cad-app --all-targets --locked
cargo check -p cad-ui-core --all-targets --locked
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
python3 scripts/check-command-docs.py
(cd apps/desktop-ui && npx tsc --noEmit && node --test test/mechanical-component-pattern.test.ts)
```

## Validation

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | **NOT RUN** |
| `cargo test -p cad-app --locked component_pattern_circular -- --test-threads=1` | **NOT RUN** |
| `cargo test -p cad-app --locked component_pattern -- --test-threads=1` | **NOT RUN** |
| `cargo test -p cad-ui-core --locked assembly_arguments -- --test-threads=1` | **NOT RUN** |
| `cargo check -p cad-app --all-targets --locked` | **NOT RUN** |
| `cargo check -p cad-ui-core --all-targets --locked` | **NOT RUN** |
| `python3 scripts/check-file-size.py` | **NOT RUN** |
| `python3 scripts/check-i18n.py` | **NOT RUN** |
| `python3 scripts/check-command-docs.py` | **NOT RUN** |
| `apps/desktop-ui` `tsc --noEmit` + node test | **NOT RUN** |

No compilation, test, clippy, i18n or UI verification was executed by this
lane; every row above remains **NOT RUN** until the lead runs it. The added and
edited Rust files were passed through `rustfmt --edition 2021` directly as an
edit step, but the `cargo fmt --all -- --check` gate itself was not run (the
lead must still run it; other touched code, including TS/TSX, was not
formatter-checked).
