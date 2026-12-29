# BIM round 10 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r10-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R10_MODE` (`architecture` / `structure`). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-architecture.png` | 建筑 tab with the extended color icon set (Modify tools now colored) and the tighter 2026-style titlebar/ribbon/dock; probe recorded `coloredInline=79`, titlebar h31 `rgb(217,217,217)`, active tab h20, palette head h20, type field h26 |
| `02-structure.png` | 结构 tab: beams/braces/columns/foundations/rebar/cover/connections/steel modifiers/steel automation color icons; `coloredInline=72`, same measured chrome |

Log read-back: `cad command rejected` count 0 in both logs; `done:true`;
`metrics` above come from `getBoundingClientRect`/`getComputedStyle` in the
real WebView. Reference images from help.autodesk.com Revit 2026 GetStarted
pages were downloaded to `/tmp` for comparison only (not committed).
Layout/behaviour evidence only: no pixel diff, real SolidCore boolean or
performance claim.
