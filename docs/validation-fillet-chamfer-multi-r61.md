# Round 61 validation — multi-edge `FILLETEDGE` / `CHAMFEREDGE`

工作树：`/home/zenglanmu/sources/rust/yacr-worktrees/r61-fillet-chamfer-multi`
（分支 `r61/fillet-chamfer-multi`，基于 `main fa0df1913`）。

本轮把 `FILLETEDGE` / `CHAMFEREDGE` 从“一次命令一条边”扩展为**一次命令一条或多条边**，
单次拾取的旧行为（payload / 诊断 / 撤销标签 / 几何）逐字保留。

## 交互与语义（实现）

- 命令启动门与旧版相同：恰好一个可直接寻址的精确闭合 `AcDb3dSolid`（面引用折叠到 body；
  实例/块引用、非模型空间、非精确 payload、sheet/wire/未知 body、非实体均按既有
  `filletedge.*` / `chamferedge.*` 拒绝，发生在任何内核调用之前）。
- 捕获：`DrawToolKind::FilletEdge` / `ChamferEdge` 的 arity 由 `Exact(1)` 改为 `AtLeast(1)`，
  且**每一步都是实体拾取**（新增 `DrawToolKind::repeats_entity_picks` 与捕获计划的
  Pick/开放分支）。每次点击走既有像素拾取漏斗，存 `PickHit.point` 作为边种子，并校验命中体
  就是所选 body；捕获在第一次拾取后仍接受更多边拾取，`Enter`（`Confirm`）完成。
- 上限：一次命令最多 **32** 条边（`crates/cad-app/src/app_chamfer_edge.rs` 的
  `MAX_SOLID_EDGE_PICKS`）。捕获层第 33 次拾取按
  `draw kind '<filletedge|chamferedge>' has reached its maximum of 32 edge picks` 拒绝；
  直接构造 payload 超过 32 个种子按 `filletedge.edge_budget` / `chamferedge.edge_budget`
  拒绝。空种子列表按 `*.requires_payload` 拒绝；非有限种子按 `*.pick_missed` 拒绝。
- 重复边：**同一 seed 坐标**（距离 ≤ 1e-12）重复按 `filletedge.duplicate_seed` /
  `chamferedge.duplicate_seed` 拒绝，零写入。同一条原有边用不同 seed 再拾取不去重：第一次
  操作后原边消失，第二次通常由内核答 `solid.edge_not_found`，整命令零写入；文档写清该语义。
- 内核：种子按**拾取顺序**依次应用到**演化中的 B-rep**（每次调用的输入是上次的输出），
  每次仍是 `SolidEdgeSelector::NearestToPoint(seed)` + 单一半径 / 同一对
  `chamferDistanceA/B`（无逐边参数）。全部种子先在局部 `BrepData` 上模拟，任一条边返回
  `Unsupported`/`Failed` 或 `execute_solid` 出错即原样返回，**整条命令零写入**（无部分应用）。
- 提交：全部成功后只做**一次**原地替换（同一实体 id、type key、layer、space、显示属性与
  draw order），一条事务、一次 revision、一步 undo；一步 redo 恢复同一多边结果。
  单边撤销标签保持 `"fillet edge"` / `"chamfer edge"`，多边为 `"fillet edges"` / `"chamfer edges"`。
- 诊断：每条边一个 `filletedge.applied` / `chamferedge.applied`，按拾取顺序；单边文案与旧版
  逐字一致（`... rounded the edge nearest the seed (x, y, z) with radius R` /
  `... chamfered the edge nearest the seed (x, y, z) with set-back A=..., B=...`）。
- 取消（Esc）丢弃捕获、不写库；`undo_draw_point`（U/Undo 选项）对边捕获删除最后一个种子
  （包括最后一个，回到“至少一条边”状态，Enter 拒绝），无文档写。
- 旧 payload 形状 `CommandPayload::SolidEdgeSeed { body, seed }` 仍被命令接受，走与单边旧版
  完全相同的校验/诊断/事务路径；多点捕获（≥2）由 host 生成新增的
  `CommandPayload::SolidEdgeSeeds { body, seeds }`。单个拾取仍生成旧 payload。
- 捕获/线 protocol：`DrawIntent::ChamferEdge` / `FilletEdge` 的字段由 `seed: Point3` 改为
  `seeds: Vec<Point3>`（拾取顺序；单拾取为长度 1 的列表），host 的
  `DrawIntent → CommandPayload` 映射在长度 1 时仍产出旧 `SolidEdgeSeed`。
- `cad_status`：未新增字段；`tool.points` 对这些工具就是已拾取边数（每次拾取同时压一个点），
  `tool.openEnded` 由 arity 变为 `true`。机械属性面板因此显示既有的
  `tool.open_ended`（“可继续添加点，按回车结束”）而不是“N 个点”；`tool.points` 仍是真实
  计数，若后续需要专门的边计数可由主控决定是否加 additive 字段。

## 改动文件

内核调用与命令：

- `crates/cad-app/src/app_fillet_edge.rs`（多 seed 循环、预算/重复/空列表、模拟后一次提交）
- `crates/cad-app/src/app_chamfer_edge/chamfer_solid_edge.rs`（同上，chamfer）
- `crates/cad-app/src/app_chamfer_edge.rs`（`MAX_SOLID_EDGE_PICKS`、
  `DUPLICATE_EDGE_SEED_TOLERANCE`、文档）
- `crates/cad-app/src/command_payload/command_payload_types.rs`
  （新增 `CommandPayload::SolidEdgeSeeds`）
- `crates/cad-app/src/host/draw_intent_edit.rs`（`DrawIntent → payload`，
  1 个 seed 保持旧 `SolidEdgeSeed`）

捕获状态机：

- `crates/cad-app/src/draw_tool/kind/label.rs`（arity `AtLeast(1)`、`repeats_entity_picks`）
- `crates/cad-app/src/draw_tool/kind/definition.rs`（`DrawToolKind` 文档）
- `crates/cad-app/src/draw_tool/capture.rs`（Pick/开放捕获计划、32 边上限）
- `crates/cad-app/src/draw_tool/draw_tool.rs`（每步 undo 删除最后一个边种子）
- `crates/cad-app/src/draw_tool/intent.rs`、`intent_points.rs`（`seeds: Vec<Point3>`）
- `crates/cad-app/src/draw_tool/status.rs`（状态行显示已拾取边数并提示可继续拾取）

文档与前端文案（**未新增 i18n key**，i18n 计数保持 11545；只改 6 个既有 key 的值）：

- `crates/cad-ui-core/i18n/en.json`、`zh-CN.json`
  （`tool.prompt.{chamferedge,filletedge}.{pick_edge,ready}`、
  `draw.kind.{chamferedge,filletedge}.hint`）
- `apps/desktop-ui/src/cad/tool-prompt-steps.ts`、`tool-ready-prompts.ts`、
  `apps/desktop-ui/src/ribbon/ribbon-modify.ts`（仅注释；位置步骤仍 1 条，多于 1 次拾取时
  走 ready 文案，ready 文案已说明“继续拾取或回车”）
- `docs/autocad-2026-command-coverage.md`（4 行：两条目录行 + §2 行）
- `docs/compatibility.md`（`CHAMFEREDGE` / `FILLETEDGE` 两行）

测试：

- 新增 `crates/cad-app/src/draw_tool/tests/solid_edge.rs`（纯状态机：多点顺序、开放捕获、
  单拾取单元素 intent、第 33 次拒绝、逐点 undo、空捕获拒绝）
- 新增 `crates/cad-app/src/tests/drawing/solid_edge_multi.rs`（fake modeler 两条边顺序调用、
  演化 body 面数、1 事务/1 撤销/redo 对称、第二条边 Unsupported/Failed 零写入、空列表/预算/
  重复 seed/NaN、无 modeler/LINE/sheet、内核忙；chamfer 与 fillet 循环覆盖）
- 新增 `crates/cad-host/src/tests/fillet_edge/multi_pick.rs`（第二次拾取入队、中途点其它 body
  被拒绝且不丢已有种子、intent 保留顺序列表）
- 新增 `apps/desktop-ui/test/fillet-chamfer-multi-edge.test.ts`（pick/ready 步骤解析、
  两个 ready 文案继续拾取、hint 多边契约与 32 上限、旧“每次一条边”文案已消失）
- 更新既有测试以匹配新语义（非回归放松）：
  - `crates/cad-app/src/draw_tool/tests.rs`（`ChamferEdge.arity()` 由 `Exact(1)` 断言改为
    `AtLeast(1)`，并加 `FilletEdge` 的同类断言）
  - `crates/cad-host/src/tests/chamfer_edge/a_click_on_another_body_is_refused_and_the_captu.rs`
    （原 `a_second_click_names_the_ready_state_without_running_another_pick` 改名为
    `a_second_click_is_another_edge_pick_and_an_empty_click_consumes_nothing`：第二次点击
    现在是下一边拾取；空点仍 `pick_missed` 且不消费）
  - `crates/cad-host/src/tests/fillet_edge/one_pick.rs`（`seed` 字段 → `seeds` 单元素）
- 新增真实内核契约（`cad-cli-tools/tests/solid_command.rs` 已登记，**本轮未运行**）：
  - `solid_command_chamfer_edge_cuts_two_real_box_edges_in_one_transaction.rs`：
    2×3×4 长方体两条相对全长边的倒角（两个 seed 间隔足够远，第二条仍选自己的原边）；
    断言一次 revision、一步 undo、恰好 2 个 `chamferedge.applied`、面数 +2、体积
    `24 − 2·(0.5³)·2 = 23.5`（相对 1e-5）、一步 undo 恢复原 B-rep；另有第二条边取顶面中心
    (`solid.edge_not_found`) 时整命令零写入。
  - `solid_command_fillet_edge_rounds_two_real_box_edges_in_one_transaction.rs`：
    单位立方体两条相对全长边 r=0.1 圆角；断言一次 revision、一步 undo、2 个
    `filletedge.applied`、8 面、2 个圆柱面（半径 0.1）、体积
    `1 − 2·(1−π/4)·0.1²`（相对 1e-5）、undo 恢复；另有第二条边取顶面中心失败零写入。
  - `crates/cad-cli-tools/tests/solid_command/solid_command_wait_boolean_done.rs` 新增
    `chamfer_edge_seeds` / `fillet_edge_seeds` helper。

## 实际运行的检查（仅本赛道允许项）

- `rustfmt --edition 2021 --config skip_children=true` 对所有改动/新增 `.rs`：**PASS**（退出 0）。
- `python3 scripts/check-file-size.py`：**PASS**（9385 个代码文件，≤1000 行）。
- `python3 scripts/check-file-naming.py`：**PASS**。
- `python3 scripts/check-i18n.py`：**PASS**（11545 keys，2 catalogs，无硬编码 CJK）。
- `python3 scripts/check-command-docs.py`：**PASS**（0 mismatches；命令表/ARGUMENT_SELECTORS 未改）。
- `python3 scripts/check-architecture.py`：**PASS**（42 packages，acyclic）。
- 人工静态核对：`DrawToolKind::ALL` 仍 81、`ToolParameter` 未改、无新命令/refusal 表的计数变化；
  `git diff --stat` 范围仅本赛道文件。

## NOT RUN（本赛道禁止 cargo/npm，需主控运行）

- `cargo test -p cad-app solid_edge`、`cargo test -p cad-app fillet_edge`、
  `cargo test -p cad-app chamfer_edge`、`cargo test -p cad-app draw_tool`：**NOT RUN**
- `cargo test -p cad-host fillet_edge`、`cargo test -p cad-host chamfer_edge`：**NOT RUN**
- `cargo test -p cad-cli-tools --test solid_command`（含两个新增真实 `solidcore` 测试）：**NOT RUN**
- `(cd apps/desktop-ui && npm test)` / `tsc --noEmit` / `vite build`：**NOT RUN**
- 任何 `cargo check/clippy/build`、全量门禁：**NOT RUN**

因此本轮结论仅为：实现 + 契约测试已写入、静态门禁通过；**Rust 编译、真实内核两条边几何、
前端测试结果均未验证**，由主控合并后执行。

## 边界与风险（诚实记录）

1. 真实内核多边测试的种子/面数/体积来自几何推理，未在本轮由 `cargo test` 验证；若 pinned
   `solidcore` 对第二条边（尤其已有一条圆角/NURBS 面的 body 再圆角）的选择或体积与预期不同，
   以实测为准调整断言，但“单事务/任一边失败零写入”的契约由 fake-modeler 测试独立钉住。
2. 第二条边失败测试假设演化体上顶面中心距最近的可选边 > 内核容差
   `max(1e-9, 1e-3 × bbox 对角线)`；若内核容差/选择规则变化需复核。
3. 同一条原边的两个不同 seed 不去重是明确声明的语义（由内核在演化体上决定第二次最近边）；
   只有同一坐标重复被按名拒绝。
4. 旧单边测试的**几何/诊断/undo 行为**未改；但为多边语义更新了 3 处旧测试断言/字段
   （见上），其中 cad-host 的第二次点击语义测试已重命名。
5. 前端未运行 `tsc`/测试；`toolStepPromptKey` 的既有实现（points < steps.length）足以让
   多边一直走 ready 文案，改的只是文案；新增测试文件按 Node 原生 test 写法。
6. 无 GPU/像素/性能证据；非 Linux 载体 **NOT VERIFIED**。

## 主控合并注意点

- **计数**：无新增 `DrawToolKind` / `ToolParameter` / `ARGUMENT_COMMANDS` / ARGUMENT_SELECTORS /
  refusal 表项 / i18n key；`DrawToolKind::ALL` 仍 81，i18n 仍 11545。
- **新增 payload 变体**：`CommandPayload::SolidEdgeSeeds { body, seeds }`；所有对
  `CommandPayload` 的匹配已核对为带 `_` 通配（新增变体不需要新 match 臂），但合并后仍需编译确认。
- **`DrawIntent` 字段变化**：`ChamferEdge`/`FilletEdge` 的 `seed` → `seeds: Vec<Point3>`，
  其它 lane 若引用这两个 intent 需同步。
- **共享文件可能冲突**：`crates/cad-ui-core/i18n/en.json` / `zh-CN.json`（其它 lane 也可能加 key，
  本 lane 只改值、不改 key 数）；`docs/compatibility.md` 与
  `docs/autocad-2026-command-coverage.md`（多 lane 同时改行，按 key 合并本 lane 的 2/4 行）；
  `crates/cad-app/src/tests/drawing/mod.rs`、`crates/cad-cli-tools/tests/solid_command.rs`
  （各加了一行 `mod` + 少量 `pub(crate) use`）；`crates/cad-app/src/app_chamfer_edge.rs`
  （其它 lane 若改 presspull/hole 目标解析只影响同文件不同段）；`crates/cad-app/src/draw_tool/`
  多个文件与其它捕获类 lane 可能重叠。
- **既有测试更新**：`draw_tool/tests.rs` 的 arity 断言、cad-host `chamfer_edge` 第二次点击测试
  重命名、cad-host `fillet_edge/one_pick.rs` 的 `seeds` 字段，以及 cad-app/cad-host 的
  `use super::chamfer_edge::*` 导出列表（新增 `a_second_click_is_another_edge_pick_and_an_empty_click_consumes_nothing`）。
- **真实内核测试未跑**：合并后请优先运行 `cargo test -p cad-cli-tools --test solid_command`
  与 cad-app/cad-host 相关测试；若真实内核两条边契约失败，先核对种子是否仍命中预期边。
- **前端机械面板行为变化**：`openEnded=true` 使状态栏/属性面板在边工具激活时显示
  `tool.open_ended` 文案而不是点数；如需显示已拾取边数，可读 `tool.points`（现有字段，无需新
  protocol 字段）。
