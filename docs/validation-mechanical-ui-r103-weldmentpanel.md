# Mechanical UI round 103 — Weldment tray panel

Status: **implementation complete; all verification NOT RUN in this lane**.
The main controller runs the commands below.

## Scope

Front-end only (no Rust changes). Exposes the six existing weldment command
families in a real mechanical tray panel instead of leaving them reachable only
from FeatureManager strips and the typed command line.

## Panel commands (6 families)

| Section | Command line | Pure builder |
|---|---|---|
| Structural member | `STRUCTURALMEMBER <size>` | `structuralMemberCommand` |
| End cap | `ENDCAP <thickness>` | `endCapCommand` |
| Gusset | `GUSSET <height> <thickness>` | `gussetCommand` |
| Weld bead | `WELDBEAD <leg> <length>` | `weldBeadCommand` |
| End trim | `ENDTRIM <angle>` | `endTrimCommand` |
| Profile library | `WELDPROFILE ADD <name> RECT <w> <h>`, `WELDPROFILE ADD <name> TUBE <size> <wall>`, `WELDPROFILE RENAME <old> <new>`, `WELDPROFILE DELETE <name>` | `weldProfileAddCommand`, `weldProfileRenameCommand`, `weldProfileDeleteCommand` |

`weldProfileAddCommand` normalizes the kind case-insensitively to `RECT`/`TUBE`
and dispatches to the existing `weldProfileAddRectCommand` /
`weldProfileAddTubeCommand` builders. `weldmentPanelInvalidKey(field)` maps each
builder family to its local i18n invalid key.

## Authority and bounds

- Syntax authority: `crates/cad-ui-core/src/session/drawing_arguments/rollback_argument.rs`
  (`structuralmember_argument`, `endcap_argument`, `gusset_argument`,
  `weldbead_argument`, `weldprofile_argument`, `endtrim_argument`).
- Document/host authority: `crates/cad-app/src/app_weldment/`
  (`structural_member.rs`, `gusset.rs`, `weld_bead.rs`, `end_trim.rs`,
  `weldment_member.rs`). The host checks the current selection and numeric
  bounds; its refusal is displayed verbatim (`refusalText`, `role="alert"`).
- The builders keep the narrower host bounds already pinned by the
  FeatureManager strips for member size (1..=200), end-cap thickness (0.5..=50),
  gusset height/thickness (1..=500 / 0.5..=50), weld leg (1..=50), and profile
  section sizes (1..=500, tube wall positive and less than half the side).
- `ENDTRIM` deliberately follows the syntax layer only (finite positive angle).
  The host's 1..=60 degree bound is not duplicated locally, so angles outside
  that range are refused by the host and shown verbatim. The existing
  FeatureManager strip input still has `min=1 max=60` HTML hints.
- The shared profile-name rule mirrors `WeldProfile::validate`
  (`weldment.profile_name`): trimmed, 1..=32 characters, ASCII letters/digits/
  `_`/`-`/`.`, no whitespace or control characters.

## Boundaries (honest)

- The panel does not list existing profiles: there is no read channel for the
  document profile catalog in this front-end slice, and no list is fabricated.
- No preview, iteration, drag or selection feedback; selection requirements are
  stated in each section hint and enforced by the host, which rejects with its
  original sentence.
- A successful dispatch ignores the ack; it does not add or clear model rows and
  shows no fabricated success result. Inputs are left as typed for a retry.
- No document: the panel shows the no-document status and disables all controls
  through a disabled `fieldset` (`locked = !hasDocument || busy`).
- Local invalid input: clicking a button with a `null` builder result shows the
  mapped local i18n message and does not call IPC.
- Exactly one `invoke('cad_command', { command })` call site; no storage, no
  `@tauri-apps` import in the panel.

## Wiring

- `SHELL_ACTIONS.weldmentPanel = 'weldmentPanel'`
  (`apps/desktop-ui/src/ribbon/actions.ts`).
- `PANEL_ACTIONS.weldmentPanel = () => focusTrayPanel('assembly.weldment')`
  (`apps/desktop-ui/src/chrome/panel-actions.ts`).
- Tray row appended last: `{ id: 'assembly.weldment', titleKey:
  'weldment.panel.title', kind: 'weldmentPanel' }`
  (`apps/desktop-ui/src/domains/mechanical/tray.ts`).
- `TrayPanelKind` union, `tray-body.tsx` case/import, and `registry.ts` kinds
  list carry `weldmentPanel`.
- Ribbon row `{ id: 'mechanical.weldment', labelKey: 'weldment.item.tab',
  icon: 'hatch', action: SHELL_ACTIONS.weldmentPanel }` appended to the Features
  → Detail Features panel (`mechanical.feature.fillet`). No `hintKey`.
- `apps/desktop-ui/test/fixtures/mechanical-2024.json` tray list append
  `assembly.weldment`.

## Help Center count changes

The new action row adds one deduplicated Help Center entry, with no explicit
`hintKey` and no catalog `weldment.item.tab.hint` text:

| Value | Before | After |
|---|---:|---:|
| Help entries (`rows.length`, `MECHANICAL_HELP_ENTRIES.length`) | 159 | 160 |
| Explicit hint rows | 34 | 34 |
| Naming candidates | 125 | 126 |
| Backed naming candidates | 9 | 9 |
| Visible hint rows | 43 | 43 |
| Hidden naming candidates | 116 | 117 |

Updated exact-count tests: `mechanical-help-center.test.ts`,
`mechanical-help-simplified.test.ts`, `mechanical-simplified-commandmanager.test.ts`.
`mechanical-domain.test.ts` updates the ENDTRIM assertions to the syntax-layer
contract and the tray fixture. `mechanical-entrypoints.test.ts` distinct
real-command count does not decrease (the new row is a chrome-local action, not
a new command).

## i18n

Added 50 paired keys to both `crates/cad-ui-core/i18n/en.json` and
`zh-CN.json`: `weldment.item.tab`, `weldment.panel.title`, panel hint,
no-document copy, six section headings/hints/labels/apply keys, profile catalog
copy and labels, seven command invalid keys, generic `weldment.panel.invalid`,
and `weldment.panel.invalid.profile_name`. Key sets are identical.

## Files

Modified:

- `apps/desktop-ui/src/domains/mechanical/weldment.ts`
- `apps/desktop-ui/src/domains/mechanical/ribbon.ts`
- `apps/desktop-ui/src/domains/mechanical/tray.ts`
- `apps/desktop-ui/src/chrome/panel-actions.ts`
- `apps/desktop-ui/src/ribbon/actions.ts`
- `apps/desktop-ui/src/domains/ui/slots.ts`
- `apps/desktop-ui/src/domains/ui/tray-body.tsx`
- `apps/desktop-ui/src/domains/ui/registry.ts`
- `crates/cad-ui-core/i18n/en.json`
- `crates/cad-ui-core/i18n/zh-CN.json`
- `apps/desktop-ui/test/fixtures/mechanical-2024.json`
- `apps/desktop-ui/test/mechanical-domain.test.ts`
- `apps/desktop-ui/test/mechanical-help-center.test.ts`
- `apps/desktop-ui/test/mechanical-help-simplified.test.ts`
- `apps/desktop-ui/test/mechanical-simplified-commandmanager.test.ts`
- `apps/desktop-ui/test/mechanical-insert-component.test.ts` (the round-98
  "insert panel is last" assertion now keeps `assembly.insert` in append order
  before the appended weldment row)

Added:

- `apps/desktop-ui/src/domains/mechanical/WeldmentPanel.tsx`
- `apps/desktop-ui/src/domains/mechanical/mechanical-weldment-panel.css`
- `apps/desktop-ui/test/mechanical-weldment-panel.test.ts`

## Main-controller verification commands

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r103-weldmentpanel
(cd apps/desktop-ui && node --test \
  test/mechanical-weldment-panel.test.ts \
  test/mechanical-domain.test.ts \
  test/mechanical-help-center.test.ts \
  test/mechanical-help-simplified.test.ts \
  test/mechanical-simplified-commandmanager.test.ts \
  test/mechanical-entrypoints.test.ts \
  test/domain-ribbon-placement.test.ts \
  test/mechanical-manager-chrome.test.ts \
  test/mechanical-insert-component.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

All of the above are **NOT RUN** in this lane.

## Risks

- `endTrimCommand` now accepts any finite positive angle (including `< 1` and
  `> 60`) so the host's range refusal reaches the user verbatim; existing
  non-panel callers now dispatch those values instead of blocking locally.
- New `fieldset disabled` sections and the panel's CSS have no runtime/browser
  or screenshot verification in this lane.
- The Features row appears in both the full Features tab and the Simplified
  part Features tab because the tab object is shared; Help Center counts were
  updated accordingly.
- No TypeScript/test/build execution was performed here; syntax and assertions
  are unverified until the main controller runs the commands above.
