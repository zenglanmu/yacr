# 第 110 轮机械设计域：配置管理器设计表（Design Table）参数 × 配置矩阵 + 覆盖表单

全部验证 **NOT RUN**（本 lane 只编辑源码、测试与文档，由主控统一运行）。

本 lane 只改前端；`rows[].configs` 的宿主投影由同轮 `paramlistmatrix` lane 在 Rust 侧实现。
本轮不新增命令、IPC 通道、ribbon 项或帮助中心条目，不改 `argument-*` grammar / 命令表。

## 数据契约（前端消费侧）

- `cad_param_list` 响应 `rows[]` 新增可选字段
  `configs?: [{ name: string, value: number, status: 'inherited' | 'overridden' | 'suppressed' }]`；
  每个命名配置一个 cell，顺序同顶层 `configurations[]`，`value` 是该配置下的有效值。
- `apps/desktop-ui/src/params/params.ts`：
  - 新增 `ParamConfigCell { readonly name; readonly value; readonly status }`；
  - `ParamRow` 增 `readonly configs: readonly ParamConfigCell[]`；
  - `parseParamListAnswer` 对每行 `fields.configs` 调 `parseConfigCells`：
    - 缺失或非数组 → `[]`（旧 host 无字段时设计表显示 `—` 占位，不伪造值）；
    - cell 需 `name` 为非空字符串、`value` 为有限 number；否则**丢弃该 cell**（不编造值）；
      重复 `name` 只保留首个可用 cell；
    - `status` 保留 host 原 token；缺失/非字符串/空串归一为 `unknown`（与主行 status 的宽容策略一致）；
  - 所有既有字段（`seq/name/kind/unit/value/status`、`configurations[]`、`active`、`total`）规范化语义不变。
- 未知 `status` token 在 UI 经 `paramStatusKey(status)` 返回 `null`，不映射文案；原 token 仍写入
  单元格的 `data-status`。`inherited`/`overridden`/`suppressed` 使用既有
  `parameters.status.*` 文案键。

## 命令构造 helper（`params.ts`）

- `configSetCommand(config: string, target: string, expr: string): string | null`
  → `-PARAMETERS CONFIGSET <configToken> <targetToken> <expr>`。
  - `config` 先 trim（与 `CONFIGNEW/CONFIGRENAME/CONFIGDELETE/CONFIGDESC` 一致），再走
    `paramTargetToken`：含空白加双引号；空名、含双引号、含换行、含控制字符 → `null`。
  - `target` 原样走 `paramTargetToken`（不 trim，保持参数名精确；正整数 seq 字符串同样走 token 规则）；
    含双引号/换行/控制字符/空串/纯空白 → `null`。
  - `expr` trim 后必须非空且不含控制字符（与前端 `isDashParametersArgument` 对整行拒绝控制字符一致）；
    表达式可含空格多 token；细校验（kind、悬空引用、环）由宿主 `param.*` 拒绝。
- `configUnsetCommand(config: string, target: string): string | null`
  → `-PARAMETERS CONFIGUNSET <configToken> <targetToken>`，name/target 规则同上。
- 例：`configSetCommand('Wide wall', 'My width', 'q * 2')`
  → `-PARAMETERS CONFIGSET "Wide wall" "My width" q * 2`；
  `configUnsetCommand('Wide wall', '2')` → `-PARAMETERS CONFIGUNSET "Wide wall" 2`。
- 测试：`apps/desktop-ui/test/design-table.test.ts`（构造、拒绝、与
  `isDashParametersArgument` 的准入一致性）。

## 设计表 UI（`DesignTable.tsx` + `design-table.ts` + `mechanical-design-table.css`）

- `ConfigurationManager.tsx` 现在把已读 `cad_param_list` 的 `rows` 一并存入状态
  （`const [rows, setRows] = useState<readonly ParamRow[]>([])`，`setRows(parsed.rows)` /
  无文档时 `setRows([])`），并在配置列表 `</ul>` 下方渲染
  `<DesignTable configurations={configs} rows={rows} active={active}
  disabled={documentLabel === null} onRefresh={() => void load()} />`。
  **不新增第二个 `cad_param_list` 读取回路**：初始读取与 `documentLabel`/`commandCount` 刷新仍由
  ConfigurationManager 的既有 effect 负责；设计表写入成功后调用 `onRefresh()`（父级 `load()`），
  同时既有 effect 在 `commandCount` 变化时也会重读；不本地 patch 数据。
- 矩阵（只读）：
  - 表头：参数列 + `configurations` 顺序的配置列（配置名 + 活动标记
    `configurations.design_table.active`；活动判定 `config.active || config.name === activeName`）；
  - 行：`rows`（参数名 + kind 摘要，kind 走 `paramKindKey`，未知 token 原样显示；有 unit 时附 ` (unit)`）；
  - 单元格：`designTableCell(row, config)` 按**配置名精确匹配** `row.configs`（不按索引错位），
    `formatDesignTableCell(cell,row)` 用 `formatParamNumber(cell.value)` 去尾零并附行单位；
    缺 cell → `—`（`\u2014`），不伪造值；
  - `data-status` 写入 cell 原 token；`overridden`/`suppressed` 有可见状态标记（`parameters.status.*`）
    与 `title`；`inherited` 无标记；未知 status 不显示文案；
  - 空态：`configurations.length === 0` → `configurations.design_table.empty`；
    `rows.length === 0`（有配置）→ `configurations.design_table.empty_rows`；
    无文档 → `configurations.design_table.no_document`（`role="status"`）；
  - 滚动容器 `.design-table__scroll`（`max-height` + `overflow: auto`），不对行/列作人为上限。
- 覆盖编辑表单（矩阵下方）：
  - 配置 `<select>`（options = 配置名；默认活动配置，否则第一个；props 更新后选择失效则回退）；
  - 参数 `<select>`（options = `rows[].name`，`value=name`；默认第一行）；
  - 表达式 `<input>`（默认空）；
  - “设置覆盖”按钮 → `configSetCommand(configName, paramName, expression)`；
    “清除覆盖”按钮 → `configUnsetCommand(configName, paramName)`；
  - 本地空/无法构造（`command === null`）→ `configurations.design_table.invalid`，不派发；
  - 派发经唯一 `invoke('cad_command', { command })`；`accepted !== true` → 取回答的
    `error`/`reason`/`message` 原文或 `configurations.design_table.refused` 兜底；`invoke` 抛出的
    宿主拒绝原文同显；错误 `<p role="alert">`；
  - 成功后清空表达式（错误在派发前清空）并 `onRefresh()`；
  - 无文档时 `disabled` 阻止派发（`run` 开头 `if (disabled) return;`），`fieldset disabled={formDisabled}`
    同时覆盖无配置/无参数/忙；不自动激活配置；无行内编辑（矩阵 td 不含 input/contentEditable）。
- 状态：`busy` 仅在命令进行中禁用表单，单飞；不依赖 localStorage/fetch/二次 IPC。
- CSS 全部选择器以 `:root[data-domain="mechanical"]` 限定；复用既有 `assembly-mates__field` /
  `assembly-mates__apply-button` / `concept-panel__hint` 样式类，不改自动机/共享样式。

## i18n

- 命名空间沿用既有 `configurations.*`（源码中不存在 `configuration.*` 单数命名空间），新增成对键
  （`crates/cad-ui-core/i18n/{zh-CN,en}.json`，各 15 键，共 10958 键）：
  - `configurations.design_table.heading`（设计表 / Design Table）
  - `configurations.design_table.hint`
  - `configurations.design_table.empty`
  - `configurations.design_table.empty_rows`
  - `configurations.design_table.no_document`
  - `configurations.design_table.matrix`
  - `configurations.design_table.column.param`
  - `configurations.design_table.column.config`
  - `configurations.design_table.active`
  - `configurations.design_table.expr`
  - `configurations.design_table.expr_placeholder`
  - `configurations.design_table.invalid`
  - `configurations.design_table.set`
  - `configurations.design_table.unset`
  - `configurations.design_table.refused`
- 文案精确断言在 `apps/desktop-ui/test/design-table.test.ts`；键集在
  `mechanical-configuration-order.test.ts` 的“Tree Order 键精确集”断言中同步为
  「`configurations.order.*` 精确仍为 8 键 + 其它 `design*table` 键只允许
  `configurations.design_table.*`」；原「Tree Order 菜单无 Design Table 行」断言保留（菜单仍只渲染
  四个 mode；设计表是列表下方的独立 section，不是菜单项）。
- TS/TSX 无硬编码中文；新增文案仅在两份 catalog。

## 边界与已知限制

- 旧 host 缺 `rows[].configs` → 行 `configs = []`，每个配置列单元显示 `—`，不伪造有效值。
- 行内编辑不做（矩阵只读）；配置/参数多时用 `.design-table__scroll` 滚动。
- 覆盖写入不进撤销、随文档保存（复用宿主既有 `CONFIGSET/CONFIGUNSET` 语义，前端不承诺可撤销）。
- 覆盖不会自动激活配置；也不自动改变当前选中/过滤。
- 数据刷新依赖父级 `cad_param_list` 读取（`documentLabel`/`commandCount` effect + 成功后 `onRefresh`），
  若宿主 `accepted:true` 尚未落到 `cad_param_list`，同一命令的 effect 重读会随后刷新；前端不乐观更新。
- `-PARAMETERS CONFIGSET/CONFIGUNSET` 的细语法/拒绝码由宿主（第 109 轮 Rust）负责；本 lane 只按
  现有 `isDashParametersArgument` 形状与控制字符规则做本地准入，不改 grammar。
- 本 lane 未改 Rust（`rows[].configs` 宿主实现由 `paramlistmatrix` lane 提供；在前端未收到该字段前
  所有单元格均为占位）。

## 主控验证命令（由主控运行，本 lane 全部 NOT RUN）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r110-designtableui/apps/desktop-ui
node --test test/design-table.test.ts
node --test test/parameters.test.ts
node --test test/mechanical-configuration-order.test.ts
node --test test/mechanical-configuration-description.test.ts
npm test
npm run build

cd /home/zenglanmu/sources/rust/yacr-worktrees/r110-designtableui
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

- `node --test test/design-table.test.ts`：configs 解析、CONFIGSET/UNSET helper、组件源码断言
  （单 `cad_command` 漏斗/`role=alert`/无文档禁用/无 localStorage/无 CJK/≤1000 行）、i18n 精确文案、
  CSS scoping。
- `node --test test/parameters.test.ts`、`mechanical-configuration-*`：既有精确断言同步后回归。
- `npm test`（`tsc --noEmit` + 全部 `test/*.test.ts`）与 `npm run build`：主控统一跑。
- 本地 `python3 scripts/check-i18n.py`：键集/占位符/静态 `t()` 引用/CJK 扫描。

## 文件清单

- `apps/desktop-ui/src/params/params.ts`（`ParamConfigCell`、`ParamRow.configs`、`parseConfigCells`、
  `configSetCommand`、`configUnsetCommand`）
- `apps/desktop-ui/src/domains/mechanical/design-table.ts`（新，纯 helper）
- `apps/desktop-ui/src/domains/mechanical/DesignTable.tsx`（新，矩阵 + 表单）
- `apps/desktop-ui/src/domains/mechanical/mechanical-design-table.css`（新）
- `apps/desktop-ui/src/domains/mechanical/ConfigurationManager.tsx`（rows 状态 + 渲染 DesignTable）
- `apps/desktop-ui/test/design-table.test.ts`（新）
- `apps/desktop-ui/test/mechanical-configuration-order.test.ts`（受影响精确断言同步）
- `crates/cad-ui-core/i18n/zh-CN.json`、`crates/cad-ui-core/i18n/en.json`（成对新增 15 键）
- `docs/validation-mechanical-ui-r110-designtableui.md`（本文件，全部验证 NOT RUN）
