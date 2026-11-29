# 工程图 BOM 派生列：BOMDERIVED（minor 50，2026-11-30）

文档级派生列：`QTY × <额外列数值>`（例如 `TOTAL = QTY × WEIGHT`）。定义写
`tables/drawing-bom-derived.json`（minor 50），表格渲染与 `cad_status` 投影共用同一个计算函数，
派生单元格只读。

## 1. 已接线

- **命令**：`BOMDERIVED ADD <KEY> <HEADER> <SOURCE>` / `BOMDERIVED DELETE <KEY>`；key 1–16 位
  大写/数字/下划线且不与内置或额外列重名；source 必须是**已定义额外列**（`drawing.bom_source`）；
  最多 4 个派生列（`drawing.bom_cap`）、重复 `drawing.bom_column_exists`、缺失删除
  `drawing.bom_derived_missing`。
- **计算**：`BomDerivedColumn::value(row)` = `quantity × source`，source 单元格必须是有限数值，
  否则该单元格留空（不猜）。渲染 `format!("{:.2}")`，状态线同样输出该字符串。
- **只读**：`BOMSET <item> <派生键> ...` 按 `drawing.bom_derived` 拒绝；删除被派生列引用的额外列
  按 `drawing.bom_source_in_use` 拒绝。列变化在一个事务里重排所有非汇总表。
- **持久化**：`tables/drawing-bom-derived.json` 行 `{key,header,source}`（minor **50**）；打开时
  校验 key 唯一且 source 存在于已加载额外列，否则拒绝打开（`drawing.bom_source`）。
- **前端**：BOM 面板每行显示只读派生值（`TOTAL 5.00`），状态线新增
  `drawingBom.derivedColumns[{key,header,width,source}]` 与行 `derived`；目录编辑仍走命令行。
- **明确未实现**：任意公式/多源表达式、质量/重量从 body 自动求值、派生列宽度编辑、跨图纸汇总的
  派生列、模板文件。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::bom` | PASS（**10 passed**：`QTY×WEIGHT` 渲染 5.00/0.75、只读拒绝、来源删除拒绝、重复/缺失/未知来源拒绝） |
| `cargo test -p cad-app --test drawing_bom_derived --locked` | PASS（**1 passed**：派生列保存/安装并重渲染 5.00） |
| `cargo test -p cad-store-zip --test drawing_bom_minor --locked` | PASS（**6 passed**：39/40/41/43/50 档） |
| `cargo test -p cad-app --lib --locked` | PASS（**3653 passed**） |
| `cad-host` / `cad-ui-core` / `cad-domain` / store / `app-web` | PASS（**518 / 1007 / 295 / 49 / 155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2198 passed**：派生列表/行值状态校验） |
| `cargo check --workspace --all-targets --locked` | PASS |
| fmt / clippy（6 crate，`-D warnings`）/ file-size / i18n（3976 keys）/ architecture / command-docs / fixture-manifest / `git diff --check` | PASS |
| 域 chrome 基线 | **6/6 0.000%**（无文档基线无表格内容，未变） |

**验收截图**：`apps/desktop-ui/test/golden/ui/drawing-bom-derived.png`。fixture 在 BOM 表中加
`DESCRIPTION/MATERIAL/WEIGHT` 三个额外列与 `TOTAL` 派生列（`QTY×WEIGHT`）：图纸表头为
`ITEM | PART NAME | QTY | DESCRIPTION | MATERIAL | WEIGHT | TOTAL`，三行 TOTAL 为
`5.00` / `0.75` / `1.20`；BOM 面板中每行显示只读 `TOTAL` 值。

## 3. NOT VERIFIED / 不在范围

- 只有固定 `QTY × 单列数值` 公式；无任意表达式、质量/重量自动求值、派生列宽编辑、汇总表派生列、
  模板文件。
- 派生值是渲染/状态层的纯函数，不写回行数据；修改来源值立即重算。
- 截图是软件 Chromium 的布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android/Web 运行时
  **NOT VERIFIED**。仿真域与焊件端部修剪仍未实现。
