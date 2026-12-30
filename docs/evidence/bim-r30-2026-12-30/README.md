# UI round 30 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r30-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R30_MODE` (`materials` / `options` / `plot`). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-materials.png` | BIM tray More → 材质: `concept-materialsPanel` present inside `bim-materials-tray` wrapper (`wrapperPresent=true`); root width 273px, display flex; preview/材质名称/选择/编辑/搜索材质/“文档中还没有材质” visible (concept styles applied) |
| `02-options.png` | 文件 → 选项: `.options-shell` present, initial focus on `.options-tab` (`activeInside=true`); tabs 文件/显示/打开和保存/打印和发布/系统/用户系统配置/绘图/三维建模/选择集/配置/插件; Files page with support-file search path tree and additional settings visible |
| `03-plot.png` | 文件 → 出图: 打印 - 模型 dialog present, `aria-modal=true`, `activeInside=true`; buttons 添加…/特性…/PDF 选项…/预览…/应用到布局/确定/取消/帮助; page setup/printer/paper size/shaded viewport/plot options visible |

Log read-back: `cad command rejected` count 0 in all three logs; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
