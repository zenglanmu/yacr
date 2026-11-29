# 工程图 BOM 行编辑（2026-11-29）

`DRAWBOM` 插入的表格从“只读派生”变为可编辑行集：`BOMSET` 改数量或零件名，
`BOMDELETE` 删除一行并重编号；表格几何按新行集在一个事务内重建，行集写入
`tables/drawing-bom.json`（`FORMAT_MINOR` 39），重开后表格与面板都显示编辑后的行。

## 1. 已接线

- **行集模型**（`drawing_bom.rs`）：`BomRow { item, part, quantity }` +
  `DrawingBomTable { sheet, rows }`，校验非空、≤64 行、item 非零且唯一、part 非空且
  ≤128 字节、quantity ≤ 1e6；未知 JSON 键/跨图纸行按 `drawing.bom_row` /
  `drawing.bom_sheet` 拒绝。
- **`BOMSET <item> QTY <n>` / `BOMSET <item> PART <name>`**：仅活动 paper 图纸；无表格按
  `drawing.bom_missing`、未知 item 按 `drawing.bom_item`、未知字段按 `drawing.bom_field`
  拒绝；QTY 非无符号整数或超预算按 `drawing.bom_quantity`，PART 空/超长按
  `drawing.bom_part`。
- **`BOMDELETE <item>`**：删除后重编号（保留次序），删空表格按 `drawing.bom_empty` 拒绝。
- **表格重建**：删除旧 `draw_order >= 1000` 的 BOM 实体，按行集重写网格与 ITEM/PART/QTY
  TEXT；`DRAWBOM` 与两次编辑共用 `render_rows`，避免几何与行集分叉。
- **持久化**：`tables/drawing-bom.json` 随快照写出（minor 39），打开时解码并校验 sheet
  存在；`cad_status.drawingBom` 投影活动图纸的行集。
- **前端**：drawing 域托盘新增“材料明细表”面板，逐行显示 `#item`、零件名、数量输入、
  应用（`BOMSET`）与删除（`BOMDELETE`）按钮；行集为空时提示先运行 `DRAWBOM`。ribbon 原有
  “编辑材料明细表”pending 项与其 i18n 键已删除（编辑是真实面板，不再占 pending 位）。
- **明确未实现**：BOM 模板/表头格式/列自定义、零件号派生规则、多图纸汇总、焊件 BOM；
  撤销表格几何不会回滚行集本身（行集是会话元数据，与 mates 同类，已在文档声明）。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::bom` | PASS（**3 passed**：原 DRAWBOM 契约 + 编辑/删除/重编号 + 删空拒绝） |
| `cargo test -p cad-app --test drawing_bom_roundtrip --locked` | PASS（**2 passed**：保存/安装往返 + 编辑后的行集往返） |
| `cargo test -p cad-store-zip --test drawing_bom_minor --locked` | PASS（**2 passed**：有行集 → minor 39；普通文档保持 minor 4） |
| `cargo test -p cad-app --lib --locked` | PASS（**3620 passed**） |
| `cargo test -p cad-domain --locked` / `cad-host --lib` / `cad-ui-core` / `cad-store-zip --lib` / `app-web --lib` | PASS（**295 / 512 / 1007 / 49 / 155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2185 passed**：含 BOM 行校验、写命令行、托盘槽位契约） |
| `cargo fmt --all -- --check` / clippy（cad-app、cad-ui-core、cad-store-zip、cad-db、cad-domain，`-D warnings`） / file-size / i18n（3930 keys） / architecture / command-docs / fixture-manifest / `git diff --check` | PASS |
| 域 chrome 基线 | **6/6 0.000%**（drawing 基线因新增面板已更新；软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/drawing-bom.png`（随后加入了列模板，
见 `validation-drawing-bom-template-2026-11-29.md`；当前截图同时展示模板）。fixture 为 100×60 模型、
三个块引用（`PART_A`×2、`PART_B`×1、`PART_C`×1）、`MAKEDRAWING` + `DRAWBOM`，然后
`BOMSET 1 QTY 5` 与 `BOMDELETE 2`。截图中图纸表格为 `PART_A 5` / `PART_C 1`（删除后
重编号为 1/2），左侧“材料明细表”面板显示两行可编辑数量与删除按钮，标题栏仍为 `BOM DEMO`。

## 3. NOT VERIFIED / 不在范围

- 模板、表头文案/列宽自定义、格式化、零件号生成规则、多图纸 BOM 汇总、BOM 与装配配置的
  联动均未实现（面板与命令都不假装支持）。
- 行集是会话元数据：撤销一次表格重建会恢复旧几何，但行集停留在最近一次编辑（文档已声明，
  不做“行编辑可撤销”的承诺）。
- 截图是软件 Chromium 的布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android/Web
  运行时 **NOT VERIFIED**。
