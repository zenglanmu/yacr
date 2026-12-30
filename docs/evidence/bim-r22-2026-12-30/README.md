# BIM round 22 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r22-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R22_MODE` (`filters` / `sheets` / `legend`). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-filters.png` | After `SCOPEBOX 0 0 4 3 Zone`, `VIEWFILTER ADD Boxes scope_box PARAM Name Zone`, `VIEWFILTER APPLY Boxes`: 管理 → 视图过滤器 panel marks `Boxes` active (`is-active` left bar/tint/dot), `activeViewFilters=["Boxes"]` |
| `02-sheets.png` | In BIM domain command line `NEWSHEET A3` and `DRAWTITLE TITLE MAIN` are accepted (shared commands); 管理 → 图纸 panel shows 2 sheets, 10 format buttons (A4 active / new A3 Sheet1), Layout1/Sheet1 rows, and Sheet1's title block `MAIN / SHEET 2/2 / SCALE 1:1`; BIM-sheet styles applied |
| `03-legend.png` | After `LOADFAMILY synthetic-family.rfa`, `LEGEND 0 0 Types`, `LEGENDREFRESH Legend 1`, `FIT`: legend `Types` rebuilt with `Family A: Type A` / `Family A: Type B`; entityCount=9; all commands accepted |

Log read-back: `cad command rejected` count 0 in all three logs; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
