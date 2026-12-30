# BIM round 20 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r20-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R20_MODE` (`style` / `typeedit` / `datum` / `areatag`).
Capture driver: `scripts/capture-full.sh --no-build` (app-owned
`cad_capture_full`, never a system screenshot tool). Linux Wayland + Vulkan
adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-style.png` | After `DETAIL FINE`, `VSCURRENT WIREFRAME`: View Control Bar visual-style `<select>` shows 线框 with options 线框/着色/X 射线 (`styleSelect={value:"WIREFRAME",disabled:false,...}`); detail `<select>` shows 精细; `visualStyle="WIREFRAME"`, `detailLevel="fine"` |
| `02-typeedit.png` | After erasing lines, `LOADFAMILY synthetic-family.rfa`, `KEYNOTE 1 2 A1`, `SELECTALL`, `SETTYPE "Family A" "Type A"`: type parameter W edited 800.00 → 900.00 and applied; input and host `bimFamilies` W both `900.00` (`afterApplyValue="900.00"`, `hostW="900.00"`) |
| `03-datum.png` | 管理 → 基准与范围 panel with five groups (`groups=5`); measurement point / scope box / section box fields visible |
| `04-areatag.png` | After `AREATAG 2 2 Office`, `SPACETAG 4 2 Lobby`, `FIT`: Office/Lobby annotation texts visible (height 2.5 is large relative to model units, so they overlap); entityCount=6; all three commands ack `{"accepted":true}` |

Log read-back: `cad command rejected` count 0 in all four logs; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
