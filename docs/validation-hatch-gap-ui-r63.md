# Round 63 — HPGAPTOL 间隙公差用户可见控件（lane `hatch-gap-ui`）：验证记录

本文件记录 lane `hatch-gap-ui`（分支 `r63/hatch-gap-ui`，基于 main `ed4ba29e4`）的实现范围、
UI 位置与派发路径、改动文件、i18n 增量、测试名单、已运行/未运行的门禁与主控合并注意点。
**不主张**真机、GPU、像素、性能或其它载体运行时结论。

## 1. 实现内容

### 1.1 三个用户可见入口（同一字段、同一权威读/写）

- **HATCH 创建 — Hatch Options 面板**：`apps/desktop-ui/src/components/ToolOptionsPanel.tsx`
  在 HATCH 家族工具（`draw.hatch` / `draw.hatchpick` / `draw.hatchpoint`，沿用
  `hatchOptionsActive`）激活时，在既有填充参数行之后渲染
  `<HatchGapToleranceField showLabel />`（标签复用 `ribbon.hatch.create.gap_tolerance`）。
- **HATCH 创建 — Hatch Creation 上下文 Ribbon**：`options > HATCHCREATIONGAP` 行由
  pending 行改为 live chrome-local action（`HATCH_GAP_TOLERANCE_ACTION = 'hatchGapTolerance'`，
  不新增 router 命令、不新增 HATCH 工具参数）；`runItem` 在 palette 分支旁新分支调用
  `openHatchGapTolerance()`，`Ribbon.tsx` 挂载 `<HatchGapToleranceHost />` 渲染
  `components/HatchGapToleranceDialog.tsx`（单字段 modal；`autoFocus`、Tab 圈闭、
  Escape/backdrop/Close、焦点归还；字段 Enter/Apply 入队后关闭）。
- **HATCHEDIT 对话框**：`components/HatchEditDialog.tsx` 的 More Options 组内原本禁用的
  `gapTolerance` 占位行替换为 `<HatchGapToleranceField disabled={busy || !hasDocument} />`；
  字段 Enter 只提交自身（不触发表单 OK），Esc 先取消草稿（窗口捕获 Escape 看到
  `[data-hatch-gap-input]` 时让字段处理）；`HATCH_EDIT_PENDING` 移除 `gapTolerance`
  （`cad/fill-pattern.ts`），不再声称该行不可写。上下文 Hatch Editor Ribbon 的
  `HATCHEDITGAP` 行（`ribbon/contextual-hatch.ts`）同样改为同一 action → 打开同一对话框。

### 1.2 读写通道（无新 wire 命令、无 Rust 改动）

- **读**：`cad_status.systemVariables[]` 中 name 大小写不敏感匹配 `HPGAPTOL` 的行
  （`cad/hatch-gap-tolerance.ts` 的 `hatchGapToleranceRow/Value/Available`）；值就是宿主
  SETVAR 闭集 64 的投影（`sysvar-control.ts` 已有 HPGAPTOL 元数据），不本地镜像、不补默认值。
  行缺失 / `absent` 非 null / value 为空 → 控件禁用并显示 `hatch_gap.unavailable`。
- **写**：`SETVAR HPGAPTOL <value>`，经 `shell.submitCommand(line)`（既有命令漏斗、既有
  `cad_command` 通道）；`shell.canCommand('SETVAR HPGAPTOL 0')` 与 `hasDocument`
  （`documentLabel && !loading`）共同作为禁用门（只读 Web 查看器等不 admission 的载体禁用）。
  `SETVAR` 是文档作用域命令，无文档时不可用。
- **本地校验**：只接受无符号纯十进制 `digits[.digits]` 且 `Number.isFinite`（与
  `SessionState::parse_hpgap_tol` 同形；不截断/不夹取/不自动补 0）；非法文本显示
  `hatch_gap.error.invalid` 且不派发。宿主仍是最终权威：宿主拒绝走既有错误横幅/命令历史；
  `submitCommand` 抛错时显示 `hatch_gap.error.failed`。
- **状态同步**：提交后清掉草稿，显示回到宿主回读的 `systemVariables` 行（状态轮询/回执）；
  没有本地乐观写。`systemVariables` 的 HPGAPTOL 行随 SETVAR 的宿主回读刷新（与 SYSVDLG
  同一刷新链路）。
- **语义提示**：hint 写明单位为图形单位、`0` 关闭桥接、作用于新建填充与 HATCHEDIT
  边界重建；不改变 `HPGAPTOL=0` 的旧行为。

### 1.3 无障碍/键盘

`role="group"` + `aria-label`（标签）、`aria-describedby` 指 hint、`aria-invalid`（本地
错误）、`role="alert"`（错误文本）、`aria-label` 的 apply 按钮（`hatch_gap.apply`）；
Enter 提交字段（`preventDefault` + `stopPropagation`），Escape 取消草稿（无草稿时不拦截，
让所有者/全局处理）；`inputMode="decimal"`、`autoComplete="off"`、`spellCheck=false`；
IME composing（含 keyCode 229）期间不提交/不取消。

## 2. 改动文件

新增：
- `apps/desktop-ui/src/cad/hatch-gap-tolerance.ts`（纯模型：行读取、语法/命令、常量）
- `apps/desktop-ui/src/components/HatchGapToleranceField.tsx`（共享字段）
- `apps/desktop-ui/src/components/HatchGapToleranceDialog.tsx`（chrome-local 对话框 + host）
- `apps/desktop-ui/src/components/hatch-gap-tolerance.css`
- `apps/desktop-ui/test/hatch-gap-ui.test.ts`
- 本文件

修改：
- `apps/desktop-ui/src/components/HatchEditDialog.tsx`、`ToolOptionsPanel.tsx`、`Ribbon.tsx`、`item-unavailable.tsx`
- `apps/desktop-ui/src/ribbon/creation-tab.ts`、`contextual-hatch-create.ts`、`contextual-hatch.ts`
- `apps/desktop-ui/src/cad/fill-pattern.ts`（pending 表移除 `gapTolerance`）
- `crates/cad-ui-core/i18n/en.json`、`zh-CN.json`（+5 键）
- 测试：`contextual-hatch-create.test.ts`、`contextual-hatch.test.ts`、`bare-selector.ts`（gap 行不再是 pending）
- 44 个 i18n 计数断言文件（见 §4）
- `docs/compatibility.md`（HATCH/HPGAPTOL/HATCHEDIT 的 UI 边界）、`docs/autocad-2026-command-coverage.md`（HATCH/HATCHEDIT 行 UI 说明）

未改：任何 Rust 源码、`.ymodel` minor、命令表/ARGUMENT/refusal 计数、其它 lane 文件。

## 3. 测试

新增 `apps/desktop-ui/test/hatch-gap-ui.test.ts`（7 个测试，纯模型 + 源码契约，无 DOM 挂载）：
1. `HPGAPTOL current value comes from the modelled systemVariables row, never a default`
2. `the local grammar mirrors HPGAPTOL: unsigned plain decimal, finite, no clamp`
3. `the gap row is no longer a Hatch Edit pending row and every creation row keeps one token`
4. `the gap copy is bilingual, parameterised and free of development wording`
5. `the field reads the host projection and writes only SETVAR HPGAPTOL on the one funnel`
6. `both HATCH surfaces render the same live field and the Edit dialog lets Escape cancel its draft`
7. `the Gap Tolerance dialog is chrome-local, mounted once, and focuses the field`

并更新既有断言：`contextual-hatch-create.test.ts`（HATCHCREATIONGAP 由 pending 改为 live action）、
`contextual-hatch.test.ts`（HATCHEDITGAP live action）、`bare-selector.ts`（pending id 列表去
`gapTolerance`）。

## 4. i18n 增量

`en.json` / `zh-CN.json` 各 +5 键（11554 → **11559**）：
- `hatch_gap.apply`（应用间隙公差）
- `hatch_gap.error.failed`（带 `{reason}`）
- `hatch_gap.error.invalid`
- `hatch_gap.hint`（单位/0 关闭/适用范围/Enter）
- `hatch_gap.unavailable`

标签复用既有 `ribbon.hatch.create.gap_tolerance`；`ribbon.hatch.pending.gap_tolerance` 保留
在目录中但不再被引用（未删键，避免无谓计数变化）。44 个计数断言文件已统一为 11559：
`apps/desktop-ui/test/bim-r14-registry.test.ts`, `apps/desktop-ui/test/bim-r27-registry.test.ts`, `apps/desktop-ui/test/table-list-exports.test.ts`, `apps/desktop-ui/test/detail-ellipse-panel.test.ts`, `apps/desktop-ui/test/pending-copy.test.ts`, `apps/desktop-ui/test/detail-scale.test.ts`, `apps/desktop-ui/test/bim-r49-curtain-grid-name.test.ts`, `apps/desktop-ui/test/mechanical-hole-npt-thread.test.ts`, `apps/desktop-ui/test/mechanical-hole-bspt-thread.test.ts`, `apps/desktop-ui/test/bim-r16-registry.test.ts`, `apps/desktop-ui/test/bim-r52-registry.test.ts`, `apps/desktop-ui/test/bim-r50-curtain-grid-material.test.ts`, `apps/desktop-ui/test/revision-table-export.test.ts`, `apps/desktop-ui/test/bim-r22-registry.test.ts`, `apps/desktop-ui/test/bim-r21-registry.test.ts`, `apps/desktop-ui/test/bim-r15-registry.test.ts`, `apps/desktop-ui/test/bim-r23-registry.test.ts`, `apps/desktop-ui/test/bim-r47-curtain-panel-registry.test.ts`, `apps/desktop-ui/test/bim-r13-ui-registry.test.ts`, `apps/desktop-ui/test/mechanical-balloon-stack.test.ts`, `apps/desktop-ui/test/drawing-fields-title-audit.test.ts`, `apps/desktop-ui/test/bim-r28-registry.test.ts`, `apps/desktop-ui/test/bim-r19-registry.test.ts`, `apps/desktop-ui/test/bim-r31-registry.test.ts`, `apps/desktop-ui/test/bim-r45-registry.test.ts`, `apps/desktop-ui/test/mechanical-drawing-annotate-buttons.test.ts`, `apps/desktop-ui/test/bim-r36-registry.test.ts`, `apps/desktop-ui/test/mechanical-note-justify.test.ts`, `apps/desktop-ui/test/mechanical-section-pattern.test.ts`, `apps/desktop-ui/test/bim-r48-curtain-grid-positions.test.ts`, `apps/desktop-ui/test/mechanical-drawing-views-buttons.test.ts`, `apps/desktop-ui/test/bim-r26-registry.test.ts`, `apps/desktop-ui/test/bim-r20-registry.test.ts`, `apps/desktop-ui/test/bim-r18-registry.test.ts`, `apps/desktop-ui/test/mechanical-balloon-stack-ui.test.ts`, `apps/desktop-ui/test/mechanical-symbol-tool.test.ts`, `apps/desktop-ui/test/mechanical-balloon-size.test.ts`, `apps/desktop-ui/test/mechanical-note-border-style.test.ts`, `apps/desktop-ui/test/bim-r51-curtain-by-face-registry.test.ts`, `apps/desktop-ui/test/mechanical-interference-ignore-hidden.test.ts`, `apps/desktop-ui/test/mechanical-hole-thread-groups.test.ts`, `apps/desktop-ui/test/mechanical-note-padding.test.ts`, `apps/desktop-ui/test/bim-r25-registry.test.ts`, `apps/desktop-ui/test/bim-r17-registry.test.ts`。

## 5. 已运行 / 未运行

已运行（python3 静态门禁，仅本工作树）：
- `python3 scripts/check-architecture.py` → `Architecture OK: 42 packages, acyclic and core boundaries intact`
- `python3 scripts/check-i18n.py` → `i18n OK: 11559 keys, 2 catalogs, keys/placeholders consistent, Rust + React static key references resolve, no hardcoded CJK ...`
- `python3 scripts/check-file-size.py` → `file-size OK: 9452 code file(s), limit 1000 lines`
- `python3 scripts/check-file-naming.py` → `file-naming OK`

未运行（NOT RUN，本 lane 禁跑或未要求）：
- `npm test` / `tsc --noEmit` / `npm run build` / 任意 node 测试（lanes 禁止）；
  因此前端测试**执行结果未知**，契约测试只经 python 静态检查与人工逐行复核。
- `cargo test` / `cargo check` / `cargo clippy` / `cargo fmt`（无 Rust 改动）。
- 真机、GPU、像素、截图证据，以及 Windows/macOS/Android/Web 运行时验证。
- 场景化 DOM 挂载/交互验证（新测试与仓库前端测试集均为纯模型 + 源码扫描）。

## 6. 主控合并注意点

1. **i18n 计数**：本 lane 加到 **11559**（+5）。44 个计数断言文件按 11554→11559 统一改；
   若其它 lane 也加键，合并后需按最终总数再统一（合并时以两 catalog 实际 key 数为准）。
2. **热点文件**：`HatchEditDialog.tsx`、`ToolOptionsPanel.tsx`、`item-unavailable.tsx`、
   `Ribbon.tsx`、`ribbon/contextual-hatch-create.ts`、`ribbon/contextual-hatch.ts`、
   `ribbon/creation-tab.ts`、`cad/fill-pattern.ts`、`docs/compatibility.md`（HATCH/HPGAPTOL/
   HATCHEDIT 行）、`docs/autocad-2026-command-coverage.md`（HATCH/HATCHEDIT 行）。
3. **`HATCH_EDIT_PENDING` 列表变短**：`gapTolerance` 已从 pending 表删除；`bare-selector.ts` 的
   id 列表断言已同步；若其它 lane 也改该表，请以合并后列表为准。
4. **Ribbon action 词表**：新增 chrome-local token `hatchGapTolerance`，只在 `runItem` 处理，
   **不在** `HOST_NAMES`/`COMMAND_CATALOG`/`SHELL_ACTIONS`；不要在 router 词表里加它。
   `bim-ribbon-audit.test.ts` 只审计 BIM tabs，不受影响；若有新增全 tab action 白名单测试，
   需加 `hatchGapTolerance`。
5. **无 Rust/无新 IPC/无 `.ymodel` minor**：宿主 64 项闭集与 `systemVariables` 投影不变；
   若并行 lane 改了 `cad_status.systemVariables` 形状，本控件的行读取应继续按
   `CadSystemVariableStatus` 类型工作。
6. **HatchEdit 对话框 Escape**：新增对 `[data-hatch-gap-input]` 的捕获跳过；若并行 lane
   改对话框 Escape，请保留该分支与字段自身 `stopPropagation`。
7. **测试未执行**：前端测试本轮 NOT RUN（lane 禁止 node/npm）；合并后请至少运行
   `cd apps/desktop-ui && npm test`（或 `node --test test/hatch-gap-ui.test.ts test/contextual-hatch-create.test.ts test/contextual-hatch.test.ts test/hatch-edit-dialog.test.ts test/hatch-edit-audit.test.ts`）
   与 `tsc --noEmit` 复核类型/断言。
