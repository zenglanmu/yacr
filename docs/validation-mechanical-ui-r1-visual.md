# Mechanical UI — visual chrome lane (r1)

Scope: the mechanical application domain's top chrome only. No command, router,
document state, i18n, Rust, or shared stylesheet change.

## Files

- `apps/desktop-ui/src/domains/mechanical/mechanical-chrome.css` (new)
- `apps/desktop-ui/src/domains/mechanical/register.ts` (one side-effect import line)
- `apps/desktop-ui/test/mechanical-chrome-style.test.ts` (new, source/contract checks only)

## Reference inspection

Official 2026 help pages were downloaded to `/tmp` for visual inspection only and
were not copied into application assets, tests, or the UI:

- `c_user_interface_overview.htm` → `tuq1753817643191.image` (421×512): menu row,
  quick-access row, CommandManager band, tabs **below** the band.
- `gub1753729216777.image` (499×113): CommandManager band has no footer caption
  text; icons + labels, vertical dividers, tabs directly below.

Sampled from the screenshots (light theme):

| Token | Value | Use |
|---|---|---|
| surface | `#f7f7f7` | menu row, CommandManager band, active tab |
| inactive tab | `#d4d4d4` | tab strip |
| strip rules | `#838383` | tab strip top/bottom and tab separators |
| panel divider | `#c6c6c6` | inset vertical rules between groups, heads-up frame |
| label ink | `#323232` | tab and tool labels |
| icon ink | `#36536f` | self-drawn `Icon` glyphs |

The reference images stay outside the repository. Icons are the existing
self-drawn `Icon` set; no bitmap was reproduced.

## CSS scope and geometry

- Every rule starts with `:root[data-domain="mechanical"]`; the band rules also
  require `.domain-ribbon--tabs-below` on the band root. `cad2d`, `bim` and
  `concept` are untouched.
- Local chrome tokens use the `--mech-*` prefix; shared theme tokens are not
  reassigned.
- The shared band and tab-row height tokens are not written by this stylesheet.
  The tab row keeps its inherited height and only gains border colours; the
  band root keeps its existing bottom border width and only makes that hairline
  transparent, because the strip now paints the region's lower edge. Internal
  panel padding, dividers, type and label layout change; the region's outer box
  does not.
- Inside the tabs-below scope the `.ribbon-panel__title` footer is hidden, as in
  the reference band (the mechanical ribbon definitions carry no panel launcher
  control, so nothing interactive is removed). The reclaimed height lets the
  large icon-over-label buttons and the three-row small buttons fit without
  growing the band.

## Test status

Per the lane instruction, no repo test/build command was run in this worktree.

| Command | Status |
|---|---|
| `node --test test/mechanical-chrome-style.test.ts` (from `apps/desktop-ui`) | NOT RUN |
| `npm test` (from `apps/desktop-ui`) | NOT RUN |
| `npm run build` (from `apps/desktop-ui`) | NOT RUN |

Suggested minimal check for the coordinator:

```bash
cd apps/desktop-ui && node --test test/mechanical-chrome-style.test.ts
```

Static checks done while authoring (not a substitute for the suite): selector
prefix scan, banned-word/asset scan, brace balance, and line count.

## Visual boundary

- No rendered screenshot or browser check was performed in this lane. Pixel
  matching to the official screenshots is not claimed.
- The tabs-below rules only apply once the structural lane provides the
  `.domain-ribbon--tabs-below` class and its band-then-tabs DOM order.
- Two reference details are intentionally not reproduced because they would
  need geometry or DOM outside this lane: the reference tab row is shorter than
  the shared row height (inherited unchanged), and the reference's separate
  quick-access row is a shared title-bar region, not part of this stylesheet.
