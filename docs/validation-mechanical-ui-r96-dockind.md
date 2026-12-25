# Validation: mechanical UI round 96 — document context and Simplified CommandManager per document kind (lane `dockind`)

Branch: `solidworks/r96-dockind` (worktree `/home/zenglanmu/sources/rust/yacr-worktrees/r96-dockind`).

## Scope and honesty boundary

This lane adds an **honest derived mechanical document context** to
`cad_status`, and lets the mechanical Simplified Interface pick its
CommandManager tab set from that context:

- **No persisted document type.** This application has no separate part /
  assembly / drawing file kinds: every document is one authoritative
  `cad-db` drawing database. `documentKind` is therefore a projection of the
  current document state, not a stored field, a file-extension guess or a
  chrome-side mirror.
- **Derivation rules** (`snapshot/document_kind.rs`, pure function
  `project(drawing, active_space)`):
  1. no authoritative document (`drawing` is `None`) → `None` (the wire key is
     omitted);
  2. the active space is not model space (a paper layout is active) →
     `Some("drawing")` — this wins even when model space holds INSERT
     components;
  3. otherwise the model space holds at least one
     `SemanticGeometry::Insert { .. }` (an assembly component in this build is
     an ordinary block reference) → `Some("assembly")`;
  4. otherwise (including an empty model space) → `Some("part")`.
- **Boundary of "drawing".** `drawing` means a paper layout is the active
  space; a model-space document whose presentation is a part is `part`, and a
  model-space document holding block references is `assembly`. It is not a
  claim that an imported `.dwg` is a "drawing file".
- **Boundary of "assembly".** Presence of any model-space `INSERT` switches
  the context to `assembly`; component structure is not inspected beyond
  that, and nested block definitions inside block space do not count.

## Rust (`cad-ui-core`)

- `src/session/status/cad_status.rs`: `CadStatus` gains
  `#[serde(skip_serializing_if = "Option::is_none")] pub document_kind:
  Option<String>` (camelCase wire key `documentKind`). Additive: older hosts
  omit it, and absent/null keys are not serialized.
- `src/session/status/assemble_status.rs`: `assemble_status` gains a
  `document_kind: Option<String>` parameter and writes it into the status.
- `src/session/snapshot.rs`: adds `mod document_kind` and computes the context
  once from `projected.drawing` + `projected.active_space` **before** the
  drawing handle is moved into the other projections; passes it into
  `assemble_status`.
- `src/session/snapshot/document_kind.rs`: pure derivation function with the
  rules above.
- `src/session/status_unsupported.rs`: the probe/unsupported status carries
  `document_kind: None`.
- `src/shell/tests.rs`: the hand-built `sample_status` literal gains
  `document_kind: Some("part")`; the other hand-built `assemble_status` call
  sites pass the carried value/`None` explicitly:
  - `session/tests/tests_commands/status_projection/advertised_capabilities.rs`
    (blank status passes `None`; the document status passes
    `Some("assembly")` and asserts it is carried verbatim);
  - `.../document_capabilities_follow_the_host_flags_and.rs` (passes `None`).
- New test module
  `src/session/tests/tests_commands/status_projection/document_kind_projection.rs`
  (registered in `status_projection.rs`):
  - start page/no document → `document_kind == None` and JSON omits
    `documentKind`;
  - empty model space and the demo's model-space LINE → `part`;
  - model space with an `INSERT` → `assembly`;
  - the same fixture with a paper layout active → `drawing` (before switching
    it reports `assembly`, after `LAYOUT SET Sheet One` it reports `drawing`);
  - serialization uses the camelCase `documentKind` key when present.

## Frontend state shape

- `apps/desktop-ui/src/cad/cad-status-shape.ts`: `CadStatus` gains
  `readonly documentKind?: 'part' | 'assembly' | 'drawing' | null;`.
- `apps/desktop-ui/src/cad/cad-status-parse.ts`: optional tolerant validation
  — absent/`null` tolerated; a present value must be a string
  (`CAD_STATUS_INVALID` for non-strings); an unknown string is tolerated and
  ignored by the UI, never turned into a guessed context.
- `apps/desktop-ui/test/cad.test.ts`: covers absent, known, unknown and
  non-string `documentKind` values.

## Simplified CommandManager per document kind

- `apps/desktop-ui/src/domains/mechanical/ribbon.ts`:
  - New panel `mechanical.basic_assembly_tools.panel` (titleKey
    `mechanical.tab.basic_assembly_tools`) with six real large rows taken from
    the Assembly tab (same command/action, label key and glyph as the normal
    rows; simplified-local ids `mechanical.basic.*`; no pending rows):
    `INSERTCOMPONENT`, `MATE COINCIDENT`, `MATE PARALLEL`,
    `SHELL_ACTIONS.assemblyMates`, `SHELL_ACTIONS.componentPattern`,
    `SHELL_ACTIONS.replaceComponent`.
  - New panel `mechanical.basic_drawing_tools.panel` (titleKey
    `mechanical.tab.basic_drawing_tools`) with six real large rows from the
    Drawing tab: `MAKEDRAWING`, `DRAWVIEW FRONT`, `DRAWBOM`, `DRAWSMARTDIM`,
    `SHELL_ACTIONS.viewPalette`, `SHELL_ACTIONS.drawingTables`.
  - New tab objects `mechanical.basic_assembly_tools` and
    `mechanical.basic_drawing_tools` (no accent, first in their sets).
  - `export type MechanicalDocumentKind = 'part' | 'assembly' | 'drawing';`
  - `MECHANICAL_SIMPLIFIED_RIBBON_TABS` is kept as the `part` set (the old
    four tabs, backward compatible).
  - `MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND`:
    - `part`: Basic Modeling Tools, Features, Sketch, Evaluate;
    - `assembly`: Basic Assembly Tools, Assembly, Sketch, Evaluate;
    - `drawing`: Basic Drawing Tools, Drawing, Sketch, Evaluate.
    The non-Basic tabs are the exact registered full tab objects.
  - `mechanicalDocumentKind(value)` normalizes the host token; absent/`null`/
    unknown strings/non-strings fall back to `part`.
- `apps/desktop-ui/src/domains/chrome.tsx`:
  - reads `shell.status?.documentKind` via `mechanicalDocumentKind` before the
    viewer/surface early returns;
  - mechanical + simplified selects
    `MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND[simplifiedKind]`;
  - the band key is `mechanical-simplified-${simplifiedKind}` when mechanical
    + simplified, so a document-kind change remounts the band and `activeId`
    returns to the first non-accent tab (Basic Modeling / Basic Assembly /
    Basic Drawing Tools); non-simplified and other domains keep
    `mechanical-band` and their existing behavior.
- `apps/desktop-ui/src/domains/mechanical/mechanical-help.ts`:
  - Help Center collection now walks all three simplified sets (part, assembly,
    drawing) after the normal ribbon and before the menu. The assembly/drawing
    Basic rows all reuse existing normal-ribbon dispatch tokens (deduped by
    `kind` + canonical value), so the Help Center sees no new rows/counts.
- `crates/cad-ui-core/i18n/{zh-CN,en}.json`: paired new keys
  `mechanical.tab.basic_assembly_tools` (zh “基本装配体工具” / en
  “Basic Assembly Tools”) and `mechanical.tab.basic_drawing_tools`
  (zh “基本工程图工具” / en “Basic Drawing Tools”); the new panels' titleKey
  reuses the matching tab key.

## Tests updated

- `apps/desktop-ui/test/mechanical-simplified-commandmanager.test.ts`:
  per-kind tab sets (order, labels, freeze, first non-accent, distinct ids,
  exact reused tab object and panel references, no unrelated view/assembly/
  drawing tab), the two new Basic panels' six real large rows (no pending,
  correct command-vs-action, label/icon/hint match the normal row), mapping
  fallback for unknown/absent tokens, chrome source selection by `documentKind`
  and the kind-bearing band key, and Help Center count unchanged (158).
- `apps/desktop-ui/test/mechanical-help-center.test.ts` and
  `.../mechanical-help-simplified.test.ts`: expected-source traversal includes
  every simplified kind set; help counts remain 158 rows, 34 explicit hints,
  124 candidates, 9 backed candidates, 43 visible hints, 115 hidden candidates;
  the assembly/drawing Basic rows keep their normal-ribbon Help Center
  occurrences.
- `apps/desktop-ui/test/mechanical-entrypoints.test.ts`,
  `.../mechanical-domain.test.ts`: usable items / label-key coverage include
  all `MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND` sets.
- `apps/desktop-ui/test/domain-ribbon-placement.test.ts`: band-key source
  assertion follows the kind-bearing key.

## Evidence boundary

- No Rust compilation, frontend typecheck, Node test, browser/DOM render,
  screenshot, GPU or pixel check was run in this lane.
- The Rust projection tests are pure/contract-style session tests using
  hand-built `DrawingDatabaseBuilder` fixtures (no real imported file, no
  renderer). The paper-layout case uses the real `LAYOUT SET Sheet One`
  session command.
- The frontend suites are plain Node source/contract tests as in neighbouring
  mechanical UI rounds.
- **All validation below is NOT RUN** in this lane.

## Suggested verification commands (run by the lead)

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r96-dockind
cargo test -p cad-ui-core document_kind --locked
cargo test -p cad-ui-core empty_start_projects_the_start_page --locked
cargo test -p cad-ui-core shell::tests --locked
cargo check -p cad-ui-core --all-targets --locked
cargo clippy -p cad-ui-core --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && node --test \
  test/mechanical-simplified-commandmanager.test.ts \
  test/mechanical-simplified-interface.test.ts \
  test/mechanical-help-center.test.ts \
  test/mechanical-help-simplified.test.ts \
  test/mechanical-entrypoints.test.ts \
  test/mechanical-domain.test.ts \
  test/domain-ribbon-placement.test.ts \
  test/cad.test.ts)
(cd apps/desktop-ui && npm test)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

## Risk register for the integrator

1. **Rust was not compiled.** All `assemble_status` call sites were updated
   (snapshot plus three hand-built test call sites) and every `CadStatus`
   struct literal was found/pinned (`assemble_status`, `status_unsupported`,
   `shell/tests.rs` `sample_status`); a missed hidden literal or a clippy
   complaint (argument count / pattern match) is the main compile risk.
2. **Rust fixture APIs were written against the current tree but not run.**
   The new `document_kind_projection.rs` uses `DrawingDatabaseBuilder`
   (`insert_layer`, `insert_block`, `insert_layout`, `insert_entity` with
   `SemanticGeometry::Insert`) and `LAYOUT SET Sheet One`. If `finish()`
   validation or `fit_active_space` rejects the minimal fixture, adjust the
   fixture (not the projection rules).
3. **Rust state JSON tests** assume `serde_json` serializes
   `document_kind: Option<String>` as camelCase `documentKind` and omits it
   when `None`; the field is annotated `skip_serializing_if =
   "Option::is_none"`.
4. **TS exact Help Center counts**: expected unchanged at 158 rows (34
   explicit / 124 candidates / 9 backed / 43 visible / 115 hidden) because all
   twelve new Basic rows reuse normal-ribbon tokens. If the actual count
   differs, recount from the real traversal instead of loosening assertions.
5. **File-size ceiling**: `crates/cad-ui-core/src/session/status/cad_status.rs`
   sits at 998 physical lines after compacting its doc comments (the 1000-line
   gate still allows it); any further addition to that file needs a line
   budget. The new test/module files and `ribbon.ts`/`chrome.tsx` are well
   below 1000.
6. **New simplified row ids** are `mechanical.basic.*` (distinct from normal
   row ids) while commands/actions/labels/glyphs are reused. The new panels
   deliberately use new tab/panel ids
   (`mechanical.basic_assembly_tools[.panel]`,
   `mechanical.basic_drawing_tools[.panel]`).
7. **Kind change remounts the mechanical band** by design, so the active tab
   resets to the first non-accent Basic tab when `documentKind` changes. This
   is the requested behavior but is a visible UX change for a user who switches
   between model space and a paper layout.
