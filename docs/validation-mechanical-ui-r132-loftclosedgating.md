# 机械设计域第 132 轮 lane `loftclosedgating`：`LOFT CLOSED` 选择门槛 3（NOT RUN）

本 lane 只编辑源码、测试、文档；**未运行** 任何 `cargo test`/`cargo build`/`cargo check`/
`cargo fmt`/clippy/`npm test`/`npm run build`/`npx tsc`/截图命令。下列“主控验证命令”全部为
**NOT RUN**，由主控执行。

## 1. 结论

- 前端选择门槛感知完整命令文本：**`LOFT CLOSED` 需要 3 个选择**（与宿主
  `loft.closed_sections` 的 ≥3 闭合截面一致），**裸 `LOFT` 仍为 2**。
- 新增独立冻结表 `SELECTION_REQUIREMENTS_BY_TEXT`（`gating-selection.ts`），键为规范化完整
  命令文本；已有 `SELECTION_REQUIREMENTS` 的键集/语义不变（仍按 catalog 命令 id 索引），
  所以既有“`SELECTION_REQUIREMENTS[id]` 对应 catalog id”的断言与注释都保持成立。
- 查找点统一为 `command-support.ts::selectionRequirement`；`unavailableReasonKey` 与
  `commands.ts::admitCommandText` 都改用它（`admitCommandText` 对完整行优先、再回退到
  base/整体选择器行，见 §2）。`Ribbon.tsx`、`CommandLine.tsx` 无需改动：它们本来就把完整
  命令文本传给 `shell.canCommand` / `unavailableReasonKey` / `shell.submitCommand`。
- 不改 Rust/宿主校验、不改 LOFT 参数语法、不改其它命令门槛、不改 i18n。

## 2. 查找规则（`command-support.ts`）

规范化键（`selectionLookupKey`）：`normalizeCommandText(id)`（trim + 大写）后把内部连续
空白折叠为单个空格。因此 `LOFT CLOSED`、`loft closed`、`  LOFT CLOSED  `、
`LOFT  CLOSED`、`LOFT\tCLOSED` 都归一到 `'LOFT CLOSED'`。

`selectionRequirement(id)` 的查找顺序（无首 token 回退）：

1. `SELECTION_REQUIREMENTS_BY_TEXT[key]`（完整命令文本行优先）；
2. `SELECTION_REQUIREMENTS[key]`（原行为：整体多词命令 id 如 `AREA OBJECT`、`CHAMFER POLYLINE`、
   `FILLET POLYLINE` 与单词命令 id 都由这一层命中）。

**为什么不加“首 token 回退”**：现有测试
`area-object-layerp.test.ts` 明确要求临时 catalog 认识的多词整体选择器 `MEASURE AREA` 在无选择
且仅打开文档时仍被准入（不继承 `MEASURE` 的 `count: 1`）。若 `selectionRequirement('MEASURE AREA')`
回退首 token，会把它变成选择门槛命令并破坏该既有断言。因此：
- `selectionRequirement('MEASURE AREA')` → `null`（行为不变）；
- `selectionRequirement('LOFT OPEN')` → `null`；
- `selectionRequirement('LOFT CLOSED')` → `{ count: 3, reasonKey: 'draw.kind.loft.hint' }`；
- `selectionRequirement('LOFT')` → `{ count: 2, reasonKey: 'draw.kind.loft.hint' }`。

`admitCommandText` 的选择门槛分支（`commands.ts`）：
- `textRequirement = selectionRequirement(command)`（`command` 是规范化的完整行/整命令）；
- 命中则 `requirementKey = command`，否则 `requirementKey = id`（base 或整体选择器）并
  `requirement = selectionRequirement(id)`；
- `selectionRequirementMet(requirementKey, status)` 用与门槛解析一致的键复核计数；
- `selectionRequirementApplies(id, argument)` 仍以 base `id` 判定（保留 `REVCLOUD` 坐标构造
  形式放宽计数检查的既有行为）。

效果：
- `LOFT CLOSED` / `loft closed` / `LOFT  CLOSED` / `LOFT\tCLOSED` → `textRequirement` 命中
  `count: 3`；
- 裸 `LOFT` → `id = 'LOFT'`，`SELECTION_REQUIREMENTS.LOFT` 命中 `count: 2`；
- `MEASURE AREA` → 仍无选择门槛（不继承 `MEASURE`）；
- `REVCLOUD RECT …` / `REVCLOUD OBJECT` → `textRequirement` 未命中，回退 `id = 'REVCLOUD'`，
  与改动前完全一致；
- `LOFT OPEN` / `LOFT FOO` / `LOFT CLOSED X` → 参数语法在 `admitCommandText` 更早处按
  `command.unsupported` 拒绝（IPC 前拒绝），不进入选择门槛；
- `unavailableReasonKey('LOFT OPEN', …)` → `command.unsupported`（无门槛行，不报选择原因）。

`unavailableReasonKey` 其余顺序不变（手势命令 → 应用域 → busy/loading → 选择门槛 → 能力门 →
`command.unsupported`）。

## 3. 门槛行为（断言清单）

- `selectionRequirement('LOFT CLOSED')` → `{ count: 3, reasonKey: 'draw.kind.loft.hint' }`。
- `selectionRequirementMet('LOFT CLOSED', status)`：
  - 有文档、选择数 2 → `false`；选择数 3 → `true`；选择数 1 → `false`；
  - `documentLabel: null`（无文档，即使选择数 3）→ `false`；
  - `status` 为 `null`（宿主尚未回答）→ `true`（既有约定：未知选择不算空选择）。
- `selectionRequirementMet('LOFT', status)`：选择数 1 → `false`，2 → `true`。
- `unavailableReasonKey('LOFT CLOSED', { status: 2 选择 })` → `'draw.kind.loft.hint'`；
  - `loft   closed` 同样返回该 hint；
  - 3 选择 → 不返回选择原因，落到 `'command.unsupported'`（该命令无能力门时的既有终值）；
  - 无文档 → `'plot.no_document'`。
- `admitCommandText`：
  - `'LOFT CLOSED'`/`'loft closed'`/`'  LOFT CLOSED  '`/`'LOFT  CLOSED'`/`'LOFT\tCLOSED'`
    在 2 选择且 `domain: 'mechanical'` → `{ kind: 'unavailable', command: 'LOFT CLOSED'(或保留
    输入空格的规范形), reasonKey: 'draw.kind.loft.hint' }`；3 选择 → `admitted`（完整行原样
    作为 `command`；`LOFT  CLOSED` 的双空格在线上文本中保留，由宿主按空白分词解析）。
  - 裸 `LOFT`：2 选择 `admitted`，1 选择 `unavailable` + hint。
  - 无文档（选择数 3）：`unavailable` + `plot.no_document`。
  - `LOFT OPEN`/`LOFT CLOSED X`/`LOFT FOO`（即使 3 选择）→ `unsupported` +
    `command.unsupported`。
- Ribbon/菜单行（`command: 'LOFT CLOSED'`、`hintKey: 'draw.kind.loft.hint'`）经
  `shell.canCommand(item.command)` 与 `unavailableReasonKey(item.command, …)` 走同一查找：
  2 选择时禁用且提示 `draw.kind.loft.hint`，3 选择时放行。Ribbon 组件以源码断言覆盖
  （`item.command ? shell.canCommand(item.command)`、`unavailableReasonKey(item.command, …)`）。
- 命令行键入 `LOFT CLOSED` 经 `CommandLine` → `shell.submitCommand(command)`（完整行）→
  `admitCommandText` 同一门槛。

## 4. 受影响调用点

- `apps/desktop-ui/src/commands/gating-selection.ts`：新增冻结的
  `SELECTION_REQUIREMENTS_BY_TEXT = { 'LOFT CLOSED': { count: 3, reasonKey:
  'draw.kind.loft.hint' } }`；`SELECTION_REQUIREMENTS.LOFT` 仍 `count: 2`（仅注释更新）。
  **文件行数 341（≤1000）**。
- `apps/desktop-ui/src/commands/command-support.ts`：`selectionRequirement` 改为
  `SELECTION_REQUIREMENTS_BY_TEXT[key] ?? SELECTION_REQUIREMENTS[key]`（key 为折叠空白后的
  规范文本）；`unavailableReasonKey` 的选择门槛改用 `selectionRequirement(name)`；其余不变。
  **文件行数 196（≤1000）**。
- `apps/desktop-ui/src/commands/commands.ts`：移除直接 `SELECTION_REQUIREMENTS[id]` 索引，
  改在完整行上先找文本行、再回退 `id`（base/整体选择器）；`selectionRequirementMet` 使用相同
  `requirementKey`。**文件行数 282（≤1000）**。
- `apps/desktop-ui/src/components/Ribbon.tsx`：**未改**。第 118/148/164 行本来就把
  `item.command`（`'LOFT CLOSED'`）传给 `runCommand`/`unavailableReasonKey`/`canCommand`，
  因此新查找自动覆盖按钮启用态与禁用提示。
- `apps/desktop-ui/src/components/CommandLine.tsx`：**未改**。第 300 行
  `void shell.submitCommand(command)` 提交完整键入行，`admitCommandText` 覆盖。
- `apps/desktop-ui/src/commands/gating.ts`：**未改**（不在本 lane 编辑范围）。
  `SELECTION_REQUIREMENTS_BY_TEXT` 由 `gating-selection.ts` 导出、
  `command-support.ts` 直接导入（该模块本来就是 gating 表的数据源，`gating.ts` 只是再导出
  `SELECTION_REQUIREMENTS`）。

## 5. 测试

新增 `apps/desktop-ui/test/loft-closed-gating.test.ts`（166 行，5 项）：
1. `LOFT CLOSED` 专属 3 门槛行与冻结表；裸 `LOFT` 保持 2；文本键不进入
   `SELECTION_REQUIREMENTS`；大小写/多空格/tab 归一化；`LOFT OPEN` 无门槛行。
2. `selectionRequirementMet`：`LOFT CLOSED` 2 选择 false / 3 选择 true / 无文档 false /
   `status: null` true；`LOFT` 1 false / 2 true。
3. `unavailableReasonKey`：2 选择返回 `draw.kind.loft.hint`、3 选择落到
   `command.unsupported`、无文档 `plot.no_document`、`LOFT OPEN` 为 `command.unsupported`。
4. `admitCommandText`：多种拼写 2 选择被拦、3 选择准入；裸 `LOFT` 2 准入/1 被拦；无文档；
   无效参数 `unsupported`。
5. Ribbon/菜单行命令与 hintKey 断言 + 源码断言（`shell.canCommand(item.command)`、
   `unavailableReasonKey(item.command, …)`、`CommandLine` 的 `shell.submitCommand(command)`）。

既有测试**无需修改**（grep `SELECTION_REQUIREMENTS` / `LOFT` / `loft` 核对）：
- `extended-wave14.test.ts` 对 `SELECTION_REQUIREMENTS['LOFT']` 的 `{count:2}` 断言仍成立；
  `admitCommandText('LOFT', …)` 的 2 选择断言不变。
- `loft-closed-argument.test.ts`、`mechanical-loft-closed.test.ts` 的 fixture 选择数均为 3，
  仍全部 `admitted`。
- `area-object-layerp.test.ts` 的 `MEASURE AREA` 无选择准入、`AREA OBJECT` 一选择门槛保持。
- 没有任何测试枚举 `SELECTION_REQUIREMENTS` 的全表键/计数（已 grep `Object.keys/entries`、
  `length`、`keys`）；`SELECTION_REQUIREMENTS` 键集未增删，新增旁表只有 1 个文本键。
- 旧 → 新计数：无既有断言计数变化；新表 `SELECTION_REQUIREMENTS_BY_TEXT` 键数 1
  （`LOFT CLOSED`，count 3）；`SELECTION_REQUIREMENTS.LOFT` 保持 count 2。

## 6. 边界

- 仅前端提示/准入门槛；宿主 `LOFT CLOSED` 的 ≥3 闭合截面校验（`loft.closed_sections`）仍是
  最终权威，前端不替代宿主语义校验。
- 无效参数（`LOFT OPEN` 等）仍由参数语法在 IPC 前以 `command.unsupported` 拒绝；选择表不为
  它定义门槛行，`selectionRequirement` 返回 `null`。
- 多词整体选择器（`MEASURE AREA` 等）不继承 base 命令的选择行；这是既有契约（见
  `area-object-layerp.test.ts`），本次不做首 token 回退。
- 未改 Rust、其它面板、其它 i18n 命名空间、命令语法。

## 7. 主控验证命令（全部 NOT RUN）

```bash
# NOT RUN
(cd apps/desktop-ui && node --test test/loft-closed-gating.test.ts)
# NOT RUN
(cd apps/desktop-ui && node --test test/loft-closed-argument.test.ts test/mechanical-loft-closed.test.ts test/extended-wave14.test.ts test/area-object-layerp.test.ts)
# NOT RUN
(cd apps/desktop-ui && npm test)
# NOT RUN
(cd apps/desktop-ui && npm run build)
# NOT RUN
python3 scripts/check-file-size.py
# NOT RUN
python3 scripts/check-i18n.py
```

## 8. 文件清单

- `apps/desktop-ui/src/commands/gating-selection.ts`（改）
- `apps/desktop-ui/src/commands/command-support.ts`（改）
- `apps/desktop-ui/src/commands/commands.ts`（改）
- `apps/desktop-ui/test/loft-closed-gating.test.ts`（新）
- `docs/validation-mechanical-ui-r132-loftclosedgating.md`（新，本文档）

`Ribbon.tsx`、`CommandLine.tsx`、`gating.ts`、i18n、Rust 均未改。
