# 概念域 SketchUp 风格 UI 第五十八轮（2026-12-23）

本轮 2 个并发 worktree lane，均为行为不变的结构拆分：Model Info 页面拆分、Tags 面板行/
颜色编辑器拆分。主控合并、运行前端测试/构建/门禁。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS/用户行为改动，未运行 Rust 定向测试；无可见布局变化，未另拍
整窗截图。

## 1. Model Info 页面拆分（modelinfo-split）

- `ConceptModelInfoDialog.tsx` 713→583 行：仅拆出内联 Credits/Rendering/Statistics 三个
  页面（File 已拆）；保留具名导出 `ConceptModelInfoDialog`（无 props）、共享 store/open/
  category/tabRefs/focus/Esc/关闭/deep-link、renderPage 11 分支、Units 页全部 state
  （draft/busy/error）+ UNITS submit 漏斗。
- 新增 `ConceptModelInfoCreditsPage.tsx`（50 行）、`ConceptModelInfoRenderingPage.tsx`
  （72 行）、`ConceptModelInfoStatisticsPage.tsx`（81 行），均具名导出；纯 display-only
  props：Credits/Rendering 接 t + 已解析 view；Statistics 接 t/rows/purgeAdmitted/
  purgeTitle/auditAdmitted/auditTitle/runPurge/runAudit。Dialog 独占 useShell、三类视图
  读取、canCommand('PURGE'/'AUDIT')、close 与 shell.runCommand；runPurge/runAudit 原逻辑
  与顺序逐字保留在 Dialog（close 先于 runCommand、guard 保留）；三页 JSX 用 Python 与 HEAD
  原块逐字节比对 identical；DOM/class/aria/disabled/title/onClick/data/text 不变；
  Dialog 移除未使用的 DisabledButton import（Controls 导出不变，split 测试同步）。
- renderPage 签名改为 (id, inputs: ModelInfoPageInputs)；Units/File/Components/Geo/Static
  分支调用/传参不变；仅 Dialog 内视图计算时机从“切到对应页”变为“窗口打开时纯函数计算”
  （无副作用；canCommand 纯准入），无可见布局/行为变更；无新 state/命令/IPC/存储/文案/
  CSS/循环 import；显式 .ts/.tsx 与 type-only import。
- 测试：更新 model-info-actions/audit/credits/file/split/test 读真实新页或改为 Dialog
  状态读取/接线 + 新页展示断言；未删/放宽；新增 312 行 `concept-model-info-pages.test.ts`
  （具名导出/旧文件 import+render/精确 import/无循环/display-only/state 计数/行数 band
  Dialog 500–620、新页 <1000/无品牌/CJK/双语 key）。**边界**：纯结构拆分；未真实 DOM/
  WebView/视觉验收。

## 2. Tags 面板行/颜色编辑器拆分（tags-panel-split）

- `ConceptTagsPanel.tsx` 751→576 行：实际入口仍 `ConceptTagsPanel`/`conceptTagsStore`，
  tray-body import 与 `<ConceptTagsPanel />` 不变；主体保留全部共享 state/ref/effect
  （3 useState、6 useRef、4 useEffect、1 useSyncExternalStore）、store 读写、search/
  filter、create/rename/delete/confirm、make current/visibility、linetype submit、color
  plan/submit/close、focus 归还、navigateRowName/rowNameKeyDown；主体新增
  renameFieldKeyDown、colorEditorKeyDown 承接原内联行为。
- 新增 `TagsPanelRow.tsx`（184 行，具名导出 TagsPanelRow）、`TagsColorEditor.tsx`
  （120 行，具名导出 TagsColorEditor）；仅 props/回调 + useI18n/Icon；无 store/shell/
  invoke/命令/状态/存储/CSS/循环 import；DOM/class/aria/disabled/title/onChange/onClick/
  data 保留，单元映射到新行/颜色编辑器。
- 未改 tags.ts/CSS/i18n/Rust；无新文案/命令/IPC/存储。
- 测试：6 个既有 tags 测试把行/颜色编辑器断言改读真实新组件（未删/放宽；结构计数按主体
  位置保留，新增 main→row/editor 回调链断言）；新增 390 行 `concept-tags-split.test.ts`
  （具名导出/import+render/DOM 顺序/精确 import/显式扩展名/type-only/单向无循环/
  display-only/state 所有权/行数 450–580 与 <1000/无品牌 CJK/双语 key）。**边界**：
  纯行为不变结构拆分；未真实 DOM/键盘/WebView。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4841 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BmxNSZtV.css 707,580 B；index-ZKC45zId.js 4,412,839 B）

python3 scripts/check-i18n.py       PASS: 10551 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6613 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 4841/0）。新增/更新测试：
`concept-model-info-pages.test.ts`、`concept-tags-split.test.ts` 及上述既有测试的读取
路径/所有权/行数 band 更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；两 lane 均为行为不变结构拆分
（未新增用户功能/命令/IPC/i18n/CSS）；未做真实 DOM/视觉验收；无可见布局变化未另拍截图；
本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
