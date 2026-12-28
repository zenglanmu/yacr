# Round 297 — ANSI drawing sheet formats

状态：**NOT RUN**（本 lane 仅编辑文件，未运行 cargo test/check/build、npm test/build/tsc、截图）。
主控验证命令：

```bash
cargo test -p cad-app --lib sheet_format --locked
cargo test -p cad-app --lib sheet --locked
cargo test -p cad-ui-core --lib sheet --locked
cargo check -p cad-app --all-targets --locked
# 10-crate clippy + fmt
cargo fmt --all -- --check
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
# 前端（语法/测试改动）
(cd apps/desktop-ui && npm test && npm run build)
# 门禁
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
```

## 实现摘要

- 后端格式表 `crates/cad-app/src/command_payload/payload_extra/sheet_format.rs`：
  - `SheetFormat` 新增 `AnsiA`/`AnsiB`/`AnsiC`/`AnsiD`/`AnsiE`；`ALL: [Self; 10]` 顺序为
    `A4,A3,A2,A1,A0,ANSI_A,ANSI_B,ANSI_C,ANSI_D,ANSI_E`（旧 5 项顺序不变）。
  - `token()`：`ANSI_A`..`ANSI_E`；`parse()` 继续 `trim().to_ascii_uppercase()`，只接受规范
    `ANSI_A`..`ANSI_E`（大小写不敏感；`ANSI A`/`ANSI`/`ANSI_F` 拒绝）。
  - 精确横向尺寸（mm）：ANSI_A **279.4×215.9**、ANSI_B **431.8×279.4**、ANSI_C
    **558.8×431.8**、ANSI_D **863.6×558.8**、ANSI_E **1117.6×863.6**；旧
    A4 297×210 / A3 420×297 / A2 594×420 / A1 841×594 / A0 1189×841 逐值不变。
- 模板/迁移 `crates/cad-app/src/app_drawing_sheet/sheet_format.rs`：
  - 模板几何仍完全由 `format.width()/height()` 通用生成：边框四边 `10 mm` 内缩、视区
    `(30,60)`..`(w-20,h-20)`、标题块左下/右上锚定 `left=w-130, right=w-10, y=10..48`，
    分格 `x=left+63`、`y=29`。因此所有格式（含 ANSI）标题块仍是**确定性 120×38 mm**
    （不是 ANSI 标准独立标题栏尺寸；本实现固定模板），14 条线（4 边框 + 4 视区框 +
    6 标题块）、draw_order 0..13 不变。
  - `SHEETFORMAT`/`SHEETFORMAT ALL` 复用 `SheetFormat::ALL` 循环（现 10 项）清理全部
    **140** 条标准模板线（10×14）；干净判定、旧/目标锚点标题迁移、`drawing.sheet_format`、
    `drawing.sheet_format_unchanged`、一步事务/撤销、零写入 no-op 全部复用；旧 A4–A0
    成功诊断文案逐字不变。`current_sheet_format` 按完整边框优先（`ALL` 顺序，旧 ISO 在前）
    或剩余边框最大匹配识别，ANSI 边框线段与旧格式及彼此两两不同（40 条边框线段）。
  - `sheet_w.rs`：`MAKEDRAWING`/`NEWSHEET` 已有 `CommandPayload::SheetFormat` 路径自动
    接受新格式；仅扩展 payload 错误文案（旧 `A4, A3, A2, A1 or A0` 子串保留）。
- 解析/状态投影：
  - `crates/cad-ui-core/src/session/drawing_arguments/sheet_format_argument.rs`：
    `MAKEDRAWING|NEWSHEET [<format>]`、`SHEETFORMAT <format> [ALL]` 经 `SheetFormat::parse`
    接受 ANSI 5 个 token；错误文案保留旧子串并追加 ANSI 列表（旧测试断言不变）。
  - `cad_status.sheetFormat` 仍由 `current_sheet_format(...).token()` 派生，因此自然投影
    `ANSI_A`..`ANSI_E`。
- 前端：
  - `sheet-actions.ts`：`SheetFormat` 联合类型与 `SHEET_FORMATS` 扩为 10 项；
    `isSheetFormat`/`sheetFormatCommand`/`sheetFormatApplyCommand`/`newSheetCommand`
    自动覆盖；`ANSI_*` 不再有旧的 A 系列回退问题（运行时非法 token 仍回退 A4）。
  - `SheetList.tsx` 的 `<select>` 与格式按钮由 `SHEET_FORMATS` 渲染，自动变 10 个按钮；
    无新增 IPC/存储/命令名。`argument-drawing-sheet-grammar.ts` 接受 ANSI token
    （`MAKEDRAWING`/`NEWSHEET` 单个 token；`SHEETFORMAT` 可选 `ALL`）；`catalog.ts`、
    `cad-status-shape.ts`、`style.css` 仅注释/文案同步。
  - i18n 仅更新既有 `drawing.sheets.hint` 值加入 `ANSI_A/ANSI_B/ANSI_C/ANSI_D/ANSI_E`；
    无新键（键数保持 **11127**）。
- 无新命令 ID/schema/minor/后端其它路径/依赖。`sheet_format.rs` 等未新增模块级 schema。

## 文件/行数（编辑后）

| 文件 | 行数 | 变更 |
|---|---:|---|
| `crates/cad-app/src/command_payload/payload_extra/sheet_format.rs` | 104 | 枚举/ALL/token/parse/尺寸 |
| `crates/cad-app/src/app_drawing_sheet/sheet_format.rs` | 737 | ANSI 文档/140 模板线/文案 |
| `crates/cad-app/src/app_drawing_sheet/sheet_w.rs` | 566 | 可选格式错误文案扩展 |
| `crates/cad-app/src/command_id/ids.rs` | 999 | `SHEETFORMAT` 注释 |
| `crates/cad-app/src/tests/drawing/sheet_format_ansi.rs` | 506 | 新增 8 个 host 契约测试 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 788 | 注册 `sheet_format_ansi` |
| `crates/cad-ui-core/src/session/drawing_arguments/sheet_format_argument.rs` | 90 | 解析文案/注释 ANSI |
| `crates/cad-ui-core/src/session/commands/argument_table.rs` | 616 | 注释 token 列表 |
| `crates/cad-ui-core/src/session/status/cad_status.rs` | 1000 | 字段注释（恰好 1000 行） |
| `crates/cad-ui-core/src/session/snapshot.rs` | 947 | 注释 ANSI |
| `crates/cad-ui-core/src/session/snapshot/sheet_format.rs` | 29 | 注释 ANSI |
| `crates/cad-ui-core/src/session/tests/tests_commands/sheet_format_arguments.rs` | 367 | ANSI 接受/拒绝矩阵与非法 token 零写入边界（旧断言保留） |
| `crates/cad-ui-core/src/session/tests/tests_commands/status_projection/sheet_format_projection.rs` | 126 | 新增 ANSI 状态投影测试 |
| `crates/cad-ui-core/src/session/tests/tests_commands/status_projection.rs` | 60 | 测试 re-export |
| `crates/cad-ui-core/i18n/en.json` / `zh-CN.json` | 11129 行；11127 keys | 仅 `drawing.sheets.hint` 值追加 ANSI |
| `apps/desktop-ui/src/domains/drawing/sheet-actions.ts` | 134 | 10 token 类型与列表 |
| `apps/desktop-ui/src/domains/drawing/SheetList.tsx` | 410 | 注释五→十；按钮自动 10 |
| `apps/desktop-ui/src/commands/argument-drawing-sheet-grammar.ts` | 60 | ANSI token 语法 |
| `apps/desktop-ui/src/commands/catalog.ts` | 251 | 注释 token |
| `apps/desktop-ui/src/cad/cad-status-shape.ts` | 999 | 注释 ANSI |
| `apps/desktop-ui/src/style.css` | 6196 | 注释五→十 |
| `apps/desktop-ui/test/sheet-actions.test.ts` | 180 | 10 项/ANSI/非法 token/hint |
| `apps/desktop-ui/test/drawing-sheet-format.test.ts` | 93 | ANSI 接受/拒绝矩阵 |
| `apps/desktop-ui/test/drawing-sheet-apply-all.test.ts` | 82 | ANSI 行/拒绝列表 |
| `apps/desktop-ui/test/sheet-format-tray.test.ts` | 126 | 注释/测试名五→十 |
| `AGENTS.md` | 627 | `MAKEDRAWING`/`NEWSHEET`/`SHEETFORMAT` ANSI 尺寸/token/确定模板句 |

## 旧测试同步（逐个旧→新）

- 未修改任何旧 Rust 测试源码；由于 `SheetFormat::ALL` 5→10，既有循环测试自动覆盖 ANSI：
  - `sheet_format_clean.rs::clean_sheet_of_every_format_is_unchanged_with_zero_writes`：5→10 格式，新增 ANSI 干净 no-op/零写入；断言未放宽。
  - `sheet_format_partial.rs::complete_frames_are_recognized_and_migrate_as_before`、`every_single_template_border_edge_identifies_its_format_in_either_direction`：5→10，ANSI 完整/单边识别。
  - `sheet_size_borders.rs::any_single_missing_border_still_yields_the_format_size`：5→10，ANSI 单边缺失尺寸恢复。
  - `sheet_format_all.rs`/`sheet_format_overlap.rs`/`sheet_format_clean_titles.rs`/`sheet_format_all_context.rs`：`ALL` 循环扩展为 10；旧 A4/A3/A2 断言不变。
- `crates/cad-ui-core/.../sheet_format_arguments.rs`：旧 `A4..A0`/`ALL` 接受与拒绝断言逐字保留；仅追加 ANSI 接受项、`ANSI_F`/`ANSI`/`ANSI A`/`ANSI_`/`ANSI_AA` 拒绝项及 session dispatch ANSI 项。错误文案旧子串保留（`... or A0;` / `... or A0 [ALL];`），旧断言不失败。
- `apps/desktop-ui/test/sheet-actions.test.ts`：`SHEET_FORMATS` `deepEqual` 5 项→10 项；`newSheetCommand`/`sheetFormatCommand` 增加 ANSI 断言；拒绝列表追加 `ansi_a`/`ANSI*`；`drawing.sheets.hint` 增加 ANSI regex 断言（旧 `A4/A3/A2/A1/A0` 断言保留）。
- `apps/desktop-ui/test/drawing-sheet-format.test.ts`：旧接受/拒绝矩阵保留并追加 ANSI 合法/非法 token；测试名注释改为 ISO/ANSI。
- `apps/desktop-ui/test/drawing-sheet-apply-all.test.ts`：旧 `A4`/`A3`/循环断言保留；增加 `ANSI_A`/`ANSI_E` 行与非法 ANSI 拒绝列表；注释五→十。
- `apps/desktop-ui/test/sheet-format-tray.test.ts`：仅注释/测试名五→十；所有源码断言不变。

## 新测试矩阵

`crates/cad-app/src/tests/drawing/sheet_format_ansi.rs`（8 项）：

1. `ansi_formats_have_exact_tokens_sizes_and_parse_case_insensitively`：`ALL` 恰 10 项及顺序；5 个 ANSI 精确宽高/横向；token 大小写不敏感/trim；`ANSI`/`ANSI_F`/`ANSI A`/`ANSI_`/`ANSI_AA` 等拒绝；ANSI_A 与 A4 尺寸区分。
2. `makedrawing_ansi_c_writes_its_exact_frame_view_region_and_title_block`：`MAKEDRAWING ANSI_C`；`current_sheet_format`/`sheet_size` 558.8×431.8；视区 (30,60)-(538.8,411.8)；14 线精确坐标/标题块 120×38/3 标题文本锚点；视口 clip。
3. `newsheet_ansi_a_appends_a_second_sheet_and_keeps_the_first_a4`：`MAKEDRAWING` 后 `NEWSHEET ANSI_A`；两布局格式/尺寸 279.4×215.9/14 线/标题锚点 152.4,33 等；第一张仍 A4 并重编号 `SHEET 1/2`。
4. `sheetformat_migrates_a4_to_ansi_b_moves_titles_is_idempotent_and_undos`：A4→ANSI_B（14 线+3 标题移动对象数/诊断 `A4 -> ANSI_B`/尺寸 431.8×279.4）；旧锚点清除；重跑零写入 unchanged；undo 恢复 A4 模板与锚点。
5. `sheetformat_all_migrates_mixed_a4_ansi_a_and_ansi_e_layouts`：3 布局 A4/ANSI_A/ANSI_E，目标 ANSI_E；跳过已干净 ANSI_E；迁移 2/3、对象 34、汇总诊断、各模板/标题/尺寸（1117.6×863.6）、一步修订/撤销。
6. `snapshot_reopen_keeps_ansi_c_format_template_and_title_texts`：A4→ANSI_C 后 `DrawingDatabase::snapshot`/`from_snapshot`；格式/14 线/尺寸/3 标题值保持。
7. `current_sheet_format_recognises_ansi_b_from_a_partial_border`：缺失 1 条边框的 ANSI_B 仍识别；`SHEETFORMAT ANSI_B` 修复为 14 线。
8. `sheetformat_a4_keeps_the_exact_old_template_and_unchanged_diagnostic`：A4 硬编码 14 线坐标逐字回归；A4 干净 no-op 零写入/`already A4`；非法 ANSI parse 不了。

新增/扩展其它测试：

- `cad-ui-core` `sheet_format_arguments.rs`：可选/必需 ANSI token 与 `ALL`、大小写/trim、非法 `ANSI_F`/`ANSI`/`ANSI A`/`ANSI_`/`ANSI_AA` 拒绝；session parser 不向 host dispatch 非法项（旧测试结构即零写入边界）。
- `cad-ui-core` `sheet_format_arguments.rs::invalid_ansi_tokens_are_refused_before_dispatch_and_leave_the_sheet_unchanged`：有活动 A4 图纸的会话对非法 ANSI token 调 parser→Err，`cad_status.sheetFormat` 仍为 `A4`。
- `cad-ui-core` `sheet_format_projection.rs::sheet_format_projects_ansi_formats`：会话 `SHEETFORMAT ANSI_A..ANSI_E` 后 `cad_status.sheetFormat` 与 wire 值逐一投影。
- 前端 `sheet-actions`/`drawing-sheet-format`/`drawing-sheet-apply-all`：10 个 token 构建/接受/拒绝/`ALL`、非法 token 拒绝、旧行为保留。

## 风险/边界

- 本 lane 未运行任何验证命令；上述测试/构建/门禁结果 **NOT RUN**。
- ANSI 尺寸使用精确毫米小数值（279.4 等）；模板匹配/标题锚点沿用 1e-9/1e-6 容差，未改变旧格式整数坐标行为。
- 标题块在所有格式固定为 120×38 mm（本实现确定性模板），不是 ANSI 标准的独立标题栏尺寸；已在源码模块文档与 `AGENTS.md` 写明。
- `crates/cad-ui-core/src/session/status/cad_status.rs` 当前恰好 1000 行（`check-file-size.py` 上限边界）；后续该文件再增行需先压缩。
- 视图区/带宽在 ANSI 下按 `view_region(width,height)` 比例生成，未做真实渲染/打印/PDF 验证。

## 主控验证（2026-12-29）

- 主控修复：`cargo fmt --all` 格式化 3 个测试文件（无行为改动）；`cargo fmt --all -- --check`。
- 主控验证：`cad-app --lib sheet_format` 64 passed、`--lib sheet` 153、`cad-ui-core --lib sheet` 30、`cad-app --lib` 5701 / 3 ignored、`cad-ui-core --lib` 1666 / 1 ignored、10-crate clippy、fmt、`npm test` 6853 / 0 failed、`npm run build` OK、门禁（i18n 11127、file-size 7600、architecture 42、file-naming、command-docs 0 mismatches）全部通过；本轮无截图。
