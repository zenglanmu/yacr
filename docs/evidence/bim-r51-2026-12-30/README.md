# BIM round 51 screenshot (2026-12-30)

Probe: `scripts/lib/linux-bim/r51-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool; needs WAYLAND_DISPLAY=wayland-0 with
XDG_RUNTIME_DIR=/run/user/1000). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-curtainbyface.png` | BIM tray More → 按面幕墙 (moreFound/panelPresent=true): 5 inputs 间距/宽度/深度/嵌板厚度/名称（可选）; hint “先在模型中选择一个平面面，再输入间距、竖梃宽度、深度与可选嵌板厚度以创建按面幕墙网格。”; filled `1,0.1,0.2,0.05,Lobby`, create button 创建按面幕墙 enabled; not clicked (no selected face, avoids host refusal) |

Log read-back: `cad command rejected` count 0; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
