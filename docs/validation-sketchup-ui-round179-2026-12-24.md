# 概念域 SketchUp 风格 UI 第五十九轮（2026-12-24）

本轮 3 个并发 worktree lane：Custom / Docked / Floating 托盘标题与面板头键盘上下文菜单
（Shift+F10 / ContextMenu）。主控合并、修复 docked 测试的两处读取假设、运行前端测试/
构建/门禁与 cargo build；本轮未做真实 DOM/探针验收。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS/用户可见布局改动，未运行 Rust 定向测试；无可见布局变化，未
另拍整窗截图。

## 1. Custom 托盘键盘上下文菜单（custom-keymenu）

- `ConceptCustomTrays.tsx` 594→662 行（+5 行测试/其它改动？最终 662）：复用
  `tray-panel-menu.ts` 的 `trayPanelMenuKey`/`trayPanelMenuAnchor`；新增
  `customTrayPanelMenuTrigger`（仅面板头自身或其 `button.concept-tray__toggle`）与
  `customTrayTitleMenuTrigger`（仅标题栏 header 自身或其 h2；关闭按钮/body 不触发）。
- 面板头 `onKeyDown` 在现有 `onMoveKey` 内先保留 Alt+Arrow 重排，再到目标门禁→共享
  `openMenuByKey`；标题栏 header 新增 `onKeyDown={onTitleKeyDown}`；面板头与标题栏 header
  加 `tabIndex={-1}`（不进 Tab 序）。`openMenuByKey`：IME/keyCode229、Ctrl/Alt/Meta/
  Shift、普通 F10 由 helper 拒绝；识别 Shift+F10/ContextMenu 后先 preventDefault+
  stopPropagation，再按 menuOpen 门禁（已开菜单消费但不重复打开）；anchor 用
  trigger.getBoundingClientRect()→trayPanelMenuAnchor（left/bottom，无假 0）；复用现有
  setMenu/menuRef/首项 focus/Arrow HomeEnd Tab Escape/外点 pointerdown/blur resize
  scroll；新增 menuTriggerRef 记录键盘 trigger，`closeMenu` 在 isConnected 时
  trigger.focus({preventScroll:true})；鼠标 openMenu 置 null，clientX/clientY 路径不变；
  菜单项/dock/manage/拖拽/折叠/右键/aria/无新 state/命令/IPC/存储/文案/CSS 不变。
- 新增 409 行 `concept-custom-trays-keymenu.test.ts`（helper 键位/修饰键/IME/menuOpen/
  anchor/palceContextMenu 翻转、两入口共享 opener、真实 rect/消费顺序、focus 返回、
  菜单键盘/关闭监听、无 invoke/IPC/假 state、拖拽/折叠/右键/菜单动作/aria 不回归、
  i18n/CSS 无品牌开发词）。**边界**：未真实 DOM/键盘/WebView；键盘菜单已开重复键消费但
  不打开；mouse 路径保持；标题栏 tabIndex=-1 不进 Tab 序。

## 2. Docked 托盘键盘上下文菜单（docked-keymenu）

- `ConceptDockedTrays.tsx` 388→467 行：复用 `trayPanelMenuKey`/`trayPanelMenuAnchor`
  （helper 未改）。标题栏 header 加 tabIndex=-1 与 onTitleKeyDown；`titleMenuTrigger`
  只接受 header 自身或其 `.concept-docked-tray__title` 文本，拒绝 undock/close 按钮；
  面板头/折叠 toggle 走现有 `onMoveKey={movePanelByKey}`（共享 CustomTrayPanel 的
  panel-head keydown 覆盖 toggle 冒泡）：保留 Alt+Arrow 重排，非 Alt 时用
  `panelMenuTrigger`（面板头自身或 `button.concept-tray__toggle`）后进 `openMenuByKey`。
- `openMenuByKey`：IME 不消费直接落回；helper 先识别手势→立即 preventDefault+
  stopPropagation（已开菜单等门禁拒绝也消费）→ helper 复核 menuOpen→trigger rect→
  trayPanelMenuAnchor→记录 menuTriggerRef→复用 setMenu/setMenuPlaced；closeMenu 复位
  ref 并在 trigger.isConnected 时 focus({preventScroll:true})；鼠标 openMenu 只加
  `menuTriggerRef.current = null`，clientX/clientY 路径不变；无新 state/命令/IPC/存储/
  文案/CSS；菜单项/focusTrayPanel/dock/折叠/Alt+Arrow/右键/aria/placeContextMenu 保留。
- 新增 351 行 `concept-docked-trays-keymenu.test.ts`。**主控修复**：首跑 2 项失败：
  1) 测试在 docked CustomTrayPanel props 中错误期待 `onContextMenu={openMenu}`（实际
  右键在共享面板组件中，已由 sharedPanel 断言覆盖）→ 移除重复错误断言；2)
  `source.indexOf('role="menuitemcheckbox"')` 命中前置 querySelector 字符串，导致菜单
  顺序断言失败 → 改用精确 `role="menuitemcheckbox"\\n` 标记比较。未放宽其余断言，复跑
  4865/0。**边界**：未真实 DOM/键盘；docked 面板头本体在共享组件中不可聚焦，由可聚焦
  折叠 toggle 冒泡触发；关闭/undock 按钮不触发；IME/普通 F10 不消费。

## 3. Floating 托盘键盘上下文菜单（floating-keymenu）

- `ConceptFloatingTrays.tsx` 399→453 行：新增模块级纯判定
  `floatingTrayMenuTrigger(currentTarget,target)`：仅 header 自身或
  `h2.concept-floating-tray__title` 文本可触发；dock/close 按钮、body 输入/按钮不匹配。
  header 增加 `tabIndex={0}`（真实键盘可达）与 `onKeyDown={onHeaderKeyDown}`；
  `onContextMenu={openMenu}`、拖拽/双击/aria 保留。
- `onHeaderKeyDown`：目标限定→复用 `trayPanelMenuKey`（IME/keyCode229、修饰键）→
  preventDefault+stopPropagation（已识别手势即使菜单已开也消费）→
  `trayPanelMenuAllowed({menuOpen:menu!==null})` 拒绝重复→`trayPanelMenuAnchor(
  trigger.getBoundingClientRect())`→记录 menuTriggerRef→复用 setMenu/menuRef/首项
  focus/Arrow HomeEnd Tab Escape/外点 pointerdown/blur resize scroll；鼠标 openMenu 仅
  置 menuTriggerRef=null，clientX/clientY 不变；closeMenu 优先 trigger.focus
  （isConnected）否则原 trayRef.focus；restoreFocus=false（Make Tray/Close）不变；无新
  state/命令/IPC/存储/文案/CSS/假打开；菜单模型/Make Tray/Close/focusTrayPanel/拖拽/
  定位/折叠/右键/aria 不变。
- `tray-panel-menu.ts` 58→67 行：仅追加通用纯 helper `trayPanelMenuAllowed(guards)` 返回
  `!guards.menuOpen`；`trayPanelMenuKey`/`trayPanelMenuAnchor` 语义未动。
- 新增 301 行 `concept-floating-trays-keymenu.test.ts`（helper/锚点/placeContextMenu
  翻转、源码目标限定/真实 rect/prevent-stop-gate 顺序/trigger 记录/关闭 focus 返回、
  鼠标路径不变、菜单键盘/关闭监听不回归、无 invoke/cad_command/@tauri-apps/
  localStorage/createPortal、useState 仍 5、菜单动作/拖拽/停靠/关闭/双击/右键/aria/
  Escape、i18n 三键/CSS 无品牌）。**边界**：header tabIndex=0 新增一个 Tab 停靠点
  （初始 focus 仍在 section）；未真实 DOM/OS 键盘；共享 helper 仅加一个纯函数。

## 4. 最终验证

```text
(cd apps/desktop-ui && npm test)
  首跑合并后 FAIL 2（docked 测试读取假设）→ 修正后 PASS:
  tsc（多 tsconfig）+ Node tests 4865 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BmxNSZtV.css 707,580 B；index-RXctiyFM.js 4,415,481 B）

python3 scripts/check-i18n.py       PASS: 10551 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6616 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  首跑因 /home 磁盘满（No space left on device）失败；清理 target/debug/incremental 与
  /tmp 临时下载后重跑 EXIT 0（1m29s）
```

合并后新增/更新测试：`concept-custom-trays-keymenu.test.ts`、
`concept-docked-trays-keymenu.test.ts`、`concept-floating-trays-keymenu.test.ts`；主控另
提交测试修正 `test: align docked tray menu assertions with shared panel`。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；无真实 DOM 探针/截图；菜单已开
重复手势消费但不重复打开，IME/普通 F10/修饰键交回原 owner；鼠标右键路径保持；本轮无
Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
