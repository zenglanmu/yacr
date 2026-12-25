# 第 95 轮机械 UI：焊件切割清单 CSV 导出（cutlist lane）

分支：`solidworks/r95-cutlist`（基于 `main` `99929150a`）
工作树：`/home/zenglanmu/sources/rust/yacr-worktrees/r95-cutlist`

## 目标

把机械命令目标里的 “Weldment: cut-list file export” 落成真实能力：
`WELDCUTLISTEXPORT <path.csv>` 把文档派生的焊件切割清单写成 CSV，并在
Drawing Tables 面板提供真实路径输入与导出按钮。CSV 行与纸面 `WELDCUTLIST`
表格同源（`cad_app::weldment_cut_rows`），不另建一套派生。

## 命令语义

- 语法：`WELDCUTLISTEXPORT <path.csv>`。trim 后的整段余串是路径（可含空格、
  保留原大小写）；路径为空、含 NUL、或扩展名不是 `.csv`（大小写不敏感）时在写
  之前以 `weldcutlistexport.path: ...` 拒绝。
- 数据源：`cad_app::weldment_cut_rows(&session.weldment_members, &drawing)`，
  与纸面 `WELDCUTLIST`（`app_drawing_paper_tables.rs` 的 `weld_cut_list`）是同一个
  派生函数：按 `profile` 名称（或无 profile 时的 `SQUARE <size>`）分组，长度累加
  源 LINE 的 3D 长度，数量为成员数；源 LINE 缺失的成员跳过，不猜测。
- CSV：RFC 4180，字段通过 `bom_export::push_record` 共享引号逻辑（`,`、`"`、
  `\n`、`\r` 加双引号并转义 `"`），记录以 CRLF 结束，UTF-8 无 BOM。
- 列（与纸面表头及格式化一致）：

  | 列 | 来源 |
  |---|---|
  | `ITEM` | 1 起的行序号 |
  | `SECTION` | `WeldmentCutRow::section`（profile 名或 `SQUARE <size>`） |
  | `LENGTH` | `format!("{:.3}", row.length)` |
  | `QTY` | `WeldmentCutRow::quantity` |

- 行顺序：`weldment_cut_rows` 的 `BTreeMap` 顺序（按 `SECTION` 字典序），不另行
  排序。
- 写入：`self.core.resources.write_named_file(Path::new(&path), csv.as_bytes())`。
  成功后 `record_command("WELDCUTLISTEXPORT")`，状态行包含写入字节数与路径，并
  声明图纸未修改；不打开事务、不 bump revision、不写撤销。
- 权限：Work-only。`authorize(CommandId::Extended(ExtendedCommandId::WeldCutListExport))`
  在 Viewer/只读会话返回 `PermissionDenied`，且在构建 CSV / 写文件之前拒绝。
- 没有可编辑的路径对话框；目标路径是行内参数，与 `BOMEXPORT`/`TABLEEXPORT`
  相同。

## 稳定拒绝

| 条件 | 诊断 |
|---|---|
| 路径为空 / 非 `.csv` / 含 NUL | `weldcutlistexport.path: ...` |
| 没有打开文档、没有焊件成员、源线全部丢失（派生行数为 0） | `weldcutlistexport.no_cutlist: ...` |
| 当前载体没有可写文件系统（`NamedFileError::Unavailable`） | `unsupported-runtime: weld-cutlist-export (this carrier has no writable filesystem)` |
| 其它写失败 | `weldcutlistexport.write_failed: <path>: <reason>` |
| 没有路径的 IPC 调用（只有裸 selector） | `weldcutlistexport.needs_path: ...` |

## 改动清单

### 后端（cad-app / cad-ui-core）

- `crates/cad-ui-core/src/session/weldcutlist_export.rs`（新增）
  - `parse_weldcutlistexport_argument`、`weldcutlistexport_path_reason`、
    `CadSession::weldcutlist_export_argument`、`CSV` 派生与写失败映射。
- `crates/cad-ui-core/src/session/mod.rs`：注册 `mod weldcutlist_export;`。
- `crates/cad-app/src/command_id/extended.rs`：新增
  `ExtendedCommandId::WeldCutListExport`（紧邻 `BomExport`）。
- `crates/cad-app/src/command_id/extended/selectors/selector.rs`：selector
  `WELDCUTLISTEXPORT`。
- `crates/cad-app/src/command_id/extended/selectors_all.rs`：`ExtendedCommandId::ALL`
  加入新变体。
- `crates/cad-app/src/command_id/extended/selectors/requires_work_mode.rs`：
  `WeldCutListExport` 为 Work-only。
- `crates/cad-app/src/app_dispatch.rs`：裸 IPC 形式返回具名拒绝
  `weldcutlistexport.needs_path`（typed 行仍由 session 处理，不经此分支）。
- `crates/cad-ui-core/src/session/commands/command_table/io.rs`：新增
  `("WELDCUTLISTEXPORT", Extended(WeldCutListExport))` 行。
- `crates/cad-ui-core/src/session/commands/argument_table.rs`：`ARGUMENT_SELECTORS`
  加入 `WELDCUTLISTEXPORT`。
- `crates/cad-ui-core/src/session/point_style/argument_command.rs`：分发到
  `weldcutlist_export_argument`。

### 前端（apps/desktop-ui）

- `src/commands/command-domains.ts`：`MECHANICAL_COMMANDS` 加
  `WELDCUTLISTEXPORT`（机械域唯一）。
- `src/commands/argument-commands.ts`：`ARGUMENT_COMMANDS.WELDCUTLISTEXPORT`
  路径谓词（trim、非空、拒绝控制字符、`.csv` 大小写不敏感）。
- `src/commands/command-text.ts`：加入 `CASE_PRESERVING_ARGUMENTS`，保留路径大小写
  与空格。
- `src/commands/catalog.ts`：新增 catalog 条目（`draw.kind.weldcutlistexport`，
  icon `table`，group `annotate`）。
- `src/domains/drawing/tables.ts`：纯函数 `weldCutListExportPathValid`、
  `weldCutListExportCommand`。
- `src/domains/drawing/DrawingTablesPanel.tsx`：新增 CSV 路径输入 + “导出”按钮；
  Enter 同样触发；本地路径不合法时拒绝派发并显示 `drawing.tables.export_invalid`；
  合法时经既有的 `invoke('cad_command', { command })` 共享漏斗派发；宿主拒绝文本
  原样显示（`role="alert"`）。不新增 IPC、不新增 storage。
- `crates/cad-ui-core/i18n/{zh-CN,en}.json`：成对新增
  `draw.kind.weldcutlistexport` / `.hint`、
  `drawing.tables.export{,_path,_placeholder,_hint,_invalid}`。

### 测试

- `crates/cad-ui-core/src/session/tests/tests_commands/weldcutlist_export.rs`（新增）
  并在 `tests_commands.rs` 注册：
  - typed 准入（`normalize_command`、`ARGUMENT_SELECTORS`、
    `typed_command_argument`、Work-only 标志）与路径拒绝（空、非 `.csv`、无扩展名、
    NUL）；
  - 成功导出：fake resources 捕获字节，断言 CSV 与 `weldment_cut_rows` 派生一致
    （`RECT 10x20` + `SQUARE 5` 两行），revision 与 entity 数不变，状态行含字节数
    与路径，命令日志记录 `WELDCUTLISTEXPORT`；
  - 无成员 / 成员源线丢失（无行）→ `weldcutlistexport.no_cutlist`，不创建文件；
  - 无文件系统（`FakeResources`）→ `unsupported-runtime: weld-cutlist-export`；
  - 平台写失败（`NamedFileError::Unreadable("disk full")`）→
    `weldcutlistexport.write_failed`；
  - Viewer → `PermissionDenied`，不写文件；切回 Work 后同一行成功写出。
- `crates/cad-ui-core/src/session/tests/tests_commands/extended_vocabulary.rs`：
  同步 Work-only 期望表。
- `crates/cad-ui-core/src/session/tests/tests_commands/snap_grid/the_snapunit_grammar_is_the_documented_one_and_r.rs`：
  同步 `ARGUMENT_SELECTORS` 全量黄金表。
- `apps/desktop-ui/test/weldcutlist-export.test.ts`（新增）：路径构造/本地校验、
  `ARGUMENT_COMMANDS` 与大小写保留、机械域准入、catalog/i18n 双目录、面板接线、
  无第二 IPC/storage、改动文件行数上限。
- `apps/desktop-ui/test/drawing-tables-panel.test.ts`：追加导出入口的既有事实断言。
- `apps/desktop-ui/test/{zoom-argument,point-display-sysvar,zoom-window-previous}.test.ts`：
  同步 `Object.keys(ARGUMENT_COMMANDS)` 全量 deepEqual 列表。
- `apps/desktop-ui/test/helpers-host-names-a.ts`：镜像 vocabulary 加
  `WELDCUTLISTEXPORT`。

## 证据边界

- 本 lane **只编辑源码、测试与文档**；所有编译、格式化检查、测试、UI 渲染/截图
  均为 **NOT RUN**，由主控统一执行。
- `unsupported-runtime: weld-cutlist-export` 行为由 fake resources 的单元测试契约
  覆盖设计，但本轮未运行，不能宣称已通过。
- 其它载体（Web 只读查看器、Android、Windows、macOS）的运行时文件系统/路径行为
  **NOT VERIFIED**；共享层契约只覆盖 session 层的诊断映射。
- 真实对话框、非 ASCII 路径的字体/编码显示、浏览器下载/FSA 路径均不在本轮范围；
  `dom-canvas` 只读查看器没有编辑/导出路由，不能走此命令。
- 未运行真实 UI 渲染，面板的视觉布局/像素证据 **NOT VERIFIED**；Node 测试仅源码
  结构断言与纯函数断言。
- 共享台账（`docs/mechanical-command-target.md`、`docs/compatibility.md`、
  `AGENTS.md`）未在本 lane 修改，避免与并行 lane 冲突；主控可按需补记本轮
  `WELDCUTLISTEXPORT` 增量。

## 供主控运行的验证命令

```bash
# Rust 契约
cargo test -p cad-ui-core weldcutlistexport --locked
cargo test -p cad-ui-core command_normalization_covers_every_variant --locked
cargo test -p cad-ui-core every_extended_variant_has_one_table_row_and_normalizes --locked
cargo test -p cad-ui-core extended_table_rows_are_exactly_the_all_set --locked
cargo test -p cad-ui-core the_snapunit_grammar_is_the_documented_one_and_reuses_the_argument_machinery --locked
cargo check -p cad-ui-core --all-targets --locked
cargo check -p cad-app --all-targets --locked

# 前端契约 / 全量
cd apps/desktop-ui
node --test test/weldcutlist-export.test.ts test/drawing-tables-panel.test.ts \
  test/zoom-argument.test.ts test/point-display-sysvar.test.ts test/zoom-window-previous.test.ts
npm test
npm run build

# 门禁
cd ../..
python3 scripts/check-i18n.py
python3 scripts/check-command-docs.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
cargo fmt --all -- --check
```

## 风险 / 不确定点

- 本 lane 不能编译；新增的 `ExtendedCommandId` 穷举位置按 `BomExport` 的 grep 结果
  逐一处理（`selector`、`ALL`、`requires_work_mode`、`command_table`、
  `argument_command`、`command_vocabulary` 计数、`extended_vocabulary` 期望表、
  `snap_grid` 黄金表）。若 CI 暴露遗漏的穷举 `match`，优先在该处补
  `WeldCutListExport`。
- `WeldCutListExport` 按任务要求为 Work-only；这与 `BOMEXPORT`（Viewer-legal）不同，
  因此 `extended_vocabulary.rs` 的 `expected_work` 表已显式加入该变体。
- CSV 列采用与纸面表完全一致的 `ITEM,SECTION,LENGTH,QTY`（不是任务示例中的
  `ITEM,PART,LENGTH,QUANTITY`），以保证“同源、不另造一套”；若主控要求导出契约
  用 `PART/QUANTITY` 命名，需要同时改纸面表或明确允许两套列名。
- 裸 `WELDCUTLISTEXPORT` IPC 的具名拒绝是本 lane 额外补的（BOMEXPORT 没有这条），
  不影响 typed 行；若主控不希望扩大 app_dispatch 改动，可单独回退该分支及注释，
  但会回落到 `unhandled extended command`。
- 未修改共享文档台账；`docs/mechanical-command-target.md` 的 100 命令进度不计入
  本轮 +1，待主控合并时确认。
