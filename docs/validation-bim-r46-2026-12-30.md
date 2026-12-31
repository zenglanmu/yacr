# UI 域 R46：打印辅助、图层行列详情、功能区内嵌下拉/菜单审计加固（2026-12-30，总第 353 轮）

本轮 3 个子代理并行（`r46-plotaux`、`r46-layerparts`、`r46-ribbonmenus`），主控合并、验收测试、截图、提交推送；本轮无新命令/新表/新 i18n 键（无需 registry）。用户可见文案不出现产品名/开发说明。

## 1. 本轮审计发现与修复

| 范围 | 真实缺陷与最小修复 |
|---|---|
| 打印辅助/纸张预览 | ① 拆分后既有测试仍对 PlotLayoutSections 断言已迁出代码 → 改读 `paper-view.tsx`，断言保留；② 正文按钮（Properties/PDF Options/Add/内联表单/Plot style 图标）继承 xs 18px → `.plot-dialog .ui-button` min-height 22、`.ui-icon-button` min-width/min-height 22；③ `plotPaperPreviewGeometry` 极小/极大有限尺寸可能产生 Infinity/0 sheet → 无法表示为正有限矩形返回 null，组件落既有空预览不伪造；④ `PlotOptionsGroup` 禁用原因仅 title → `aria-describedby` 关联 sr-only 原因（fixed/pending），保留 title/readOnly/disabled/data-state/data-real；⑤ `.plot-dialog__paper-preview` 去掉 min-width 100px 改 min-width 0/max-width 100%，SVG max-width 100%，printer-preview min-width 0；⑥ 清理拆分遗留未用 import，保留底部再导出。 |
| 图层行/详情 | ① 行 details/rename/delete 共享 IconButton xs 18px（22px 规则漏 `.layers__actions`）→ 作用域补 `.layers__actions .ui-icon-button` 22px；actions 列 56→72px（3×22+2 gap+4 padding），同步 `LAYER_ACTIONS_WIDTH`、CSS grid、表格 min-width 620→636 与 layout fixture；② LayerDetails 颜色触发器默认 18px → `.layers__details-head .color-field__trigger` 22×22（行内 swatch/命中区保持）；③ rename input IME Escape 放行后冒泡到行 onKeyDown 被取消 → LayerRowItem/LayerDetails Escape 前加 `nativeEvent.isComposing || keyCode===229` 守卫（保留 defaultPrevented/先 stopPropagation）；④ 焦点在行控件上时 Escape 无法关闭已展开详情 → 行级非编辑且 detailsOpen 时 preventDefault+stopPropagation+onCloseDetails；详情内部仍自己处理不重复；未改 LayersPalette 主文件；行/详情无额外 host I/O/直接 invoke/cad_*/status 写入。 |
| 功能区内嵌下拉/菜单 | ① 四个下拉（图层/标注样式/文字样式/视觉样式）写死宽度与底边留白，窄/短窗溢出 → 提取 `galleryMenuPlacement` 统一 left/top/width/maxHeight 视口收缩；折叠功能区 `ribbonMenuMaxHeight` 最低 160 改为按视口可用高度封顶；② 图层/视觉样式无 Escape/Tab、Escape 后焦点停卸载节点；标注/文字样式不处理 Tab → 四个下拉统一 Escape/Tab 关闭+恢复触发按钮焦点+IME composition 守卫；打开焦点跳过 disabled current 行；图层管理行 role=menuitem 纳入方向键；RibbonTabContextMenu 记录右键触发，键盘 Escape/Tab 恢复焦点；③ 文字样式查找/文字高度 Enter/Escape 未判 IME → 补 isComposing/keyCode 229，局部 Escape 阻止事件继续关外层菜单；④ 当前颜色点击仍发相同 COLOR → `colorPickIsCurrent` 当前值直接关闭不发写命令，触发 aria-label 回显真实当前颜色；⑤ 图层/标注样式/文字样式行与触发按钮/视觉样式触发/功能菜单 rowTitle 补完整名称 title（rowTitle 为“完整名称 — 提示”）；子菜单父行可展开但自身命令不可用时不再显示拒绝文案；⑥ 禁用行 title 保留完整名称+不可选原因，视觉样式卡片保持 pending/不可用；图层行/菜单项/管理行 min-height 22，菜单 CSS 窄窗宽度钳制与长名省略。 |

## 2. 计数与一致性

- 本轮无新命令（`CommandId` 保持 **464**、`ARGUMENT_COMMANDS` **427**、`EXPECTED_COMMAND_COUNT` 464）；无新表（`.ymodel` minor 保持 **114**）；`pendingTools` 为空；插件镜像无变更（未推送插件）。
- 本轮无新/删 i18n 键（**11516** 不变）；复用现有键；`check-i18n.py` 通过。
- 修复：ribbonmenus audit 断言 `aria-checked={view.checked}` 与实际 `aria-checked={view.checked === undefined ? undefined : view.checked}` 不符 → 按实际改；plotaux audit 源码折叠 helper 剥掉 export scaffold 导致 `PlotPaperSizeSection` 再导出断言失败 → 改断言 paper-view 三个真实 export function 与逻辑模块导出；`assertBoxFinite` 误用 widthLine（`{x1,y1,x2,y2}`）→ 新增 `assertLineFinite`，几何断言未放宽。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | **8124 passed / 0 failed**；`npm run typecheck` PASS |
| `python3 scripts/check-i18n.py` | OK，**11516 keys** |
| `python3 scripts/check-file-size.py` | OK，**9171 files / limit 1000** |
| `python3 scripts/check-command-docs.py` / `check-architecture.py` | PASS（0 mismatches / 42 packages） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |
| Rust tests | 本轮无 Rust 源码改动，未重跑；沿用 R45：cad-app **6339/3 ignored**、cad-ui-core **1871/1 ignored**、cad-db **710**、cad-host **750** |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r46-2026-12-30/`：`01-plot.png` + log + README；探针 `scripts/lib/linux-bim/r46-evidence.js`；`scripts/capture-full.sh --no-build`（显式 WAYLAND_DISPLAY/XDG_RUNTIME_DIR）；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`（cad2d profile）。
- `01-plot.png`：命令行输入 `PLOT` 打开“打印 - 模型”；dialogPresent=true，标题“打印 - 模型”；paperPreview 1 个、内部 SVG 1 个（纸张预览 210×297 小图）；按钮 添加…/特性…/PDF 选项…/预览…/应用到布局/确定/取消/帮助；画面显示页面设置/打印机/图形/纸张尺寸/着色视口/打印选项（后台打印/打印对象线宽/打印透明度等）。
- 日志 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 打印辅助：预览极端有限值/aria/22px/窄窗为源码/模型测试；正文按钮 18→22 可能略增 Printer 组与内联表单行高、预览 SVG 固定 88px 高度/极窄窗裁剪未目视；`sr-only` 依赖全局 style.css。
- 图层行/详情：22px/72px actions/IME/Escape/列宽/布局 fixture 为源码/模型测试；actions 列宽度变化（620→636）与窄托盘横向滚动体验、22px 按钮间距、details 色块/关闭对齐未真实截图；Escape/IME/点击排除真实事件顺序未运行时验证。
- 功能区内嵌下拉/菜单：定位/高度/焦点/IME/当前颜色/长名 title/22px 为源码/模型测试；真实紧凑字段（当前颜色触发/文字样式触发/输入框）仍按原设计 20px（既有测试锁定未改 22），菜单行/管理行/卡片/上下文菜单项 ≥22；视觉样式 pending 文案仍“仅支持线框和着色”（XRAY 已 live，i18n 未改）；窄窗 calc/min()/触控/ellipsis 实际渲染未验证。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
