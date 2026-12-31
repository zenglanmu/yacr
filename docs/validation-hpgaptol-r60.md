# Round 60 — `HPGAPTOL` 间隙容差与 HATCH 边界缺口桥接：验证记录

本文件记录 lane `hpgaptol`（分支 `r60/hpgaptol`，基于 main `2ac9a40e1`）的实现范围、
桥接规则、改动文件、测试名单、已运行/未运行的门禁与主控合并注意点。**不主张**真机、
GPU、像素或性能结论。

## 1. 实现内容

### 1.1 `HPGAPTOL` 系统变量（闭集 63→64）

- 闭集：`crates/cad-app/src/modelled_system.rs` 的 `MODELLED_SYSTEM_VARIABLES`
  由 63 项扩为 **64** 项，`HPGAPTOL` 追加在 `DIMASSOC` 之后（报告顺序稳定）；
  `SETVAR`、`SYSVDLG`（报告/单读/单写/多赋值 apply/RESTORE）、`SYSVARMONITOR`
  全部经这一列表，不新增第二份名单。
- 语法与渲染：只接受**无符号纯十进制** `digits[.digits]`（`0`、`0.5`、`10`、`0.50`），
  拒绝 `+`/`-`、指数（`1e-3`）、裸 `.`/`5.`、`ON`/`OFF`、空串、内嵌空格、`NaN`/`inf`
  与溢出到非有限的值（`setvar.invalid_value` / `sysvdlg.invalid_value` 稳定文案，
  并写明 `HPGAPTOL needs one non-negative finite decimal`）。不做截断/夹取。
- 渲染：最短往返十进制、无无意义尾零：`0.0`→`0`，`0.5`→`0.5`，`10.0`→`10`；
  `-0.0` 归一化为 `0.0`。读取报告的 kind 为 `real`。
- 持久化（照 `HPASSOC`/`DIMASSOC` 惯例）：根偏好叶 **`hpgapTol`**
  （`ROOT_PREFERENCE_KEYS` 20→21）；`Option<f64>` 表示“用户未选”，缺省/非法叶
  回退 `0.0`（不夹取）；`apply_hpgap_tol` 写前校验、写入失败回滚内存值与会话镜像、
  成功时同步会话镜像；`SETVAR`/单条 `SYSVDLG` 走该路径；多赋值 `SYSVDLG` 经
  `cad-host` 的 `sync_hpgap_tol_preference`；宿主启动/文档替换按 `hpgapTol` 播种
  会话镜像；`clear_user_preference` 删叶并回 `0.0`，失败时回滚。**无 `.ymodel` minor**，
  不写 drawing header，也不做 DXF/DWG `$HPGAPTOL` 头往返（与 `HPASSOC`/`DIMASSOC` 同）。
- i18n：`crates/cad-ui-core/i18n/en.json`/`zh-CN.json` 各 +1 键
  `system_variables.desc.hpgaptol`（**11544→11545**）；前端
  `apps/desktop-ui/src/cad/sysvar-control.ts` 由 63 条镜像扩到 **64** 条（`HPGAPTOL`
  追加在 `DIMASSOC` 之后，`initial: '0'`、`savedIn: 'session'`、
  `referenceSavedIn: 'registry'`）；44 个 UI 计数断言文件统一为 **11545**；
  `bare-sysvdlg.ts` 的 63→64 镜像断言与 `vplayer-overrides.test.ts` 的长度断言同步。

### 1.2 HATCH 创建期边界间隙桥接（读会话 `HPGAPTOL`，不新增 HATCH 参数）

- 读取点：`create_hatch_from_selection`（`HATCH`、`-HATCH`、`HATCH PATTERN[FILE]`、
  `GRADIENT` 共用的选对象边界路径）与 `create_hatch_from_picked_seeds`
  （`HATCH` Pick points 与 `HATCHPOINT`），都在创建开始时读 `session.hpgap_tol()`。
- **规则（两条路径共用同一 helper `hatch_stitch/gap_bridge.rs`）**：
  1. 只有**自由端点**参与：端点聚类（绝对 `1e-6`）后度为 1 的节点；度为 2 是内部
     连接点，度 ≥3 的选对象分支已在 `hatch.boundary_branch` 拒绝，内部点路径由
     face-walk fan 处理。已在 `1e-6` 内合并的端点不算间隙。
  2. 候选 = 所有自由端点对中距离 `> 1e-6` 且 `<= HPGAPTOL` 的对。
  3. **贪心最小间隙匹配**：候选按 `(间隙, 节点 a, 节点 b)` 升序处理；两端点都还
     空闲就接受并同时标记已用，每个端点最多用一次；并列按较小节点索引对优先。
     不是全局最优匹配（较长间隙的端点可能先被更短间隙占用）。
  4. 每个接受的间隙用**两端点间的一条直线段**桥接（bulge 0）。不移动/延伸/裁剪
     源图元，不创建桥接实体，桥接段不进入边界关联来源；`ARC` 保持精确
     `tan(sweep/4)` bulge。
  5. `HPGAPTOL = 0`（默认）：`bridge_free_endpoints` 立即返回空，旧行为与旧拒绝
     文案逐字不变（选对象侧 `...the stitching tolerance is 1e-6 world units and a
     larger gap is never bridged`）。
  6. 仍有未配对自由端点（选对象侧）：`hatch.boundary_open` 拒绝，消息列出未消费
     **源边**数并在 `HPGAPTOL > 0` 时写明 `HPGAPTOL <值>` 与
     `a gap larger than HPGAPTOL is never bridged`；内部点侧同情形为
     `hatch.boundary_not_found`（悬空链被剪掉）。
  7. 多间隙：一个环可含多个桥接段（例：两条三边开链用两个 0.3 间隙的桥接段合并成
     一个 200 面积环）。两个源实体合并成一个环时，环来源为按遍历顺序去重的全部源边。
  8. 容差过大导致意外连接：按同一最近间隙规则配对；若派生环**自交/退化/无法填充**，
     由既有创建校验链具名拒绝，整命令零写入（自交与不可填充走 `HatchGeometry::new`；
     无面积无平面的退化环走 `resolve_plane` 的 `hatch.boundary_degenerate`；不修复、不裁剪）。
  9. 含弧的两段桥接环（弧 + 桥接）在选对象侧精确二分弧为两段半弧
     （`tan(sweep/8)`），与内部点 face walk 的既有精确二分一致，使创建校验器看到
     3 个顶点；不采样。
  10. 成功诊断：`hatch.gap_bridged`（`HATCH gap tolerance: N open endpoint gap(s) ...
      under HPGAPTOL <值> world units`；`GRADIENT` 命令前缀为 `GRADIENT`）。
      `HPGAPTOL 0` 或无桥接时不产生该行；既有 `drawing.hatch` 摘要消息不变。
- 选对象侧实现点：`stitch_edges(edges, gap_tolerance)`；桥接段是 `StitchedLoop` 的
  额外 segment（索引 `>= 源边数`，`StitchedLoop.bridges` 计数）；
  `StitchedBoundary::bridged_gaps` 汇总；`stitched_loop`/`boundary_loops_and_sources`/
  `StitchedBoundary::object` 跳过桥接段（不映射源形状、bulge 0、不作来源）。
- 内部点侧实现点：`walk_faces(edges, plane, seed, gap_tolerance)` 在端点聚类后、
  `prune_dangling` 前按同一 helper 追加桥接 `PreparedEdge`（`bridge: true`、
  `source` 为哨兵但从不采集）；`FaceLoop.edge_count` 只计源边、
  `FaceLoop.bridged_gaps` 计数；`CandidateBoundary.bridged_gaps` 汇总到
  `PickedBoundaries.bridged_count` 并触发 `hatch.gap_bridged`。单边（如近闭弧）
  现在也会进入 face walk（原 `edges.len() < 2` 短路改为 `is_empty()`，无桥接时
  walk 内部仍以 `prepared.len() < 2` 返回空，行为不变）。

### 1.3 未建模/边界（诚实声明）

- **S5 关联自动重建不读 `HPGAPTOL`**：`cad-db` 的 `hatch_rebind` 自有 1e-6 拼接
  （无会话状态），边界编辑后若出现 >1e-6 的缺口仍按既有 `hatch.association_lost`
  降级；`HATCHEDIT` Add/Remove 边界路径与显式 `HATCHEDIT ASSOCIATE` 不重新桥接。
  `HPGAPTOL` 只影响**新建** hatch（及 `HATCHPOINT`/Pick points 创建）。
  桥接后无面积/无平面的退化环在 `resolve_plane` 以 `hatch.boundary_degenerate` 拒绝；自交与
  不可填充在 `HatchGeometry::new` 拒绝（两者均零写入）。
- HATCH 创建面板 Ribbon 的 Gap Tolerance 行（`HATCHCREATIONGAP` /
  `HATCHEDITGAP`）仍是 pending 控件；用户经 `SETVAR HPGAPTOL <值>` /
  `SYSVDLG HPGAPTOL <值>` 设置。`HATCHEDIT` 对话框内的 gap 行仍 pending。
- 无 DXF/DWG `$HPGAPTOL` 头读写（不写 drawing header；根偏好持久化，与
  `HPASSOC`/`DIMASSOC` 同）；无 `.ymodel` minor 变化。
- 桥接只作用于 `LINE`/`ARC` 边链；开放 `Polyline`、`SPLINE`、椭圆弧仍按既有具名
  拒绝/忽略规则，不因 `HPGAPTOL` 改变。
- `HATCH` 选对象路径的分支节点（度 >2）仍在桥接前拒绝，桥接不会创造或消解分支。
- 不主张 GUI 交互、GPU/像素、真机或性能证据；无新截图。

## 2. 改动文件

- `crates/cad-app`
  - 新增 `src/session_state/hpgap_tol.rs`；`src/session_state.rs`（mod）、
    `src/session_state/session_state.rs`（字段）、`src/session_state/ortho_point.rs`（初始化）。
  - `src/modelled_system.rs`（闭集 64 + 读取）、`src/app_extended_sysvar.rs`（文档表）、
    `src/system_variable.rs`（SYSVDLG apply 字段/赋值）、`src/parse_invalid.rs`（严格解析）。
  - `src/app_drawing/hatch_stitch.rs`（模块文档 + 导出）、新增
    `src/app_drawing/hatch_stitch/gap_bridge.rs`、
    `src/app_drawing/hatch_stitch/stitch_tolerance.rs`（`stitch_edges` 间隙参数/桥接、
    `walk_faces` 间隙参数/桥接、`StitchedLoop.bridges`、`FaceLoop.bridged_gaps`）、
    `src/app_drawing/hatch_stitch/prepare_edges.rs`（`PreparedEdge.bridge`、`face_loop`
    源/计数/桥接跳过）、`src/app_drawing/hatch_boundary.rs`、`.../ellipse_segments.rs`
    （`stitch_boundary` 间隙参数、`bridged_gaps`、`object` 跳过桥接）、
    `.../non_finite_refusal.rs`（桥接 bulge 0/来源跳过、两段含弧精确二分）、
    `src/app_drawing/hatch.rs`、`src/app_drawing/hatch_points.rs`、
    `src/app_drawing/ring_tolerance.rs`（`bridged_count`、读会话、诊断）、
    `src/app_drawing/hatch_internal_point.rs`、`.../seed_edge_tolerance.rs`
    （`discover_candidates`/`discover_edge_faces` 间隙参数、`CandidateBoundary.bridged_gaps`）、
    `.../boundary_set.rs`、`src/app_drawing/hatch_parameters.rs`、
    `.../hatch_creation_refusal.rs`（`gap_bridged_diagnostic`）、`src/command_id/hatch.rs` 文档。
- `crates/cad-ui-core`
  - `src/session/util_arguments/modelled_variables.rs`、`.../utility_argument.rs`（SETVAR 写）、
    `src/session/shell_settings.rs`（`write_hpgap_tol`）、`src/session/sysvdlg_selector.rs`
    （SYSVDLG 单写）、`i18n/en.json`、`i18n/zh-CN.json`；
    测试 `src/session/tests/tests_commands.rs`、新增 `.../hpgap_tol_setting.rs`。
- `crates/cad-host`
  - `src/theme_values.rs`（`ROOT_PREFERENCE_KEYS` 21、`RootPreferences.hpgap_tol`、
    `hpgap_tol()`、叶解析）、`src/settings_root/merge.rs`（写叶/删叶）、
    `src/merge_wgpu.rs`（`hpgap_tol`/`apply_hpgap_tol`）、`src/settings/seed_session.rs`
    （播种）、`src/settings/preference_persist_refusal.rs`（清叶/回滚捕获与恢复）、
    `src/lib/command_execute.rs`（`sync_hpgap_tol_preference`）、`src/tests/mod.rs`、
    新增 `src/tests/settings_hpgap_tol.rs`。
- `apps/desktop-ui`
  - `src/cad/sysvar-control.ts`（64 条元数据 + 头部注释）；
  - 新增 `test/hpgaptol-sysvar.test.ts`；
  - `test/bare-sysvdlg.ts`（63→64、`HPGAPTOL` 元数据/会话列表断言）、
    `test/vplayer-overrides.test.ts`（64）；
  - 44 个 `test/*.test.ts` 的 `11544`→`11545`（含注释；共 115 处）。
- 文档：`docs/autocad-2026-command-coverage.md`（HATCH 行、`-HATCH`/414 行、
  `SETVAR` 行 63→64 + `HPGAPTOL`、S5/派生缺口行、pending 提法）、
  `docs/compatibility.md`（HATCH/`-HATCH` 行、Pick points、创建期边界选项、
  边界集 P1、关联性 P0、关联编辑、SYSVARMONITOR 64、`SETVAR` 行、新增
  `HPGAPTOL 间隙容差（第 60 轮）` 行）、本文件。
- 未改：命令表/`ARGUMENT_COMMANDS`、`.ymodel` minor、其他 lane 目录。

## 3. 测试（已编写，**NOT RUN**）

因本轮 lane 指令明确禁止运行 `cargo test`/`cargo build`/`cargo check`/`clippy`/`npm`，
以下测试**未执行**；静态门禁已实跑（见 §4）。

- `cad-app` — `crates/cad-app/src/tests/drawing/hatch_gap_tolerance.rs`（注册于
  `tests/drawing/mod.rs`）：
  - `hpgaptol_defaults_to_zero_and_a_gap_chain_keeps_the_old_refusal`
  - `hpgaptol_bridges_a_missing_corner_into_one_hatch_with_exact_geometry`
  - `hpgaptol_bridged_hatch_derives_its_solid_fill_area`
  - `hpgaptol_gap_equal_to_the_tolerance_bridges_and_a_larger_gap_is_refused`
  - `hpgaptol_bridges_two_open_chains_into_one_loop_with_two_gaps`
  - `hpgaptol_arc_chain_gap_keeps_the_exact_bulges`
  - `hpgaptol_greedy_nearest_matching_uses_each_free_endpoint_once`
  - `hpgaptol_bridge_that_makes_the_loop_self_intersect_is_refused_with_zero_writes`
  - `hpgaptol_point_discovery_bridges_a_gap_and_zero_leaves_it_undiscovered`
  - `hpgaptol_pick_points_hatch_payload_bridges_a_gap`
  - `hpgaptol_does_not_bridge_a_gap_already_within_the_stitching_tolerance`
  - `hpgaptol_degenerate_two_vertex_bridge_is_refused_with_zero_writes`
- `cad-app` — `crates/cad-app/src/tests/utility/hpgap_tol_sysvar.rs`（注册于
  `tests/utility.rs`）：
  - `hpgaptol_is_modelled_once_with_default_zero_as_a_real`
  - `sysvdlg_applies_hpgaptol_and_refuses_out_of_grammar_values`
  - `hpgaptol_parser_and_setter_are_strict_and_never_clamp`
  - `sysvar_monitor_can_watch_hpgaptol_through_the_closed_set`
- `cad-app` 既有测试计数调整：
  `extended_reports2/execute.rs` 的 `sysvdlg.value` **58→59** 且名单加 `HPGAPTOL`；
  `utility/layer_settings_sysvar.rs` 63→64；`drawing/dimension_assoc_sysvar.rs` 63→64。
- `cad-ui-core` — `.../tests_commands/hpgap_tol_setting.rs`（注册于
  `tests_commands.rs`）：
  - `hpgaptol_defaults_to_zero_and_projects_through_the_status_row`
  - `setvar_and_sysvdlg_write_hpgaptol_persist_and_leave_the_drawing_untouched`
  - `out_of_grammar_hpgaptol_values_are_refused_without_writing`
  - `hpgaptol_parser_mirror_accepts_only_plain_non_negative_decimals`
  - `sysvar_monitor_can_watch_hpgaptol_through_the_closed_set`
- `cad-host` — `crates/cad-host/src/tests/settings_hpgap_tol.rs`（注册于
  `tests/mod.rs`）：
  - `hpgaptol_defaults_to_zero_and_seeds_the_session_mirror`
  - `hpgaptol_write_persists_as_a_root_number_and_reloads_into_the_session_mirror`
  - `clearing_preferences_drops_the_root_leaf_and_returns_to_the_default`
  - `hpgaptol_write_rolls_back_when_the_store_is_read_only`
  - `invalid_persisted_hpgaptol_leaves_fall_back_to_the_default`
  - `sysvdlg_multi_assignment_persists_hpgaptol_through_the_host_sync`
- 前端 — `apps/desktop-ui/test/hpgaptol-sysvar.test.ts`（2 tests：元数据/双语 copy、
  `SETVAR`/`SYSVDLG` 准入）；`bare-sysvdlg.ts`/`vplayer-overrides.test.ts` 计数；
  44 个计数断言文件 11545。

## 4. 已运行的门禁（实跑）

| 门禁 | 结果 |
|---|---|
| `python3 scripts/check-file-size.py` | 通过（9347 文件，上限 1000 行；新文件均远低于上限） |
| `python3 scripts/check-i18n.py` | 通过（**11545 keys**，两目录一致，键/占位符一致，Rust+React 静态键可解析） |
| `python3 scripts/check-command-docs.py` | 通过（0 mismatch） |
| `python3 scripts/check-file-naming.py` | 通过（无 `part<数字>` 段） |
| `python3 scripts/check-fixture-manifest.py` | 通过（schema_version=1，51 fixtures） |
| `python3 scripts/check-architecture.py` | 通过（42 packages，无环） |
| `rustfmt --edition 2021 --config skip_children=true` 全部改动 `.rs` | 通过（全部解析/格式化成功，无失败项） |

**NOT RUN**：`cargo test`/`cargo check`/`cargo build`/`cargo clippy`/`cargo fmt --check`
全仓、`npm test`/`npm run build`、任何 GUI/GPU/真机运行；按 lane 指令禁止执行。
因此本分支的编译/测试状态只能由主控合并后统一验证。

## 5. 主控合并注意点

1. **i18n 计数**：本 lane +1 键（`system_variables.desc.hpgaptol`，11544→**11545**），
   已同步 44 个 UI 计数断言文件（每个 `11544`→`11545`，共 115 处）与 `bare-sysvdlg.ts`
   的 `SYSTEM_VARIABLES` 长度/正则（63→64）。另一 lane `tool-param-status` 若也加键，
   两 lane 合并后请统一为同一最终数（预计 11546 或按实际键数）并重跑全部 44 文件；
   冲突焦点：`apps/desktop-ui/test/bare-sysvdlg.ts`（我改了会话列表、元数据断言、63→64
   与 `[&str; 64]` 正则）、`apps/desktop-ui/src/cad/sysvar-control.ts` 尾部。
2. **闭集 64 与顺序**：`HPGAPTOL` 追加在 `DIMASSOC` 之后（`modelled_system.rs` 与
   `sysvar-control.ts` 必须同序，`bare-sysvdlg.ts` 逐项对比）；`MODELLED_VARIABLES`
   （cad-ui-core）也追加在末尾。若其他 lane 扩闭集（如 tool-param-status 增加
   工具参数/状态词），请保持三处同序并重算 `extended_reports2/execute.rs` 的
   `sysvdlg.value` 计数（本 lane 为 **59**）与 `layer_settings_sysvar.rs`/
   `dimension_assoc_sysvar.rs` 的 `MODELLED_SYSTEM_VARIABLES.len()`（本 lane 为 **64**）。
3. **根偏好**：`ROOT_PREFERENCE_KEYS` 20→**21**（新增 `hpgapTol`，放在 `dimAssoc` 后），
   `RootPreferences` 新字段 `hpgap_tol: Option<f64>`；`cad-host/src/settings_hpgap_tol.rs`
   断言 `len()==21`。如其他 lane 也增根偏好，请让主控统一 21→22 等计数与
   `theme_values.rs` 的 “twenty-one” 注释。`hpgapTol` 缺省/非法叶回退 `0.0`；
   JSON 序列化为数字（不是字符串）。
4. **cad-app 的 hatch 桥接**：`stitch_boundary`、`stitch_edges`、`walk_faces`、
   `boundary_candidate`、`discover_candidates`、`discover_edge_faces`、
   `hatch_diagnostic` 签名有变化（只在本 crate 内调用，已全部更新）；
   `CandidateBoundary`/`FaceLoop`/`StitchedLoop`/`PreparedEdge` 新增字段；
   若其他 lane 触碰 `hatch_stitch`/`hatch_boundary`/`ring_tolerance` 请先合并本分支。
5. **未触碰**：命令表/`ARGUMENT_COMMANDS`（另一 lane `viewbase` 独占）、`.ymodel`
   minor、`docs/handoff-archive`、`scripts/`。`docs/autocad-2026-command-coverage.md`
   中 HATCH 行、`-HATCH`/414 行、`SETVAR` 行及 `docs/compatibility.md` 的
   HATCH 行/新 `HPGAPTOL` 行有文本改动；与其他 lane 的文档改动若在同一行请手工合并。
6. **未验证项**：本分支没有任何编译/运行证据；请主控合并后至少跑
   `cargo test -p cad-app hpgaptol`（或全量 test）、`cargo test -p cad-ui-core hpgap_tol`、
   `cargo test -p cad-host settings_hpgap_tol`、`cargo test -p cad-app sysvar_dialog_lists_every_exposed_variable`，
   `npm test`（含 `bare-sysvdlg.ts`/`hpgaptol-sysvar.test.ts`/44 计数文件）与
   `cargo clippy`/`fmt`。
