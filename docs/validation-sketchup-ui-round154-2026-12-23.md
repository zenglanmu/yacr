# 概念域 SketchUp 风格 UI 第三十四轮（2026-12-23）

本轮 1 个 worktree lane：Model Info > Statistics 加入真实 AUDIT 核查入口（保持 Fix Problems
禁用，不把审计当修复）。主控合并、运行前端测试/构建/门禁，并在真实 Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust 改动，未运行 Rust 定向测试。

## 1. Model Info Statistics 真实 AUDIT（model-info-audit）

- `ConceptModelInfoDialog.tsx` 670→701 行：StatisticsPage 新增真实“核查图形…”按钮
  （`auditAdmitted = shell.canCommand('AUDIT')`）；`runAudit()`：未准入 return → 先
  `closeConceptModelInfoDialog()`（与 Purge 相同，先关窗避免遮挡共享结果）→
  `shell.runCommand('AUDIT')`，走唯一 funnel；无 invoke/新命令/本地结果状态/假成功。
- 按钮位于 Purge 之后、禁用 Fix Problems 之前：`type="button"`、复用
  `concept-model-info__button`、`disabled={!auditAdmitted}`、`title={auditTitle}`、
  aria-label/可见文案 `concept.model_info.statistics.audit`；title 准入时
  `statistics.audit_hint`（说明仅检查并报告，不改动模型），无文档
  `units_dialog.no_document`，有文档但不可用 `concept.model_info.unavailable`（与
  Purge 同规则）。原禁用“修正问题”`DisabledButton` 原样保留；Purge/统计行/空态/其它
  页/StaticPages/Sidebar/Controls/CSS 均未动。
- 真实 AUDIT：命令表 AUDIT 为 payload-free detect-only 绘图审计；前端只发裸 `AUDIT`，
  无 Fix/修复参数（Rust AuditRequest 默认 fix=false，仅 detect）；结果由共享 chrome/
  命令 funnel 显示（非新模态），因此先关 Model Info 窗口。i18n +2
  `concept.model_info.statistics.audit/audit_hint` 中英（“核查图形…”/“检查图形中存储的
  数据并报告发现的问题；不会改动模型。”，共 10521），无品牌/开发词/修复措辞。
- 测试：更新 `concept-model-info-actions.test.ts` 原“statistics 不含 runCommand(AUDIT)”
  断言，改为 pin 真实 AUDIT 动作位于禁用 Fix 之前（不放宽 Fix 仍禁用/invoke/假结果）；
  新增 220 行 `concept-model-info-audit.test.ts`（按钮/文案/aria/title/disabled 条件、
  runAudit 先关窗再 runCommand('AUDIT')、唯一派发且无 payload、无 invoke/cad_command/
  fetch/本地结果状态、Fix 仍禁用、Purge/统计行/表头/空态/Show nested/其它页保留、
  AUDIT 不泄漏到 Statistics 之外、admitCommandText 有文档 admitted/无文档/pending/status
  null unavailable、DOCUMENT_SCOPED 含 AUDIT、双语 key/无修复词/键集一致、Dialog <1000
  且 ≤750）。**边界**：仅 Node 源码断言；未做真实 DOM 点击/结果查看/宿主运行验收。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4638 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-CmJSavGV.css 707,002 B；index-sCTrQ-q8.js 4,349,095 B）

python3 scripts/check-i18n.py       PASS: 10521 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6553 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（lane 合并后首次全量 `npm test` 即 4638/0）。新增/更新测试：
`concept-model-info-audit.test.ts`、`concept-model-info-actions.test.ts`。

## 3. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开 Model Info 的“统计信息”页；`YACR_PROBE_CAPTURE_FULL` 产出
1920×1011 合成整窗截图并人工查看（不提交）：

- **Model Info > 统计信息**：统计表下方按钮行显示“清除未使用项”“核查图形…”（真实可用）
  与禁用的“修正问题”；三按钮同排、布局未溢出。
- AUDIT 实际点击/结果查看未做真实 DOM/宿主运行验收（由 Node 测试/源码断言覆盖），仍 NOT
  VERIFIED；前几轮界面回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；AUDIT 是 detect-only 审计、
不会自动修复，Fix Problems 仍禁用；点击先关闭 Model Info 再由共享命令 funnel 显示结果；
未做真实 DOM 点击/结果验收；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
