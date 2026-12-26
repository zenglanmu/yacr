# 第 112 轮机械设计域：设计表矩阵单元格行内编辑（仅前端）

全部验证 **NOT RUN**（本 lane 只编辑源码、测试与文档，由主控统一运行）。

本 lane 只改前端（`apps/desktop-ui` + i18n 两目录），不改 Rust、`params.ts`、
`argument-extras-grammar.ts`、命令表、ribbon、帮助中心，不新增命令名或 IPC 通道。宿主端
`-PARAMETERS CONFIGSET <config> <target> <expr>` 的语法与语义沿用既有实现（r111 已接线），
本 lane 只构造并派发该命令文本。

## 1. 纯 helper（`apps/desktop-ui/src/domains/mechanical/design-table.ts`）

在既有 `designTableCell` / `designTableCellStatusKey` / `formatDesignTableCell` 旁新增两个
DOM-free、translation-free 的纯函数：

- `designTableCellEditable(cell): boolean`：`cell !== null && cell.status !== 'suppressed'`。
  `inherited` / `overridden` 可编辑，`suppressed` 不可编辑（需先“取消抑制”），缺失 cell
  （`null`）无值可编辑；宿主未知 status token 只要不是 `suppressed` 且 cell 非空仍可编辑
  （原 token 照旧进入 `data-status`）。
- `designTableCellEditSeed(cell): string`：cell 非 null → `formatParamNumber(cell.value)`
  （有效数字，不含 row.unit 单位、不含 status），cell 为 null → `''`。种子沿用矩阵显示的
  同一数字格式化（`6` / `2.5` / `0`；非有限数按 `formatParamNumber` 显示 `—`）。

## 2. 设计表 UI（`apps/desktop-ui/src/domains/mechanical/DesignTable.tsx`）

### 2.1 编辑状态状态机

独立状态（不影响表单的 `selectedConfig` / `selectedParam`）：

```ts
const [editing, setEditing] = useState<{ config: string; param: string } | null>(null);
const [editText, setEditText] = useState('');
```

状态转移：

| 当前 | 事件 | 转移 | 派发 |
|---|---|---|---|
| 无（`editing === null`） | 点击非 suppressed、cell 非 null 的“编辑”按钮 | `editing = { config: config.name, param: row.name }`，`editText = designTableCellEditSeed(cell)` | 无 |
| 编辑中（cell A） | 点击另一可编辑格 cell B 的“编辑”按钮（非 busy/disabled） | 替换为 `{ config: B.config, param: B.param }`，`editText` 重设为 B 的种子文本（旧文本被覆盖） | 无 |
| 编辑中 | 编辑输入框 `onChange` | `editText = event.currentTarget.value` | 无 |
| 编辑中 | 点击“应用”或输入框按 Enter（`preventDefault`） | `configSetCommand(editing.config, editing.param, editText)` → `run(command)` | 是（合法表达式时）；`run` 返回 `true` 后 `setEditing(null)` |
| 编辑中 | 应用且 `configSetCommand` 返回 `null`（空/纯空白表达式、双引号、控制字符等） | `run(null)` → 本地 `invalid` 错误（`role="alert"`），返回 `false`，`editing` 保留 | 否 |
| 编辑中 | 应用且宿主拒绝/异常 | `run` 显示宿主原文（`error`）并返回 `false`，`editing` 与输入文本保留以便修正重试 | 命令已发出，被拒绝 |
| 编辑中 | 点击“取消”或输入框按 Escape（`preventDefault` + `stopPropagation`） | `cancelEdit()`：`setEditing(null)`、`setEditText('')` | 否 |
| 编辑中 | `busy`（有命令在途）或 `disabled`（无文档） | 触发按钮/输入/应用/取消均 `disabled`；`run` 开头 `if (disabled) return false;`，不会派发 | 否 |

要点：

- 一次只编辑一个单元格：“编辑”按钮只在 `editable && !editingThis` 时渲染，因此编辑中的
  单元格只显示输入框 + 应用 + 取消；其它可编辑格的“编辑”按钮仍显示，点击即切换。
- `editingThis = editing !== null && editing.config === config.name && editing.param === row.name`。
- 应用的命令目标始终是 `editing.config` / `editing.param`（被点击的单元格），不是下方表单的
  `configName` / `paramName`；点编辑按钮不调用 `setSelectedConfig` / `setSelectedParam`。
- `run` 的返回类型改为 `Promise<boolean>`：
  - `disabled` → `false`（先于本地校验）；
  - `command === null` → 设置 `t('configurations.design_table.invalid')`，返回 `false`；
  - `invoke('cad_command', { command })` 的 `accepted === true` → `setExpression('')` +
    `onRefresh()` + 返回 `true`；
  - 非 ack 或抛错 → `setError(...)`（非 ack 时 `refusalText` 取宿主 `error`/`reason`/`message`，
    否则用 `t('configurations.design_table.refused')` 兜底）+ 返回 `false`；
  - `finally` 仍 `setBusy(false)`。
- 既有调用方（表单 setOverride/clearOverride/suppressOverride/unsuppressOverride、矩阵
  overridden 格的“清除覆盖”、suppressed 格的“取消抑制”）只 `await run(...)` 并忽略返回值，
  行为不变（成功仍清表单表达式 `setExpression('')` + `onRefresh()`）。
- 矩阵值仍完全来自父级 `rows` / `configurations`：编辑成功不在本地改值，只靠父级
  `onRefresh()` 重读 `cad_param_list`；仍只经唯一 `invoke('cad_command')` 漏斗，无新 IPC、
  无 localStorage/sessionStorage/fetch/XHR。

### 2.2 单元格渲染

- “编辑”按钮：class `design-table__cell-edit`，文案 `t('configurations.design_table.edit')`，
  `aria-label={t('configurations.design_table.cell_edit_label', { param: row.name, config: config.name })}`，
  `disabled={disabled || busy}`，条件 `editable && !editingThis`；位于值/状态文案旁。
- 编辑态：包裹 `<span className="design-table__edit-actions">`，内含
  `<input type="text" className="design-table__edit-input" aria-label={t('configurations.design_table.cell_edit_label', ...)} value={editText} disabled={disabled || busy} onChange=... onKeyDown=... />`，
  以及“应用”（`t('configurations.design_table.edit_apply')`）与“取消”
  （`t('configurations.design_table.edit_cancel')`）两个 button（class
  `design-table__edit-button`，`disabled={disabled || busy}`）。
- `onKeyDown`：Enter → `event.preventDefault(); void applyEdit();`；Escape →
  `event.preventDefault(); event.stopPropagation(); cancelEdit();`。其它键不处理。
- suppressed 格：`designTableCellEditable` 为 false，**不渲染**“编辑”按钮，仍渲染 r111 的
  “取消抑制”（`.design-table__cell-action` → `configUnsuppressCommand(config.name, row.name)`）。
  用户在单元格里“取消抑制”且父级刷新为 inherited/overridden 后，才会出现“编辑”。
- overridden 格：同时可渲染“编辑”与 r111 的“清除覆盖”快捷按钮（两者目标均为该格的
  `config.name`/`row.name`，互不改表单选择）。
- 缺失 cell（`null`）：不渲染“编辑”，仍显示 `—` 占位。

## 3. i18n（`crates/cad-ui-core/i18n/{zh-CN,en}.json`，成对）

`configurations.design_table.*` 由 19 键增至 **23 键**（两目录键集一致）：

| 键 | zh-CN | en |
|---|---|---|
| `configurations.design_table.edit` | 编辑 | Edit |
| `configurations.design_table.edit_apply` | 应用 | Apply |
| `configurations.design_table.edit_cancel` | 取消 | Cancel |
| `configurations.design_table.cell_edit_label` | `编辑 {param} 在 {config} 的值` | `Edit {param} in {config}` |

- `configurations.design_table.hint` 两目录同步更新，提及“未抑制的单元格可点击‘编辑’就地
  修改并写回该配置的覆盖”（en 对应 “A non-suppressed cell can be edited inline with the Edit
  button, which writes an override for that configuration”），保留原有覆盖/抑制/快捷操作/表单
  说明。
- TS/TSX 无硬编码中文；`{param}`/`{config}` 占位符与既有 `cell_clear_label` 规则一致。

## 4. CSS（`apps/desktop-ui/src/domains/mechanical/mechanical-design-table.css`）

新增规则全部以 `:root[data-domain="mechanical"]` 限定：

- `.design-table__cell-edit`、`.design-table__edit-button`：紧凑小按钮（`font: inherit`、10px、
  `line-height: 16px`、`padding: 0 4px`、`border: 1px solid var(--line)`、`border-radius: 3px`、
  `background: var(--field)`），`:disabled`（`opacity: .55`、`cursor: default`）、
  `:focus-visible`（`outline: 1px solid var(--focus)`）。
- `.design-table__edit-actions`：`display: flex; flex-wrap: wrap; align-items: center; gap: 2px; margin-top: 2px;`
  （不改变单元格已有布局，仅占一行内换行）。
- `.design-table__edit-input`：`width: 72px; min-width: 0; height: 18px; padding: 0 3px;`
  + 边框/背景/字体与表单输入一致，`:focus-visible` 同焦点样式。

视觉/焦点/窄列换行效果 **NOT VERIFIED**（本 lane 未运行截图或浏览器）。

## 5. 测试（`apps/desktop-ui/test/design-table.test.ts`，676 行）

- 纯 helper 测试：`designTableCellEditable`（inherited/overridden/unknown → true；suppressed、
  null → false）；`designTableCellEditSeed`（non-null → `formatParamNumber` 字符串，含 6/2.5/0；
  null → `''`）。
- 组件源码断言（既有测试同步 + 新测试 “DesignTable edits one non-suppressed cell inline
  through the same CONFIGSET funnel”）：
  - `run` 声明 `Promise<boolean>`、`if (disabled) return false;`、本地 invalid 设置、
    仅成功分支 `return true;`、失败 `return false;`、成功仍 `setExpression('')` + `onRefresh()`；
  - `editing` / `editText` 独立 state；`setSelectedConfig(` / `setSelectedParam(` 各仅 1 处
    （两个 select 的 onChange）；
  - 编辑按钮条件 `editable && !editingThis`、class `design-table__cell-edit`、
    `t('configurations.design_table.edit')`、点击 `setEditing({ config: config.name, param:
    row.name })` 与 `setEditText(designTableCellEditSeed(cell))`；
  - 编辑态 `design-table__edit-actions` / `design-table__edit-input` / `value={editText}` /
    `onChange` / 应用/取消文案；`cell_edit_label` 带 `{ param, config }` 共 2 处（触发按钮 +
    输入框）；
  - Enter（2 处：表单输入 + 编辑输入）`preventDefault`、Escape 分支 `preventDefault` +
    `stopPropagation`、`preventDefault();` 共 3 处；`void applyEdit();`；
  - 应用：`configSetCommand(editing.config, editing.param, editText)` → `const accepted = await
    run(command)` → `if (accepted) setEditing(null);`；取消函数体内无 `run(` /
    `configSetCommand`（不派发）；
  - `disabled={disabled || busy}` 共 6 处（编辑按钮、编辑输入、应用、取消、清除覆盖、取消抑制）；
    suppressed 分支仍在且仍渲染 `t('configurations.design_table.unsuppress')`；
  - 仍单 `invoke(`、`localStorage`/`sessionStorage`/`fetch(`/`XMLHttpRequest` 不出现、无 CJK；
  - 既有 `<input` 计数 1 → 2（表单表达式输入 + 一个行内编辑输入）；`<select` 仍 2；
    `disabled={formDisabled}` 仍 5；`assembly-mates__apply-button` 仍 4；
    `design-table__cell-action` 仍 2；表单按钮顺序断言保留。
- 模型测试新增 `designTableCellEditable` / `designTableCellEditSeed` 导出断言，banned 列表保留。
- CSS 测试新增 `.design-table__cell-edit`、`.design-table__edit-actions`、
  `.design-table__edit-input` 断言；机械作用域/banned 规则断言保留。
- i18n 精确键集/文案断言更新为 23 键 + 新 hint（zh/en 逐键相等）。
- 文件行数断言保留：`DesignTable.tsx` 392、`design-table.ts` 68、
  `mechanical-design-table.css` 221、`design-table.test.ts` 676，均 ≤1000。

## 6. 边界与已知限制

- 宿主端 `CONFIGSET` 的语义（接受/拒绝码、`cad_param_list` 的 status/value 投影）由既有
  Rust 实现提供；本 lane 不新增/修改命令或 Rust 代码，只保证命令文本与交互经既有
  `cad_command` 渠道路由。
- 应用被宿主接受后依赖父级 `onRefresh()` 重读 `cad_param_list`；前端不乐观更新矩阵值。
  若宿主 `accepted:true` 尚未反映到重读结果，界面仍显示宿主返回的旧值，不伪造新状态。
- 若命令失败/被拒，本地 `editing` 与 `editText` 保留（便于修正后重试）；错误显示沿用
  `role="alert"` 区域。
- 编辑种子为纯数字文本（不含单位）；写入命令是该文本原样作为表达式尾（`configSetCommand`
  会 trim），支持数字与表达式（如 `r * 2 + 1`）。
- 编辑状态不持久化、不进撤销；写入与既有覆盖修改一样随文档保存，不可撤销。
- 若在编辑态外部刷新使该格变为 suppressed 或从 rows/configurations 消失：`DesignTable`
  未观察到新 props 时不会主动清理 `editing`；重新出现同名格会继续处于编辑态（同名匹配）。
  这是同步 UI 的已知边角，未做额外 effect/重置。
- 行内编辑的视觉、焦点顺序、键盘可访问性、窄列布局 **NOT VERIFIED**（未运行浏览器/截图）。

## 7. 主控验证命令（本 lane 全部 NOT RUN）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r112-designtableinline/apps/desktop-ui
node --test test/design-table.test.ts
node --test test/parameters.test.ts
node --test test/mechanical-configuration-order.test.ts
npm test
npm run build

cd /home/zenglanmu/sources/rust/yacr-worktrees/r112-designtableinline
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

全部验证（上述命令、`tsc --noEmit`、前端构建、i18n/文件大小/命名门禁、任何浏览器/截图
视觉检查）在本 lane **NOT RUN**，由主控合并后统一运行。

## 8. 文件清单

- `apps/desktop-ui/src/domains/mechanical/design-table.ts`（`designTableCellEditable`、
  `designTableCellEditSeed`）
- `apps/desktop-ui/src/domains/mechanical/DesignTable.tsx`（`run: Promise<boolean>`、`editing`/
  `editText` 状态、编辑按钮与编辑态 input/应用/取消、Enter/Esc）
- `apps/desktop-ui/src/domains/mechanical/mechanical-design-table.css`（`.design-table__cell-edit`、
  `.design-table__edit-actions`、`.design-table__edit-input`、`.design-table__edit-button`）
- `apps/desktop-ui/test/design-table.test.ts`（helper 测试 + 组件编辑断言 + i18n 23 键 + CSS）
- `crates/cad-ui-core/i18n/zh-CN.json`、`crates/cad-ui-core/i18n/en.json`（成对新增 4 键 + hint）
- `docs/validation-mechanical-ui-r112-designtableinline.md`（本文件，全部验证 NOT RUN）
