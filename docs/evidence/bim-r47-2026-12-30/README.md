# BIM round 47 screenshot (2026-12-30)

Probe: `scripts/lib/linux-bim/r47-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool; needs WAYLAND_DISPLAY=wayland-0 with
XDG_RUNTIME_DIR=/run/user/1000). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-curtainpanel.png` | BIM tray More → 幕墙网格 (moreFound/panelPresent=true): 9 inputs including 嵌板厚度; hint mentions optional panel thickness; filled `0,0,0,4,3,2,0.1,0.2,0.04`, create enabled and clicked; entityCount 4→14 (6 frames: 3 vertical + 3 horizontal, plus 4 panels); no alert/error |

Log read-back: `cad command rejected` count 0; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
