# UI round 46 screenshot (2026-12-30)

Probe: `scripts/lib/linux-bim/r46-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool; needs WAYLAND_DISPLAY=wayland-0 with
XDG_RUNTIME_DIR=/run/user/1000). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; cad2d profile.

| File | State shown |
|---|---|
| `01-plot.png` | PLOT via command line opens 打印 - 模型 (dialogPresent=true, paperPreview=1, svg=1 with the 210×297 paper preview); buttons 添加…/特性…/PDF 选项…/预览…/应用到布局/确定/取消/帮助; page setup/printer/paper size/shaded viewport/plot options visible |

Log read-back: `cad command rejected` count 0; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
