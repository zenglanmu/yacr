# 概念域 SketchUp 风格 UI 第八十三轮（2026-12-24）

本轮为**真实宿主写入验证轮**（无源码改动）：在真实 Linux Wayland + Quadro P620 宿主
内用合成 DOM 事件操作 Preferences 真实控件 → OK → 读取 `cad_settings` → 用 host
`cad_set_setting` 恢复基线，验证近几轮新增设置的 UI→host 写入/回读闭环；并复跑前端
测试与静态门禁。未派发子智能体（0 lane）。

**证据边界**：真实宿主 WebView 内合成 DOM `click`/`input`/`change` 事件，不是真实 OS
鼠标键盘/焦点/IME；未做像素 diff/DPI/其它平台运行时验收；Windows/macOS/Android/Web
**NOT VERIFIED**；无真实 WebView 重启；写入通过 UI 触发但恢复通过 host IPC 完成，非 UI
取消/Reset 路径；未验证持久化文件重启保持（仅 host 读回）。本轮无源码改动，未重跑
`npm run build`/`cargo build`（沿用 round 202 构建，EXIT 0）；测试与静态门禁已重跑。

## 1. Files 导出默认值真实写入（round 201 功能）

用 `/tmp/probe-r201-export-write.js`（合成 DOM，真实宿主）打开首选项→文件→滚动到底部：
- 基线 `cad_settings`：`dxfVersion=2010`，`acisVersion=7.0`；
- 把 `#concept-preferences-dxf-version` 选为 `2018`、`#concept-preferences-acis-version`
  选为 `21.0`（React onChange），DOM 读回 selected `{dxf:'2018', acis:'21.0'}`；
- 找到并点击“确定”按钮（okFound=true），等待后读 `cad_settings`：
  `dxfVersion=2018`、`acisVersion=21.0`（真实 host 写入成功）；
- 用 host IPC `cad_set_setting` 恢复基线 `2010`/`7.0`，读回确认 restored
  `dxfVersion=2010`、`acisVersion=7.0`。
- 这是 Files 导出默认值三 select 中 DXF/ACIS 的真实 UI→host 写入/回读闭环；`plotFormat`
  本轮未改（截图已确认默认 PDF 可用）。边界：合成事件非真实键鼠；恢复走 host IPC。

## 2. Files PDF 图层/导入上限真实写入（round 202 功能）

用 `/tmp/probe-r202-files-write.js`（合成 DOM，真实宿主）打开首选项→文件→滚动到底部：
- 基线 `cad_settings`：`pdfIncludeLayers=false`，`importMaxMeshEdges=16000000`；
- 点击 `#concept-preferences-pdf-include-layers` checkbox，并把
  `#concept-preferences-import-max-mesh-edges` 数值输入设为 `20000000`（native value
  setter + input 事件）；DOM 读回 selected `{layer:true, importValue:'20000000'}`；
- 点击“确定”（okFound=true），等待后读 `cad_settings`：`pdfIncludeLayers=true`、
  `importMaxMeshEdges=20000000`（真实 host 写入成功）；
- host IPC 恢复 `false`/`16000000`，读回 restored 同基线。
- 边界：UI 数字输入为合成 input 事件非真实键盘/IME；恢复走 host IPC；未测非法输入/取消
  路径（Node 契约已覆盖）。

## 3. refPathType / orbitPoleMode 真实写入（round 197 / 199 功能）

用 `/tmp/probe-r203-prefs-write.js`（合成 DOM，真实宿主）：
- 基线 `cad_settings`：`refPathType=relative`，`orbitPoleMode=clamp`；
- Files 页 `#concept-preferences-ref-path-type` 选 `none` → 点击确定 → `cad_settings`
  `refPathType=none`；host IPC 恢复 `relative`；
- 重新打开首选项→绘图页，`#concept-preferences-orbit-pole-mode` 选 `free` → 点击确定 →
  `cad_settings` `orbitPoleMode=free`；host IPC 恢复 `clamp`；
- 最终 readback restored `{refPathType:'relative', orbitPoleMode:'clamp'}`。
- 边界：合成 DOM `change` 事件；未真实键鼠/焦点；恢复走 host IPC；未测重启持久化。

## 4. 本轮验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 5121 passed / 0 failed

python3 scripts/check-i18n.py       PASS: 10564 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6706 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
```

本轮无源码/测试/CSS/i18n/Rust 改动（工作树仅新增本验证文档及交接/概念记录）。`npm run
build` 与 `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked`
本轮 **NOT RUN**（无源码改动；round 202 已 EXIT 0，且本轮探针使用该构建内嵌产物）。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽/Focus/IME、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启与持久化文件重启保持验收；恢复基线
通过 host IPC 而非 UI 取消/Reset；合成 DOM 事件只证明 UI 受控组件→真实 host 写入/回读
闭环，不证明真实用户输入/视觉像素；本轮无源码改动，未运行全量 Rust/clippy/wasm 门禁。
