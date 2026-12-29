# BIM round 7 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r7-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R7_MODE` (`phasing` / `loadfamily`). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-phasing.png` | 管理 tab → 阶段 opens the phasing panel (设置或新增项目阶段…, 阶段名称, 应用); `PHASING New Construction` accepted on the host command wire |
| `02-loadfamily.png` | 插入 tab → 载入族 opens the load-family panel; the probe fills `fixtures/rvt/synthetic-family.rfa`, clicks 载入族, and the status bar shows `LOADFAMILY: loaded family metadata from …`; `bimFamilies` grows 0 → 1 (`Family A`) |

Log read-back: `cad command rejected` count 0 in both logs; `done:true`;
`01` `clickedTab=管理`, `clickedButton=阶段`, `phasingPanelPresent=true`,
commands `[{"command":"PHASING New Construction","ack":"{\"accepted\":true}"}]`;
`02` `clickedTab=插入`, `clickedButton=载入族`, `loadFamilyPanelPresent=true`,
`clickedLoad=true`, `familiesBefore=0`, `familiesAfter=1`,
`familyNames=["Family A"]`. Layout/behaviour evidence only: no pixel diff,
real family geometry or performance claim.
