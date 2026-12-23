# 概念域 SketchUp 风格 UI 第六十二轮（2026-12-24）

本轮 2 个并发 worktree lane，均为行为不变的结构拆分：Scene Tabs 标签 strip 拆分、
Custom 托盘面板/菜单拆分。主控合并并解决 chrome-polish 清单冲突、修复 custom-trays
split 测试的注释/字符串误报，运行前端测试/构建/门禁与 cargo build；无可见布局变化，未
另拍截图/探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS/用户行为改动，未运行 Rust 定向测试；无真实 DOM/视觉验收。

## 1. Scene Tabs strip 拆分（scene-tabs-split）

- `ConceptSceneTabs.tsx` 744→613 行：保留全部共享状态/逻辑（6 useState/5 useRef/
  8 useEffect/1 useSyncExternalStore、data/pending/problem/rename/menu/refreshNonce、
  queueRestore、openTabMenu/openTabMenuByKey/dismissTabMenu/runTabMenu、重命名系列、
  addScene、submitAction、窗口 keydown、焦点返回、命令/IPC）；`ConceptSceneTabs` 具名
  导出/props/ShellChrome 挂载路径不变。
- 新增 `SceneTabStrip.tsx`（239 行，具名导出 `SceneTabStrip`/`SceneTabsMessage` 及
  props 类型）：纯展示 tab strip（tablist、tab button、重命名输入、空态、+ 新增按钮）
  与消息行（role=alert、三条消息文本、retry 按钮）；只接 props/回调；包含原 class/
  aria/data/DOM 顺序/事件接线；新组件 state/ref/effect 计数为 0（仅 useI18n）；import
  集固定为 react/context/icons/scene-tabs/scenes-panel，无循环、显式 `.ts/.tsx`、
  type-only import。
- 必须保留行为：F2/双击/重命名输入 Enter/Escape/blur/焦点、点击 queueRestore
  (event.detail)、右键 openTabMenu、第 54 轮 Shift+F10/ContextMenu 键盘菜单/门禁/
  anchor/focus、+ 新增、空态/loading/error、window keydown/queue/pending/refresh、菜单
  动作/删除确认/trigger focus 返回、DOM 顺序/class/data/CSS；未改 scene-tabs.ts/
  SceneTabContextMenu/CSS/i18n/Rust；无新 state/命令/IPC/存储/文案。
- 测试：更新 scene-tabs/keymenu/rename/menu/menu-split/active/scenes-row-menu 等读真实
  新组件/切片并补强（未删/放宽）；新增 363 行 `concept-scene-tabs-split.test.ts`（具名
  导出/旧文件 import+render/DOM-aria 顺序/精确 import/显式扩展名/无循环/display-only/
  state-ref-effect 所有权/行数带 520–620/无品牌 CJK/双语 key）；chrome-polish 清单加
  文件。**边界**：纯展示层拆分；未真实 DOM/视觉验收。

## 2. Custom 托盘面板/菜单拆分（custom-trays-split）

- `ConceptCustomTrays.tsx` 662→532 行：`CustomTrayWindow` 留主体持有全部共享状态
  （7 useState、4 refs trayRef/pointer/menuRef/menuTriggerRef、3 effect、2 layout
  effect、2 callback、1 memo）、菜单 placement/focus/键盘菜单（openMenuByKey/Shift+F10/
  ContextMenu/trigger helpers）、拖拽/重排、raise/clamp/hide、菜单关闭焦点返回、所有
  store 写入；原 hook 总库存守恒（含新面板本地 pointer ref、useId 两处）。
- 新增 `CustomTrayPanel.tsx`（125 行，具名导出 `CustomTrayPanelView` + 类型
  `CustomTrayPanelViewProps`）：面板头、折叠 toggle、关闭、body、拖拽/拖放/Alt+Arrow
  键位展示；仅 props/回调；保留本地 pointer-button ref/useId（原行为所需）。
  `CustomTrayMenu.tsx`（92 行，具名导出 `CustomTrayMenu` + 类型
  `CustomTrayMenuProps`）：面板勾选行、停靠行、Manage Trays；仅 props/回调。菜单动作
  顺序保持：toggle/dock 先写 store 再 closeMenu()；Manage 先 closeMenu()→
  selectManageTraysTray→openManageTraysDialog()；DOM/class/aria/data/key/role/两分隔符
  逐项不变。
- 导出兼容：原具名导出为 `CustomTrayPanel`、`ConceptCustomTrays`（CustomTrayWindow 本来
  未导出）；host 保留 `export function CustomTrayPanel` 兼容包装（注入
  setConceptTrayPanelVisible(panel.id,false)），ConceptDockedTrays 未改动仍从
  `./ConceptCustomTrays.tsx` import；新展示组件不 import host/彼此、无循环；无新
  state/命令/IPC/存储/文案/CSS；未改 tray/tray-panel-menu/helpers/CSS/i18n/Rust。
- 测试：更新 custom-trays/keymenu/menu/docked-trays/docked-keymenu/chrome-polish/
  toolbars-dialog 读取真实新组件/切片并补强（未删/放宽）；新增 463 行
  `concept-custom-trays-split.test.ts`（导出/import+render/CustomTrayPanel compat/DOM
  契约/精确 import/无循环/display-only/state 所有权与 hook 总数守恒/行数 host 450–550/
  无品牌 CJK/双语 key）。**主控合并冲突**：chrome-polish MODIFIED_FILES 与 scene-tabs
  lane 同点追加，保留两组文件并继续 cherry-pick。**主控测试修复**：首跑 FAIL 3：
  1) panel 文件头注释含 `ConceptCustomTrays.tsx` 与 “tray window.” 命中 no-host/window
  扫描 → 禁词扫描先剥离块/行注释（保留合法注释）；2) 键捕获 regex 把 `closest('h2')`
  误当 `t('h2')` → 改 `\bt\('([^']+)'`；3) `window.` 被翻译键 `traywindow.` 误报 →
  改为独立正则 `(?<![A-Za-z])window\.`；未放宽核心断言，复跑 4905/0。**边界**：纯结构
  拆分；未真实 DOM/键盘/视觉验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  首跑合并后 FAIL 3（custom-trays-split 注释/键名/window 误报）→ 修正后 PASS:
  tsc（多 tsconfig）+ Node tests 4905 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BmxNSZtV.css 707,580 B；index-CJ2cPFsD.js 4,419,735 B）

python3 scripts/check-i18n.py       PASS: 10551 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6635 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并冲突已按两组文件并集解决；修正后全量 `npm test` 4905/0。新增/更新测试：
`concept-scene-tabs-split.test.ts`、`concept-custom-trays-split.test.ts` 及上述既有测试
的读取路径/所有权/行数 band 更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；两 lane 均为行为不变结构拆分
（未新增用户功能/命令/IPC/i18n/CSS）；未做真实 DOM/视觉验收；无可见布局变化未另拍截图/
探针；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
