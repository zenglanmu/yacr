# 工程图 BOM 额外列：DESCRIPTION / MATERIAL（minor 41，2026-11-29）

`BOMCOLUMN` 定义**文档级额外列**（最多 4 个），`BOMSET <item> <KEY> <value>` 写行值，
`BOMTEMPLATE WIDTH <KEY> <mm>` 给额外列设本图纸宽度；列变化在同一事务里重排所有图纸的表格。
有额外列时表格锚在标题栏上方，避免与标题栏重叠。

## 1. 已接线

- **列定义**（`app_drawing_bom_columns.rs`）：`BOMCOLUMN ADD <KEY> [HEADER]` /
  `BOMCOLUMN DELETE <KEY>`；键 1–16 位大写字母/数字/下划线且不能是 ITEM/PART/QTY
  （`drawing.bom_column`）、最多 4 列（`drawing.bom_cap`）、重复 `drawing.bom_column_exists`、
  未定义列 `drawing.bom_column_missing`、未知动作 `drawing.bom_column_action`。
- **持久化**：定义写 `tables/drawing-bom-columns.json`（minor **41**），行值写
  `tables/drawing-bom.json` 的 `values` 对象（键/值校验，空值省略）；模板的额外列宽度写
  `tables/drawing-bom-template.json` 的 `extra_widths`（缺省 35 mm）。删列保留行的休眠值，
  重新加列时恢复显示。
- **行编辑**：`BOMSET <item> <KEY> <value>` 支持任意已定义额外列（值 ≤128 字节、无控制字符；
  空值清除该键）；未定义键仍按 `drawing.bom_field` 拒绝。
- **重排**：ADD/DELETE 重渲染每个 sheet 的表（一个事务/一步撤销）；列宽总和（含额外列）>400 mm
  按 `drawing.bom_width` 拒绝。有额外列时表格基线从 `BOM_Y=12` 移到 `BOM_Y_WIDE=50`，位于标题栏上方。
- **前端**：BOM 面板每行显示额外列值输入；“列定义”区可添加（键/表头）或删除列；“列格式”区可改
  额外列宽度。状态线新增 `drawingBom.extraColumns[{key,header,width}]` 与行 `values`。
- **明确未实现**：列排序/隐藏、列模板文件导入导出、零件号/重量等派生列、跨图纸 BOM 汇总、
  表头换行/对齐。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::bom` | PASS（**7 passed**：原 BOM/编辑/模板 + 额外列添加/值/宽度/删列隐藏 + 保留值/拒绝） |
| `cargo test -p cad-app --lib --locked tests::drawing::multisheet` | PASS（**4 passed**，含列变化重排两张图纸） |
| `cargo test -p cad-app --test drawing_multisheet --locked` | PASS（**1 passed**：列/值随保存重开） |
| `cargo test -p cad-store-zip --test drawing_bom_minor --locked` | PASS（**4 passed**：39/40/41 档与往返） |
| `cargo test -p cad-app --lib --locked` | PASS（**3638 passed**） |
| `cargo test -p cad-ui-core --locked` / `cad-domain` / `cad-host --lib` / `cad-store-zip` / `app-web --lib` | PASS（**1007 / 295 / 512 / 49 / 155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2190 passed**：额外列命令行、状态校验） |
| `cargo fmt --all -- --check` / clippy（5 crate，`-D warnings`） / file-size / i18n（3948 keys） / architecture / command-docs / fixture-manifest / `git diff --check` | PASS |
| 域 chrome 基线 | **6/6 0.000%**（软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/drawing-bom-columns.png`。fixture 为 100×60 模型
与 `PART_A/B/C` 块引用，`MAKEDRAWING` + `DRAWBOM`，然后 `BOMCOLUMN ADD DESCRIPTION/MATERIAL` 并
写入行值（`MOUNT BRACKET`/`AL 6061-T6` 等）。图纸左下（标题栏上方）表格为
`ITEM | PART NAME | QTY | DESCRIPTION | MATERIAL` 三行；左侧 BOM 面板显示行值输入、列定义
（DESCRIPTION/MATERIAL 可删除、可添加）与列格式宽度。

## 3. NOT VERIFIED / 不在范围

- 只有文本额外列；无派生列（重量/材料库）、列排序/隐藏、模板文件、跨图纸汇总与表头换行。
- 表格宽度上限 400 mm；超过按 `drawing.bom_width` 拒绝（有额外列时锚点固定在标题栏上方）。
- 截图是软件 Chromium 的布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android/Web 运行时
  **NOT VERIFIED**。
