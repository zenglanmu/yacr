# 机械设计域第 103 轮：修订表 DATE / APPROVED 列（lane `revisioncols`）

日期：2026-12-26。分支：`solidworks/r103-revisioncols`（基于 main `197da22bc`，含第 102 轮全部工作）。
**本 lane 未运行任何构建、测试、类型检查或截图命令；下述验证全部为 NOT RUN**，由主控统一执行。

## 1. 语法与歧义规则

`REVISION ADD <description> [DATE <date>] [APPROVED <name>]`（`DELETE` / `CLEAR` 不变）。

- 从 `ADD` 余下文本末尾反复剥离至多一组 `DATE <token>` 与一组 `APPROVED <token>`：
  关键字大小写不敏感，顺序任意（`DATE` 在前或 `APPROVED` 在前均可）。
- 只有“末尾一对 token 中，倒数第二个 token 恰为尚未使用的关键字、最后一个 token 是值”
  才剥离。其余文本全部作为描述（保留大小写与内部空格，仅 trim 首尾）。
  因此：
  - `REVISION ADD MOVE DATE` → 描述为 `MOVE DATE`，date 为空（末尾对是 `MOVE DATE`，
    前一 token 不是关键字）；
  - `REVISION ADD desc DATE 2026-01-01` → 描述 `desc`，date `2026-01-01`；
  - 同一个关键字出现两次时只剥末尾一组，较早的同名对留在描述中。
- 剥离后描述为空（如 `REVISION ADD DATE 2026-01-15`）→ 会话拒绝
  `drawing.revision_description`（原“需要描述”拒绝码不变）。
- 值必须是单个 token（由空白切分）；句中值含控制字符时会话按名拒绝
  `drawing.revision_date` / `drawing.revision_approved`；描述中的控制字符仍是
  `drawing.revision_description`。
- 语法层只做 token 形状、空描述与控制字符；长度（≤32 UTF-8 字节）、空白/控制字符校验与
  语义拒绝在宿主（`drawing.revision_date` / `drawing.revision_approved`）。
- 前端本地语法镜像在 `apps/desktop-ui/src/commands/argument-extras-grammar.ts`
  的 `isRevisionArgument`（`argument-commands.ts` 的 `REVISION.parse` 引用它）。

## 2. 持久化与 `.ymodel` minor 84

- `RevisionRow`（`crates/cad-app/src/app_drawing_revisions.rs`）新增
  `pub date: String` / `pub approved: String`；默认空串。
  `to_json` 只写非空的 `"date"` / `"approved"` 键；`from_json` 缺键 = 空串，
  未知键保持 `drawing.revision_row`，非字符串 / 超长 / 控制字符 / 含空白一律
  `drawing.revision_row`。
- `RevisionInput`（`crates/cad-app/src/command_payload/payload_extra/revision.rs`）新增
  `pub date: Option<String>` / `pub approved: Option<String>`；没有新增 CommandId 或
  CommandPayload 变体（`command_id/ids.rs`、`command_payload.rs` 不变）。
- 宿主校验（ADD）：`trim` 后为空视为未提供；非空则要求单 token、无空白/控制字符、
  长度 ≤ `REVISION_DETAIL_MAX_BYTES = 32` 个 UTF-8 字节；date 失败 →
  `drawing.revision_date`，approved 失败 → `drawing.revision_approved`。
- minor 档位：
  - `crates/cad-db/src/snapshot/drawing_revisions_tier.rs` 新增
    `DocumentSnapshot::has_revision_details()`：`tables/drawing-revisions.json`
    任一行有非空 `date` 或 `approved` 字符串。
  - `crates/cad-store-zip/src/minor/format_minor_plain.rs` 新增
    `FORMAT_MINOR_REVISION_DETAILS = 84`；`document_minor` **最先**判断
    `has_revision_details() → 84`，其后才是 symmetric mate 83、config descriptions 82、
    construction 81、revision rows 80……
  - 链式编译期断言：`FORMAT_MINOR_MATE_SYMMETRIC + 1 == FORMAT_MINOR_REVISION_DETAILS`；
    `minor.rs` 的顶部档位单元测试改为断言 `FORMAT_MINOR_REVISION_DETAILS == FORMAT_MINOR`。
  - `crates/cad-store-zip/src/read/max_entry_bytes.rs` 读 gate：
    `minor < 84 && has_revision_details()` → `ymodel.unsupported_minor`。
  - `crates/cad-domain/src/ymodel/mod.rs`：`FORMAT_MINOR` 83 → **84** 并补文档段。
  - `crates/cad-store-zip/tests/archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs`
    的 `FORMAT_MINOR` 固定断言更新为 84，描述串补 “the revision date/approved details to 84”。
- 只有 revisions 而无 details 仍写 minor 80（`drawing_revisions_minor.rs` 现有断言不变）；
  无 revisions 的普通文档仍是 minor 4。
- `CadRevisionStatus`（`crates/cad-ui-core/src/session/status_revisions.rs`，
  camelCase serde）新增 `date` / `approved` 字符串；快照投影
  （`session/snapshot/drawing_status.rs`）逐行克隆。
- 前端 `CadRevisionStatus`（`apps/desktop-ui/src/cad/drawing-status.ts`）新增可选
  `readonly date?: string; readonly approved?: string;`（旧宿主缺键视为空）；
  `isRevisionRow` / `isRevisions` 同步校验：缺省允许，空串允许，非空必须无空白/控制字符且
  UTF-8 字节数 ≤ 32。

## 3. 修订表（纸面）列规则

`crates/cad-app/src/app_drawing_paper_tables.rs` 的 `REVISIONTABLE`（`REVISION_TABLE_ORDER = 940`）：

- **任一行**有非空 `date` 或 `approved` → 写 4 列：
  `REV` / `DESCRIPTION` / `DATE` / `APPROVED`；列宽 `[20.0, 120.0, 24.0, 24.0]`
  （总宽 188 mm ≤ 既有 `MAX_WIDTH = 400 mm` 上限）。
- 所有行都没有 date/approved → 保持原有 2 列 `REV` / `DESCRIPTION`，列宽 `[20.0, 120.0]`，
  既有测试输出不变。
- 缺的 date/approved 单元格写**空字符串 TEXT 实体**（与 `BIMTABLE` 的空单元格惯例一致，
  不跳过分格/列）；每行缺失一个细节即多一个空 TEXT。
- 重跑只替换 940 带、一次事务/一步撤销、空修订集 `drawing.revisions_empty` 拒绝、
  `drawing.no_sheet` / `drawing.tables.coordinates` / `drawing.tables.width` 行为均沿用
  `write_table`，未改变。
- 表中写入的是**快照**；之后的 `REVISION` 编辑不改写已插入纸面表（本切片仍无关联更新）。

## 4. 拒绝码汇总

| 场景 | 稳定码 |
|---|---|
| `REVISION` 动作/参数形状、`DELETE` 标签形状、`CLEAR` 多余词 | `drawing.revision_argument` |
| `ADD` 描述为空 / 描述含控制字符（语法层与宿主） | `drawing.revision_description` |
| 语法层 date 值含控制字符；宿主 date 非法（空白/控制/超 32 字节） | `drawing.revision_date` |
| 语法层 approved 值含控制字符；宿主 approved 非法 | `drawing.revision_approved` |
| 持久化行形状/未知键/类型/长度/控制字符非法 | `drawing.revision_row` |
| 行数上限 | `drawing.revision.cap` |
| 未知 DELETE 标签/非法标签 | `drawing.revision_label` |
| 空修订集写表 | `drawing.revisions_empty` |
| 旧 minor 归档携带 details | `ymodel.unsupported_minor` |

## 5. Drawing Tables 面板（前端）

- `apps/desktop-ui/src/domains/drawing/revisions.ts`：
  - `revisionAddCommand(description, date = '', approved = '')`：描述空/含控制字符 → `null`；
    date/approved `trim` 后空则省略；非空校验单 token、无空白/控制字符、UTF-8 字节 ≤32
    （前端与宿主字节口径一致，宿主仍为权威）；命令按 `DATE` 再 `APPROVED` 顺序附加。
  - 新增 `isRevisionDetailValid` 与 `revisionAddError`（返回本地 i18n 错误键：
    `drawing.revisions.invalid_description` / `invalid_date` / `invalid_approved` 或 `null`）。
- `apps/desktop-ui/src/domains/drawing/DrawingTablesPanel.tsx`：
  - 添加区新增两个输入：“修订日期”（`drawing.revisions.date` /
    `drawing.revisions.date_placeholder`）与“批准人”（`drawing.revisions.approved` /
    `drawing.revisions.approved_placeholder`），默认空；Enter 与按钮共用 `addRevision`。
  - 本地校验失败经 `runRevision(null, 错误键)` 显示错误，**不派发**；宿主拒绝原文仍显示在
    `role="alert"` 区。成功添加后清空描述、日期、批准人三个输入。
  - 修订行列表显示 `label` + `description`，非空时追加 `date` / `approved`（`sw-tree__meta`）。
  - 仍只有一处 `invoke('cad_command', { command })`；无新命令字面量以外的新 IPC。
- i18n 双目录（`crates/cad-ui-core/i18n/{zh-CN,en}.json`）成对新增：
  `drawing.revisions.date`、`.date_placeholder`、`.approved`、`.approved_placeholder`、
  `.invalid_date`、`.invalid_approved`；`drawing.revisions.hint` 改为提及可选日期/批准人。
  JSON 已用 python3 解析并断言两目录键集一致（`keys equal: 10832`）。

## 6. 测试变更（均 NOT RUN）

- `crates/cad-ui-core/src/session/tests/tests_commands/revision_arguments.rs`：
  新增 `revision_add_keeps_trailing_date_and_approval_pairs`（两种顺序、大小写、`MOVE DATE` 边界、
  空描述拒绝、值控制字符按名拒绝）；`status_revisions_project_the_added_and_deleted_rows`
  断言 date/approved 投影与 `ADD MOVE DATE` 描述保留。
- `crates/cad-app/tests/drawing_revisions.rs`：所有 `RevisionInput` / `RevisionRow` 构造点补字段；
  新增 date/approved 持久化与重开、宿主校验拒绝码、JSON 键校验、4 列表格（表头/单元格/空单元格、
  重跑替换、撤销保留行）测试；原有 2 列表格测试追加“不含 DATE/APPROVED”。
- `crates/cad-store-zip/tests/revision_details_minor.rs`（新增）：带 date/只有 approved/两者都有 →
  minor 84 且重开保留；仅 revisions 无 details → 80；普通文档 → 4；minor 83 带 details 被拒
  （`ymodel.unsupported_minor`）；minor 83 无 details 仍可打开。
- `crates/cad-store-zip/tests/archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs`：
  `FORMAT_MINOR` 固定 84。
- `apps/desktop-ui/test/drawing-revisions.test.ts`：构建器 date/approved 构造与非法输入、
  `revisionAddError` 键、命令行语法新增接受/拒绝用例、`cad_status.revisions` 新字段与非法拒绝、
  面板源码断言（新输入/本地校验/行内 date/approved/单 invoke/role=alert）、i18n 新键。

## 7. 主控验证命令（全部 NOT RUN）

```bash
# Rust 契约测试
cargo test -p cad-app --test drawing_revisions --locked
cargo test -p cad-ui-core --locked revision
cargo test -p cad-store-zip --test revision_details_minor --locked
cargo test -p cad-store-zip --test drawing_revisions_minor --locked
cargo test -p cad-store-zip --test mate_symmetric_minor --locked
cargo test -p cad-store-zip --test archive --locked
cargo test -p cad-store-zip --lib --locked

# 前端
(cd apps/desktop-ui && npm test)

# 门禁
cargo fmt --all -- --check
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
python3 scripts/check-architecture.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-i18n.py
```

本 lane 只做了：`rustfmt --edition 2021` 对改动 Rust 文件的排版（源码编辑，不是构建/验证），
以及 python3 的 JSON 解析/键集比对与 grep 核对。未执行 `cargo test` / `cargo build` /
`cargo check` / `cargo clippy` / `npm test` / `npx tsc` / 截图命令。

## 8. 风险点

- 语法歧义：描述末尾恰好是 `DATE <token>` 或 `APPROVED <token>` 时会被当作细节剥离
  （文档化且有边界测试）；前端面板从独立字段构造命令，因此描述本身若以 `DATE <token>` 结尾
  且日期字段为空，宿主仍会把它解析为日期——属本语法的已知边界。
- 表列宽 24/24 对超过约 10 个 ASCII 字符的日期/批准人文本可能溢出单元格（表宽预算仍满足）；
  本轮未做按内容缩放。
- 旧宿主（无 `cad_status.revisions[].date/approved`）前端校验按可选字段接受；新前端向旧宿主
  发送带 `DATE`/`APPROVED` 的命令时，旧宿主会把它们当作描述文本（旧语法），不会报错——版本错配
  时不会丢日期/批准人以外的东西，但也不会被识别为细节。
