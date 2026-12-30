# BIM round 36 screenshot (2026-12-30)

Probe: `scripts/lib/linux-bim/r36-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-mullionh.png` | BIM tray 竖梃 panel opened; orientation select options `[竖直, 水平]`; switched to `horizontal` (`orientationValue=horizontal`), field labels become 方向/X/Y/Z/长度/高度/深度/名称（可选） with 7 inputs; filled `0,0,2,5,0.5,0.25,Rail`, create enabled (`createDisabled=false`) and clicked; entityCount 4→5; no alert/error |

Log read-back: `cad command rejected` count 0; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
