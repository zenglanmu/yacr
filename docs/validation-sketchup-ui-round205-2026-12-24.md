# 概念域 SketchUp 风格 UI 第八十五轮（2026-12-24）

本轮为**真实宿主 GPU 设置写入验证轮**（无源码改动、0 lane）：在真实 Linux Wayland +
Quadro P620 宿主内操作 Preferences > 图形 的 GPU 存储/预算控件并确定，读回
`cad_settings`，随后经 host IPC 恢复基线。验证 round 80 新增 GPU 存储/预算设置的真实
UI→host 写入/依赖显隐/回读闭环（此前只有截图验证显隐，未验证写入）。

**证据边界**：真实宿主 WebView 内合成 DOM `click`/`input` 事件，不是真实 OS 鼠标键盘/
焦点/IME；未做像素 diff/DPI/其它平台运行时验收；Windows/macOS/Android/Web **NOT
VERIFIED**；无真实 WebView 重启；写入经 UI 触发但恢复通过 host IPC 完成，非 UI 取消/
Reset；未验证持久化文件重启保持（仅 host 读回）。本轮无源码改动，未重跑 `npm run
build`/`cargo build`（沿用 round 202 构建内嵌产物，EXIT 0）；未重跑测试（最近全量
round 82 后 5121/0，round 83 复跑 5121/0）。

## 1. GPU 存储/预算真实写入探针

用 `/tmp/probe-r205-gpu-write.js`（合成 DOM，真实宿主）打开首选项→图形页：
- 基线 `cad_settings`：`gpuStorageDisabled=true`，`gpuBudgetPercent=80`；初始“禁用 GPU
  存储”checkbox 已勾选、预算行隐藏（依赖规则）；
- 合成点击 `#concept-preferences-gpu-storage-disabled` 取消勾选 → 预算行出现
  （`budgetVisible=true`）；native value setter 设置
  `#concept-preferences-gpu-budget-percent` 为 `60`（input 事件），DOM 读回
  `{storageChecked:false, budgetVisible:true, budgetValue:'60'}`；
- 点击“确定”（okFound=true），等待后读 `cad_settings`：
  `gpuStorageDisabled=false`、`gpuBudgetPercent=60`（真实 host 写入成功，且 storage 与
  budget 两 key 均写入）；
- host IPC `cad_set_setting` 恢复 `true`/`80`，读回 restored
  `{gpuStorageDisabled:true, gpuBudgetPercent:80}`。
- 边界：合成 DOM 事件非真实键鼠；恢复走 host IPC；未测真实 GPU 设备 re-attach 语义/
  存储禁用时预算隐藏不写（Node 契约已覆盖）。

## 2. 本轮验证

```text
本轮无源码/测试/CSS/i18n/Rust 改动（工作树仅新增本验证文档及交接/概念记录）。
最近全量（round 82 后、round 83 复跑）：
  (cd apps/desktop-ui && npm test)   PASS: 5121 passed / 0 failed（tsc 多 tsconfig + Node）
  python3 scripts/check-i18n.py      PASS: 10564 keys
  python3 scripts/check-file-size.py PASS: 6706 code files, limit 1000 lines
  python3 scripts/check-file-naming.py PASS
本轮未重跑 npm test/build/cargo build；npm run build 与 cargo build 本轮 NOT RUN
（无源码改动；round 202 EXIT 0，探针使用该构建内嵌产物）。
```

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽/Focus/IME、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启与持久化文件重启保持验收；恢复基线
通过 host IPC 而非 UI 取消/Reset；合成 DOM 事件只证明 UI 受控组件→真实 host 写入/回读
闭环，不证明真实用户输入/视觉像素；GPU 存储/预算对真实渲染设备的下次 attach 生效未验；
本轮无源码改动，未运行全量 Rust/clippy/wasm 门禁。
