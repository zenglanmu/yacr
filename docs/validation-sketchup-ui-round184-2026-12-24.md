# 概念域 SketchUp 风格 UI 第六十四轮（2026-12-24）

本轮 1 个 worktree lane，行为不变的结构拆分：Preferences 页面路由渲染拆分。主控合并、
运行前端测试/构建/门禁与 cargo build；无可见布局变化，未另拍截图/探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS/用户行为改动，未运行 Rust 定向测试；无真实 DOM/视觉验收。

## 1. Preferences 页面路由拆分（prefs-pages-split）

- `ConceptPreferencesDialog.tsx` 612→419 行：保留 `ConceptPreferencesDialog` 具名导出、
  props/宿主 import 兼容、全部共享 state/ref/effect（6 useState/4 useEffect/2 useRef/
  2 useSyncExternalStore）、draft/baseline/loadPhase/loadError/busy/error、PAGES/页键/
  焦点/键盘导航、readSettings/writeSetting/settle、theme apply、resetWorkspace、Esc/
  遮罩/关闭、短路捕获守卫、deep-link 订阅、controls builder、loading/error 提示与 CSS
  import。
- 新增 `ConceptPreferencesPageContent.tsx`（222 行，具名导出
  `ConceptPreferencesPageContent` + 仅类型 `PreferencesPageControls`）：10 分支 switch
  与 `CompatibilityPage` 逐字节搬移（脚本与 HEAD 原块 diff identical），仅改组件 props
  签名；传入各页 props/回调；无 state/host/store/命令/IPC/存储/文案/CSS；import 集固定
  且显式 .ts/.tsx/type-only、无循环。
- 未改各页/Chrome/General/preferences-draft/settings/CSS/i18n/Rust；无新 state/命令/
  IPC/存储/文案。
- 测试：更新 16 个 Preferences 源码扫描测试（split/chrome/dialog/files/graphics/theme/
  workspace-navigation/workspace-prefs/shortcuts-edit/menu-deeplinks/drawing/drawing-
  split/drawing-selection/drawing-pointer/background/settings）及 chrome-polish 清单，
  按真实新组件/切片读取并保留/补强断言（未删/放宽）；新增 313 行
  `concept-preferences-pages-split.test.ts`（具名导出/controls 接口/Dialog import+
  render/页分支顺序与原始 props 接线/controls 字段与 builder 一致/import 集/显式扩展名/
  type-only/无循环/display-only/state 所有权/行数 419/222/无品牌 CJK/双语 key）。
  **边界**：纯表现层结构拆分，行为预期零变更；未真实 DOM/视觉/WebView。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4921 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BmxNSZtV.css 707,580 B；index-D4g2G5Cd.js 4,421,356 B）

python3 scripts/check-i18n.py       PASS: 10551 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6644 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（lane 合并后首次全量 `npm test` 即 4921/0）。新增/更新测试：
`concept-preferences-pages-split.test.ts` 及上述既有测试的读取路径/行数 band 更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；纯行为不变结构拆分（未新增
用户功能/命令/IPC/i18n/CSS）；未做真实 DOM/视觉验收；无可见布局变化未另拍截图/探针；
本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
