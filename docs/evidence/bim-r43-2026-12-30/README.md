# UI round 43 screenshot (2026-12-30)

Probe: `scripts/lib/linux-bim/r43-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool; needs WAYLAND_DISPLAY=wayland-0 with
XDG_RUNTIME_DIR=/run/user/1000). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; cad2d profile
(shared dialog).

| File | State shown |
|---|---|
| `01-ucsmanager.png` | UCSMAN via command line opens UCS dialog (dialogPresent=true, title UCS); tabs 命名 UCS/正交 UCS/设置; rows 世界当前/名称深度/俯视当前 0.0000/仰视/前视/后视/左视/右视; buttons 命名 UCS/正交 UCS/设置/世界当前/保存/设为当前/详细信息/删除/俯视当前/仰视/前视/后视; shows 当前 UCS 世界, name list, save/set-current/details/delete and current UCS origin/X/Y/Z axes |

Log read-back: `cad command rejected` count 0; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
