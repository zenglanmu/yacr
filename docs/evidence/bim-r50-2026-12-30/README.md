# BIM round 50 screenshot (2026-12-30)

Probe: `scripts/lib/linux-bim/r50-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool; needs WAYLAND_DISPLAY=wayland-0 with
XDG_RUNTIME_DIR=/run/user/1000). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-panelmaterial.png` | BIM tray More → 幕墙网格 (panelPresent=true): 13 inputs including 嵌板厚度/网格线 X 偏移/网格线 Z 偏移/嵌板材料（可选）/组名称（可选）; filled `0,0,0,4,3,2,0.1,0.2,0.04,0,1.5,4,0.5,2.5,3,Glass A,Corner A`, create enabled and clicked; entityCount 4→14 (3 vertical + 3 horizontal + 4 panels with Material Glass A, Group Corner A); no alert/error; group name/create button require scrolling |

Log read-back: `cad command rejected` count 0; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
