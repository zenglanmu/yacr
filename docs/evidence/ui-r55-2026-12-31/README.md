# UI round 55 screenshot (2026-12-31)

Probe: `scripts/lib/r55-ui-evidence.js` (synthetic IPC + synthetic DOM reads/clicks
in the real WebView — not an OS mouse/keyboard). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool; needs `WAYLAND_DISPLAY=wayland-0` with
`XDG_RUNTIME_DIR=/run/user/1000`). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `cad2d`.
The probe reports the ViewCube DOM contract and clicks Home, leaving the
isometric view in place for the capture.

| File | State shown |
|---|---|
| `01-viewcube.png` | Main window after Home: ViewCube top-right shows the isometric cube with 顶/前/右 face labels, compass ring (N/E/S/W), home icon and the small menu button; probe readback: `cubePresent=true`, `canvasPresent=true`, `homePresent=true`, `menuPresent=true`, `buttonCount=28` (6 faces + 12 edges + 8 corners + home + menu), `error=null`, `done=true`. Ribbon shows the multicolour shared chrome icons from round 54. |

Layout/DOM evidence only (no pixel diff against any reference product screenshot,
no GPU performance claim). Edge/corner hover highlight and picking feel are not
visible in a static capture; they are covered by `viewcube-parts.test.ts` only.
