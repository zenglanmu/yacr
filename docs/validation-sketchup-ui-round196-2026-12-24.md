# 概念域 SketchUp 风格 UI 第七十六轮（2026-12-24）

本轮 2 个并发 worktree lane，均为行为不变的结构拆分：Preferences 对话框状态/流程 hook、
Shortcuts 页列表/侧栏拆分。主控合并、修复一处旧测试把 load_failed 文案错误扫描到 hook，
运行前端测试/构建/门禁与 cargo build；无可见布局变化，未另拍截图/探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS/用户行为改动，未运行 Rust 定向测试；无真实 DOM/视觉验收。

## 1. Preferences 对话框状态/流程 hook 拆分（prefs-dialog-hook）

- `ConceptPreferencesDialog.tsx` 419→127 行：保留具名 `ConceptPreferencesDialog()` 导出、
  自门控 open flag、layer/dialog aria/titlebar/sidebar/loading+error notices/page
  content/footer 全部原 DOM 与 class/aria/顺序；只 import hook+store+Chrome+
  PageContent+CSS。
- 新增 `useConceptPreferencesDialog.ts`（347 行，导出 useConceptPreferencesDialog）：
  拥有 PAGES 页序/EMPTY_SETTINGS、6 useState、2 useRef（pageRefs/statusErrorRef）、
  4 useEffect（status error/load waiting 250ms/Escape capture/focus）、page subscription
  （useSyncExternalStore）、draft/baseline/loadPhase/loadError/busy/error、readSettings
  waiting/failed/ok、conceptPreferencesWrites、逐 key writeSetting、settle、confirm 错误
  映射/失败返回/theme 仅 THEME_SETTING 写入时 applyConfirmedTheme、setBaseline/draft/
  toolbar draft/close/finally busy、resetWorkspace、键盘页导航、controls builder、
  canPickDirectory(shell)；逐行对比原 Dialog state/effects/confirm/controls 除签名/
  pages 形参外逐字一致（Python diff 无差异）。
- 页面路由 `ConceptPreferencesPageContent`、Chrome/General 等仍由窗口渲染；hook 仅
  import type PreferencesPageControls（编译擦除），PageContent/页面/Chrome 不反向 import
  hook，无循环；无新命令/IPC/存储/文案/CSS；未改各页/Chrome/General/draft/settings。
- 状态计数按真实位置：Dialog 0 state/ref/effect；hook 6 useState/2 ref/4 effect；
  行数 band Dialog 100–220（实测 127）、hook 300–1000（实测 347）。
- 测试：更新 Preferences 源码扫描测试（split/chrome/pages-split/dialog/drawing*/
  files/graphics/settings/theme/workspace-navigation/background/menu-deeplinks/
  shortcuts-edit-io/workspace-prefs/chrome-polish/toolbars-state-hook）把逻辑/state/
  confirm/controls/EMPTY_SETTINGS/canPick/Escape/dataset/Esc/focus/页序断言改读 hook，
  DOM/aria/props/CSS/onClose/onCancel/backdrop 留 Dialog；两个行数预算按真实位置更新；
  品牌清单加 hook；Files/Graphics/Theme/Background 等新增 hook 负向检查（未删/放宽）；
  新增 391 行 `concept-preferences-dialog-hook.test.ts`（hook 导出/旧文件唯一 import+
  调用/无 state-ref-effect/hook 精确 import 与 type-only/显式/单向无循环/state-effect
  计数与职责/页序 tall/confirm 精确时序 busy→baseline→plan→error→empty→write→settle→
  theme→baseline draft toolbar close→finally/loading waiting retry/Reset/controls 字段/
  行数/品牌 CJK）。**主控测试修复**：首跑 FAIL 1：`concept-preferences-settings.test.ts`
  仍期待 load_failed 文案出现在 Dialog 文件中，实际在 Dialog 渲染（hook 只有 confirm
  错误）；该断言改回 scan `source`（Dialog）；未放宽其他断言，复跑 5050/0。**边界**：
  Dialog 127 行低于 brief 预估（因全部共享 state/effects 按分工进 hook）；纯结构拆分；
  未真实 React 运行时/DOM 验收。

## 2. Shortcuts 页列表/侧栏拆分（shortcuts-page-split）

- `ConceptShortcutsPage.tsx` 448→318 行：保留 6 useState、2 useRef（inputRef/fileInputRef
  显式 `useRef<HTMLInputElement|null>` 以对接 RefObject prop，聚焦/click 行为不变）、
  1 useSyncExternalStore、1 useEffect、搜索过滤 CONCEPT_SHORTCUT_FUNCTIONS.filter、
  rowKey/rowKeysText/keyText/isModifierKey、行键盘 Home/End/方向导航、onAddKeyDown、
  捕获/清除/Reset/JSON Blob+anchor+URL revoke/隐藏 file input 读取与
  replaceShortcutOverrides 全量替换/严格校验/错误捕获、displayRows 派生；`ConceptShortcutsPage`
  具名导出/props 与 PageContent 调用不变。
- 新增 `ShortcutsCommandList.tsx`（51 行，具名 ShortcutsCommandList+Props）：ul/li/button
  行列表（空态、data-shortcut-row、aria-keyshortcuts、is-selected、list-name/list-keys、
  onKeyDown={onRowKeyDown}、onClick 回调）；仅 react/i18n/preferences-shortcuts 类型
  import，0 hooks/state。`ShortcutsSidePanel.tsx`（208 行，具名
  ShortcutsSidePanel+Props）：捕获输入/加号/capture hint/两个 role=alert/assigned
  listbox+clear/Reset All/隐藏 file input/Import-Export 按钮，原 DOM/class/aria/title/
  data/disabled/readOnly/onClick/onKeyDown/onBlur 逐字保留；错误键表与 unavailable(t)
  纯翻译查表移入展示组件（error/ioError state 仍在主体，按原值渲染）；onBlur 提为页面
  blurCapture() 闭包（等价原箭头）。
- 新组件仅 props/回调，无 state/命令/IPC/存储/CSS/循环；未改 shortcut-overrides/
  shortcuts-io/preferences-shortcuts/helpers/CSS/i18n/Rust。
- 测试：更新 shortcuts-arrows/edit/io、preferences-dialog、chrome-polish 读取 list/side
  或真实切片并补强断言（行 handler 留主体并断言主体 0 绑定；role=alert/capture/
  data-io-error/file input/按钮/行键盘读 side；状态计数仍 6/2；行数 band 280–380 实测
  318；BANNED 清单加两新组件；未删/放宽）；新增 351 行
  `concept-shortcuts-page-split.test.ts`（具名导出/props/page import+单 render/
  DOM 顺序 search→list→side/旧内联标记消失/移动行与侧栏契约/页面 props 转发/精确 import/
  显式扩展/type-only/无循环/display-only 禁 hooks-store-shell-IPC-storage-window-
  document-Blob/state 所有权 6 useState 2 useRef 1 store 1 effect+全部 handler 留主体/
  行数 band/无品牌 CJK/双语 key）。**边界**：纯结构拆分；侧栏 title 三元条件顺序反转
  （值等价）、displayRows 在主体计算（输出等价）；未真实 DOM/键盘验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  首跑合并后 FAIL 1（load_failed 文案误扫 hook）→ 修正后 PASS:
  tsc（多 tsconfig）+ Node tests 5050 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-PiYo4WpQ.css 710,146 B；index-DCBPYpx8.js 4,437,506 B）

python3 scripts/check-i18n.py       PASS: 10557 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6693 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

修正后全量 `npm test` 5050/0。新增/更新测试：`concept-preferences-dialog-hook.test.ts`、
`concept-shortcuts-page-split.test.ts` 及上述既有测试的读取路径/state 计数/行数 band
更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；两 lane 均为行为不变结构拆分
（未新增用户功能/命令/IPC/i18n/CSS）；未做真实 DOM/视觉验收；无可见布局变化未另拍截图/
探针；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
