# 验证记录：机械设计域第 196 轮 — `MATLIST` 材料表 `TEXTURE` 纹理列（lane `matlisttexture`）

分支：`solidworks/r196-matlisttexture`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r196-matlisttexture`，基于 main `78bb9c05f`，
含第 195 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：只编辑了文件，所有验证由主控统一运行。
运行事实全部 **NOT VERIFIED**。

无 schema/minor、无新命令 ID、无新诊断码（复用既有 `drawing.tables.written` /
`drawing.tables.no_materials` / `drawing.tables.width` / `drawing.tables.cap`）、无 i18n 键、
无前端/插件/依赖、不改材料模型与 `write_table` 通用渲染逻辑。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/app_drawing_paper_tables.rs`（651 → 698 行） | `material_list` 增第 4 列：行 = `[name, color_hex(color), "{:.0}%", material.texture.clone().unwrap_or_default()]`；header `["MATERIAL", "COLOR", "TRANSPARENCY", "TEXTURE"]`；固定前三列宽 `[55, 20, 25]` 抽为 `MATERIAL_WIDTHS`；新增 `MATERIAL_TEXTURE_MIN_WIDTH = 24.0`、`MATERIAL_TEXTURE_MAX_WIDTH = 80.0` 与自适应函数 `material_texture_column_width`（复用既有 `cell_text_width`/`REVISION_COLUMN_PADDING`，不触碰 `render_table`/`write_table`）；模块文档与 `material_list` 方法文档同步 |
| `crates/cad-app/src/tests/drawing/matlist_texture.rs`（新增，340 行，4 个 `#[test]`） | 见 §3 |
| `crates/cad-app/src/tests/drawing/mod.rs`（+1 行） | 注册 `mod matlist_texture;`（按 rustfmt `reorder_modules` 放在 `geomtol_leader` 与 `sheet_size_borders` 之间） |
| `crates/cad-app/src/tests/drawing/weldcutlist.rs`（307 → 317 行） | 既有 `matlist_writes_the_material_rows_and_refuses_an_empty_table` 旧断言保留，expected 列表追加 `"TEXTURE"`，并断言无纹理行恰好写 1 个空 TEXT 单元格 |
| `AGENTS.md` | `MATLIST` 句补“材料表含 MATERIAL/COLOR/TRANSPARENCY/TEXTURE 列” |
| `docs/validation-mechanical-ui-r196-matlisttexture.md`（新增） | 本记录 |

所有改动文件均 ≤1000 行；未使用 `enum`/`namespace`/参数属性；无 `part<数字>` 命名；无新 Rust 诊断文案。

## 2. 列规则 / 列宽 / 空值 / 纹理键

### 2.1 列与值

- `MATLIST` 表头：`["MATERIAL", "COLOR", "TRANSPARENCY", "TEXTURE"]`（第 4 列追加；前 3 列表头、
  列宽、行值、行序完全不变）。
- 第 4 列值 = 材料行的文档纹理键 `Material.texture`（canonical `<32 lowercase hex>.png|jpg`，
  与 `tables/materials.json` 行 `texture` / `textures/<key>` 同一键），**逐字显示、不截断、不加前缀**；
  无纹理（`None`）→ 空字符串。`render_table` 对每格都会写一个 `AcDbText`（与 `SHEETLIST` 空
  `FORMAT` 格、`BIMTABLE` 缺字段格一致），因此无纹理行写的是**一个空 TEXT 实体**，不是省略、
  不是占位符、不是 `-`/`none`。
- 每行都是普通的 paper 层 0 `LINE`/`TEXT` 单元格，`TEXT_H = 3.5 mm`、`PAD = 1.2 mm`；
  材质行读自 `drawing.materials()`（`MaterialDocument` 序列顺序），与 `MATLIST` 原有行源/顺序一致；
  静态快照，后续改材质/纹理不会自动刷新表。
- `MAT_LIST_ORDER = 920` 不变：重跑只删除并重建活动图纸上 920 band 的旧表；一次事务/一步 undo。

### 2.2 `TEXTURE` 列宽（读实际：`render_table` 不裁剪/不截断任何单元格文本）

- `render_table` 直接把整串文本写为 `AcDbText`，`wrap_width: None`，无按列宽裁剪/省略号逻辑；
  固定 44/50 mm 列宽下 36 字符键（估计 75.6 mm）会越过表格右框线。因此第 4 列采用与
  `REVISIONTABLE` 的 `DATE`/`APPROVED` 列相同的自适应规则（复用同一 `cell_text_width` 估计：
  ASCII `0.6 × 3.5 mm`）：
  `texture_width = clamp(max(24.0, cell_text_width("TEXTURE"), longest_non_empty_key_width + 2.0), 24.0, 80.0)`。
- 无纹理（或只有空串）：`max(14.7, 0 + 2.0) = 14.7` → clamp 到 **24.0 mm**；
  总宽 `55+20+25+24 = 124 mm`。
- 含 canonical 36 字符键（如 `4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png`）：键估计 `75.6 mm`，
  `+2.0 = 77.6` → **77.6 mm**（低于 80 上限）；总宽 `55+20+25+77.6 = 177.6 mm`，
  加锚点后仍在 `MAX_WIDTH = 400 mm` 预算内（必要时仍按 `drawing.tables.width` 具名拒绝）。
- 纹理键只能取 canonical 36 字符形式（`is_valid_texture_key` 拒绝更长/更短/其它扩展名），
  因此 80 mm 上限内总能完整容纳 36 字符键；表格向右扩展、锚点固定。
- 前一列（`TRANSPARENCY` 25 mm）与后一列的边线仍按 `xs` 依次画，列分隔线不变。

### 2.3 未改动边界

- 不改 `Material` / `MaterialDocument` 模型、不改 `write_table`/`render_table`/`check_table`、
  不改列宽/行数/坐标诊断、不改 `drawing.tables.written` / `no_materials` 文案。
- 不改 `MATERIAL NEW/COLOR/TRANSPARENCY/TEXTURE` 命令、payload、前端面板；`BIMTABLE` 的
  `MATERIAL` 列（现有 40 mm、不截断）行为保持原状。

## 3. 新测试（`matlist_texture.rs`，4 项）与旧测试同步

| 测试 | 断言 |
|---|---|
| `matlist_appends_an_empty_texture_column_to_the_old_three_and_undo_removes_it` | 无纹理 `Red` [1,2,3] 0.25：按坐标分组的行恰为 header `["MATERIAL","COLOR","TRANSPARENCY","TEXTURE"]` 与 `["Red","#010203","25%",""]`；8 条表线（3 横 + 5 竖，4 列）；空 TEXT 恰 1 个；右框线 `10+55+20+25+24=134.0`；`undo_depth == 1`；一步 undo 后 920 band 清空 |
| `matlist_writes_the_full_texture_key_in_a_column_wide_enough_for_it` | 带纹理 `Wood` [7,8,9] 0.5（文档纹理库含 `KEY`、`MaterialDocument::set_texture`）：行 4 格 `["Wood","#070809","50%", KEY]`（完整 36 字符键文本实体）；空 TEXT 0 个；右框线 `10+55+20+25+77.6=187.6`（自适应列宽） |
| `matlist_writes_textured_and_plain_rows_side_by_side_in_order` | `Wood`（有纹理）+ `Red`（无纹理）：按序列行序两行分别为 `…25%, KEY` 与 `…0%, ""`；空 TEXT 恰 1 个；`KEY` 文本恰 1 个（只出现在自己行） |
| `matlist_rerun_replaces_its_own_band_without_duplicating_the_texture_column` | 两次 MATLIST：实体数稳定、旧 id 全消失、`TEXTURE` 表头恰 1 个、行内容不变；`undo_depth == 2`；一次 undo 恢复前一表（行内容仍含新列），再 undo 清空 |

既有 `weldcutlist.rs::matlist_writes_the_material_rows_and_refuses_an_empty_table`：保留空材料拒绝
（`drawing.tables.no_materials`）、`"Red"`/`"#010203"`/`"25%"`/`"MATERIAL"` 断言，追加 `"TEXTURE"`
与无纹理行 1 个空 TEXT 单元格断言；旧断言未放宽。

测试夹具按材料测试先例：`DrawingDatabaseBuilder::new` + `insert_layer` + `insert_layout` +
`insert_texture(KEY, …)` + `app_from_builder`，材料经 `MaterialDocument::ensure` / `set_texture`
后 `apply_material_document(..., TransactionId(99), "fixture")`；会话 `active_space = Paper(LayoutId(1))`。
未新增测试辅助文件、未改动其它测试。

## 4. 主控验证命令（本 lane 均 NOT RUN）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r196-matlisttexture
cargo test -p cad-app --lib matlist
cargo test -p cad-app --lib weldcutlist
cargo test -p cad-app --lib material
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

（`cargo test -p cad-app --lib matlist` 覆盖新测试；`cargo test -p cad-app --lib weldcutlist`
覆盖旧 MATLIST 测试与其它的表测试。）

## 5. 风险点

- 本 lane 未跑编译器/测试/clippy/fmt；新测试的 helper（`rows` 按 Y 精确分组、`right_edge` 取
  `max(start.x, end.x)`、`DbEntity` 几何匹配）与 `material_texture_column_width`/`material_list`
  的借用需主控以 `cargo test -p cad-app --lib matlist`、`cargo test -p cad-app --lib weldcutlist`、
  `cargo check -p cad-app --all-targets --locked`、clippy/fmt 验证。
- 行定位依赖 `render_table` 的现行布局（`ROW_H = 8`、`PAD = 1.2`、cell X = 列左界 + 1.2），
  以 `Y` 坐标相等分组、行内按 X 排序；若未来改动共享表格布局，两个测试的预期行内容不受坐标影响，
  但 `right_edge` 的 134.0/187.6 数值断言需同步。
- 纹理列的宽度是**声明估计**（ASCII `0.6 × 3.5 mm`）而非字体实测；渲染器若使用更宽字形，36 字符键
  仍可能视觉上略超列宽，与 `REVISIONTABLE` 的既有估计同一证据边界。
- 未新增 `.ymodel` 保存/重开用例：表是普通 paper `LINE`/`TEXT` 实体（与既有 `MATLIST` 相同的通用
  持久化路径），材料 `texture` 行随 minor 55 既有 codec 保存；如需专门覆盖可后续补。
- 旧测试 `matlist_writes_the_material_rows_and_refuses_an_empty_table` 追加了徽标/空单元格断言，
  若其它分支对 MATLIST 有未同步的“无 TEXTURE 列/空 TEXT 计数为 0”断言需同步。
