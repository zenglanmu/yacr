# 第 123 轮机械设计域：设计表导出命令 `DESIGNTABLEEXPORT <path.csv>`

分支：`solidworks/r123-designtableexport`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r123-designtableexport`，基于 main
`dc49335f6`，含第 122 轮全部工作）。本文件只记录事实与边界。

**本 lane 的编译、测试、构建、tsc、截图与门禁脚本全部 NOT RUN**：只编辑了源码、测试与
文档，所有验证由主控统一执行。本地只额外运行过：对两个 i18n JSON 的 Python `json.load`
语法解析与键集对比（`zh-CN`/`en` 各 10995 键，键集差为空；不是 `scripts/check-i18n.py`），
以及对本 lane 修改/新增 Rust 文件运行 `rustfmt --edition 2021 --check`（纯格式检查，退出码
0；不是 `cargo fmt --all -- --check`）。

## 1. 命令与接线

新命令 `DESIGNTABLEEXPORT <path.csv>`，镜像既有 `BOMEXPORT <path.csv>` 的完整链路；不新增
schema/minor，命令不持久化，不改文档/撤销栈。

| 文件 | 改动 |
|---|---|
| `crates/cad-app/src/command_id/extended.rs` | 新变体 `ExtendedCommandId::DesignTableExport`（紧邻 `BomExport`）；为守住 1000 行上限把 4 处既有 doc 注释压成单行，文件 999 行 |
| `crates/cad-app/src/command_id/extended/selectors/selector.rs` | `Self::DesignTableExport => "DESIGNTABLEEXPORT"` |
| `crates/cad-app/src/command_id/extended/selectors_all.rs` | `Self::DesignTableExport` 加入 `ALL` |
| `crates/cad-ui-core/src/session/commands/command_table/io.rs` | `("DESIGNTABLEEXPORT", CommandId::Extended(ExtendedCommandId::DesignTableExport))` |
| `crates/cad-ui-core/src/session/commands/argument_table.rs` | `ARGUMENT_SELECTORS` 追加 `"DESIGNTABLEEXPORT"`（`BOMEXPORT` 之后） |
| `crates/cad-ui-core/src/session/point_style/argument_command.rs` | `"DESIGNTABLEEXPORT" => self.design_table_export_argument(argument, text)` |
| `crates/cad-ui-core/src/session/mod.rs` | `mod design_table_export;` |
| `crates/cad-ui-core/src/session/design_table_export.rs`（新） | 语法解析、拒绝文案、CSV 构建、宿主写文件、状态行 |
| `crates/cad-ui-core/src/session/tests/tests_commands.rs` | `mod design_table_export;` |
| `crates/cad-ui-core/src/session/tests/tests_commands/design_table_export.rs`（新） | 会话契约测试（7 例） |
| `crates/cad-ui-core/src/session/tests/tests_commands/snap_grid/the_snapunit_grammar_is_the_documented_one_and_r.rs` | `ARGUMENT_SELECTORS` golden 追加 `"DESIGNTABLEEXPORT"`（`BOMEXPORT` 之后） |
| `crates/cad-ui-core/i18n/{zh-CN,en}.json` | 成对新增 `draw.kind.designtableexport` |
| `apps/desktop-ui/src/commands/argument-commands.ts` | 末尾追加 `DESIGNTABLEEXPORT` 本地语法行（同 `BOMEXPORT` 路径规则），文件 984 行 |
| `apps/desktop-ui/src/commands/command-text.ts` | `CASE_PRESERVING_ARGUMENTS` 追加 `DESIGNTABLEEXPORT: () => true`（路径大小写/空格原样送宿主） |
| `apps/desktop-ui/src/commands/command-domains.ts` | `MECHANICAL_COMMANDS` 追加 `'DESIGNTABLEEXPORT'`（mechanical 专属） |
| `apps/desktop-ui/src/commands/catalog.ts` | 末尾追加 catalog 行 `{ id: 'DESIGNTABLEEXPORT', labelKey: 'draw.kind.designtableexport', icon: 'table', group: 'annotate' }` |
| `apps/desktop-ui/test/helpers-host-names-a.ts` | 宿主词表镜像追加 `'DESIGNTABLEEXPORT'` |
| `apps/desktop-ui/test/zoom-argument.test.ts` | `ARGUMENT_COMMANDS` 键集快照追加 `"DESIGNTABLEEXPORT"` |
| `apps/desktop-ui/test/point-display-sysvar.test.ts` | 同上 |
| `apps/desktop-ui/test/zoom-window-previous.test.ts` | 同上 |
| `apps/desktop-ui/test/design-table-export.test.ts`（新） | 前端语法/域/catalog/i18n 契约测试（3 例） |

未改：`crates/cad-app/src/command_id/ids.rs`、`capabilities.rs`（Extended 走
`ExtendedCommandId::requires_work_mode()`，新变体与 `BomExport` 同为 Viewer-legal）、
`bom_export.rs`（复用既有 `pub(super) push_record`，无需改可见性）、
`crates/cad-host`、`docs/mechanical-command-target.md` / `docs/compatibility.md` /
`AGENTS.md` 等共享台账（留给主控，避免与并行 lane 冲突）。

## 2. 语法与错误码

- 参数 = 单个 trim 后的路径 token（与 `parse_bomexport_argument` 同规则）：去掉首尾空白后
  必须非空、不含 NUL、扩展名为 `.csv`（ASCII 大小写不敏感）。路径内部可含空格。
  非法 → 写前拒绝 ``design-table-export.path: `<text.trim()>` has no destination path;
  DESIGNTABLEEXPORT needs one path ending in `.csv` ``。
- 授权：路径解析成功之后、构建 CSV 之前，
  `authorize(CommandId::Extended(ExtendedCommandId::DesignTableExport))`；失败以
  `cad_error_text` 返回（`PermissionDenied` 等原文）。与 `BOMEXPORT` 一样
  **不是 Work-only**（写文件不改文档；`extended_vocabulary` 的 Work-mode 期望表保持
  Viewer-legal）。
- 数据：`self.param_list()`（host-read，`ParamListResponse`）。Err → 原样以
  `refuse_argument(reason)` 拒绝（例如载体的 `unsupported-runtime: paramList`），不写文件。
  注意 `param_list()` 对“无文档”按既有契约返回空表（`rows: []`），因此无文档也走
  `design-table-export.no_parameters` 拒绝，而不是另一条错误。
- `rows.is_empty()` → 写前拒绝
  `design-table-export.no_parameters: there are no parameters to export`，不写文件
  （无参数时不产生只有表头的文件）。
- 写文件失败：`HostResources::write_named_file` 返回 `NamedFileError::Unavailable` →
  `unsupported-runtime: design-table-export (this carrier has no writable filesystem)`；
  其它错误 → `design-table-export.write_failed: <path>: <reason>`。
- 裸 `DESIGNTABLEEXPORT`（无参数）：与裸 `BOMEXPORT` 完全相同——命中 `COMMAND_TABLE` 的
  `CommandId::Extended`，不带参数不走 argument 漏斗；`cad-app` 的 extended 分发没有该变体
  的专属臂（`BOMEXPORT` 也没有，`WELDCUTLISTEXPORT` 才有 `needs_path` 臂），最终由
  `dispatch_extended_late` 的兜底返回未处理错误；不写任何文件。前端仍像
  `WELDCUTLISTEXPORT`/`BOMEXPORT` 一样允许裸名进入 name-only funnel
  （`requiresArgument` 未设置），语义失败由宿主返回。
- 成功：`record_command("DESIGNTABLEEXPORT")`，清 `self.error`，`set_external_status`：
  `DESIGNTABLEEXPORT: wrote {bytes} bytes of CSV to {path}; the document was not modified`。
  不开事务、不 bump revision、不写撤销、不改文档。

## 3. CSV 格式（RFC 4180）

- 表头：`PARAMETER`，随后每个命名配置名（`configurations` 顺序，即名称顺序），最后 `BASE`。
- 每个参数行（`rows` 顺序）：参数名，每个配置的有效值，基值 `row.value`。
  - 配置单元格按 `cell.name == configuration.name` 匹配；某配置在 `row.configs` 缺失（旧
    宿主答案）→ 空字段。
  - 数值格式：`format!("{}", f64)`（`Display`）。整数值无 `.0`（`12.0` → `12`），小数保留
    最短精确写法（`12.5` → `12.5`）。不带单位、不带列名/状态列。
  - 不导出 `inherited`/`overridden`/`suppressed` 状态；被抑制行写 wire 给出的值（基值，
    或基表无法求值时的 `0.0`）——不伪造有效值。
- 无命名配置：表头仅 `PARAMETER,BASE`，每行 `name,base`（仍可导出）。
- 引号：复用 `bom_export::push_record`——字段含 `,`、`"`、LF、CR 时加双引号并把 `"` 写成
  `""`；记录以 CRLF 结束；UTF-8 无 BOM。
- 例（参数 `r=20, q=10, w=12.5`，配置 `A,B` 覆盖 `r=5` 并抑制 `q`，配置 `Q"X` 覆盖
  `r=7.5`、`w=3`）：

  ```csv
  PARAMETER,"A,B","Q""X",BASE
  r,5,7.5,20
  q,10,10,10
  w,12.5,3,12.5
  ```

  （实际字节为 CRLF 行尾。）

## 4. 测试（均 NOT RUN）

`crates/cad-ui-core/src/session/tests/tests_commands/design_table_export.rs`：

1. `designtableexport_typed_form_admits_csv_paths` — `normalize_command`/
   `canonical_command_name`/`ARGUMENT_SELECTORS`/`typed_command_argument`，非 Work-only，空/
   `a.txt`/`a`/含 NUL 路径均 `design-table-export.path`。
2. `designtableexport_writes_parameters_by_configuration_and_the_base_value` — 用捕获式
   `HostResources` 断言一次写入的路径与**精确 CSV 字节**（含含逗号/引号配置名的表头转义、
   抑制行写基值、数值格式）；revision 不变；状态行含字节数与路径；command log 记录
   `DESIGNTABLEEXPORT`。
3. `designtableexport_without_named_configurations_writes_the_base_column_only` —
   `PARAMETER,BASE\r\nr,12\r\ns,12.5\r\n`。
4. `designtableexport_refuses_an_empty_parameter_table_and_a_closed_document` —
   无参数文档与无文档都拒绝 `design-table-export.no_parameters`，且不创建文件。
5. `designtableexport_uses_the_runtime_marker_without_a_filesystem` — `FakeResources`
   （trait 默认 `Unavailable`）→ `unsupported-runtime: design-table-export`，不写文件。
6. `designtableexport_maps_a_platform_write_failure` — `FailingFiles` 返回
   `NamedFileError::Unreadable("disk full")` → `design-table-export.write_failed`，且不含
   `unsupported-runtime`。
7. `designtableexport_bare_line_writes_nothing` — 裸命令 `is_err()` 且捕获的写入为空。

`apps/desktop-ui/test/design-table-export.test.ts`：

1. 前端语法（合法 `.csv` 路径、空/非 `.csv`/控制字符拒绝）、mechanical 域准入、路径大小写
   与空格经 `commandTextForHost` 原样保留、裸名 admitted。
2. `commandOwnerDomains('DESIGNTABLEEXPORT') == ['mechanical']`，其余三个域
   `command.domain` 拒绝。
3. catalog 行与中英 `draw.kind.designtableexport` 文案。

同步后的既有快照/计数：`ARGUMENT_COMMANDS` 键集（3 个快照测试）追加
`"DESIGNTABLEEXPORT"`；`ARGUMENT_SELECTORS` golden 追加同名项；`ExtendedCommandId::ALL`
428→429；`ARGUMENT_SELECTORS` 与 `COMMAND_TABLE` 各 +1；前端 `ARGUMENT_COMMANDS` 键
66→67（`expect` 于 `Object.freeze` 行计数，非测试断言）。`EXPECTED_COMMAND_COUNT`（base
`CommandId`）保持 369 不变，`EXPECTED_LEN` 由 `ExtendedCommandId::ALL.len()` 派生，自动 +1；
`every_extended_variant_has_one_table_row_and_normalizes` /
`extended_table_rows_are_exactly_the_all_set` 覆盖新变体。

## 5. 边界

- 仅导出（不导入设计表）；不修改文档、不新增 schema/minor、不写撤销栈、不触发长任务 worker。
- 不导出配置继承/覆盖/抑制状态，也不导出参数 kind/unit；只导出有效值与基值。
- 仅单 token 路径且必须 `.csv`（大小写不敏感）；无文件系统载体按稳定
  `unsupported-runtime: design-table-export` 拒绝。
- 无参数（含无文档）拒绝而非写表头。
- 未新增/修改任何 UI 面板（`DesignTable.tsx`/`design-table.*` 由并行 lane
  `designtableexportui` 负责）；本 lane 只提供命令、会话层、前端命令注册、catalog/i18n
  标签与契约测试。

## 6. 主控验证命令（全部 NOT RUN）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r123-designtableexport

# Rust 契约与编译
cargo test -p cad-ui-core design_table_export --locked
cargo test -p cad-ui-core designtableexport --locked
cargo test -p cad-ui-core command_normalization_covers_every_variant --locked
cargo test -p cad-ui-core every_extended_variant_has_one_table_row_and_normalizes --locked
cargo test -p cad-ui-core extended_table_rows_are_exactly_the_all_set --locked
cargo test -p cad-ui-core the_snapunit_grammar_is_the_documented_one_and_reuses_the_argument_machinery --locked
cargo test -p cad-ui-core --locked
cargo test -p cad-app --locked
cargo test -p cad-host --locked
cargo check -p cad-app -p cad-ui-core --all-targets --locked

# 前端
cd apps/desktop-ui
node --test test/design-table-export.test.ts \
  test/zoom-argument.test.ts test/point-display-sysvar.test.ts \
  test/zoom-window-previous.test.ts
npm test
npm run build
cd ../..

# 门禁
python3 scripts/check-i18n.py
python3 scripts/check-command-docs.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
cargo fmt --all -- --check
```

## 7. 风险点

- 所有新增/修改代码与测试都未编译未运行；若主控编译暴露类型/导入问题，优先看新测试文件
  `design_table_export.rs`（复用 `matcher`：`DrawingDatabaseBuilder::set_parameters/
  set_param_configs`、`HostResources`、`StatusMessage::ExternalText`）。
- 新测试里的配置名 `A,B` / `Q"X` 依赖 `ParamConfig::new` 只校验非空与长度；若域层收紧名称
  字符规则，该转义断言需要换用其他可转义来源（当前无）。
- 裸命令行为与 `BOMEXPORT` 相同（`dispatch_extended_late` 兜底），不是 `WELDCUTLISTEXPORT`
  那种具名 `needs_path`；若主控希望具名拒绝，需要在 `crates/cad-app/src/app_dispatch.rs`
  增加臂（本 lane 的允许文件不含该文件）。
- 前端 `CASE_PRESERVING_ARGUMENTS` 已为新命令登记路径大小写保留；既有 `BOMEXPORT` 未登记
  （既有行为，未在本 lane 改动）。
- 未改共享台账：`docs/mechanical-command-target.md` 的累计计数（任务描述中的 31→32/100）
  与 `docs/compatibility.md` / `AGENTS.md` 的命令面说明由主控补记；本 lane 只在本文档记录。
