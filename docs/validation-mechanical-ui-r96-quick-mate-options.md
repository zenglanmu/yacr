# Validation: mechanical UI round 96 — Quick Mates follow-up preference (lane `quickopts`)

Branch: `solidworks/r96-quickopts` (worktree `/home/zenglanmu/sources/rust/yacr-worktrees/r96-quickopts`, based on `f1c60c76e`).

## Scope and honesty boundary

This lane adds the frontend half of the official Context Toolbar option
`Show flip alignment and lock rotation after quick mates`:

- the persisted presentation preference (same `yacr.mechanical.contextToolbar`
  v1 entry, new boolean field) and its Customize dialog checkbox;
- the two real follow-up buttons beside the Quick Mates launcher, enabled
  through the shared shell admission, naming the router commands `MATEFLIP` and
  `MATE LOCKROTATION`.

Deliberately **not** in this lane:

- no Rust / frontend command-catalog registration for `MATEFLIP` or
  `MATE LOCKROTATION` and no `commandOwnerDomains('MATEFLIP')` assertion; the
  parallel `mateflip` lane provides the real commands and the Rust/flip
  semantics;
- the follow-up buttons do not read back the host's execution result or invent
  a local mate state. They only dispatch through `shell.runCommand`; admission
  is the shared `shell.canCommand(command)`;
- no new IPC channel, storage key, window listener, CSS scope or solved mate
  geometry.

## Official behavior reference

From `docs/solidworks-2026-ui-reference.md` §11.2 (official 2026 English
Help, `HIDD_CUSTOMIZE_TOOLBARS.htm` / `c_context_toolbars.htm`):

- Tools > Customize > Toolbars > Context toolbar options include
  `Show flip alignment and lock rotation after quick mates`, whose meaning is
  "Displays the flip alignment and lock rotation options after you create a
  mate from the Quick Mates context toolbar."
- The same official list has five Context toolbar options, in order:
  `Show on selection`, `Show quick configurations`, `Show quick mates`,
  `Show flip alignment and lock rotation after quick mates`,
  `Show in shortcut menu`.

The dialog orders the five checkboxes to match that list.

## Preference default and compatibility

File: `apps/desktop-ui/src/domains/mechanical/context-toolbar-store.ts`

- `ContextToolbarSnapshot` gains `showFlipAlignmentLockRotation: boolean`;
  default is **true**.
- Storage remains the one key `yacr.mechanical.contextToolbar`, version `1`,
  with the payload
  `{version, showOnSelection, showQuickConfigurations, showInShortcutMenu,
  showQuickMates, showFlipAlignmentLockRotation}` (new field last).
- Hydration rules are unchanged for the existing fields and extend to the new
  one: an old v1 payload that is missing `showFlipAlignmentLockRotation`
  defaults it to `true`; a present non-boolean value rejects the whole payload
  and falls back to all defaults; other fields keep their rules.
- `setShowFlipAlignmentLockRotation` changes only that field, ignores repeated
  or non-boolean values, persists all five current values and publishes a new
  frozen snapshot.
- `resetContextToolbar()` restores all five defaults (`true`), removes the
  key even when already at the defaults, and notifies only on a real change.
- Every storage access remains wrapped in `try/catch`; a blocked/full storage
  keeps the in-memory change. No storage-DOM-IPC-React binding is added to the
  store.

Customize dialog (`apps/desktop-ui/src/domains/ui/CommandManagerCustomizeDialog.tsx`):

- a new checkbox in the Toolbars → Context Toolbar section,
  `checked={contextToolbar.showFlipAlignmentLockRotation}`, writes the store
  with `setShowFlipAlignmentLockRotation(event.target.checked)`;
- `toolbarsAtDefaults` includes the new field, so Reset is enabled while only
  the follow-up preference differs;
- Reset still calls the same `resetContextToolbar()` (the new field returns to
  `true`); the other four checkboxes and the rest of the dialog are unchanged.

i18n (`crates/cad-ui-core/i18n/{zh-CN,en}.json`, same key set):

| Key | zh-CN | en |
|---|---|---|
| `mechanical.context_toolbar.show_flip_alignment_lock_rotation` | 快速配合后显示翻转对齐和锁定旋转 | Show flip alignment and lock rotation after quick mates |
| `mechanical.context_toolbar.flip_alignment` | 翻转对齐 | Flip Alignment |
| `mechanical.context_toolbar.lock_rotation` | 锁定旋转 | Lock Rotation |

## Follow-up button display rules

Files:

- `apps/desktop-ui/src/domains/mechanical/selection-quick-mate-options.ts`
  (new pure model);
- `apps/desktop-ui/src/domains/mechanical/SelectionQuickMates.tsx`.

Model:

- The two follow-up rows use the same shape as the Quick Mates menu rows
  (`id`, `icon`, `labelKey`, `command`):
  - Flip Alignment: `icon: 'align'`, `labelKey:
    'mechanical.context_toolbar.flip_alignment'`, `command: 'MATEFLIP'`;
  - Lock Rotation: `icon: 'lock'`, `labelKey:
    'mechanical.context_toolbar.lock_rotation'`, `command: 'MATE LOCKROTATION'`.
  Both icon names already exist in `apps/desktop-ui/src/icons.tsx`.
- `quickMateFollowUps(kind)` order is Flip Alignment first, Lock Rotation
  second. Flip Alignment is offered **only after `parallel`** (the
  origin-coincident quick mate has no alignment to flip; face/edge mates are
  not in the Quick Mates menu). Lock Rotation follows **both** `coincident`
  and `parallel`.
- Enabled state reuses `quickMateEntryEnabled(entry, shell)`, i.e.
  `shell.canCommand(command)` for these command rows.
- Selection identity reuses `breadcrumbSelectionIdentity` /
  `selectionCount` from the existing selection helpers (no second selection
  model). `quickMateSelectionIdentity` returns a stable identity key for a
  single selected object and `null` for empty, multi or id/type-less
  selections.
- `nextQuickMateFollowUp(previous, selectionIdentity, kind)` records
  `{ kind, selectionIdentity }` after a quick mate dispatch; re-validating with
  a changed or empty identity clears the state; re-validating with the same
  identity keeps it.

Component:

- The existing three-row Quick Mates menu is unchanged and remains gated only
  by `showQuickMates`.
- The component subscribes to `showFlipAlignmentLockRotation` through the
  shared store (`useSyncExternalStore`) in addition to `showQuickMates`.
- Clicking a Quick Mates row with a command dispatches through
  `shell.runCommand(entry.command)`; only after `MATE COINCIDENT` /
  `MATE PARALLEL` does it record the last quick mate kind against the current
  selection identity.
- Follow-up buttons render beside the Quick Mates button when:
  `showQuickMates === true`, `showFlipAlignmentLockRotation === true`, a last
  quick mate exists, and the live selection identity still matches. They reuse
  `.sw-breadcrumbs__tool` inside the mechanical-scoped
  `.sw-breadcrumbs__quick-mates` wrapper (no CSS change was needed).
- Each button is disabled through `aria-disabled` and the click guard
  (`if (!enabled || entry.command === undefined) return;`); disabled buttons
  never dispatch. A click dispatches `shell.runCommand(entry.command)`.
- The follow-up state is cleared when the preference is false, when
  `showQuickMates` hides the control, when the selection identity changes or
  becomes empty, and when the component unmounts. Preference `false` renders
  no follow-up buttons and does not change the Quick Mates launcher or menu.
- All hooks run unconditionally before the `if (!showQuickMates) return null;`
  bailout, keeping hook order stable.

## Files changed

UI source:

- `apps/desktop-ui/src/domains/mechanical/context-toolbar-store.ts`
- `apps/desktop-ui/src/domains/mechanical/selection-quick-mate-options.ts` (new)
- `apps/desktop-ui/src/domains/mechanical/SelectionQuickMates.tsx`
- `apps/desktop-ui/src/domains/ui/CommandManagerCustomizeDialog.tsx`

i18n:

- `crates/cad-ui-core/i18n/zh-CN.json` (+3 keys)
- `crates/cad-ui-core/i18n/en.json` (+3 keys)

Tests:

- `apps/desktop-ui/test/context-toolbar-persist.test.ts`
- `apps/desktop-ui/test/context-toolbar-preference.test.ts`
- `apps/desktop-ui/test/context-toolbar-storage-sync.test.ts`
- `apps/desktop-ui/test/context-toolbar-shortcut-menu.test.ts`
- `apps/desktop-ui/test/commandmanager-commands-tab.test.ts`
- `apps/desktop-ui/test/mechanical-commandmanager-customize.test.ts`
- `apps/desktop-ui/test/mechanical-selection-quick-configurations.test.ts`
- `apps/desktop-ui/test/mechanical-selection-quick-mates.test.ts`
- `apps/desktop-ui/test/mechanical-quick-mate-options.test.ts` (new)

No Rust command code, catalog registration, dependency, `.ymodel` format or CSS
file was changed in this lane.

## Main-controller verification (NOT RUN in this lane)

This lane edited source/tests/docs only; the parent controller runs all
verification. Suggested commands:

```text
(cd apps/desktop-ui && node --test test/mechanical-quick-mate-options.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-selection-quick-mates.test.ts)
(cd apps/desktop-ui && node --test test/context-toolbar-persist.test.ts)
(cd apps/desktop-ui && node --test test/context-toolbar-preference.test.ts)
(cd apps/desktop-ui && node --test test/context-toolbar-storage-sync.test.ts)
(cd apps/desktop-ui && node --test test/context-toolbar-shortcut-menu.test.ts)
(cd apps/desktop-ui && node --test test/commandmanager-commands-tab.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-commandmanager-customize.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-selection-quick-configurations.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

All of the above are **NOT RUN** by this lane. No screenshot, `tsc`, npm or
Cargo command was executed. Runtime behaviour of the follow-up buttons, the
real `MATEFLIP` / `MATE LOCKROTATION` host semantics, and any visual/pixel
result are **NOT VERIFIED**; they depend on the parallel `mateflip` lane and
the parent's merged run.
