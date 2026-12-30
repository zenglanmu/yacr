# BIM round 26 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r26-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R26_MODE` (`assembly` / `psetcollapse` / `backstage`). Capture
driver: `scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`,
never a system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-assembly.png` | After erase + `KEYNOTE 1 2 A1` + `SELECTALL`: BIM tray 装配 panel opened (`panelPresent=true`); name `Tower A` and Create enabled (`createDisabled=false`), clicked to create; entityCount=2 (source KEYNOTE + assembly marker TEXT); marker text `Tower A` visible (overlapping A1) |
| `02-psetcollapse.png` | Properties `Identity Data` pset header clicked: `expandedBefore=["true"]` → `expandedAfter=["false"]`; its parameter rows are not rendered (visible row count 23), header still shows Identity Data |
| `03-backstage.png` | 文件 → 最近打开: backstage present with 10 nav items, heading 最近打开 (信息 page heading 文件信息), real recent file list (10 entries with path/type/last opened); no rejections |

Log read-back: `cad command rejected` count 0 in all three logs; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
