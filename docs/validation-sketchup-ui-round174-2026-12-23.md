# 概念域 SketchUp 风格 UI 第五十四轮（2026-12-23）

本轮 2 个并发 worktree lane：Scene Tabs 标签键盘上下文菜单、托盘面板头键盘上下文菜单
（Shift+F10 / ContextMenu）。主控合并、运行前端测试/构建/门禁，并用合成 DOM 探针验证
打开。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + P620 合成 DOM 探针（非真实
键盘/OS）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI 缩放或其它平台运行时
验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView 重启；本轮无 Rust/
i18n/CSS 改动，未运行 Rust 定向测试；未另拍整窗截图（无可见布局变化）。

## 1. Scene Tabs 键盘上下文菜单（tabs-keymenu）

- `scene-tabs.ts` +67：新增纯 helper `sceneTabContextMenuKey`（Shift+F10 拒绝 Ctrl/Alt/
  Meta；ContextMenu 无任何修饰键；IME composing 返回 null）、`sceneTabMenuAnchor`
  （rect {x:left,y:bottom}，不假 0）、`sceneTabMenuAllowed`（busy/restoreDisabled/
  renaming/menuOpen 任一成立禁用键盘菜单）及类型导出。
- `ConceptSceneTabs.tsx` 918 行（+41）：新增 `openTabMenuByKey`，仅 tab button 本身
  （target===currentTarget + class 校验），IME/keyCode229 守卫；识别手势先
  preventDefault+stopPropagation（门禁拒绝时也消费键，避免漏到全局 F10/浏览器菜单）；
  允许时用 getBoundingClientRect() 取 anchor，复用现有 setMenu({rowName,x,y,
  phase:'main',trigger:event.currentTarget}) 打开现有菜单，不做任何命令/状态/焦点变更；
  tab onKeyDown 在 F2 分支之前调用；鼠标 openTabMenu/click queueRestore/双击/F2/
  window keydown/menu 键盘/Escape/外点关闭/aria/trigger.focus 返回均未改；CSS/i18n
  未改（无新 key）。
- 新增 299 行 `concept-scene-tabs-keymenu.test.ts`：helper 键位/修饰键/IME/anchor+
  placeContextMenu 翻转/门禁矩阵；源码仅 tab button/target 限定/先消费后门禁/真实 rect/
  trigger/无假 0 坐标/无 invoke/新 IPC/命令/新 state（useState 9 处）/无存储；F2/双击/
  click/右键路径与 tab 菜单动作/键盘/aria/focus 返回不回归（完整菜单项 id 复用 biz
  模型）；i18n 键集一致与 CSS 无品牌/无 URL/selector 全 scoped。**边界**：真实 WebView
  Shift+F10/ContextMenu 事件未实机；ContextMenu 后可能仍派发 contextmenu（已 prevent/
  stop，沿用 Scenes/Outliner 模式；鼠标 openTabMenu 原守卫未加 menuOpen 保持既有）；
  键盘菜单在 busy/restoreDisabled/renaming/menuOpen 只消费不打开；焦点由既有
  dismissTabMenu trigger→tab 返回；anchor tab rect left/bottom 由 placeContextMenu
  翻转/裁边；无 i18n/CSS 改动。

## 2. 托盘面板头键盘上下文菜单（tray-panel-keymenu）

- 新增 `tray-panel-menu.ts`（58 行）：`trayPanelMenuKey(key, composing, modifiers,
  {menuOpen})` 仅 Shift+F10（shift 且无 Ctrl/Alt/Meta）或 ContextMenu（无任何修饰键）；
  IME/menuOpen/普通 F10/其它键 null；`trayPanelMenuAnchor(rect)` 为
  {x:rect.left,y:rect.bottom}（真实 rect 经现有 placeContextMenu 翻转/夹边，无假 0）。
- `ConceptTray.tsx`：面板头 `.concept-tray__panel-head` 与折叠 toggle
  `.concept-tray__toggle` 均挂现有 onMoveKey 的 onKeyDown；`panelMenuTrigger(
  currentTarget,target)` 仅接受面板头自身或其 toggle，面板关闭按钮/body 输入/按钮不被
  消费；识别键先 preventDefault+stopPropagation，复用现有 setMenu/menuRef/首项 focus/
  箭头 Home End Tab Escape/外点 pointerdown/blur resize scroll，不新增 state/命令/IPC/
  存储；新增 menuTriggerRef 记录键盘打开 trigger，closeMenu 在 trigger 仍连接时
  trigger.focus({preventScroll:true})；鼠标 openMenu 将 ref 置 null，鼠标 clientX/
  clientY 路径与关闭行为不变；面板头 tabIndex={-1} 使作为 trigger 时可程序化 focus（不
  进 Tab 序）。Alt+Arrow 移动/拖拽/折叠/右键菜单/可见性菜单项/focusTrayPanel/Escape/
  aria 均保留。
- 新增 266 行 `concept-tray-panel-keymenu.test.ts`（helper/anchor/guards、源码仅面板头/
  toggle 接线/目标限定/focus 返回/无 invoke/新 IPC/假 state、Alt+Arrow/拖拽/折叠/右键
  菜单/菜单项/键盘/aria 不回归、i18n/CSS 无品牌词）。**边界**：键盘菜单已打开时重复
  Shift+F10/ContextMenu 被 helper menuOpen 忽略；关闭菜单（Escape/Tab/菜单项/外点/
  blur/resize/scroll）返回焦点到键盘 trigger；鼠标打开不记录 trigger；面板被菜单项
  隐藏导致 trigger 卸载时不抢焦点；未改 CSS/i18n；未真实 DOM/键盘验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4807 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BmxNSZtV.css 707,580 B；index-DQ43I_Mh.js 4,406,793 B）

python3 scripts/check-i18n.py       PASS: 10551 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6589 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 4807/0）。新增测试：
`concept-scene-tabs-keymenu.test.ts`、`concept-tray-panel-keymenu.test.ts`。

## 4. 合成 DOM 探针

真实 Linux host WebView 合成事件（非真实键盘）：Scene Tab 按钮 dispatch shift+F10 →
`.concept-scene-tabs__menu` 出现（`tabMenu:true`）；托盘面板头 toggle dispatch shift+F10
→ `.concept-tray__menu` 出现（`trayMenu:true`）。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；键盘菜单仅 Shift+F10/
ContextMenu 在 tab/面板头或 toggle 触发，菜单打开/忙碌/禁用/重命名等状态只消费不打开；
鼠标右键保持；anchor 共享 placeContextMenu 翻转；未做真实 DOM/键盘/OS 验收；本轮无 Rust
改动，未运行全量 Rust/clippy/wasm 门禁。
