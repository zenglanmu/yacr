# 第 111 轮机械设计域：设计表抑制/取消抑制与矩阵单元格快捷操作（仅前端）

全部验证 **NOT RUN**（本 lane 只编辑源码、测试与文档，由主控统一运行）。

本 lane 只改前端（`apps/desktop-ui` + i18n 两目录）。`-PARAMETERS CONFIGSUPPRESS /
CONFIGUNSUPPRESS` 的宿主端语法与语义由同轮 `configsuppress` lane 在 Rust 侧 +
`argument-extras-grammar.ts` 实现；本 lane 只构造并派发这两条命令文本，不改 grammar、命令表、
ribbon、帮助中心，不新增命令名或 IPC 通道。

## 命令构造 helper（`apps/desktop-ui/src/params/params.ts`）

- 抽取私有 `configTargetCommand(verb, config, target): string | null`，统一
  `CONFIGUNSET` / `CONFIGSUPPRESS` / `CONFIGUNSUPPRESS` 的 name/target 规则：
  - `config` 先 trim，再走 `paramTargetToken`（含空白加双引号；空名、含双引号、含换行 → `null`），
    与 `configSetCommand` 的 config token 规则一致；
  - `target` 原样走 `paramTargetToken`（不 trim，保持参数名精确；空串/纯空白/双引号/换行 → `null`）；
  - `config` 或 `target` 含 C1 控制字符 → `null`（复用 `CONTROL_CHARACTER`）。
- `configUnsetCommand(config, target)` 改为调用 `configTargetCommand('CONFIGUNSET', …)`，输出不变。
- 新增 `configSuppressCommand(config, target)` →
  `-PARAMETERS CONFIGSUPPRESS <configToken> <targetToken>`（无 expr）。
- 新增 `configUnsuppressCommand(config, target)` →
  `-PARAMETERS CONFIGUNSUPPRESS <configToken> <targetToken>`（无 expr）。
- 例：`configSuppressCommand('Wide wall', 'My width')` →
  `-PARAMETERS CONFIGSUPPRESS "Wide wall" "My width"`；
  `configUnsuppressCommand('  Thin  ', '2')` → `-PARAMETERS CONFIGUNSUPPRESS Thin 2`。
- `configSetCommand` 未改（expr 仍 trim 后必须非空且无控制字符）。
- 测试全部放 `apps/desktop-ui/test/design-table.test.ts`（`parameters.test.ts` 不动）：
  构造、config 引号/trim 等价于 CONFIGSET、target 精确规则、空 config/空 target/双引号/换行/制表符
  → `null`。不新增 `isDashParametersArgument` 断言（该 grammar 由 `configsuppress` lane 修改）。

## 设计表 UI（`apps/desktop-ui/src/domains/mechanical/DesignTable.tsx`）

- 表单（同一 `<fieldset className="design-table__form" disabled={formDisabled}>`）按钮顺序固定为：
  1. 设置覆盖（`setOverride` → `configSetCommand(configName, paramName, expression)`）
  2. 清除覆盖（`clearOverride` → `configUnsetCommand(configName, paramName)`）
  3. 抑制（`suppressOverride` → `run(configSuppressCommand(configName, paramName))`）
  4. 取消抑制（`unsuppressOverride` → `run(configUnsuppressCommand(configName, paramName))`）
  - 四个按钮都用既有 `assembly-mates__apply-button` 类，且各自 `disabled={formDisabled}`
    （`formDisabled = disabled || busy || configName === '' || paramName === ''`；fieldset 本身同样
    禁用）。按钮文案 `t('configurations.design_table.suppress')` /
    `t('configurations.design_table.unsuppress')`。
  - 抑制/取消抑制不需要表达式；`run` 的成功分支仍统一 `setExpression('')` + `onRefresh()`
    （对 set/unset/suppress/unsuppress 一致，保持简单；不乐观更新矩阵）。
- 矩阵单元格快捷操作（`<td>` 内、状态文案之后）：
  - 仅 `cell !== null && cell.status === 'overridden'` → 按钮 `design-table__cell-action`，文案
    `t('configurations.design_table.unset')`，`aria-label` = `t('configurations.design_table.cell_clear_label', { param: row.name, config: config.name })`，
    `onClick` → `run(configUnsetCommand(config.name, row.name))`。
  - 仅 `cell !== null && cell.status === 'suppressed'` → 按钮 `design-table__cell-action`，文案
    `t('configurations.design_table.unsuppress')`，`aria-label` =
    `t('configurations.design_table.cell_unsuppress_label', { param: row.name, config: config.name })`，
    `onClick` → `run(configUnsuppressCommand(config.name, row.name))`。
  - `inherited` / `unknown` / 未知 status / `null` cell 不渲染按钮（`data-status` 与状态标记逻辑不变）。
  - 快捷按钮 `disabled={disabled || busy}`：无文档时禁用，命令进行中（`busy`）禁用；`run` 开头仍
    `if (disabled) return;` 兜底。
  - 快捷按钮**不改变**表单选中的配置/参数：不调用 `setSelectedConfig` / `setSelectedParam`
    （测试断言这两个 setter 全文件各只出现 1 次，即两个 `<select>` 的 `onChange`）。
  - 所有派发仍走唯一 `invoke('cad_command', { command })` 漏斗（测试断言 `invoke(` 仅 1 处）；
    成功清表达式 + `onRefresh()`，失败 `role="alert"` 展示宿主原文或 `refused` 兜底。
  - 单元格按钮无父级点击处理，未加 `e.stopPropagation()`（不需）。
- 无文档：`disabled` → 快捷按钮禁用、表单 fieldset 禁用、`run` 直接返回，不派发。
- `design-table.ts` 未改（只读 helper）。`ConfigurationManager.tsx` 未改（继续传
  `configurations/rows/active/disabled/onRefresh`；刷新仍由父级 `cad_param_list` 读取）。

## i18n（`crates/cad-ui-core/i18n/{zh-CN,en}.json` 成对新增，各 19 个 `configurations.design_table.*` 键）

新增 4 键（两目录键集/占位符一致，总键数各 10961）：

| 键 | zh-CN | en |
|---|---|---|
| `configurations.design_table.suppress` | 抑制 | Suppress |
| `configurations.design_table.unsuppress` | 取消抑制 | Unsuppress |
| `configurations.design_table.cell_clear_label` | `清除 {param} 在 {config} 的覆盖` | `Clear the override of {param} in {config}` |
| `configurations.design_table.cell_unsuppress_label` | `取消抑制 {param} 在 {config}` | `Unsuppress {param} in {config}` |

- `configurations.design_table.hint` 更新为提及抑制/取消抑制与单元格快捷操作
  （经 `-PARAMETERS CONFIGSET / CONFIGUNSET / CONFIGSUPPRESS / CONFIGUNSUPPRESS`）。
- `apps/desktop-ui/test/design-table.test.ts` 的精确键集/文案断言已同步（19 键）。
- TS/TSX 无硬编码中文；占位符使用既有 `{name}` 规则（`i18n.ts` `formatMessage`）。

## CSS（`apps/desktop-ui/src/domains/mechanical/mechanical-design-table.css`）

- 新增全部以 `:root[data-domain="mechanical"]` 限定的选择器：
  - `.design-table__cell-action`（紧凑小按钮：`font: inherit`/10px、`line-height: 16px`、
    `padding: 0 4px`、`border: 1px solid var(--line)`、`border-radius: 3px`、`background: var(--field)`）；
  - `.design-table__cell-action:disabled`（`opacity: .55`、`cursor: default`）；
  - `.design-table__cell-action:focus-visible`（`outline: 1px solid var(--focus)`）；
  - `.design-table__cell.is-suppressed .design-table__cell-action`（重置抑制单元格的
    `line-through` / `text-disabled`，让“取消抑制”按钮仍可读）。
- 复用既有 `assembly-mates__apply-button` / `concept-panel__hint` 样式，不改共享样式。

## 测试（`apps/desktop-ui/test/design-table.test.ts`）

- 新增 `configSuppressCommand` / `configUnsuppressCommand` 构造与拒绝测试（含 config 引号/trim、
  target 精确规则、null 边界）。
- 组件源码断言新增：表单四按钮顺序（`setOverride < clearOverride < suppressOverride <
  unsuppressOverride`）、`disabled={formDisabled}` 5 处（fieldset + 4 按钮）、
  `assembly-mates__apply-button` 4 处、`configSuppressCommand(configName, paramName)` /
  `configUnsuppressCommand(configName, paramName)` 经 `run`；单元格快捷按钮仅
  `overridden`/`suppressed` 两个分支、`design-table__cell-action` 2 处、
  `configUnsetCommand(config.name, row.name)` / `configUnsuppressCommand(config.name, row.name)`、
  aria 键与 `{ param, config }` 值、`disabled={disabled || busy}` 2 处、`setSelectedConfig(` /
  `setSelectedParam(` 各 1 处、`invoke(` 仍 1 处；既有单漏斗/无 CJK/无 localStorage/无 fetch/
  `role="alert"`/`formDisabled` 断言保留。
- CSS 断言新增 `.design-table__cell-action`；i18n 精确断言同步 19 键 + 新 hint；文件行数断言保留
  （`DesignTable.tsx` 305、`design-table.test.ts` 543、`params.ts` 449、CSS 168，均 ≤1000）。

## 边界与已知限制

- 命令在宿主端的语义（拒绝码、覆盖/抑制交互、与 `cad_param_list` 的 `status` 投影）由同轮
  `configsuppress` lane 提供；本 lane 仅保证命令文本与交互经既有 `cad_command` 渠道送出。
- 命令被接受后依赖父级 `onRefresh()` 的 `cad_param_list` 重读；前端不乐观更新。若宿主
  `accepted:true` 尚未落到 `cad_param_list`，不会本地伪造新状态。
- 抑制/清除与既有覆盖写入一样不进撤销、随文档保存（不承诺可撤销）。
- 矩阵仍不做行内编辑（无 input/contentEditable）；快捷按钮只发命令，不修改表单选择。
- `unknown` status 不渲染快捷操作按钮（原 token 仍进 `data-status`）。

## 主控验证命令（由主控运行，本 lane 全部 NOT RUN）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r111-designtableactions/apps/desktop-ui
node --test test/design-table.test.ts
node --test test/parameters.test.ts
node --test test/mechanical-configuration-order.test.ts
node --test test/mechanical-configuration-description.test.ts
npm test
npm run build

cd /home/zenglanmu/sources/rust/yacr-worktrees/r111-designtableactions
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

- 合并 `configsuppress` lane 后，`argument-extras-grammar.ts` 应接受
  `CONFIGSUPPRESS <config> <target>` / `CONFIGUNSUPPRESS <config> <target>`；本 lane 未断言该
  grammar，避免单 lane 失败。
- `npm test`（`tsc --noEmit` + 全部 `test/*.test.ts`）与 `npm run build`：主控统一跑。
- `python3 scripts/check-i18n.py`：键集/占位符/静态 `t()` 引用/CJK 扫描。

## 文件清单

- `apps/desktop-ui/src/params/params.ts`（`configTargetCommand` 抽取、`configSuppressCommand`、
  `configUnsuppressCommand`）
- `apps/desktop-ui/src/domains/mechanical/DesignTable.tsx`（表单抑制/取消抑制按钮、矩阵单元格
  清除覆盖/取消抑制快捷按钮）
- `apps/desktop-ui/src/domains/mechanical/mechanical-design-table.css`（`.design-table__cell-action`）
- `apps/desktop-ui/test/design-table.test.ts`（helper 测试 + 组件/CSS/i18n 断言同步）
- `crates/cad-ui-core/i18n/zh-CN.json`、`crates/cad-ui-core/i18n/en.json`（成对新增 4 键 + hint 更新）
- `docs/validation-mechanical-ui-r111-designtableactions.md`（本文件，全部验证 NOT RUN）
