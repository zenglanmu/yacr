# BIM round 23 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r23-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R23_MODE` (`legendui` / `familymanage` / `propsgroups` /
`viewtemplate`). Capture driver: `scripts/capture-full.sh --no-build`
(app-owned `cad_capture_full`, never a system screenshot tool). Linux Wayland +
Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-legendui.png` | After `LOADFAMILY synthetic-family.rfa`, `LEGEND 0 0 Types`, `FIT`: 分析 → 放置表格 panel shows the 图例名称 / 刷新图例 group (`legendGroupPresent=true`) |
| `02-familymanage.png` | BIM tray 族 panel new 类型管理 section; set Family A / Type A / new Type C and press 重命名类型; host `bimFamilies` types become `["Type B","Type C"]`, managePresent=true, commands rejected=0 |
| `03-propsgroups.png` | After erase + `KEYNOTE 1 2 A1` + `SELECTALL`: Properties shows `Identity Data` pset header above its parameter rows (`psetTitles=["Identity Data"]`) |
| `04-viewtemplate.png` | `SCOPEBOX`, `VIEWFILTER ADD Boxes scope_box PARAM Name Zone`, `VIEWFILTER APPLY Boxes`, `DETAIL FINE`, `VSCURRENT WIREFRAME`, `VIEWTEMPLATE SAVE FinePlan`; then `DETAIL COARSE`, `VSCURRENT SHADED`, `VIEWFILTER CLEAR`; `VIEWTEMPLATE APPLY FinePlan` accepted and restores detailLevel=fine, visualStyle=WIREFRAME, activeViewFilters=["Boxes"] (view bar shows 精细/线框) |

Log read-back: `cad command rejected` count 0 in all four logs; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
