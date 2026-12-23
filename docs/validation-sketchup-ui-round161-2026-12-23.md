# 概念域 SketchUp 风格 UI 第四十一轮（2026-12-23）

本轮 2 个并发 worktree lane：拆分 Scenes 行渲染、拆分 Outliner 行渲染（行为不变，释放
1000 行上限压力）。主控合并、运行前端测试/构建/门禁；本轮无可见布局变化，未另拍整窗
截图。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS 改动，未运行 Rust 定向测试；未做真实 DOM/视觉验收。

## 1. Scenes 行渲染拆分（scenes-row-split）

- 新增 `ScenePanelRow.tsx`（240 行）：具名导出 `ScenePanelRows` + `ScenePanelRow`；
  仅展示列表/行主按钮/缩略图/标题/meta/active 标识/删除确认条/内联重命名编辑器；只接
  props 与回调；import 集精确为 `react`（type）、`../../context.ts`（仅 useI18n）、
  `../../icons.tsx`、`./scenes-panel.ts`（scenePanelMeta）、`./scenes.ts`（type
  SceneRow）；无 state/ref/effect/store/shell/invoke/命令/存储。
- `ConceptScenesPanel.tsx` 897→831 行：移除行 JSX，改 import+render
  `<ScenePanelRows …/>`；保留全部共享状态/handlers（submitAction/beginRename/
  submitRename/cancelRename/navigateRow/rowKeyTargetAllowed/rowKeyDown/openRowMenu/
  dismissRowMenu/runRowMenu/播放 timer/queue/pointerdown/cleanup/active/fresh-read）、
  ScenesBody 具名导出、CSS import 与 tray 挂载链；新增 renameProblemText 派生展示值传
  行组件。
- 保留 data-scene-name/aria-current/data-active/aria-keyshortcuts/focus-visible 目标类/
  onKeyDown 行主按钮绑定/confirm/rename 条/右键 li handler/全部 CSS class；DOM 无新增
  wrapper（Rows 返回原 `<ul>`，Row 返回原 `<li>`）；ScenePanelContextMenu/
  ScenePlayInterval/scene-row-focus/scenes-panel/Tabs/CSS/i18n/Rust 未改。
- 测试更新 `concept-scenes-panel/active/play/row-arrows/row-keyboard/row-menu`（行
  标记/属性断言改读 ScenePanelRow.tsx，handler/状态断言仍读 panel；未删减/放宽，保留
  事件/回调/状态所有权/行数断言）；新增 `concept-scenes-row-split.test.ts`（行组件
  导出/旧文件 import+render/tray 链/精确 import 集/无循环/display-only/状态所有权/
  行数 <850/<1000/旧行标记已移出 panel）。**边界**：仅表现层拆分，行为/文案/aria/
  class/data/CSS 零变更；未真实 DOM/视觉验收。

## 2. Outliner 行渲染拆分（outliner-row-split）

- 新增 `outliner-row.tsx`（284 行）：具名导出 `OutlinerRow`/`OutlinerRowProps` 承接行
  `<li>` 及所有行内展示 JSX（caret/kind 图标/inline rename input+保存取消/可选择名称
  button 或 member span/hidden 标记/eye/移出分组/上移下移/rename pencil/li
  contextMenu/keyDown/draggable/dragStart/dragOver/drop 绑定/paddingInlineStart）。
- `outliner-body.tsx` 886→752 行：仍拥有全部状态与逻辑（13 useState、1 useRef、
  openRowMenu/runRowMenu/rowRenameKeyDown/rowDeleteKeyDown/outlinerRowNameKeyDown/
  rowRenameDoubleClick/select/toggle/reorder/groupSelected/hide/show/beginRename/
  commitRename/removeFromGroup/dropOnGroup/dropToUngroup/dragKeys/selected/renaming/
  rowMenu/collapsed 集/eraseSelection/zoomToSelection）；拖拽处理抽为 body 内 beginDrag/
  rowDragOver/rowDrop（同 groupEditCommand/selectedOutlinerIds/setDragKeys 语义）；
  能力门控与 disabled 计算留 body 作为 props（canMoveUp/Down、canRemoveFromGroup、
  canSaveRename、showRenameButton、canShow/Hide、canGroupEdit、canRename）；子组件
  无 state/effect/ref/命令/IPC/存储/CSS/i18n/循环 import。
- OutlinerBody 导出与 tray-panels 重导出/tray-body 挂载链未改；outliner-row-menu.tsx/
  outliner.ts/CSS/i18n/Rust 未触碰。测试更新 `concept-outliner-panel.test.ts`（原源码
  断言按真实位置改读 outliner-row.tsx 与 body 切片，未删/放宽；useState 断言改 body
  13+menu2+row0=15；useRef body1+row0；新增结构测试：OutlinerRow/Props 具名导出、body
  import OutlinerRow as OutlinerRowView + 渲染、无反向 import/无循环、import 集仅 react/
  context/icons/outliner、无 hook 状态/effect/ref/命令/IPC/存储/全局事件、body 650–780
  行且 row≤1000）、`concept-outliner-arrows.test.ts`（导航 handler 仍读 body；行名称
  button/member span/唯一导航绑定/行 F2+Delete 唯一绑定及行手势改读 outliner-row.tsx
  props；保留 body 13/1 与 row 0/0）；`outliner.test.ts` body 断言仍匹配。**边界**：
  纯表现层拆分，行为/文案/aria/class/data/CSS 零变更；未真实 DOM/键盘/拖拽验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4695 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BTqGsYug.css 707,097 B；index-CtbSHdFf.js 4,365,707 B）

python3 scripts/check-i18n.py       PASS: 10531 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6563 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 4695/0）。新增/更新测试：
`concept-scenes-row-split.test.ts`、`concept-scenes-panel/active/play/row-arrows/
row-keyboard/row-menu.test.ts`、`concept-outliner-panel.test.ts`、
`concept-outliner-arrows.test.ts`。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；两 lane 均为行为不变拆分
（未新增用户功能/命令/IPC/i18n/CSS）；未做真实 DOM/视觉验收；本轮无可见布局变化未另拍
截图；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
