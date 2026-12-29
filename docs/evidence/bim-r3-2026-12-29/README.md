# BIM round 3 screenshots (2026-12-29)

Probe: `scripts/lib/linux-bim/r3-evidence.js` (synthetic IPC + synthetic DOM
clicks on the real WebView — not an OS mouse/keyboard). The runner prepended
`window.__YACR_R3_TAB = "钢"` / `"系统"`; the default is `钢`.
Capture driver: `scripts/capture-full.sh --no-build` (app-owned
`cad_capture_full`, never a system screenshot tool). Real Linux Wayland session,
Vulkan adapter Quadro P620 (`device_type=discrete_gpu`).

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`. The probe switches the
document to `bim` and runs the typed R3 commands through the ordinary
`cad_command` wire: `PLATE 0 0 4 2 0.25 Plate A`, `BOLTS 0 0 4 0 1 0.5 1 3 Bolt row`,
`WELDS 0 0 0 2 0 0 0.5 Weld A`, `DUCT 0 6 0 2 6 0 0.4 0.2 D1`,
`DUCT 2 6 0 4 6 0 0.4 0.2 D2`, `PIPE 0 8 0 3 8 0 0.2 P1`,
`MECHANICALEQUIPMENT 10 6 1 1 1 AHU 1`, then the read-only `SYSTEMBROWSER` and
`CHECKSYSTEMS`. It then clicks the `钢` or `系统` ribbon tab and runs
`ZOOM EXTENTS` before the capture.

| File | State shown |
|---|---|
| `01-steel-tab.png` | 钢 tab: 制作图元 panel with 板 (PLATE), 螺栓 (BOLTS), 焊缝 (WELDS) live; 连接/修改器/参数化切割/工作平面 rows stay disabled with their pending sentence |
| `02-systems-tab.png` | 系统 tab: 系统检查 panel with 系统浏览器 (SYSTEMBROWSER) and 检查系统 (CHECKSYSTEMS) live |

Log read-back facts: `entityBefore=4` → `entityAfter=16` (PLATE 1 + BOLTS 6 +
WELDS 1 + DUCT 2 + PIPE 1 + equipment 1 = 12 new entities); all 9 commands
returned `{"accepted":true}`, `cad command rejected` count is 0 in both logs;
`clickedTab` / `activeTab` is `钢` and `系统` respectively with `done:true`.
The systems-tab ribbon text includes `系统浏览器` and `检查系统`; the steel-tab
text includes `板`/`螺栓`/`焊缝` under 制作图元. These PNGs are layout/behaviour
evidence only: no pixel diff, shading or performance claim is made. The system
reports are command-line diagnostics (visible in the command log), not a docked
System Browser window.
