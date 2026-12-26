# Round 124 — assembly mate list Flip index follows the host row `id`

Lane: `matesindexfix` (worktree `r124-matesindexfix`, branch
`solidworks/r124-matesindexfix`, base `a92878c6a`, which includes round 123).

This document is an honest **NOT RUN** record. Only source, tests and this
document were edited in this lane; every verification command below is for the
main controller to run. No `cargo test`/`cargo build`/`cargo check`/`npm test`/
`npm run build`/`npx tsc`/screenshot command was executed here. No Rust, i18n,
command catalog or snapshot test was changed.

## Problem

`MateList.tsx` rendered the `kind: "mate"` rows of `cad_mechanical_tree` and its
per-row Flip button sent `MATEFLIP ${idx + 1}`, where `idx` is the row's
position in the front-end mate list. The host `MATEFLIP <n>` takes a **1-based
session mate index**. The list position only equals the session index when the
projected page is complete and unfiltered; a bounded/truncated page or any row
drop would shift the list position and send the command to the wrong mate.

## Evidence for the row `id` semantics

- `crates/cad-host/src/mechanical.rs` projects the mate rows with

  ```rust
  for (index, mate) in mates.iter().enumerate() {
      rows.push(MechanicalTreeRow {
          kind: "mate",
          id: index as u64,
          token: mate.kind.token().to_string(),
          status: "ready",
          order: None,
          inputs: mate.components.len(),
          parameters: 0,
          value: None,
          members: mate.components.iter().map(|id| id.0 as u64).collect(),
      });
  }
  ```

  (`crates/cad-host/src/mechanical.rs` lines 208–219; `mates` is
  `&controller.session.assembly_mates` at line 135). So a mate row's `id` is
  exactly the **0-based index into `session.assembly_mates`** — the same
  0-based session index `MATEFLIP <n>` addresses after adding 1.
- `crates/cad-host/src/mechanical.rs` line 46 defines
  `MECHANICAL_TREE_MAX_ROWS = 1024` and the mate rows carry the index `id`
  independently of their position on the page; the projection also reports
  `total`/`truncated` (line 432) so a short page is explicit.
- `crates/cad-host/src/tests/mechanical/body_entity.rs` (test around line 300)
  installs three session mates (`Coincident`, `Distance`, `Parallel`) and
  asserts they project as three ordered `mate` rows after the two components;
  this is the fixture evidence for session-order projection.
- `apps/desktop-ui/src/domains/mechanical/tree.ts` types
  `MechanicalRow.id` as `number` (`export interface MechanicalRow`, line 30) and
  `parseMechanicalTreeAnswer` only keeps rows whose `id` is a non-negative safe
  integer number. The tree wire therefore delivers a numeric session index
  today; the helper's string branch is defensive tolerance, not a claim that the
  host sends strings.
- `docs/validation-mechanical-ui-r121-mateflippanel.md` §3 already recorded the
  same host projection fact (`for (index, mate) in mates.iter().enumerate()` →
  `id: index as u64`, a 0-based session mate index) and the boundary that a
  truncated `MECHANICAL_TREE_MAX_ROWS` page makes the list position differ
  from the absolute session index. Round 121 chose `idx + 1`; this round moves
  the panel to the host row `id` with a position fallback.

## Change

### `apps/desktop-ui/src/domains/assembly/mate-index.ts` (new pure helper)

`mateSessionIndex(row: { id?: unknown }, position: number): number`:

1. If `row.id` is a `number` that is a non-negative safe integer and
   `id + 1` is still a safe integer (`id < Number.MAX_SAFE_INTEGER`) →
   return `id + 1` (the 1-based session index).
2. If `row.id` is an all-digit string (`/^[0-9]+$/`) that parses to the same
   non-negative safe integer range → return `parsed + 1`. This is tolerant
   parsing only; the current tree wire sends a number (see above).
3. Otherwise (missing, `undefined`, `null`, negative, fractional, `NaN`,
   `Infinity`, `MAX_SAFE_INTEGER` whose `+1` would be unsafe, booleans,
   objects/arrays, empty/whitespace/signed/fractional/non-numeric strings) →
   return `position + 1` (the 0-based list position fallback).

The helper does not know or enforce the mate table length, kind or references;
`MATEFLIP <n>` is still validated and refused by the host
(`mateflip.unknown_mate`, `mateflip.no_mate`, etc.).

### `apps/desktop-ui/src/domains/assembly/MateList.tsx`

- Imports `mateSessionIndex` from `./mate-index.ts`.
- Inside the row map (`mates.map((row, idx) => {`), resolves
  `const index = mateSessionIndex(row, idx);` and returns the same `<li>` row.
- Flip button: `aria-label={t('assembly.mates.flip_row', { index })}` and
  `onClick={() => void apply(`MATEFLIP ${index}`)}` both use the same resolved
  index. No other row behavior changes (select calls `select(row)`, delete
  calls `remove(row)`, key stays `` `mate:${row.id}` ``).
- `remove`/`DELMATE` is unchanged: it selects `row.members` entities and sends
  the selection-based `DELMATE`, so it does not use a session index and has no
  list-position bug to fix here.
- Header comment now records the `id` semantics and the position fallback.

No new command name, no command syntax change, no i18n change, no Rust change,
no other panel or snapshot change.

### Tests

`apps/desktop-ui/test/assembly-mates-flip.test.ts`:

- Imports the pure helper and adds a helper test:
  - `{id: 0}` position 0 → 1;
  - `{id: 5}` position 0 → 6 (a filtered/truncated position cannot shift it);
  - `{id: 4}` position 2 → 5 (id wins over position);
  - `{id: '7'}` position 0 → 8, `{id: '0'}` position 3 → 1;
  - `{id: undefined}` position 2 → 3, `{}` position 0 → 1;
  - fallbacks `-1`, `1.5`, `null`, `{}`, `[]`, `true`, `NaN`, `Infinity`,
    `Number.MAX_SAFE_INTEGER`, `'-1'`, `'1.5'`, `' 7 '`, `''`, `'abc'`
    at position 2 → 3.
- Source assertions updated from the old list-position exact strings
  (`mates.map((row, idx) => (`, `{ index: idx + 1 }`, `MATEFLIP ${idx + 1}`) to
  the new contract: helper import, `const index = mateSessionIndex(row, idx);`
  inside the map, `MATEFLIP ${index}`, `{ index }` aria, no remaining
  `idx + 1`, and delete still using `remove(row)`.
- Existing funnel/IPC assertions, CJK-free check, i18n catalog assertions and
  style assertions remain. `assembly-mates-panel.test.ts` had no list-index
  assertion and is left unchanged.

## Verification (main controller; all NOT RUN here)

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r124-matesindexfix
(cd apps/desktop-ui && node --test test/assembly-mates-flip.test.ts)
(cd apps/desktop-ui && node --test test/assembly-mates-panel.test.ts test/assembly-mates-flip.test.ts)
(cd apps/desktop-ui && npm test)
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-i18n.py
```

No Rust crate was touched, so no `cargo` gate is required for this lane;
the full gate remains the controller's call.

## Risk notes

- The fix assumes the host mate row `id` keeps its session-index semantics
  (`mechanical.rs` mate loop). If a future projection changes `id` to an entity
  id, the helper would resolve that id; the shared contract and this validation
  doc are the place to revisit it.
- The tree parser currently drops rows with non-numeric ids; the helper's
  all-digit string branch is never exercised by the live wire (covered only by
  the unit test) and is a tolerance guard.
- A row with no usable id falls back to list position + 1, which is correct
  only when the page is complete; the host still range-checks `MATEFLIP <n>`
  and refuses unknown indices.
- `DELMATE` deletion remains selection-based (`remove(row)` selects
  `row.members` first), so this change does not alter delete semantics.
