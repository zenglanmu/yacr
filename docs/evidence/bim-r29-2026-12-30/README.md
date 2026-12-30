# BIM round 29 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r29-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R29_MODE` (`units` / `tools` / `families`). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-units.png` | 管理 → 项目单位 opens the 图形单位 dialog (`dialogPresent=true`, role=dialog, aria-modal=true, activeInside=true): length/angle/insertion scale/sample output/lighting and OK/Cancel/Direction/Help; initial focus inside the dialog |
| `02-tools.png` | 注释 → 注释工具 panel (`panelPresent=true`, 9 groups, 31 inputs); after the audit fix all sampled input heights are 22px and `title` carries the real field labels (起点 X/起点 Y/终点 X/终点 Y/…); groups visible include room separator/area boundary/property line/keynote/keynote leader/spot coordinate/area tag/space tag/room tag |
| `03-families.png` | After `LOADFAMILY synthetic-family.rfa`, BIM tray 族 panel: input titles are 族/类型/参数/值/新类型名称; Family A type list with parameter edit/type management sections visible |

Log read-back: `cad command rejected` count 0 in all three logs; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
