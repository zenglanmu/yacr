# BIM round 9 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r9-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R9_MODE` (`link` / `worksets`). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-link.png` | 插入 tab → 链接 IFC opens the 链接模型 panel; the probe fills `fixtures/ifc/synthetic-wall.ifc`, clicks 链接 IFC, and entityCount grows 4 → 6; the status bar shows `LINKIFC: linked model from /home/zenglanmu/...` |
| `02-worksets.png` | 协作 tab shows 工作集/同步/重新载入最新/链接 RVT 模型/链接 IFC 模型; the 工作集 panel is open with name `Main Model`, 分配给所选 checkbox and 应用/同步/重新载入最新 buttons; commit log records `WORKSETS` then `SYNC` |

Log read-back: `cad command rejected` count 0 in both logs; `done:true`;
`01` `clickedTab=插入`, `clickedButton=链接 IFC`, `linkPanelPresent=true`,
`clickedLink=true`, `entitiesBefore=4`, `entitiesAfter=6`;
`02` `clickedTab=协作`, `clickedButton=工作集`, `worksetsPanelPresent=true`,
`clickedApply=true`, `clickedSync=true`, `commitLog` contains `WORKSETS`/`SYNC`
with `code:null`. Layout/behaviour evidence only: no pixel diff, real RVT
geometry or performance claim.
