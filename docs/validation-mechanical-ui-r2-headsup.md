# Mechanical UI r2 — heads-up view toolbar order and groups

Scope: the mechanical domain's floating heads-up view toolbar only. Reordered the
existing real commands to the SolidWorks 2026 reference groups and moved the
group dividers from a child-position CSS rule to explicit separator elements.
No new command, IPC, storage, i18n, Rust or shared-stylesheet change.

Reference images: `docs/reference/solidworks-2026/heads-up-view-toolbar.png`
(373×20) and `docs/reference/solidworks-2026/ui-overview.png`. The visible
reference order is fit, zoom-to-area, previous, section, view orientation,
display style, hide/show, appearance, scene, view settings. This build keeps
only rows with an existing real token; the reference-only rows stay absent.

## Resulting rows

| # | Id | Group | Token | Source |
|---|---|---|---|---|
| 1 | `mechanical.headsup.fit` | `zoom` | `FIT` (command) | existing |
| 2 | `mechanical.headsup.previous` | `zoom` | `VIEWBACK` (command) | existing |
| 3 | `mechanical.headsup.section` | `section` | `SECTIONPLANE` (command) | existing |
| 4 | `mechanical.headsup.isometric` | `orientation` | `isometric` (standard view) | existing |
| 5 | `mechanical.headsup.style` | `orientation` | `VSCURRENT` (command) | existing |
| 6 | `mechanical.headsup.orbit` | `navigation` | `ORBIT` (command) | existing |
| 7 | `mechanical.headsup.pan` | `navigation` | `PAN` (command) | existing |
| 8 | `mechanical.headsup.zoomin` | `navigation` | `ZOOMIN` (command) | existing |
| 9 | `mechanical.headsup.zoomout` | `navigation` | `ZOOMOUT` (command) | existing |

Group order: `zoom` → `section` → `orientation` → `navigation`.
`orbit`/`pan`/`zoomin`/`zoomout` remain at the end as this build's navigation
supplement.

`ZOOM WINDOW` (the reference's zoom-to-area slot) was **not** added: just
reordering existing rows avoids widening the mechanical surface. The command is
a real typed argument form of the shared `ZOOM` selector
(`ARGUMENT_COMMANDS.ZOOM` accepts `WINDOW`; `commandOwnerDomains('ZOOM WINDOW')`
is empty, so the mechanical domain admits it), and it is already surfaced by the
shared View navigate panel, so adding it later needs no new command or backend.
The host refuses `WINDOW` by name on a 3D view, which is why it is not assumed
to be a useful mechanical 3D row here.

## Files

- `apps/desktop-ui/src/domains/mechanical/headsup.ts`: added
  `HeadsUpGroup`, `group` on every row, `MECHANICAL_HEADSUP_GROUPS`, reordered
  rows, and the pure `headsupEntries` layout helper (buttons keep their id as
  key; separators use a distinct key).
- `apps/desktop-ui/src/domains/mechanical/HeadsUpToolbar.tsx`: renders one
  `<span className="sw-headsup__separator" role="separator" aria-hidden="true" />`
  at each group change; toolbar role, label, title, disabled gating, click
  handlers and dispatch path are unchanged.
- `apps/desktop-ui/src/domains/mechanical/mechanical-chrome.css`: scoped
  `.sw-headsup__separator` style; removed the `nth-child(4)` divider hack;
  button keeps 24×24 and resets inherited margin/shadow so the shared positional
  divider cannot leak through.
- `apps/desktop-ui/test/mechanical-headsup.test.ts` (new): one token per row,
  exact order and groups, duplicate ids, known commands/views and mechanical
  admission, unique separators only at boundaries, component source checks,
  scoped CSS checks, no new command/IPC/storage.

## Validation

Tests and build are run by the lead lane; this lane was instructed not to run
any test or build command.

- `npm test` (desktop UI, includes the new test): **NOT RUN** in this lane.
- `npm run build`: **NOT RUN** in this lane.
- Visual check of the toolbar in a real host (Xvfb/software or real GPU): **NOT RUN**.
  Separator spacing (1 px line, 16 px tall, 3 px side margins) and the 24 px
  button row are checked only by source/CSS rules, not by a rendered screenshot.
- Cross-platform (Windows/macOS/Android/Web): **NOT VERIFIED**; the change is
  shared React chrome but only Linux would be run first by the lead.

## Evidence boundary

The reference image has no per-icon official text; icon semantics come from the
reference analysis in `docs/solidworks-2026-ui-reference.md` §5 and remain
UNVERIFIED for the reference-only rows that were not added. No product
acceptance, GPU/pixel or real-device claim is made here.
