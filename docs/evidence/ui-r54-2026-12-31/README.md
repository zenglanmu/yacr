# UI round 54 screenshot (2026-12-31)

Probe: `scripts/lib/r54-ui-evidence.js` (synthetic IPC + synthetic DOM clicks in
the real WebView — not an OS mouse/keyboard). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool; needs `WAYLAND_DISPLAY=wayland-0` with
`XDG_RUNTIME_DIR=/run/user/1000`). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `cad2d`
(default), ribbon tab `常用` (the probe clicked every ribbon tab and kept the
one with the most coloured glyphs).

| File | State shown |
|---|---|
| `01-colored-icons.png` | Start document open in the `cad2d` domain; `常用` ribbon tab active: shared chrome icons (ribbon large/small buttons, QAT, status bar helpers) render as explicit multicolour inline SVG (blue file/view, green modify/snap, amber dimension/highlight, red delete/warning strokes). Probe readback: `tabCount=11`, `bestTab="常用"`, `bestCounts={svgs:158,colored:158}`, `finalCounts={svgs:158,colored:158}`, `error=null`, `done:true`; log `cad command rejected` count 0. |

Layout/DOM evidence only: the capture is a real host frame via `cad_capture_full`
(no pixel diff against any reference product screenshot, no GPU performance
claim). Manual review confirms the ribbon icons are multicolour at 1920-wide
frame; 16 px small icons and disabled-state contrast were not compared to a
reference.
