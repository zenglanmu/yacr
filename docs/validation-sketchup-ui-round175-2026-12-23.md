# 概念域 SketchUp 风格 UI 第五十五轮（2026-12-23）

本轮 2 个并发 worktree lane，均为行为不变的结构拆分：Scene Tabs 菜单 overlay 拆分、
Preferences 对话框 chrome + General 页拆分。主控合并、运行前端测试/构建/门禁。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS/用户行为改动，未运行 Rust 定向测试；无可见布局变化，未另拍
整窗截图。

## 1. Scene Tabs 菜单 overlay 拆分（tabs-menu-split）

- `ConceptSceneTabs.tsx` 922→744 行：共享状态与逻辑（data/pending/problem/rename/menu/
  refreshNonce 及 refs、active store、openTabMenu/openTabMenuByKey、dismissTabMenu
  trigger focus 返回、runTabMenu、queueRestore、beginRename、submitRename、
  submitAction、窗口键盘、tab 渲染/空态/loading/error 等）留主体；仅把菜单 overlay 渲染
  改为传 `menu/anchor/label/message/onRun/onDismiss` props。
- 新增 `SceneTabContextMenu.tsx`（187 行，具名导出 `SceneTabContextMenu`，与既有
  `ScenePanelContextMenu.tsx` 命名一致）：原 `SceneTabContextMenu` 函数体（props、rootRef、
  placed/activeIndex 本地 state、useLayoutEffect 放置、role=menu/menuitem/aria/active
  descendant、Arrow/Home/End/Enter/Escape/Tab、pointerdown capture、blur/resize/scroll、
  无 backdrop、菜单切换重置 active）逐字搬移；import 仅 react/context/commands/
  scene-tabs，无回指主体、无循环、不 import CSS。
- `ConceptSceneTabs` 具名导出/props/ShellChrome import/render 不变；无新 state/命令/IPC/
  存储/文案/CSS；未改 `scene-tabs.ts` 语义/菜单模型；原点击恢复（detail 延迟）、双击/F2
  重命名、右键、第 54 轮 Shift+F10/ContextMenu 键盘菜单/门禁/anchor、菜单动作/删除
  确认、focus 返回逐行为保留。
- 测试：新增 223 行 `concept-scene-tab-menu-split.test.ts`（具名导出、旧文件 import+
  render、单处挂载、props 传递、无循环、精确 import 集、display-only、状态所有权、行数
  区间 main 650–780/overlay <1000）；更新 scene-tab-menu/rename/tabs/keymenu/
  scenes-row-menu 测试改读新 module 或精确匹配（overlay 断言原样移至新文件，onContextMenu
  计数按真实两文件核对，useState 合计调用数不变；未放宽断言）。
- **边界**：纯表现层拆分行为零变更；无真实 DOM/键盘/WebView 验证；菜单门禁/anchor、
  删除确认、trigger focus 返回保持原实现。lane 过程曾误改主仓库同名文件，已立即恢复；
  主仓 git status 为空，仅本 worktree 提交。

## 2. Preferences 对话框 chrome / General 页拆分（prefs-dialog-split）

- `ConceptPreferencesDialog.tsx` 770→612 行：保留具名导出 `ConceptPreferencesDialog`、
  props、默认导入路径与宿主 `<ConceptPreferencesDialog />`；共享状态与流程留窗口：
  draft/baseline/loadPhase/loadError/busy/error/pageRefs(statusErrorRef)、draft 读取与
  订阅、confirm、resetWorkspace、readSettings/writeSetting/settle、
  applyConfirmedTheme、Esc/遮罩/焦点/deep-link 键盘导航、各页 controls 接线与 PAGES；
  DOM 顺序/class/aria/key 完全保持。
- 新增 `ConceptPreferencesChrome.tsx`（111 行，具名导出
  `ConceptPreferencesTitleBar`/`ConceptPreferencesSidebar`/`ConceptPreferencesFooter`）：
  只接收 props/回调，无 state/store/host/invoke，import 仅 React、Icon、Translator 类型、
  页面 id 类型；回调语义保持（onClose/onCancel→closeConceptPreferencesDialog、onConfirm→
  () => void confirm()、onSelect→selectConceptPreferencesPage、onPageRef→pageRefs.current）。
- 新增 `ConceptPreferencesGeneralPage.tsx`（136 行，具名导出
  `ConceptPreferencesGeneralPage`；函数体与原 GeneralPage 逐行一致，仅必要 imports）。
- 未改 preferences-draft/settings 语义、其它页面、CSS、i18n、Rust；无新 state/命令/IPC/
  存储/文案。
- 测试：新增 `concept-preferences-chrome.test.ts`（Chrome 三个具名导出/窗口 import+
  render/回调接线/DOM 结构；General 导出/case 'general' 接线/不再内联；import 集/显式
  .ts/.tsx/无循环依赖；state 所有权在窗口、新组件无 state/host/storage/IPC；行数预算
  Dialog <700 且 >=560、Chrome/General <1000；无品牌开发口吻、catalog key 双语存在）；
  更新 dialog/split/settings/workspace-navigation/files/drawing/graphics/
  drawing-selection/theme/drawing-pointer/menu-deeplinks/shortcuts-edit 测试：原来直接
  检查 Dialog 文件中按钮 onClick/页签 onClick/GeneralPage 的断言，改为“窗口传回调 +
  Chrome/General 真正调用回调”的组合断言，强度未放宽；新文件加入无品牌/开发口吻扫描。
  首跑全量 `npm test` 4813/0，无需主控修复。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4813 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BmxNSZtV.css 707,580 B；index-0W3N3HpS.js 4,407,142 B）

python3 scripts/check-i18n.py       PASS: 10551 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6594 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 4813/0）。新增/更新测试：
`concept-scene-tab-menu-split.test.ts`、`concept-preferences-chrome.test.ts` 及上述
既有测试的读取路径/切片更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；两 lane 均为行为不变结构拆分
（未新增用户功能/命令/IPC/i18n/CSS）；未做真实 DOM/视觉验收；无可见布局变化未另拍截图；
本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
