# BIM round 25 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r25-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R25_MODE` (`projectinfo` / `architecture` / `viewbar` / `dock`).
Capture driver: `scripts/capture-full.sh --no-build` (app-owned
`cad_capture_full`, never a system screenshot tool). Linux Wayland + Vulkan
adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-projectinfo.png` | 管理 → 项目设置 → 项目信息 panel; choose name/number/issue_date and Apply: host `projectInfo={"name":"Demo Project","number":"A-101","issueDate":"2026-12-30"}`; current list shows 项目名称 Demo Project / 项目编号 A-101 / 发布日期 2026-12-30, other rows 尚未设置 |
| `02-architecture.png` | Architecture tab after the 50px large-tile fit change: all buttons visible, DOM `truncated=[]` (no label with scrollWidth > clientWidth) |
| `03-viewbar.png` | After `SCOPEBOX 0 0 4 3 Zone` and `VSCURRENT WIREFRAME`: View Control Bar present; controls carry aria-label/title/disabled (scale/detail/style selects, cut input, shadows/hide/isolate buttons) |
| `04-dock.png` | 管理 → 基准与范围 focus: tray More strip scrolled to the panel (`scrollTop=575, scrollHeight=1306, clientHeight=273`), only 基准与范围 open (`openSummaries=["基准与范围"]`), body visible without pushing the dock out |

Log read-back: `cad command rejected` count 0 in all four logs; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
