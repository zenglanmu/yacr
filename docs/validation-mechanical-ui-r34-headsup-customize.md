# Round 34 — Customize Heads-Up View Toolbar (mechanical UI)

## Scope

Chrome-local customization for the mechanical floating heads-up view toolbar:
hide individual real rows and bring them back from one Customize dialog.

- `headsup-hidden-store.ts` owns one versioned key
  `yacr.mechanical.headsupHidden` (`{version:1, hidden:[...]}`). Default is no
  hidden rows. Only the 13 real `MECHANICAL_HEADSUP_ITEMS` ids are accepted;
  unknown/non-string/duplicate entries are ignored; the last visible row cannot
  be hidden (returns `false`, no write); a stored payload that hides all rows
  falls back to all visible. Every storage access is guarded; reset removes the
  key. No IPC, CAD command or document write is added.
- `HeadsUpCustomizeDialog.tsx` lists the 13 real rows in the persisted order
  with a checkbox per row (real label and icon). The last visible checkbox is
  disabled. It traps Escape, closes on backdrop/close, moves focus into the
  dialog and restores it on unmount. It has no drag; reorder remains on the
  toolbar.
- `HeadsUpToolbar.tsx` filters the ordered rows through the hidden store and
  recomputes group separators through `headsupEntries`. Right-clicking the
  toolbar or a real button opens the shared `ContextMenu` with one Customize row
  (`mechanical.headsup.customize`, icon `settings`, `command: null`,
  `enabled: true`). The menu and dialog are mutually exclusive. Hidden
  orientation/hide-show/view-settings rows remove their toolbar buttons and
  close their menu portals. The overall View (Heads-Up) switch, Confirmation
  Corner, 13-row data, order store, drag reorder and per-command admission are
  unchanged. Hiding a row keeps its order slot; showing it restores that slot.
- i18n adds exactly two keys in both catalogs:
  `mechanical.headsup.customize` and `mechanical.headsup.customize_title`.
- Mechanical-scoped stylesheet `mechanical-headsup-customize.css` for the
  dialog and rows.

## Contract tests (NOT RUN here)

`apps/desktop-ui/test/headsup-customize.test.ts` covers the store lifecycle
(default, hide/show, unknown, last-visible refusal, malformed payloads,
all-hidden fallback, reset, restart), the dialog's portal/aria/checkbox/focus
contract, order + hidden filtering with regenerated separators, the right-click
Customize menu and mutual exclusion, no new CAD command, one storage key, the
two i18n keys, mechanical-scoped CSS and the 1000-line ceiling.

Existing heads-up suites were synchronised where the new hidden filter changes
source-shape assertions:

- `mechanical-headsup.test.ts`
- `mechanical-headsup-visible.test.ts`
- `headsup-reorder.test.ts`

Each of the following is **NOT RUN** in this round (the round was implemented
without executing tests or builds):

```bash
cd apps/desktop-ui
node --test test/headsup-customize.test.ts \
  test/mechanical-headsup.test.ts \
  test/mechanical-headsup-visible.test.ts \
  test/mechanical-headsup-orientation.test.ts \
  test/mechanical-headsup-hide-show.test.ts \
  test/mechanical-headsup-view-settings.test.ts \
  test/headsup-reorder.test.ts
npm test
```

`python3 scripts/check-i18n.py`, `python3 scripts/check-file-size.py` and the
full workspace gates are also **NOT RUN**. No Rust, TaskPinPersist or
Confirmation Corner code was changed.
