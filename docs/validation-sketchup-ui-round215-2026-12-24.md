# 概念域 SketchUp 风格 UI 第九十五轮（2026-12-24）

本轮为**真实宿主 Outliner 搜索验证轮**（无源码改动、0 lane）：在真实 Linux Wayland +
Quadro P620 宿主内打开四线夹具，切 concept、打开大纲托盘，合成 DOM 输入验证 Outliner
本地过滤、无匹配中性状态与 Escape 清空恢复。

**证据边界**：真实宿主 WebView 内合成 DOM `input`/`keydown` 事件，不是真实 OS 鼠标键盘/
焦点/IME；未做像素 diff/DPI/其它平台运行时验收；Windows/macOS/Android/Web **NOT
VERIFIED**；无真实 WebView 重启；本轮无源码改动，未重跑 `npm run build`/`cargo build`
（沿用 round 210/213/214 构建内嵌产物，EXIT 0）；未重跑测试（最近全量 round 94 后
5135/0）。

## 1. Outliner 搜索真实宿主探针

用 `/tmp/probe-r215-outliner-search.js`（合成 DOM，真实宿主）打开
`fixtures/dwg/synthetic-four-lines.dwg` 并打开“大纲”托盘：
- 过滤前行名称 `before=['AcDbLine #1','AcDbLine #2','AcDbLine #3','AcDbLine #4']`；
- 在 `.concept-outlinerpanel__search-input` 输入 `Line`（native value setter + input
  事件）→ `filteredLine` 仍为四行（四行名称都含 Line）；
- 输入 `zzz` → 行数 0，`role=status` 匹配文案 `没有与“zzz”匹配的对象`（真实中性无匹配
  状态）；
- 在搜索框派发 Escape（bubbles/cancelable）→ `cleared` 恢复四行。
- 边界：合成 DOM 事件非真实键鼠/IME；未测方向键/折叠/重命名/选择/菜单/拖拽（Node 契约
  覆盖）；无截图。

## 2. 本轮验证

```text
本轮无源码/测试/CSS/i18n/Rust 改动（工作树仅新增本验证文档及交接/概念记录）。
最近全量（round 94 Tags stale guard 后）：
  (cd apps/desktop-ui && npm test)   PASS: 5135 passed / 0 failed（tsc 多 tsconfig + Node）
  python3 scripts/check-i18n.py      PASS: 10564 keys
  python3 scripts/check-file-size.py PASS: 6711 code files, limit 1000 lines
  python3 scripts/check-file-naming.py PASS
round 202/207/209/210/213/214 npm run build 与 cargo build EXIT 0（最近 round 214）。
本轮未重跑 npm test/build/cargo build；npm run build 与 cargo build 本轮 NOT RUN
（无源码改动；探针使用 round 214 构建内嵌产物）。
```

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽/Focus/IME、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启与持久化文件重启保持；合成 DOM 事件
只证明受控组件→真实宿主过滤/状态，不证明真实用户输入/像素；Outliner 其他键盘/折叠/选择/
菜单/拖拽未在本轮真实宿主验证（Node 契约覆盖）；本轮无源码改动，未运行全量 Rust/clippy/
wasm 门禁。
