# BIM round 27 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r27-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R27_MODE` (`assembly` / `filters` / `sheets`). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-assembly.png` | After erase + `KEYNOTE 1 2 A1` + `SELECTALL`: 装配 panel create `Tower A`; list row shows `Tower A` + `1 个成员` + `删除装配` (`deleteButtons=1`); host `assemblies=[{"name":"Tower A","memberCount":1}]` |
| `02-filters.png` | Clicking status-bar 选择过滤器 opens the object selection filters dialog (`dialogPresent=true`, 2 listboxes, 18 options) with real filter-item/property/named-filter/expression controls |
| `03-sheets.png` | 管理 → 图纸: row action titles 重命名图纸/复制图纸/删除图纸; clicking delete opens confirmation (`confirmPresent=true`, “点勾删除该图纸及其图纸几何，点叉取消。”), confirmation button titles `删除图纸 Layout1` / `取消` |

Log read-back: `cad command rejected` count 0 in all three logs; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
