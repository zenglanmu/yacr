# BIM round 14 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r14-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R14_MODE` (`main` / `designoptions` / `datum`). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-main.png` | Architecture tab with 32px large icons and all ten Modify tools visible (特性匹配 present); `ribbon__panels` clientWidth=scrollWidth=1920, `cues=0`, `matchPropertiesVisible=true`, `coloredInline=100` |
| `02-designoptions.png` | After `DESIGNOPTIONS Main Model` then `DESIGNOPTIONS Architecture`, 管理 → 设计选项 opens the panel listing Main Model / Architecture with Architecture active (`activeDesignOption="Architecture"`, `designOptions=["Main Model","Architecture"]`) |
| `03-datum.png` | After `PROJECTBASEPOINT 1 2 0`, `SURVEYPOINT 5 6 0`, `SCOPEBOX 0 0 4 3 Zone A`, `FIT`: scope-box wireframe rectangle and datum cross visible; entityCount=12; all four commands ack `{"accepted":true}` |

Log read-back: `cad command rejected` count 0 in all three logs; `done:true`.
Start-page styling is covered by source/style contracts only (capture-full starts
with a draft drawing here, so no welcome-page screenshot was taken).
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
