# 验证记录：机械 UI 第 154 轮 — 拉伸切除面板深度模式 + `EXTRUDECUT [<depth>]` 前端语法

分支：`solidworks/r154-extrudecutpanel-depth`（基于 main `013ab4eef`，含第 153 轮宿主盲切）
范围：纯前端（React 面板、命令语法准入、i18n、测试、验证文档）。**不改 Rust 源码**、依赖、
patch、其他面板/域、CSS、命令清单（`catalog.ts`/`command-domains.ts`/`helpers-host-names*.ts`
已有 `EXTRUDECUT`，本轮未改）。

## 1. 宿主语法核对（作为前端规则的镜像基准）

- `crates/cad-ui-core/src/session/commands/extrude_cut_grammar.rs`：
  `parse_extrudecut_depth_argument` 按空白切 token，必须恰好 1 个；任何其它参数为
  `extrudecut.depth_invalid`；
- `crates/cad-ui-core/src/session/commands/arguments/invalid_pdmode_argument_reason.rs`
  `parse_signed_decimal`：可选 `+`/`-`，`digits[.digits]`（whole 与 fraction 均为非空 ASCII
  数字；不接受指数 `1e3`、逗号 `5,6`、裸 `.`、裸 `5.`、多 token、`NaN`/`inf`），`f64` 必须
  有限；
- 之后宿主再检查 `value.is_finite() && value > 0.0 && value <= 1_000_000.0`。
- 结论：宿主接受 `5`、`2.5`、`+0.5`、`1000000`、`007`；拒绝 `0`、负值、`NaN`、`inf`、
  `abc`、`5 6`、`5,6`、`1e3`、`.5`、`5.`、`1000000.1`、空。前端两处校验（面板 helper 与
  命令行 grammar）均照此镜像，不放行宿主拒绝的输入。

## 2. 改动文件清单

- `apps/desktop-ui/src/domains/mechanical/extrude-cut.ts`（14 → 55 行）
- `apps/desktop-ui/src/domains/mechanical/ExtrudeCutPanel.tsx`（71 → 111 行）
- `apps/desktop-ui/src/commands/argument-extrudecut-grammar.ts`（新增，30 行）
- `apps/desktop-ui/src/commands/argument-commands.ts`（981 → 991 行：+import、+`EXTRUDECUT` 行）
- `crates/cad-ui-core/i18n/en.json`、`crates/cad-ui-core/i18n/zh-CN.json`（5 新键 + 3 键文案更新）
- `apps/desktop-ui/test/extrude-cut.test.ts`（helper/面板源扫描/i18n 断言同步）
- `apps/desktop-ui/test/extrudecut-argument.test.ts`（新增语法 + 准入 + 域测试）
- `apps/desktop-ui/test/zoom-argument.test.ts`、`point-display-sysvar.test.ts`、
  `zoom-window-previous.test.ts`（`ARGUMENT_COMMANDS` 快照 245 → 246）
- `apps/desktop-ui/test/design-table-import-command.test.ts`（表长 245 → 246、末键
  `DESIGNTABLEIMPORT` → `EXTRUDECUT`）
- `apps/desktop-ui/test/pending-copy.test.ts`（`TOTAL_KEYS` 11001 → 11006，标题同步）
- `docs/validation-mechanical-ui-r154-extrudecutpanel-depth.md`（本文件）

未改：`crates/cad-ui-core/src/**`（Rust）、`apps/desktop-ui/test/fixtures/**`（grep 无面板
文本/help 行快照命中，`mechanical-2024.json` 仅含 `feature.extrudeCut` 托盘 id，未改）、
`catalog.ts`/`command-domains.ts`/`helpers-host-names*.ts`（已有 `EXTRUDECUT` 与 mechanical
归属）、其他面板、CSS。

## 3. helper 规则（`extrude-cut.ts`）

- 新签名：`extrudeCutCommand(mode: ExtrudeCutMode = 'through', depth = ''): string | null`，
  `ExtrudeCutMode = 'through' | 'blind'`；导出 `EXTRUDE_CUT_MAX_DEPTH = 1_000_000`。
- `through`（默认）→ `'EXTRUDECUT'`（忽略 depth 文本；`extrudeCutCommand()` 旧调用保持裸命令）。
- `blind`：`depth.trim()` 必须匹配 `^[+-]?[0-9]+(?:\.[0-9]+)?$` 且 `Number` 有限、`> 0`、
  `<= 1_000_000`；否则返回 `null`。
- 合法时返回 `EXTRUDECUT <trimmed token>`，**保留用户输入的合法记号**（如 `+0.5` 不重写为
  `0.5`）；该形状本身就是宿主 `parse_signed_decimal` 接受的 plain decimal，避免数值重写产生
  `1e-7` 这类宿主拒绝的指数形式。`0`/负/`NaN`/`inf`/`1e3`/`5,6`/`5 6`/`.5`/`5.`/空/超界
  → `null`。

## 4. 面板行为（`ExtrudeCutPanel.tsx`）

- 默认 `mode = 'through'`：打开面板直接点执行仍发 `EXTRUDECUT`（与 r152 行为一致）。
- 新增 mode `fieldset`（`drawing-fields__field`，禁用条件 `!hasDocument || busy`）：
  `legend`=`extrudecut.mode`，radio group（`drawing-fields__coords`/`drawing-fields__coord`，
  `name="extrudecut-mode"`，值 `through`/`blind`，标签 `extrudecut.mode.through`/
  `extrudecut.mode.blind`）。
- 选 `blind` 时显示深度输入：`label.drawing-fields__field` + `input type="number" step="any"`，
  标签 `extrudecut.depth`；`through` 时不渲染该输入。
- `command = extrudeCutCommand(mode, depth)`；`invalid = command === null`（through 恒 false）。
- `invalid` 且文档打开时显示 `extrudecut.invalid` 提示；执行按钮 `disabled={locked || invalid}`
  （`locked = !hasDocument || busy`）；`run` 在无文档时先报 `extrudecut.no_document`，`command === null`
  时报 `extrudecut.invalid` 并返回（不发 IPC）。
- 执行仍走唯一 `invoke('cad_command', { command })`、宿主拒绝 `refusalText` 原文、`role="alert"`
  error；busy 状态不变；无 storage。

## 5. 命令行前端语法规格

- 新增 `argument-extrudecut-grammar.ts`：`isExtrudeCutArgument(argument)` 与宿主规则一致
  （恰好 1 token、plain decimal、有限、`>0`、`<= 1_000_000`），只用 `tokens()`（共享
  `argument-clip-grammar.ts`）。
- `argument-commands.ts` 末尾追加 `EXTRUDECUT: Object.freeze({ parse: isExtrudeCutArgument })`
  （追加在 `DESIGNTABLEIMPORT` 之后，既有行不动）；不设 `requiresArgument`（裸命令仍准入）。
- 准入链：React 命令行 → `admitCommandText`（`commands.ts`）→ 对带参行用 `ARGUMENT_COMMANDS[id].parse`
  校验（失败返回 `unsupported`/`command.unsupported`，不发 IPC）→ `isSupportedCommand`（宿主词表
  含 `EXTRUDECUT`）→ `commandAllowedInDomain`（`mechanical`）→ 能力/文档/选择门槛（`EXTRUDECUT`
  无 `SELECTION_REQUIREMENTS` 行，与 r153 前一致，不新增前端 selection gate；闭合轮廓 + 目标体 +
  目标侧的语义校验仍全部由宿主决定）→ `queueCadCommand` → `cad_command`。
- 裸 `EXTRUDECUT` 走 name-only 路径（`argument === null`），仍准入；`EXTRUDECUT 5`/`2.5`/`+0.5`/
  `1000000` 通过本地准入且命令规范化为大写选择器 + 参数（数字不受影响）；`EXTRUDECUT 0`/
  `-1`/`abc`/`5 6`/`1e3`/`1000000.1` 在本地被拒。
- 选择 gate 说明：`HOLE`/`LOFT` 有先例行，但 `EXTRUDECUT` 未被要求新增；本轮不新增选择门槛，
  依赖宿主校验（`extrudecut.profile_required`/`target_required` 等既有码）。无效参数本地统一
  `command.unsupported`（与 `LOFT`/`HOLE` 语法拒绝风格一致），面板内 invalid 使用
  `extrudecut.invalid`。

## 6. i18n（N = 5，总数 11001 → 11006）

新增键（zh-CN/en 成对、无占位符）：

| 键 | zh-CN | en |
|---|---|---|
| `extrudecut.mode` | 切除方式 | Cut mode |
| `extrudecut.mode.through` | 全部贯通 | Through all |
| `extrudecut.mode.blind` | 盲切 | Blind |
| `extrudecut.depth` | 深度 | Depth |
| `extrudecut.invalid` | 盲切深度需为大于 0 且不超过 1000000 的十进制数。 | Enter a blind depth as a decimal greater than 0 and at most 1000000. |

更新（键数不变）：

- `extrudecut.hint`：说明两模式 + 盲切深度范围（> 0、≤ 1000000）。
- `draw.kind.extrudecut.hint`：说明 `EXTRUDECUT` 全部贯通或 `EXTRUDECUT <深度>` 从轮廓平面朝
  目标体盲切指定深度（≤ 1000000）；不含 `ui-copy-clean-batch10` 禁用的开发词
  （无“宿主”/`host`/“未实现”等），无 `{placeholder}` 变化。`draw.kind.extrudecut` 标签未变。

## 7. 测试同步（旧 → 新）

- `extrude-cut.test.ts`：
  - helper 断言：旧 `extrudeCutCommand()` 单条 → 新增 `through`（含忽略 depth）与 `blind`
    合法值（`5`/`2.5`/`+0.5`/`1000000`）及非法值（空/0/负/NaN/inf/abc/`5 6`/`5,6`/`1e3`/`.5`/
    `5.`/`1000000.1`/`1000001` → null）。
  - 面板源扫描：旧断言“无 `<fieldset` / 无 `type="number"`”移除并反向为“有 fieldset、radio、
    number 输入、mode 条件渲染、invalid 提示、`extrudeCutCommand(mode, depth)`、
    `disabled={locked || invalid}`、`extrudecut.mode/depth/invalid` 与动态 mode 标签”；保留唯一
    `invoke`、`refusalText`、`role="alert"`、无 storage、无文档分支。
  - i18n 键清单加入 5 个新键；新增 `draw.kind.extrudecut.hint` 含 `EXTRUDECUT <depth>`/
    `EXTRUDECUT <深度>` 断言；标签 `Extruded Cut`/`拉伸切除` 不变、键集一致。
- 新 `extrudecut-argument.test.ts`（3 项）：
  - `EXTRUDECUT` 语法行存在、`requiresArgument === undefined`；`5`/`2.5`/`+0.5`/` 1000000 `/`0.5`/
    `007` 接受，`''`/`0`/`-1`/`NaN`/`inf`/`-inf`/`abc`/`5 6`/`5,6`/`1e3`/`.5`/`5.`/`1000000.1`/
    `1000001` 拒绝；
  - `admitCommandText`：裸 `EXTRUDECUT` 准入；`EXTRUDECUT 5`/`extrudecut 5`/`  EXTRUDECUT 2.5  `/
    `+0.5`/`1000000` 准入并规范化；非法行 `unsupported`/`command.unsupported`；
  - 域：`commandOwnerDomains('EXTRUDECUT') === ['mechanical']`，其它三域拒绝 `command.domain`。
- 快照：`ARGUMENT_COMMANDS` 键数 245 → 246；`zoom-argument.test.ts`/`point-display-sysvar.test.ts`/
  `zoom-window-previous.test.ts` 的 `Object.keys` 列表末尾 `"DESIGNTABLEIMPORT"` 后追加
  `"EXTRUDECUT"`。
- `design-table-import-command.test.ts`：表长 `245 → 246`、末键 `DESIGNTABLEIMPORT → EXTRUDECUT`
  （该文件 pin 全表长度与末键，必须同步）。
- `pending-copy.test.ts`：`TOTAL_KEYS` `11001 → 11006`；测试标题 `11001-key` → `11006-key`。
- 未命中需同步的其他文件：`mechanical-help-center.test.ts` 无 `extrudecut`（ribbon/menu 为
  action 行）、`fixtures/mechanical-2024.json` 仅托盘 id、`ui-copy-clean-batch*` 的
  `draw.kind.*` 计数/标签 digest（label 未增、hint 数 752 不变）无需改。

## 8. 主控验证命令（全部 NOT RUN）

本 lane 只编辑文件，未运行以下任何命令；全部为 **NOT RUN**：

```bash
cd apps/desktop-ui
node --test test/extrude-cut.test.ts
node --test test/extrudecut-argument.test.ts
node --test test/design-table-import-command.test.ts
node --test test/zoom-argument.test.ts test/point-display-sysvar.test.ts test/zoom-window-previous.test.ts
node --test test/pending-copy.test.ts test/i18n.test.ts test/ui-copy-clean-batch10.test.ts
npm test          # NOT RUN
npm run build     # NOT RUN
cd ../..
python3 scripts/check-i18n.py                         # NOT RUN
python3 scripts/check-file-size.py                    # NOT RUN
python3 scripts/check-file-naming.py                  # NOT RUN
python3 scripts/check-command-docs.py                 # NOT RUN
python3 scripts/check-fixture-manifest.py             # NOT RUN
```

**NOT RUN**：上述全部前端测试、`tsc --noEmit`、构建、i18n/文件大小/命名/命令文档/固件清单
门禁；无运行/截图/像素/真机证据。静态编辑自检只做了 JSON 解析与 i18n 键数/键集统计
（11006/11006 一致）以及快照数组条目数（246，末项 `EXTRUDECUT`）的脚本读取，不等同于门禁通过。
