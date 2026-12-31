# UI round 37 screenshot (2026-12-30)

Probe: `scripts/lib/linux-bim/r37-evidence.js` (synthetic IPC + synthetic DOM
event in the real WebView — not an OS mouse/keyboard). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-viewcube-menu.png` | A synthetic `contextmenu` on `.viewcube` (rect x=1722 y=217 w=128 h=128) opens `.context-menu` (`role=menu`): items 主页（等轴测）/俯视/仰视/前视/后视/左视/右视/等轴测/二维 / 三维/投影 (10 items, separators and icons, inside the viewport) |

Log read-back: `cad command rejected` count 0; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
