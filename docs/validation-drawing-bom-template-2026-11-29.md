# 工程图 BOM 列模板（2026-11-29）

`BOMTEMPLATE` 让插入后的材料明细表具备**列格式**：三个表头文字、三列宽度与单元格字高。
表格按模板重排，非默认模板写入 `tables/drawing-bom-template.json`（`FORMAT_MINOR` 40），
重开后表格与面板保持同一份格式。

## 1. 已接线

- **模板模型**（`drawing_bom.rs`）：`BomTemplate { headers[3], widths[3], text_height }`，默认
  `ITEM/PART/QTY`、`17/103/25 mm`、`3 mm`；校验每个表头 1–24 字节且无控制字符、每列 8–200 mm、
  总宽 ≤400 mm、字高 1.5–12 mm。`DrawingBomTable` 携带模板，`BOMSET`/`BOMDELETE` 保留它。
- **命令**（`BOMTEMPLATE`，与 `BOMSET`/`BOMDELETE` 同属 drawing 工作命令）：
  - `BOMTEMPLATE HEADER <ITEM|PART|QTY> <text>`
  - `BOMTEMPLATE WIDTH <ITEM|PART|QTY> <mm>`
  - `BOMTEMPLATE HEIGHT <mm>`
  - `BOMTEMPLATE RESET`
  未知字段 `drawing.bom_template_field`、未知列 `drawing.bom_slot`、越界值
  `drawing.bom_header`/`drawing.bom_width`/`drawing.bom_text_height`；无表格按
  `drawing.bom_missing`。每次成功编辑一个 revision/一步撤销。
- **重排**：`render_rows` 用模板计算列分割线 x、单元格 x 与字号；表头/行高按字高居中。重复
  `DRAWBOM` 的结构判定改为 `draw_order >= 1000`，改过表头也能识别已存在的表。
- **持久化**：行集仍写 `tables/drawing-bom.json`（minor 39）；仅当模板非默认时写一行
  `tables/drawing-bom-template.json`（minor 40），打开时校验 sheet 一致并装回表格。旧 39 档
  无该表 → 默认模板。
- **前端**：drawing 域“材料明细表”面板新增“列格式”区：每列一个表头输入、宽度输入与“应用”，
  以及字高输入、“恢复默认”。值来自 `cad_status.drawingBom.headers/widths/textHeight`。
- **明确未实现**：表头以外的列（描述/材料/零件号）、列排序/隐藏、多图纸汇总、焊件 BOM、
  模板文件导入导出。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::bom` | PASS（**5 passed**：原 DRAWBOM + 行编辑 + 表头/宽度/字高重排与 RESET + 非法槽位/越界值拒绝） |
| `cargo test -p cad-app --test drawing_bom_roundtrip --locked` | PASS（**3 passed**：行集往返、编辑后行集往返、模板随保存/安装往返） |
| `cargo test -p cad-store-zip --test drawing_bom_minor --locked` | PASS（**3 passed**：minor 39、普通文档 4、模板 → minor 40 并往返） |
| `cargo test -p cad-app --lib --locked` | PASS（**3622 passed**） |
| `cargo test -p cad-domain --locked` / `cad-host --lib` / `cad-ui-core` / `cad-store-zip --lib` / `app-web --lib` | PASS（**295 / 512 / 1007 / 49 / 155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2186 passed**：模板命令行、状态字段校验、托盘槽位） |
| `cargo fmt --all -- --check` / clippy（cad-app、cad-ui-core、cad-store-zip、cad-db、cad-domain，`-D warnings`） / file-size / i18n（3935 keys） / architecture / command-docs / fixture-manifest / `git diff --check` | PASS |
| 域 chrome 基线 | **6/6 0.000%**（软件 Chromium；drawing 无文档基线不含表格内容） |

**验收截图**：`apps/desktop-ui/test/golden/ui/drawing-bom.png`。fixture 在 `BOMSET 1 QTY 5` /
`BOMDELETE 2` 之后执行 `BOMTEMPLATE HEADER PART "PART NAME"`、`BOMTEMPLATE WIDTH ITEM 24`、
`BOMTEMPLATE HEIGHT 4`。图中图纸表头为 `ITEM | PART NAME | QTY`，ITEM 列明显加宽、单元格字高
4 mm，行仍为 `PART_A 5` / `PART_C 1`；左侧面板显示三列的表头/宽度输入、字高 4 与恢复默认。

## 3. NOT VERIFIED / 不在范围

- 只支持三列的位置/宽度/表头/字高；新增列、列排序/隐藏、模板文件导入导出、多图纸汇总、
  零件号派生均未实现，面板不提供入口。
- 模板编辑是会话元数据：撤销表格重排不会回滚模板值（与行集一致，文档已声明）。
- 截图是软件 Chromium 的布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android/Web 运行时
  **NOT VERIFIED**。
