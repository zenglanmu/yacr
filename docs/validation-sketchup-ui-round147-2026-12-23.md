# 概念域 SketchUp 风格 UI 第二十七轮（2026-12-23）

本轮 2 个并发 worktree lane：Getting Started 顶栏真实 Zoom Window 按钮、Scenes 面板主体
拆分（降低 1000 行压力）。主控合并、修复一处测试期望、运行前端测试/构建/门禁，并在真实
Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust 改动，未运行 Rust 定向测试。

## 1. Getting Started 顶栏 Zoom Window（topbar-zoom）

- `toolbar.ts` 从 `ribbon/panel-items.ts` import `VIEW_NAVIGATE_PANEL`，新增
  `CONCEPT_TOP_ZOOM_WINDOW_ID='ZOOM WINDOW'` 与 `viewNavigateItem()`，复用 View > Navigate
  面板同一个 `ZOOM WINDOW` item（identity 相同，不复制/新造）：`command:'ZOOM WINDOW'`、
  `labelKey:'toolbar.zoom_window'`、`icon:'zoomWindow'`、`hintKey:'toolbar.zoom_window.hint'`。
  `CONCEPT_TOP_TOOLBAR` 的 navigate group 变为 ORBIT/PAN/ZOOMIN/ZOOMOUT/ZOOM WINDOW/FIT
  （Zoom Out 与 Zoom Extents 之间）；Search 仍最左、Extensions 仍最右、FIT 仍倒数第二。
- 选择 top-only：不进入 `CONCEPT_TOOLBAR` 左栏/菜单/Help/快捷键/命令目录；不改
  `panel-items.ts` 语义；无新命令/IPC/Rust/i18n/CSS；点击仍走 TopToolButton→
  `itemEnabled`/`runItem`→`shell.runCommand('ZOOM WINDOW')`。无新 action；顶栏 action
  仍为 `['conceptExtensionManager','conceptSearch','select']`。真实行为由 host
  `ZOOM WINDOW`：arm 两角 capture（2D 可用；3D 按 `zoom.window.requires_2d` 拒绝），
  下一 2D 主拖拽矩形 release 派发 ZoomWindow；前端未加局部 3D 门控，3D 拒绝由 host
  原话显示；准入按现有命令层（无文档结论与裸 ZOOM 一致，不新增 document 规则）。
- 更新 `concept-chrome-parity`（顶栏顺序加入 ZOOM WINDOW；TOP_ONLY_IDS 精确允许 Search/
  Zoom Window/Extensions；已知命令检查用 splitCommandText + 允许 ARGUMENT_COMMANDS 基
  选择器）；新增 239 行 `concept-topbar-zoom.test.ts`（navigate 顺序与 View navigate
  item identity；command/label/icon/hint/无 action/variants/pending；不入左栏/catalog/
  shortcut；无 active-tool capture；admission LOADED/concept、无 status/pending
  unavailable、host 无 ZOOM unsupported、no-document 与裸 ZOOM 同 kind/reason；
  TopToolButton 共享 funnel、无 invoke/局部 canCommand、组件不特判 ZOOM WINDOW；中英
  label/hint 复用无品牌开发词）。
- **主控修复**：合并后首次全量测试失败 1 项——测试把 no-document 的
  `admitCommandText(item.command)` 与 `admitCommandText('ZOOM')` 做整个对象 deepEqual，
  但 admitted 对象的 command 字段分别是 `ZOOM WINDOW` 与 `ZOOM`；改为断言 kind/
  reasonKey 相同（保留“与裸 ZOOM 同准入”的意图），复跑 4580/0。**边界**：top-only 不带
  Help/快捷键/菜单完整性风险；无文档时共享准入不因 documentLabel null 禁用（与裸 ZOOM
  一致）；3D 拒绝由 host；未做真实 WebView 点击/截图验收（主控合成截图见 §4）。

## 2. Scenes 面板主体拆分（scenes-split）

- 新增 `ScenePanelContextMenu.tsx`（187 行）：从 `ConceptScenesPanel.tsx` 移出
  `ScenePanelContextMenu` 与 `ScenePanelMenuProps`，逐字迁移（唯一差异 export/imports/
  头注释）；只接 props（menu/anchor/label/message/onRun/onDismiss），仅保留自身
  placed/activeIndex 两个 useState、useLayoutEffect 定位、键盘/外点/blur/resize/scroll
  关闭；不 import ConceptScenesPanel/shell/invoke/active-store/CSS。
- `ConceptScenesPanel.tsx` 998→819 行：移除已迁移组件，改 import 并继续渲染；主体/状态/
  JSX/aria/CSS 原样；共享状态（pending/playing/playTimer/playQueue/playAwaiting/
  playConfirmed/playSubmit/playDocument/sceneNames/readSequence/active store/openRowMenu/
  runRowMenu/dismissRowMenu/pointerdown/unmount cleanup）全部留在 ScenesBody；无新 IPC/
  Rust/i18n/CSS；`scenes-panel.ts`/`scene-tabs.ts`/`ConceptSceneTabs` 未改。
- 测试：`concept-scenes-row-menu.test.ts` 3 处原扫 panel 的菜单断言改读新模块（helper
  import 列表、onContextMenu 计数 2→panel1+menu1、overlay 键盘/aria/placement；未删/放宽）；
  新增 `concept-scenes-panel-split.test.ts`（结构：旧文件仍 export ScenesBody/不再定义
  ScenePanelContextMenu/仍 import 并 render；tray-display-bodies re-export 与 tray-body
  兼容；menu 模块具名导出/唯一 import 集/无循环/无 shell/submitCommand/invoke/active-
  setter/localStorage；状态所有权与清理保留）。**边界**：行为零变更；测试对 menu 模块
  import 集精确断言，后续加 import 需同步；未做真实 DOM 验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  首跑合并后 FAIL 1（上述 no-document command 字段比较）→ 主控修正后 PASS:
  tsc（多 tsconfig）+ Node tests 4580 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-D8Am2cW-.css 704,037 B；index-DgcWY6sX.js 4,336,810 B）

python3 scripts/check-i18n.py       PASS: 10502 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6537 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

新增/更新测试：`concept-topbar-zoom.test.ts`、`concept-chrome-parity.test.ts`、
`concept-scenes-row-menu.test.ts`、`concept-scenes-panel-split.test.ts`。

## 4. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本切换 concept 域；`YACR_PROBE_CAPTURE_FULL` 产出 1920×1011 合成
整窗截图并人工查看（不提交）：

- **Getting Started 顶栏**：Search 最左；navigate 组显示 Zoom In、Zoom Out、新增 Zoom
  Window（magnifier+框图标）、Zoom Extents；最右 Extension Manager 图标；整体高度/
  分组/布局正常，无溢出。
- Zoom Window 实际点击/2D 拖拽取景/3D 拒绝未做真实 DOM 验收，由 Node 测试/源码断言覆盖，
  仍 NOT VERIFIED；Scenes 面板拆分无界面变化，由测试/源码契约覆盖；前几轮界面回归
  正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；Zoom Window 为 top-only
command（不入左栏/菜单/Help/快捷键），2D capture/3D 拒绝由 host，无文档准入与裸 ZOOM
一致；Scenes 仅文件拆分行为零变更；未做真实 DOM 点击验收；本轮无 Rust 改动，未运行
全量 Rust/clippy/wasm 门禁。
