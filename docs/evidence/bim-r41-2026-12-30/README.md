# UI round 41 screenshot (2026-12-30)

Probe: `scripts/lib/linux-bim/r41-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; cad2d profile
(shared dialog).

| File | State shown |
|---|---|
| `01-dimstyle.png` | DIMSTYLE via command line opens 标注样式管理器: dialogPresent=true, title 标注样式管理器; style list Standard with selected row `dim-style__row is-selected` focused; buttons Standard/置为当前/新建…/修改…/替代…/比较…/关闭/帮助; preview 文字高度 0.18/箭头大小 0.18/使用全局比例 1/精度 2/文字样式 Standard; note 当前标注样式。 |

Log read-back: `cad command rejected` count 0; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
