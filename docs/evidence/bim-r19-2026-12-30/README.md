# BIM round 19 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r19-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R19_MODE` (`detail` / `propertiestype` / `annotationtools` /
`backstagerecent`). Capture driver: `scripts/capture-full.sh --no-build`
(app-owned `cad_capture_full`, never a system screenshot tool). Linux Wayland
+ Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-detail.png` | After `DETAIL COARSE`: View Control Bar detail `<select>` shows 粗略 with options 粗略/中等/精细 (`detailSelect={value:"coarse",disabled:false,...}`), `cad_status.detailLevel="coarse"`; Properties type section shows the updated hint copy |
| `02-propertiestype.png` | After erasing lines, `LOADFAMILY synthetic-family.rfa`, `KEYNOTE 1 2 A1`, `SELECTALL`, `SETTYPE "Family A" "Type A"`: Properties 类型属性 shows `Family A: Type A` and parameter row `W / 800.00` (`typeParamsPresent=true`, `typeParamsText="W800.00"`) |
| `03-annotationtools.png` | 注释 → 注释工具 panel with six groups including 带引线注释标记 (X/Y/偏移 X/偏移 Y/键) and 坐标符号 (X/Y); `groups=6` |
| `04-backstagerecent.png` | 文件 → 最近打开 page lists real recent files (name / type / last opened) with the 10-item nav (文件信息/最近打开/新建/打开图纸/保存/另存为.../导出…/出图/关闭图纸/选项) |

Log read-back: `cad command rejected` count 0 in all four logs; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
