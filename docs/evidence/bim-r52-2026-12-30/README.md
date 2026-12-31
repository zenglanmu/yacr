# BIM round 52 screenshot (2026-12-30)

Probe: `scripts/lib/linux-bim/r52-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool; needs WAYLAND_DISPLAY=wayland-0 with
XDG_RUNTIME_DIR=/run/user/1000). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-assyview.png` | After ERASE + two MULLION bodies (Post/Beam) + SELECTALL + ASSEMBLY Demo: BIM tray 装配 shows `Demo 2 个成员` with buttons 重命名装配/创建视图/删除装配 (viewButtonPresent=true, text/title 创建视图); clicking 创建视图 adds named view `Demo` — Project Browser 视图 shows 模型空间 / Demo (平面视图) / Layout1 (3 views); no error |

Log read-back: `cad command rejected` count 0; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
