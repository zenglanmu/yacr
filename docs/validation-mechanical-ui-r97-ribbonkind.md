# Validation: mechanical UI round 97 — document-context ordinary CommandManager and status-bar editing context (lane `ribbonkind`)

Branch: `solidworks/r97-ribbonkind` (worktree `/home/zenglanmu/sources/rust/yacr-worktrees/r97-ribbonkind`).

## Scope and honesty boundary

This lane makes the **ordinary** mechanical CommandManager tab strip follow the
same host-derived document context (`cad_status.documentKind`) the Simplified
Interface already uses, and makes the mechanical status-bar editing-context
word follow it too. No persisted document type, command, action, panel, tab
object, storage key or local state was added on the frontend.

The reference application's CommandManager "dynamically updates based on the
toolbar you want to access"; its tab strip is part of the document context. This
application has **no persisted part/assembly/drawing file kinds** — every
document is one authoritative `cad-db` database, and `documentKind` is derived
by the Rust session projection (round 96) from the active space and the
document's contents:

- paper layout active → `drawing`;
- otherwise model space with at least one `INSERT` → `assembly`;
- otherwise (including an empty model space) → `part`;
- no document, or an older host that omits the key → absent/`null`.

An absent or unknown token must therefore keep the legacy full set rather than
guessing `part`.

## Ordinary CommandManager tab sets per kind

`apps/desktop-ui/src/domains/mechanical/ribbon.ts`:

- Moved `export type MechanicalDocumentKind = 'part' | 'assembly' | 'drawing';`
  above the tab definitions (same exported type, now shared by the ordinary and
  simplified mappings).
- `MECHANICAL_RIBBON_TABS` is **unchanged**: the full seven tabs in workflow
  order (`mechanical.features`, `mechanical.sketch`, `mechanical.assembly`,
  `mechanical.drawing`, `mechanical.evaluate`, `mechanical.view`,
  `mechanical.options`). Registration (`register.ts`), Help Center collection
  (`mechanical-help.ts`) and the legacy-host fallback continue to walk all
  seven.
- New exported `MECHANICAL_RIBBON_TABS_BY_KIND`
  (`Readonly<Record<MechanicalDocumentKind, readonly RibbonTab[]>>`, frozen
  record, each list frozen) reusing the exact registered `FEATURES_TAB`,
  `SKETCH_TAB`, `ASSEMBLY_TAB`, `DRAWING_TAB`, `EVALUATE_TAB`, `VIEW_TAB` and
  `OPTIONS_TAB` objects (no copy, no new label/command/pending row):

  | documentKind | ordinary tabs (in order)                                                                 |
  |--------------|-------------------------------------------------------------------------------------------|
  | `part`       | `FEATURES_TAB`, `SKETCH_TAB`, `EVALUATE_TAB`, `VIEW_TAB`, `OPTIONS_TAB`                    |
  | `assembly`   | `ASSEMBLY_TAB`, `SKETCH_TAB`, `EVALUATE_TAB`, `VIEW_TAB`, `OPTIONS_TAB`                    |
  | `drawing`    | `DRAWING_TAB`, `SKETCH_TAB`, `EVALUATE_TAB`, `VIEW_TAB`, `OPTIONS_TAB`                     |

  Rationale: in the reference band the part context leads with Features, the
  assembly context leads with Assembly and the drawing context leads with
  Drawing; Sketch, Evaluate, View and Options stay shared. The first tab is not
  an accent (File lives on the menu bar), so the band's first-non-accent rule
  opens on Features / Assembly / Drawing respectively.

`apps/desktop-ui/src/domains/chrome.tsx`:

- Reads `shell.status?.documentKind` before the viewer/surface early returns.
  `simplifiedKind` keeps using `mechanicalDocumentKind` (unknown → `part`, the
  round-96 simplified fallback); the new `hostKind` / `ordinaryKind` reads
  accept only the three literal tokens (`'part' | 'assembly' | 'drawing'`), and
  any absent/unknown value yields `null`.
- `normalTabs = mechanical && ordinaryKind !== null ?
  MECHANICAL_RIBBON_TABS_BY_KIND[ordinaryKind] : registered` — non-mechanical
  profiles and legacy hosts keep the registered layout unchanged.
- `tabs = mechanical && simplified ?
  MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND[simplifiedKind] : normalTabs` —
  the Simplified Interface selection is unchanged from round 96.
- `bandKey`:
  - mechanical + simplified → `mechanical-simplified-${simplifiedKind}`
    (unchanged);
  - mechanical + ordinary + known kind → `mechanical-${ordinaryKind}-band`, so a
    kind switch remounts the band and its local `activeId` falls back to the
    first non-accent tab (Features / Assembly / Drawing);
  - mechanical + ordinary + missing/unknown kind, and every other domain →
    `mechanical-band` (unchanged).
- Hook order (`useShell`, `useRenderedDomain`, `useDomainUi`,
  `useSyncExternalStore`), the kind reads and the early returns are otherwise
  unchanged.

## Status-bar editing context

`apps/desktop-ui/src/domains/mechanical/status-facts.ts` adds the pure
`mechanicalEditingStatusKey(documentKind: unknown): string` mapping:

| `documentKind`                         | key                                 |
|----------------------------------------|-------------------------------------|
| `'assembly'`                           | `mechanical.status.editing_assembly` |
| `'drawing'`                            | `mechanical.status.editing_drawing`  |
| `'part'`, absent, `null`, unknown      | `mechanical.status.editing_part`    |

`apps/desktop-ui/src/components/StatusBar.tsx` computes
`mechanicalEditingKey = mechanical ? mechanicalEditingStatusKey(shell.status?.documentKind) : 'status.ready'`
and renders `t(mechanicalEditingKey)` in the existing `documentVisible` branch;
no new state, no new branches beyond this selection, and the non-mechanical
`status.ready` word is unchanged.

`crates/cad-ui-core/i18n/{zh-CN,en}.json` add the paired keys:

- `mechanical.status.editing_assembly`: zh “编辑装配体” / en “Editing Assembly”
- `mechanical.status.editing_drawing`: zh “编辑工程图” / en “Editing Drawing”

`mechanical.status.editing_part` remains “编辑零件” / “Editing Part”.

## Tests updated

- `apps/desktop-ui/test/mechanical-simplified-commandmanager.test.ts`:
  - new test for the ordinary per-kind sets: frozen record, exactly the three
    known keys, per-kind 5-tab order, distinct ids, first non-accent opens on the
    context tab, every tab is the **exact** registered object with the same
    panel references, context-inappropriate tabs absent, and the full
    `MECHANICAL_RIBBON_TABS` stays 7;
  - chrome source assertions now pin the two kind reads
    (`simplifiedKind` and `hostKind`/`ordinaryKind` from
    `shell.status?.documentKind`), the three-literal guard with `null` for
    absent/unknown, `MECHANICAL_RIBBON_TABS_BY_KIND[ordinaryKind]` selected only
    for mechanical + known kind with `registered` fallback, the unchanged
    simplified selection, and the kind-bearing `bandKey` for both modes.
- `apps/desktop-ui/test/domain-ribbon-placement.test.ts`: band-key source
  assertion updated to the new nested key expression (still pins below
  placement and the single band call site).
- `apps/desktop-ui/test/mechanical-status.test.ts`: new test for
  `mechanicalEditingStatusKey` (assembly/drawing, part/absent/null/unknown
  fallback), the exact zh/en strings of all three keys, catalog key parity,
  and the StatusBar source using the helper / `documentKind` instead of the
  hardcoded part word.
- `apps/desktop-ui/test/canvas-session.test.ts`: status-bar source assertion
  follows the new `mechanicalEditingKey` expression.

Unchanged by design and expected to still pass:

- `mechanical-entrypoints.test.ts`, `mechanical-domain.test.ts`,
  `mechanical-help-center.test.ts`, `mechanical-help-simplified.test.ts`:
  Help Center still traverses `MECHANICAL_RIBBON_TABS` (7) plus every
  `MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND` set; no row/command/label/pending
  count changed, so the Help counts stay 158 rows / 34 hints / 124 candidates /
  9 backed / 43 visible / 115 hidden.
- `mechanical-simplified-interface.test.ts`,
  `test/domain-ribbon-keys.test.ts`, `test/ribbon-tab-*`,
  `test/mechanical-commandmanager-*`: still read the same full and simplified
  sets; only the ordinary per-kind rendering in chrome is new.

## Evidence boundary

- **No validation was run in this lane**: no `cargo test`, `cargo build`,
  `cargo check`, `npm test`, `npm run build`, `npx tsc`, Node test, screenshot,
  browser or GPU run, and no validation script.
- The TS suites above are plain Node source/contract tests as in neighbouring
  mechanical UI rounds; runtime/react rendering was not exercised here.
- The Rust change is limited to the two JSON catalog files consumed via
  `include_str!`; the `documentKind` projection itself is round 96's work and
  was not modified.

## Suggested verification commands (run by the lead) — NOT RUN

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r97-ribbonkind
(cd apps/desktop-ui && node --test \
  test/mechanical-simplified-commandmanager.test.ts \
  test/mechanical-status.test.ts \
  test/domain-ribbon-placement.test.ts \
  test/canvas-session.test.ts \
  test/mechanical-domain.test.ts \
  test/mechanical-entrypoints.test.ts \
  test/mechanical-help-center.test.ts \
  test/mechanical-help-simplified.test.ts \
  test/mechanical-simplified-interface.test.ts)
(cd apps/desktop-ui && npm test)
cargo test -p cad-ui-core i18n --locked
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
cargo fmt --all -- --check
```

## Risk register for the integrator

1. **Chrome source regexes are exact-expression tests.** The round-96
   `bandKey`, `tabs`, import and kind-read assertions in
   `mechanical-simplified-commandmanager.test.ts` and
   `domain-ribbon-placement.test.ts` were rewritten to the new nested
   expressions; a later formatting change to `chrome.tsx` can break them. The
   behavior is pinned (unknown/missing kind → `registered`, simplified → part
   fallback, band key per known kind) rather than relaxed.
2. **`canvas-session.test.ts` and `mechanical-status.test.ts` substring
   assertions** depend on the exact `mechanicalEditingKey` expression in
   `StatusBar.tsx` and the helper import line; if the integrator reformats the
   import, update the substring — do not drop the mapping assertions.
3. **Catalog key ordering**: the two new keys were inserted next to
   `mechanical.status.editing_part` in both catalogs; `check-i18n.py` checks key
   parity, placeholders and duplicate/empty keys, not alphabetical order.
4. **File-size gate**: `ribbon.ts` 512, `chrome.tsx` 136, `StatusBar.tsx` 893,
   `status-facts.ts` 34, `mechanical-simplified-commandmanager.test.ts` 857,
   `mechanical-status.test.ts` 321 physical lines (all ≤1000 at authoring time).
5. **Ordinary kind switch remounts the mechanical band** by design, so the
   active ordinary tab resets to Features / Assembly / Drawing when the derived
   document kind changes; this matches the requested UX and is the same pattern
   as the Simplified Interface switch.
6. **Legacy host compatibility**: an old host omitting `documentKind` still
   gets all seven ordinary tabs and the Editing Part status word; only an
   explicit known token narrows the band or changes the status word.
