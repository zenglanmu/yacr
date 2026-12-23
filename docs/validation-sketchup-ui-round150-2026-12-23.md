# 概念域 SketchUp 风格 UI 第三十轮（2026-12-23）

本轮 2 个并发 worktree lane：Zoom Window 加入 View 菜单与 Large Tool Set（共享 item）、
Scenes 播放间隔控件拆分（行为不变）。主控合并、修复一处测试合同、运行前端测试/构建/
门禁，并在真实 Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust 改动，未运行 Rust 定向测试。

## 1. Zoom Window 加入 View 菜单与 Large Tool Set（zoomwindow-left）

- `ribbon/panel-items.ts` 导出 `VIEW_ZOOM_WINDOW_ITEM`（id/command `ZOOM WINDOW`、
  labelKey `toolbar.zoom_window`、icon `zoomWindow`、hintKey `toolbar.zoom_window.hint`）
  并替换 `VIEW_NAVIGATE_PANEL` 内联行；`toolbar.ts` CAMERA 组与 `menus.ts`
  CAMERA_NAVIGATE 均直接引用同一对象；topbar 仍通过 `viewNavigateItem()` 取同一对象，
  topbar 顺序不变（ORBIT/PAN/ZOOMIN/ZOOMOUT/ZOOM WINDOW/FIT，Extensions 仍最后）。
- 顺序：menu = ORBIT/PAN/ZOOMIN/ZOOMOUT/ZOOM WINDOW/FIT/VIEWBACK；toolbar camera = 同
  前 + VIEWBACK/CAMERA/WALK/LOOKAROUND/SECTIONPLANES（Section Plane 仍末尾）。
- Help/Shortcuts：未添加跳过逻辑——argument form 本来就可绑定（先例 SECTIONPLANE ON
  等）；`ZOOM WINDOW` 自然进入两者：Help 仅 1 条（label/hint/icon/category view）、
  `CONCEPT_SHORTCUT_COMMANDS` 仅 1 条、`CONCEPT_SHORTCUT_FUNCTIONS` 仅 1 条且 defaultKey
  null；绑定后 `conceptShortcut` 返回 `{kind:'command', command:'ZOOM WINDOW'}`，经既有
  canCommand+submitCommand 派发，无重复/无假条目。无新命令 id（COMMAND_CATALOG/
  LOCAL_CHROME_COMMANDS 不变）、无 CONCEPT_COMMAND_TOOL_KEYS 映射（active 恒不亮）、无
  action/variants/pending、无 IPC/invoke/局部 canCommand、无 i18n/CSS/Rust 改动；
  pendingTools 不变。
- 测试更新：`concept-chrome-parity` 的 `TOP_ONLY_IDS` 改为仅 Search/Extensions（Zoom
  Window 现为真实左栏行）；topbar 测试改为三处同一 item identity 并断言顺序；
  admission/shortcuts/help 增加真实字段/绑定断言；tool-feedback fixture instantCommands
  加 `ZOOM WINDOW`（仍 null active key）；新增 242 行
  `concept-zoom-window-surfaces.test.ts`。**主控修复**：合并后首次全量失败 1 项——
  `concept-domain` 要求每个 command item 的整 token 或基选择器在 knownCommands/local
  中，`ZOOM` 是 argument selector 不在两者；已按 `concept-chrome-parity` 既有逻辑加入
  `split.argument !== null && ARGUMENT_COMMANDS[split.name] !== undefined` 豁免（仍拒绝
  未知基命令），复跑 4606/0。**边界**：argument form 可绑定/可进自定义工具栏候选（由
  CONCEPT_TOOLBAR 派生；id 含空格有 mobileRibbonDomId 先例但未真机验证）；无新功能
  命令/I​PC；未做真实 DOM 点击。

## 2. Scenes 播放间隔控件拆分（scenes-play-split）

- 新增 `ScenePlayInterval.tsx`（169 行）：导出 `ScenePlayInterval` 展示组件与
  `useScenePlayInterval()` hook；播放间隔 state/draft/error、`playDelayRef`、校验/归一化/
  Reset/键盘处理及本地存储读写集中在该模块。
- `ConceptScenesPanel.tsx` 925→845 行：删除原播放间隔 JSX 与状态/处理器，改用
  `useScenePlayInterval()` 并在 Play 与 Update 间渲染 `<ScenePlayInterval ... />`；
  播放计时器、队列、停止逻辑、`scenePlayDelayTimeoutMs(playDelayRef.current)` 仍留
  ScenesBody；DOM 结构/className/id/aria/提示/错误/归一化/写入顺序/播放中禁用/Reset
  默认值/timer 读 ref 语义不变；`scene-play-delay.ts` 未改；无新 IPC/Rust/i18n/CSS。
- 测试：`concept-scenes-play-delay.test.ts` 把原在 ScenesBody 切片内的播放间隔断言
  迁移到新组件真实位置（保留并加强写入顺序/ref/键盘 Enter-Escape/disabled playing/
  timer ref/local-only）；`concept-scenes-panel-split.test.ts` 新增 round150 结构测试
  （新组件具名导出、旧文件 import+render、Play→Interval→Update 顺序、import 集精确、
  无循环、状态所有权、无命令漏斗/IPC/存储泄漏、行数余量）。**边界**：行为零变更；
  新组件 hook 持有本地偏好生命周期，播放状态仍在 ScenesBody；未做真实 DOM 验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  首跑合并后 FAIL 1（concept-domain argument form 合同）→ 主控修正后 PASS:
  tsc（多 tsconfig）+ Node tests 4606 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-Bjtr00Jn.css 706,701 B；index-OV9X4B1D.js 4,342,592 B）

python3 scripts/check-i18n.py       PASS: 10512 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6547 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

新增/更新测试：`concept-zoom-window-surfaces.test.ts`、`concept-chrome-parity.test.ts`、
`concept-help-center.test.ts`、`concept-menu-toolbar-admission.test.ts`、
`concept-shortcuts-edit.test.ts`、`concept-tool-feedback.test.ts`、
`concept-toolbar-variants.test.ts`、`concept-topbar-zoom.test.ts`、`concept-domain.test.ts`、
`concept-scenes-play-delay.test.ts`、`concept-scenes-panel-split.test.ts`。

## 4. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本切换 concept 域；`YACR_PROBE_CAPTURE_FULL` 产出 1920×1011 合成
整窗截图并人工查看（不提交）：

- **Getting Started / Large Tool Set**：顶栏 Search 最左、navigate 组 Zoom In/Out/
  Zoom Window/Zoom Extents、Extensions 最右；左侧工具栏 Camera 组包含 Zoom Window 与
  Section Plane 项（图标）；整体布局/高度正常，无溢出。
- View 菜单 Navigate（含 Zoom Window）/左栏 Zoom Window 实际点击/2D 拖拽/3D 拒绝/
  Shortcuts 绑定未做真实 DOM 验收，由 Node 测试/源码断言覆盖，仍 NOT VERIFIED；Scenes
  播放间隔拆分无界面变化，由测试/源码契约覆盖；前几轮界面回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；Zoom Window 是 ZOOM argument
form（无独立命令 id/active 映射，可绑定快捷键/自定义工具栏但未真机验证）；Scenes 仅
行为不变拆分；未做真实 DOM 点击/键盘验收；本轮无 Rust 改动，未运行全量 Rust/clippy/
wasm 门禁。
