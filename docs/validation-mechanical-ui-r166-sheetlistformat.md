# 验证记录：机械设计域第 166 轮 — `SHEETLIST` 静态表增加每张图纸的 `FORMAT` 列（`sheetlistformat`）

分支：`solidworks/r166-sheetlistformat`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r166-sheetlistformat`，基于 main
`55dc5fe0f`，含第 165 轮全部工作）。

**本 lane 的编译、测试、check、clippy、`cargo fmt --all -- --check` 与门禁脚本全部
NOT RUN**：只编辑了源码、测试与本文档，所有验证由主控统一运行。运行事实全部
NOT VERIFIED。仅用独立 `rustfmt --edition 2021` 对改动的 4 个 Rust 文件做了格式化
（未运行 cargo；`rustfmt --check` 对这四个文件无 diff）。

## 范围与文件清单

- `crates/cad-app/src/app_drawing_paper_tables.rs`（644 → 651 行）：
  - 模块文档 `SHEETLIST` 条目更新为四列说明（1-based index、name、entity count、
    sheet format token），并写明 token 由 [`current_sheet_format`] 从图纸已绘标准图框
    推导、无标准框的图纸写空单元格。
  - `Application::sheet_list` 每行改为 `[index+1, layout.name,
    layout_entities(layout.id).len(), format]`，其中
    `format = current_sheet_format(&drawing, layout.id).map(|f| f.token().to_string())
    .unwrap_or_default()`（`current_sheet_format` 经 `use crate::*` 的根导出可达，即
    `crates/cad-app/src/app_drawing_sheet/sheet_format.rs` 的 r157 识别规则：完整标准框
    优先 `SheetFormat::ALL` 顺序第一；无完整框时按模板边计数唯一最大（至少一条）；
    否则 `None`）。
  - 表头 `["SHEET", "NAME", "ENTITIES", "FORMAT"]`；列宽
    `[15.0, 60.0, 20.0, 15.0]`（总宽 110 mm ≤ `MAX_WIDTH` 400 mm；沿用既有前 3 列宽，
    新增 `FORMAT` 15 mm 足够容纳 "A4" 等 token 与表头 "FORMAT" 文字；`render_table`
    不按文本裁剪，列宽只决定网格线与文本起点）。
  - 既有实现未改：`SHEET_LIST_ORDER = 910`、layer 0、普通 paper LINE/TEXT、
    一事务/一步 undo（`write_table`）、重跑只替换 910 band、`MAX_ROWS = 24`（超限
    `drawing.tables.cap` 拒绝，不截断）、`drawing.tables.no_sheets`（无布局）保持。
  - 其它表（`WELDCUTLIST`/`MATLIST`/`BIMTABLE`/`REVISIONTABLE`）逐字未改。
- `crates/cad-app/src/tests/drawing/sheet_list_format.rs`（新，422 行）：
  - 复用 `sheet_format_all` 的 `pub(super)` fixture（`sheet_app`/`rectangle`/
    `make_with_format`/`multi_layout_app`/`template`/`drawing`/`revision`/`undo_depth`），
    不新建文档创建逻辑。
  - `sheetlist_single_a4_sheet_writes_four_columns_and_undo_removes_it`：
    `MAKEDRAWING` A4 后 `SHEETLIST (10,10)`，断言 revision +1、undo +1、order 910、
    layer 0、paper space；表头文本坐标 `(11.2/26.2/86.2/106.2, 19.2)` 为
    `SHEET/NAME/ENTITIES/FORMAT`；数据行文本坐标 `(11.2/26.2/86.2/106.2, 11.2)` 为
    `1 / Sheet1 / 实体数（写入前 layout_entities 长度）/ A4`；8 条表格线（3 横 +
    5 竖，坐标逐一断言）、共 16 实体；一步 undo 清空 910 band。
  - `sheetlist_rerun_replaces_only_its_own_band`：A4 上连续两次 `SHEETLIST`（不同锚点），
    第二张表仍 16 实体、所有 id 与第一张不同、布局实体数 = 原实体 + 16（不翻倍）、
    模板线数只增加 8、FORMAT 文本在新锚点列位置仍为 "A4"。
  - `sheetlist_lists_each_sheet_format_and_an_empty_cell_without_a_standard_frame`：
    三布局 fixture（A4 模板线 / A3 模板线 / 无任何线的空纸）。先断言
    `current_sheet_format` 为 Some(A4)/Some(A3)/None；`SHEETLIST` 后三行 index
    `1/2/3`、name、entities `14/14/0`、FORMAT `A4/A3/空字符串`；空字符串确实以
    **空文本 `AcDbText` 实体**写入 FORMAT 列坐标（`render_table` 对每个单元格都创建
    TEXT 实体，不跳过空串；既有 `BIMTABLE` 测试同样按空 TEXT 单元格计数）；表共
    16 个 TEXT、8 条线。
  - `sheetlist_reports_a_format_recognized_from_an_incomplete_border`：A3 模板删掉底边
    （移除 `template(A3)[0]`，剩 13 条线），先断言 `current_sheet_format` 仍为
    Some(A3)，`SHEETLIST` 行即 `1 / Partial A3 / 13 / A3`。
  - `sheetlist_refuses_a_layout_free_document`：仅 layer 0、无布局的文档以
    `drawing.tables.no_sheets` 拒绝；revision/undo 计数不变。
  - `sheetlist_accepts_twenty_four_layouts_and_refuses_the_next`：24 个空布局表成功
    （8 线、100 TEXT、顶边 y=210、首行/末行/表头文本坐标）；25 个布局以
    `drawing.tables.cap` 拒绝且不写入、无 undo 记录。列数增加不改变行上限。
- `crates/cad-app/src/tests/drawing/weldcutlist.rs`（287 → 307 行）：既有
  `sheetlist_writes_the_layout_index` 断言按新事实同步 —— 由只查 `"Sheet1"`/`"SHEET"`
  扩展为查 `SHEET/NAME/ENTITIES/FORMAT/Sheet1/0` 六个文本、恰有 1 个空 FORMAT TEXT
  单元格（fixture 布局无标准图框）、8 条表格线（3 横 + 5 竖）。undo 断言不变，
  未放宽任何旧断言。
- `crates/cad-app/src/tests/drawing/mod.rs`（598 → 599 行）：注册
  `mod sheet_list_format;`（`rustfmt` 按模块名排序置于 `sheet_numbers` 之前）。
- 本文档。
- **未改**：`sheet_format.rs` / `SheetFormat` / `current_sheet_format`、
  schema/`FORMAT_MINOR`、命令 ID、payload、前端、i18n、插件、其它表格、
  `crates/cad-app/tests/*.rs`（grep 后无其它 SHEETLIST 断言）、依赖/patch。

## 行为摘要

- `SHEETLIST <x> <y>` 仍写静态纸面表：普通 paper LINE + TEXT、layer 0、
  `draw_order = 910`、一事务/一步 undo、重跑只替换本命令 910 band。
- 每张图纸一行：`[1-based index, name, entity count, format token]`。
  - format token 由 r157 `current_sheet_format(drawing, layout.id)` 推导：
    完整标准框 → `SheetFormat::token()`（`A4`/`A3`/`A2`/`A1`/`A0`）；
    无完整框时剩余模板边唯一最大 → 同 token（如 A3 缺一边仍 `A3`）；
    无标准模板边（只有视图框/标题栏/杂线或空纸）→ 空字符串。
  - 空字符串按既有 `render_table` 行为写成**空的 TEXT 单元格**（不是省略、不是未知
    文案、不是 null）；不写“未知/Unknown”等长文案，也不发明格式值。
- 表头 `SHEET / NAME / ENTITIES / FORMAT`；列宽 `[15, 60, 20, 15]` mm，总宽 110 mm；
  锚点、行高 8 mm、字号 3.5 mm、padding 1.2 mm 与其它表一致。
- 保存/重开：静态表是普通实体，无 schema 变化；无新增持久化字段。本轮未新增快照测试。
- 其它静态表（900/920/930/940）与 `drawing.tables.*` 诊断逐字不变。

## 边界与风险

- `ENTITIES` 列是写入表格本身**之前**该布局的实体数（`write_table` 前由克隆的
  `drawing` 计算）；重跑后行值不含旧表/新表实体，语义与 r165 一致。
- 有多个完整标准框的布局按 `SheetFormat::ALL` 顺序取第一个（A4 优先），
  与 `SHEETFORMAT` 识别规则同源；并列/无线返回空单元格，不猜测。
- 行上限 `MAX_ROWS = 24` 未变；25 张以上图纸仍以 `drawing.tables.cap` 拒绝而非截断。
- 列宽不裁剪超长 sheet name；既有行为未变（NAME 列 60 mm 与之前一致）。
- 测试 fixture 复用 `sheet_format_all` 的模块内 helper；若主控并行改动该模块的
  helper 可见性/签名，需要同步本文件导入。
- 本 lane 未运行任何构建/测试；断言中的坐标/线数/实体数由源码公式手算，主控运行后
  如与实际不符以主控结果为准并修正。

## 主控验证命令（全部 NOT RUN）

```text
cargo test -p cad-app --lib sheet_list_format                  # NOT RUN
cargo test -p cad-app --lib sheet_list                         # NOT RUN
cargo test -p cad-app --lib paper_tables                       # NOT RUN
cargo test -p cad-app --lib drawing                            # NOT RUN
cargo test -p cad-app --lib sheet_format                       # NOT RUN
cargo check -p cad-app --all-targets --locked                  # NOT RUN
cargo clippy -p cad-app --all-targets --locked -- -D warnings  # NOT RUN
cargo fmt --all -- --check                                     # NOT RUN
python3 scripts/check-file-size.py                             # NOT RUN
python3 scripts/check-file-naming.py                           # NOT RUN
python3 scripts/check-command-docs.py                          # NOT RUN
python3 scripts/check-i18n.py                                  # NOT RUN
```

所有结论由主控统一运行后补记；本 lane 不声称任何测试/构建/门禁通过。
