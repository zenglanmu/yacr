# 概念域 SketchUp 风格 UI 第五十一轮（2026-12-23）

本轮先由 lane 1 查明 `cad_status` 不投影 MSAA 并停在阻塞，随后用完整 lane 追加真实
`msaaMode` status 投影（Rust）并在 Model Info > Rendering 只读显示抗锯齿真实状态。主控
合并、运行前端全量测试/构建、Rust 定向测试、门禁，并在真实 Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo test -p cad-ui-core` 两项定向测试（status 投影与
token round-trip）、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启/真实 GPU 像素验收；未运行全量 Rust 测试/clippy/wasm。

## 1. MSAA status 投影 + Rendering 只读状态（rendering-aa）

- **阻塞记录**：上一 lane 查证 `cad_status` 仅投影 visual_style/guide_style/body_edges/
  body_edge_color（`cad_status.rs`）与 theme/navigation（`snapshot.rs`），TS CadStatus 无
  msaaMode，shell/context 无 settings store；真实 MSAA 值只在 `cad_settings`；按“无真实
  状态源不造数据”原则未改代码并保持原 DisabledCheck。
- **Rust status 投影**：`crates/cad-ui-core/src/session/status/cad_status.rs` 新增
  `msaa_mode: Option<String>`（`skip_serializing_if=None` → wire `msaaMode`）；
  `session/snapshot.rs` 从 `settings.msaa_mode` 投影真实值；`status/assemble_status.rs`、
  `status_unsupported.rs`、`shell/tests.rs` 构造补 None；新增/更新
  `session_settings_omit_the_font_directory_fields` 测试（status 投影/camelCase/无 session
  省略；另 `session_msaa_mode_round_trips_only_its_tokens`）；不改 `cad_settings` 语义、
  不新增命令/IPC/存储，宿主 real settings `off|2x|4x` 原样投影不归一化。
- **TS/Model Info**：`cad-status-shape.ts` 可选 `msaaMode?: 'off'|'2x'|'4x'`；
  `cad-status-parse.ts` 仅允许缺省或三 token（其它 `CAD_STATUS_INVALID`；旧宿主缺字段仍
  可解析）；`model-info-rendering.ts` source 增 `msaaMode?: unknown`、view 增
  `antiAliased` 状态，严格识别 off/2x/4x，缺失/非法→unavailable 不猜默认；
  `ConceptModelInfoDialog.tsx` RenderingPage 读取 `status?.msaaMode` 传 checked/valueKey/
  titleKey/unavailable；`ConceptModelInfoControls.tsx` 扩展共享 DisabledCheck 可选
  props（`checked={checked === true}`、`readOnly disabled`、可选真实 token 文本、默认
  unavailable title，旧调用外观不变）。
- 显示：可用时只读 checkbox `checked = msaaMode !== 'off'`，旁边显示真实 token
  `options.msaaMode.off/2x/4x`（如 4x）；缺失/非法/无文档显示禁用+中性 unavailable，
  不猜；不可编辑、不写 host、不新 IPC/命令/异步/本地状态；title 复用
  `options.help.msaaMode`；原有 Rendering 只读 rows（visualStyle/body edges/edge color/
  guide style）与 `Group`/控件样式不回归；其它页/设置不回归；i18n 复用已有 key，无新增。
- 测试：`concept-model-info-credits.test.ts` 更新 status parser 缺省/三 token/非法拒绝、
  modelInfoRendering 三 token/缺失非法/loading/no-document、RenderingPage 真实只读/无
  写入 IPC、i18n 检查；`concept-model-info-split.test.ts` 同步 Controls 断言（import 未
  改）。**边界**：Rust `CadStatus` 仅 Serialize 无 Deserialize，旧 JSON 缺字段兼容在 TS
  parser 测试；只读显示不是 GPU 像素验收。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4770 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-DbKSNHGN.css 707,238 B；index-DLYijJpc.js 4,398,595 B）

python3 scripts/check-i18n.py       PASS: 10549 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6581 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS

cargo test -p cad-ui-core session_status_projects_msaa_mode_verbatim_and_omits_without_session --locked
  PASS: 1 passed
cargo test -p cad-ui-core session_msaa_mode_round_trips_only_its_tokens --locked
  PASS: 1 passed
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（前端首次全量 `npm test` 即 4770/0；Rust 两项定向通过）。新增/
更新测试：Rust `session_settings_omit_the_font_directory_fields.rs`、
`concept-model-info-credits.test.ts`、`concept-model-info-split.test.ts`。

## 3. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开 Model Info 的“渲染”页；`YACR_PROBE_CAPTURE_FULL` 产出
1920×1011 合成整窗截图并人工查看（不提交）：

- **Model Info > 渲染**：当前显示（显示样式 着色/边线 开/边线颜色 此版本不可用/参考线
  颜色 #3373d9/参考线线型 虚线）；渲染组显示只读勾选的“使用消除锯齿纹理 4x”（disabled
  checkbox + 真实 token 4x）；布局正常未溢出。
- MSAA 实际 GPU sample/像素/降级未做真实 GPU 验收，仍 NOT VERIFIED；只读状态点击不可
  编辑已由 disabled/readOnly 源码与测试覆盖；前几轮界面回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启/真实 GPU 像素验收；`msaaMode` status
为加性可选（旧宿主缺省、无 session 省略；TS parser 严格三 token 或缺失）；Rendering 只读
展示真实 MSAA 状态，不写 host；未运行全量 Rust 测试/clippy/wasm 门禁。
