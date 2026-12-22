# 概念域 SketchUp 风格 UI 第十轮（2026-12-23）

本轮 4 个并发 worktree lane：自定义工具栏内容编辑、菜单真实入口（Shortcuts / Extension
Manager + 对话框深链）、Components 分解 + Outliner 缩放至选择、菜单行快捷键提示。主控
合并、修复共享 action 重复问题、运行测试/构建/门禁，并在真实 Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有许可参考截图的逐像素 diff、真实 OS 鼠标/键盘/
拖拽、DPI 缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；
未做真实 WebView 重启验证，本轮亦没有新的运行期写入探针。

## 1. 自定义工具栏内容编辑（customtools-edit）

- `ConceptToolbarsDialog.tsx` 操作区新增真实“编辑工具…/Edit Tools...”按钮（位于 Rename
  后、Delete 前，仅选中自定义工具栏时可用；未选中与 Rename/Delete 共用 disabled + 中性
  `select_custom_hint`/`aria-describedby`）。复用现有 New 模态新增 editor mode `tools`：
  预填 `selectedCustom.tools`，只显示真实非 pending 的工具复选（复用 `CONCEPT_CUSTOM_
  TOOLBAR_TOOLS`/`itemLabel`），无名称输入；标题“编辑工具/Edit Tools”；Save/Cancel。
- 确定调用现有 `setCustomToolbarTools(id, orderedEditorTools(...))`（真实校验未知/重复/
  not_found，错误通过 `role=alert` 中性显示，不假成功）；空工具集允许；取消只关闭模态
  不改 store；成功后 store 通知列表与自定义工具栏立即刷新（store 既有持久化/测试保留，
  本 lane 未改 store 语义）。新增 i18n `concept.toolbars.edit_tools` /
  `edit_tools_title`（中英同步）。
- 测试：扩展 `concept-custom-toolbars.test.ts`（编辑保留 name/visibility、增删/空集、
  未知/重复/not_found 拒绝、无变化不通知、disabled 条件、预填、setCustomToolbarTools 真实
  调用、取消不改、模态/checkbox label、no invoke/no pendingKey）与
  `concept-toolbars-dialog.test.ts`、fixture。
- **边界**：工具顺序提交时按内置列顺序规范化（与 New 一致）；模态无名称输入（改名仍走
  Rename）；未做真实 DOM/WebView 重启验证；按钮列宽度 166px < 列表 213px。

## 2. 菜单真实入口 + 对话框深链（menu-links）

- **Preferences 深链**：`preferences-dialog.ts` 新增 `openConceptPreferencesDialog(page?)`、
  `selectConceptPreferencesPage`、`conceptPreferencesDialogPage`、`resolveConceptPreferences
  PageId`、`CONCEPT_PREFERENCES_PAGE_IDS`/`DEFAULT_CONCEPT_PREFERENCES_PAGE`（当前实际
  10 页，非 11）。语义：无参/非法 token 时已开保持当前页；全新打开回 General（保持既有
  Window > Preferences 行为）；合法 token 即使已开也切页；同页重复打开不通知；关闭重置
  回 General；`ConceptPreferencesDialog` 页面改用 `useSyncExternalStore` 订阅 store（删除
  本地 `useState`），启动聚焦当前页；Escape/遮罩/关闭/子树行为不变。
- **Shortcuts 菜单**：Help > Shortcuts 行从 pending 改为真实 action（`SHELL_ACTIONS.
  conceptShortcuts`/`PANEL_ACTIONS.conceptShortcuts` → `openConceptPreferencesDialog
  ('shortcuts')`）；保持官方 Help 菜单位置（不在 Edit）。
- **Extension Manager 菜单**：复用已有真实 Options 对话框 Plugins 页（`OptionsPlugins`），
  新增 concept 专用 action `SHELL_ACTIONS.conceptExtensionManager`；`shell-value.ts`
  `runAction` 新增分支 `openOptionsDialog(requestOpenPopup,'plugins')`（与 File > Plugins
  同一 UI，不新增第二套插件界面）；避免在非 File 菜单重复 `SHELL_ACTIONS.plugins`。
- **pending 变化**：`sketchup-2024-concept.json` 移除 `SHORTCUTS`、`EXTENSIONMANAGER`；
  剩余 7 个 pending：`HIDDENGEOMETRY`、`EXTENSIONWAREHOUSE`、`WAREHOUSE3D`、
  `COLLABORATIONBAR`、`COMPONENTOPTIONS`、`COMPONENTATTRIBUTES`、`HELPCENTER`（均无真实
  host seam，保持原状）。新增 `concept-menu-deeplinks.test.ts`；更新
  `concept-menu-completeness`/`concept-preferences-dialog`/`domain-round50-truth` 与 fixture。
- **边界**：Preferences 关闭后页面回 General；Shortcuts 菜单打开页是侧栏真实页面；Extension
  Manager 打开 Options/Plugins 页；其余 7 个 pending 不伪造功能。

## 3. Components 分解 + Outliner 缩放至选择（actions-panel）

- **Components Explode**：`components.ts` 新增 `componentExplodeCommand() => 'EXPLODE'` 与
  `ComponentActionGates.canExplode`（`explodeCommandAvailable && selected > 0`）；
  `ComponentsPanel.tsx` 在 Make Unique 同级新增真实“分解”按钮，仅在
  `shell.canCommand('EXPLODE')` 且选择数 >0 时启用；点击经唯一
  `shell.submitCommand('EXPLODE')`；禁用按无选择/不可用显示中性 title；错误走共享命令
  错误/原话，不假成功。确认 `EXPLODE` → `ExplodeEntities`，一层分解 INSERT→直接成员
  （嵌套引用仍保留）；原有 Replace 的历史 `invoke('cad_command')` 保留且测试明确全文件
  仅此一处直接调用。i18n 新增 `concept.components.explode*` 4 个 key。
- **Outliner Zoom Selection**：`outliner.ts` 新增 `OUTLINER_ZOOM_COMMAND = 'ZOOM OBJECT'`
  与 `outlinerZoomSelectionCommand(selected, commandAvailable)`（仅正整数选择且可准入时
  返回命令）；`outliner-body.tsx` 搜索框下方新增真实头部按钮，可用性依据宿主真实
  `cad_status.selection` 的 `selectionCount`（不是组件本地行高亮），经
  `shell.submitCommand('ZOOM OBJECT')`；禁用有居中 title；3D 视图/空选择由宿主按名拒绝，
  失败走共享错误/原话。CSS 新增 `.concept-outlinerpanel__actions`。i18n 新增
  `concept.outliner.zoom_*` 5 个 key。
- 测试更新 `components.test.ts`、`concept-components-panel.test.ts`、`outliner.test.ts`、
  `concept-outliner-panel.test.ts`。**边界**：Explode 以宿主准入/选择数为准，非组件选区由
  宿主拒绝；Zoom 以宿主选择状态为权威，Outliner 行点击只是请求，宿主回报前不误启用；未
  新增低层语义/Rust。

## 4. 菜单行快捷键提示（menu-shortcuts）

- 通用菜单渲染新增可选 `menuShortcut?: (item: RibbonItem) => string | undefined`：
  `RibbonMenuBar` 逐级透传到 `levelViews`/`tabViews`/多级子菜单 `itemView`；`rowsKey`
  在提示存在时纳入快捷键文本以正确重新测量菜单；`RowView` 新增可选 `shortcut`（仅
  resolver 返回非空字符串时写入）；`RibbonMenuSurface` 仅在 `shortcut !== undefined` 时
  渲染 `<span className="ribbon-menu__shortcut" aria-hidden="true">` 并设置
  `aria-keyshortcuts`；角色/勾选/命令列/chevron 保持原逻辑，未传 resolver 的其它域/默认
  菜单不产生 shortcut DOM 或该属性。
- `shortcut-overrides.ts` 仅新增展示 helper `itemShortcutLabel(overrides,item)`（只接受
  字符串真实 `command`，复用 `activeShortcutForCommandIn` + `shortcutKeyLabel`，不改
  store/编辑语义）。`DomainMenuBar` 用 `useSyncExternalStore` 订阅 shortcut overrides（非
  concept 域 no-op 订阅/空表），仅 concept 传 resolver，保留 `menuChecked`。CSS 新增
  `.ribbon-menu__shortcut`（`flex:none; margin-left:auto; color:var(--text-muted);
  white-space:nowrap`）及禁用行弱化；concept 菜单隐藏命令列规则保持。无新 i18n key。
- 新增 `concept-menu-shortcuts.test.ts`（默认 OFFSET→F、MATERIALS→B、ORBIT→O、ZOOMIN→Z、
  FIT→Shift+Z、LINE→L、自定义、禁用 null、未绑定/未知、pending/action/standardView/
  setView、实时订阅、多层间接线、按需渲染 DOM、无障碍、仅 concept、CSS），更新
  `concept-tray-submenu.test.ts` 的共享 RibbonMenuBar 调用断言。
- **边界**：仅字符串 command 行显示；无默认且无自定义覆盖的命令不猜；禁用 null 不显示；
  `Shift+Z` 原样；其它域 DOM/role/键盘不变；未做真实 DOM 渲染验证。

## 5. 集成修复与最终验证

- 合并后 `npm test` 1 处失败：`application-menu.test.ts` 的
  `no domain puts a common action back into its other tabs or menus` 报
  `concept/extensions: EXTENSIONMANAGER duplicates a shared File action`。lane 将
  `EXTENSIONMANAGER.action` 从 `SHELL_ACTIONS.plugins` 改为 concept 专用
  `SHELL_ACTIONS.conceptExtensionManager`，并在 `shell-value.ts` 新增对应分支
  `openOptionsDialog(requestOpenPopup,'plugins')`（真实 Options Plugins 页），更新菜单
  测试断言；复测全绿。

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4280 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-CfmOn779.css 670,551 B；index-Dyn5U1wh.js 4,176,300 B）

python3 scripts/check-i18n.py       PASS: 10251 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6486 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

新增/更新测试与 fixtures：`concept-custom-toolbars.test.ts`、
`concept-toolbars-dialog.test.ts` + fixture、`concept-menu-deeplinks.test.ts`、
`concept-menu-completeness.test.ts`、`concept-preferences-dialog.test.ts`、
`domain-round50-truth.test.ts`、`sketchup-2024-concept.json`、`components.test.ts`、
`concept-components-panel.test.ts`、`outliner.test.ts`、`concept-outliner-panel.test.ts`、
`concept-menu-shortcuts.test.ts`、`concept-tray-submenu.test.ts`。

## 6. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开 Camera 菜单；`YACR_PROBE_CAPTURE_FULL` 产出 1920×1011 合成
整窗截图并人工查看（不提交）：

- **Camera 菜单快捷键提示**：环绕 `O`、平移 `H`、放大 `Z`、范围缩放 `Shift+Z` 在菜单行
  右侧显示为弱化快捷键（无绑定的菜单行不显示）；菜单行/图标/命令列布局未溢出，其余
  菜单（视图/窗口）回归正常。
- 本轮其他改动（自定义工具栏编辑工具、Help > Shortcuts 深链、Extensions > Extension
  Manager、Components 分解、Outliner 缩放）由 Node 测试与源码契约覆盖；**未做真实
  DOM 点击/截图验收**，相关真实交互仍 **NOT VERIFIED**。
- 前几轮回归：托盘/菜单/状态栏/Preferences/Model Info 等界面正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图自动像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；菜单快捷键提示仅 concept 显式
command 行；剩余 7 个 concept 菜单 pending（HIDDENGEOMETRY/EXTENSIONWAREHOUSE/
WAREHOUSE3D/COLLABORATIONBAR/COMPONENTOPTIONS/COMPONENTATTRIBUTES/HELPCENTER）不伪造；
Preferences 深链页为 10 个真实页面，关闭回 General；Components Explode 以宿主准入/选择
为准、Outliner Zoom 以宿主选择状态为准；未运行全量 Rust/clippy/wasm 门禁。
