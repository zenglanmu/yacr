# BIM round 2 screenshots (2026-12-29)

Probe: `scripts/lib/linux-bim/r2-evidence.js` (synthetic IPC + synthetic pointer
events on `.native-input` through the real WebView — not an OS mouse/keyboard).
Capture driver: `scripts/capture-full.sh` (app-owned `cad_capture_full`, never a
system screenshot tool). Real Linux Wayland session, Vulkan adapter Quadro P620
(`device_type=discrete_gpu`).

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`. The probe switches the
document to `bim`, runs the typed round-1 + round-2 commands (`WALL`, `RAILING`,
`TRUSS`, `BUILDINGPAD`, `CALLOUT`, `MECHANICALEQUIPMENT`), draws a closed
rectangle with the real `LINE` capture, binds its four LINE rows as
`ROOM`/`BIMZONE`/`HVACZONE`, writes `COLORFILLLEGEND 14 10 Legend`, selects the
wall (`AcDb3dSolid #5`) and optionally starts a real tool.

| File | State shown |
|---|---|
| `01-view-callout.png` | 视图 tab: 创建 panel with 详图索引 (CALLOUT) and 复制视图 (DUPLICATEVIEW) live; project browser 视图 tab lists the callout view `Detail A` (after the rectangle + room/zone/legend commands the entity count was 4→37 with no rejected command) |
| `02-massing.png` | 体量和场地 tab: 概念体量 (拉伸/旋转凸台/基体/扫掠/放样/内建体量 MASSINSITU live), 地形表面 (TOPOSURFACE live), 场地 (建筑地坪 BUILDINGPAD live; 拆分表面 still pending) |
| `03-annotate.png` | 注释 tab: 标记 (材质标记 MATERIALTAG live), 颜色填充 (颜色填充图例 COLORFILLLEGEND live) |
| `04-3d.png` | 结构 tab + 3D isometric view (simple scene: wall selected, truss, railing, building pad, equipment box) |
| `05-options-tool.png` | 建筑 tab with an active `CIRCLE` tool: the options bar shows `修改 \| wall` + real tool name 圆 + real parameters 圆半径 / 圆边数 + 属性/取消 (read-back `tool.key="draw.circle"`) |

Log read-back facts: `entityBefore=4`, `entityAfter=37` for the full probe run
(round-1 commands 19 entities, 4 rectangle LINEs, ROOM/BIMZONE/HVACZONE 2 each,
COLORFILLLEGEND 4), no `cad command rejected` lines, options bar present with
`修改 | wall`; the 05 run's tool state is `draw.circle` with the real `params`
block. These PNGs are layout/behaviour evidence only: no pixel diff, shading or
performance claim is made.
