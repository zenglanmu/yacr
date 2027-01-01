# Validation — Round 61 fields-cross-table（跨表 AcExpr 字段引用）

> 分支 `r61/fields-cross-table`，基于 main `fa0df1913`。本轮 lane 为并行工作树；**未运行 `cargo test` / `cargo build` / `cargo check` / `cargo clippy` / `npm`（NOT RUN，受并行轨道约束）**。已运行：`rustfmt --edition 2021 --config skip_children=true`（所有改动的 `.rs`，语法解析通过）与 python 静态门禁（见文末）。以下测试均**已编写、未运行**；结论仅为实现说明，不是运行证据。

## 语法与求值规则

- 语法（镜像 acadrust 0.7.0 `fields.rs` 的 `ExprParser::parse_table_ref`）：
  - `table(%<\_ObjIdx n>%).evaluate(<expr>)`：`expr` 是完整的 AcExpr 表达式，在目标 TABLE 的作用域内求值（该表的 A1 引用、范围、`sum`/`average`/`mean`/`count`/`min`/`max`/`product` 都可用；嵌套 `table(...)` 继续用公式字段自己的 `object_refs`）。
  - `table(%<\_ObjIdx n>%).A1`：直接读取目标表 A1 单元格。
  - `%<\_ObjId N>%` 原始句柄：具名 `NotEvaluated`（不猜句柄）。`table(...)` 无 resolver 或标记不是 `%<\_ObjIdx N>%`：`NotEvaluated`/`Unsupported` 具名。
- 目标解析：`n` 在公式字段（`FieldSpan.object_refs` / 嵌套 `FieldChild.object_refs`）中按 `index` 查 `entity`；目标必须存在且几何是 `SemanticGeometry::Table`（不要求是被选中的宿主表）。缺失/非 TABLE/越界/无记录全部是具名 unresolved（`updatefield.not_evaluated`，缓存保留），不返回 0。
- 单元格求值（`FieldTableEngine::cell_value`）：
  - 普通单元格：trim 后 `i32` 再 `f64` 解析（与上游 `cell_value` 的 plain-cell 分支一致），失败为 `Blank`（范围里跳过、直接操作数报无效，与 R57 同表一致）；单元格地址越出表格网格（如 1×1 表的 `B2`）是 `Unresolved`（具名 NotEvaluated），不是 Blank。
  - 公式单元格：`%<\_FldIdx 0>%` 模板下唯一 `AcExpr` 子字段（`is_formula_cell_row`），用同一 connector `evaluate_ac_expr` 递归求值；`Invalid` → `Blank`（上游语义），`Unresolved` → 具名 NotEvaluated 原因向上传播。
  - 环检测：`visiting` 集合键为 `(table EntityId, row, column)`，跨表 A↔B 环 → `Unresolved("circular cell reference")`；同一引擎在一次 `UPDATEFIELD` 中共享 memo/visiting，一次运行一个引擎。
- 数值类型：沿用 R57 的 `AcExprCell::Number(f64)`。跨表整数文本因此作为 `Num::Real` 参与表达式；在 TEXT 宿主（无宿主表单元格读取 → `used_cells=false`）显示为六位小数（`5.000000`），在 TABLE 单元格宿主读宿主单元格时仍用 `num_str`。这是 R57 既有 `AcExprCell` 模型的边界，不是上游 `Num::Int` 的完全复刻（见「边界」）。
- 嵌套：`%<\_FldIdx N>%` 的嵌套子字段若为 `AcExpr` 且带 `object_refs`，`evaluate_field_child_tree` 用该子字段自己的 `object_refs` 与同一个 `tables` resolver；`UPDATEFIELD` 刷新嵌套子字段缓存时同样传入引擎。

## 建模/导入

- `FieldRow` 的行结构不变；`FieldSpan` 与 `FieldChild` 各新增 `object_refs: Vec<FieldObjectRef>`（`FieldObjectRef { index: usize, entity: EntityId }`）。`FieldSpan::children`/`FieldChild::children` 递归保留。
- connector `model_field_row`：只对 `AcExpr` 字段 code 中 `table(` 操作数内的 `%<\_ObjIdx N>%`（`table_object_indices`，不会误收内联 `AcObjProp` 的 marker）查 FIELD 的 `referenced_objects` 列表；目标必须是源文档中的 `EntityType::Table`。解析出的 `(path, index, handle)` 先挂起；行安装时（`push_entity` → `install_field_row`）延迟到 `read_entities` 完成后的 `flush_field_rows`，按 `entity_by_handle` 映射为 `EntityId`；目标是块成员（`block_member_ids`）或未导入时按具名 issue 处理，不写入 `object_refs`。
- 导入诊断：`import.field_object_ref_unsupported`（一次导入聚合一条，最多 6 个样例，列出非 TABLE、列表越界、块成员、未导入等）。行仍建模（code 保留），无非 TABLE 的 `object_refs` 记录 → 求值 `NotEvaluated`。失败不改静态文本、不伪造目标。
- 导入路径未改字段的 `cached display`/`validate_against_text` 逻辑。

## 持久化（`.ymodel` minor 130）

- `tables/fields.json` 的字段对象（`fields[]`）与嵌套子字段对象（`children[]`）可带 `object_refs: [{"index": u64, "entity": u64}]`；**仅非空写出**；旧行无该键时字节不变。严格解码：必须非空数组、对象仅 `index`/`entity` 两键、`index` < `MAX_FIELD_OBJECT_REFS`(64) 且严格递增、`entity` 非 0、总数 ≤64；错误为 `Err`，不是默认。`FieldRow::with_values`/`with_values_and_children`/`reconcile_with_text` 保留 `object_refs`。
- `DocumentSnapshot::has_field_object_refs()` 递归扫描字段/嵌套子字段；`document_minor` 首选判定返回 `FORMAT_MINOR_FIELD_OBJECT_REFS = 130`；读门 `field_object_refs_gate::reject_field_object_refs_below_minor` 在最低层级先于 128 门检查，低 minor 带 `object_refs` → `unsupported_minor`（detail 含 `tables/fields.json` 与 `object_refs`）。
- `cad_domain::ymodel::FORMAT_MINOR` 128→**130**；129 由并行 `viewdetail` lane 占用（合并链 128→129→130，最终 `FORMAT_MINOR` 由主控合并决定）。`archive_two_writes_of_one_snapshot_are_byte_identical` 的 tier 描述与 28 个 `*_minor.rs` 的 `FORMAT_MINOR` 钉值同步升高到 130。

## 导出（connector `export/field.rs`）

- 直接子字段 `NewField.objects` 与嵌套子字段 `StoredField.referenced_objects` 由 `object_refs` 重建（目标实体 → 导出 `handles` 或 `block_members` 的句柄）。要求 `object_refs` 的 `index` 连续覆盖 `0..n`、每个字段 code 的 `\_ObjIdx` marker 都有记录、目标实体都已写出。
- 具名静态回退（整行写静态文本、不掉字段句柄）：无可建模引用且 code 带 `\_ObjIdx` 保留旧 `export.field_referenced_objects_not_modeled`；`export.field_object_ref_gap`（索引不连续）；`export.field_object_ref_missing`（marker 超出已存引用）；`export.field_object_ref_not_written`（目标实体未写出）。嵌套子字段同样检查。
- DXF/DWG 仅自回读（`DwgWriter` 实验性）；写出长度不保证与任意第三方实现逐字节相同。

## 主要改动文件

- `crates/cad-domain/src/{max_fields.rs, field.rs, row_round.rs, field_object_refs.rs, lib.rs}`（`FieldObjectRef`、`object_refs` 字段/JSON/校验/测试；`field_object_refs.rs` 为新拆分，避免 `row_round.rs` >1000 行）。
- `crates/cad-domain/src/ymodel/format_minor.rs`（`FORMAT_MINOR = 130`）。
- `crates/cad-connector-acadrust/src/field_table_ref.rs`（新：`AcExprTableSource`、`FieldTableEngine`、`PendingFieldObjectRefs`、marker/索引扫描、`apply_object_refs`、`parse_table_ref` 实现）。
- `crates/cad-connector-acadrust/src/{field_expr.rs, field_eval.rs, model_field.rs, dwg_read.rs, entity/push.rs, builder/new.rs, export/field.rs}`。
- `crates/cad-app/src/{app_update_field.rs, app_update_field_formula.rs}`（改用 drawing-wide `FieldTableEngine`；`app_update_field_formula.rs` 变为薄重导出）。
- `crates/cad-db/src/snapshot/has_fields.rs`；`crates/cad-store-zip/src/{minor.rs, minor/format_minor_plain.rs, read.rs, read/max_entry_bytes_gate.rs, read/field_object_refs_gate.rs}`。
- 测试：`crates/cad-connector-acadrust/src/tests/field_cross_table.rs`（新）、`crates/cad-app/src/tests/field_cross_table.rs`（新）、`crates/cad-store-zip/tests/fields_minor.rs`（追加）、`crates/cad-domain/src/field_object_refs.rs`（单测）；既有 `FieldSpan`/`FieldChild`/`AcExprContext` 字面量补字段，`evaluate_field_child_tree` 调用点补 `tables` 参数；28 个 `*_minor.rs` 与 archive 描述 tier 同步。
- 文档：`docs/compatibility.md`（Round 57/58 边界更新 + 新增 Round 61 节）。

## 测试名（已编写，NOT RUN）

connector（`crates/cad-connector-acadrust/src/tests/field_cross_table.rs`）：
- `import_models_resolved_table_object_refs_on_fields_cells_and_nested_children`
- `a_cross_table_cycle_through_two_tables_is_named_not_evaluated`
- `unresolvable_table_targets_are_import_diagnostics_and_not_evaluated`
- `missing_non_table_out_of_range_and_raw_handle_are_named_unresolved`
- `cross_table_field_objects_and_referenced_handles_roundtrip_through_dxf_and_dwg`

cad-app（`crates/cad-app/src/tests/field_cross_table.rs`）：
- `updatefield_evaluates_cross_table_acexpr_on_text_and_table_cells`
- `updatefield_cross_table_references_work_on_attdef_attribute_and_nested_children`
- `updatefield_cross_table_cycle_is_not_evaluated_and_keeps_every_cache`
- `updatefield_cross_table_unresolvable_references_are_named_not_evaluated`

cad-store-zip（`crates/cad-store-zip/tests/fields_minor.rs`）：
- `field_object_refs_are_written_at_minor_130_and_read_back`
- `nested_child_object_refs_are_written_at_minor_130_and_read_back`
- `a_lower_minor_archive_carrying_object_refs_is_refused`

cad-domain（`field_object_refs.rs` 的 `object_refs_tests`）：
- `object_refs_round_trip_are_preserved_and_strictly_decoded`

## 边界与未覆盖

- 未运行任何 cargo/npm 测试或构建：**类型检查/编译/行为均未验证**（NOT RUN）；本文件中的测试名只是编写清单，不能当作通过证据。
- 只支持 `AcExpr` 的 `table(%<\_ObjIdx n>%)`；`AcObjProp` 的 `\_ObjIdx` 仍不建模（其既有 `export.field_referenced_objects_not_modeled` 保留），`\_ObjId` 不支持。
- 只支持目标为导入后的 `TABLE` 实体且非块成员；目标在块定义内、目标被删除、目标为其他实体类型 → 导入诊断/求值 NotEvaluated。
- `FieldTableEngine` 的 memo/visiting 仅在一次求值运行内有效；不持久化依赖图，不做后台/自动刷新（`FIELDEVAL` 仍未建模）。
- 单元格值用 f64（R57 `AcExprCell`），非上游 `Num::Int` 完整复刻（显示差异见上）。
- 导出目标必须是本次导出写出到 `handles`/`block_members` 的实体；纸面空间/未写出的目标表会在导出时为该行报具名诊断并保留静态文本。
- `FORMAT_MINOR` 与 129 档的最终合并由主控处理：若 `viewdetail` lane 的 129 常量/门与本 lane 冲突，保留两者并令链条为 128→129→130；若最终不升 `FORMAT_MINOR` 到 130，则 28 个 `*_minor.rs` 的钉值、archive 描述、`minor.rs` 上界测试与 `format_minor_plain` 断言需同步回落/调整。

## 本轮已运行检查

- `rustfmt --edition 2021 --config skip_children=true` 于所有改动/新增 `.rs`：无语法错误（仅格式）。
- python 静态门禁：见主控汇总；本 lane 内运行结果以命令输出为准（未运行 cargo/npm）。
