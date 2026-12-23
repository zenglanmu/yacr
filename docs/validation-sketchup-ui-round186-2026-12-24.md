# 概念域 SketchUp 风格 UI 第六十六轮（2026-12-24）

本轮 2 个并发 worktree lane，均为行为不变的结构拆分：Tags 面板列表拆分、默认托盘面板
列表/壳拆分。主控合并、修复一处测试 hook 正则误报、运行前端测试/构建/门禁与 cargo
build；无可见布局变化，未另拍截图/探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS/用户行为改动，未运行 Rust 定向测试；无真实 DOM/视觉验收。

## 1. Tags 面板列表拆分（tags-list-split）

- `ConceptTagsPanel.tsx` 496→426 行：保留 `ConceptTagsPanel`/`conceptTagsStore` 导出/
  tray-body 链、全部共享 state/ref/effect（3 useState/4 useEffect/6 useRef/
  1 useSyncExternalStore）、store 读写（setProperty×2/deleteLayer/renameLayer/
  createLayer/setActive/setVisible）、submitRename/confirmRemove/makeCurrent/
  openColorEditor/submitColor/closeColorEditor、rename/color 字段键盘、行键盘 F2/Delete/
  方向键/HomeEnd/IME、焦点返回与 swatch ref 写入。
- 新增 `TagsPanelList.tsx`（185 行，具名导出 `TagsPanelList` + `TagsPanelListProps`）：
  只画原 `.concept-tags__list` 区域（table/role=table/header/TagsPanelRow 映射/
  TagsPanelEmptyStates）、条件 TagsColorEditor、条件删除确认条；DOM 顺序/class/aria/
  disabled/title/onClick/onChange/data 沿用，新增 fragment 不增节点；行键盘
  `closest('.concept-tags__list')` 仍命中同一 DOM scope。
- 新组件 display-only：imports 精确为 context/layers 类型/`conceptTagLinetypeField` 纯
  派生/tags 类型/TagsColorEditor/TagsPanelHeader/TagsPanelNotice/TagsPanelRow/react
  类型；无 state/store/shell/IPC/命令/存储/监听/新文案/CSS/循环 import；type-only +
  显式 .ts/.tsx。`confirmRemove` 回调增加 removing!==null 空值守卫，行为等价。
- 未改 tags.ts/TagsPanelRow/TagsColorEditor/Toolbar/Notice/Header/CSS/i18n/Rust。
- 测试：更新 tags-split/toolbar-split/arrow/keyboard/color/manager/search-linetype 按
  真实新组件/切片读取（未删/放宽），panel 顺序 + list 内部顺序；state/store 写计数保持；
  行数 band panel 330–430；chrome-polish 清单加文件；新增 381 行
  `concept-tags-list-split.test.ts`（导出/import+render/无循环/精确 import/display-only/
  state 所有权/行数/双语 key）。**边界**：纯展示层拆分；未真实 DOM/视觉验收；panel 426
  行距 430 上限仅 4 行，后续新逻辑需移入子组件。

## 2. 默认托盘面板列表/壳拆分（default-tray-list-split）

- `ConceptTray.tsx` 628→548 行：保留全部共享 state/ref/effect/callback（7 useState/
  8 useRef/5 useEffect/2 useLayoutEffect/2 useMemo/10 useCallback/
  1 useSyncExternalStore）、focus 请求、菜单 open/close/placement/dismissal/
  onMenuKeyDown/focus 返回、panelMenuTrigger、拖拽/Alt+Arrow handler、list 级
  overPanelList/dropOnPanelList 与全部 store/drag 调用；只把列表级 handler 从内联 JSX
  提为同名函数，调用顺序未变。
- 新增 `DefaultTrayPanelList.tsx`（82 行，具名导出 `DefaultTrayPanelList` + Props）：
  仅 `.concept-tray__panels` + panels.map→ConceptTrayPanel；open/toggle/close/menu/drag/
  drop/key 全部 props 回调；draggable 由传入 order 计算；DOM/class/data/aria/顺序逐字
  保留。
- 新增 `DefaultTrayShell.tsx`（218 行，具名导出 `DefaultTrayShell` + Props +
  `MenuAnchor`，含原 `DEFAULT_DOCK_ROWS`）：仅渲染 docked `<aside>`/floating `<section>`、
  两个标题栏、面板列表槽、受控 ConceptTrayMenu；标题 i18n 键沿用
  concept.tray.title/domain.tray_hide/concept.tray.dock_default/
  concept.tray.hide_default，无新文案；浮动/停靠壳 DOM 层级/class/aria/role/style/
  标题栏 pointer/双击/右键/Escape/pin/close 按钮原样迁移，组件边界不新增 DOM 节点。
- 导出兼容：`ConceptTray` 具名导出/props、DomainTray 与 ConceptFloatingTrays 调用未改；
  ConceptTrayPanel/ConceptTrayMenu 语义、tray.ts/tray-panel-menu.ts/CSS/i18n/Rust 未改；
  无新 state/命令/IPC/存储/CSS/循环 import；CSS side-effect import 仍留 ConceptTray.tsx。
- 测试：更新 tray-split（行数 band 500–560/list 60–120/shell 150–260/import 集/state
  所有权）、tray-panel-keymenu（第54轮扫描改读 shell/tray）、tray-parity（标题/隐藏
  改读 shell/list）、tray-drag（draggable 改读 list+补 tray→shell→list 接线）、
  default-tray-float（浮动 DOM/aria/标题改读 shell）、custom-tray-menu（onContextMenu
  改读 shell）、chrome-polish（清单加 2 组件）；未删/放宽断言；新增 470 行
  `concept-default-tray-list-split.test.ts`（导出/旧文件 import+单渲染/精确 import/
  type-only/显式扩展名/无循环/display-only/state 所有权/DOM-aria/行数 band/无品牌 CJK/
  双语 key）。**主控测试修复**：首跑 FAIL 1：shell hook 扫描正则
  `\buse[A-Z][A-Za-z]*\(` 未含数字，未匹配 `useI18n(` → 改 `\buse[A-Z][A-Za-z0-9]*\(`；
  未放宽核心断言，复跑 4941/0。**边界**：纯展示层拆分；未真实 DOM/浏览器/WebView/键鼠。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  首跑合并后 FAIL 1（hook 正则无数字）→ 修正后 PASS:
  tsc（多 tsconfig）+ Node tests 4941 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BmxNSZtV.css 707,580 B；index-B_vYYdIR.js 4,425,434 B）

python3 scripts/check-i18n.py       PASS: 10551 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6659 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

修正后全量 `npm test` 4941/0。新增/更新测试：`concept-tags-list-split.test.ts`、
`concept-default-tray-list-split.test.ts` 及上述既有测试的读取路径/行数 band 更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；两 lane 均为行为不变结构拆分
（未新增用户功能/命令/IPC/i18n/CSS）；未做真实 DOM/视觉验收；无可见布局变化未另拍截图/
探针；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
