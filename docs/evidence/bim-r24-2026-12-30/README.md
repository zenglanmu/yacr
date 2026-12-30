# BIM round 24 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r24-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R24_MODE` (`props` / `manage` / `roomtag` / `sheet`). Capture
driver: `scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`,
never a system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-props.png` | After erase + `KEYNOTE 1 2 A1` + `SELECTALL`: Properties shows `Identity Data` pset header and rows `Category`/`Name`/`Key`/`Text` without the `Identity Data.` prefix (full label kept in title); rowLabels include the stripped names |
| `02-manage.png` | Manage tab ribbon shows concise labels 清理未使用项 / 标注样式 / 系统变量 / 块定义列表 (no command suffix); `truncated=[]` (no button with scrollWidth > clientWidth); full labels visible |
| `03-roomtag.png` | 注释 → 注释工具 panel with nine groups; last group reads 房间标记 XY 名称 应用 (`groups=9`) |
| `04-sheet.png` | 管理 → 图纸 panel: format label `white-space: nowrap`, 10 format buttons in a 5-column two-row grid (52.19px × 5), row action buttons height 22px |

Log read-back: `cad command rejected` count 0 in all four logs; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
