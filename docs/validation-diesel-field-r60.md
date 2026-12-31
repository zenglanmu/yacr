# Round 60 lane `diesel-field`：`AcDiesel` 字段求值（对齐 acadrust 0.7.0 的有界 DIESEL 子集）

> 合成/契约证据；按 lane 规则**未运行 cargo/npm**，未做 AutoCAD/ODA/vendor 对照。未改 `.ymodel` minor / `FieldRow` / 命令表 / `ARGUMENT_COMMANDS` / i18n。

## 改动

- `crates/cad-connector-acadrust/src/diesel.rs`（新，842 行）：把 acadrust 0.7.0 **私有**的
  `fields::diesel_eval` / `fields::diesel_macro` / `getvar` / `edtime` / `rtos` / `angtos` /
  `weekday` 等价重实现（上游不再可达，只能照源码复刻语义；文件头注明对齐版本）。
  - 词法/求值：`$(name,arg,…)` 由配对括号定界（引号不参与切分，与上游 `split_top_commas` 一致），
    名字 trim + ASCII 小写，参数 trim、去外层 `"` 后递归求值；未闭合 `$(` 吃到文本末尾（上游扫描器行为）；
    字面 `$` 保留；`\AcDiesel ` 精确前缀才剥离（没有则整个 code 当表达式求值；`\f "…"` 不剥离/不应用，与上游
    `eval_field` 的 `AcDiesel` 分支一致）；字段入口先 trim（`normalized_code`），所以裸 `\AcDiesel ` 落到
    `\AcDiesel` 字面量路径。
  - 宏集合（与上游 0.7.0 `diesel_macro` 相同）：`if`（非零数字或非数字非空为真；惰性）、`nth`（0 基参数选择，
    越界空串）、`index`（逗号分隔串的 0 基成员；惰性）、`getvar`、`getenv`（本仓无环境源→空串，官方未定义即空）、
    `eval`（把**已求值**的参数文本再送进 DIESEL 求值器）、`substr`（1 基、按字符）、`strlen`、`upper`、`strfill`、
    `eq`（字符串）、`=` `!=` `<` `>` `<=` `>=`（f64，非数字按 0）、`and`/`or`/`xor`（i64 位运算，非数字按 0，初值同上游
    `!0`/0/0）、`+`/`-`/`*`/`/`（f64；`/` 遇 0 除数保持累计值）、`fix`（截断 i64）、`rtos`（第 3 参数精度，缺省 4）、
    `angtos`（弧度，mode 0 度/1 度分秒/2 百分度/3 弧度带 `r`/4 方位角，第 3 参数精度缺省 0，上游 `angle_text`
    的 `normalize=true` 分支，整圈归零）、`edtime`（`MM`=分钟、`MO`=月、`DD/DDD/DDDD`、`YYYY/YY`、`HH`、`SS`、
    `AM/PM`、`am/pm`、`A/P`、`a/p`、`M`、`D`、单 `H` 不补零；上游 token 最长匹配）、`time`（Julian→Unix 秒）。
  - 未知函数名**拼接已求值参数**（DIESEL 自身回退，上游同一分支）：因此上游 0.7.0 没有定义的 `lower`/`edate`
    不会凭空实现，`$(lower,ABC)` → `ABC`、`$(edate,a,b)` → `ab`（已测试并在文档写明）。
  - 输出格式：整数 `|x|<1e15` 打整数、其余 `f64` `Display`（上游 `num_str`）；`rtos` 用 `signed`（负数四舍五入为 0
    不带负号）；`edtime`/`angtos`/`rtos`/`julian_parts`/`weekday` 逐行对照上游。
  - **产品边界（上游 0.7.0 均无界，官方仅给「函数含名共 10 参数」和未公开数值的 `$(++)` 输出过长错误）**：
    表达式 ≤ **255** 字符、输出 ≤ **1024** 字符、`$(…)` 嵌套 ≤ **16** 层、每宏 ≤ **9** 参数（含名 10 项）、
    `rtos`/`angtos` 精度 ≤ **16**、单表达式宏调用 ≤ **4096**、`strfill` 输出 ≤ 1024；越界均为具名
    `Invalid`（字段入口 → `Unsupported`）。非有限算术/格式化输入（上游会打 `NaN`/`inf`）同样具名 `Invalid`。
  - 唯一语义偏差（文档写明）：上游 `$(nth,w,…)` 对被选参数的失败 `.or(Some(String::new()))` 吞成空串；
    这里越界仍为空串，但被选参数求值失败时传播其具名失败（`NotEvaluated`/`Unsupported`），不伪造空串。
  - 错误映射：`Invalid`（畸形/越界/非有限）→ `FieldEvalOutcome::Unsupported`；`Unresolved`（缺值源）→
    `FieldEvalOutcome::NotEvaluated`；两者都保留旧缓存，不写 `####`。

### `getvar` 变量映射（本仓写清；不能提供的按名 `NotEvaluated`，不猜）

| 名字（大小写不敏感，忽略前导 `*`） | 来源 | 缺失时 |
| --- | --- | --- |
| `date` | 传入 Julian 时钟，`format!("{:.6}", now + 0.5)`（上游） | — |
| `cdate` | 传入 Julian 时钟，`YYYYMMDD.HHMMSS`（上游 `julian_parts`） | — |
| `tdcreate`/`tducreate`/`tdupdate`/`tduupdate` | 解析文档路径：`header.create_date_julian`/`update_date_julian`/`universal_*_or_local()`（数值 `.6f`） | metadata 路径（无 header）→ `NotEvaluated` |
| `title`/`author`/`subject`/`keywords`/`comments` | 同名 `DocumentMetadata` 摘要属性（保留原值） | 属性缺失或空白 → `NotEvaluated`（不返回 `----`/空串猜测） |
| `customdp.<name>` | `DocumentMetadata::custom` 键大小写不敏感匹配 | 缺失/空白 → `NotEvaluated` |
| `cannoscale` | `FieldEvalSource::document_annotation_scale`（解析文档路径：`header.current_annotation_scale`） | 无/空白 → `NotEvaluated` |
| `loginname` | 本仓无登录名源（上游 `ctx.login()` 亦为 None） | `NotEvaluated` |
| `getenv <name>` | 无环境源 → 空串（官方：未定义变量返回空串；上游 `ctx.getenv(..).unwrap_or_default()`） | 不适用 |
| 其它（`ctab`、`dwgname`、`clayer`、`thickness` …） | 无来源 | `NotEvaluated`（诊断含变量名） |

注：上游 `AcVar` 摘要路径（`Title`/`Author`/…）与 DIESEL `getvar` 是两条路径；上表的 `title`/`author`/… 是本仓
把摘要属性映射为同名 DIESEL 变量的**产品映射**（任务要求），不是 AutoCAD 系统变量清单。`ctab` 需要宿主布局名，
`FieldRow` 与 `FieldEvalSource` 都不携带，故按名 `NotEvaluated`（既有 `\AcDiesel $(getvar,ctab)` 断言由
`Unsupported` 改为 `NotEvaluated`，理由即此）。

- `crates/cad-connector-acadrust/src/field_eval.rs`（947→973 行）：
  - 模块文档：从「Everything else — AcDiesel …」移除 `AcDiesel`，新增 `AcDiesel` 子集条目与 `diesel` 模块引用。
  - `#[path = "diesel.rs"] mod diesel;`。
  - `evaluate_field_code_inner` 与 `evaluate_field_code_in_document` 在 `AcExpr` 后加 `AcDiesel` 分支：
    前者交给 `diesel::evaluate_field_diesel(trimmed, metadata, now_julian, source)`，后者交给
    `diesel::evaluate_field_diesel_in_document(doc, trimmed, now_julian)`（读 `summary_info`、header 日期、
    `header.current_annotation_scale`）。无 `AcDiesel` 时原先「evaluator … not in the supported subset」的
    `Unsupported` 文案同步列出 AcDiesel 子集；`AcDiesel.N` 版本化 evaluator 仍走该拒绝（上游 `eval_field`
    也只认精确 `AcDiesel`）。
  - 既有单测 `unsupported_evaluators_are_named_not_fabricated` 中
    `\AcDiesel $(getvar,ctab)` 期望改为 `NotEvaluated(reason.contains("ctab"))`（空变量源具名，不猜）。
- `crates/cad-connector-acadrust/src/field_static.rs`：仅更新 `import.field_modeled` 两条聚合诊断文案，把
  「UPDATEFIELD evaluates the supported AcVar Date, Document summary and AnnotationScale」补为
  「…, AcExpr and AcDiesel」（无静态归类变化：`AcDiesel` 本就在 `known_evaluator` 名单中，导入侧按普通子字段
  建模为 `FieldRow` 的 `AcDiesel` span，`import.field_static`/`field_unknown` 原本就不命中它）。
- `crates/cad-connector-acadrust/src/fields_static.rs`：模块文档补 AcDiesel 子集一句。
- `crates/cad-app/src/app_update_field.rs`（735→743 行）：模块文档补 AcDiesel 解释；`updatefield.unsupported` /
  `updatefield.not_evaluated` 两条诊断文案把 AcDiesel 与缺值源示例（DIESEL getvar）列入。**求值/刷新路径无需
  新代码**：`evaluate_field_code_with_context` 走 connector 共享入口；TEXT/MTEXT、ATTDEF、TABLE cell、INSERT
  ATTRIB 本来都经同一 `evaluate_row`，`AcDiesel` 判 `Evaluated` 后照旧一条事务/一步撤销、刷新 `FieldSpan.display`
  与 `FieldRow` 缓存、`ChangeScope` 标 `TableKind::Fields`；`NotEvaluated`/`Unsupported` 走既有分支保留缓存并写
  `updatefield.not_evaluated`/`updatefield.unsupported`。
- 嵌套：`field_expr.rs` 未改；`%<\_FldIdx N>%` 操作数经 `evaluate_field_child_tree` 的 `else` 分支进
  `evaluate_field_code_inner`，`AcDiesel` 因此可作 `AcExpr` 嵌套子字段（缓存 `FieldChild.display` 随父刷新，
  `evaluate_row` 既有的 nested 刷新循环对任何 evaluator 生效）；`evaluate_field_child_tree` 对 AcDiesel 直接子字段
  同样走通。
- 导出/往返：`export/field.rs` 未改（也无需改）——`AcDiesel` 行按普通 `FieldSpan` 写 `FIELD`（`evaluator_id`/
  `code`/缓存值/`child_fields`），`entry_problem` 只拒绝 `_text`/`%<\_ObjIdx`/缺失 `\_FldIdx` 操作数，与
  `$(…)` 语法无冲突；新测试钉住 DXF/DWG 往返保留 `evaluator_id == "AcDiesel"` 与 `code`。

## 测试（新文件，均已注册）

- `crates/cad-connector-acadrust/src/tests/diesel_field.rs`（730 行，注册于 `tests/mod.rs`）：
  - `diesel_arithmetic_comparison_and_logic_match_upstream`：`+ - * /`（含 0 除数跳过、`0.1+0.2` f64 文本、
    `1/3`）、`= != < > <= >=`（非数字按 0）、`eq`（字符串）、`and/or/xor`、`fix`；期望手写自上游语义。
  - `diesel_rtos_angtos_and_edtime_follow_the_upstream_formatters`：`rtos`（精度/缺省 4/负零去号）、`angtos`
    （mode 0/1/2/3/4、整圈归一 360→0）、`edtime`（`MO` 月 vs `MM` 分钟、单 `H`、`YYYYMMDD` 怪癖、顶层逗号切分 picture 的上游行为）、`time`。
  - `diesel_string_helpers_if_nth_and_index_follow_upstream`：`strlen`/`substr`/`upper`/`strfill`/`if`/`nth`/`index`
    及未知函数拼接（`lower`/`edate`/`concat`）。
  - `diesel_if_and_nth_do_not_evaluate_the_untaken_branch`：惰性分支不触发 `$(getvar,ctab)` 失败；`nth` 选中失败参数
    传播具名失败（偏差测试）。
  - `diesel_getvar_reads_the_document_metadata_clock_and_annotation_scale`：`title`/`author`/`subject`/`keywords`/
    `comments`/`customdp.*`/`*title`/`date`/`cdate`/`getenv` 空串；`cannoscale` 取 `document_annotation_scale`
    而非视口 scale；无源时 `NotEvaluated`。
  - `diesel_getvar_names_without_a_source_are_not_evaluated_never_guessed`：`ctab`/`loginname`/`thickness`/
    `tdcreate`（metadata 路径）/空名/缺属性/空白摘要/空白 custom 全部 `NotEvaluated` 且原因含变量名。
  - `diesel_eval_re_evaluates_its_evaluated_argument_text`：标题为 `$(upper,x)` 时 `getvar` 字面返回、
    `$(eval,$(getvar,title))` → `X`。
  - `diesel_nested_macros_evaluate_and_depth_is_bounded`：嵌套
    `$(upper,$(substr,$(getvar,title),1,4))`→`PUMP`、`if`+`eq` 组合→`yes`；16 层接受、17 层 `Unsupported` 含
    `16-level bound`。
  - `diesel_expression_output_and_argument_bounds_are_named`：255 字符接受 / 256 拒绝（`255-character`）；9 参数
    接受 / 10 参数拒绝（`at most 9`）；`strfill` 1024 接受 / 1025 拒绝（`1024-character output bound`）；
    `rtos` 精度 17 拒绝（`16-digit bound`）；非有限（`1e308+1e308`、`rtos 1e999`）`non-finite`；`nth`/`index`
    非数字下标、`$(if)` 缺参数均具名。
  - `diesel_code_prefix_literal_text_quotes_and_unclosed_paren_follow_upstream`：精确前缀、双空格、`%<…>%` 包装、
    字面文本含 `$`、参数外层引号剥离、裸 `\AcDiesel` 得字面量、未闭合 `$(` 吃到结尾。
  - `document_entry_reads_header_dates_and_the_active_annotation_scale`：`evaluate_field_code_in_document` 读
    `header` 四个日期（`tducreate` 回退 local）、`cannoscale`、`title`；空摘要/空 CANNOSCALE → `NotEvaluated`。
  - `nested_diesel_child_fields_evaluate_through_the_shared_path`：`AcExpr` 的 modeled 嵌套子字段为 `AcDiesel`
    `$(+,20,1)` → 公式 `22.000000`；`evaluate_field_child_tree` 直接子字段 → `Evaluated("21")` 且缓存刷新。
  - `diesel_results_match_upstream_evaluate_code_on_the_shared_expression_set`：同一表达式集合分别交给本仓
    `evaluate_field_code` 与 acadrust 0.7.0 公开的 `acadrust::fields::evaluate_code`（其内部私有
    `diesel_eval` 的 `AcDiesel` 分支；`FieldContext` 按本仓 `getvar` 映射提供 title/author/… ）并断言输出逐字相等
    （约 75 条：算术/比较/逻辑/`if`/`nth`/`index`/字符串/`rtos`/`angtos`/`edtime`/`time`/`getvar` 映射/`getenv`/
    嵌套/未闭合 `$(`/字面量/`$(eval,…)` 重求值）——这是与上游对齐的差分证据；其余测试的期望由同一上游源码手写。
  - `diesel_field_rows_export_and_roundtrip_on_dxf_and_dwg`：合成 TEXT+`NewField("\\AcDiesel $(getvar,title)")`
    导入（`AcDiesel` 行、无 `field_static`/`field_unknown`/`field_malformed`）→ DXF/DWG 导出（`fields_written`、
    无 `export.field_*`）→ 字节读回恰一个 `evaluator_id == "AcDiesel"` 的 FIELD、`code` 与缓存值保留 → 再导入
    evaluator/code/display 相等。
  - 既有 `tests/field_nested.rs` 的 `a_nested_unsupported_operand_leaves_the_formula_unresolved` 更名/改注释为
    `a_nested_unevaluable_operand_leaves_the_formula_unresolved`（语义不变：`getvar x` 无源 → `NotEvaluated` →
    公式 unresolved，断言仍过）。
- `crates/cad-app/src/tests/diesel_field.rs`（548 行，注册于 `tests/mod.rs`）：
  - `updatefield_evaluates_acdiesel_on_text_and_mtext_in_one_undo_step`：TEXT `$(getvar,title)` → `Pump Station`、
    MTEXT `$(edtime,2452257.345,YYYY-MO-DD)` → `2001-12-13`；`FieldRow` 缓存刷新、`validate_against_text`、
    一修订、undo 回旧文本、redo 回新文本。
  - `updatefield_evaluates_acdiesel_on_attdef_table_cell_and_insert_attribute`：ATTDEF `$(+,2,3)`→`5`、TABLE cell
    `$(getvar,customdp.Project)`→`P-42`、INSERT ATTRIB `$(upper,$(getvar,author))`→`LIN`；undo 三者全回旧值。
  - `updatefield_keeps_the_cache_for_unavailable_variables_and_bounded_expressions`：`$(getvar,ctab)` →
    `updatefield.not_evaluated`（含 `ctab`）；10 参数 `$+` → `updatefield.unsupported`（含 `at most 9`）；无
    `changes`、无修订、两宿主文本保持旧缓存、含 `updatefield.unchanged`。
  - `updatefield_refreshes_a_nested_diesel_child_beside_its_acexpr_parent`：`AcExpr` 父行嵌套 `AcDiesel` 子字段 →
    文本 `22.000000`，父 `display` 与子 `children[0].display == "21"` 一并刷新。
- 其它 lane 会跑的旧测试：connector `tests::field_expr`、`tests::field_nested`、`tests::field_nested_export`、
  `tests::fields_static`、`tests::fields_export`（字段求值入口/导出未改语义，仅 `field_eval.rs` 单测 1 条期望
  按新行为更新）；cad-app `tests::field_expr_table`、`tests::field_nested`、`tests::field_nested_export`、
  `tests::field_create`、`tests::field_table_attr`。

## 验证

- **NOT RUN**：`cargo test` / `cargo check` / `cargo clippy`（lane 规则禁止运行 cargo）、`npm test`。类型/借用/测试
  失败风险由主控构建确认；尤其差分测试 `diesel_results_match_upstream_evaluate_code_on_the_shared_expression_set`
  的真实结果要等主控运行 `cargo test -p cad-connector-acadrust diesel_field` 才能确认（若某条与上游输出不等，
  应以上游为准确认偏差；其中 `$(edtime, 2452257.345, MON D, YYYY)` 两侧都应得 `Dec 13`，因为顶层逗号会切分 picture 参数，这是上游语义）。
- 已运行：`rustfmt --edition 2021 --config skip_children=true`（改动 .rs，`--check` 通过）；
  `python3 scripts/check-file-size.py` OK（9347 文件 ≤1000 行；`diesel.rs` 842、`field_eval.rs` 973、
  connector 新测试 730、app 新测试 548、`app_update_field.rs` 743）；`python3 scripts/check-file-naming.py` OK。
- **NOT RUN**：`check-architecture.py` / `check-i18n.py` / clippy / 全量门禁（本轮未改依赖/架构/命令表/i18n，
  但按 lane 规则未跑；主控合并时统一跑）。

## 边界 / 未验证

- 仅在合成 DXF/DWG（自有 acadrust reader/writer）与手工 `DrawingDatabase` 上验证；不是 AutoCAD/ODA 样本或
  真实字段对照，也不是兼容性声明。DWG 仍为实验性写出。
- 与上游对齐的差分测试走 `acadrust::fields::evaluate_code`（公开入口，命中其私有 `diesel_eval`/`diesel_macro`）；
  差分集合刻意只含**本仓与上游共享语义**的表达式（不含量词边界、非有限拒绝、`nth` 失败传播偏差、metadata
  映射缺失分支），这些差异由其它测试单独钉住。差分测试本身也**尚未运行**（lane 禁 cargo），见上。
- 官方/上游都**没有** 255/1024/16/9/16/4096 这些具体界限（上游无界；官方只声明函数含名最多 10 参数与未公开
  数值的 `$(++)` 输出过长错误）；表中数值是本仓显式产品上限，超限具名 `Unsupported`，不截断成看起来成功的文本。
- `lower`、`edate` 等上游 0.7.0 未定义的宏按 DIESEL 未知函数规则拼接参数，**没有**实现小写或日期解析。
- `getenv` 恒为空串（本仓不暴露环境变量）；`loginname`、`ctab`、`cannoscale`（无源时）及其它未映射系统变量
  恒 `NotEvaluated`；`title`/`author`/… 的映射是本仓产品映射，非 AutoCAD 系统变量表。
- 元数据路径与解析文档路径对 header 日期的可见性不同（前者无 header → `NotEvaluated`）；`evaluate_field_code`
  的 `FieldEvalSource` 无布局名，故 `ctab` 无源。
- `AcDiesel.N` 版本化 evaluator 不支持（上游 `eval_field` 也只认 `AcDiesel`）；DIESEL 的 `\f "…"` 格式尾不剥离、
  不应用（与上游一致）。
- 嵌套 `AcDiesel` 子字段只在父行 `Evaluated` 时刷新缓存（沿用 `evaluate_row` 既有规则，与 AcExpr 子树相同）；
  父失败时子缓存保持导入值。
- `docs/compatibility.md` 仅新增 Round 60 Fields 句并在 Round 55 Fields 句补注 AcDiesel 的 R60 支持；其它 lane 的
  Round 60 条目由主控汇总。
