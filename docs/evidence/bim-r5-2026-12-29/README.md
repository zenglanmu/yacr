# BIM round 5 screenshots (2026-12-29)

Probe: `scripts/lib/linux-bim/r5-evidence.js` (synthetic IPC + synthetic DOM
click on the real WebView — not an OS mouse/keyboard). The runner prelude sets
`window.__YACR_R5_STYLE` (`SHADED` / `WIREFRAME` / `XRAY`) and
`window.__YACR_R5_TAB = "视图"`. Capture driver: `scripts/capture-full.sh
--no-build` (app-owned `cad_capture_full`, never a system screenshot tool).
Real Linux Wayland session, Vulkan adapter Quadro P620 (`device_type=discrete_gpu`).

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`. The probe switches to
`bim`, creates `PLATE`, `BOLTS`, `WELDS`, `MECHANICALEQUIPMENT` and `WALL`,
switches to the 3D view, runs `VSCURRENT <style>`, clicks the `视图` ribbon tab
and captures.

| File | State shown |
|---|---|
| `01-shaded.png` | Shaded: grey solid faces with edge overlay; restyled ribbon/palettes/status bar |
| `02-wireframe.png` | Wireframe: bodies draw only their edge segments; view control bar shows 线框 |
| `03-xray.png` | X-Ray: bodies draw translucent faces (alpha 0.25) with opaque edge overlay and visible internal/back edges; view control bar shows X射线 |

Log facts (all three): `cad command rejected` count 0; `entityBefore=4` →
`entityAfter=14` (PLATE 1 + BOLTS 6 + WELDS 1 + equipment 1 + wall 1 = 10 new
bodies); `visualStyle` = `SHADED` / `WIREFRAME` / `XRAY`; `done:true`.
Layout/behaviour evidence only: no pixel diff, performance or full-scene
rendering claim.
