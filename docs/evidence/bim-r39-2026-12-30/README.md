# UI round 39 screenshot (2026-12-30)

Probe: `scripts/lib/linux-bim/r39-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; cad2d profile
(QuickCalc is a shared dialog).

| File | State shown |
|---|---|
| `01-quickcalc.png` | QUICKCALC opened via the command line; expression `2+3*4` preview `= 14`; Enter sets the display to `14` and adds history `2+3*4= 14`; right-side 快速计算器 shows title/toolbar/expression row with preview/main display 14/内存为空/基本计算器模式/number pad/科学/单位换算 |

Log read-back: `cad command rejected` count 0; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
