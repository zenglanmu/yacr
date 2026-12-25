# 第 99 轮机械设计域：工程图修订行与静态修订表（`.ymodel` minor 80）

全部验证 **NOT RUN**（本次 lane 只编辑源码、测试与文档，由主控统一运行）。

## 语义

- 命令 id：`Revision`（`REVISION`）与 `RevisionTable`（`REVISIONTABLE`），均为
  Work-only；Viewer 由既有 `requires_work_mode` 权限门禁拒绝。
- `REVISION ADD <description>`：description 是 `ADD` 之后整段文本（trim 后保留内部
  空格，且上/下文保留大小写），必须非空且不含控制字符；新 label 取现有 label
  的双射 base-26 后继（`A`..`Z`、`AA`、`AB`、…；空表 → `A`），行追加到
  `session.revisions`；文档总行数上限 64。
- `REVISION DELETE <label>`：label 为单 token，大小写不敏感，规范化为大写；
  未知 label 按 `drawing.revision_label` 拒绝；删除保留了其它行的 label 与顺序
  （因此删除最大 label 后再次 `ADD` 会复用该 label，这是“现有最大 label 的下一个”
  的直接结果）。
- `REVISION CLEAR`：不接受更多 token；空表是 `unchanged` no-op（不 bump revision、
  不产生 ChangeSet）；非空表清空全部行。
- 修订行属于**文档级**元数据（跨图纸），随 `tables/drawing-revisions.json` 持久化；
  `ADD`/`DELETE`/`CLEAR` 每次成功修改通过 `Document::note_header_change` 产生
  一次文档 revision，并带 `ChangeScope { header: true, tables: {DrawingRevisions} }`。
  **行编辑不是 undo patch**（与 BOM 行编辑相同）：`UNDO` 不回滚 `session.revisions`。
- `REVISIONTABLE <x> <y>`：复用静态 paper 表家族与 `paper_table_coordinates`
  语法；仅在活动 paper 图纸可用（否则 `drawing.no_sheet`）；`session.revisions`
  为空按 `drawing.revisions_empty` 拒绝；在活动图纸上写 `REV`/`DESCRIPTION`
  两列表头与每行 `label`/`description` 的普通 paper LINE/TEXT，`draw_order` 为
  940（与 900/910/920/930 及 BOM `>=1000` 互斥）；重跑 `REVISIONTABLE` 只删除
  自己 940 带上的旧表。行数上限 64（现有纸表 shared `drawing.tables.cap` 语义，
  但上限取 64）；列宽 `[20, 120]`、行高/字高/内边距沿用现有纸表常数。
- 修订表是**静态快照**：之后 `REVISION` 改动行不会自动更新已写入的表格
  （关联更新未实现），与 `WELDCUTLIST`/`SHEETLIST`/`MATLIST`/`BIMTABLE` 一致；
  过长 description 不做截断或假造换列（沿用现有纸表行为：整段写入单个 TEXT）。
- 撤销边界：`REVISIONTABLE` 是一次事务/一步 undo，undo 只恢复上一次纸面几何；
  行数据不是 undo patch，还原后仍为最后一次行编辑结果（同 BOM 行编辑的文档化规则）。
- 状态：`cad_status.revisions` 为 camelCase 行数组 `{ label, description }`，
  始终存在，旧宿主缺省按 TS 解析为 `[]`。

## 拒绝码

- 解析层（`cad-ui-core/session/drawing_arguments/revision_argument.rs`）：
  - `drawing.revision_argument`：未知 action、`DELETE` 非单 token、`CLEAR` 带多余
    token。
  - `drawing.revision_description`：`ADD` 说明为空或含控制字符。
- 宿主（`cad-app/app_drawing_revisions.rs`）：
  - `drawing.revision_description`：说明为空/含控制字符（重复校验，供直接 IPC）。
  - `drawing.revision.cap`：行数达到 64 后继续 `ADD`。
  - `drawing.revision_label`：label 非全大写 ASCII 字母，或 `DELETE` 的 label
    不在文档中。
  - `drawing.revision_payload`：payload 不是 `RevisionInput { action, text }`。
  - `drawing.revision_argument`：直接 payload 的 action/`CLEAR` 文本不合法。
  - 空表 `CLEAR` 返回 `drawing.revision_unchanged`（`unchanged_outcome`，无
    ChangeSet、无 revision bump）。
  - `drawing.no_document`：无文档时行编辑显式拒绝。
- 静态表（`cad-app/app_drawing_paper_tables.rs`）：
  - `drawing.tables_payload`：payload 不是 `PaperTablePayload::RevisionTable`。
  - `drawing.no_sheet`：活动空间不是 paper 图纸（沿用纸表顺序：先判图纸再判空表）。
  - `drawing.revisions_empty`：`session.revisions` 为空。
  - `drawing.tables_invalid`：`REVISIONTABLE` 坐标不是两个有限数字（解析层）。
  - `drawing.tables.cap` / `drawing.tables.width`：共享纸表上限语义。
- 读侧（`cad-app/host/snapshot/install_snapshot.rs`）：
  - `drawing.revision_row: ...`：行非对象、未知 key、label 非大写字母串、description
    为空/仅空白/含控制字符。
  - `drawing.revision_duplicate: ...`：重复 label。
  - `drawing.revision.cap: ...`：归档行数超过 64。
- 读 gate（`cad-store-zip/src/read/max_entry_bytes.rs`）：minor < 80 且携带
  `DrawingRevisions` 表 → `ymodel.unsupported_minor`。

## `.ymodel` minor 80

- 新表 `tables/drawing-revisions.json`：`cad-db::TableKind::DrawingRevisions`
  （`scope/table_kind.rs` + `shard_snapshot.rs` 路径映射 + `read.rs` 枚举镜像
  + `read/max_entry_bytes.rs` 的 `TABLE_ENTRIES` 46→47）；行 JSON 为
  `{ label, description }`。写侧（`host/snapshot/max_export_records.rs`）仅当
  `session.revisions` 非空才写；空表不产生该次要档位。
- 新增 tier 谓词 `cad-db/src/snapshot/drawing_revisions_tier.rs`
  （`DocumentSnapshot::has_drawing_revisions()`：表存在且非空），在
  `snapshot/mod.rs` 注册。
- `cad-store-zip/src/minor/format_minor_plain.rs`：
  `FORMAT_MINOR_DRAWING_REVISIONS = 80`；编译期断言
  `FORMAT_MINOR_TANGENT_MATE + 1 == FORMAT_MINOR_DRAWING_REVISIONS`；
  `document_minor` **最先**判定 `has_drawing_revisions()` → 80。
- `cad-store-zip/src/minor.rs`：导出新常量；顶部表格新增 80 行；顶层断言链改为
  `FORMAT_MINOR_DRAWING_REVISIONS == ymodel::FORMAT_MINOR`、
  `FORMAT_MINOR_TANGENT_MATE == 80 - 1`，其余链保持。
- `cad-store-zip/src/read/max_entry_bytes.rs`：读 gate 在 tangent 之后、
  concentric 之前拒绝 minor < 80 且带表。
- `cad-domain/src/ymodel/mod.rs`：`FORMAT_MINOR` 79 → **80**，并新增 `80` 段说明。
- 普通文档（无修订行）保持原有次要档位（例如 plain 文档仍为 4）。
- 测试：
  - `crates/cad-store-zip/tests/drawing_revisions_minor.rs`：写 80 重开保留行、
    普通文档保持低档、minor 79 带表被 `ymodel.unsupported_minor` 拒绝、minor 79
    无表仍可打开。
  - `crates/cad-app/tests/drawing_revisions.rs`：label 序列、保存/重装、DELETE/
    CLEAR、空 CLEAR no-op、修订表写入与 940 带重跑替换、undo 后行保留、空修订集
    拒绝。
  - `crates/cad-ui-core/src/session/tests/tests_commands/revision_arguments.rs`：
    `REVISION`/`REVISIONTABLE` 准入与语法、状态投影。

## 前端（Drawing Tables 面板）

- `apps/desktop-ui/src/domains/drawing/revisions.ts`（新）：纯 helper
  `revisionAddCommand` / `revisionDeleteCommand` / `revisionClearCommand` /
  `revisionTableCommand`；`domains/drawing/tables.ts` 的 `paperTableCommand` 扩展
  `REVISIONTABLE` 以复用数字校验。
- `DrawingTablesPanel.tsx`：新增修订区：读取
  `shell.status?.revisions ?? []`，列出 label + description 与逐行删除按钮；
  “清空”两步确认（同 BOM 清空交互）；说明输入 + “添加修订”；修订表按钮复用
  面板现有 paper X/Y（明确共享该组坐标）。全部经唯一 `invoke('cad_command', {
  command })` 漏斗，宿主拒绝原文显示在 `role="alert"`，无文档/非图纸/空表有明确
  提示；`busy` 期间按钮禁用。
- `command-text.ts`：把 `REVISION` 加入大小写保留参数表，使 `ADD` 的 description
  保留用户键入的大小写与内部空格；`DELETE` label 由宿主大写规范化。
- 命令目录/域：`REVISION`、`REVISIONTABLE` 加入 `catalog.ts`（labelKey
  `draw.kind.revision` / `draw.kind.revisiontable`，icon `table`，group
  `annotate`）、`command-domains.ts` 的 mechanical 表、`argument-commands.ts`
  语法表、`gating-document-scoped-tail.ts`、`test/helpers-host-names-a.ts`。
- i18n：`zh-CN` / `en` 两目录成对新增 `draw.kind.revision*`、
  `drawing.revisions.*` 共 15 个键；`ui-copy-clean-batch5.test.ts` 的 label 数
  878→880，`ui-copy-clean-batch10.test.ts` 的 `LABEL_COUNT` 与两个
  `LABEL_DIGEST` 按该测试的排序/JSON 算法用 python 重算并更新
  （zh-CN: `8f8e326c9a60d4c592eac7aeeb1becf10f5cba3b71fa87e3a18c16512febd4ea`，
  en: `2cc593e0b179beba6724e6b3b40bc32a460df1e74056f45de1d859ef4382bfef`）。
- 未新增托盘面板/功能区行/headsup 行，因此帮助中心计数保持不变（仍为 158）。
- 新测试 `apps/desktop-ui/test/drawing-revisions.test.ts`：helper 构造/拒绝、
  大小写保留、`ARGUMENT_COMMANDS` 语法、`cad_status.revisions` 解析、面板源码
  断言（状态读取、四个 helper、禁用的 IPC 审计、`role=alert`、二次确认、i18n 键、
  行数 ≤1000）。
- 三个精确 `ARGUMENT_COMMANDS` 键序测试（`zoom-argument.test.ts`、
  `point-display-sysvar.test.ts`、`zoom-window-previous.test.ts`）在末尾追加
  `"REVISION", "REVISIONTABLE"`。

## 验证

**功能验证（测试/构建/tsc/截图）全部 NOT RUN**：本 lane 只编辑源码、测试、文档，
未运行任何 `cargo test`/`cargo build`/`cargo check`/`npm test`/`npm run build`/
`npx tsc`/截图命令。下列测试与构建项由主控运行：

- `cargo test -p cad-store-zip --test drawing_revisions_minor --locked` — NOT RUN
- `cargo test -p cad-app --test drawing_revisions --locked` — NOT RUN
- `cargo test -p cad-ui-core revision --locked` — NOT RUN
- `cargo test -p cad-ui-core --test ...` / `cargo check -p cad-app -p cad-ui-core
  -p cad-store-zip -p cad-db -p cad-domain --all-targets --locked` — NOT RUN
- `cargo clippy --workspace --exclude app-android --exclude app-web --all-targets
  --locked -- -D warnings` — NOT RUN
- `(cd apps/desktop-ui && npm test)` — NOT RUN
- 任何截图/真机/GPU 验证 — 不适用且 NOT RUN

已运行的**非编译/非测试**检查（仅作编辑自检，不替代主控验证）：

- `cargo fmt --all`（格式化）后 `cargo fmt --all -- --check` 退出 0。
- `python3 scripts/check-file-size.py` → `file-size OK`（1000 行上限）。
- `python3 scripts/check-i18n.py` → `i18n OK: 10752 keys`。
- `python3 scripts/check-file-naming.py` 与 `python3 scripts/check-command-docs.py`
  → OK（0 mismatches）。
- 用 python3 只读校验 i18n JSON 键集一致并重算 `ui-copy-clean-batch10` 的
  label 数量/摘要（先用移除新键的旧目录复算，两个旧摘要均与测试原值一致，
  再写入新值）。

### 主控建议验证命令

```bash
set -o pipefail
cargo test -p cad-store-zip --test drawing_revisions_minor --locked
cargo test -p cad-app --test drawing_revisions --locked
cargo test -p cad-ui-core --locked command_vocabulary
cargo test -p cad-ui-core --locked revision_arguments
cargo check -p cad-app -p cad-ui-core -p cad-store-zip -p cad-db -p cad-domain --all-targets --locked
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
python3 scripts/check-command-docs.py
(cd apps/desktop-ui && node --test test/drawing-revisions.test.ts test/drawing-tables-panel.test.ts test/ui-copy-clean-batch5.test.ts test/ui-copy-clean-batch10.test.ts test/mechanical-help-center.test.ts)
(cd apps/desktop-ui && npm test)
```

## 风险点

- **未编译/未测试**：本 lane 未运行任何 `cargo test`/`cargo build`/`cargo check`
  或 npm/tsc 命令（仅运行了 `cargo fmt` 与只读 python 门禁），Rust/TS 编译与测试
  均由主控验证；`command_payload.rs`（998 行）与 `command_id/ids.rs`（998 行）
  通过压缩既有注释保持 ≤1000，未改变语义。
- `status/cad_status.rs` 新增字段后为 1000 行，刚好等于上限；后续若再加字段需要
  再次压缩/搬移。
- 修订表 `REVISIONTABLE` 的 `drawing.tables.cap` 使用共享纸表 cap 错误码（上限
  64）而非独立的 `drawing.revision.cap`；`ADD` 的 64 行限制使用
  `drawing.revision.cap`。
- 行编辑通过 `note_header_change` 的 header-only revision 偏移实现文档 revision+1，
  ChangeScope 同时带 `header` 与 `DrawingRevisions` 表标记；由于快照每次都会重新
  编码存在表，保存分片正确性由主控契约测试确认。
- 删除最大 label 后再次 `ADD` 会复用该 label（符合“现有最大 label 的下一个”的
  字面规则）；如产品要求单调递增需另开字段/规则。
- 未实现日期/批准人/自定义列/关联更新；description 过长不截断，按现有纸表单
  TEXT 写入。
- **插件所有权镜像需同步**：`apps/desktop-ui/test/agent-plugin.test.ts` 的
  `plugin command ownership mirror equals the host domain table` 精确比较
  `DOMAIN_COMMANDS.mechanical` 与子模块
  `plugins/ai-agent/src/domains/command-ownership.ts` 的 `MECHANICAL_COMMANDS`。
  本工作树子模块未初始化且不在本 lane 的编辑范围；主控需在 `yacr-ai-agent`
  仓库补 `REVISION`、`REVISIONTABLE` 到该集合并发布对应 gitlink，否则该测试会失败。
