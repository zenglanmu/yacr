# Drawing/UI round 32 screenshot (2026-12-30)

Probe: `scripts/lib/linux-bim/r32-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-titlefields.png` | After `PROJECTINFO SET name Pump Station 2`, `PROJECTINFO SET author Jane Q. Public`, `MAKEDRAWING`, opening 管理 → 标题栏与尺寸: panel shows five fields 标题/图号/比例/项目名称/作者 with values `YACR DRAWING` / `SHEET 2/2` / `SCALE 1:0.01` / `Pump Station 2` / `Jane Q. Public`; titleFields projection includes project= Pump Station 2, author= Jane Q. Public; the lower-right title block shows Jane Q. Public (Author) and Pump Station 2 (Project) |

Log read-back: `cad command rejected` count 0; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
