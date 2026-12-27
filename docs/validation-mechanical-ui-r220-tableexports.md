# 机械设计域 UI / 能力复刻第 220 轮验收（2026-12-28）

本轮 1 条 lane（`tableexports`）：新增两个扩展命令 `MATLISTEXPORT <path.csv>` /
`SHEETLISTEXPORT <path.csv>`，把活动文档的材料清单/图纸清单按纸面表格同列导出 CSV，
经宿主 user-named-file 通道写出；Drawing Tables 面板增加两个导出按钮；不修改图纸。

**本 lane 未运行任何 cargo test/build/check、npm test/build/tsc 或截图**；主控验证命令见 §3。

## 1. 代码改动

- **Rust 真源（cad-app）**：`app_drawing_paper_tables.rs` 新增两个共用派生函数
  `sheet_list_rows(&DrawingDatabase) -> Vec<[String; 4]>` 与
  `material_list_rows(&DrawingDatabase) -> Vec<[String; 4]>`；纸面 `SHEETLIST`/`MATLIST`
  handler 改为调用它们（行为不变），`lib.rs` 公开重导出供 `cad-ui-core` 的 CSV 导出复用。
- **Rust 扩展命令（cad-app）**：`ExtendedCommandId::MatListExport`、`SheetListExport`
  （声明在 `WeldCutListExport` 之后，ALL/selector/requires_work_mode 同步，Work-only）；
  `extended.rs` 压缩既有文档注释保持 **999 行**；`app_dispatch.rs` 为无路径 IPC 调用
  按名拒绝 `matlistexport.needs_path` / `sheetlistexport.needs_path`。
- **Rust 会话（cad-ui-core）**：新 `session/matlist_export.rs`（131 行）与
  `session/sheetlist_export.rs`（133 行）：`parse_*`（整段 trim、无 NUL、`.csv`
  大小写不敏感）、`*.path` 拒绝、`authorize(CommandId::Extended(...))`、共用
  `bom_export::push_record` 做 RFC 4180 编码、`write_named_file`、成功后
  `record_command` 与状态行 `"<CMD>: wrote {bytes} bytes of CSV to {path}; the drawing
  was not modified"`。`point_style/argument_command.rs` 增加两个分派分支；
  `commands/argument_table.rs` 的 `ARGUMENT_SELECTORS` 与
  `commands/command_table/io.rs` 的 `COMMAND_TABLE` 同步。
- **前端**：`argument-drawing-sheet-grammar.ts`（45 行）新增 `MATLISTEXPORT`/
  `SHEETLISTEXPORT` 的 `.csv` 路径谓词（在 `DRAWING_SHEET_ARGUMENT_COMMANDS` 末尾）；
  `command-domains.ts` 归 mechanical；`catalog-mechanical.ts` 末尾追加两行目录
  （`table` 图标 / `annotate` 组）；`command-text.ts` 的
  `CASE_PRESERVING_ARGUMENTS` 增加两条整段 tail 保留；`i18n/zh-CN.json`+`en.json`
  各 +2 键；`domains/drawing/tables.ts` 新增 `matListExportCommand`/
  `sheetListExportCommand` 及 `*PathValid`；`DrawingTablesPanel.tsx` 新增两个导出按钮
  （复用同一路径输入与唯一 `invoke('cad_command')` 漏斗）。
- **测试**：cad-ui-core 新 `tests_commands/table_list_exports.rs`（574 行，12 项：
  matlist/sheetlist 各 6 项：语法/路径拒绝、共享行与 RFC 4180 精确 CSV、无 materials/
  无 layouts 拒绝、`unsupported-runtime`、写失败、Work-only；并断言 revision/实体数不变）；
  cad-app 新 `tests/table_list_exports.rs`（40 行，2 项：无路径 IPC 拒绝精确文案）；
  前端新 `test/table-list-exports.test.ts`（150 行）。
- **文档**：`AGENTS.md` 能力句补两个导出命令；`docs/mechanical-command-target.md`
  Tranche 131 行与 ledger（新 ID 33→35/100，能力 224→226）；本文件。
- **无 schema / `.ymodel` minor 变更**（导出是只读操作；无新恢复/持久化字段）。

## 2. 契约（命令 / CSV / 拒绝码）

### 2.1 命令

| 命令 | 命令 ID | 模式 | 纸面表来源 |
|---|---|---|---|
| `MATLISTEXPORT <path.csv>` | `ExtendedCommandId::MatListExport` | Work-only | `MATLIST`（`sheet_list_rows` 同级派生） |
| `SHEETLISTEXPORT <path.csv>` | `ExtendedCommandId::SheetListExport` | Work-only | `SHEETLIST` |

### 2.2 CSV

- UTF-8，行结束 `\r\n`，字段按 RFC 4180（含 `,` `"` `\n` `\r` 时整字段加双引号、`"` 双写）。
- `MATLISTEXPORT` 表头 `MATERIAL,COLOR,TRANSPARENCY,TEXTURE`；每行来自
  `drawing.materials()`：`material.name`、`color_hex`（`#rrggbb`）、
  `format!("{:.0}%", transparency*100.0)`、`texture.unwrap_or_default()`；
  行序 = 材料表顺序。
- `SHEETLISTEXPORT` 表头 `SHEET,NAME,ENTITIES,FORMAT`；每行来自 `drawing.layouts()`：
  1-based 序号、`layout.name`、`drawing.layout_entities(layout.id).len()`、
  `current_sheet_format(drawing, layout.id)` 的 `token()`（识别不出标准边框时为空串）；
  行序 = `drawing.layouts()` 顺序（BTreeMap → LayoutId 升序）。
- 不写表头外的说明行；不写纸面表的 `SHEET_LIST_ORDER`/`MAT_LIST_ORDER`。
- 成功导出：写一个文件、不修改图纸（revision/实体数不变），状态行报告字节数与路径，
  `command_log` 记录命令名。

### 2.3 稳定拒绝码 / 诊断文案（写前拒绝）

- `matlistexport.path: \`<text>\` has no destination path; MATLISTEXPORT needs one path ending in \`.csv\``
- `sheetlistexport.path: \`<text>\` has no destination path; SHEETLISTEXPORT needs one path ending in \`.csv\``
- `matlistexport.no_materials: no drawing is open; run MATLISTEXPORT with a document that has materials`
  与 `matlistexport.no_materials: the document has no material list; create materials with PAINT first`
- `sheetlistexport.no_sheets: no drawing is open; run SHEETLISTEXPORT with a document that has paper layouts`
  与 `sheetlistexport.no_sheets: the document has no paper layout to list`
- `unsupported-runtime: matlist-export (this carrier has no writable filesystem)`
- `unsupported-runtime: sheetlist-export (this carrier has no writable filesystem)`
- `matlistexport.write_failed: <path>: <reason>` / `sheetlistexport.write_failed: <path>: <reason>`
- 无路径 IPC 调用（cad-app）：`matlistexport.needs_path: MATLISTEXPORT is a typed command-line export (\`MATLISTEXPORT <path.csv>\`); an IPC invocation carries no destination path, so nothing was written`
  与 `sheetlistexport.needs_path: SHEETLISTEXPORT is a typed command-line export (\`SHEETLISTEXPORT <path.csv>\`); an IPC invocation carries no destination path, so nothing was written`
- Work-only：Viewer 下由既有 `requires_work_mode` 在 `authorize` 处拒绝（`PermissionDenied`）。

### 2.4 前端 / 目录 / i18n

- `ARGUMENT_COMMANDS` 324 → **326**（新键插在 `DRAWING_SHEET_ARGUMENT_COMMANDS` 的
  `SHEETFORMAT` 之后、`MATEFLIP` 之前；最后一个键仍是 `WELDSYMBOL`）。
- 精确键列表测试三处插入 `"MATLISTEXPORT", "SHEETLISTEXPORT"`（`zoom-argument.test.ts`、
  `point-display-sysvar.test.ts`、`zoom-window-previous.test.ts`）；`design-table-import-command.test.ts`
  计数 324 → 326（末键不变）。
- `i18n` 总数 11079 → **11081**（两目录）；`draw.kind` 非 hint 标签 930 → **932**
  （HINT_COUNT 752 不变）；`ui-copy-clean-batch5.test.ts` 930→932；
  `ui-copy-clean-batch10.test.ts` LABEL_COUNT 930→932，digest zh
  `0fb97f8e…`→`78d57830…`、en `cc3030e7…`→`7b698c91…`；`pending-copy.test.ts`/
  `detail-ellipse-panel.test.ts`/`detail-scale.test.ts` 11079→11081。
- 新键：`draw.kind.matlistexport`（导出材料清单 / Export Material List）、
  `draw.kind.sheetlistexport`（导出图纸清单 / Export Sheet List）。
- `mechanical-catalog.test.ts` `NEW_ROWS` 43 → 45 行（末尾追加两行，`slice(-NEW_ROWS.length)`
  自动匹配）；`helpers-host-names-a.ts` `HOST_NAMES` 补两个新主机命令名；
  `commands.test.ts` `ROUTER_REFUSED_AFFORDANCES` 保持空。
- 新扩展命令 ID 计数 **33 → 35 / 100**；能力计数 224 → **226**；`.ymodel` minor **97** 不变。

## 3. 主控验证命令（本 lane 未运行，均为 NOT RUN）

```text
cargo test -p cad-ui-core --lib matlist
cargo test -p cad-ui-core --lib sheetlist
cargo test -p cad-ui-core --lib weldcutlist
cargo test -p cad-ui-core --lib command_vocabulary
cargo test -p cad-ui-core --lib extended
cargo test -p cad-app --lib extended
cargo test -p cad-app --lib table_list_exports
cargo test -p cad-app --lib weldcutlist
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

说明：`cargo test -p cad-ui-core --lib command_vocabulary` 的计数断言走
`ExtendedCommandId::ALL.len()` 动态计算，新增两个变体后应自动一致；
`extended_vocabulary.rs` 的 `expected_work` 名单已加入两个新变体；
`the_snapunit_grammar_is_the_documented_one_and_r.rs` 的 `ARGUMENT_SELECTORS`
金表已在 `WELDCUTLISTEXPORT` 之后加入 `MATLISTEXPORT`/`SHEETLISTEXPORT`。
`cargo test -p cad-app --lib table_list_exports` 用于本轮新加的无路径 IPC 拒绝测试
（`weldcutlist` 过滤不会匹配它）。

## 4. 证据边界与风险

- **NOT RUN**：本 lane 只编辑文件，未运行任何测试/构建/截图；所有“应通过”判断均来自
  源码与既有测试模式对照。
- 未做 UI 像素/面板观感验证；两个新按钮复用 `drawing.tables.export_path` 输入与
  `drawing.tables.export_invalid` 提示，不新增 `drawing.tables.*` i18n 键。
- cad-app 的 `sheet_list_rows`/`material_list_rows` 是 `pub use` 的新公开 API；
  `cad-ui-core` 已依赖 `cad-app`，未触发架构边界变化。
- 文件行数：`extended.rs` 999、`app_drawing_paper_tables.rs` 723、`tables.ts` 101、
  `DrawingTablesPanel.tsx` 369、`argument-commands.ts` 999（未改）、
  `argument-drawing-sheet-grammar.ts` 45、`command-text.ts` 359、
  `mechanical-hole.test.ts` 996（未改）、新测试 574/40/150；i18n JSON 不受 1000 行限制。
- `plugins/ai-agent` 的命令归属镜像未改（本轮的 mechanical 归属改动只在宿主
  `command-domains.ts`；若插件镜像测试固定机械域名单需主控同步子模块）。
