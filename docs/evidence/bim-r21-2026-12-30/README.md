# BIM round 21 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r21-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R21_MODE` (`propedit` / `schedule` / `sheets` / `tags`).
Capture driver: `scripts/capture-full.sh --no-build` (app-owned
`cad_capture_full`, never a system screenshot tool). Linux Wayland + Vulkan
adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-propedit.png` | After erasing lines, `KEYNOTE 1 2 A1`, `SELECTALL`: Properties shows editable rows (8 edit inputs); changing `Identity Data.Key` A1 → A2 and committing yields host row `bim.pset.0.2 = A2` (`editable:true`), UI shows Key A2 / Text A1 |
| `02-schedule.png` | After `SCOPEBOX … ZoneA`, `SCHEDULE 5 5 Counts`, `SCOPEBOX … ZoneB`, `SCHEDULEREFRESH Schedule 1`, `FIT`: schedule table rebuilt in place showing `scope_box / 2`; entityCount=28; 分析 → 放置表格 panel shows 明细表名称 / 刷新明细表 group |
| `03-sheets.png` | 管理 → 项目设置 → 图纸 opens the shared drawing-sheets panel in the BIM tray (1 sheet, A4 format selector, format buttons, Layout1 row); “标题栏与尺寸” also present |
| `04-tags.png` | 注释 → 注释工具 panel with eight groups including 面积标记 and 空间标记 (X/Y/名称 + Apply) |

Log read-back: `cad command rejected` count 0 in all four logs; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
