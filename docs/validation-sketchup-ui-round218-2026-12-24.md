# 概念域 SketchUp 风格 UI 第九十八轮（2026-12-24）

本轮为**真实宿主 Help Center 搜索验证轮**（无源码改动、0 lane）：在真实 Linux Wayland +
Quadro P620 宿主内打开帮助中心，合成 DOM 输入验证 92 条帮助工具的本地过滤、无匹配
中性状态与清空恢复。

**证据边界**：真实宿主 WebView 内合成 DOM `input` 事件，不是真实 OS 鼠标键盘/焦点/IME；
未做像素 diff/DPI/其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无
真实 WebView 重启；本轮无源码改动，未重跑 `npm run build`/`cargo build`（沿用 round
213/214/216 构建内嵌产物，EXIT 0）；未重跑测试（最近全量 round 96 后 5139/0）。

## 1. Help Center 搜索真实宿主探针

用 `/tmp/probe-r218-help-search.js`（合成 DOM，真实宿主）打开 帮助→帮助中心：
- 打开成功（opened=true，dialogText 显示 帮助中心/全部工具/绘图/编辑/视图/文件/键盘
  快捷键及工具列表）；初始 `.concept-help__row` 数 `beforeCount=92`；
- 在 `.concept-help__search-input` 输入 `直线`（native value setter + input 事件）→
  `filtered=['直线L']`；
- 输入 `zzz` → `zzzCount=0`，`.concept-help__empty` 显示真实中性文案 `没有匹配的工具。`；
- 清空搜索框 → `clearedCount=92` 恢复全量。
- 边界：合成 DOM 事件非真实键鼠/IME；未测分类切换/方向键/HomeEnd/Run Tool/deep-link/
  焦点恢复（Node 契约覆盖）；无截图。

## 2. 本轮验证

```text
本轮无源码/测试/CSS/i18n/Rust 改动（工作树仅新增本验证文档及交接/概念记录）。
最近全量（round 96 Help stale guard 后）：
  (cd apps/desktop-ui && npm test)   PASS: 5139 passed / 0 failed（tsc 多 tsconfig + Node）
  python3 scripts/check-i18n.py      PASS: 10564 keys
  python3 scripts/check-file-size.py PASS: 6712 code files, limit 1000 lines
  python3 scripts/check-file-naming.py PASS
round 213/214/216 npm run build 与 cargo build EXIT 0（最近 round 216）。
本轮未重跑 npm test/build/cargo build；npm run build 与 cargo build 本轮 NOT RUN
（无源码改动；探针使用 round 216 构建内嵌产物）。
```

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽/Focus/IME、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启与持久化文件重启保持；合成 DOM 事件
只证明受控组件→真实宿主过滤/状态，不证明真实用户输入/像素；Help Center 其它交互未在本轮
真实宿主验证（Node 契约覆盖）；本轮无源码改动，未运行全量 Rust/clippy/wasm 门禁。
