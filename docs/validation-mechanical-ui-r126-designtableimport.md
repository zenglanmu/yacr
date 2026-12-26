# 第 126 轮 lane `designtableimport`：`DESIGNTABLEIMPORT <path.csv>`

> 本文件只记录本轮交付范围、契约与**未运行**的验证项。所有 `cargo test` /
> `cargo check` / `npm test` / `tsc` / 截图命令均 **NOT RUN**（由主控统一验证）。

## 1. 命令与接线

新命令 `DESIGNTABLEIMPORT <path.csv>`（`ExtendedCommandId::DesignTableImport`，
selector `"DESIGNTABLEIMPORT"`），是 r123 `DESIGNTABLEEXPORT` 的导入对偶：

| 位置 | 改动 |
|---|---|
| `crates/cad-app/src/command_id/extended.rs` | 新增 `DesignTableImport` 变体（压缩 `DesignTableExport` 的 3 行 doc 为 1 行，文件仍 999 行）；`ExtendedCommandId::ALL` 429→**430** |
| `crates/cad-app/src/command_id/extended/selectors/selector.rs` | `DesignTableImport => "DESIGNTABLEIMPORT"` |
| `crates/cad-app/src/command_id/extended/selectors_all.rs` | `ALL` 追加 `DesignTableImport` |
| `crates/cad-app/src/command_id/extended/selectors/requires_work_mode.rs` | 标记 `DesignTableImport` 为 Work-only（写配置表/覆盖；Viewer 拒绝） |
| `crates/cad-ui-core/src/session/commands/command_table/io.rs` | 表行 `("DESIGNTABLEIMPORT", CommandId::Extended(ExtendedCommandId::DesignTableImport))` |
| `crates/cad-ui-core/src/session/commands/argument_table.rs` | `ARGUMENT_SELECTORS` 追加 `"DESIGNTABLEIMPORT"` |
| `crates/cad-ui-core/src/session/point_style/argument_command.rs` | `"DESIGNTABLEIMPORT" => self.design_table_import_argument(argument, text)` |
| `crates/cad-ui-core/src/session/mod.rs` | `mod design_table_csv; mod design_table_import;` |
| `crates/cad-ui-core/src/session/design_table_csv.rs` | 新：RFC 4180 语法解析（纯函数 + `#[cfg(test)]` 单元） |
| `crates/cad-ui-core/src/session/design_table_import.rs` | 新：路径解析、`authorize`、`HostResources::read_named_file`、CSV 解析、构造 payload、`core.command(Extended(DesignTableImport), payload)`、`record_command("DESIGNTABLEIMPORT")`、状态行 |
| `crates/cad-app/src/command_payload/payload_extra/design_table_import.rs` | 新：`DesignTableImportCommand { configs: Vec<String>, rows: Vec<DesignTableImportRow { parameter, base, cells }> }` |
| `crates/cad-app/src/command_payload/payload_extra.rs` | `mod`/`pub use` |
| `crates/cad-app/src/command_payload.rs` | 新变体 `DesignTableImport(crate::DesignTableImportCommand)`（997→999 行） |
| `crates/cad-app/src/lib.rs` | 导出 `DesignTableImportCommand`/`DesignTableImportRow`；`mod app_design_table_import;` |
| `crates/cad-app/src/app_design_table_import.rs` | 新：语义校验 + 原子配置表/覆盖写入 + 活动配置重导 |
| `crates/cad-app/src/app_dispatch.rs` | Extended 分派 `DesignTableImport => self.design_table_import(session, command)?` |

授权：`SessionState::authorize` 调 `CommandId::requires_work_mode()`，导入因此与
`-PARAMETERS CONFIGNEW/CONFIGSET` 同为 Work-only；Viewer 下在**读文件之前**即
`PermissionDenied`。`DESIGNTABLEEXPORT` 仍为 Viewer-legal（只写文件、不改文档）。

## 2. 路径语法与稳定拒绝码

- `DESIGNTABLEIMPORT <path.csv>`：整段 trim 后的参数就是路径（可含空格，大小写保留），
  必须非空、不含控制字符（`char::is_control`）、扩展名 `csv`（忽略 ASCII 大小写）。
  与 `DESIGNTABLEEXPORT` 的路径尾规则一致（共享前端 `isDesignTablePathArgument`）。
- 稳定码：

| 码 | 触发 | 写入 |
|---|---|---|
| `design-table-import.path: ...` | 空/无 `.csv`/控制字符 | none |
| `unsupported-runtime: design-table-import (this host has no filesystem ...)` | `NamedFileError::Unavailable`（浏览器/无读通道） | none |
| `design-table-import.read: cannot read <path>: <reason>` | `NamedFileError::Missing/Unreadable` | none |
| `design-table-import.csv: ...` | UTF-8 错误、空文件/无记录、表头无数据行、字段数不符、未闭引号、未引号字段内含引号、闭合引号后杂字符、参数名为空、非有限十进制数 | none |
| `design-table-import.header: ...` | 首字段非 `PARAMETER`、末字段非 `BASE`、配置名为空、配置列重名 | none |
| `design-table-import.unknown_parameter: ...` | 数据行参数名不在文档基表中 | none |
| `design-table-import.duplicate_parameter: ...` | 同一参数出现多行 | none |
| `design-table-import.base: ...` | 行 `BASE` 与文档当前基值差 > 1e-9 | none |
| `design-table-import.config_name: ...` | 新配置名通过 `ParamConfig::new` 失败（空/超 128 字节；与 `CONFIGNEW` 同规则，`param.invalid_value` 细节） | none |
| `design-table-import.config_cap: ...` | 新表配置数超过 `PARAM_MAX_CONFIGS`（1024） | none |
| `design-table-import.unknown_config: ...` | payload 直接构造时出现未知配置列（防御性） | none |
| `design-table-import.applied` | 成功诊断（`CommandOutcome.diagnostics`，非错误码） | 见 §3 |

成功状态行（`set_external_status`）：
`DESIGNTABLEIMPORT: imported {rows} parameter row(s), {created} new configuration(s), across {configs} configuration column(s) from {path}`。

## 3. CSV 格式（RFC 4180）与语义

- 表头 `PARAMETER,<配置名1>,...,<配置名N>,BASE`（N 可为 0：`PARAMETER,BASE`）。
  首/末字段 trim 后精确匹配 `PARAMETER`/`BASE`；配置名 trim 后非空且不重复。
- 记录分隔 CRLF/LF/CR；文件开头 UTF-8 BOM 忽略；末尾无换行可接受；末尾空白记录忽略；
  空文件/无数据行拒绝。引号字段支持 `""` 转义、逗号、引号内换行；未引号字段含 `"` 拒绝。
- 每行字段数必须等于表头字段数。值/基值 trim 后按 `str::parse::<f64>` 且必须 `is_finite()`：
  接受导出写出的 `format!("{value}")`（`12`、`12.5`）及 `-3`、`+2`、`1e3` 等；
  拒绝表达式（`1+2`）、内嵌空白（`1 2`）、`NaN`/`inf`、空字段。
- **基值不变**：应用层用 `param::evaluate_table(drawing.parameters())`（基表求值，权威）与 CSV
  `BASE` 比较；`|csv - current| ≤ 1e-9`。不修改任何参数行表达式。注意：`DESIGNTABLEEXPORT`
  写入的 `BASE` 列来自 `param_list().rows[].value`（活动配置下的有效值）；因此当文档有活动配置时
  导出→导入可能因基值列不匹配被 `design-table-import.base` 拒绝（既有导出行为，本轮不改）。
- 参数名按文档基表名称精确匹配（CSV trim 后）。行顺序任意。
- 每个 `(配置列, 参数行)` 单元：`v` 与**基值**比较：
  - `|v - base| ≤ 1e-9` → 清除该配置对该参数的覆盖（`clear_override`；不存在则无操作）；
  - 否则 → 设置覆盖 `Expr::Num(v)`（不是表达式文本；与 `CONFIGSET` 相同的表内 `Expr` 存储）。
  - suppression、parent、description 等其它配置字段不被修改。
- 表头配置名：已存在 → 复用（不改动）；不存在 → `ParamConfig::new(name)`（parent 为 `None`、
  description 空、无 override/suppression），受 `PARAM_MAX_CONFIGS` 上限约束。
  **实际实现说明**：`ParamConfigTable` 是 `BTreeMap<String, ParamConfig>`（名称键），
  `param_list.configurations` 也按名称序报告。因此新配置落于其**名称排序位置**，不是
  “追加到表尾”；既有配置之间的相对次序不变。测试按名称序（`large, medium, small`）断言。
- **原子性**：全部校验与修改在 `drawing.param_configs().clone()` 上进行；任何错误直接返回，
  原文档不变（无 revision、无 transaction、无 ChangeSet、无 undo、无重导）。全部通过且表确有
  变化才 `next_transaction_id()` + `apply_param_config_table_with_rederive(next, active, tx, "design table import")`。
- **重导**：`apply_param_config_table_with_rederive` 在活动配置的有效表变化时，把绑定几何重导
  **同一 revision**（与 `CONFIGSET` 共享路径）；活动配置未变/非活动配置编辑不重导几何。
- **事务/undo**：与 `CONFIGNEW`/`CONFIGSET` 一致 — 配置表/覆盖无 history patch 类型，`cad-app`
  直接发布候选文档，**不 push 历史步骤**（undo 深度不变）；表随文档保存。
- 成功诊断：`CommandOutcome.diagnostics` 追加
  `code: "design-table-import.applied"`, message:
  `DESIGNTABLEIMPORT: {rows} parameter row(s), {configs} configuration column(s), {created} new configuration(s), {overrides} override change(s) applied`；
  同时保留 `apply_param_config_table_with_rederive` 的 `param.blocked`/`param.suppressed` 等诊断，
  `objects` 为被重写的实体 id，`changes` 为该次单 revision 的 `ChangeSet`。表完全一致时为 no-op
  （`changes: None`、无 revision，诊断 `design-table-import.applied` 的 `changed nothing` 文本）。
- 不修改 schema/minor。

## 4. 边界

- 只支持数值单元（不接受表达式/引用），不支持通过 CSV 删除已有配置，不支持修改基值、
  suppression、parent、description。
- 路径是单个非空 `.csv` 尾（可为含空格整段）；裸 `DESIGNTABLEIMPORT` 没有参数，按 name-only
  路径被拒绝（与 `DESIGNTABLEEXPORT` 相同）。
- 头配置顺序 = 列顺序；导出列顺序 = `param_list.configurations` 名称序，导入后新配置按名称序出现，
  再次导出会按名称序排列（测试 `designtableimport_round_trips_the_export_and_reimports_to_the_same_table`
  断言实际顺序）。
- 导出→导入在有父配置继承时不会原样保真（导出写有效值、导入把非基值存为显式覆盖）；主 fixture
  无父子关系时往返精确；`designtableimport_reuses_an_existing_configuration_and_keeps_its_parent`
  单独验证已有配置 parent 保留。

## 5. 前端 / 快照 / i18n

| 项 | 旧 | 新 |
|---|---|---|
| `apps/desktop-ui/src/commands/argument-commands.ts` | 991 行，`ARGUMENT_COMMANDS` 244 键 | 981 行，245 键（追加 `DESIGNTABLEIMPORT` 在末尾；`DESIGNTABLEEXPORT` 与新命令共用 `isDesignTablePathArgument`） |
| `apps/desktop-ui/src/commands/argument-extras-grammar.ts` | — | 新增导出 `isDesignTablePathArgument`（原 `DESIGNTABLEEXPORT` 内联谓词提取） |
| `apps/desktop-ui/src/commands/command-text.ts` | CASE_PRESERVING 含 `DESIGNTABLEEXPORT` | 加 `DESIGNTABLEIMPORT: () => true` |
| `apps/desktop-ui/src/commands/command-domains.ts` | mechanical 含 `DESIGNTABLEEXPORT` | 加 `'DESIGNTABLEIMPORT'` |
| `apps/desktop-ui/src/commands/catalog.ts` | 末行 `DESIGNTABLEEXPORT` | 追加 `{ id:'DESIGNTABLEIMPORT', labelKey:'draw.kind.designtableimport', icon:'table', group:'modify' }` |
| `apps/desktop-ui/test/helpers-host-names-a.ts` | HOST_NAMES_HEAD 含 `DESIGNTABLEEXPORT` | 加 `DESIGNTABLEIMPORT` |
| 三份 `Object.keys(ARGUMENT_COMMANDS)` 快照（`zoom-argument.test.ts` / `point-display-sysvar.test.ts` / `zoom-window-previous.test.ts`） | … `DESIGNTABLEEXPORT`, `LOFT` | 追加 `DESIGNTABLEIMPORT`（245 项） |
| `crates/cad-ui-core/i18n/{zh-CN,en}.json` | 总键 11000，`draw.kind.*`（非 `.hint`）886 | 总键 11001，`draw.kind.*` 887；`draw.kind.designtableimport`: zh `导入设计表（CSV）` / en `Import design table (CSV)` |
| `apps/desktop-ui/test/ui-copy-clean-batch5.test.ts` | 886 | 887 |
| `apps/desktop-ui/test/ui-copy-clean-batch10.test.ts` | `LABEL_COUNT = 886`，旧 digest | `LABEL_COUNT = 887`；digest（按测试同法 node 只读 JSON 重算）：zh `9e27f77541e8e1019767b8052687aad648e0216235a12d9a3b0f8748e1c521ed`，en `820716afe908ea898467cc7564bb084d5e1db8cfeb372a008125032da41d6956`（`HINT_COUNT` 752 不变） |
| `crates/cad-ui-core/src/session/tests/tests_commands/snap_grid/...rs` | ARGUMENT_SELECTORS 黄金表含 `DESIGNTABLEEXPORT` | 加 `DESIGNTABLEIMPORT` |

i18n 未新增 `.hint`（`DESIGNTABLEEXPORT` 也没有 hint）；未改 `configurations.design_table.*`。

## 6. 测试

- Rust 纯解析单元（`design_table_csv.rs`）：导出拼写/引号配置名、BOM/LF/CR/无尾换行/尾部空行、
  引号内换行、数值拼写、空文件/仅表头/字段数/缺 BASE/引号未闭/未引号引号/表达式/空值/NaN/inf 等拒绝。
- Rust 会话/应用集成（`tests_commands/design_table_import.rs`）：
  `designtableimport_typed_form_is_admitted_and_work_only`、
  `designtableimport_applies_cells_and_clears_or_sets_overrides_without_touching_the_base`、
  `designtableimport_creates_new_configurations_in_table_name_order`、
  `designtableimport_reuses_an_existing_configuration_and_keeps_its_parent`、
  `designtableimport_rederives_the_active_configuration_and_reimport_is_a_noop`、
  `designtableimport_round_trips_the_export_and_reimports_to_the_same_table`、
  `designtableimport_refuses_semantic_errors_with_zero_writes`（未知/重复参数、基值、非法配置名、
  字段数、非数值、重名配置列、未闭引号、空文件）、
  `designtableimport_refuses_an_unknown_parameter_after_a_valid_row_atomically`、
  `designtableimport_refuses_a_missing_file_and_a_carrier_without_a_filesystem`、
  `designtableimport_refuses_the_configuration_budget`（1024 配置上限）、
  `designtableimport_is_refused_in_viewer_mode`。
  fixture 使用内存 `MemoryFiles`（`read_named_file`/`write_named_file` 同一 store），参数
  `r=20 q=10 w=12.5`、配置 `large`（r=30,w=3）与 `small`（r=12,suppress q,description），
  circle 绑定 `r` 用于活动配置重导断言；undo 深度经
  `controller.application.history.get(&document_id).undo_depth()` 断言不变。
- `extended_vocabulary.rs` 的 `expected_work` matches! 列表补 `DesignTableImport`。
- 前端新测试 `apps/desktop-ui/test/design-table-import-command.test.ts`：路径语法通过/拒绝、
  245 键快照末尾、mechanical 域限制、大小写与空格保留、catalog 行与中英标签。
- 同步：`design_table_export.rs` 旧测试未改（仍应通过；导出行为未变）。

## 7. 主控验证命令（全部 NOT RUN）

```bash
# Rust 单元/契约（新增/相关）
cargo test -p cad-ui-core design_table --locked                       # NOT RUN
cargo test -p cad-ui-core design_table_csv --locked                   # NOT RUN
cargo test -p cad-ui-core designtableimport --locked                  # NOT RUN
cargo test -p cad-ui-core extended_vocabulary --locked                # NOT RUN
cargo test -p cad-ui-core command_vocabulary --locked                 # NOT RUN
cargo test -p cad-app --locked                                        # NOT RUN
# 前端
(cd apps/desktop-ui && node --test test/design-table-import-command.test.ts test/ui-copy-clean-batch5.test.ts test/ui-copy-clean-batch10.test.ts test/zoom-argument.test.ts test/point-display-sysvar.test.ts test/zoom-window-previous.test.ts)  # NOT RUN
(cd apps/desktop-ui && npm test)                                      # NOT RUN
# 门禁
python3 scripts/check-file-size.py                                    # NOT RUN
python3 scripts/check-i18n.py                                         # NOT RUN
python3 scripts/check-command-docs.py                                 # NOT RUN
cargo fmt --all -- --check                                            # NOT RUN
cargo clippy --workspace --all-targets --locked -- -D warnings        # NOT RUN
```

## 8. 需要主控/其它 lane 处理的事项

- `plugins/ai-agent` 的机械命令所有权镜像需由主控补 `DESIGNTABLEIMPORT`（本轮不改插件）。
- 本 lane 未运行任何测试/构建/类型检查；上述 “旧→新” 计数、digest 来自 node 只读 JSON 或源码
  静态核对。Rust 侧新增代码未编译，需主控编译确认（重点：`CommandPayload` 新变体的穷尽匹配、
  `DesignTableImportCommand` 导出、`requires_work_mode` 测试列表）。
- 新配置的“表尾追加”要求与实际 `BTreeMap` 名称序存储不符；本轮按实际代码名称序实现并在
  测试/文档写清（若主控要求严格表头顺序，需要另行修改 `ParamConfigTable` 数据结构，超出本轮）。
