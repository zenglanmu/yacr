# BIM round 8 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r8-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R8_MODE` (`filter` / `colorscheme`). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-filter.png` | BIM status bar shows the 选择过滤器 item; clicking it opens the existing 对象选择过滤器 dialog (FILTER) |
| `02-colorscheme.png` | 建筑 tab → 颜色方案 opens the 颜色方案 tray panel (规则名称/最小面积/最大面积/颜色 #RRGGBB/应用; Small 0 10 #3C6E9A); the COLORSCHEME command was accepted by the host |

Log read-back: `cad command rejected` count 0 in both logs; `done:true`;
`01` `clickedStatusItem=true`, `filterDialogPresent=true`;
`02` `clickedButton=颜色方案`, `colorPanelPresent=true`, `clickedApply=true`,
`commandAck` contains `"accepted":true`. Layout/behaviour evidence only: no
pixel diff, real plate geometry or performance claim.
