# 概念域 SketchUp 风格 UI 第八十四轮（2026-12-24）

本轮为**真实宿主 Materials 搜索验证轮**（无源码改动、0 lane）：在真实 Linux Wayland +
Quadro P620 宿主内打开带文档材质的夹具，切 concept、打开材质托盘，用合成 DOM 输入筛选
并截图/JSON 读回。验证 round 75 的 Materials 本地搜索（此前只有 Node 契约/源码断言，
无真实宿主探针）。

**证据边界**：真实宿主 WebView 内合成 DOM `input` 事件，不是真实 OS 鼠标键盘/焦点/IME；
未做像素 diff/DPI/其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无
真实 WebView 重启；本轮无源码改动，未重跑 `npm run build`/`cargo build`（沿用 round
202 构建内嵌产物，EXIT 0）；无新测试/门禁改动，测试计数沿用最近全量 5121/0。

## 1. 夹具与真实宿主探针

- 打开 `fixtures/rvt/synthetic-materials.glb`（`--open`；文档含 12 个内置/文档材质：Red,
  Orange, Yellow, Green, Cyan, Blue, Purple, Gray, White, Black, Wood, Glass），切
  concept 域，打开“材质”托盘，确认 Select 页搜索框存在（`.concept-materialsPanel__
  searchInput`），tray summary 找到。
- 合成 DOM 探针 `/tmp/probe-r204-materials-search.js`：读取过滤前 tile 名称数组 →
  native value setter 写入 `Red` + `input` 事件 → 读取过滤后 tile 名称：
  * before = `[Red, Orange, Yellow, Green, Cyan, Blue, Purple, Gray, White, Black, Wood, Glass]`；
  * filtered = `[Red]`（只保留名称含 Red 的 tile，大小写/trim 规则由 Node 测试覆盖）；
  * noMatch = `[]`（有匹配时不显示无匹配状态）；summaryFound=true、selectFound=true。
- 同一脚本用 `YACR_PROBE_CAPTURE_FULL` 产出 1920×1011 合成整窗截图（不提交）人工审阅：
  材质托盘 Select 页顶部显示搜索框值 `Red` + 清除按钮，tile 网格只显示 Red 红色立方体
  一个 tile；材质名称 Red/预览/选择/编辑页签/打开材质浏览器/材质报告等原控件保留，布局
  未溢出。

## 2. 本轮验证

```text
本轮无源码/测试/CSS/i18n/Rust 改动（工作树仅新增本验证文档及交接/概念记录）。
最近全量（round 82 变更后、round 83 复跑）：
  (cd apps/desktop-ui && npm test)   PASS: 5121 passed / 0 failed（tsc 多 tsconfig + Node）
  python3 scripts/check-i18n.py      PASS: 10564 keys
  python3 scripts/check-file-size.py PASS: 6706 code files, limit 1000 lines
  python3 scripts/check-file-naming.py PASS
本轮未重跑 npm test/build/cargo build；npm run build 与 cargo build 本轮 NOT RUN
（无源码改动；round 202 EXIT 0，探针使用该构建内嵌产物）。
```

**NOT VERIFIED / 未实现边界**：`fixtures/rvt/synthetic-materials.glb` 是合成材质夹具，
不是真实 RVT/大模型；合成 DOM 事件/截图非真实用户输入/像素验收；未测真实 IME、焦点、
键盘导航、清除按钮点击/无匹配/隐藏 selected tile 行为（Node 契约覆盖）；无参考截图逐像素
diff、DPI/其它平台运行时验收（Windows/macOS/Android/Web **NOT VERIFIED**）；无真实
WebView 重启；本轮无源码改动，未运行全量 Rust/clippy/wasm 门禁。
