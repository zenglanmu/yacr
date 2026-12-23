# 概念域 SketchUp 风格 UI 第五十七轮（2026-12-23）

本轮 2 个并发 worktree lane，均为行为不变的结构拆分：Outliner body chrome 拆分、
MaterialsPanel Edit 表单拆分。主控合并、运行前端测试/构建/门禁。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS/用户行为改动，未运行 Rust 定向测试；无可见布局变化，未另拍
整窗截图。

## 1. Outliner body chrome 拆分（outliner-body-split）

- `outliner-body.tsx` 786→644 行：保留实际具名导出 `OutlinerBody`（无 props、tray 链
  兼容）与全部共享状态（13 个 useState、1 个 useRef）、选择/重命名/确认/菜单/键盘 F2/
  Delete/方向键/HomeEnd/第 53 轮 Shift+F10/ContextMenu、right-click 菜单、拖拽/重排/
  分组/取消分组/隐藏/缩放/擦除/刷新等；渲染改为挂载三个展示组件。
- 新增 `outliner-toolbar.tsx`（78 行）：搜索框 + 全部展开/折叠按钮；
  `outliner-body-header.tsx`（136 行）：Zoom/Erase 操作、hint、错误 alert、搜索栏汇总、
  分组名输入、读/选择错误；`outliner-list.tsx`（242 行）：空/加载/无匹配态、行列表（含
  行展示 prop 推导与 OutlinerRow 渲染）、ungroup 投放区、truncated、show-all。新组件仅
  props/回调，list 仅用纯 helper（groupRenameCommand/groupEditCommand/
  outlinerRowDeletable/reorderPlan）推导展示 flag，能力门仍由 body 以 gates 传入；
  matchedKeys 原样传 view.filter.matchedKeys；无 state/命令/IPC/存储/CSS/循环 import；
  import 集仅 context/icons/react type/outliner.ts/outliner-row.tsx，显式 .ts/.tsx。
- DOM 顺序（toolbar → header → list → OutlinerRowMenu）/class/aria/disabled/title/
  onClick/data/滚动/CSS 保持；未改 outliner-row/row-menu/outliner.ts 语义、CSS/i18n/
  Rust；无新 state/命令/IPC/存储/文案。
- 测试：更新 `concept-outliner-panel.test.ts`/`concept-outliner-arrows.test.ts` 读真实新
  组件/切片（保留并补强断言）；新增 569 行 `concept-outliner-chrome.test.ts`（结构/所有
  权/import 集/无循环/DOM/行数/文案）；keymenu/outliner 等断言仍在 body 且静态对照通过。
- **边界**：纯表现层拆分，行为预期零变更；lane 未运行 tsc/测试，主控首跑 4829/0 确认；
  未真实 DOM/WebView/视觉验收。

## 2. MaterialsPanel Edit 拆分（materials-panel-split）

- `MaterialsPanel.tsx` 699→470 行：保留实际入口导出 `MaterialsBody`、tray re-export、
  共享状态/owner、draft、真实命令分发、create/copy/delete/save/cancel、previewEntry/
  opacityPercent/textureValid/canSave/canDelete/draftInvalid、name 行、tabs、notice、
  底部 actions、mode menu、tile refs/grid 键盘、选择/预览模式。
- 新增 `MaterialsPanelEdit.tsx`（318 行，具名导出 `MaterialsPanelEdit`/
  `MaterialsPanelEditProps`）：Edit 表单区（texture/color/opacity/PBR 禁用行/编辑提示/
  Save-Cancel-Delete 按钮 markup）与原 `MaterialOpacityField`（连同既有局部 opacity 文本
  useState/useEffect 逐字搬移，非新增共享 state）；传入子组件仅 props/回调
  （onSave=commitEdit、onCancel=cancelEdit、onDelete=removeSelectedMaterial、
  onTextureChange=updateTexture、onColorChange=updateColor、onOpacityCommit=
  updateOpacityPercent）；canDelete = canEditMaterial && deleteCommand !== null 与原
  disabled 条件等价。
- props/DOM 顺序/class/aria/disabled/title/onClick/onChange/data 保持不变；未改 Gallery/
  Preview/materials-panel.ts 语义、CSS/i18n/Rust；无新状态/命令/IPC/存储/文案。状态按
  真实位置更新：panel 6 useState/2 useEffect/1 useRef/2 useMemo/1 useSyncExternalStore/
  invoke 3；edit 1 useState/1 useEffect；合计仍为 7/3。Edit import 仅 react/context/
  materials-panel.ts/type-only materials.ts，无回指/无循环。
- 测试：更新 materials-split/keys/panel/persistence 扫描改读真实组件/切片，未删/放宽
  断言；新增 309 行 `concept-materials-edit-split.test.ts`（具名导出、panel import+
  render+DOM 顺序、Edit DOM/aria/class/disabled/title/onClick、精确 import 与显式扩展
  名、无循环、Edit 纯度、state 所有权、行数 band panel 450–600/edit <1000、无品牌/CJK、
  双语 key）。
- **边界**：纯结构拆分，行为/可见布局预期零变更；未真实 DOM/键盘/WebView/截图验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4829 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BmxNSZtV.css 707,580 B；index-9RMpArs2.js 4,411,500 B）

python3 scripts/check-i18n.py       PASS: 10551 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6606 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 4829/0）。新增/更新测试：
`concept-outliner-chrome.test.ts`、`concept-materials-edit-split.test.ts` 及上述既有
测试的读取路径/所有权/行数 band 更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；两 lane 均为行为不变结构拆分
（未新增用户功能/命令/IPC/i18n/CSS）；未做真实 DOM/视觉验收；无可见布局变化未另拍截图；
本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
