# Drawing/UI round 34 screenshot (2026-12-30)

Probe: `scripts/lib/linux-bim/r34-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-titlefields8.png` | After PROJECTINFO SET name Pump Station 2 / number PS-2026-001 / client Acme Engineering / issue_date 2026-12-30 / author Jane Q. Public and MAKEDRAWING, opening 管理 → 标题栏与尺寸: panel shows eight fields 标题/图号/比例/项目名称/作者/项目编号/客户名称/发布日期 with values `YACR DRAWING` / `SHEET 2/2` / `SCALE 1:0.01` / `Pump Station 2` / `Jane Q. Public` / `PS-2026-001` / `Acme Engineering` / `2026-12-30`; titleFields projection has 8 entries; the lower-right title block shows PS-2026-001 and 2026-12-30 (upper row), YACR DRAWING/SHEET 2/2, Acme Engineering/Jane Q. Public, SCALE 1:0.01/Pump Station 2 in the 2×2 cells without overlap |

Log read-back: `cad command rejected` count 0; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
