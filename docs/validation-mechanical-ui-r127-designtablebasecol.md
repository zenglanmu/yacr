# 机械设计域 UI 复刻第 127 轮：设计表只读“基值”列（lane `designtablebasecol`）

分支：`solidworks/r127-designtablebasecol`（基于 main `685acd6f4`，含本轮
`designtablebase` lane 的 `cad_param_list` 行 `base` 字段与前端 `ParamRow.base`）。
本轮只改本 lane 允许的前端源码 / 测试 / i18n 两个目录 / 本验证文档；Rust、`params.ts`、
`argument-commands.ts`、命令词表、`ui-copy-clean-*`、其它面板与命名空间均未改。

## 1. 行为

- 矩阵列顺序：**参数（行标签 + 表头）→ 基值（只读）→ 各命名配置（宿主顺序）**。
  `designTable.ts` 新增纯 helper `designTableColumns(configurations)`，返回
  `param`、`base`、`config`（携带 `ParamConfigRow`）的列描述数组；表头按该数组渲染，
  列数 = 2 + 配置数（原为 1 + 配置数）。配置列仍按精确名称取 `designTableCell(row, config)`，
  基值列不改变配置单元格的取值/编辑/标记逻辑。
- 表头：参数表头之后、配置表头之前新增一个只读表头
  `<th scope="col" className="design-table__base-head">`，文案
  `t('configurations.design_table.base_column')`（zh“基值”/ en "Base"）。
  配置表头继续显示配置名与 `（活动）` 标记。
- 参数行：参数名单元格之后、配置单元格之前新增只读
  `<td className="design-table__base-cell">`，内容 `formatDesignTableBase(row)`，包在
  `.design-table__value` 中。该单元格不含 `<input>`/`<button>`、没有 `onChange`/`onClick`/
  `onKeyDown`/`disabled`/`editable`，不渲染编辑控件、不派发命令、不改数据流。
- 格式化：新增 `formatDesignTableNumber(value, row)`，`formatDesignTableCell` 与
  `formatDesignTableBase` 共用它。规则与既有配置单元格一致：`formatParamNumber(value)`
  去掉整数 `.0`、保留小数与指数表示、不发明精度，`row.unit !== null` 时追加 ` ${unit}`
  （`6 mm`）；`-0` 显示 `0`；非有限值（`NaN`/`±Infinity`）统一显示 `—`（`formatParamNumber`
  的占位符，且不再拼接单位）。解析层 `parseParamListAnswer` 对非有限/缺失 `base` 仍回退
  `0`（lane `designtablebase` 既有行为，本 lane 未改 `params.ts`）。
- 空配置（`configurations.length === 0`）：
  - `rows.length === 0` 时保持原提示（无配置用 `empty`，有配置无行用 `empty_rows`），不渲染表格。
  - `rows.length > 0` 时保留原 `configurations.design_table.empty` 提示，同时渲染矩阵：
    表头为“参数”“基值”两列（配置列映射为空），每行一个参数标签 + 一个基值单元格。
    原实现此时只显示提示、不渲染表格；本轮按“空配置仍有参数 + 基值两列”调整。
  - 原实现没有占位行 / `colspan`，本轮也不新增。
- 不改：导出/导入行、编辑表单、只读/disabled 逻辑、`run` 漏斗、数据流、i18n 其它键与 hint。
  组件唯一 `invoke('cad_command', …)` 调用点数仍为 1。

## 2. 文件清单

| 文件 | 变更 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/design-table.ts` | 100→140 行：新增 `DesignTableColumn`、`designTableColumns`、`formatDesignTableNumber`、`formatDesignTableBase`；`formatDesignTableCell` 改用共享格式化（非有限值不再拼单位）。 |
| `apps/desktop-ui/src/domains/mechanical/DesignTable.tsx` | 466→494 行：表头改用 `designTableColumns(configurations)`（参数 → 基值 → 配置），行内参数名后新增只读基值 `<td>`；空配置且参数非空时保留 `empty` 提示并渲染两列矩阵。 |
| `apps/desktop-ui/src/domains/mechanical/mechanical-design-table.css` | 230→239 行：新增 `.design-table__base-head`、`.design-table__base-cell`（mechanical 域限定；基值列 `tabular-nums`）。 |
| `crates/cad-ui-core/i18n/zh-CN.json` | 新增 `configurations.design_table.base_column` = `基值`（命名空间 31→32 键；总键 11005→11006）。 |
| `crates/cad-ui-core/i18n/en.json` | 新增 `configurations.design_table.base_column` = `Base`（同上）。 |
| `apps/desktop-ui/test/design-table.test.ts` | 796→798 行：仅同步受影响精确断言（见 §4）。 |
| `apps/desktop-ui/test/design-table-import.test.ts` | 238→239 行：设计表键清单加 `base_column`、31→32（grep 发现的受影响精确清单测试，最小同步）。 |
| `apps/desktop-ui/test/design-table-base-column.test.ts` | 新文件 229 行：纯列顺序/格式化/解析测试 + 组件源码位置与只读断言 + CSS 域限定 + i18n 精确文案 + 文件大小。 |
| `docs/validation-mechanical-ui-r127-designtablebasecol.md` | 本文件。 |

## 3. i18n

- 新增 1 键：`configurations.design_table.base_column`（zh“基值”/ en "Base"）。
- `configurations.design_table.*` 键数 31→32；两个目录总键数 11005→11006，键集一致。
- `configurations.design_table.hint` 未改（未新增 hint 断言同步）。

## 4. 测试同步（旧 → 新）

| 断言 | 旧 | 新 |
|---|---|---|
| `design-table.test.ts` exact `expected` 键 | 31 Design Table keys | 32 Design Table keys（加 `base_column` 条目 `['基值','Base']`） |
| `design-table.test.ts` 模型源码断言 | `formatParamNumber(cell.value)` | `formatParamNumber(value)`（格式化已抽到共享 helper） |
| `design-table-import.test.ts` `tableKeys` | 31 键 | 32 键（加 `configurations.design_table.base_column`） |

未放宽任何既有断言：`<input` 仍 4、`disabled={disabled || busy}` 仍 10、
`assembly-mates__apply-button` 仍 6、`design-table__cell-action` 仍 2、
`design-table.test.ts` 中矩阵/编辑/导出/导入断言均保持。

新测试 `design-table-base-column.test.ts` 覆盖：

- `designTableColumns(['Thin','Wide wall'])` → `param, base, config:Thin, config:Wide wall`；
  空配置 → `param, base`。
- `formatDesignTableBase`：整数（`20 mm`）、小数（`2.5 mm`）、`0`/`-0`、负值、无单位、
  指数（复用 `formatParamNumber`）、`NaN`/`±Infinity` → `—`；与同值配置单元格输出一致。
- `parseParamListAnswer`：`base` 保留；缺失/非有限 `base` 回退 `0`。
- 组件源码：表头分支 `param < base < config`（顺序 + 文案键 + `design-table__base-head`）；
  tbody 中 `th[scope=row] < td.design-table__base-cell < configurations.map`；
  基值单元格含 `formatDesignTableBase(row)` 且无 input/button/onChange/onClick/disabled；
  base 类各 1 处；`<input` 仍 4、busy disabled 仍 10；空配置提示后仍渲染 `.design-table__scroll`；
  无 CJK、无 `enum`/`namespace`、相对导入带扩展名。
- CSS：`.design-table__base-head` / `.design-table__base-cell` 存在且所有选择器以
  `:root[data-domain="mechanical"]` 限定。
- i18n：`design_table` 命名空间 32 键、`base_column` 两目录精确值。
- 行数：`DesignTable.tsx` / `design-table.ts` / CSS / 新测试均 ≤1000 行。

## 5. 主控验证命令（本 lane 全部 NOT RUN）

按 lane 约束，本子智能体**未运行**任何 `cargo test`/`cargo build`/`cargo check`/
`npm test`/`npm run build`/`npx tsc`/截图命令。以下命令全部 **NOT RUN**，由主控在合并后运行：

```bash
# 前端目标测试
(cd apps/desktop-ui && node --test test/design-table-base-column.test.ts test/design-table.test.ts test/design-table-import.test.ts test/design-table-import-command.test.ts test/design-table-export.test.ts test/mechanical-configuration-order.test.ts)
# 前端全量（含 tsc --noEmit）
(cd apps/desktop-ui && npm test)
# 前端构建
(cd apps/desktop-ui && npm run build)
# 门禁
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-architecture.py
```

## 6. 风险点

- 表头渲染由直接 `configurations.map` 改为 `designTableColumns(configurations).map`；
  配置表头仍输出配置名 + 活动标记，但若其他测试精确匹配旧表头源码片段需同步。
- 空配置且参数非空时现在会渲染“参数 + 基值”矩阵（原仅提示）；若主控期望保留“空配置不渲染表”，
  需回退 `DesignTable.tsx` 条件分支（基值列在配置存在时仍正常）。
- `formatDesignTableCell` 对非有限 `value` 的输出从 `— <unit>` 变为 `—`（解析层会丢弃非有限
  配置单元格，正常路径不可达；仅防御行为变化）。
- `design-table-import.test.ts` 不在 lane 原始“只改”清单内，但其精确键清单（31）会因新键失败，
  故做最小同步（加 1 键、31→32）。
- 未运行 tsc/测试/构建，类型与运行时结论 **NOT RUN**；所有验证待主控。
