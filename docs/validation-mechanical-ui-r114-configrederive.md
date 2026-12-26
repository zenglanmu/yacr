# 机械设计域 UI / 能力复刻第 114 轮 lane `configrederive` 验证记录

分支：`solidworks/r114-configrederive`（基于 `main` `901bb1d98`）。
改动范围：`cad-db` 配置表写入路径、`cad-app` 配置命令、参数测试、本文件。
**本 lane 未运行任何构建 / 测试 / 截图命令；下列主控验证项全部 NOT RUN。**

## 1. 目标

配置表编辑（`-PARAMETERS CONFIGNEW|CONFIGRENAME|CONFIGDELETE|CONFIGDESC|CONFIGSET|CONFIGUNSET|
CONFIGSUPPRESS|CONFIGUNSUPPRESS|CONFIGPARENT`，即 `cad-app` 的 `param_config_edit`）在影响
**活动配置的有效表**时，立即重算所有绑定几何。此前这些编辑只写配置表，绑定几何要等一次
`PARAM CONFIG <name>`（切走再切回）才重算。

`PARAM CONFIG` 的既有行为、诊断、错误码、`ChangeSet` scope 逐字保持等价（既有测试不改断言）。

## 2. 共享 helper 结构（`cad-db`）

`crates/cad-db/src/drawing/param/set_active_configuration.rs`：

- `pub(crate) struct BoundRederive`：一次重算计划，含 `evaluated`、`updated`、`diagnostics`，
  以及私有的 `geometry_writes` / `hatch_writes`。
- `pub(crate) struct BoundRederiveCommit`：提交结果，含 `evaluated`、`updated`、`diagnostics`、
  `geometry_changes`、`scope`。
- `DrawingDatabase::plan_bound_rederive(&self, values: &ParamValues, status: &ConfigStatus)
  -> CadResult<BoundRederive>`：**只读**规划。沿用原 `set_active_configuration` 的全部规则，
  逐字搬移：绑定数预算 `PARAM_MAX_AFFECTED`（超限 `param.budget_exceeded`）；按 `EntityId`
  升序处理 `param_bindings`；未知目标 `param.target_missing`、无求值器 `param.no_evaluator`；
  `bindings.resolve` 失败且引用被当前配置抑制 → `param.suppressed` 诊断并保留 last-good；
  `apply_slot` 的 `param.geometry_failed` → `param.blocked` 诊断并保留 last-good；几何未变则
  不写；每个改写先 `ensure_change_allowed_on_locked_layer`（锁定层 `layer.locked` 拒绝整次调用）；
  所有锁预检之后调用 `hatch_rebind::append_hatch_updates` 暂存依赖 HATCH 更新，`updated`
  并入 hatch 实体后排序。
- `DrawingDatabase::commit_bound_rederive(&mut self, plan: BoundRederive)
  -> BoundRederiveCommit`：写入几何与 hatch 行，构造 shard `ChangeScope` 与
  `ObjectChange::Update(ObjectId, ChangeMask::GEOMETRY)` 列表。**不 bump revision**（调用方统一
  在“配置数据 + 几何”两半提交后 bump 一次）。
- `DrawingDatabase::set_active_configuration` 改为：`resolve_active` → `evaluate_table` →
  `plan_bound_rederive` → 设置 `active_configuration` → `commit_bound_rederive` → revision+1。
  对外行为与诊断顺序不变。

`crates/cad-db/src/drawing/param/apply_config_table.rs`：

- 新增 `pub fn apply_param_config_table_with_rederive(...) -> CadResult<ParametricOutcome>`，
  供 `cad-app` 使用。
- 原 `pub fn apply_param_config_table(...) -> CadResult<ChangeSet>` 签名保留，内部委托新方法并
  只返回 `outcome.changes`（现有 `cad-db` 调用点无需改动）。

## 3. revision / ChangeSet scope 规则

`apply_param_config_table_with_rederive` 在一次调用内完成：

1. 校验（不变）：配置行数预算 `PARAM_MAX_CONFIGS`、`next.validate(&parameters)`、非 `None`
   活动名必须存在于 `next`。
2. 变更前解析并求值新的活动有效表（`resolve_active` + `evaluate_table`）；失败则零写入返回错误。
3. 仅当活动有效表实际变化时规划几何（见 §4）。规划含绑定预算、全部锁预检、HATCH 暂存，
   任一拒绝在写入任何状态前返回。
4. 提交：`self.param_configs = next; self.active_configuration = active;` 重算几何写回；
   `before = 调用前 revision`，`after = before + 1`（**配置表与几何同一 revision**）；
   `scope` = `TableKind::Configurations` ∪ 重算 shard 集合；`changes` = 几何
   `ObjectChange::Update(..., ChangeMask::GEOMETRY)`（按 `EntityId` 升序），无几何改写时为空。
   `ParametricOutcome.values` 为新有效表求值；`evaluated`/`updated`/`diagnostics` 来自重算
   （未重算时为空）。`scope.header` 不被置位。

`cad-app` `param_config_edit` 改用 `apply_param_config_table_with_rederive`：
`CommandOutcome.objects` 为 `updated` 映射的 `ObjectId` 列表；`diagnostics` 把
`ParamDiagnostic` 映射为 `Diagnostic { object, code, message }`（与 `param_config` 完全相同的
映射）；`changes` 为该合并 `ChangeSet`。`PARAM CONFIG` 旧路径不变。

## 4. effective 未变短路

`apply_param_config_table_with_rederive` 在活动名存在时比较“旧配置表 + 旧活动名”与
“新配置表 + 新活动名”的 `resolve_active` 有效 `ParamTable`：

- 相同 → **跳过重算**：不调用 `plan_bound_rederive`，不产生几何 change、不标 shard、
  不产生几何诊断；`ChangeSet` 仅 `TableKind::Configurations`，仍只 bump 一次 revision
  （配置表本身变了）。覆盖：`CONFIGNEW`、`CONFIGDESC`、`CONFIGRENAME`（有效表达式不变；
  重命名活动时 `new_active` 跟着改名）、非活动 `CONFIGDELETE`、非活动配置上的
  `CONFIGSET`/`CONFIGUNSET`/`CONFIGSUPPRESS`/`CONFIGUNSUPPRESS`/`CONFIGPARENT`。
- 不同 → 重算。若重算结果与当前几何相同（例如改的是未被绑定的参数），循环因
  `geometry == entity.geometry` 跳过写回，`changes`/`shards`/`objects` 为空，仍是一次 revision、
  scope 含 `TableKind::Configurations`。
- `active == None`（基表生效）→ 不重算，不改变几何（基表不因配置表编辑改变）。

## 5. 不可撤销语义

无变化：`apply_param_config_table_with_rederive` 与 `set_active_configuration` 一样不产生
history patch，`cad-app` 直接发布候选、不 push undo step；配置表改动及其推导几何一起不可
撤销，`undo_depth` 不变。已更新测试断言 `undo_depth == 0` 且 `!app.can_undo(...)`。

## 6. 错误路径

- 锁定层：`plan_bound_rederive` 的 `ensure_change_allowed_on_locked_layer` 在提交前返回
  `layer.locked`；`cad-app` 在 clone 的候选上调用，失败 `?` 直接返回，`document.drawing` 不替换，
  revision / 配置表 / 活动选择 / 几何均不变。
- 绑定预算超限：`plan_bound_rederive` 沿用 `param.budget_exceeded`，提交前拒绝，零写入。
  （本 lane 未新增超 10,000 绑定的构造型测试；该预算分支由 `PARAM CONFIG` 共享且未改逻辑。）
- 活动配置在表中不存在：沿用既有 `param.unknown_config` 校验（`CONFIGDELETE` 活动配置仍由
  `cad-app` 层以 `param.config_active` 先拒绝）。
- 新活动有效表解析/求值失败（如父链非法）：在改写 `self.param_configs` / `active_configuration`
  前返回 `param.*` 错误，零写入。
- 构造失败（`param.geometry_failed`）与引用被抑制（`param.suppressed`）不是拒绝：保留 last-good
  几何并随命令返回诊断。

## 7. 测试（主控运行；本 lane 全部 NOT RUN）

更新行为断言（旧“需重新激活才重算几何”断言改为立即重算）：

- `crates/cad-ui-core/src/session/tests/tests_param/circle.rs`：
  `a_configuration_override_child_inherits_parent_and_unset_returns_to_it` — `CONFIGSET`/
  `CONFIGUNSET` 后立即断言半径 9 / 5，删除切走再切回的补丁。
- `crates/cad-ui-core/src/session/tests/tests_param/param_config_parent.rs`：
  `the_typed_configparent_links_inherits_and_none_clears_the_parent` — `CONFIGPARENT Child NONE`
  后立即断言半径 20（原 12）。
- `crates/cad-ui-core/src/session/tests/tests_param/param_config_suppress.rs`：
  `configuration_suppression_wins_over_an_override_and_child_override_re_enables_it` —
  抑制后立即断言 last-good；子覆盖/取消覆盖/父解除抑制后立即断言几何。
- `crates/cad-app/src/tests/drawing/param/param_config_set.rs`：
  `a_child_override_wins_over_the_parent_and_unset_returns_to_inheritance` — 立即断言 9 / 5。
- `crates/cad-app/src/tests/drawing/param/param_config_suppress.rs`：
  `configuration_suppression_wins_over_an_override_and_unsuppress_restores_it` — 解除抑制后
  立即断言半径 5。

新增测试文件：

- `crates/cad-app/src/tests/drawing/param/param_config_rederive.rs`（505 行）：
  - `configset_and_configunset_on_the_active_configuration_rederive_in_one_revision`：
    活动 `small` 下 `CONFIGSET` → 半径 5→12、一次 revision、scope 含 Configurations 与
    `shard_of(1)`、`objects=[ObjectId(1)]`、`ObjectChange::Update(GEOMETRY)`、`undo_depth=0`；
    `CONFIGUNSET` → 12→20 同样一次 revision + shard。
  - `configsuppress_on_the_active_configuration_keeps_last_good_and_unsuppress_rederives`：
    `CONFIGSUPPRESS` 活动绑定参数 → 半径保持 5、诊断 `param.suppressed`（object=1）、objects 空、
    shards 空、scope 含 Configurations；共存 override 被抑制时仍保持 last-good；
    `CONFIGUNSUPPRESS` → 半径立即 9、objects=[1]、shard dirty、仅 Configurations + shard。
  - `configparent_on_the_active_configuration_rederives_immediately`：`CONFIGPARENT` 挂接/
    解除（12→20→12）、父配置 `CONFIGSET`（12→14）均立即重算，shard + objects 正确。
  - `edits_that_leave_the_active_effective_table_unchanged_keep_geometry`：`CONFIGNEW`/
    `CONFIGDESC`/活动 `CONFIGRENAME`/非活动 `CONFIGSET`/非活动 `CONFIGDELETE` →
    半径不变、objects 空、shards 空、changes 空、`changes.scope.tables` 仅 Configurations、
    revision 仅 +1；rename 活动后 `active_configuration == Some("tiny")`。
  - `an_active_configuration_edit_on_a_locked_layer_refuses_without_writes`：锁定层上活动
    `CONFIGSET` → `layer.locked`，revision 不变、配置覆盖仍 5、半径 5、选择不变、无撤销步。
  - `configuration_edit_while_the_base_table_active_does_not_rederive`：活动 `None` 时
    `CONFIGSET` 不改半径（20）、仅 Configurations scope、objects 空。
- `crates/cad-ui-core/src/session/tests/tests_param/param_config_rederive.rs`（162 行）：
  `CONFIGSET`/`CONFIGUNSET` 立即几何 + `param_list` 值/状态；`CONFIGSUPPRESS` last-good 与
  `CONFIGUNSUPPRESS` 保留覆盖立即生效；`CONFIGPARENT`、父配置 `CONFIGSET` 立即作用到活动子配置。
- 模块接线：`crates/cad-app/src/tests/drawing/param.rs`、
  `crates/cad-ui-core/src/session/tests/tests_param.rs` 增加 `mod` 与 `pub(crate) use`。

既有回归：`PARAM CONFIG`/configuration 全部旧测试不改断言；`cad-host/src/tests/param_list.rs`
无配置编辑几何断言，未改。

## 8. 无 schema / minor / 命令 / 前端改动

配置表与参数均已有持久化字段；revision/ChangeSet scope 为运行时状态；`FORMAT_MINOR` 不变；
无新命令、命令 ID、i18n 键或前端改动。未修改 `cad-domain/src/param/config.rs` 域语义。

## 9. 主控验证命令（NOT RUN）

以下命令由主控在工作树或合并后执行；本 lane 未运行任何命令，结果待主控回填：

```text
cargo check -p cad-db -p cad-app -p cad-ui-core --all-targets --locked
cargo test -p cad-db --lib param_config --locked
cargo test -p cad-db --lib param --locked
cargo test -p cad-app --lib --locked param_config -- --test-threads=1
cargo test -p cad-app --lib --locked -- --test-threads=1
cargo test -p cad-ui-core --lib --locked -- --test-threads=1
cargo test -p cad-host --lib --locked -- --test-threads=1
cargo clippy -p cad-db -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

## 10. 证据边界与风险点

- **全部验证项 NOT RUN**：本 lane 只编辑源码/测试/文档，未编译、未运行测试、未截图；
  上述测试通过与否、clippy/fmt 结果均待主控确认。
- 新增测试依赖现有 fixture（`configured_app` 活动为 `None`、`param_session` 活动为 `mix`，
  圆绑定 `r`）。主控若发现断言与既有诊断码/scope 细节不符，以源码事实同步，不放宽断言。
- 预算超限（>10,000 绑定）路径未新增构造型测试，仅有共享代码路径与既有 `PARAM CONFIG`
  覆盖。
- `apply_param_config_table` 旧签名保留为 `apply_param_config_table_with_rederive` 的薄委托，
  因此直接调用旧方法的 `cad-db` 测试在活动配置有效表变化时也会重算几何（现有调用点均为
  `active == None` 或无绑定，不受影响）。
- 行为变更：活动配置下的 `CONFIGSET/CONFIGUNSET/CONFIGSUPPRESS/CONFIGUNSUPPRESS/CONFIGPARENT`
  现在立即重算绑定几何（同一次 revision），不再需要重新 `PARAM CONFIG`；仅 Configurations
  scope 的编辑（创建/描述/重命名/非活动行）保持无几何改动。
