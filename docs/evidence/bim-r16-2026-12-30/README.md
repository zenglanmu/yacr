# BIM round 16 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r16-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R16_MODE` (`globalparams` / `annotationtools` / `geometry`).
Capture driver: `scripts/capture-full.sh --no-build` (app-owned
`cad_capture_full`, never a system screenshot tool). Linux Wayland + Vulkan
adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-globalparams.png` | After `GLOBALPARAM ADD Width 2+3` / `GLOBALPARAM ADD Half Width/2`, 管理 → 全局参数 panel listing `Half = 2.5`, `Width = 5` (`globalParameters=["Half = 2.5","Width = 5"]`, `panelPresent=true`) |
| `02-annotationtools.png` | 注释 tab → 注释工具 panel with Room Separator / Area Boundary / Property Line / Keynote field groups (`panelPresent=true`) |
| `03-geometry.png` | After `SCOPEBOX 0 0 4 3 Zone`, `SECTIONBOX 1 1 0 4 4 3`, `SCOPECROP Zone`, `ROOMTAG 2 2 Office 101`, `KEYNOTE 3 3 A1`, `FIT`: cropped 2D plan view and annotation tag visible; entityCount=24; `viewRangeCrop={minX:0,minY:0,maxX:4,maxY:3}`; all six commands ack `{"accepted":true}` |

Log read-back: `cad command rejected` count 0 in all three logs; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
