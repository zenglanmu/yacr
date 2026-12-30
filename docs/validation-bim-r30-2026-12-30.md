# UI 域 R30：BIM 材质浏览器接入、PAINT 共享、选项/打印/PDF/关于对话框加固（2026-12-30，总第 337 轮）

本轮 4 个子代理并行（`r30-materials`、`r30-optionsaudit`、`r30-plotexportaudit`、`r30-aboutaudit`），主控合并、验收测试、截图、提交推送；本轮无新命令/新表/新 i18n 键（无需 registry）。用户可见文案不出现产品名/开发说明。

## 1. 本轮新增/改进

| 范围 | 行为摘要 |
|---|---|
| BIM 材质浏览器接入 + PAINT 共享 | `BIM_TRAY` 新增 `bim.materials`（kind `materials`，titleKey 复用 `concept.panel.materials` = 材质/Materials，位于 families 之后 link 之前）；Manage > Settings 面板新增“材质”行（labelKey `concept.panel.materials`，icon `bimMaterialTag`，`SHELL_ACTIONS.materials`/`PANEL_ACTIONS.materials` 聚焦 `bim.materials`）；fixture tray 同步、`pendingTools` 空；Manage fit 旧 1047.5px → 新 1047.5px（SETTINGS 同列 2 个 small 仍 185px）。为让共享 `MaterialsBody` 在 BIM 托盘有样式：`tray-body` 的 `case 'materials'` 仅对 `panel.id === 'bim.materials'` 包 `.concept-tray--default.bim-materials-tray > .concept-tray__body`（concept 保持裸 `MaterialsBody`；mechanical 直渲染不变），`dock.css` 加 3 条 `.bim-dock__more-body .bim-materials-tray` 规则中和 concept tray 列几何/改 padding/透明/`max-width:100%`。将 `PAINT` 从 `CONCEPT_COMMANDS` 移除成为共享基座（未加入其它域表），BIM/mechanical/concept 在选中 1 个实体时 `PAINT` 可用（无选择时为选择门禁 hint，不再是 domain 拒绝）；插件镜像 concept 集合移除 `PAINT`。 |
| 选项对话框加固 | `OptionsDialog` 初始聚焦当前 tab、Tab/Shift+Tab 在最近 `[role=dialog]` 卡片及 overlay header 循环、卸载恢复 opener；`OptionsFilesView`/`OptionsDialog` 同步 `committingRef`/`inFlight` 门闩防同 tick 双提交；plugins focusSoon 等 commit 后聚焦；加载失败 `role=alert`、保存中 `role=status/aria-live`、tabpanel/Files `aria-busy`、pending 按钮 sr-only reason + aria-describedby；CSS 修正可编辑输入继承 disabled 观感（`:disabled` 收窄）、Options 作用域按钮/checkbox/radio/关闭/树行 ≥22px。确认设置（cad_settings/cad_set_setting）、Files（supportFileSearchPaths 整表）、Plugins（cad_plugin_*）真实通道，7 parity 页 + system pending；`OptionsFooter.tsx` 未被引用为死代码（仅报告未删）。 |
| 打印/PDF 导出对话框加固 | `PlotDialog` busy 期间 backdrop/Escape/关闭/Cancel 全部忽略或禁用、字段/Plot area/页面设置/PDF Options 冻结（`fieldsEnabled`）、补 aria-busy/describedby；`ExportPdfDialog` busy 关闭阻断、补内联 `exportpdf_dialog.path_invalid` 提示（aria-invalid/describedby/alert）、aria-busy；`PlotStyleTableDialog` 改 capture 阶段键盘处理（Escape/Tab stopPropagation 只 trap 自身、初始焦点/恢复、aria/加载中禁用）修复与 PlotDialog sibling portal 的 Escape 顺序/Tab 抢焦点；`PdfOptionsDialog` 始终阻止 Escape 穿透、仅非 busy 关闭、补 describedby/aria-busy；CSS 触控 ≥22px、body scroll、footer wrap/tabs 横向滚动、≤680px 反馈条整行。 |
| 关于对话框加固 | `AboutDialog` 焦点管理（初始聚焦底部 Close、Tab 循环、卸载恢复 opener、避免 body 回退误恢复）；标题/intro 设置 aria-labelledby/describedby；禁用按钮 title；更新检查/下载页/项目主页/复制失败补 `role=alert`；底部错误可换行；新 `about-dialog.css` 作用域 `.about-dialog*`/`.popup-overlay[data-yacr-popup="about"]`，所有按钮/关闭 ≥22px、窄窗 body 滚动/footer 换行；无许可按钮/内容（不伪造）；Escape 仍由共享 overlay 唯一处理。 |

## 2. 计数与一致性

- 本轮无新命令（`CommandId` 保持 **461**、`ARGUMENT_COMMANDS` **424**、`EXPECTED_COMMAND_COUNT` 461）；无新/删 i18n 键（**11490** 不变）；`.ymodel` minor 保持 **114**；`pendingTools` 为空。
- 插件镜像：`plugins/ai-agent` concept 集合移除 `PAINT`（子模块提交 + gitlink）。
- 修复：materials 首轮分支未被主控合并（漏合）→ 补合两个提交 `9cb071b72`/`7ccbd1b66` 并同步插件移除 PAINT；aboutaudit 新测试 product-name 误报 `data-yacr-popup` 内部属性 → 剥离该属性后断言，`readCss` 异步未 await → 修正；cargo fmt 无 Rust 源码变更。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | **7664 passed / 0 failed**；`npm run typecheck` PASS |
| `python3 scripts/check-i18n.py` | OK，**11490 keys** |
| `python3 scripts/check-file-size.py` | OK，**9081 files / limit 1000** |
| `python3 scripts/check-command-docs.py` | OK，0 mismatches |
| `python3 scripts/check-architecture.py` | OK（42 packages） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |
| Rust tests | 本轮无 Rust 源码改动；沿用 R28/R29：cad-app **6296/3 ignored**、cad-ui-core **1852/1 ignored**、cad-db **710**、cad-host **750**（未重跑） |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r30-2026-12-30/`：`01-materials.png`、`02-options.png`、`03-plot.png` + 3 log + README；探针 `scripts/lib/linux-bim/r30-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-materials.png`：BIM 托盘 More 展开“材质”：`concept-materialsPanel` 存在，`bim-materials-tray` wrapper 存在（`wrapperPresent=true`），根宽 273px、`display:flex`；画面显示预览区/材质名称/选择/编辑/搜索材质/“文档中还没有材质”（套用 concept 样式后可读）。
- `02-options.png`：文件 > 选项打开选项对话框：`.options-shell` 存在，初始焦点在 `.options-tab`（`activeInside=true`），tabs 含 文件/显示/打开和保存/打印和发布/系统/用户系统配置/绘图/三维建模/选择集/配置/插件；画面显示 Files 页支持文件搜索路径树与附加设置。
- `03-plot.png`：文件 > 出图打开打印 - 模型对话框：`.plot-dialog` 存在，`aria-modal=true`、`activeInside=true`；按钮 添加…/特性…/PDF 选项…/预览…/应用到布局/确定/取消/帮助；画面显示页面设置/打印机/图纸尺寸/着色视口/打印选项。
- 三份日志均 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 材质：共享 MaterialsBody 套 concept 样式 wrapper 后仅 273px 截图；PAINT 改为共享基座影响四域权限（SELECTION_REQUIREMENTS 仍要求选中 1 实体；无选择为选择门禁而非 domain 拒绝）；mechanical 直渲染未改未截图；bim-materials-tray 覆盖概念列几何的像素细节未多处目视；材质列表为空状态截图（测试 fixture 无材质）。
- 选项：同步门闩/Files 整表/Plugins focusSoon 为源码契约测试；busy 期间 PopupOverlay header 关闭/Escape 仍可关闭（共享层 owner 逻辑、既有测试要求 Cancel 可点，未改）；`OptionsFooter.tsx` 死代码未删；窄窗 720×560/390px 布局未目视。
- 打印/PDF：PlotStyleTableDialog capture 阶段键盘事件顺序为推断，跨 WebKitGTK/Tauri 未运行验证；busy 冻结/2 层 portal 焦点未真机；22px/footer wrap 窄窗未目视；PDF 路径错误分支未截图；PlotOptionsGroup/PlotLayoutSections/paper-view 未改源码。
- 关于：焦点/ARIA 运行期 effect、无许可按钮/内容（未伪造）、Escape 由 overlay 唯一处理；更新状态机未改；真实 WebView 焦点环/Tab/窄窗滚动未目视。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
