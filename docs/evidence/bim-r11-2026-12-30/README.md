# BIM round 11 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r11-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R11_MODE` (`ui` / `objects`). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-ui.png` | Project Browser single-tree roots (视图/图例/明细表/图纸/…, no text tab strip; `treeItemCount=11`), live view scale control (`1:1` select), and after `WORKSETS Main Model` the status bar readout shows 工作集: Main Model (`activeWorkset="Main Model"`) |
| `02-objects.png` | After `LEVEL 0 "Level 1"`, `LOADFAMILY …/synthetic-family.rfa`, `SCHEDULE 0 0`, `LEGEND 20 0`, `FIT`: schedule grid and legend table (title/swatches/entries) plus Level text; entityCount=23, bimFamilies=1 |

Log read-back: `cad command rejected` count 0 in both logs; `done:true`;
`01` `activeWorkset="Main Model"`; `02` all five commands ack
`{"accepted":true}`. Layout/behaviour evidence only: no pixel diff, real
SolidCore boolean or performance claim.
