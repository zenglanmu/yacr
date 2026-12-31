# BIM round 45 screenshot (2026-12-30)

Probe: `scripts/lib/linux-bim/r45-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool; needs WAYLAND_DISPLAY=wayland-0 with
XDG_RUNTIME_DIR=/run/user/1000). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-curtaingrid.png` | BIM tray More → 幕墙网格 (moreFound=true, panelPresent=true): 8 inputs X/Y/Z/宽度/高度/间距/竖梃/深度; filled `0,0,0,4,3,2,0.1,0.2`, create enabled (`createDisabled=false`) and clicked; entityCount 4→10 (6 grid frames: 3 vertical + 3 horizontal); no alert/error |

Log read-back: `cad command rejected` count 0; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
