# 概念域 SketchUp 风格 UI 第九十一轮（2026-12-24）

本轮为**真实宿主 Shortcuts 过滤验证轮**（无源码改动、0 lane）：在真实 Linux Wayland +
Quadro P620 宿主内打开 Preferences > 快捷键页，用合成 DOM 输入验证 93 条真实功能列表的
本地过滤、无匹配状态与清空恢复。补充 Shortcuts 过滤此前主要只有 Node 契约/源码断言的
真实宿主行为证据。

**证据边界**：真实宿主 WebView 内合成 DOM `input` 事件，不是真实 OS 鼠标键盘/焦点/IME；
未做像素 diff/DPI/其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无
真实 WebView 重启；本轮无源码改动，未重跑 `npm run build`/`cargo build`（沿用 round 202/
207/209/210 构建内嵌产物，EXIT 0）；未重跑测试（最近全量 round 90 后 5130/0）。

## 1. Shortcuts 过滤真实宿主探针

用 `/tmp/probe-r211-shortcuts-filter.js`（合成 DOM，真实宿主）打开首选项→快捷键页：
- 初始 `.concept-preferences__list-row` 数 `beforeCount=93`（真实 CONCEPT_SHORTCUT_FUNCTIONS
  全量行）；
- 在 `.concept-preferences__search-input` 输入 `缩放`（native value setter + input 事件）
  → 过滤结果 3 行：`['缩放S', '范围缩放Shift+Z', '窗口缩放']`；
- 再输入 `zzz` → 0 行，`.concept-preferences__list-empty` 显示真实中性文案
  `没有匹配的功能`；
- 清空搜索框 → 行数恢复 `clearedCount=93`。
- 边界：合成 DOM 事件非真实键鼠/IME；未测方向键导航/捕获/导入导出（Node 契约覆盖）；
  无截图；清空通过 setValue 而非真实键盘输入。

## 2. 本轮验证

```text
本轮无源码/测试/CSS/i18n/Rust 改动（工作树仅新增本验证文档及交接/概念记录）。
最近全量（round 90 Outliner 重置后）：
  (cd apps/desktop-ui && npm test)   PASS: 5130 passed / 0 failed（tsc 多 tsconfig + Node）
  python3 scripts/check-i18n.py      PASS: 10564 keys
  python3 scripts/check-file-size.py PASS: 6710 code files, limit 1000 lines
  python3 scripts/check-file-naming.py PASS
round 202/207/209/210 npm run build 与 cargo build EXIT 0（最近 round 210）。
本轮未重跑 npm test/build/cargo build；npm run build 与 cargo build 本轮 NOT RUN
（无源码改动；探针使用 round 210 构建内嵌产物）。
```

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽/Focus/IME、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启与持久化文件重启保持；合成 DOM 事件
只证明受控组件→真实宿主过滤/状态，不证明真实用户输入/像素；Shortcuts 方向键/捕获/导入
导出未在本轮真实宿主验证（Node 契约覆盖）；本轮无源码改动，未运行全量 Rust/clippy/wasm
门禁。
