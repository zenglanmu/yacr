# 概念域 SketchUp 风格 UI 第六十五轮（2026-12-24）

本轮 2 个并发 worktree lane，均为行为不变的结构拆分：Tags 面板工具栏/提示拆分、
Materials 面板头部/标签/提示/动作/模式菜单拆分。主控合并、修复 materials split 测试两处
误报、运行前端测试/构建/门禁与 cargo build；无可见布局变化，未另拍截图/探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS/用户行为改动，未运行 Rust 定向测试；无真实 DOM/视觉验收。

## 1. Tags 面板工具栏/提示拆分（tags-panel-split2）

- `ConceptTagsPanel.tsx` 576→496 行：保留 `ConceptTagsPanel`/`conceptTagsStore` 导出、
  tray-body 链、全部共享 state/ref/effect（3 useState/4 useEffect/6 useRef/
  1 useSyncExternalStore）、store 读写（setProperty×2/deleteLayer×1/renameLayer×1/
  createLayer×1/setActive×1/setVisible×1）、提交/重命名/删除确认/颜色提交与键盘
  （rename/color/row F2、Delete、方向键、Home/End、Enter/Escape、焦点返回）；移除本地
  Icon import，合并 layers 类型 import。
- 新增 `TagsPanelToolbar.tsx`（102 行，具名导出 `TagsPanelToolbar` + Props）：add 按钮、
  new-name 输入、search 输入/清空按钮；保留 IME 守卫与 Enter/Escape/clear 行为，仅
  props/回调。`TagsPanelNotice.tsx`（67 行，具名导出 `TagsPanelNotice`/
  `TagsPanelEmptyStates`/`TagsPanelCurrentLine` + 各 Props）：message role=alert（title
  保持 reason/undefined 语义）、loading/waiting/empty/noMatches（role=status）提示、
  current-line footer。`TagsPanelHeader.tsx`（19 行，具名导出 `TagsPanelTableHead`）：
  原四列表头 DOM。
- 未改 tags.ts/TagsPanelRow/TagsColorEditor/CSS/i18n/Rust；无新 state/命令/IPC/存储/
  文案；新组件显式 .ts/.tsx import + import type + 可剥离语法；无循环 import。
- 测试：更新 tags-split（新组件导出/import+render/DOM 顺序/精确 import/无循环/
  display-only/state 所有权/行数 band 400–500/品牌 CJK 双语）以及 keyboard/manager/
  search-linetype/test 等按真实新位置读取，保留/补强断言（未删/放宽）；chrome-polish
  清单加 3 新组件；新增 426 行 `concept-tags-toolbar-split.test.ts`（toolbar/notice/
  header 导出/props/DOM-aria-顺序/回调/IME-Enter-Escape/精确 import/type-only/无循环/
  display-only/state 所有权与写入计数/行数/品牌 CJK/双语）。**边界**：纯展示层拆分；
  未真实 DOM/浏览器/WebView/键鼠/视觉验收。

## 2. Materials 面板头部/标签/提示/动作/模式菜单拆分（materials-panel-split2）

- `MaterialsPanel.tsx` 470→419 行：保留全部共享状态（6 useState/2 useEffect/1 useRef/
  2 useMemo/1 useSyncExternalStore）、read effect、mode-menu dismissal effect、
  changeName/switchTab/selectThumbnailMode/toggleModeMenu/onGridKeyDown/
  onGridContextMenu/paintEntry/updateDraft/commitEdit/removeSelectedMaterial/create/
  copy/paint、clampedMenuPosition、tile refs、documentEmpty、命令分发与 Gallery/Edit/
  Preview 全部 props；入口 `MaterialsBody`/tray re-export/props 兼容。
- 新增（均具名导出 + 显式 props 接口 + useI18n，无 state/hook/命令/IPC/存储/监听/全局
  DOM）：`MaterialsPanelHeader.tsx`（44 行，name 行：readOnly/aria/onChange 一致）、
  `MaterialsPanelTabs.tsx`（39 行，role=tablist/tab/aria-selected/switchTab）、
  `MaterialsPanelNotice.tsx`（35 行，error/no_document/loading 提示 + NoticeKind 类型；
  kind 由主体原 state 推导、state.reason 仍传回）、`MaterialsPanelActions.tsx`（41 行，
  浏览器/报告底部按钮，canReadReport 禁用与 openMaterialsBrowser()/shell.runCommand
  ('MATERIALS') 回调）、`MaterialsPanelModeMenu.tsx`（59 行，role=menu/menuitemradio/
  aria-checked/clamped left-top/onContextMenu/onSelect→setMaterialThumbnailMode+
  setModeMenu(null)）。
- DOM 顺序不变：Preview → Header(nameRow) → Tabs → Notice → Gallery/Edit → Actions →
  ModeMenu；class/aria/disabled/title/onClick/onChange/data 沿用原标记；无新 i18n key/
  CSS/命令/IPC/存储/循环依赖；未改 Gallery/Preview/Edit/materials-panel.ts/CSS/i18n/
  Rust。
- 测试：更新 materials-split/edit-split/keys/panel/persistence/materials-browser 读真实
  新组件与 render-site 顺序（未删/放宽）；行数 band 450–600→350–430；新增 427 行
  `concept-materials-header-split.test.ts`（5 新组件具名导出/props/panel import+单
  render site/DOM 顺序/props 绑定/DOM-aria 契约/旧文件不再渲染 moved markup/精确 import/
  显式扩展名/import type/无 side-effect import/无循环/display-only/state 计数/行数
  panel 350–430 新组件≤200/无品牌 CJK/双语 key）。**主控测试修复**：首跑 FAIL 2：
  1) 测试按 `from './MaterialsPanelNotice.tsx'` 计数把 value import + type import 算成
  2 次 → 改为只计 value import 行（允许独立 type import）；2) 键捕获 regex 把
  `closest('.concept-materialsPanel__modeMenu')` 误作 t key → 改 `\bt\('([^']+)'`；
  未放宽核心断言，复跑 4930/0。**边界**：纯展示层拆分；未真实 DOM/WebView/视觉验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  首跑合并后 FAIL 2（materials split 测试读取误报）→ 修正后 PASS:
  tsc（多 tsconfig）+ Node tests 4930 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BmxNSZtV.css 707,580 B；index-aWH5vuaC.js 4,422,736 B）

python3 scripts/check-i18n.py       PASS: 10551 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6654 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

修正后全量 `npm test` 4930/0。新增/更新测试：`concept-tags-toolbar-split.test.ts`、
`concept-materials-header-split.test.ts` 及上述既有测试的读取路径/行数 band 更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；两 lane 均为行为不变结构拆分
（未新增用户功能/命令/IPC/i18n/CSS）；未做真实 DOM/视觉验收；无可见布局变化未另拍截图/
探针；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
