# 概念域 SketchUp 风格 UI 第七十八轮（2026-12-24）

本轮 2 个并发 worktree lane，均为行为不变的结构拆分：Model Info 对话框状态/流程 hook、
Help Center 状态/流程 hook。主控合并、运行前端测试/构建/门禁与 cargo build；无可见布局
变化，未另拍截图/探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS/用户行为改动，未运行 Rust 定向测试；无真实 DOM/视觉验收。

## 1. Model Info 对话框状态 hook 拆分（modelinfo-state-hook）

- `ConceptModelInfoDialog.tsx` 428→259 行：保留 `ConceptModelInfoDialog` 具名导出（无
  props）/挂载链/Shell 链、完整 JSX、renderPage 与页面组件接线；Units 的 draft/busy/
  error 3 个 state 与 UNITS 提交 funnel 原样留窗口；保留 backdrop 关闭与关闭按钮 onClick。
- 新增 `useModelInfoDialog.ts`（204 行）：接管 open/active 的 useSyncExternalStore 订阅、
  activeRef/tabRefs/EMPTY_TAB_REFS；打开时聚焦、Escape 捕获关闭、关闭后焦点返回 effect
  （[open] 依赖与顺序）；focusCategory/onCategoryKeyDown/registerTab；status/fileSource/
  Credits/Rendering/Statistics 派生视图、canCommand 与 purgeTitle/auditTitle；
  runPurge/runAudit（保持先 closeConceptModelInfoDialog() 再 runCommand 的顺序）；导出
  ModelInfoPageInputs 接口供窗口 type 引用。
- 状态计数按真实位置：Dialog useState 保持 3（Units）；hook 0 state/ref 归属与订阅/effect
  按真实；行数 band 400–520→180–280（实测 259）。未改 model-info*.ts/Controls/Sidebar/
  StaticPages/各页/CSS/i18n/Rust；新 hook 无新 IPC/存储/文案/CSS/循环。
- 测试：更新 10 个 model-info 源码扫描测试（actions/audit/components/credits/file/pages/
  split/units-split/test）读取 hook 或真实切片，保留/补强原断言（未删/放宽）；新增
  `concept-model-info-state-hook.test.ts`（hook 导出唯一/窗口单次无条件调用/挂载链与
  公开导出兼容/精确 import/type-only/显式扩展/无循环/state-ref-订阅-页面输入所有权/
  Units state 留窗口且 hook 不触碰 funnel/effect 顺序/焦点进入返回/Escape 捕获/deep-link
  无本地副本/PURGE-AUDIT close-before-run 时序/仅既有 4 个 i18n 键/无新 IPC 存储 CSS
  文案/行数/品牌 CJK）。**边界**：纯派生读取现在位于 hook 顶层，关闭状态重渲染时也会
  执行（纯读取无副作用）；未真实 React 运行时/DOM 验收。

## 2. Help Center 状态 hook 拆分（help-dialog-state-hook）

- `ConceptHelpDialog.tsx` 380→212 行：保留具名导出 `ConceptHelpDialog`、HelpWindow 本地
  结构、Shell 挂载链、原 JSX 逐字节不变（Python 对比 6652 字节一致）、blockTitle、open
  flag 订阅与 if(!open) return null、关闭按钮/遮罩的 closeConceptHelpDialog 调用、
  concept-help.css 导入。
- 新增 `useConceptHelpDialog.ts`（231 行）：5 useState（category/query/selectedCommand/
  busy/error）、5 useRef（searchRef/categoryRefs/rowRefs/requestedRef/busyRef）、2 个外部
  store 订阅（conceptHelpDialogCommand/shortcutOverridesSnapshot）、3 个 effect 顺序保持
  （deep-link 替换→Escape/焦点恢复→deep-link 滚动）、派生 rows/visibleCommands/selected/
  selectedShortcut/selectedRowCommand/block、分类切换与方向键循环、条目 Arrow/Home/End
  导航、选择、runSelected 的 shell 准入/唯一 submitCommand/失败提示/成功后关闭。
- 未改 help.ts/help-dialog.ts/shortcut-overrides/CSS/i18n/Rust；新 hook 无新命令/IPC/
  存储/文案/CSS/循环；行数 band 窗口 180–260（实测 212）、hook ≤400（实测 231）。
- 测试：更新 concept-help-center/keys 测试把逻辑/键盘/状态/ref 计数改读 hook，JSX/aria/
  标题断言留窗口并加入 BANNED 扫描列表（未删/放宽）；新增 `concept-help-state-hook.test.ts`
  （413 行：hook 导出与窗口单次 import/调用/精确 import/无循环/state-ref-store-effect
  所有权计数/deep-link-Escape-focus-scroll 时序与 Run Tool 分支顺序/无新文案命令 IPC
  存储 CSS/行数预算）。**边界**：open flag 订阅留窗口以维持“关闭即卸载 HelpWindow”
  生命周期；Escape 与 Run 成功后的关闭在 hook，关闭按钮/遮罩 JSX 仍直接调用既有 store
  函数；未真实 DOM/键盘验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 5070 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-PiYo4WpQ.css 710,146 B；index-BzIuZLha.js 4,440,597 B）

python3 scripts/check-i18n.py       PASS: 10562 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6699 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 5070/0）。新增/更新测试：
`concept-model-info-state-hook.test.ts`、`concept-help-state-hook.test.ts` 及上述既有
测试的读取路径/state 计数/行数 band 更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；两 lane 均为行为不变结构拆分
（未新增用户功能/命令/IPC/i18n/CSS）；未做真实 DOM/视觉验收；无可见布局变化未另拍截图/
探针；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
