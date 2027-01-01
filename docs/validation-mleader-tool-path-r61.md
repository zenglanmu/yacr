# Round 61 lane `mleader-tool-path`: MLEADER interactive multi-vertex capture + `MLEADEREDIT` vertex edits (2027-01-01)

> 证据边界：本 lane 按约定**未运行** `cargo test/build/check/clippy` 与 `npm`/`tsc`；仅执行 `rustfmt` 与 Python 静态门禁。全部测试均为**源码/契约级**，未编译、未在宿主 UI/AutoCAD/ODA 中运行、无截图/GPU 证据；合入后由主控统一编译与测试。

## 交互设计（可发现且不破坏旧两击）

- `DrawToolKind::MLeader` 的捕获改为 **开放捕获 `PointArity::AtLeast(2)`**（仍是原 kind，不新增工具 kind）：
  - 第 1 点 = arrow（箭头位置）；
  - 其后每次点击/键入点继续追加一个引线点；**最后一个点始终是 landing**，它之前的中间点全部是 bends；
  - 提交注释文字（`cad_set_tool_text`，终端步骤，Enter 提交）即完成并提交整条路径；文字为空/超长/点不足仍按原 `tool.text_*` 拒绝。
  - 普通两击（arrow → landing）产生 `bends = []`，host 映射为 `CommandPayload::MLeader { bends: None, .. }`，与 R60 typed 旧 4 坐标形式逐字同路径：2 顶点、`bends: None`、旧 `mleader.spline_two_vertices` 文案、诊断集合不变。
  - 3/4+ 击产生 `bends = points[1..len-1]`，host 映射为 `bends: Some(...)`，沿用 R60 唯一 `created_with_vertices` 派生（arrow + bends + 派生 dogleg_start）。
  - 流程中可对刚捕获的最后一点做**捕获级撤销**（`DrawTool::undo_last_point` / `SessionState::undo_draw_point`）：移除最后点、arrow 始终保留，重读后的最后点成为新 landing；提交文字后不再接受新点/点撤销（具名拒绝）。
  - `Esc`/取消照旧丢弃整次捕获（含点与文字）；生成后为**一条事务/一步撤销**（undo 不重开捕获）。
- 交互无 `PATHTYPE` 选项：LINE/SPLINE 按解析的 `MLeaderStyle` 路径类型（Standard 默认直线；样式为 SPLINE 时 4 顶点为 degree-3 B-spline，覆盖位 0），与 R60 创建语义一致。
- 预算/退化：捕获层硬上限仍 `MAX_OPEN_CAPTURE_POINTS = 1024`；创建预算 64（arrow+bends+landing）由命令层 `mleader.point_budget` 拒绝零写入；连续重合 `mleader.leader_degenerate`、非有限 `mleader.points_not_finite`/捕获层 `draw point must be finite`、离面 `mleader.plane` 沿用；不截断、不伪造。预算/退化拒绝后捕获保留供修正，`Esc` 清理。

## `MLEADEREDIT` 逐顶点编辑（新选项，不改 `ADD`/`REMOVE` 整条引线语义）

- 语法（`parse_mleaderedit_argument` 扩展；不新增命令表条目/`ARGUMENT_COMMANDS` 计数）：
  - `MLEADEREDIT ADDVERTEX <line> <index> <x> <y>`：在 0-based 顶点 `index` 处插入一个 bend；`index` 合法范围 `1..=len-1`（严格在 arrow 之后、派生 dogleg_start 之前或同位置）；`<x> <y>` 为平面 `z=0` 的带符号十进制。
  - `MLEADEREDIT REMOVEVERTEX <line> <index>`：只删除**内部** bend；删除后两邻点重连（原最后一个 bend 被删时，上一折点直连 dogleg_start）；root landing/text 与 dogleg_start 不动；line 永久保留 ≥2 个结构顶点（arrow、dogleg_start）。
  - `ADD` / `REMOVE` 仍分别是追加/删除一整条**引线**（line index），与顶点选项互不影响。
- 校验（全部零写入、无事务）：
  - `mleaderedit.index`（line 越界，沿用）、`mleaderedit.vertex`（非有限）、`mleaderedit.plane`（离 leader 线的 +Z 平面；typed 坐标 z=0，非 z=0 平面 leader 需平移或改用同平面点）、`mleaderedit.vertex_index`（插入越界/删除索引超出）、`mleaderedit.vertex_endpoint`（删 arrow 或 dogleg_start）、`mleaderedit.vertex_degenerate`（新点与邻点重合，或删除后两邻点重合）、`mleaderedit.vertex_budget`（>1024 顶点）。
  - 顶点数范围 **2..=1024**：1024 是模型/显示边界 `MAX_SPLINE_LEADER_POINTS`；创建输入预算 64 不变（编辑可超过 64 至 1024，不截断）。
- 重建：两动作都经唯一 `MultiLeaderGeometry::new`，显示按该线自身的 `path_type` 重建——`LINE` 折线过全部顶点、`SPLINE` 真 B-spline（控制点=顶点，degree `min(3, n-1)`，4 顶点=三次），与 R60 创建一致；无采样/拟合/截断。
- 前端 `isMLeaderEditArgument` 同步新文法（两个索引纯 ASCII 数字、`ADDVERTEX` 恰 5 token、`REMOVEVERTEX` 恰 3 token）；语义拒绝仍由 host 具名返回。

## 动态提示 / i18n

- 新键（en+zh）：`tool.prompt.mleader.next_or_text`
  - en: "Specify the next leader point, or enter the annotation text and press Enter to finish"
  - zh: "指定下一条引线点，或输入注释文字后按回车完成"
  - 仅在 `awaiting_text` 为真（≥2 点、文字未提交）时显示；`tool.prompt.mleader.{arrow,landing}` 仍是前两点位置提示；旧 `type_text` 键保留在目录中（不再作为 MLEADER 的活动文字步键）。
- `textStepPromptKey` 对 `draw.mleader` 返回新键；`TOOL_READY_PROMPTS['draw.mleader']` 同步新键（避免"只差文字"的错误暗示）；`TOOL_STEP_PROMPTS['draw.mleader']` 仍为 arrow/landing 两项，额外点由上述文字步提示覆盖。
- i18n 计数 11545 → **11546**（两目录各 +1）；44 个前端计数断言文件 11545→11546（共 115 处，见下）；无 `ARGUMENT_COMMANDS`/命令表/`ToolParameter` 计数变化。

## 改动文件

- Rust 交互捕获：`crates/cad-app/src/draw_tool/kind/label.rs`（MLeader `AtLeast(2)`）、`kind/definition.rs`（文档）、`capture.rs`（文字提交后拒绝再点数）、`draw_tool.rs`（MLeader 捕获级 undo + 通用拒绝文案）、`intent.rs`（`DrawIntent::MLeader` 新 `bends: Vec<Point3>`）、`intent_points.rs`（last=landing、中间=bends）、`status.rs`（开放捕获 fallback 文案）。
- Host：`crates/cad-app/src/host/create_intent.rs`（`bends: None` 旧两击 / `Some(bends)` 多点；`path_type: None` 按样式）。
- 诊断措辞：`crates/cad-app/src/app_drawing/mleader/create_mleader.rs` 的 `mleader.vertices` 消息把 "typed bend(s)" 改为 "bend(s)"（交互与 typed 共用；诊断码/顶点数/显示规则不变，R60 测试只断言顶点数与路径形状）。
- 顶点编辑：`crates/cad-app/src/command_payload/basic/two_line_command.rs`（`MLeaderEditAction::{AddVertex,RemoveVertex}` + token）、`crates/cad-app/src/app_drawing/mleader_edit/vertex_edit.rs`（新，插入/删除校验与重建 + 1024 边界单测）、`mleader_edit.rs`（mod/re-export/模块文档）、`mleader_edit/mleader_collect.rs`（分发）。
- 解析器：`crates/cad-ui-core/src/session/commands/mledit_selector.rs`（`ADDVERTEX`/`REMOVEVERTEX` 文法 + 文档）、`crates/cad-ui-core/src/session/mleader_arguments.rs`（拒绝文案列出新形式）、`crates/cad-ui-core/src/session/tests/tests_commands/mleader_arguments/fresh_session.rs`（新解析测试）。
- 前端：`apps/desktop-ui/src/tools/text.ts`（`MLEADER_NEXT_OR_TEXT_PROMPT_KEY` + `textStepPromptKey`）、`cad/tool-ready-prompts.ts`、`cad/tool-prompt-steps.ts`（注释/开放捕获说明）、`commands/argument-mleader-grammar.ts`（新文法）；测试 `apps/desktop-ui/test/mleader-tool.test.ts`（更新契约）、`test/mleader-vertex-edit.test.ts`（新）、`test/argument-selector-rows.test.ts`（MLEADEREDIT 新行）；44 个计数断言文件 11545→11546。
- i18n：`crates/cad-ui-core/i18n/en.json`、`zh-CN.json`（+`tool.prompt.mleader.next_or_text`）。
- 文档：`docs/compatibility.md`（MULTILEADER / MLEADEREDIT 行）、`docs/autocad-2026-command-coverage.md`（MLEADER / MLEADEREDIT 行）、本文件。

## 测试名（新增/更新）

- cad-app 纯工具（`crates/cad-app/src/draw_tool/tests/mleader.rs`）：
  - `the_mleader_kind_metadata_is_explicit`（更新：`AtLeast(2)`、`is_open_ended`）
  - `awaiting_text_starts_only_after_two_points_and_blocks_confirm`
  - `a_submitted_text_completes_the_two_point_capture_with_the_legacy_intent`
  - `a_third_and_fourth_click_add_bends_and_the_last_point_is_the_landing`
  - `undo_drops_the_latest_leader_point_and_keeps_the_arrow`
  - `non_finite_points_and_the_open_capture_cap_are_refused`
  - 旧 empty/overlong、set_text-before-points 两项保留。
- cad-app host 集成（`crates/cad-app/src/host/tests/mleader_tool.rs`，新）：
  - `a_two_point_interactive_capture_keeps_the_legacy_two_vertex_leader`
  - `three_and_four_click_captures_store_bends_and_treat_the_last_point_as_the_landing`
  - `a_spline_style_turns_the_interactive_bends_into_a_real_bspline`
  - `over_budget_and_degenerate_captures_are_refused_without_writing_and_cancel_clears_the_points`
  - `mleaderedit_addvertex_and_removevertex_edit_one_line_and_keep_the_dogleg_connection`
  - `mleaderedit_vertex_edits_refuse_endpoints_bad_indices_plane_budget_and_degeneracy`
- cad-app 顶点预算单测（`vertex_edit.rs` 内联 `#[cfg(test)]`）：
  - `vertex_edits_keep_the_line_between_two_and_1024_vertices`
- cad-ui-core（`fresh_session.rs`）：`mleaderedit_argument_adds_and_removes_single_vertices`
- 前端：`apps/desktop-ui/test/mleader-vertex-edit.test.ts`（3 项：提示解析/双语/文法）；`argument-selector-rows.test.ts` 新增 ADDVERTEX/REMOVEVERTEX 行；`mleader-tool.test.ts` 更新（新文字步键、owner 列表加 `text.ts`）；`text-tool-affordance.test.ts` 的 MLEADER awaiting_text 断言改为新键。

## 实际执行（本 lane）

| 命令 | 结果 |
|---|---|
| `rustfmt --edition 2021 --config skip_children=true <改动的 .rs>` | 通过（解析通过；未编译） |
| `python3 scripts/check-file-size.py` | 通过（9385 文件，上限 1000） |
| `python3 scripts/check-i18n.py` | 通过（11546 keys，两目录一致，Rust+React 静态键可解析） |
| `python3 scripts/check-file-naming.py` | 通过 |
| `python3 scripts/check-command-docs.py` | 通过（0 mismatches） |
| `cargo test/check/clippy` | **NOT RUN**（lane 约定禁止） |
| `npm test` / `npm run build` / `tsc` | **NOT RUN**（lane 约定禁止） |

## 44 个前端 i18n 计数断言文件（11545→11546，共 115 处）

`bim-r13-ui-registry.test.ts`、`bim-r14-registry.test.ts`、`bim-r15-registry.test.ts`、`bim-r16-registry.test.ts`、`bim-r17-registry.test.ts`、`bim-r18-registry.test.ts`、`bim-r19-registry.test.ts`、`bim-r20-registry.test.ts`、`bim-r21-registry.test.ts`、`bim-r22-registry.test.ts`、`bim-r23-registry.test.ts`、`bim-r25-registry.test.ts`、`bim-r26-registry.test.ts`、`bim-r27-registry.test.ts`、`bim-r28-registry.test.ts`、`bim-r31-registry.test.ts`、`bim-r36-registry.test.ts`、`bim-r45-registry.test.ts`、`bim-r47-curtain-panel-registry.test.ts`、`bim-r48-curtain-grid-positions.test.ts`、`bim-r49-curtain-grid-name.test.ts`、`bim-r50-curtain-grid-material.test.ts`、`bim-r51-curtain-by-face-registry.test.ts`、`bim-r52-registry.test.ts`、`detail-ellipse-panel.test.ts`、`detail-scale.test.ts`、`drawing-fields-title-audit.test.ts`、`mechanical-balloon-size.test.ts`、`mechanical-balloon-stack-ui.test.ts`、`mechanical-balloon-stack.test.ts`、`mechanical-drawing-annotate-buttons.test.ts`、`mechanical-drawing-views-buttons.test.ts`、`mechanical-hole-bspt-thread.test.ts`、`mechanical-hole-npt-thread.test.ts`、`mechanical-hole-thread-groups.test.ts`、`mechanical-interference-ignore-hidden.test.ts`、`mechanical-note-border-style.test.ts`、`mechanical-note-justify.test.ts`、`mechanical-note-padding.test.ts`、`mechanical-section-pattern.test.ts`、`mechanical-symbol-tool.test.ts`、`pending-copy.test.ts`、`revision-table-export.test.ts`、`table-list-exports.test.ts`。

## 边界 / 合并注意

- **NOT RUN**：全部 cargo/npm 测试；真实桌面 UI 指针/键盘交互、真实 GPU/截图、AutoCAD/ODA 对照与 DWG 真兼容性。合并后必须补跑 `cargo test -p cad-app`（含 `host::tests::mleader_tool`、`draw_tool::tests::mleader`、`app_drawing::mleader_edit::vertex_edit::tests`）、`cargo test -p cad-ui-core mleader`、`npm test`（`mleader-tool.test.ts`、`mleader-vertex-edit.test.ts`、`argument-selector-rows.test.ts`、`argument-shared.test.ts` 及全部计数断言）。
- **合并冲突热点**：i18n 两目录 + 44 个 `apps/desktop-ui/test/*.test.ts` 的 `11546`；`tool-ready-prompts.ts` / `tool-prompt-steps.ts` / `tools/text.ts` 的 MLEADER 提示；`docs/compatibility.md` 的 MULTILEADER/MLEADEREDIT 超长行；`argument-mleader-grammar.ts` 与 `argument-selector-rows.test.ts` 的 MLEADEREDIT 行。其它 lane 若也加 i18n 键，须各自累加计数（不要把 11546 当全局固定值）。
- `DrawIntent::MLeader` 新增 `bends: Vec<Point3>`：所有构造/解构点（`intent_points.rs`、`host/create_intent.rs`、`draw_tool/tests/mleader.rs`）已在本树同步；其它 lane 若新增 MLeader intent 构造需补 `bends`。
- `MLeaderEditAction` 新增两个变体：任何按变体穷举的 match（目前仅 `mleader_collect.rs::edit_leader_lines`）已同步；测试构造点不受影响。
- 交互工具仍**无** `Options`/`PATHTYPE`/内容类型/顶点数参数（`ToolParameter` 不变）；引线路径类型由当前解析样式决定；`QLEADER`/`LEADER` 的 `MAXPOINTS`/旧创建选项不变。
- 未改 `.ymodel` minor、`ARGUMENT_COMMANDS`/命令表/refusal 计数、`ToolParameter` 计数、`DrawToolKind` 数量；未改 viewdetail/slice/history/fields/attext/hatch gap/fillet 等其它 lane 文件。
- 顶点编辑上限 1024 是模型/显示边界，与创建预算 64 不同；`ADDVERTEX` 不能插到 dogleg_start 之后（不能造出第二个 landing），`REMOVEVERTEX` 不能删 arrow/dogleg_start（改它们应使用 `MLEADERALIGN` 或重建）。
- 捕获时连续重合/超 64 点不在捕获层报错，而是在提交（`SetToolText` 触发的创建命令）按 R60 既有 `mleader.leader_degenerate`/`mleader.point_budget` 拒绝并保留捕获供修正；仅非有限点与 1024 捕获硬上限在捕获层立即拒绝。
