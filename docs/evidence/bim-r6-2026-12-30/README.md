# BIM round 6 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r6-evidence.js` (synthetic IPC + synthetic DOM
clicks on the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R6_MODE` (`icons` / `workplane` / `cover`). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-icons.png` | Architecture tab with the original colorful BIM tool icons (wall, door, window, stair, ramp, railing, model line, floor, ceiling, roof, opening, room, area, color scheme, level, grid, reference plane, and the standard modify tools) |
| `02-workplane.png` | `WORKPLANESET Z 0` then `WORKPLANESHOW ON`: the work-plane grid overlay is drawn in the drawing area; status `ucs.workPlaneVisible=true`, overlay SVG present |
| `03-cover.png` | Structure tab shows colored structure icons; clicking the 保护层 ribbon row opens the 保护层 tray panel (cover thickness input 30, name, apply) |

Log read-back: `cad command rejected` count 0 in all three logs; `done:true`;
`01` `coloredIcons=44` (colored SVG elements in visible ribbon buttons);
`02` `workPlaneVisible=true`, `overlay=true`, `overlaySvg=1`;
`03` `clickedTab=结构`, `coverPanelPresent=true`. Layout/behaviour evidence
only: no pixel diff, shading or performance claim.
