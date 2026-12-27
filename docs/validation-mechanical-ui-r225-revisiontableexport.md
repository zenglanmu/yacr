# 机械设计域 UI / 能力复刻第 225 轮验收（2026-12-28）

本轮 1 条 lane（`revisiontableexport`）：新增 1 个扩展命令 `REVISIONTABLEEXPORT <path.csv>`，
把文档修订行按纸面 `REVISIONTABLE` 同列导出 CSV，经宿主 user-named-file 通道写出；
Drawing Tables 面板增加 1 个导出按钮；不修改图纸。

**本 lane 未运行任何 cargo test/build/check、npm test/build/tsc 或截图**；主控验证命令见 §3。

## 1. 代码改动

- **Rust 真源（cad-app）**：`app_drawing_paper_tables.rs` 新增共用派生函数
  `revision_table_rows(&[RevisionRow]) -> (&'static [&'static str], Vec<Vec<String>>)`
  （无明细两列 `REV`/`DESCRIPTION`，任一行有非空 `date`/`approved` 时四列
  `REV`/`DESCRIPTION`/`DATE`/`APPROVED`；缺失明细为空串；行序 = 文档修订行顺序）；
  纸面 `REVISIONTABLE` handler 改为调用它（行为不变），`lib.rs` 公开重导出供
  `cad-ui-core` 的 CSV 导出复用。
- **Rust 扩展命令（cad-app）**：`ExtendedCommandId::RevisionTableExport`（声明在
  `SheetListExport` 之后；`selector.rs`/`selectors_all.rs`/`requires_work_mode.rs` 同步，
  Work-only）；`extended.rs` 压缩既有文档注释保持 **998 行**；`app_dispatch.rs` 为无路径 IPC
  调用按名拒绝 `revisiontableexport.needs_path`。
- **Rust 会话（cad-ui-core）**：新 `session/revisiontable_export.rs`（125 行）：
  `parse_revisiontableexport_argument`（整段 trim、无 NUL、`.csv` 大小写不敏感）、
  `revisiontableexport.path` 拒绝、`authorize(CommandId::Extended(RevisionTableExport))`、
  `cad_app::revision_table_rows` 派生、共用 `bom_export::push_record` 做 RFC 4180 编码、
  `write_named_file`、成功后 `record_command("REVISIONTABLEEXPORT")` 与状态行。
  `point_style/argument_command.rs` 增加分派分支；`commands/argument_table.rs` 的
  `ARGUMENT_SELECTORS` 与 `commands/command_table/io.rs` 的 `COMMAND_TABLE` 同步；
  `session/mod.rs` 声明模块。
- **前端**：`argument-drawing-sheet-grammar.ts` 新增 `REVISIONTABLEEXPORT` 的 `.csv` 路径谓词
  （对象末尾、`SHEETLISTEXPORT` 之后）；`command-domains.ts` 保持不动（共享基座）；
  `catalog-mechanical.ts` 末尾追加 1 行目录（`table` 图标 / `annotate` 组）；
  `command-text.ts` 的 `CASE_PRESERVING_ARGUMENTS` 增加整段 tail 保留；
  `i18n/zh-CN.json`+`en.json` 各 +1 键；`domains/drawing/tables.ts` 新增
  `revisionTableExportCommand`/`revisionTableExportPathValid`；`DrawingTablesPanel.tsx`
  在 list export 按钮附近新增 1 个导出按钮（复用同一路径输入与唯一 `invoke('cad_command')`）。
- **测试**：cad-ui-core 新 `tests_commands/revision_table_export.rs`（360 行，7 项）；
  cad-app `tests/table_list_exports.rs` 增加无路径 IPC 精确文案断言；
  前端新 `test/revision-table-export.test.ts`（126 行）。
- **文档**：`AGENTS.md` 能力句补 `REVISIONTABLEEXPORT`；本文件。
- **无 schema / `.ymodel` minor 变更**（导出是只读操作）。

## 2. 契约（命令 / CSV / 拒绝码）

### 2.1 命令

| 命令 | 命令 ID | 模式 | 纸面表来源 |
|---|---|---|---|
| `REVISIONTABLEEXPORT <path.csv>` | `ExtendedCommandId::RevisionTableExport` | Work-only | `REVISIONTABLE`（共用 `revision_table_rows`） |

### 2.2 CSV

- UTF-8，行结束 `\r\n`，字段按 RFC 4180（含 `,` `"` `\n` `\r` 时整字段加双引号、`"` 双写）。
- 无明细表头 `REV,DESCRIPTION`，每行 `[label, description]`；
  任一行 `date` 或 `approved` 非空时表头 `REV,DESCRIPTION,DATE,APPROVED`，
  每行 `[label, description, date, approved]`，缺失明细写空串。
- 行序 = `session.revisions` 顺序；不截断（`REVISION_ROW_CAP` 由 `REVISION` 命令保证）。
- 不写表头外的说明行。
- 成功导出：写一个文件、不修改图纸（revision/实体数不变），状态行
  `"REVISIONTABLEEXPORT: wrote {bytes} bytes of CSV to {path}; the drawing was not modified"`，
  `command_log` 记录命令名。

### 2.3 稳定拒绝码 / 诊断文案（写前拒绝）

- `revisiontableexport.path: \`<text>\` has no destination path; REVISIONTABLEEXPORT needs one path ending in \`.csv\``
- `revisiontableexport.no_revisions: the document has no revision row to list; add one with REVISION ADD first`
- `unsupported-runtime: revision-table-export (this carrier has no writable filesystem)`
- `revisiontableexport.write_failed: <path>: <reason>`
- 无路径 IPC 调用（cad-app）：`revisiontableexport.needs_path: REVISIONTABLEEXPORT is a typed command-line export (\`REVISIONTABLEEXPORT <path.csv>\`); an IPC invocation carries no destination path, so nothing was written`
- Work-only：Viewer 下由既有 `requires_work_mode` 在 `authorize` 处拒绝（`PermissionDenied`）。

### 2.4 前端 / 目录 / i18n

- `ARGUMENT_COMMANDS` 326 → **327**（新键插在 `DRAWING_SHEET_ARGUMENT_COMMANDS` 的
  `SHEETLISTEXPORT` 之后、`MATEFLIP` 之前；最后一个键仍是 `WELDSYMBOL`）。
- 精确键列表测试三处插入 `"REVISIONTABLEEXPORT"`（`zoom-argument.test.ts`、
  `point-display-sysvar.test.ts`、`zoom-window-previous.test.ts`）；
  `design-table-import-command.test.ts` 计数 326 → 327。
- `i18n` 总数 11082 → **11083**（两目录）；`draw.kind` 非 hint 标签 932 → **933**
  （HINT_COUNT 752 不变）；`ui-copy-clean-batch5.test.ts` 932→933；
  `ui-copy-clean-batch10.test.ts` LABEL_COUNT 932→933，digest zh
  `78d57830…`→`4bc090e8…`、en `7b698c91…`→`fe926efe…`；`pending-copy.test.ts`/
  `detail-ellipse-panel.test.ts`/`detail-scale.test.ts`/`table-list-exports.test.ts` 11082→11083。
- 新键：`draw.kind.revisiontableexport`（导出修订表 / Export Revision Table）。
- `mechanical-catalog.test.ts` `NEW_ROWS` 45 → 46 行（末尾追加一行，`slice(-NEW_ROWS.length)`
  自动匹配）；`helpers-host-names-a.ts` `HOST_NAMES` 补 `REVISIONTABLEEXPORT`；
  `commands.test.ts` `ROUTER_REFUSED_AFFORDANCES` 保持空。
- 新扩展命令 ID 计数 **35 → 36 / 100**；`.ymodel` minor **97** 不变。

## 3. 主控验证命令（本 lane 未运行，均为 NOT RUN）

```text
cargo test -p cad-ui-core --lib revision
cargo test -p cad-ui-core --lib table_list
cargo test -p cad-app --lib revision
cargo test -p cad-app --lib table_list_exports
cargo test -p cad-ui-core --lib extended
cargo test -p cad-app --lib extended
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py && python3 scripts/test-check-file-naming.py
python3 scripts/check-command-docs.py && python3 scripts/test-check-command-docs.py
python3 scripts/check-i18n.py
python3 scripts/check-architecture.py
python3 scripts/check-fixture-manifest.py
```

## 4. 证据边界与风险

- **NOT RUN**：本 lane 只编辑文件，未运行任何测试/构建/截图；所有“应通过”判断均来自
  源码与既有测试模式对照。
- 未做 UI 像素/面板观感验证；新按钮复用 `drawing.tables.export_path` 输入与
  `drawing.tables.export_invalid` 提示，不新增 `drawing.tables.*` i18n 键。
- cad-app 的 `revision_table_rows` 是 `pub use` 的新公开 API；`cad-ui-core` 已依赖
  `cad-app`，未触发架构边界变化。
- 文件行数：`extended.rs` 998、`app_drawing_paper_tables.rs` 736、
  `tables.ts` 116、`DrawingTablesPanel.tsx` 379、`argument-drawing-sheet-grammar.ts` 47、
  `command-text.ts` 362、`catalog-mechanical.ts` 67、`mechanical-catalog.test.ts` 160、
  `argument-commands.ts` 999（未改）、`app_drawing_detail.rs` 998（未碰）、
  `mechanical-hole.test.ts` 990（未碰）、新文件 125/360/126；i18n JSON 不受 1000 行限制。
- `command-domains.ts` 未加入 mechanical 名单（`REVISIONTABLEEXPORT` 保持共享基座），
  不改插件子模块 `plugins/ai-agent`。
