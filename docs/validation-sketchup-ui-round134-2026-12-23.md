# 概念域 SketchUp 风格 UI 第十四轮（2026-12-23）

本轮 4 个并发 worktree lane：Scene Tabs 双击/F2 重命名、Outliner 行右键菜单、Manage Trays
删除确认、Model Info Credits + Rendering 真实只读信息。主控合并、修复类型/断言问题、运行
前端测试/构建/门禁，并在真实 Linux 宿主做合成 DOM/IPC 探针与截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图与一次 Scenes Tab 重命名端到端探针（合成 DOM 事件 → `SCENE RENAME` → `cad_scenes`
回读；非真实鼠标/键盘）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI 缩放或
其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView 重启；
本轮未运行 Rust 定向测试（本轮无 Rust 改动），但 `cargo build` 通过。

## 1. Scene Tabs 双击/F2 重命名（scene-tab-rename）

- `ConceptSceneTabs.tsx`：tab 支持 `onDoubleClick` + `F2` 进入行内重命名
  （`aria-keyshortcuts="F2"`）；受控 input 预填当前名、autoFocus、聚焦全选、Enter 提交、
  Escape 取消、blur 取消（in-flight rename 时 blur 不取消以保留重试）。单击 restore 增加
  400ms 延迟（`SCENE_TAB_CLICK_DELAY_MS`）以消歧双击：`sceneTabClickIntent(detail)` 判定
  detail 0 键盘立即 restore、detail 1 延迟、detail >=2 忽略，确保双击第一击不误触
  `SCENE RESTORE`；双击不改变 active。
- 提交复用 `scenes-panel.ts` 的 `sceneRenameValidationError`/`sceneRenameProblemText`
  （空/控制/255/大小写不敏感重复排除自身）与 `scene-tabs.ts` 的 quote-aware
  `sceneRenameCommand`；唯一 `shell.submitCommand`，accepted 后新鲜读 `cad_scenes`；
  失败（host/result/unconfirmed/Promise reject）保留编辑状态、显示宿主原话、不误报成功，
  effect 重新聚焦 input 便于 Enter 重试。成功确认用新增 `sceneRenameStoredName(scenes,
  from, to)`（新名存在且旧名消失；纯大小写变化要求存储拼写等于请求拼写），确认后才
  `renameActiveScene(documentLabel, current.name, stored)`（只在 active === 旧名时 rekey），
  随后 `syncActiveSceneScenes`；非 active tab 改名不改 active、新名不自动激活；外部删除/
  改名时关闭编辑并同步 active。CSS `.concept-scene-tabs` scope；i18n +3
  `concept.scene_tabs.rename_{input,failed,unconfirmed}`（复用 scenes.rename_* 校验文案）。
- 新增 `concept-scene-tab-rename.test.ts`（445 行），更新 scene-tabs/scenes-active 测试。
  **边界**：单击 tab restore 等待 400ms（键盘仍即时）；Tabs 复用 scenes-panel 校验 helper；
  Scenes 面板的确认逻辑对纯大小写改名仍可能判 unconfirmed（Tabs 用严格 helper 支持）；
  in-flight rename 期间 Escape 隐藏编辑器但命令继续；未做真实 DOM/键盘验收（主控只做了
  合成 dblclick/Enter 探针，见 §6）。

## 2. Outliner 行右键菜单（outliner-menu）

- `outliner.ts` 新增纯模型 `buildOutlinerRowMenu`/`outlinerMenuItems`/
  `OUTLINER_MENU_ITEMS`/`OUTLINER_MENU_SECTIONS`：菜单项固定为 Zoom Selection
  （`ZOOM OBJECT`）、Erase（`ERASE`）、Rename（复用 beginRename 行内编辑）、Hide/Show
  （按 row.hidden 切换 `HIDEOBJECTS`/`SHOWOBJECTS`）、Group Selected（`GROUP CREATE`，条件
  同按钮）、Remove from Group（`GROUPEDIT "<parent>" REMOVE`，条件同行内移除按钮）。启用
  条件复用现有按钮/门控（宿主 selection>0、canCommand、group 名合法、非正在重命名）；
  禁用项中性 title（no_selection/unavailable/rename_unavailable/not_selectable/
  menu_unavailable）；command 仅真实命令。
- `outliner-body.tsx`：每行 `<li onContextMenu>` 阻止默认并打开受控浮层；右键未选中且
  selectable 的行先复用 `select(row,false)` 走宿主选择 wire；已在多选中的行保持多选；
  非 selectable 成员行不改选择；行内按钮（眼睛/重命名/移动/移除/折叠/toggle）和
  input/textarea/select 不弹菜单（行名称 button 允许打开）；动作分支复用现有 handlers，
  先关菜单再 dispatch，失败走原有错误展示。浮层复用 `commands/context-menu.ts` 的
  `placeContextMenu`/`nextEnabledIndex`/`edgeEnabledIndex`：role=menu、menuitem、
  aria-activedescendant/aria-disabled/title、Escape/Tab 关闭并焦点返回行、Arrow/Home/End/
  Enter 键盘导航、点击外/blur/resize/scroll 关闭、无 backdrop；无新依赖/IPC/Rust。
- CSS 新增 `.concept-outlinerpanel__menu` active/disabled/separator；i18n +3
  `concept.outliner.menu_label/menu_unavailable/rename_unavailable`；测试扩展
  outliner/concept-outliner-panel。**边界**：Zoom/Erase 仍以宿主 selection 为唯一门控
  （右键先发选择请求，宿主更新前短暂窗口与现有按钮行为一致）；行名称 button 是唯一允许
  右键开菜单的 button；未做真实 DOM/WebView 点击验证。

## 3. Manage Trays 删除自定义托盘确认（tray-delete-confirm）

- `manage-trays-dialog.ts` 新增确认态模块 store（pendingDeleteTrayId + listeners）：
  `manageTraysDeleteConfirmTrayId`、subscribe、`requestManageTraysDelete` 只接受当前选中
  自定义托盘（Default/未知/非选中返回 false 不删）、`cancelManageTraysDelete`、
  `confirmManageTraysDelete` 才调用现有 `deleteConceptTray(id)`（失败清确认返回 false、
  不改选中、不假成功；成功清确认并选回 Default）；打开/关闭/切换选中/New 清确认；订阅
  tray-layout 在托盘外部删除/reset 时清确认并把消失的自定义选中归位 Default（防 id 复用
  误绑）。
- `ManageTraysDialog.tsx`：Delete 改为 beginDelete（不直接删）；窗口内部嵌套确认层
  （role=alertdialog/aria-modal/labelledby/describedby，文案含托盘名与“面板回默认托盘”），
  Cancel/确认真实接线；确认层 backdrop 只取消确认；Escape 先取消确认不关窗口；关闭窗口
  仍清确认；Tab 焦点陷阱限制在两个按钮，打开聚焦 Cancel，取消后焦点回 Delete，成功删除
  后因 Delete disabled 回退第一个面板勾选框；托盘被外部删除时 effect 兜底清确认；确认
  失败显示 `concept.trays.delete_failed`（role=alert）；组件内无 deleteConceptTray 直调。
- CSS 窗口 `position:relative` + confirm-layer absolute/inset/z-index + confirm 样式；
  i18n +5（delete_confirm_title/message/confirm/cancel/delete_failed）；测试扩展
  concept-manage-trays/concept-custom-trays。**边界**：确认态对选中变化/外部删除/Reset
  敏感，仅切换面板可见性不关确认；确认时只聚焦两个按钮；未做真实 DOM/键盘/WebView 验收；
  无第二条 portal/无 Rust 改动。

## 4. Model Info Credits + Rendering 真实只读信息（modelinfo-credits）

- `ConceptModelInfoDialog.tsx` Credits 读取真实 `status.documentProperties.author`，
  Rendering 读取 `visualStyle`、`bodyEdges`、`bodyEdgeColor`、`guideStyle`；Claim 按钮与
  anti-aliased 开关保持禁用中性 title（无后端，不假成功）。新增 `model-info-credits.ts`
  （50 行，状态 loading→no-document→author→empty；author 原样返回）与
  `model-info-rendering.ts`（157 行，映射真实视觉样式 tokens/styleLabelKey、边线开关、边线
  颜色 hex + swatch、参考线颜色与虚线/实线；缺失/非法一律 unavailable，不用默认值；loading
  与无文档全部行 unavailable）。CSS 新增只读列表/值行/色块 scope；i18n 各 +15
  `concept.model_info.credits.*`/`rendering.*`；新增 `concept-model-info-credits.test.ts`
  （406 行），更新 `concept-model-info.test.ts` 扫描。**边界**：未做真实 DOM/截图；只读
  真实状态，无可写命令；缺失字段显示中性不可用而非默认；未改其它 Model Info 页。

## 5. 集成修复与最终验证

- `tsc` 失败：`apps/desktop-ui/src/domains/ui/outliner-body.tsx(490,30)` 的 `rowMenu`
  possibly null（`menuRow === null ? null : build(... rowMenu.key)` 未被 TS 收窄）→ 改为
  `rowMenu !== null && menuRow !== null ? ... : null`。
- `npm test` 1 处失败：`concept-model-info-credits.test.ts:256` 期望精确
  `className="concept-model-info__credits-list"`，实现为
  `className="concept-model-info__list concept-model-info__credits-list"` → 断言改为真实
  完整 class（保留意图，未放宽行为断言）。复测全绿。

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4388 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-C3l_SHhJ.css 686,110 B；index-BpF8OfGu.js 4,247,915 B）

python3 scripts/check-i18n.py       PASS: 10363 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6507 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

新增/更新测试与 fixtures：`concept-scene-tab-rename.test.ts`、
`concept-scene-tabs.test.ts`、`concept-scenes-active.test.ts`、`outliner.test.ts`、
`concept-outliner-panel.test.ts`、`concept-manage-trays.test.ts`、
`concept-custom-trays.test.ts`、`concept-model-info-credits.test.ts`、
`concept-model-info.test.ts`。

## 6. 真实 Linux 宿主截图与探针审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM/IPC 脚本打开界面并回读；`YACR_PROBE_CAPTURE_FULL` 产出 1920×1011
合成整窗截图并人工查看（不提交）：

- **Scene Tabs 重命名端到端探针**：`SCENE SAVE Overview` 创建场景后，对 tab 派发
  `dblclick` → 出现重命名 input（`hasInput:true`），输入 `Tab Renamed` 并对 input 派发
  Enter keydown；等待后 `cad_scenes` 回读 `["Tab Renamed"]`，tabs 文本 `["Tab Renamed",
  ""]`；证明前端 DOM 输入→SCENE RENAME 命令→宿主表更新/列表刷新链路真实可用（合成事件，
  非真实鼠标/键盘）。截图显示 tab 已更新为 `Tab Renamed`。
- **Outliner 右键菜单**、**Manage Trays 删除确认**、**Model Info Credits/Rendering**
  的 DOM/点击/键盘交互本轮未截图/未真实点击；由 Node 契约/源码断言覆盖，仍 NOT
  VERIFIED。前几轮界面回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图自动像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；Scene Tabs 单击 restore 增加
400ms 延迟、纯大小写改名在 Scenes 面板可能 unconfirmed、Tabs 无双击以外的上下文；Outliner
菜单以宿主 selection 门控、右键先请求选择；Manage Trays 确认态对选中/外部删除/Reset
敏感、只聚焦两个按钮；Model Info Credits/Rendering 只读、缺失字段 unavailable；未运行
全量 Rust/clippy/wasm 门禁。
