# BIM round 18 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r18-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R18_MODE` (`keynotelib` / `typeselector` / `spotcoordinate`).
Capture driver: `scripts/capture-full.sh --no-build` (app-owned
`cad_capture_full`, never a system screenshot tool). Linux Wayland + Vulkan
adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-keynotelib.png` | After `KEYNOTEKEY ADD A1 Wall`, `KEYNOTEKEY ADD A2 Load Bearing Wall`, `KEYNOTE 1 2 A1`: 注释 → 注释标记库 panel lists `A1 = Wall`, `A2 = Load Bearing Wall` (`keynoteLibrary=["A1 = Wall","A2 = Load Bearing Wall"]`, `panelPresent=true`) |
| `02-typeselector.png` | After erasing the four lines, `LOADFAMILY synthetic-family.rfa`, `KEYNOTE 1 2 A1`, `SELECTALL`: Properties Type Selector enabled with options 无族类型 / Family A: Type A / Family A: Type B; picking Family A: Type A dispatches `SETTYPE` and the `bim_type` property row becomes `Type A` (`changedTo="Family A: Type A"`, `bimTypeRows=["Type A"]`) |
| `03-spotcoordinate.png` | After `SPOTCOORDINATE 1 2`, `FIT`: spot-coordinate text `X: 1.00, Y: 2.00` visible; entityCount=5; both commands ack `{"accepted":true}` |

Log read-back: `cad command rejected` count 0 in all three logs; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
