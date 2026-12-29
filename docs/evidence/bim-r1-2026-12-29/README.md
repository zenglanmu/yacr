# BIM round 1 screenshots (2026-12-29)

Probe: `scripts/lib/linux-bim/r1-evidence.js` (synthetic IPC through the real
WebView — not an OS mouse/keyboard). Capture driver: `scripts/capture-full.sh`
(app-owned `cad_capture_full`, WebView snapshot + CAD readback, never a system
screenshot tool). Real Linux Wayland session, Vulkan adapter Quadro P620
(`device_type=discrete_gpu`).

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`. The probe switches the
document to the `bim` domain, runs 14 round-1 typed commands through the
ordinary `cad_command` wire, selects the created wall (`AcDb3dSolid #5`), fits
the view, then optionally clicks one ribbon tab / one project-browser tab /
switches to 3D.

| File | State shown |
|---|---|
| `01-architecture.png` | 建筑 tab: 栏杆 live in 循环; options bar shows `修改 \| wall` + 属性; project browser on the 视图 tab with the 8 fixed tabs |
| `02-structure.png` | 结构 tab: 桁架, 墙基础/桩基础, 钢筋/钢筋集 live; 保护层/连接 still pending |
| `03-systems.png` | 系统 tab: 风管管件, 机械设备, 管道管件, 卫浴装置, 电气设备, 灯具 live; HVAC 分区/系统浏览器/检查系统 still pending |
| `04-annotate.png` | 注释 tab: 标记/符号 live; 材质标记 and 颜色填充图例 still pending |
| `05-3d.png` | 结构 tab + 3D isometric view of the created scene (wall selected, truss, railing, foundations, rebar set, equipment boxes, pipe elbow, symbol) |

Log read-back facts (all five runs): `entityBefore=4`, `entityAfter=42`, every
command answered `{"accepted":true}`, `optionsBarPresent=true`,
`optionsBarTitle="修改 | wall"`, and the clicked tabs were 建筑 / 结构 / 系统 /
注释 / (结构 + 3D). See `docs/validation-bim-r1-2026-12-29.md` for the full
command/test record. These PNGs are layout/behaviour evidence only: no pixel
diff, shading or performance claim is made.
