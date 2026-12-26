# 第 109 轮机械设计域：配置特定参数覆盖（ConfigSet / ConfigUnset 原语）

全部验证 **NOT RUN**（本 lane 只编辑源码、测试与文档，由主控统一运行）。

## 语法与语义

- 新增 `-PARAMETERS CONFIGSET <config> <target> <expr>`：为已存在配置写入一条参数覆盖
  （`tables/configurations.json` 行的稀疏 `overrides`）。
  - `<config>` 是单个 token（带空格名称用双引号），大小写不敏感选项名；空引号 / 控制字符由语法拒绝。
  - `<target>` 与 `SET` 完全相同：先按当前文档参数表精确匹配名称解析为 seq，正整数按 seq，
    其余保持 `ParamTarget::Name`，由会话以 `param.unknown_name` 拒绝；不存在的正整数 seq
    由应用层以 `param.unknown_reference` 拒绝。
  - `<expr>` 沿用 `SET`/`NEW` 的同一算术表达式语法 `parse_expression`（数字、参数名、`pi`、
    `+ - * / ^`、括号）；非法表达式是语法拒绝（会话映射为 `unsupported CAD command`），
    表达式内未知参数名是 `param.unknown_reference`。
- 新增 `-PARAMETERS CONFIGUNSET <config> <target>`：移除该配置对该参数的覆盖；必须恰好两个操作数
  （配置名与目标）。
- 未知配置：应用层 `param_config_edit` 以 `param.unknown_config` 拒绝
  （消息 `configuration "<name>" does not exist`，与 `CONFIGDESC`/`CONFIGDELETE` 一致）。
- 未知参数：未知名称 → `param.unknown_name`（与 `SET` 一致）；未知 seq → `param.unknown_reference`。
- 表达式校验：
  - `ParamConfig::set_override` 只校验表达式 shape（`Expr::validate_shape`）。
  - `apply_param_config_table` 只做整表 `ParamConfigTable::validate`（覆盖 seq 必须存在于基表、
    表达式 shape、父配置存在/无环、active 存在），**不含 kind 校验**。
  - 因此 `CONFIGSET` 在 `param_config_edit` 内用「基表 + 替换行」的探针 `ParamTable` 调用
    `evaluate_table`：kind 不匹配 → `param.unit_mismatch`；悬空引用 → `param.unknown_reference`；
    自引用/环 → `param.cycle`。全部在提交前拒绝，revision/配置表/undo 深度不变。
  - 说明：`apply_param_config_table` 直接调用者仍不会得到 kind 校验（保持既有语义未改），
    只有新的 `CONFIGSET` 命令行/`ParamOp::ConfigSet` 路径在应用层做该检查。
- `CONFIGUNSET`：配置存在且基表存在该 seq 时，调用新增的
  `ParamConfig::clear_override(seq) -> bool` 删除 `overrides` 表项；本来没有覆盖时 `next == current`
  → `unchanged_outcome("PARAM configunset: nothing to change")`（`CommandOutcome.changes == None`，
  诊断码 `param.unchanged`，不 bump revision）；域层 `clear_override` 对不存在的 seq 返回 `false`
  （no-op），是否有该基表行由表级/应用层校验。
- 子配置继承（既有 `resolve_active` 语义，未改）：
  - 父配置有 override、子配置无 → 激活子配置求值继承父值（`status.overridden`，值来自父）；
  - `CONFIGSET` 写子配置覆盖父；
  - `CONFIGUNSET` 子配置 → 回到继承父值。
- 表达式/参数求值：复用既有 `evaluate_table` / `resolve_active` / `apply_slot`，未新增第二套语法。

## 存储（`tables/configurations.json`，**minor 9 不变**）

- `overrides` 字段与 `ParamConfig.overrides` 既有形状未改；**不改 schema、不升 minor**。
- 写路径：`ParamOp::ConfigSet/ConfigUnset` → `param_config_edit` clone `drawing.param_configs()`
  → 修改 → 调 `DrawingDatabase::apply_param_config_table`；再一次 revision、ChangeSet 只标记
  `TableKind::Configurations`（无对象变化、无 shard/header）。
- **不进撤销**：没有 configuration-table history patch 类型；与 `CONFIGNEW/CONFIGRENAME/
  CONFIGDELETE/CONFIGDESC` 相同，`param_config_edit` 直接发布 candidate、不 push history，
  `undo_depth` 不变。
- `ParamOp` 新变体（`crates/cad-app/src/command_payload/payload_extra/param.rs`）：
  `ConfigSet { name: String, seq: ParamSeq, expr: Expr }`、`ConfigUnset { name: String, seq: ParamSeq }`；
  `label()` 补 `configset` / `configunset`；`plan()` 的配置表 invariant 分支补全；不新增 `CommandId`。
- 注意：配置表编辑本身不重算绑定几何（`apply_param_config_table` 既有语义）。若被编辑的配置
  正是 active，或其是 active 配置的祖先，`param_values()`/`param_list` 的 `rows[].value` 已反映新
  覆盖，但已绑定几何仍保持旧值；下一次「改变选择」的激活（切到基础表再切回该配置）才重算。
  本轮测试按此先切基础表再激活的路径断言几何。

## 读取端投影（既有通道，无新读取通道）

- `cad_param_list`（`crates/cad-host/src/param.rs` → `crates/cad-ui-core/src/param.rs`）已投影：
  - `configurations[].overrides` 是**数量**（`usize`，配置自身覆盖条数），不是 seq→expr 列表；
  - 激活配置后 `rows[].status` 为 `overridden`，`rows[].value` 为覆盖求值。
- 测试断言：`CONFIGSET` 后 `session.param_list().configurations[..].overrides` 计数 +1；
  `CONFIGUNSET` 后计数回退；激活配置 `rows[].value` / 派生圆半径反映覆盖值。

## 前端本地准入

- `apps/desktop-ui/src/commands/argument-extras-grammar.ts` 的 `isDashParametersArgument`：
  - `CONFIGSET` 需要 ≥4 个 token（config/target/expr，表达式可多 token）；
  - `CONFIGUNSET` 恰好 3 个 token；
  - 控制字符仍整行拒绝；`CONFIGDESC` 的原始 tail 特例保持不变。
- 无新命令 id / 命令名 / IPC 通道；`-PARAMETERS` 的 help/hint 不列举选项（`crates/cad-ui-core/i18n/*.json`
  无 `CONFIGNEW/CONFIGDESC/CONFIGSET` 文案），故 **i18n 未改**。

## 测试新增/更新（源码，未运行）

- `crates/cad-domain/src/param/config.rs`：
  - 新增 `ParamConfig::clear_override(&mut self, seq) -> bool`（删除 overrides 表项，返回是否存在；
    不存在为 no-op；既有 API 语义未改）。
- `crates/cad-domain/src/param/config/tests.rs`：
  - `clearing_an_override_removes_it_and_returns_to_the_base_value`：清除后 `resolve_active`
    回到基值/`status.inherited`，其它覆盖保留，重复清除返回 `false`；
  - `clearing_an_unknown_sequence_is_a_no_op`。
- `crates/cad-ui-core/src/session/commands/param_arguments/dash_parameters_selector.rs`：
  - `DashParametersOps::ConfigSet { name, target, expr }` / `ConfigUnset { name, target }`；
  - 解析 `CONFIGSET` / `CONFIGUNSET`（大小写不敏感、引号配置名、名称/seq target、未知名称保持
    `ParamTarget::Name`、控制字符与缺/多操作数拒绝、表达式复用 `parse_expression`）；
  - 空参数/未知选项错误提示与 `invalid_dash_parameters_argument_reason` 补列两个新形式。
- `crates/cad-ui-core/src/session/param.rs`：`DashParametersOps::ConfigSet/ConfigUnset` →
  `ParamOp::ConfigSet/ConfigUnset`（`param_target_seq` 同 `SET` 解析路径）。
- `crates/cad-ui-core/src/session/tests/tests_param/circle.rs`：
  - `the_configuration_override_grammar_parses_config_names_targets_and_expressions`
    （含 `CONFIGSET Base radius 10` 名称解析、`configset "Wide wall" 2 q * 2` 引号+seq）；
  - `the_configuration_override_grammar_refuses_missing_and_extra_operands`（缺参/多参/非法 expr 码）；
  - `the_typed_configset_and_configunset_round_trip_and_project_overrides`
    （name/seq 写入、`overrides` 计数 1→2→1、`rows[].value` 覆盖生效、重复 `CONFIGUNSET` 无 revision）；
  - `a_configuration_override_child_inherits_parent_and_unset_returns_to_it`
    （父→子继承值 5、子覆盖 9、子 unset 回父 5，并断言绑定圆半径几何）；
  - `the_typed_configset_refuses_unknown_names_and_kind_mismatches`
    （未知配置 `param.unknown_config`、未知名 `param.unknown_name`、未知 seq
    `param.unknown_reference`、非整数 target `param.unknown_name`、非法 expr 语法拒绝、
    角度→长度 `param.unit_mismatch`、自引用 `param.cycle`，全部零写入）。
- `crates/cad-app/src/command_payload/payload_extra/param.rs`：两个新变体 + 文档（无 undo 步）。
- `crates/cad-app/src/app_drawing/param_command/param_command_2.rs`：
  - `param_command` 派发新变体到 `param_config_edit`；
  - `param_config_edit` 实现 `ConfigSet`（存在性/未知配置/未知 seq + 探针 kind/引用/环校验）与
    `ConfigUnset`（未知配置/未知 seq + `clear_override`）；
  - `label()` / `plan()` 补全；文档说明覆盖编辑的几何重算时机。
- `crates/cad-db/src/drawing/param/apply_config_table.rs`：仅文档补充覆盖编辑与几何重算时机，
  行为/校验/schema 未改。
- 新增 `crates/cad-app/src/tests/drawing/param/param_config_set.rs`（在 `drawing/param.rs` 注册）：
  - `configuration_set_writes_an_override_without_an_undo_step`
    （overrides 写入、revision+1、ChangeSet scope 仅 `TableKind::Configurations` 无 shard/header、
    undo 深度 0、激活后圆半径 12）；
  - `configuration_unset_removes_the_override_and_is_a_no_op_when_absent`
    （移除后 overrides 空、重复 unset `param.unchanged` 无 revision、未知配置/seq 拒绝零写入）；
  - `a_child_override_wins_over_the_parent_and_unset_returns_to_inheritance`
    （子继承父 5 → 子覆盖 9 → 子 unset 回父 5，切基础表再激活后断言几何）；
  - `configuration_set_refuses_unknown_names_and_invalid_expressions_without_writes`
    （未知配置/未知 seq/角度→长度 `param.unit_mismatch`/未知引用/自引用 `param.cycle`，
    revision 与配置表原覆盖均不变、undo 深度 0）。
- `apps/desktop-ui/test/parameters.test.ts`：
  - “the typed -PARAMETERS shape admits the configuration forms” 新增 `CONFIGSET`/`CONFIGUNSET`
    准入用例（引号配置名、多 token 表达式）与拒绝用例（缺参、`CONFIGSET Base radius`、
    `CONFIGUNSET Base radius extra`、控制字符换行）。

## 主控验证命令（全部 NOT RUN）

```bash
cargo test -p cad-domain param::config --locked
cargo test -p cad-app param_config_set --locked
cargo test -p cad-app param_configuration --locked
cargo test -p cad-ui-core the_configuration_override_grammar --locked
cargo test -p cad-ui-core the_typed_configset --locked
cargo test -p cad-ui-core a_configuration_override_child --locked
cargo test -p cad-host param_list --locked
(cd apps/desktop-ui && node --test test/parameters.test.ts)
python3 scripts/check-file-size.py
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
cargo fmt --all -- --check
```

## 边界与证据

- 本 lane **未运行**任何 `cargo test`/`build`/`check`、`npm test`/`build`、`tsc` 或截图命令；
  以上测试与门禁全部为 **NOT RUN**，由主控执行。
- 未改依赖、未加 Cargo patch；未新增 `CommandId`，`crates/cad-app/src/command_id/ids.rs` 与
  `crates/cad-app/src/command_payload.rs` 未改；`tables/configurations.json` schema/minor 未改。
- 覆盖只能经命令行（`-PARAMETERS CONFIGSET/CONFIGUNSET`）或既有 `PARAM` payload 写入；
  没有 Design Table 电子表格 UI，也没有新的前端 builder/面板入口。
- 表达式解析完全沿用既有 `-PARAMETERS` 语法与域求值；不支持函数名（`sqrt`/`if`）出现在 typed 行。
- 配置表编辑（含覆盖编辑）按既有约定不进撤销；活动配置/祖先配置的覆盖编辑后，绑定几何需下一次
  选择变化（切走再切回）才重算，`param_list` 值则即时反映配置表求值。
- 未验证 UI 视觉/真机/性能；本文件只登记纯源码契约与合成测试（源码级断言，未编译运行）。
