# R62 `PUBLISH` validation (publish lane, 2027-01-01)

Scope: turn the wave-6 `PUBLISH` named refusal into a real, bounded PDF/DSD
subset while reusing the existing `EXPORTPDF` host path. The typed syntax and
the chrome Publish Sheets dialog already existed; this round wires the last
refusal (bare host `PUBLISH`), bounds a batch, hardens the refusal paths, and
updates the docs.

## Result

- `PUBLISH PDF <path.pdf> [layout...]` — the given layouts (or every non-empty
  paper layout in layout-table order when no layout is named) are rendered to
  **one multi-page PDF** through `cad_host::HostCore::export_pdf_layouts` /
  `export_pdf_layouts_selected`, with each page planned by
  `plan_plot_for_record` from that layout's stored `PLOTSETTINGS` (paper size,
  margins, rotation, scale). `LayoutId(0)` (Model) is never a page; empty paper
  layouts are skipped (all-layout form) or refused (`publish.empty_layout`,
  selected form), exactly like `EXPORTPDF`.
- `PUBLISH DSD <path.dsd> PDF <path.pdf>` — current-drawing subset: the DSD is
  read through the host named-file bridge, parsed with `cad_app::dsd`, and
  published in DSD sheet order only when every sheet's `DWG=` (and non-empty
  `OriginalSheetPath=`) confirms the open `.dwg`, `Setup=` is empty, no 3D DWF
  is requested, and every `Layout=` names a unique non-empty non-model layout.
  `[Target]`/publish options are not applied and no `.csv` log is written.
  Foreign drawings are refused with `publish.dsd.foreign_dwg`.
- Both forms write through `HostResources::write_named_file` (atomic on native
  carriers); with no filesystem the stable `unsupported-runtime: publish`
  marker is returned. They are pure reads: no transaction, no revision bump,
  no undo entry, Viewer-legal.
- Bare host `PUBLISH` (`ExtendedCommandId::Publish`) is now a **read-only
  report** (`publish.needs_payload`), not `publish.unsupported: no batch
  publish model`; the chrome's bare command still opens the Publish Sheets
  dialog, which submits `PUBLISH PDF ...` through the one command funnel.
  `-PUBLISH` and `AUTOPUBLISH` keep their Wave 6 named refusals.
- Batch bound: at most `cad_host::save::MAX_PDF_LAYOUT_PAGES` (64) pages per
  call. The session and the host both check it before rendering; an over-budget
  batch is refused with `publish.page_budget` and nothing is written. The work
  is **bounded synchronous** on the session thread (same as `EXPORTPDF`/`PLOT`);
  there is no worker, progress channel or cancellation and none is faked. The
  shared host path bounds `EXPORTPDF` the same way.
- Diagnostics/status: success writes the existing external status line
  (`PUBLISH: wrote N page(s) to <path> (B bytes) from layout(s) ...; the drawing
  was not modified`, plus skipped-empty/partial-vector notes; DSD adds sheet
  names and the ignored-target note). Refusals (`publish.*`, including
  `publish.page_budget`, `publish.no_document`, `publish.no_layout`,
  `publish.unknown_layout`, `publish.write_failed`) happen before the write and
  leave no file / an existing target untouched.

## Changed files

- `crates/cad-host/src/save/pdf_layouts.rs` — `MAX_PDF_LAYOUT_PAGES = 64`, the
  pre-render `publish.page_budget` refusal, module bound docs.
- `crates/cad-host/src/save.rs` — re-export `MAX_PDF_LAYOUT_PAGES`.
- `crates/cad-host/src/tests/pdf_layouts.rs` — per-layout paper-size/scale test
  and page-budget boundary test.
- `crates/cad-ui-core/src/session/publish.rs` — documented `publish.page_budget`
  and bare `PUBLISH` report.
- `crates/cad-ui-core/src/session/publish_argument.rs` — resolve/no-document and
  page-budget pre-check before calling the host renderer; DSD budget check.
- `crates/cad-ui-core/src/session/tests/tests_commands/publish_pdf.rs` —
  `install_many_layout_drawing` helper and Viewer-legality test.
- `crates/cad-ui-core/src/session/tests/tests_commands/publish_pdf_refuses.rs` —
  no-document, over-budget/at-budget and bare-`PUBLISH` tests.
- `crates/cad-ui-core/src/session/tests/tests_commands/snap_grid/the_snapunit_grammar_is_the_documented_one_and_r.rs`
  — comment sync only.
- `crates/cad-app/src/app_dispatch.rs` — route `ExtendedCommandId::Publish` to
  `extended_file6` instead of `extended_refusal6`.
- `crates/cad-app/src/app_extended_file6.rs` — bare `PUBLISH` read-only report
  handler (`publish.needs_payload`).
- `crates/cad-app/src/app_extended_refusals6.rs`,
  `crates/cad-app/src/command_id/extended.rs` — drop `Publish` refusal/reason
  (23 Wave 6 refusals remain); doc sync.
- `crates/cad-app/src/tests/extended_refusals6.rs` — 24 → 23 refusal rows.
- `crates/cad-app/src/tests/extended_file6.rs` — bare-`PUBLISH` report and
  Viewer/payload tests.
- `crates/cad-ui-core/i18n/en.json`, `crates/cad-ui-core/i18n/zh-CN.json` —
  value-only edits of `draw.kind.publish.hint` (bare typed PUBLISH no longer
  listed as unsupported) and `draw.kind.dashpublish.hint` (points at the PDF
  subset); key count unchanged.
- `docs/autocad-2026-command-coverage.md` — `PUBLISH` rows, addendum, gap list.
- `docs/compatibility.md` — `PUBLISH` row.
- `docs/validation-publish-r62.md` — this file.

## Tests added / changed (NOT RUN in this lane)

No `cargo test/build/check/clippy` and no `npm` command was run in this lane
(explicit lane constraint). The following contracts were written/updated and
are **NOT RUN**; the main controller must compile and run them:

- `cad-host` `tests/pdf_layouts.rs`:
  - `export_pdf_layouts_uses_each_layouts_paper_size_and_scale` — A4 portrait,
    ISO A3 landscape and A4 2:1 scale each get their own `/MediaBox` and
    content stream in layout order.
  - `export_pdf_layouts_refuses_more_than_the_page_budget_before_rendering` —
    65 layouts refused for both all-layout and selected forms; exactly 64
    selected layouts publish 64 pages.
- `cad-ui-core` `publish_pdf.rs` / `publish_pdf_refuses.rs`:
  - `publish_pdf_is_viewer_legal_and_leaves_the_drawing_untouched`.
  - `publish_pdf_refuses_without_an_open_document_and_writes_nothing`.
  - `publish_pdf_refuses_a_batch_over_the_page_budget_before_rendering_or_writing`.
  - `publish_other_forms_keep_their_named_refusals_and_write_nothing` — bare
    `PUBLISH` now expects `Ok` (host report); `-PUBLISH`/`AUTOPUBLISH` and the
    parser refusal matrix stay exact.
  - Existing publish PDF/DSD/EXPORTPDF tests were not relaxed.
- `cad-app` `extended_file6.rs`:
  - `bare_publish_is_a_read_only_report_pointing_at_the_typed_forms`.
  - `bare_publish_report_is_viewer_legal_and_refuses_a_payload`.
- `cad-app` `extended_refusals6.rs`: refusal list is 23 names after removing
  bare `PUBLISH`.
- Existing front-end publish tests (`publish.test.ts`, `publish-dsd.test.ts`,
  `ui-copy-clean-batch10.test.ts`, `extended-wave6.test.ts`) were checked by
  inspection against the two edited hint values; **npm test NOT RUN**.

## Static gates run

- `python3 scripts/check-i18n.py` — OK (11550 keys, 2 catalogs, consistent
  placeholders, static key references resolve, no hardcoded CJK).
- `python3 scripts/check-file-size.py` — OK (9419 code files, limit 1000).
- `python3 scripts/check-file-naming.py` — OK.
- `python3 scripts/check-command-docs.py` — OK: 0 mismatches.
- `python3 scripts/check-architecture.py` — OK: 42 packages.
- `python3 scripts/test-command-conformance.py` — OK: command-conformance
  contracts intact (static spec/contract check only, browser harness NOT RUN).
- `python3 scripts/test-check-command-docs.py` — OK (7 tests).
- `rustfmt --edition 2021 --config skip_children=true` on every changed `.rs`
  file — OK.

## Boundaries and handoff notes

- No new command id, no `ARGUMENT_SELECTORS` change, no new `ARGUMENT_COMMANDS`
  row, no `RefusalId::ALL` change; `ExtendedCommandId::Publish`/`DashPublish`/
  `AutoPublish` variants stay. `RefusalId`/`ExtendedCommandId` counts unchanged.
- No `.ymodel` minor change.
- i18n: no keys added/removed; only the two hint values above changed (key
  count 11550 unchanged). No 44-file sync was needed for this lane.
- `docs/command-conformance/specs/publish.json` and its `status.json` still
  describe the old `publish.unsupported` refusal. They were **not** regenerated
  here (that needs the browser conformance harness, which is NOT RUN); the
  main controller should update the spec/status when it next runs that lane.
- `docs/autocad-2026-command-coverage.md` and `docs/compatibility.md` still
  carry the older `EXPORTPDF` "read-only capability report" rows (pre-existing
  staleness; not touched by this lane).
- The layout context/hamburger menu's "Publish Selected Layouts..." entries
  remain `pending` rows (`layout.menu.pending.publish_selected`); the chrome
  Publish Sheets dialog is wired through the command line and is the supported
  entry. Wiring that menu item is not part of this lane.
- DSD remains intentionally single-document: cross-file sheet sets (other DWG
  files, `[Target]`/publish options, BP3, DWF/DWFx, multi-document, background,
  log, plotter) are refused by name, not approximated.
- Evidence is Linux Rust contract + static gate level only; no GUI/GPU/real
  device/real printer or other carrier run was performed. Existing real
  `EXPORTPDF`/`PLOT` behavior is reused unchanged except for the shared 64-page
  bound.
