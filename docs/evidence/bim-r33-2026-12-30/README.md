# BIM/UI round 33 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r33-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R33_MODE` (`browser` / `instructor`). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-browser.png` | After `MAKEDRAWING`: Project Browser shows 视图 (模型空间 / Layout1 0 个视口 / Sheet1 1 个视口) as actionable `.bim-dock__node-name.is-action` nodes (`layoutRowFound=true`); clicking the Layout1 row yields activeSpace.kind=paper; tree hierarchy/icons/counts visible |
| `02-instructor.png` | After clicking 建筑 → 墙 the application is in the line tool (top tool bar 直线 / 直线长度 / 直线角度 / 取消; status “指定第一个点”); BIM tray 操作提示 panel opened (`panelPresent=true`) showing “直线 单击起点，再单击终点。可在测量框中输入长度和角度。工具操作 下一步 指定第一个点 按键 回车确认 · Esc 取消 演示动画不可用 上一步 下一步 了解更多…” with step/keys/media placeholder/nav buttons |

Log read-back: `cad command rejected` count 0 in both logs; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
