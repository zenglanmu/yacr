# 概念域 SketchUp 风格 UI 第六十八轮（2026-12-24）

本轮 2 个并发 worktree lane，均为行为不变的结构拆分：Scene Tabs 菜单逻辑 hook、Default
Tray 菜单逻辑 hook。主控合并、运行前端测试/构建/门禁与 cargo build；无可见布局变化，未
另拍截图/探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS/用户行为改动，未运行 Rust 定向测试；无真实 DOM/视觉验收。

## 1. Scene Tabs 菜单 hook 拆分（tabs-menu-hook）

- `ConceptSceneTabs.tsx` 613→504 行：主体保留 data/pending/problem/rename/refreshNonce/
  5 refs/active store 读取/read/settle/重命名关闭 effect/`submitAction` 唯一命令漏斗/
  queueRestore/重命名系列/addScene/menuMessage/JSX/class/aria；通过 hook 返回 setMenu
  在 document/visible 重置 effect 与 beginRename 中关闭菜单（3 处 setMenu(null) 原样）；
  `ConceptSceneTabs` 导出/props/SceneTabStrip props/ShellChrome import 不变。
- 新增 `useSceneTabMenu.ts`（208 行）：拥有 menu state（SceneTabMenuState 接口迁入并
  导出 SceneTabMenuState/SceneTabMenuOptions）、menuRow/menuModel 派生、
  openTabMenuByKey（Shift+F10/ContextMenu 门禁、IME/修饰键、anchor、消费顺序）、
  openTabMenu（鼠标坐标/守卫）、dismissTabMenu（trigger 捕获+focus 返回）、runTabMenu
  （confirmDelete 二次确认、restore/update/rename/delete 分支）、行消失关闭菜单 effect
  （依赖 [menu,data]）。Hook 接收 options（data/scenes/active/canScene/busy/ready/
  restoreDisabled/renaming/clearRestoreTimer/submitAction/beginRename），不引入命令/
  IPC/存储/文案/CSS/循环 import；未改 scene-tabs.ts/ContextMenu/Strip/CSS/i18n/Rust。
- 时序：hook 调用点在原菜单关闭 effect 位置（rename-editor 关闭 effect 后、submitAction
  前、!visible return 前），7 个主体 effect 顺序不变、菜单关闭 effect 最后；hook 在
  !visible 也照常调用（无条件 hooks）；scenes/canScene/addDisabled/restoreDisabled/
  loading/ready 纯派生上移 effect 前；submitAction/beginRename 经本渲染闭包箭头传入；
  风险点：menu useState 注册位置移到主体 effects 之后（类型/数量一致）、门禁参数由
  rename!==null 改显式 renaming 布尔（值同）、menuRow/menuModel 在 !visible 时也纯计算
  （无副作用）。
- 状态计数按真实：body useState 6→5、effect 8→7；hook 1 useState/1 effect；body+strip+
  hook 旧总 state 6；行数 band 520–620→480–560（实测 504）、hook<1000。
- 测试：更新 scene-tabs-split/menu-split/menu/keymenu/scenes-row-menu/chrome-polish
  读取 hook/真实位置并更新旧签名与 renaming 断言（未删/放宽）；新增 416 行
  `concept-scene-tab-menu-hook.test.ts`（hook 导出/options/state 接口/body 单次调用与
  destructure-return/精确 import/type-only/显式/无循环/state-ref-effect 所有权/无命令
  IPC 存储 文案 CSS/品牌 CJK/open-gate-dismiss-focus-delete-confirm 顺序/body effect-
  hook-submitAction 顺序/model 派生/行数 band）。**边界**：纯行为不变拆分；未真实 DOM/
  浏览器/WebView 验收。

## 2. Default Tray 菜单 hook 拆分（tray-menu-hook）

- `ConceptTray.tsx` 548→425 行：主体保留 openIds、面板 drag/drop/reorder（beginDrag/
  overPanel/dropOnPanel/endDrag/trackDrag）、dragId/dropTarget/viewport/size/trayRef/
  sections/pendingScroll/dropHandled/dragPoint/pointer、visible useMemo、focusedPanel/
  pendingScroll/floating resize/measure/focus 五个 effect、moveByKey（Alt+Arrow 调
  moveConceptTrayPanel；面板键菜单 panelMenuTrigger→openPanelMenuByKey）、浮动指针/
  Escape/dock/close/hidePanel/toggleTray/全部 JSX 传参；导出/props/DefaultTrayShell/
  MenuAnchor/DEFAULT_DOCK_ROWS/DomainTray/Floating 调用不变。
- 新增 `useDefaultTrayMenu.ts`（202 行，hook `useDefaultTrayMenu({panels,layout})`）：
  menu/menuPlaced state、menuRef/menuTriggerRef、menuRows useMemo（deps 仍
  [panels,layout.hidden,layout.order,layout.floating]）、openMenu/closeMenu useCallback、
  openPanelMenuByKey、placement useLayoutEffect（deps [menu,menuRows,t]）、dismissal
  useEffect（deps [menu,closeMenu]，监听/清理/Escape capture 原样）、onMenuKeyDown、
  focus trigger 返回、panelMenuTrigger（逐字迁移并导出）、菜单动作
  toggleMenuPanel/chooseMenuDock/openManageFromMenu（dispatch 顺序逐字保留）、
  useI18n 仅用于 placement deps。
- 时序：hook 调用于主体 5 个 effect 后、beginDrag 前，保持 effect 注册顺序 focus→
  pendingScroll→resize→floating measure layout→floating focus→hook placement layout→
  hook dismissal；hook 内部顺序 openMenu→closeMenu→openPanelMenuByKey→placement→
  dismissal→onMenuKeyDown→actions。状态计数：主体 5 useState/6 useRef/4 useEffect/
  1 useLayoutEffect/1 useMemo/8 useCallback/1 useSyncExternalStore；hook 2 useState/
  2 useRef/1 useEffect/1 useLayoutEffect/1 useMemo/3 useCallback；行数 band ConceptTray
  420–500（实测 425）、hook 150–260（实测 202）。
- 未改 tray-panel-menu.ts/ConceptTrayMenu/Panel/DefaultTrayShell/DefaultTrayPanelList/
  tray.ts/tray-layout/CSS/i18n/Rust；无新命令/IPC/存储/文案/循环；hook 仅 type-only 引
  MenuAnchor，shell 不反向 import。
- 测试：更新 tray-split/default-tray-list-split/tray-panel-keymenu/tray-parity/
  tray-drag/default-tray-float/custom-tray-menu/docked-trays/manage-trays/chrome-polish
  读取 hook/切片并更新 state 计数/行数 band（未删/放宽）；新增 413 行
  `concept-default-tray-menu-split.test.ts`（hook 导出/主体 import+单次调用/精确 import/
  type-only/显式/无循环/state 所有权/effect 顺序与依赖/键盘焦点关闭契约/行数/无品牌
  CJK）。**边界**：纯行为不变拆分；最大风险 hook 调用点/effect 顺序与 moveByKey 拆成
  panelMenuTrigger+openPanelMenuByKey 的等价时序，已按原顺序照搬并加结构时序断言；未
  真实 DOM/浏览器/WebView/键鼠/拖拽/菜单交互验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4958 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BmxNSZtV.css 707,580 B；index-Csb2VibJ.js 4,426,942 B）

python3 scripts/check-i18n.py       PASS: 10551 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6665 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 4958/0）。新增/更新测试：
`concept-scene-tab-menu-hook.test.ts`、`concept-default-tray-menu-split.test.ts` 及
上述既有测试的读取路径/state 计数/行数 band 更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；两 lane 均为行为不变结构拆分
（未新增用户功能/命令/IPC/i18n/CSS）；未做真实 DOM/视觉验收；无可见布局变化未另拍截图/
探针；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
