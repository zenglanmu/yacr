# 概念域 SketchUp 风格 UI 第七十三轮（2026-12-24）

本轮 2 个并发 worktree lane，均为行为不变的结构拆分：Docked 托盘菜单 hook、Floating
托盘菜单 hook。主控合并、运行前端测试/构建/门禁与 cargo build；无可见布局变化，未另拍
截图/探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS/用户行为改动，未运行 Rust 定向测试；无真实 DOM/视觉验收。

## 1. Docked 托盘菜单 hook 拆分（docked-menu-hook）

- `ConceptDockedTrays.tsx` 467→310 行：保留 ConceptDockedTrays/DockedTray、面板列表、
  标题栏 undock/close、面板头/折叠 toggle、拖拽 begin/over/drop/end、Alt+Arrow 重排、
  停靠 setConceptTrayDock(tray.id,null)/隐藏 setConceptTrayVisible(tray.id,false)、
  movePanelByKey（Alt+Arrow 优先，之后导入 panelMenuTrigger + hook openMenuByKey）、共享
  CustomTrayPanel、CSS import、useSyncExternalStore 布局读取、DOM/class/aria/菜单顺序；
  `ConceptDockedTrays` 具名导出/props/Workspace import 路径不变。
- 新增 `useDockedTrayMenu.ts`（241 行，导出 useDockedTrayMenu、titleMenuTrigger、
  panelMenuTrigger、DockedTrayMenuOptions、DockedTrayMenuController）：拥有 menu/
  menuPlaced 2 state、menuRef/menuTriggerRef 2 ref、menuRows memo、openMenu/closeMenu/
  openMenuByKey 3 useCallback、placement useLayoutEffect、dismissal useEffect（首项焦点、
  pointerdown/keydown/blur/resize/scroll 监听与清理）、onTitleKeyDown/onMenuKeyDown；
  菜单动作 toggleMenuRow/dockMenu/openManageMenu（toggle/dock 先写 store 再 closeMenu；
  manage 先 closeMenu→selectManageTraysTray→openManageTraysDialog，顺序逐字保留）。
- Hook 调用于 useI18n/useId 后、openIds/drag/dropTarget state 前，顶层无条件一次；
  placement→dismissal 相对顺序保持；无新状态语义/新命令/IPC/存储/文案键/CSS/循环；未改
  tray-panel-menu.ts/CustomTrayPanel/CustomTrayMenu/DefaultTray* 等。
- 测试：更新 docked-trays-keymenu/docked-trays 读取 hook/真实切片（trigger/openMenu/
  closeMenu/openMenuByKey/menu state refs/placement/dismissal/onMenuKeyDown/动作改读
  hook，标题/面板/菜单 DOM 与 aria、onKeyDown 计数、Alt+Arrow 路径仍读主体；
  openMenuByKey 面板 1+标题 1；toggle/dock/manage 写入顺序断言）；chrome-polish 清单；
  新增 737 行 `concept-docked-trays-menu-hook.test.ts`（导出/唯一调用/精确 import/无循环/
  state-ref-effect-callback-memo-id-store 计数/trigger-open-gate-dismiss-focus 顺序/
  键盘/placement/dismissal 监听清理与依赖/动作顺序/DOM-aria/行数 band 主体 300–370 实测
  310、hook 241/无品牌 CJK/双语 key）。**边界**：纯行为不变拆分；hook 内 useI18n 与主体
  各订阅一次（placement deps t 同值）；未真实 DOM/WebView/键鼠/拖拽验收。

## 2. Floating 托盘菜单 hook 拆分（floating-menu-hook）

- `ConceptFloatingTrays.tsx` 453→303 行：保留 trayRef/pointer/viewport/size、focus/
  resize/size-measure effects、浮动定位 clamp/默认位置、拖拽 pointer、dock、close 按钮、
  窗口 Escape（menu!==null guard）、header/body/menu JSX（DOM/class/aria/顺序不变）、
  ConceptFloatingTrays 具名导出/props/宿主 import 不变。
- 新增 `useFloatingTrayMenu.ts`（218 行）：拥有 menu/menuPlaced/menuError state、
  menuRef/menuTriggerRef、menuModel、openMenu/closeMenu callbacks、placement layout
  effect（deps [menu,menuError,t]）、dismissal effect（deps [menu,closeMenu]、监听/清理
  逐字保留）、openMenuByKey（原 onHeaderKeyDown；floatingTrayMenuTrigger 导出迁移）、
  onMenuKeyDown、runMenuAction（Make Tray/Close store 顺序逐字保留）。
- 状态/时序：body 2 useState+hook 3=5；body 1 layout+2 effect，hook 1 layout+1 effect；
  hook 调用于 resize effect 后、size measure layout effect 前，整体 effect 注册顺序保持
  focus→resize→placement→dismissal→size-measure；hook 仅被 ConceptFloatingTrays import
  一次；精确 import 集 context/commands/floating-panels/tray-layout/tray-names/
  tray-panel-menu/react；无新命令/IPC/存储/文案/CSS/循环；未改 helper/其它 tray。
- 测试：更新 floating-trays-keymenu/floating-tray-menu/custom-trays/default-tray-float/
  default-tray-menu-split/toolbars-state-hook/tray-drag/chrome-polish 读取 hook 与窗口
  逻辑、state 计数 body 2+hook 3=5（未删/放宽）；新增 424 行
  `concept-floating-menu-hook-split.test.ts`（导出/旧文件 import+单次调用/精确 import/
  无循环/state-effect 所有权/effect 顺序/键盘焦点关闭 wiring/DOM 接线/行数 band body
  280–350 实测 303、hook 218/无品牌 CJK）。**边界**：纯行为不变拆分；hook 调用点改变
  body hook 槽位顺序（无条件、每渲染一致）但 effect 顺序按原序保留；closeMenu 经 options
  接稳定 trayRef；未真实 DOM/OS 键盘/拖拽/视觉验证。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 5010 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BmxNSZtV.css 707,580 B；index-CwQAxYhj.js 4,431,897 B）

python3 scripts/check-i18n.py       PASS: 10551 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6681 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 5010/0）。新增/更新测试：
`concept-docked-trays-menu-hook.test.ts`、`concept-floating-menu-hook-split.test.ts` 及
上述既有测试的读取路径/state 计数/行数 band 更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；两 lane 均为行为不变结构拆分
（未新增用户功能/命令/IPC/i18n/CSS）；未做真实 DOM/视觉验收；无可见布局变化未另拍截图/
探针；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
