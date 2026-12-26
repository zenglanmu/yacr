# 第 111 轮机械设计域：配置特定参数抑制（CONFIGSUPPRESS / CONFIGUNSUPPRESS）

全部验证 **NOT RUN**（本 lane 只编辑源码、测试与文档，由主控统一运行）。

## 语法与语义

- 新增 `-PARAMETERS CONFIGSUPPRESS <config> <target>`：在已存在的命名配置上抑制一个基础参数
  （`tables/configurations.json` 行的稀疏 `suppressed` 集合）。
  - `<config>` 是单个 token（带空格名称用双引号），选项名大小写不敏感；空引号 / 控制字符由语法
    拒绝。与 `CONFIGUNSET` 共用 `take_config_and_target` 的双操作数解析（恰好 `<config> <target>`，
    缺参/多参/空名/控制字符均为 `param.invalid_value`）。
  - `<target>` 与 `SET`/`CONFIGSET`/`CONFIGUNSET` 完全相同：先按当前文档参数表精确匹配名称解析
    为 seq，正整数按 seq，其余保持 `ParamTarget::Name`；会话以 `param.unknown_name` 拒绝未知名称，
    应用层以 `param.unknown_reference` 拒绝不存在的正整数 seq。
- 新增 `-PARAMETERS CONFIGUNSUPPRESS <config> <target>`：移除该配置自身对该参数的抑制；必须恰好
  两个操作数（配置名与目标）。
- 未知配置：`param_config_edit` 以 `param.unknown_config` 拒绝（与 `CONFIGDESC`/`CONFIGDELETE`/
  `CONFIGSET` 一致）；未知参数 seq：`param.unknown_reference`。
- 领域层（`crates/cad-domain/src/param/config.rs`）：
  - `ParamConfig::suppress(seq)` 既有语义：向 `suppressed: BTreeSet<ParamSeq>` 插入 seq，重复抑制
    幂等，**不清除**同配置的 `overrides` 表项。
  - 新增 `ParamConfig::unsuppress(&mut self, seq: ParamSeq) -> bool`：从 `suppressed` 删除 seq，
    返回是否存在该抑制；不存在为 no-op（`false`，非错误）；**保留** `overrides`。
  - 状态判定（`resolve_active` / `ConfigStatus`，既有语义未改）：
    - 同一配置里同一 seq 同时有 override 与 suppression → 遍历先应用 override、再应用 suppression，
      有效表中该行被移除，状态为 `suppressed`（suppression 胜出；`status.overridden` 不含该 seq）。
    - `unsuppress` 后该行回到同配置的 stored override（`status.overridden`）；若没有 override，
      则回退父链/基表（`inherited`）。
    - 父配置抑制某 seq、子配置无自身条目 → 子配置继承父抑制（`status.suppressed`）。
    - 子在父抑制后 `set_override` 该 seq → 子 override 在遍历中位于父 suppression 之后，重新启用
      该行（`status.suppressed` 中移除，`status.overridden` 加入）；`CONFIGUNSET` 子的 override 后
      回到父抑制。
    - 子配置自己 `suppress` 再 `unsuppress` 只影响子自身条目；父抑制仍在时仍为 suppressed。
- `CONFIGSUPPRESS` **不**清除同配置 override，也不做额外探针：如果被抑制的参数被另一个表达式
  引用，整表结构校验仍通过（`ParamConfig::validate` 只检查被抑制 seq 存在于基表），配置在
  `resolve_active` / 激活 / `-PARAMETERS` 列表投影时以域既有 `param.unknown_reference` 拒绝。
  这与既有 `CONFIGUNSET` 对「移除覆盖后可能暴露悬空引用」的处理一致，域层求值规则未改。

## no-op 契约

- 抑制已抑制的 seq：`BTreeSet::insert` 无变化 → `next == current` →
  `unchanged_outcome("PARAM configsuppress: nothing to change")`，`CommandOutcome.changes == None`、
  诊断码 `param.unchanged`、不 bump revision、不增加 undo 深度。
- 取消未抑制的 seq：`unsuppress` 返回 `false` 且表无变化 → 同样走 `param.unchanged` no-op
  （`PARAM configunsuppress: nothing to change`）。
- 未知配置 / 未知 seq 是拒绝（`param.unknown_config` / `param.unknown_reference`），写入前失败，
  revision 与存储表不变。

## 存储（`tables/configurations.json`，**无 schema / minor 变更**）

- `ParamConfig.suppressed` 是既有序列化字段；本轮只新增修改它的命令行/`ParamOp` 路径，字段形状、
  归档 schema、`FORMAT_MINOR` 均不变（不升 minor）。
- `ParamOp` 新变体（`crates/cad-app/src/command_payload/payload_extra/param.rs`）：
  `ConfigSuppress { name: String, seq: ParamSeq }`、`ConfigUnsuppress { name: String, seq: ParamSeq }`；
  `label()` 补 `configsuppress` / `configunsuppress`；`plan()` 的配置表 invariant 分支补全；
  `param_command` 把二者与既有配置表 op 一起派发到 `param_config_edit`；不新增 `CommandId`/payload
  线格式。
- 写路径：`param_config_edit` clone `drawing.param_configs()` → 修改 → 与既有配置表 op 同一尾部
  `apply_param_config_table(next, new_active, transaction, reason)`：只做整表
  `ParamConfigTable::validate`（+ 活跃配置存在），成功后一次 revision、`ChangeSet.scope` 只标记
  `TableKind::Configurations`（无对象变化、无 shard/header）。
- **不进撤销**：没有 configuration-table history patch 类型；`param_config_edit` 直接发布
  candidate、不 push history，`undo_depth` 不变。
- 配置表编辑本身不重算绑定几何（`apply_param_config_table` 既有语义）。若被编辑的配置是 active
  或其祖先：`-PARAMETERS` 列表/`param_values()` 反映新抑制，但已绑定几何保持旧值；下一次改变选择
  的激活（切到基础表再切回该配置）才重算。被抑制参数绑定的元素在激活时保持 last-good 几何并产生
  `param.suppressed` 诊断（既有 `set_active_configuration` 规则）。

## 读取端投影（既有通道，无新读取通道）

- `cad_param_list`（`crates/cad-host/src/param.rs` → `crates/cad-ui-core/src/param.rs`）已投影：
  - 激活配置下 `rows[].status` 含 `suppressed`，`rows[].value` 回退到基表求值（无则 `0.0`）；
  - 每个配置列单元格 `rows[].configs[]`（第 110 轮）使用该配置自身父链的 `resolve_active` 状态，
    `status` 含 `suppressed`、值回退基表；与当前 active 选择无关；
  - `configurations[].suppressed` 是该配置自身 `suppressed.len()` 的计数（含新增的抑制）。
- 本轮未修改 cad-host / wire 结构，仅由测试断言这些既有投影对新增抑制编辑生效。

## 前端本地准入

- `apps/desktop-ui/src/commands/argument-extras-grammar.ts` 的 `isDashParametersArgument`：
  - `CONFIGSUPPRESS` 恰好 3 个 token（option + config + target；引号 config 仍算一个 token）；
  - `CONFIGUNSUPPRESS` 恰好 3 个 token；
  - 控制字符仍整行拒绝；未知选项仍返回 `false`。
- 前端 `params.ts`（Design Table 表单构建器，属 `designtableactions` lane）**未改**；本 lane 只改
  `-PARAMETERS` 本地语法 predicate 与其测试。
- 无新命令 id / 命令名 / IPC 通道；i18n 只有 `configurations.design_table.hint` 提到
  `CONFIGSET / CONFIGUNSET`（设计表 lane 的键，既未枚举新选项也不因本轮失效），故 **i18n 未改**。

## 测试新增/更新（源码，未运行）

- `crates/cad-domain/src/param/config.rs`：新增 `ParamConfig::unsuppress(&mut self, seq) -> bool`
  与 `suppress` 的文档（幂等、不清除 override、同配置 suppression 胜出）。
- `crates/cad-domain/src/param/config/tests.rs`：
  - `unsuppressing_removes_the_row_mask_and_keeps_a_coexisting_override`
    （重复 suppress 幂等、override 保留、有效表移除且状态 suppressed、unsuppress 返回 true→false、
    恢复 override 生效且状态 overridden）；
  - `a_child_suppression_toggle_returns_to_the_parent_suppression`
    （父抑制子继承；子自身 suppress/unsuppress 不改变父抑制）。
- `crates/cad-app/src/command_payload/payload_extra/param.rs`：两个新 `ParamOp` 变体 + 文档
  （含共存/父子语义、无 undo 步）。
- `crates/cad-app/src/app_drawing/param_command/param_command_2.rs`：
  - `param_command` 派发新变体到 `param_config_edit`；
  - `param_config_edit` 实现 `ConfigSuppress`（存在性校验 + `config.suppress`）与
    `ConfigUnsuppress`（存在性校验 + `config.unsuppress`），沿用 `next == current` no-op 与
    `apply_param_config_table` 尾部；
  - `label()` / `plan()` 补全；文档说明抑制/取消抑制的几何重算时机与 override 共存。
- `crates/cad-ui-core/src/session/commands/param_arguments/dash_parameters_selector.rs`：
  - `DashParametersOps::ConfigSuppress { name, target }` / `ConfigUnsuppress { name, target }`；
  - 新增 `parse_config_suppress` / `parse_config_unsuppress` 与共用 `take_config_and_target`
    （`CONFIGUNSET` 改用同一 helper，行为/错误文本保持不变）；
  - 解析大小写不敏感、引号配置名、名称/seq target、未知名称保留 `ParamTarget::Name`、空名/控制字符/
    缺多操作数拒绝；
  - 空参数/未知选项错误提示与 `invalid_dash_parameters_argument_reason` 补列两个新形式。
- `crates/cad-ui-core/src/session/commands/param_arguments.rs`：模块顶部语法清单与配置表编辑
  列表同步新增 `CONFIGSUPPRESS` / `CONFIGUNSUPPRESS`（仅文档，行为未改）。
- `crates/cad-ui-core/src/session/param.rs`：`DashParametersOps::ConfigSuppress/ConfigUnsuppress` →
  `ParamOp::ConfigSuppress/ConfigUnsuppress`（`param_target_seq` 同 `SET` 解析路径）。
- 新增 `crates/cad-ui-core/src/session/tests/tests_param/param_config_suppress.rs`（在 `tests_param.rs`
  注册并导出）：
  - `the_configuration_suppression_grammar_parses_config_names_and_targets`
    （名称/数字 seq/未知名保留/引号 config/大小写）；
  - `the_configuration_suppression_grammar_refuses_missing_and_extra_operands`
    （缺参、多参、空引号配置、控制字符均为 `param.invalid_value`）；
  - `the_unknown_option_reason_lists_the_suppression_forms`；
  - `the_typed_configsuppress_and_configunsuppress_round_trip_and_project_suppression`
    （`CONFIGSUPPRESS mix q` 使 active 主行 `suppressed` 值回退 10、配置列单元格 `suppressed`；
    切基础表后主行 `inherited` 但 mix 单元格仍 `suppressed`；再激活 mix 主行 `suppressed`；
    `CONFIGUNSUPPRESS` 恢复 `inherited`、revision 各 +1；重复取消/重复抑制是 `param.unchanged`
    no-op 不 bump revision）；
  - `the_typed_configsuppress_refuses_unknown_configurations_and_parameters`
    （`param.unknown_config` / `param.unknown_name` / `param.unknown_reference` / 语法拒绝
    `unsupported CAD command`，全部零写入）；
  - `configuration_suppression_wins_over_an_override_and_child_override_re_enables_it`
    （抑制保留 stored override r=5；active 主行 suppressed 值 20、圆绑定 keep last-good；
    父抑制子继承；子 `CONFIGSET` r=9 重新启用并驱动圆半径 9；子 `CONFIGUNSET` 回父抑制；
    `CONFIGUNSUPPRESS mix r` 后父 stored override 5 重新生效、子单元格/主行 overridden、
    激活后圆半径 5）。
- `crates/cad-app/src/tests/drawing/param/param_config_suppress.rs`（在 `drawing/param.rs` 注册并
  导出，未修改第 109 轮 `param_config_set.rs`）：
  - `configuration_suppress_writes_a_suppression_without_an_undo_step`
    （suppression 写入、override 共存、revision+1、ChangeSet scope 仅 `TableKind::Configurations`、
    无 shard/header、undo 深度 0、激活后抑制生效且绑定保持 last-good 半径 20）；
  - `configuration_unsuppress_removes_the_suppression_and_is_a_no_op_when_absent`
    （重复抑制/重复取消均 `param.unchanged` 无 revision；取消后 suppressed 为空、undo 深度 0；
    未知配置/未知 seq 拒绝零写入）；
  - `configuration_suppression_wins_over_an_override_and_unsuppress_restores_it`
    （override 保留、激活后 suppressed 胜出且无有效值、取消抑制再激活恢复 override 半径 5）；
  - `a_child_override_re_enables_a_parent_suppression_and_unset_returns_to_it`
    （父抑制继承、子 override 11 重新启用、子 unset 回父抑制，undo 深度 0）。
- `apps/desktop-ui/src/commands/argument-extras-grammar.ts`：
  `isDashParametersArgument` 接纳 `CONFIGSUPPRESS` / `CONFIGUNSUPPRESS`（各恰好 3 token），
  顶部注释同步。
- `apps/desktop-ui/test/parameters.test.ts`：合法 3-token（含引号配置名/数字 seq）返回 `true`，
  缺参/多参返回 `false`；未知选项仍拒绝。

## 主控验证命令（本 lane **全部 NOT RUN**）

```bash
# 领域层
cargo test -p cad-domain param::config::tests --locked

# 会话语法 + typed round-trip
cargo test -p cad-ui-core session::tests::tests_param --locked

# 应用层配置表编辑 / undo / 投影
cargo test -p cad-app tests::drawing::param --locked
cargo test -p cad-app configuration_suppress --locked

# 前端本地语法 predicate
(cd apps/desktop-ui && node --test test/parameters.test.ts)

# 门禁
python3 scripts/check-file-size.py
cargo fmt --all -- --check
```

## 风险点 / 备注

- 抑制一个被其它表达式引用的参数时，`CONFIGSUPPRESS` 在提交时只做结构性整表校验；配置解析/激活/
  `-PARAMETERS` 投影会以域既有 `param.unknown_reference` 拒绝（与 `CONFIGUNSET` 暴露悬空引用
  的既有行为一致，未新增探针）。
- 配置表编辑不重算已绑定几何（既有语义）：激活配置后的几何反映需切走再切回该配置（测试按此路径
  断言几何）。
- `ParamOp` 变体新增但无 serde/schema 变化、无 `CommandId`/payload 线格式变化、无 minor 升级。
- 本 lane 未运行任何编译/测试/格式化/截图命令（按约束），所有结果待主控验证。
