# BIM round 31 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r31-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R31_MODE` (`mullion` / `massing`). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-mullion.png` | BIM tray 竖梃 panel opened (`panelPresent=true`, 7 inputs X/Y/Z/高度/宽度/深度/名称（可选）); filled `0,0,0,3,1,0.5,Post` and Create enabled (`createDisabled=false`), clicked; entityCount 4→5 (new mullion solid visible in projection); no alert/error |
| `02-massing.png` | 体量和场地 → 按面建模 panel: buttons include 墙（按面）/屋顶（按面）/幕墙（按面）/竖梃 (`mullionRowFound=true`); `truncated=[]`; compact layout |

Log read-back: `cad command rejected` count 0 in both logs; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
