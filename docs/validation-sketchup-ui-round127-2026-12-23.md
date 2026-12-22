# 概念域 SketchUp 风格 UI 第七轮（2026-12-23）

本轮 4 个并发 worktree lane：多托盘与 Manage Trays/New Tray/Make Tray、自定义工具栏与
Toolbars 对话框 New/Rename/Delete、Model Info 深链 + Statistics Purge + 状态栏 Geo 入口、
Entity Info Tag 真实编辑。主控合并、修复集成/测试问题、运行测试/构建/门禁，并在真实
Linux 宿主截图人工审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有许可参考截图的逐像素 diff、真实 OS 鼠标/键盘/
拖拽、DPI 缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**。

## 1. 多托盘（multitray）

- `tray-layout.ts` 新增命名托盘模型（`{id,name,panelIds,position,visible}`），与既有
  Default Tray 的 hidden/order/floating/positions 兼容：每个面板属于 hidden、Default
  Tray 或恰好一个自定义托盘；浮动单面板窗为临时单面板托盘，float 时从自定义托盘移除，
  隐藏时也从自定义托盘移除，恢复回 Default Tray；Reset 清空自定义托盘/顺序/隐藏/浮动/
  位置。新增 `tray-names.ts`（本地化唯一默认名）、`tray-drag.ts`（跨托盘拖拽协调）。
- `ManageTraysDialog.tsx`/`manage-trays-dialog.ts`：左列列出 Default Tray + 自定义托盘；
  右侧面板复选框按选中托盘显示成员：Default Tray 取消勾选=隐藏并从自定义托盘移除，
  自定义托盘勾选=从 Default/hidden/其它自定义托盘唯一移入，取消=放回 Default Tray 且
  可见；New 内联名称输入（校验/重名错误）；Rename 仅自定义托盘（trim/非空/大小写不敏感
  唯一；Default Tray 禁用中性提示）；Delete 仅自定义托盘（直接删除，面板回 Default Tray）；
  Close 保持。`Window > New Tray...` 从 pending 改为真实 action（打开 Manage Trays 并
  聚焦新建输入），`menu-action`/fixture pending 集合同步更新；`Make Tray` 在浮动面板
  标题右键菜单真实可用（按模板生成唯一名，沿用浮动位置创建命名托盘并关闭浮窗）。
- 新 `ConceptCustomTrays.tsx`/`concept-custom-trays.css`：每个自定义托盘为页面内 fixed
  窗口（标题可拖/位置 clamp/点击置顶/多面板纵向折叠/关闭、空托盘中性提示、标题 Close
  仅隐藏窗口、托盘和面板保留，Manage Trays 可恢复）；由 `ConceptDialogs` 常驻挂载，
  Default Tray 隐藏时仍可用；不新增 OS 窗口。
- 跨托盘拖拽：默认托盘↔自定义托盘、自定义↔自定义（拖面板标题到目标 drop 区域，append），
  原有默认面板重排/拖出浮动/Alt+↑↓ 保持；自定义托盘内部重排未实现（Manage Trays 追加
  顺序）；仅 CONCEPT_TRAY 的 14 内置面板可进入自定义托盘；会话级不持久化、无 Rust/IPC。
- i18n 新增 `concept.trays.*`/`concept.tray.make_tray`/`concept.traywindow.*` 等；
  `sketchup-2024-concept.json` pendingTools 移除 NEWTRAY；测试更新/新增
  `concept-custom-trays.test.ts` 等。

## 2. 自定义工具栏 + Toolbars 对话框（customtoolbars）

- 新 `custom-toolbars.ts` store（会话级）：自定义工具栏 `{id,name,tools}`；create（名称
  trim、1..64、无控制字符、大小写不敏感唯一；工具仅接受 `CONCEPT_TOOLBAR` 真实非 pending
  项、拒绝重复、未知拒绝、空工具栏允许）、rename/delete、可见性、reset 等；未知 id/非法
  输入安全拒绝；无变化保持 snapshot 身份且不通知。
- `ConceptToolbarsDialog.tsx` 本体：列表 = 9 个内置行 + 自定义行（同一滚动列表）；自定义
  行 checkbox 控制可见性、选中供 Rename/Delete；New… 模态（名称 + 可选工具复选，按内置
  顺序归一化）真实创建；Rename… 仅自定义（模态改名）；Delete… 确认模态后删除；Reset
  恢复所选内置/自定义隐藏项可见；Reset All 重置内置/自定义可见性但**不删除**自定义/
  不改 Options；内置行不可改名/删除（禁用中性提示）；错误 `role=alert` 本地化；Options
  页不变。
- 新 `ConceptCustomToolbars.tsx`：在 concept 域桌面的 Getting Started topbar 下方逐行
  渲染可见自定义工具栏（行名 + 按钮，空工具栏仍显示名称行无按钮）；按钮复用导出的
  `TopToolButton` 共享 `itemEnabled`/`runItem`/`unavailable`，遵守 largeIcons/tooltips；
  `domains/chrome.tsx` 在 `<ConceptTopToolbar />` 后挂载；CSS 仅新增 class 规则。
- 边界：会话级不持久化；创建后 UI 无内容编辑入口（store 提供 setCustomToolbarTools/
  removeCustomToolbarTool 供后续接线）；New 允许空工具栏；Reset All 不删自定义；
  自定义 toolbar 无重排/拖放。

## 3. Model Info 深链 + Statistics Purge + Geo 状态栏入口（modelinfo-actions）

- `model-info-dialog.ts` store 持有 `open + activeCategory`；`openConceptModelInfoDialog(category?)`
  支持 11 分类 token（canonical `geo-location`，兼容 `geo_location` 别名/大小写/空白）；
  缺省/非法回退当前分类（初始 animation）；重复同分类不通知；关闭保留上次分类；
  新增 `conceptModelInfoDialogCategory()`/`selectConceptModelInfoCategory()`（关闭时忽略）；
  组件改为 `useSyncExternalStore` 订阅分类，点击/keyboard 写回 store；`PANEL_ACTIONS`
  无参调用保持兼容。
- 状态栏 `ConceptStatusBar` 左侧在 info 按钮之前新增 22×22 geo pin 按钮（`Icon name="pin"`
  16px），点击 `openConceptModelInfoDialog('geo-location')` 真实打开地理位置页（该页仍无
  真实位置数据、保持禁用/空态，不伪造经纬度）；样式/aria/title 本地化，不挤压 hint/
  Measurements。更新 `concept-statusbar.test.ts` 等。
- Statistics “清除未使用项/Purge Unused”：`shell.canCommand('PURGE')` 时启用，点击先关闭
  Model Info（打开真实 Purge 对话框 z-index 60 需可见）再 `shell.runCommand('PURGE')`；
  bare PURGE 由 `local-selectors` 的 purge local selector 打开真实 `PurgeDialog`，读取
  `cad_purge_candidates` 并经唯一 funnel 提交；无本地成功态/无直接 invoke/无假确认。
  `Fix Problems` 保持禁用（AUDIT 是 detect-only，不修复，避免误导）。
- i18n 新增 `concept.model_info.geo.open`、`concept.model_info.statistics.purge_hint`；
  `concept-model-info-units.test.ts` 的“无 runCommand”断言收窄到 UnitsPage slice；
  新增 `concept-model-info-actions.test.ts`。边界：Purge 开真实对话框（非官方即时清空），
  Fix 禁用，Geo 页无真实数据。

## 4. Entity Info Tag 真实编辑（entityinfo-edit）

- `EntityInfoPanel.tsx`/`entity-info.ts`/CSS：Tag 字段在 `selection.rows` 的 `layer` 行
  存在、非 mixed、值非空且 `editable:true` 时变为真实 `<select>`；选项来自 Entity Info
  自己的 `createLayersStore(invoke)` 读取 `cad_layers`（独立于 Tags 面板/Layers 调色板，
  无新 IPC）；当前值解析自 `layer` 行（如 `WALLS (1)` → 裸层名），当前标签即使不在最新
  层表中也保留为真实选项；显示当前标签真实颜色色块（option 内不放颜色）。
- 选择后调用 `shell.applySelectedProperty('layer', name)`（走既有
  `cad_set_selected_property`，不改 properties.ts 语义），不做乐观写值，等 host status
  中 `selection.rows.layer` 回显确认；busy 禁用 + aria-busy；失败显示 property.*/popup.*
  原话（role=alert，title 保留 reason）；超时（8 个状态轮次）显示未确认文案并可重试；
  选择/文档切换丢弃未确认写；读取中/无会话/空层表/读取失败禁用并显示真实状态/重试；
  mixed/非 editable/无 layer 行保持禁用中性 title。Instance/Definition/Type/Toggles/
  Controls 仍只读/禁用；仅 Tag/layer 可写。
- 新增 9 个 `concept.entity_info.tag_*` key；新增 `concept-entity-info-edit.test.ts`，
  更新 `concept-entity-info.test.ts`。边界：WebKitGTK select 外观/真实 host 写入回读 UI
  端到端未运行验证；未在 option 内渲染颜色/当前层标记；旧宿主不送 selectionKey 时极端
  选择切换确认竞态。

## 5. 集成修复与最终验证

- 合并后 `tsc --noEmit` 失败 2 处：`EntityInfoPanel.tsx` 的
  `setTagFailure({ kind:'unconfirmed' })` 缺 `reason`（类型要求 `reason: string|null`）
  → lane 改为 `{ kind:'unconfirmed', reason:null }`（并同步测试构造）。
- 随后 `npm test` 1 处失败：`concept-entity-info-edit.test.ts` 期望旧字面量
  `disabled={!tag.editable || tagBusy}`，实现已改 `const tagDisabled = ...` +
  `disabled={tagDisabled}` → lane 更新断言；复测全绿。
- 合并无冲突失败（含 i18n 自动合并，除主控核对 key 集一致）。

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4176 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BOK9bkSu.css 668,821 B；index-CbhhsTgM.js 4,143,314 B）

python3 scripts/check-i18n.py       PASS: 10217 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6466 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

新增/更新测试与 fixtures：`concept-custom-trays.test.ts`、`concept-manage-trays.test.ts`、
`concept-tray-drag.test.ts`、`concept-tray-submenu.test.ts`、
`concept-menu-completeness.test.ts`、`domain-round50-truth.test.ts`、
`concept-custom-toolbars.test.ts`、`concept-toolbars-dialog.test.ts`、
`concept-chrome-parity.test.ts`、`concept-model-info-actions.test.ts`、
`concept-statusbar` fixture、`concept-entity-info-edit.test.ts`、
`concept-entity-info.test.ts`、`sketchup-2024-concept.json` 等。

## 6. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开各界面；`YACR_PROBE_CAPTURE_FULL` 产出 1920×1011 合成整窗
截图并人工查看（不提交）：

- **Manage Trays**：左侧 Default Tray，右侧 14 面板复选框，“新建…”按钮现在为可用状态，
  未选中自定义托盘时 Rename/Delete 禁用；外观与之前参考一致。
- **Toolbars 对话框**：9 个内置工具栏列表（相机/构造/绘图/编辑/使用入门/大工具集/
  实体工具/标准/视图），新建…可用；未选中自定义行时重命名/删除禁用；选项页签保持。
- **Entity Info（选中 4 条线）**：Tag 字段显示为真实下拉（当前值 0），预览/字段/其他
  属性/在属性面板中编辑布局正常；Info/Controls 页签保持。
- 状态栏左下可见 Geo pin 与 Model Info info 图标（22×22 排布，提示区/Measurements 未
  被挤压）；前几轮界面回归正常；无 AI 插件失败模态。
- **未能自动截图**：自定义 toolbar 创建后的行、New Tray 创建后的自定义托盘窗口、Entity
  Info 切换标签后的 host 写回——这些由纯逻辑/源码测试覆盖，真实 DOM/宿主写入仍未
  verified runtime。

**NOT VERIFIED / 未实现边界**：无参考截图自动像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；多托盘/自定义工具栏/自定义托盘窗口全部页面内 fixed、
会话级不持久化、无 OS 独立窗口；自定义托盘仅 14 内置面板且不支持内部重排；Manage Trays
Delete 直接删除无二次确认、Custom Tray Close 不改变全局可见状态；自定义工具栏创建后
无编辑 UI、Reset All 不删除自定义；Model Info Purge 打开真实 Purge 对话框而非即时清空、
Fix Problems 禁用、Geo 页无数据；Entity Info 仅 Tag/layer 可写，真实 host 写入回读/UI
交互未运行验证；未运行全量 Rust/clippy/wasm 门禁。
