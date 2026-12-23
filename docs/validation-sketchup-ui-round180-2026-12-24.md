# 概念域 SketchUp 风格 UI 第六十轮（2026-12-24）

本轮 2 个并发 worktree lane，均为行为不变的结构拆分：默认托盘菜单/面板拆分、Toolbars
对话框列表/编辑器拆分。主控合并、运行前端测试/构建/门禁与 cargo build；无可见布局变化，
未另拍截图/探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS/用户行为改动，未运行 Rust 定向测试；无真实 DOM/视觉验收。

## 1. 默认托盘菜单/面板拆分（tray-split）

- `ConceptTray.tsx` 751→628 行：保留全部共享 state（7 useState/8 useRef/5 useEffect/
  2 useLayoutEffect/2 useMemo/1 useSyncExternalStore/10 useCallback）、focusedPanel
  effect、菜单 open/close/placement/dismissal/onMenuKeyDown/focus trigger 返回、
  panelMenuTrigger、拖拽重排/浮动/Alt+Arrow、DEFAULT_DOCK_ROWS/menuRows、全部 store/
  action 调用（hide/toggle/dock/manage/closeMenu 顺序不变）、浮动/停靠壳与标题栏；仅
  把面板行与菜单 JSX 换成新组件，新增 hidePanel/toggleMenuPanel/chooseMenuDock/
  openManageFromMenu 回调（原 onClick dispatch 顺序逐字保留）。
- 新增 `ConceptTrayPanel.tsx`（111 行，具名导出 `ConceptTrayPanel`）：原 PanelSection
  DOM/class/data/aria/拖拽/键盘/onContextMenu 完全保留；仅 props + useI18n/useId/Body；
  关闭按钮改为 onClosePanel prop；无 store/shell/state/effect/ref/命令/IPC/存储/CSS。
- 新增 `ConceptTrayMenu.tsx`（93 行，具名导出 `ConceptTrayMenu`/`ConceptTrayMenuDockRow`）：
  原菜单 DOM/role=menu/menuitemcheckbox/menuitem/separator/aria-checked/aria-current/
  class/style/✓/顺序逐字保留；仅接 menuRef/placed/rows/dockRows/defaultDock/onKeyDown/
  onTogglePanel/onSelectDock/onManage；无 state/store/placement/dismissal/keyboard 逻辑。
- `ConceptTray`/`ConceptTrayProps`/默认导出路径/props/DomainTray 与 FloatingTrays 调用
  不变；无循环 import；显式 `.ts/.tsx` + type-only import；无新 state/命令/IPC/存储/
  文案/CSS；第 54 轮键盘菜单/anchor/focus、菜单键盘/外点关闭/placement、拖拽/Alt+Arrow
  等行为保留。
- 测试：更新 tray-panel-keymenu/parity/default-tray-float/docked-trays/manage-trays/
  custom-tray-menu/tray-drag 读取真实新组件/切片并补强断言（未删/放宽）；新增 410 行
  `concept-tray-split.test.ts`（具名导出/import+render/旧内联形状消失/DOM+aria+顺序/
  精确 import/无循环/display-only/state 所有权计数/行数 band 550–650 与新文件<1000/
  无品牌/CJK/双语 key）。**边界**：纯表现层拆分，行为预期零变更；未真实 DOM/键盘/视觉。

## 2. Toolbars 对话框拆分（toolbars-dialog-split）

- `ConceptToolbarsDialog.tsx` 737→524 行：主体保留 4 useState/5 useRef/4 useEffect/
  3 useSyncExternalStore、全部 store 读写 helper、新建/重命名/删除/编辑工具提交、Escape/
  焦点/Enter 提交、模态层 pointer 关闭、错误映射、orderedTools/行数据推导（builtinRows/
  customRows）；`ConceptToolbarsDialog`/`ConceptDialogs` 具名导出、props、Shell import
  路径不变。
- 新增 `ToolbarsDialogList.tsx`（177 行，仅 props/回调）：内置+自定义行、可见性复选、
  Reset/Reset All/New/Rename/Edit Tools/Delete、hint；新增 `ToolbarsDialogEditor.tsx`
  （212 行，仅 props/回调）：modal layer、标题、名称输入、工具复选、有序工具列表上下
  移动、错误 role=alert、取消/提交；refs/回调由主体传入；无新 state/命令/IPC/存储/
  文案/CSS/helper 语义；无循环 import。
- 测试：旧对话框扫描中的列表/操作按钮标记改读 `ToolbarsDialogList.tsx`，编辑器/工具
  排序/错误/modal 标记改读 `ToolbarsDialogEditor.tsx`，主体保留 state/store/焦点/键盘/
  保存取消断言并补主体→组件 props 绑定；custom-toolbars/workspace-prefs 按真实位置
  读取；chrome-polish 品牌清单加新文件；新增 445 行 `concept-toolbars-split.test.ts`
  （具名导出/import+render/DOM/精确 import/显式扩展名/无循环/display-only/state 所有权/
  行数带 500–600/无品牌/CJK/双语 key）。**边界**：纯结构拆分；未真实 DOM/视觉/键盘。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4878 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BmxNSZtV.css 707,580 B；index-BgpAWkes.js 4,416,915 B）

python3 scripts/check-i18n.py       PASS: 10551 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6622 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 4878/0）。新增/更新测试：
`concept-tray-split.test.ts`、`concept-toolbars-split.test.ts` 及上述既有测试的读取
路径/所有权/行数 band 更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；两 lane 均为行为不变结构拆分
（未新增用户功能/命令/IPC/i18n/CSS）；未做真实 DOM/视觉验收；无可见布局变化未另拍截图/
探针；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
