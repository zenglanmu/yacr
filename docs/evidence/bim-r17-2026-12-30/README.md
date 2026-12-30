# BIM round 17 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r17-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R17_MODE` (`backstage` / `viewfilterparam` / `annotations`).
Capture driver: `scripts/capture-full.sh --no-build` (app-owned
`cad_capture_full`, never a system screenshot tool). Linux Wayland + Vulkan
adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-backstage.png` | Clicking 文件 opens the Backstage overlay (`backstagePresent=true`); left nav 文件信息/新建/打开图纸/保存/另存为.../导出…/出图/关闭图纸/选项; right info page shows real document/entity/renderer fields |
| `02-viewfilterparam.png` | After `SCOPEBOX 0 0 4 3 Zone`, `VIEWFILTER ADD Boxes scope_box PARAM Name Zone`, `VIEWFILTER APPLY Boxes`: 管理 → 视图过滤器 panel with four inputs (name/category/parameter/value) and list `Boxes` (`viewFilters=["Boxes"]`) |
| `03-annotations.png` | After `KEYNOTELEADER 1 1 2 1 A1`, `SPOTELEVATION 5 2`, `FIT`: leadered keynote A1 and spot elevation 0.00 visible (text height 2.5 is large relative to model units, so the two texts overlap); entityCount=7; all three commands ack `{"accepted":true}` |

Log read-back: `cad command rejected` count 0 in all three logs; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
