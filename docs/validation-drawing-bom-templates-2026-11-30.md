# 命名 BOM 模板：BOMTEMPLATESAVE/APPLY/DELETE（minor 54，2026-11-30）

文档级**命名列模板**：`BOMTEMPLATESAVE <name>` 捕获活动图纸当前 BOM 的列格式
（三个表头、列宽、额外列宽、字高）为模板；`BOMTEMPLATEAPPLY <name>` 把模板应用到活动图纸并
重排表格；`BOMTEMPLATEDELETE <name>` 删除。模板库写 `tables/bom-templates.json`（minor 54）。
模板**文件**导入/导出仍未实现（库是文档内状态）。

## 1. 已接线

- **SAVE**：活动 paper 图纸必须有非 roll-up BOM（`drawing.bom_missing` / `drawing.bom_rollup`）；
  名称 1–32 位字母/数字/`_-.`；同名覆盖，最多 16 个模板（`drawing.bom_cap`）；不改几何。
- **APPLY**：模板必须存在（`drawing.bom_template_missing`）；把 `template` 装回该图纸的表并走既有
  `rebuild_table`（一个事务/一步撤销、宽度预算校验）。
- **DELETE**：缺失按同一标记拒绝；不影响已应用的表格。
- **持久化**：`tables/bom-templates.json` 行 `{name,headers,widths,extra_widths,text_height}`
  （minor **54**）；打开校验名称唯一与模板合法。
- **前端**：BOM 面板新增“模板”区：已存模板的“应用/×”行 + 模板名输入与“保存模板”；
  状态线新增 `drawingBom.templates: string[]`。
- **明确未实现**：模板文件导入/导出、跨文档共享、模板内列定义（目前只捕获列格式，不捕获
  BOMCOLUMN/BOMDERIVED 定义）、模板重命名。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::bom` | PASS（**11 passed**：保存/重置/应用自定义表头+宽度+字高、缺失/非法名/删除拒绝） |
| `cargo test -p cad-app --test drawing_bom_templates --locked` | PASS（**1 passed**：模板行保存/安装恢复） |
| `cargo test -p cad-store-zip --test drawing_bom_minor --locked` | PASS（**7 passed**：39/40/41/43/50/54 档） |
| `cargo test -p cad-app --lib --locked` | PASS（**3656 passed**） |
| `cad-host` / `cad-ui-core` / `cad-domain` / store / `app-web` | PASS（**521 / 1007 / 295 / 49 / 155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2201 passed**：模板命令行、状态字段） |
| `cargo check --workspace --all-targets --locked` | PASS |
| fmt / clippy（6 crate，`-D warnings`）/ file-size / i18n（3989 keys）/ architecture / command-docs / fixture-manifest / `git diff --check` | PASS |
| 域 chrome 基线 | **6/6 0.000%**（无文档基线无表格，未变） |

**验收截图**：`apps/desktop-ui/test/golden/ui/drawing-bom-template.png`。fixture 先自定义
`PART NAME` 表头、ITEM 宽 24、字高 4，保存模板 `WELD-STD` 后 RESET 再 APPLY：表格恢复
`ITEM | PART NAME | QTY | DESCRIPTION | MATERIAL`、ITEM 24、字高 4；BOM 面板“模板”区列出
`WELD-STD`（应用/删除）与模板名输入/“保存模板”。

## 3. NOT VERIFIED / 不在范围

- 只有文档内模板库；文件导入/导出、跨文档共享、模板内列定义与重命名未实现。
- 模板应用只影响活动图纸的列格式，不改行/列定义本身。
- 截图是软件 Chromium 的布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android/Web 运行时
  **NOT VERIFIED**。仿真域与焊件端部/近端修剪等保持 pending。
