# UI round 44 screenshot (2026-12-30)

Probe: `scripts/lib/linux-bim/r44-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool; needs WAYLAND_DISPLAY=wayland-0 with
XDG_RUNTIME_DIR=/run/user/1000). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; cad2d profile.

| File | State shown |
|---|---|
| `01-toolpalettes.png` | TOOLPALETTES via command line opens the floating 工具选项板 (panelPresent=true, role=dialog); tab 块; empty state 本图纸没有块。; buttons 块; panel shows title 工具选项板 with icon/settings/close buttons, 块 tab and empty state |

Log read-back: `cad command rejected` count 0; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
