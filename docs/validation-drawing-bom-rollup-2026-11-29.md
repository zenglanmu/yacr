# 跨图纸 BOM 汇总：BOMROLLUP（minor 43，2026-11-29）

`BOMROLLUP` 在**没有 BOM 的活动图纸**上，把所有其它图纸的 BOM 行按零件名相加，生成一张只读的
汇总表（ITEM/PART/QTY），并把来源 sheet 写进 `tables/bom-rollup.json`（minor 43）。派生列、额外列
汇总与逐源数量仍是显式 pending。

## 1. 已接线

- **命令**：`BOMROLLUP`（无参数、活动 paper 图纸）。拒绝：非图纸 `drawing.no_sheet`、本图纸已有
  BOM `drawing.bom_exists`、其它图纸没有任何 BOM `drawing.bom_rollup_sources`、行数超预算
  `drawing.bom_cap`。
- **聚合**：只取非 roll-up 表；按 part 名累计 QTY（排序后重编号 1..n），上限 64 行。忽略每行的
  额外列 `values`，也忽略文档的 `BOMCOLUMN` 定义（汇总表只画三列，派生/额外列待实现）。
- **只读**：`DrawingBomTable.rollup = true` 带 `sources`；`BOMSET`/`BOMDELETE`/`BOMTEMPLATE`
  按 `drawing.bom_rollup` 拒绝，`BOMCOLUMN` 重排时跳过汇总表。重复 `BOMROLLUP` 在本图纸已有表时
  拒绝（刷新需删除/重建或新图纸，删除工具仍 pending）。
- **持久化**：正常表仍写 `tables/drawing-bom.json`；汇总表单独写 `tables/bom-rollup.json`
  （minor **43**，行含 `sheet`、`sources`、`rows`）。打开时先解码普通表，再装回汇总表并校验 layout；
  汇总行的 VALUES 不参与。
- **前端**：drawing ribbon 新增真实“汇总材料明细表”按钮（`BOMROLLUP`）；BOM 面板对汇总表显示
  “来自 N 张图纸的只读汇总”，禁用行编辑/删除并隐藏列定义/格式区；状态线新增
  `drawingBom.rollup`/`sources`。
- **明确未实现**：派生列（重量/材料库/零件号）、额外列汇总、逐源数量列、汇总刷新/删除 UI、
  模板文件、多图纸 BOM 的自动更新。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::bom` | PASS（**9 passed**：含汇总 2+5=7、1+1=2、来源 2、只读拒绝三连、无来源/已有表拒绝） |
| `cargo test -p cad-app --test drawing_bom_rollup --locked` | PASS（**1 passed**：汇总与 sources 保存重开，数量 4） |
| `cargo test -p cad-store-zip --test drawing_bom_minor --locked` | PASS（**5 passed**：39/40/41/43 档与往返） |
| `cargo test -p cad-app --lib --locked` | PASS（**3643 passed**） |
| `cad-host` / `cad-ui-core` / `cad-domain` / store / `app-web` | PASS（**513 / 1007 / 295 / 49 / 155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2192 passed**） |
| `cargo check --workspace --all-targets --locked` | PASS |
| fmt / clippy（6 crate，`-D warnings`）/ file-size / i18n（3953 keys）/ architecture / command-docs / fixture-manifest / `git diff --check` | PASS |
| 域 chrome 基线 | **6/6 0.000%**（drawing 基线因 ribbon 新增按钮已更新；软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/drawing-bom-rollup.png`。fixture 为三张图纸：
Sheet1 BOM（PART_A 2、PART_B 1），Sheet2 BOM 改 PART_A 数量为 5，Sheet3 `BOMROLLUP`。
截图为 Sheet3：标题 `BOM ROLLUP`，表格 `PART_A 7` / `PART_B 2`，Sheets 面板显示 3 张图纸；
BOM 面板显示“来自 2 张图纸的只读汇总”，行按钮禁用。

## 3. NOT VERIFIED / 不在范围

- 只汇总 ITEM/PART/QTY；派生列、额外列、逐源数量与自动刷新/删除未实现，汇总表不可编辑。
- 来源表变化不会自动更新汇总（重新运行需新图纸或被拒绝）。
- 截图是软件 Chromium 的布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android/Web 运行时
  **NOT VERIFIED**。焊件/仿真域未实现。
