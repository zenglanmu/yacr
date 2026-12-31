# UI round 42 screenshot (2026-12-30)

Probe: `scripts/lib/linux-bim/r42-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; cad2d profile
(shared dialog).

| File | State shown |
|---|---|
| `01-scalelist.png` | SCALELISTEDIT via command line opens 编辑图形比例 (dialogPresent=true, title 编辑图形比例); buttons 添加…/编辑…/上移/下移/删除/重置/确定/取消/帮助; empty list shows 此图纸未存储任何比例。 and 未选择比例; initial focus on the header close icon (`ui-button--ghost ui-button--xs ui-icon-button`) |

Log read-back: `cad command rejected` count 0; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
