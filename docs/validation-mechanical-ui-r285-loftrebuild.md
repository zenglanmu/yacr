# 机械设计域 UI / 能力复刻第 285 轮（lane `loftrebuild`）验证记录（NOT RUN）

本 lane 只编辑文件，**未运行** cargo test/build/check、npm test/build/tsc、任何截图或门禁；全部验证由主控执行。

## 1. 范围

把 `LOFT` 基体接入应用特征历史与 `rebuild_feature_chain`（此前只支持 Extrude / Revolve 基体，
Loft 行在重建时报 `feature.rebuild_missing_base`）：

- `crates/cad-app/src/feature_history.rs`：
  - `FeatureHistoryRow` 新增 `loft_closed: Option<bool>`（仅 Loft 行可带）。
  - 新增 `record_loft(rows, target, inputs, closed)`：写 `operation = Loft`、`value = None`、
    `loft_closed = Some(closed)`。
  - `to_json` 仅对 `operation == Loft` 且 `loft_closed = Some(closed)` 的行写
    `"loft_closed": bool`（旧 Loft 行 `None` 不写键；非 Loft 行即使字段被置位也不写键，沿用
    `opening` 的写入规则）；`from_json` 接受布尔键、缺键得 `None`、非 Loft 行携带该键或
    非布尔值按 `feature_history.loft_closed:` 拒绝；`live_rows`/`to_json` 的字段复制同步。
  - `reconcile_*` 不变。
- `crates/cad-app/src/app_loft.rs` + 新增 `crates/cad-app/src/app_loft_geom.rs`：
  - 把 `Section`/`section`/`plane_face`/`rotated_ring`/`best_offset`/`push_side_band`/
    `loft_solid` 几何代码移入 `app_loft_geom.rs`；`loft_geometry(loops, closed)` 为命令与
    历史共用的纯几何入口（保留原命令的 `loft.closed_sections` 检查顺序、`loft.profile_count`
    检查、`section` 的 `profile_plane`/`check_planar`/`check_simple` 与 `loft_solid` 的
    `loft.section_order`/`loft.vertex_count`/`loft.degenerate`/诊断标志）。
  - 新增 `rebuild_loft_brep(drawing, input_ids, closed)`：从 `DrawingDatabase` 按输入顺序解析
    `EntityId` 列表，调用同一 `loft_geometry` 返回 `BrepData`；不提交实体、不写历史、不调用
    modeler。
  - `loft_loops_from_entities` 与命令的 `loops_from_refs` 共用 `push_loops_from_entity` /
    `finish_loops`：重复输入忽略、构造实体跳过、缺实体 `loft.missing`、非模型空间
    `loft.not_model_space`、开放/不支持/退化 profile 等错误码与命令一致。命令的 ref 校验
    （`loft.foreign_document`、`loft.not_addressable`：块成员或子元素）仍在记录前执行，
    因此历史行只可能是整实体 `EntityId`（`inputs` 仍为 selection refs 的 entity id 顺序，
    `record` 去重并排除 target）。
  - `LOFT` 命令路径改为调用 `app_loft_geom::loft_geometry` 并使用其 `brep/mesh` 与诊断标志，
    记录改为 `feature_history::record_loft(..., closed)`；原有几何、诊断顺序/文案、
    `loft.approx_section`/`loft.skewed_sections`/`loft.approx_side`/`loft.applied` 与
    `loft.requires_payload`/`loft.foreign_document`/`loft.not_addressable` 等行为不变。
- `crates/cad-app/src/feature_rebuild.rs`：
  - 基体识别扩为 `Extrude | Revolve | Loft`；缺失基体错误 detail 改为
    `body N has no applied extrude, revolve or loft base`（错误码不变
    `feature.rebuild_missing_base`）；base 之前的行/第二个基体错误包含 Loft。
  - `Loft` 基体：先要求 `loft_closed.is_some()`，否则稳定拒绝
    `feature.loft_closed_missing: the loft base row <order> has no loft_closed flag; refusing to
    guess whether the profiles were lofted open or closed`（在任何事务/写入前）；拒绝
    `symmetric = true`（`feature.rebuild_value: the loft base row cannot be symmetric`）；
    若 `edit` 指向 Loft 基体行则返回 `feature.edit_unsupported: loft has no editable distance
    or angle`；随后用 `app_loft_geom::rebuild_loft_brep(&drawing, &base_row.inputs, closed)`
    重建基体。`values` 不记录 Loft 基体标量（`value` 保持 `None`）。
  - Loft 基体不需要 `solid_modeler`；Extrude/Revolve 基体与所有下游 `BooleanSubtract`/`Shell`
    保留原有无 modeler 的 `unsupported-runtime: solid-modeler` 拒绝（Loft 基体无 modeler 时
    可单独重建；下游 cut/shell 到达 `require_modeler` 时同样拒绝，且在任何写入前）。内核忙时
    仍按既有 `feature.rebuild_kernel_busy` 拒绝。
  - `Loft` 行的 inputs 解析沿用命令同一路径：数量不足/有效 profile 少于 2 → `loft.profile_count`；
    闭合放样不足 3 截面 → `loft.closed_sections`；不可解析/已删实体 → `loft.missing`；
    非模型空间 → `loft.not_model_space`；非闭合/不支持 profile → `loft.profile_open` /
    `loft.profile_unsupported` 等；全部零写入。
  - 下游 `BooleanSubtract` / `Shell` 重放逻辑不变（Shell 仍只接受 `axis_aligned_box` 当前体）。
- `crates/cad-app/src/app_feature_delete.rs` / `app_feature_reorder.rs` /
  `app_feature_rollback.rs` / `feature_suppress.rs`：base 识别、基体删除、基体不可重排
  （`feature.reorder_base` 文案改为 `the base extrude, revolve or loft row is the chain
  anchor and cannot be reordered`）、rollback marker 早于基体检查、抑制回退逻辑均加入 `Loft`；
  Sweep 仍为无重建基体（`feature.rebuild_missing_base` 或 suppress display-only）。
- `feature_edit`（`app_extrude/body_display_bounds.rs`）：Loft 行在值校验前明确拒绝
  `feature.edit_unsupported: loft has no editable distance or angle`（不查文档、不重建、零写入）；
  Sweep 仍走既有 `feature.edit_unsupported: sweep has no rebuild evaluator`。
- `.ymodel` minor **100**：
  - `crates/cad-domain/src/ymodel/mod.rs`：`FORMAT_MINOR = 100` 并补 100 文档段。
  - `crates/cad-store-zip/src/minor/format_minor_plain.rs`：新增
    `FORMAT_MINOR_FEATURE_HISTORY_LOFT_CLOSED = 100`、编译期断言、`document_minor` 最高优先级
    检查 `snapshot.has_feature_history_loft_closed()`。
  - `crates/cad-db/src/snapshot/has_bom_rollup.rs`：新增
    `has_feature_history_loft_closed()`（`tables/feature-history.json` 任一行存在
    `loft_closed` 键）。
  - 新读门 `crates/cad-store-zip/src/read/feature_history_loft_closed_gate.rs`（`read.rs` 注册，
    `max_entry_bytes_gate.rs` 在 shell opening gate 之后调用）：`minor < 100` 且带键 →
    `ymodel.unsupported_minor`，消息含 `loft_closed`、`100`、`open or closed`。
  - `crates/cad-store-zip/src/minor.rs` 文档表与 top-tier 测试同步。
- `AGENTS.md` feature-history 句更新（Loft 基体重建、`loft_closed`、minor 100、旧档缺键重建
  拒绝、FEATUREEDIT 不支持、命令/历史边界）。

## 2. 旧测试同步（逐个旧→新）

1. `crates/cad-store-zip/tests/` 中 12 个 minor 测试的 `FORMAT_MINOR` 上限断言：
   `assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 99)` → `..., 100`。文件：
   `pierce_ellipse_minor.rs`、`pierce_arc_minor.rs`、`tangent_constraint_minor.rs`、
   `symmetric_lines_minor.rs`、`midpoint_arc_minor.rs`、`fix_constraint_minor.rs`、
   `pierce_ellipse_arc_minor.rs`、`tangent_side_minor.rs`、`constraint_more_minor.rs`、
   `tangent_ellipse_minor.rs`、`pierce_constraint_minor.rs`、`symmetric_radials_minor.rs`。
   （这些用例的自身 tier 断言仍保持 89/90/.../98，未抬升。）
   另 `crates/cad-store-zip/tests/archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs`
   的多行 `FORMAT_MINOR, 99` 断言同步为 `100`，消息尾补 “the applied feature-history loft
   `loft_closed` flag to 100”。
2. `crates/cad-app/src/tests/drawing/revolve_base_rebuild.rs`
   - `a_chain_without_an_extrude_or_revolve_base_refuses_by_name`（循环 `[Sweep, Loft]`）→
     `a_sweep_base_chain_refuses_by_name`：只保留 Sweep 基体（Sweep 仍 `feature.rebuild_missing_base`），
     错误 detail 断言由 `no applied extrude or revolve base` 改为
     `no applied extrude, revolve or loft base`。原 Loft 用例由本轮新测试
     `feature_loft_rebuild.rs` 的 legacy/缺 flag/无效 inputs 用例覆盖（新事实：Loft 现在是
     支持的基体，缺 `loft_closed` 时为 `feature.loft_closed_missing`）。
   - `feature.reorder_base` 文案断言 `base extrude or revolve row` →
     `base extrude, revolve or loft row`。
3. `FeatureHistoryRow` 全部字面量构造点补 `loft_closed: None`（字段新增，无行为变化）：
   - `crates/cad-app/src/feature_history.rs` 测试夹具（2 处）
   - `crates/cad-app/src/tests/drawing/extrude_profile/rebuild_chain.rs`（2）
   - `crates/cad-app/src/tests/drawing/extrude_profile/feature_delete.rs`（2）
   - `crates/cad-app/src/tests/drawing/extrude_profile/feature_reorder.rs`（1）
   - `crates/cad-app/src/tests/drawing/extrude_profile/midplane.rs`（2）
   - `crates/cad-app/src/tests/drawing/extrude_profile/rollback.rs`（3）
   - `crates/cad-app/src/tests/drawing/extrude_profile/feature_suppress.rs`（2）
   - `crates/cad-app/src/tests/drawing/revolve_base_rebuild.rs`（2）
   - `crates/cad-app/tests/extrude_cut_rebuild.rs`（4）
   - `crates/cad-app/tests/feature_history_roundtrip.rs`（1）
   - `crates/cad-app/tests/feature_rollback_marker.rs`（2）
   - `crates/cad-host/src/tests/mechanical/a_suppressed_feature_hides_its_body_and_filters.rs`（6）
   - `crates/cad-host/src/tests/mechanical/body_entity.rs`（3）
4. `crates/cad-store-zip/src/minor.rs` `the_top_tier_is_the_format_minor`：
   顶层由 `FORMAT_MINOR_DRAWING_VIEW_ROTATIONS == FORMAT_MINOR` 改为
   `FORMAT_MINOR_FEATURE_HISTORY_LOFT_CLOSED == FORMAT_MINOR`，并新增
   `FORMAT_MINOR_DRAWING_VIEW_ROTATIONS == FORMAT_MINOR_FEATURE_HISTORY_LOFT_CLOSED - 1`；
   后续链条断言沿用原相对关系。
5. `crates/cad-app/src/feature_edit.rs`、`app_feature_delete.rs`、`app_feature_reorder.rs`、
   `app_feature_rollback.rs`、`feature_suppress.rs` 模块注释同步提及 LOFT（纯文案）。

## 3. 新测试矩阵（全部 NOT RUN）

- `crates/cad-app/src/feature_history.rs` 单元测试：
  - `record_loft_stores_the_closed_flag_and_no_value`
  - `a_loft_closed_key_is_written_only_for_a_loft_row_that_carries_one`
  - `from_json_rejects_a_non_loft_or_non_boolean_loft_closed`
  - `an_old_loft_row_without_loft_closed_decodes_as_none`
- `crates/cad-app/tests/feature_history_roundtrip.rs`：
  - `a_loft_closed_flag_saves_and_reloads_and_legacy_rows_omit_it`（host snapshot/install 写
    `loft_closed`、回读、缺键旧 Loft 行不写键且安装为 `None`、非 Loft 带键安装拒绝
    `feature_history.loft_closed`）。
- `crates/cad-app/src/tests/drawing/feature_loft_rebuild.rs`（注册在
  `tests/drawing/mod.rs`；fake modeler 只服务下游 cut/shell，Loft 基体不调用 modeler）：
  - `open_and_closed_loft_commands_record_loft_closed_on_the_history_row`
  - `a_loft_base_and_downstream_cut_replay_through_suppress_and_unsuppress`
  - `a_closed_loft_base_replays_the_same_closed_geometry_without_a_modeler`
  - `deleting_a_loft_base_or_a_downstream_cut_rebuilds_from_the_recorded_profiles`
  - `reordering_downstream_rows_on_a_loft_chain_replays_the_chain`
  - `rollback_and_rollforward_replay_the_loft_base_chain`
  - `feature_edit_refuses_a_loft_row_and_keeps_sweep_unsupported_without_writing`
  - `a_legacy_loft_row_without_loft_closed_refuses_rebuild_with_zero_writes`
  - `a_loft_base_with_invalid_profile_inputs_refuses_rebuild_with_zero_writes`
- `crates/cad-store-zip/tests/loft_history_minor.rs`：
  - `a_loft_row_with_a_closed_flag_is_minor_one_hundred`（`false`/`true` 均 100 并回读）
  - `a_loft_row_without_a_closed_flag_keeps_minor_thirty_eight`
  - `an_ordinary_document_keeps_the_lower_tier`
  - `a_minor_ninety_nine_archive_with_a_loft_closed_flag_is_refused`
  - `a_minor_ninety_nine_archive_without_the_flag_still_opens`
- 旧回归：`rebuild_feature_chain` 的 Extrude/Revolve/Shell 旧用例、minor 98 shell opening 与
  minor 99 drawing view rotations 归档门测试保持不变（仅按新事实更新上述 pin/文案）。

## 4. 主控验证命令（全部 NOT RUN）

```bash
cargo test -p cad-app --lib feature
cargo test -p cad-app --lib loft
cargo test -p cad-app --lib tangent
cargo test -p cad-store-zip --locked
cargo test -p cad-host --lib mechanical --locked
cargo check -p cad-app -p cad-store-zip -p cad-db --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
```

## 5. 边界 / 风险点

- 历史重建只支持**整实体顶部 profile**：`LOFT` 命令在选择/记录阶段已对块成员和子元素按
  `loft.not_addressable` 拒绝（`loops_from_refs` 校验 `instance`/`sub_element`），历史行
  只有 `EntityId`，因此不假装支持 Face/Edge 子元素或块内 profile；`inputs` 是选择顺序去重后
  的 entity id，构造实体在命令和历史解析中均跳过（仍留在 inputs 中，与旧记录一致）。
- 历史重建按记录的 `inputs` 顺序解析 profile，随后与命令相同地由 `loft_solid` 按法向对齐后
  按沿轴质心投影排序；同一 station 仍 `loft.section_order` 拒绝，闭合模式仍要求 ≥3 截面。
- 旧 Loft 行（无 `loft_closed`）可以打开（`from_json` 得 `None`、minor 不抬升、存档保留缺键），
  但任何需要重建该 chain 的命令（`FEATURESUPPRESS`/`FEATUREUNSUPPRESS`/`FEATUREDELETE`/
  `FEATUREREORDER`（Loft 作为 base 时）/`ROLLBACK`/`ROLLFORWARD`）在写入前返回
  `feature.loft_closed_missing`，不猜开/闭；`FEATUREEDIT` 对 Loft 行始终
  `feature.edit_unsupported`（优先于缺 flag 检查）。
- 下游 `Shell` 重放仍要求当前体重建结果为单一轴对齐六面盒（`shell.requires_axis_aligned_box`）；
  等截面矩形 LOFT（开放）可以满足，非矩形/闭合/扭曲 LOFT 的下游 shell 会按既有代码显式拒绝，
  不是本轮新限制；下游 `BooleanSubtract` 依赖 `brep_z_bounds`（Loft 基体为平面线边，z 范围
  可计算）。
- Loft 基体本身不调用 modeler；Extrude/Revolve 基体与下游 cut/shell 的
  `unsupported-runtime: solid-modeler` 拒绝保持原有先后语义（Extrude/Revolve 仍在进入基体前
  检查 modeler；Loft 基体先重建，下游行到达时再检查）。
- `to_json` 对非 Loft 行携带 `loft_closed` 字段采用与 `opening` 相同的“仅 Loft 行写键”过滤；
  `from_json` 对非 Loft 行带键严格拒绝（`feature_history.loft_closed:`）。并未新增命令 ID、
  i18n、前端、插件或 Cargo 依赖；未运行任何构建/测试/截图，所有断言均为静态设计预期。

## 主控验证（2026-12-29）

- 主控验证：`cargo check -p cad-app -p cad-store-zip -p cad-db --all-targets --locked` 通过；`cad-app --lib feature` 61、`--lib loft` 31、`--lib tangent` 77/1 ignored、`--lib revolve` 21、`cad-store-zip` 全部测试通过；`cad-app --lib` 5624 / 3 ignored、`cad-ui-core --lib` 1657 / 1 ignored、`cad-host --lib mechanical` 17、`cad-store-zip` 无失败；10-crate clippy、fmt、门禁（i18n 11123、file-size 7576、architecture 42、file-naming、command-docs 0 mismatches）全部通过；`cargo fmt --all` 已格式化。
- 本轮无截图（LOFT 历史重建为 Rust 单元/集成测试 + 归档 minor gate 验证）。
