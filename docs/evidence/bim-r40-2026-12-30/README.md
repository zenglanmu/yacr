# UI round 40 screenshot (2026-12-30)

Probe: `scripts/lib/linux-bim/r40-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; cad2d profile
(shared properties palette).

| File | State shown |
|---|---|
| `01-properties.png` | After SELECTALL (4 lines selected) and clicking 功能区 属性: shared properties palette is open (`palettePresent=true`, rowCount=10); row labels/titles 颜色/图层/线型/线宽/透明度/对象 ID/句柄/类型/空间/绘制顺序; mixed placeholders for 对象 ID/句柄/绘制顺序; 类型 AcDbLine, 空间 model, 长度 1.000000; select/input titles include ByLayer / 0 (0); left panel shows 已选 4 with 常规/几何 groups |

Log read-back: `cad command rejected` count 0; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
