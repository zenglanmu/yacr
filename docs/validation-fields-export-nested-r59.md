# Round 59 lane `fields-export-nested`：字段导出写出嵌套 `AcExpr` 子字段树

> 合成/契约证据；未运行 cargo（按 lane 分工），未做 AutoCAD/ODA/vendor 对照。无 `.ymodel` minor 变更（嵌套 `children` 已由 minor 125 持久化）。

## 改动

- `crates/cad-connector-acadrust/src/export/field.rs`
  - R58 只把 `FieldSpan.children` 留在模型里，导出只写直接子字段，导入→导出→再导入会丢 `AcExpr` 操作数。现导出对每个带 `children` 的直接子字段在真实 `FIELD` 对象上写出子字段树：
    - `set_text_field`/`set_table_cell_field`（沿用 R57 的 TEXT/MTEXT、ATTDEF、ATTRIB、TABLE cell 宿主/句柄链）先写 `_text` 容器与直接子字段；随后对直接子字段的每个嵌套 `FieldChild` 以 `doc.allocate_handle()` 新建 `FIELD` 对象，`owner` = 父字段句柄，`child_fields` = 子列表（`%<\_FldIdx N>%` 顺序），并 `doc.register_fields` 进字段索引与 `FIELDLIST`。递归写出任意层级（受 `MAX_FIELD_NESTING_DEPTH`/`MAX_FIELDS_PER_HOST` 约束）。
    - 每个嵌套条目写入行内保存的 `evaluator`/`code`/`format`/`evaluation_option`，并把缓存显示写入 `CellValue::text(display)`（`flags=4`、`value.format = format`）、`value_string`、`value_string_length`（UTF-16 计数），`state=59`/`evaluation_status=2`/`evaluation_error_code=0`（与 acadrust `child_field` 对已求值子字段的取值一致）；`Field.format` 与 `value.format` 同时写，使 pre-R2007 组的 `pre2007_format()` 在新旧容器里都得到同一格式串。
    - 边界（模块文档写明）：嵌套条目的 evaluator 专属辅助 child values（如 `Variable` 名称记录）不合成（空列表）；缓存值/格式/evaluator/code/child 列表完整写出，acadrust 的 `UPDATEFIELD` 从 code + `child_fields` 求值。仅我们自己的 acadrust reader/importer 读回验证。
    - 扁平行路径逐字不变：`write_nested_children` 在没有任何 `children` 时立即返回，不读写 FIELD 对象；`export.note.fields_written` 文案在无嵌套时不变（有嵌套时追加 `; N nested child field(s) ...` 后缀）。
  - 诊断（全部 `Dropped`，宿主保持静态文本；新增具名码写入模块文档）：
    - `export.field_nested_depth`：嵌套树超过 16 层（按 `validate_nested_structure` 同一遍历口径，17 层触发）；
    - `export.field_nested_count`：直接+嵌套条目超过 64；
    - `export.field_nested_invalid`：嵌套条目 evaluator/code 为空；
    - `export.field_nested_container_not_modeled`：直接/嵌套子字段使用 `_text` 容器 evaluator（R58 导入不建模嵌套 `_text`，写出后无法往返）；
    - `export.field_nested_operand_missing`：子字段 code 的 `%<\_FldIdx N>%` 没有对应建模子字段（含扁平行 code 引用但无 children —— 即 R57 的拒绝，现按缺失操作数具名）；
    - `export.field_nested_inline_operands`：直接子字段已建模 `children` 但 code 仍以内联 `%<\AcVar …>%` 写操作数（acadrust `split_operands` 会另建子 FIELD 超出建模树）；
    - `export.field_referenced_objects_not_modeled`：直接或嵌套子字段 code 含 `%<\_ObjIdx`（模型不存对象句柄；R57 只扫直接子字段，现递归扫嵌套层）；
    - `export.field_nested_attach_failed`：容器 `FIELD` 子列表与行不一一对应（防御性回滚：移除刚附加的容器，宿主只留静态文本）。
    - 原有 `export.field_invalid_row`/`field_stale`/`field_mtext_mismatch`/`field_host_*`/`field_host_unsupported` 不变。

- `crates/cad-connector-acadrust/src/tests/field_nested_export.rs`（新，注册于 `tests/mod.rs`）：
  - `nested_acexpr_fields_export_a_field_tree_and_roundtrip_on_every_host`：TEXT/MTEXT/ATTDEF/ATTRIB/TABLE cell 五类宿主同文导出 DXF+DWG；直接读回字节断言容器 `FIELD`、每层 `handle`/`owner`/`evaluator_id`/`code`/`pre2007_format`/`evaluation_option`/`value.display()`/`value_string`/`value_string_length`/`child_fields` 顺序与整棵树、FIELDLIST 含每个嵌套句柄；再导入断言 `FieldRow.fields`（含 children 结构/顺序/值）相等且 `import.field_modeled` 且无 malformed/static/unknown。嵌套树含 2 层、空缓存显示、未被 code 引用的子条目、非默认格式与 evaluation option。
  - `flat_field_rows_still_write_no_nested_children_or_extra_field_objects`：扁平行 DXF+DWG 只写 2 个 FIELD（容器+直接子字段）、FIELDLIST 2 项、直接子字段 `child_fields` 空、note 无 nested 后缀、回读无 children。
  - `unexpressible_nested_shapes_keep_static_text_and_name_their_diagnostic`：上述 10 种不可表达形状逐一断言唯一 `export.field_*` 码、`dropped>0`、`Completeness::Missing`、无 FIELD/FIELDLIST 写出、重导入无字段行且静态文本保留。
- `crates/cad-app/src/tests/field_nested_export.rs`（新，注册于 `tests/mod.rs`）：
  - `exported_nested_field_row_reimports_and_updates_a_nested_acexpr_end_to_end`：域库构造嵌套 `AcExpr` 行（Title+Author 子字段）→ connector 导出 DXF（无 `export.field_*`、note 含嵌套）→ `FormatImporter` 重导入断言子字段 code/缓存显示 → 安装进 Application + 元数据 Title=21/Author=3 → 选中 TEXT 执行 `UPDATEFIELD`：文本 `24.000000`、直接缓存与两个嵌套子字段缓存刷新（`21`/`3`）、`validate_against_text` 通过。

## 验证

- **NOT RUN**：`cargo test`/`cargo check`/`clippy`（lane 规则禁止运行 cargo）；本轮只做 `rustfmt --edition 2021 --config skip_children=true`（改动 .rs）与 python 静态门禁。
- 静态门禁：`check-file-size.py` OK（≤1000 行；`export/field.rs` 746 行、connector 新测试 918 行、app 新测试 248 行）、`check-file-naming.py` OK、`check-architecture.py` OK（42 packages）。
- 测试名（待主控构建运行）：
  - `cad-connector-acadrust`：`tests::field_nested_export::nested_acexpr_fields_export_a_field_tree_and_roundtrip_on_every_host`、`tests::field_nested_export::flat_field_rows_still_write_no_nested_children_or_extra_field_objects`、`tests::field_nested_export::unexpressible_nested_shapes_keep_static_text_and_name_their_diagnostic`
  - `cad-app`：`tests::field_nested_export::exported_nested_field_row_reimports_and_updates_a_nested_acexpr_end_to_end`

## 边界 / 未验证

- 未验证编译/测试/真实宿主运行；所有结论待主控 `cargo test -p cad-connector-acadrust field_nested_export`、`cargo test -p cad-app field_nested_export` 与 fmt/clippy 确认。
- 仅自有 acadrust 0.7.0 reader/importer 自回读；不是 AutoCAD/ODA/vendor 兼容声明。DWG 仍为实验性写回。
- 嵌套条目不合成 evaluator 专属辅助 FIELD child values（`Variable`、`ObjectPropertyId` 等）；`%<\_ObjIdx` 引用对象句柄仍不建模（具名拒绝）。
- 直接子字段 code 内联 `%<AcVar …>%` 且 `children` 为空的扁平行保持 R57 行为（交给 acadrust `split_operands`，重导入会多出 display 为空的子字段）——本轮未改扁平行行为。
- 引入新的深度分类口径与 R58 `validate_nested_structure` 一致（递归到空 children 仍检查层级），即 16 层叶条目实际被 R58 校验拒绝；导出分类按同口径报告 `export.field_nested_depth`。
- `docs/compatibility.md` 的 Round 58 嵌套句（“导出侧不写嵌套 children”）需主控在 R59 合并时更新；本轮未改共享 compatibility/AGENTS（避免与其它 lane 冲突）。
