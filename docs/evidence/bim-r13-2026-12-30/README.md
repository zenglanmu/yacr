# BIM round 13 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r13-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R13_MODE` (`main` / `templates` / `openingtools` / `placement`).
Capture driver: `scripts/capture-full.sh --no-build` (app-owned
`cad_capture_full`, never a system screenshot tool). Linux Wayland + Vulkan
adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-main.png` | Architecture tab with all 166 color icons (`coloredInline=100`), Project Browser 8-button icon filter row (全部 active), ViewCube and right navigation bar styling (`viewcube=true`, `navdock=true`) |
| `02-templates.png` | After `VIEWTEMPLATE SAVE Plan`, 管理 → 视图样板 opens the panel listing `Plan` (`viewTemplates=["Plan"]`, `panelPresent=true`) with name/save/apply/delete controls |
| `03-openingtools.png` | 建筑 → 模型 → 洞口工具 opens the three-section panel (wall/slab/freestanding opening fields, host/ shape selects, apply buttons; 13 numeric inputs) |
| `04-placement.png` | 分析 → 明细表 → 放置表格 opens the panel with X/Y/title inputs and 放置明细表/放置图例 buttons |

Log read-back: `cad command rejected` count 0 in all four logs; `done:true`;
`01` `filterButtons` eight entries with correct `aria-pressed`;
`02` `clickedTab=管理`, `clickedButton=视图样板`, `templates=["Plan"]`;
`03` `clickedButton=洞口工具`, `panelPresent=true`;
`04` `clickedTab=分析`, `clickedButton=放置表格`, `panelPresent=true`.
Layout/behaviour evidence only: no pixel diff, real RVT geometry or performance
claim.
