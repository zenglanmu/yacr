# R63 clipboard/history UI validation (lane clipboard-history-ui, 2027-01-01)

Scope: three connected front-end UI tails, **no host wire command added** and
**no Rust change** (the host `COPYHIST` handler keeps its read-only
`copyhist.not_tracked` report for direct callers):

1. `COPYHIST` copies the command history text to the system clipboard from the
   chrome (the F2 window's exact text).
2. The F2 command history window gets a user-visible Copy button (copy all).
3. The layout tab right-click / hamburger menu's **Publish Selected Layouts...**
   is wired to the existing Publish Sheets dialog, preselected with the current
   layout.

## 1. `COPYHIST` real copy (chrome-local)

- `commands/history-copy.ts` now owns the pure pieces:
  - `COPYHIST_COMMAND` / `isCopyHistCommand(text)`: only the bare word matches
    (`copyhist`, case-insensitive, surrounding whitespace ignored). Argument
    forms (`COPYHIST X`) are not the selector and keep reaching admission, which
    refuses them as `command.unsupported` (the host takes no argument).
  - `commandWindowSnapshotText(entries, logEntries, t, units)`: the one fold
    (`commandWindowRows`) + serializer (`commandWindowText`) the F2 window
    renders. `COPYHIST` and the window's Copy button both call it, so the
    clipboard text cannot diverge from the window text.
- Routing: `commands/result-panel.ts` resolves `COPYHIST` to the new
  `{ kind: 'copyHistory' }` local-selector result;
  `commands/local-selectors.ts` dispatches it to the new
  `copyCommandHistory` host callback.
- **Admission is unchanged**: `COPYHIST` stays in `DOCUMENT_SCOPED_COMMANDS` and
  is **not** in `LOCAL_CHROME_COMMANDS`; `admitCommandText('COPYHIST', ...)`
  still refuses with `plot.no_document` without a drawing. The local selector
  stands aside when `documentLabel === null` (`return false`), so the command
  funnel's existing admission path answers the refusal before any IPC — the
  no-document behaviour is identical on `native-below` (the local-selector host
  receives the same canvas-aware document slot the chrome uses; on `dom-canvas`
  a live viewer session counts as an open document, and `COPYHIST` is
  Viewer-legal). With a drawing open the word is answered locally and is never
  sent to the host.
- `App.tsx` builds the clipboard text with `commandWindowSnapshotText` from
  `commandHistory.entries`, `status.commandLog` and `status.units` (the same
  sources the F2 window reads) and writes it through the one existing clipboard
  helper `writeClipboardText` (`navigator.clipboard.writeText`, falling back to
  a temporary textarea + `execCommand('copy')`; `true` only when one path
  reported success).
- Outcome reporting uses the existing status-bar one-line notice channel (the
  same transient `error` slot and `bannerTone`/`statusBannerText` mapping):
  - success: token `copyhist.copied` → success tone, catalog
    `command.history.copied` ("Copied" / "已复制"), cleared after 1500 ms;
  - empty history: token `copyhist.empty` → notice tone, catalog
    `command.history_empty` ("No commands yet" / "暂无命令记录"); the clipboard
    is **not** touched;
  - failed write (both clipboard paths unavailable/refused): the existing
    localized error sentence `command.history.copy_failed` ("Copy failed" /
    "复制失败") — never a fake success.
- Tokens are classified in `host/notice.ts`; they map to the existing catalog
  keys, so no new i18n key was added.

## 2. F2 window Copy button

- `components/CommandHistoryWindow.tsx` adds a real `<Button>` (icon `copy`,
  label `command.history.copy_all` = "Copy all" / "复制全部", title
  `command.history.copy`) in the footer toolbar, with a persistent
  `role="status"` live region next to it. It uses the shared `useHistoryCopy`
  hook (the same transient copied/failed status as the command line's header
  copy and the mobile sheet) and calls `historyCopy.copy(body)` where `body` is
  the same `commandWindowText(rows, t)` the `<pre>` renders — the window text is
  never rewritten by a copy.
- Keyboard/reachability: the button is a native button in the existing modal Tab
  trap's focusable list; it is disabled when the history is empty (nothing to
  copy); the status region announces "Copied"/"Copy failed" and returns to
  empty after 1500 ms.
- No new i18n keys: reuses `command.history.copy_all`, `command.history.copy`,
  `command.history.copied`, `command.history.copy_failed`.

## 3. Layout "Publish Selected Layouts..." menu wiring

- `layout/layout-menu.ts`: the `layout.publish_selected` row in both
  `layoutTabMenu` and `layoutHamburgerMenu` is no longer `pendingItem(...)`; it
  is a real `item(..., true)` (enabled, no dispatch string, no `pendingKey`).
  `layoutPublishPreselection(tab)` returns `[tab.id]` for a paper layout tab and
  `null` for the model tab (`null`/`undefined` input included).
- `components/LayoutTabs.tsx`: the menu switch handles
  `LAYOUT_MENU_IDS.publishSelected` by calling `openPublish(...)` with the
  right-clicked tab (tab menu) or the active tab (hamburger). The model tab
  passes `null` → the dialog keeps its default all-paper-layout selection.
- `chrome/surfaces.ts` + `chrome/quick-view-kind.ts`: `openPublish(preselected
  = null)` stores a copied `publishPreselected` list (empty list normalizes to
  `null`); `closePublish` and any other float open reset it to `null` through
  `CLOSED`. `components/ChromeSurfaces.tsx` passes it to
  `<PublishDialog preselected={state.publishPreselected} />`.
- `components/PublishDialog.tsx` accepts optional `preselected`, initializes
  `chosen` from it and re-syncs when the prop changes (a re-open with a new
  preselection); the user's checkbox edits never change the prop, so they are
  not overwritten. The dialog still submits the same typed
  `PUBLISH PDF <path.pdf> [layout...]` line through `shell.submitCommand`
  (`publishCommand(pathDraft, rows, effectiveSelected)`); with one preselected
  layout that line names it (e.g. `PUBLISH PDF /tmp/out.pdf "Sheet A"`).
- i18n: no new keys; reuses `layout.menu.publish_selected` and existing
  `publish_dialog.*` keys. The old `layout.menu.pending.publish_selected` strings
  stay in the catalogs (key count unchanged); they are no longer shown by any
  menu row.

## Changed files

- `apps/desktop-ui/src/commands/history-copy.ts` — `COPYHIST_COMMAND`,
  `isCopyHistCommand`, `commandWindowSnapshotText`.
- `apps/desktop-ui/src/commands/result-panel.ts` — `copyHistory` result kind +
  resolution.
- `apps/desktop-ui/src/commands/host.ts` — `LocalSelectorHost.copyCommandHistory`.
- `apps/desktop-ui/src/commands/local-selectors.ts` — doc-scoped gate + dispatch
  + dependency list.
- `apps/desktop-ui/src/App.tsx` — `copyCommandHistory` (snapshot text →
  `writeClipboardText` → token/error banner, 1500 ms clear, unmount cleanup)
  passed to the local-selector host.
- `apps/desktop-ui/src/host/notice.ts` — `COPY_HISTORY_COPIED_TOKEN`,
  `COPY_HISTORY_EMPTY_TOKEN`, their `BANNER_TOKEN_KEYS` mapping and
  `bannerTone` classification.
- `apps/desktop-ui/src/components/CommandHistoryWindow.tsx` — footer Copy
  button + `role="status"` + `useHistoryCopy`.
- `apps/desktop-ui/src/layout/layout-menu.ts` — real publish row in both menus,
  `layoutPublishPreselection`.
- `apps/desktop-ui/src/components/LayoutTabs.tsx` — `publishSelected` switch
  case → `openPublish(preselection)`.
- `apps/desktop-ui/src/chrome/surfaces.ts`,
  `apps/desktop-ui/src/chrome/quick-view-kind.ts` — `publishPreselected` state
  and `openPublish(preselected)` parameter.
- `apps/desktop-ui/src/components/ChromeSurfaces.tsx`,
  `apps/desktop-ui/src/components/PublishDialog.tsx` — preselection prop and
  initial/synced check list.
- `crates/cad-ui-core/i18n/en.json`, `crates/cad-ui-core/i18n/zh-CN.json` —
  **value-only** edits of `draw.kind.copyhist` and `draw.kind.copyhist.hint`
  (the old "(not tracked)"/"Read-only report" copy no longer matched the UI
  behaviour). Key count unchanged at **11554**; keys/placeholders still
  consistent (check-i18n OK).
- `apps/desktop-ui/test/clipboard-history-r63.test.ts` — new tests (see below).
- `apps/desktop-ui/test/layout-context-menu.test.ts` — publish row is real;
  preselection helper test; component wiring assertions.
- `apps/desktop-ui/test/layout-hamburger-menu.test.ts` — publish row is real;
  preselection helper; component wiring assertions.
- `apps/desktop-ui/test/publish.test.ts` — `publishPreselected` surface tests
  (default/copy/normalize/close/reset) and updated dialog/ChromeSurfaces
  wiring assertions.
- `apps/desktop-ui/test/extended-wave10.test.ts` — `COPYHIST` no longer in the
  "must be a read-only report hint" loop; asserts the new clipboard hint.
- `docs/autocad-2026-command-coverage.md` — `COPYHIST` rows (both tables) and
  the `PUBLISH` row's menu-wiring note.
- `docs/compatibility.md` — `COPYHIST` row and `PUBLISH` row note.

No Rust source changed; no command table / ARGUMENT / refusal counts changed;
no `.ymodel` minor changed; no other R63 lane files touched.

## i18n

- Key count: **11554 → 11554** (en and zh-CN). No keys added or removed, so no
  `44`-file count-assertion update was needed (none touched).
- Value-only changes: `draw.kind.copyhist`, `draw.kind.copyhist.hint` (en + zh).
- New tokens `copyhist.copied` / `copyhist.empty` are **not** catalog keys: they
  map to the existing `command.history.copied` / `command.history_empty` in
  `host/notice.ts`.

## Tests (frontend)

New in `test/clipboard-history-r63.test.ts`:
- `COPYHIST is a chrome-local selector and keeps its document-scoped admission`
- `COPYHIST copies exactly the F2 window text (typed record + host echo)`
- `a refused clipboard write answers false so the UI cannot claim success`
- `App wires COPYHIST through the one clipboard helper and reports honestly`
- `COPYHIST notice tokens select the existing bilingual copy strings`
- `the F2 window has a keyboard-reachable Copy button over the shared copy status`
- `the COPYHIST label and hint are bilingual and describe the real copy`

Updated:
- `test/layout-context-menu.test.ts` — `the tab menu keeps the official 2024
  order, enables only real actions and asks once for delete` (publish row now
  real), new `Publish Selected Layouts preselects the menu tab in the Publish
  Sheets dialog`, `LayoutTabs wires right-click rename/delete/activate through
  the shared menu` (new wiring assertions).
- `test/layout-hamburger-menu.test.ts` — `the hamburger menu keeps the official
  2024 order with real and pending entries` (publish row now real + helper),
  `the hamburger button and menu are wired in LayoutTabs through the shared
  ContextMenu`.
- `test/publish.test.ts` — new `Publish Selected Layouts opens the same dialog
  with the chosen layout preselected`; extended `opening the Publish Sheets
  dialog closes the other chrome floats and closing is idempotent` and `the
  Publish Sheets dialog, wiring and bilingual catalogs state the real publish`.
- `test/extended-wave10.test.ts` — `the reports and refusals state their honest
  boundaries` (COPYHIST hint now describes the copy).

Existing history/clipboard tests (`test/history-copy.test.ts`,
`test/command-history-window.test.ts`) were not changed and their pinned
sources/keys are preserved by this lane.

## Verification

- **NOT RUN**: frontend `node --test` / `tsc --noEmit` / `npm test` (lane
  constraint forbids npm), and any real WebView/browser/OS-clipboard run.
  Clipboard success/fallback/failure logic is covered by the existing pure
  `writeClipboardText` tests plus the new injected-fake assertions, but no
  actual system clipboard was written by this lane.
- **RUN (python static gates, all OK)**:
  - `python3 scripts/check-file-size.py` — `file-size OK: 9452 code file(s),
    limit 1000 lines`
  - `python3 scripts/check-i18n.py` — `i18n OK: 11554 keys, 2 catalogs,
    keys/placeholders consistent, Rust + React static key references resolve,
    no hardcoded CJK ...`
  - `python3 scripts/check-command-docs.py` — `OK: 0 mismatches`
  - `python3 scripts/check-file-naming.py` — `file-naming OK`
- **NOT RUN**: any `cargo` command (no Rust change in this lane).

## Evidence boundaries

- The clipboard text asserted in tests is the pure serializer output; no
  browser/WebKitGTK/WKWebView/WebView2 clipboard integration was exercised.
- `navigator.clipboard.writeText` requires a secure context and a user gesture;
  when it is unavailable or refused, the existing textarea + `execCommand`
  fallback runs, and if both fail the UI reports the localized
  `command.history.copy_failed` sentence ("Copy failed" / "复制失败") rather
  than success.
- The Publish Sheets dialog still submits the pre-existing `PUBLISH PDF` subset
  (≤64 pages, synchronous, no progress/cancel); this lane only changes how the
  menu opens the dialog and preselects a layout.
