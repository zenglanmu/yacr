# BIM round 15 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r15-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R15_MODE` (`main` / `viewfilters` / `annotations`). Capture
driver: `scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`,
never a system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-main.png` | After `DESIGNOPTIONS Main Model` / `DESIGNOPTIONS Architecture`: status bar design-option `<select>` showing Architecture with options Main Model/Architecture; new Properties palette styling (white type box, group bars, 22px rows); `designOptionSelect={value:"Architecture",options:["Main Model","Architecture"]}`, `propertiesPalette=true` |
| `02-viewfilters.png` | After `VIEWFILTER ADD Walls wall` / `VIEWFILTER APPLY Walls`, 管理 → 视图过滤器 panel listing Walls (`viewFilters=["Walls"]`, `panelPresent=true`) |
| `03-annotations.png` | After `ROOMSEPARATOR 0 0 3 2`, `AREABOUNDARY 1 1 4 1`, `PROPERTYLINE 5 5 4 3`, `KEYNOTE 2 2 A1`, `FIT`: keynote text A1, property-line rectangle and boundary lines visible; entityCount=8; all five commands ack `{"accepted":true}` |

Log read-back: `cad command rejected` count 0 in all three logs; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
