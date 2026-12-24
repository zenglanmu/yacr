# 概念域 SketchUp 风格 UI 第八十八轮（2026-12-24）

本轮为**真实宿主回归验证轮**（无源码改动、0 lane）：验证 round 87 Files 页组件拆分后真实
宿主布局与拆分前一致；验证 Preferences 取消丢弃 Files 编辑；验证 Materials 搜索无匹配
状态与 Escape 清空恢复。全部在真实 Linux Wayland + Quadro P620 宿主内用合成 DOM 事件
执行。

**证据边界**：真实宿主 WebView 内合成 DOM `click`/`input`/`change`/`keydown` 事件，不是
真实 OS 鼠标键盘/焦点/IME；未做像素 diff/DPI/其它平台运行时验收；Windows/macOS/Android/
Web **NOT VERIFIED**；无真实 WebView 重启；本轮无源码改动，未重跑 `npm run build`/
`cargo build`（沿用 round 202/207 构建内嵌产物，EXIT 0）；未重跑测试（最近全量 round 87
后 5128/0）。

## 1. Files 页拆分后布局

用 `/tmp/probe-r197-files-scroll.js` 与 `YACR_PROBE_CAPTURE_FULL` 在真实宿主产出
1920×1011 合成整窗截图（不提交）：真实截图 SHA-256 与 round 202（拆分前）截图完全相同
（`0359eac26f65e6286a24cea671079f71972d2614062691e1380c090e83c2d561`）：
- 首选项→文件页底部：引用路径类型相对路径；导出默认值 PDF/2010/7.0 + 包括图层信息
  checkbox + PDF help；导入默认值 导入边段上限 16000000 段 + 范围 help；确定/取消正常，
  布局与拆分前逐像素一致（同一截图哈希）。合成 DOM 截图非真实键鼠/像素验收。

## 2. Preferences 取消丢弃 Files 编辑

用 `/tmp/probe-r208-files-cancel.js`（合成 DOM，真实宿主）：
- 基线 `cad_settings`：`dxfVersion=2010`、`pdfIncludeLayers=false`、
  `importMaxMeshEdges=16000000`；
- Files 页将 DXF 选 2018、勾选 PDF 图层、导入上限输入 20000000；DOM 读回
  `{dxf:'2018', layer:true, importValue:'20000000'}`；
- 找到并点击“取消”（cancelFound=true），等待后读 `cad_settings`：
  `dxfVersion=2010`、`pdfIncludeLayers=false`、`importMaxMeshEdges=16000000`（全部保持
  基线，取消丢弃草稿成功）；`dialogStillOpen=false`（对话框关闭）。
- 边界：合成 DOM 事件非真实键鼠；未测 X/Esc/遮罩（Node 契约覆盖）；恢复/取消路径均未
  写 host。

## 3. Materials 搜索无匹配/Escape 清空

用 `/tmp/probe-r208-materials-nomatch.js`（合成 DOM，真实宿主）打开
`fixtures/rvt/synthetic-materials.glb`（12 个材质）并打开材质托盘：
- 过滤前 tile 数 `beforeCount=12`；
- 在 `.concept-materialsPanel__searchInput` 输入 `zzz`（native value setter + input
  事件）→ tile 数 `zzzCount=0`，`noMatch` 中出现真实中性状态文案 `没有匹配的材质`；
- 在搜索框派发 Escape（bubbles/cancelable）→ 搜索框 value 清空（`clearedValue=''`）、
  tile 数恢复 `clearedCount=12`；summaryFound=true、selectFound=true。
- 边界：合成 DOM 事件非真实键鼠/IME；未测清除按钮点击（Node 契约覆盖）；无截图。

## 4. 本轮验证

```text
本轮无源码/测试/CSS/i18n/Rust 改动（工作树仅新增本验证文档及交接/概念记录）。
最近全量（round 87 组件拆分后）：
  (cd apps/desktop-ui && npm test)   PASS: 5128 passed / 0 failed（tsc 多 tsconfig + Node）
  python3 scripts/check-i18n.py      PASS: 10564 keys
  python3 scripts/check-file-size.py PASS: 6709 code files, limit 1000 lines
  python3 scripts/check-file-naming.py PASS
round 202/207 npm run build 与 cargo build EXIT 0。
本轮未重跑 npm test/build/cargo build；npm run build 与 cargo build 本轮 NOT RUN
（无源码改动；探针使用 round 207 构建内嵌产物）。
```

**NOT VERIFIED / 未实现边界**：无参考截图自动逐像素 diff；无真实 OS 鼠标/键盘/拖拽/
Focus/IME、DPI/缩放或其它平台运行时验收；无真实 WebView 重启与持久化文件重启保持；合成
DOM 事件只证明受控组件→真实宿主状态/行为，不证明真实用户输入/像素；取消路径只验证了
取消按钮；Materials 无匹配/Escape 只验证合成事件；本轮无源码改动，未运行全量 Rust/
clippy/wasm 门禁。
