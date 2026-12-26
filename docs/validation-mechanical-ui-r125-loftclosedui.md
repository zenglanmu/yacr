# 第 125 轮机械设计域 UI：ribbon / 菜单入口 `LOFT CLOSED`（闭合放样）

分支：`solidworks/r125-loftclosedui`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r125-loftclosedui`，基于 main
`adfcb56b2`，含第 124 轮全部工作）。本文件只记录事实与边界。

**本 lane 的 `cargo test`/`cargo build`/`cargo check`、`npm test`/`npm run build`/`npx tsc`、
任何截图命令与其余门禁脚本全部 NOT RUN**：只编辑了源码、测试与文档，所有验证由主控统一执行。
本地只额外用 `node -e` 对两个 i18n JSON 做了 `JSON.parse` 语法/键值检查（`mechanical.item.loft_closed`
存在且非空；每目录 11000 键），不是 `npm test`，也不是 `scripts/check-i18n.py`。

## 1. 改动文件

| 文件 | 改动 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/ribbon.ts`（518 行） | Features 选项卡 > `mechanical.feature.base` 面板：在 `mechanical.loft`（`LOFT`）之后、`mechanical.thicken`（`THICKEN`）之前新增 `{ id: 'mechanical.loft_closed', labelKey: 'mechanical.item.loft_closed', icon: 'polyline', command: 'LOFT CLOSED', hintKey: 'draw.kind.loft.hint' }`（小按钮，`large` 字段省略，与相邻 SWEEP/LOFT/THICKEN 一致） |
| `apps/desktop-ui/src/domains/mechanical/menu.ts`（171 行） | Insert > Feature 面板：在 `mechanical.menu.loft` 之后新增 `{ id: 'mechanical.menu.loft_closed', labelKey: 'mechanical.item.loft_closed', icon: 'polyline', command: 'LOFT CLOSED', hintKey: 'draw.kind.loft.hint' }` |
| `crates/cad-ui-core/i18n/zh-CN.json`、`en.json` | 成对新增 `mechanical.item.loft_closed`：`闭合放样` / `Closed Loft`（每目录键数 10999 → 11000） |
| `apps/desktop-ui/test/mechanical-loft-closed.test.ts`（新，144 行） | 5 个测试：ribbon 条目位置/字段、菜单条目位置/字段、共享基座命令与无新 catalog 行、`LOFT CLOSED` 准入与 `runItem` 全串转发、双目录文案与源码无中文硬编码 |
| `apps/desktop-ui/test/mechanical-help-center.test.ts` | 精确计数同步，见第 4 节 |
| `apps/desktop-ui/test/mechanical-help-simplified.test.ts` | 精确计数同步，见第 4 节 |
| `apps/desktop-ui/test/mechanical-simplified-commandmanager.test.ts` | Help Center 条目数 164 → 165 |

未改：`apps/desktop-ui/src/commands/catalog.ts` 及 `catalog-*.ts`（`LOFT` 行已存在，不新增行）、
Rust 代码/命令语法/实际放样逻辑、`design`/`MateList` 等组件、`draw.kind.*` i18n 键、
`ui-copy-clean-batch5/10` 的快照与 digest、既有 fixture、其它 lane 文件。

## 2. 入口与分派链路

- **ribbon 条目**：位置在 Features > Base 面板中 `LOFT` 之后（索引 4；`THICKEN` 之前）。
  - `id`: `mechanical.loft_closed`
  - `labelKey`: `mechanical.item.loft_closed`
  - `icon`: `polyline`（与同组 `loft` 条目相同，是既有有效图标名）
  - `command`: `'LOFT CLOSED'`（空格分隔的完整命令字符串）
  - `hintKey`: `draw.kind.loft.hint`（r124 既有键，已说明 `LOFT CLOSED` 与 `loft.closed_sections`）
  - `large`: 未设（小按钮）；无 `action`、无 `pendingKey`、无 `selection`/gating 字段（与 `LOFT` 相同）
- **菜单条目**：Insert > Feature 面板中 `mechanical.menu.loft` 之后最后一个条目，
  `id: mechanical.menu.loft_closed`，其余字段与 ribbon 条目一致（标签复用 `mechanical.item.loft_closed`，
  菜单 `LOFT` 也使用 `mechanical.item.loft`，未引入新 `draw.kind.*` 键）。
- **点击分派**：条目只有 `command`，无 `action`/`viewPreset`/`standardView`。共享
  `apps/desktop-ui/src/components/Ribbon.tsx` 的 `runItem` 在 typed 分支之后执行
  `if (item.command) return shell.runCommand(item.command);`，把完整字符串（含空格）送给
  `shell.runCommand` → `submitCommand` → `queueCadCommand(invoke, text, status, false, interceptor, domain)`；
  `queueCadCommand` 内部调用 `admitCommandText(text, { status, pending, domain })`。按钮可用性
  `canCommand` 也走同一个 `admitCommandText`（同规则、不另造入口）。
- **域过滤**：`LOFT` 不在 `command-domains.ts` 的三张域专属表里，是**共享基座命令**，
  `commandOwnerDomains('LOFT CLOSED')` 取首 token `LOFT` → 返回 `[]`，因此在 mechanical 域
  （以及其它域）均被 `commandAllowedInDomain` 允许；ribbon 只在 mechanical 域显示，一致。
  不新增命令名/ID。
- **本地语法门**：既有 `ARGUMENT_COMMANDS.LOFT`（`argument-loft-grammar.ts` 的 `isLoftArgument`）
  只接受单个大小写不敏感的 `CLOSED`，其它参数在 IPC 前以 `command.unsupported` 拒绝；
  `admitCommandText('LOFT CLOSED', { status, domain: 'mechanical' })` 返回 canonical `LOFT CLOSED`。
  选中门槛仍是既有 `gating-selection.ts` 的 `LOFT: { count: 2 }`；闭合放样要求的 ≥3 截面由宿主
  `loft.closed_sections` 检查（本 lane 不改 gating；按钮在 2 个选中时仍可点，宿主给出具名拒绝）。

## 3. catalog 与 i18n 事实

- `apps/desktop-ui/src/commands/catalog.ts` 只有首 token 的显示表行：
  `{ id: 'LOFT', labelKey: 'draw.kind.loft', icon: 'dot', group: 'modify' }`（第 85 行）。
  ribbon/menu 校验（`mechanical-domain.test.ts`、`mechanical-entrypoints.test.ts`、
  `domain-ribbon-placement.test.ts`）对带参命令按 `item.command.split(/\s+/)[0]` 查表，
  `LOFT` 已是已知共享基座；Help Center 按完整命令串去重，`LOFT CLOSED` 是新行但不要求 catalog 行。
  因此**没有**新增 catalog 行，也没有新命令 ID。
- i18n 只新增 `mechanical.item.loft_closed`（zh-CN `闭合放样`，en `Closed Loft`），两目录键集一致；
  `draw.kind.loft.hint` 保持 r124 文案不变，`draw.kind.*` 键数（886）与
  `ui-copy-clean-batch5/10` digest（zh `faba161b…`、en `d91e844b…`）不变。

## 4. 受影响的测试与旧 → 新计数（全部 NOT RUN）

新测试 `apps/desktop-ui/test/mechanical-loft-closed.test.ts`：

1. `the Features ribbon places Closed Loft directly after Loft` — 位置、id、labelKey、icon、command、
   hintKey、非 pending/action、小按钮、面板内唯一。
2. `the Insert > Feature menu mirrors Closed Loft after Loft` — 同上（菜单）。
3. `Closed Loft is still the shared-base LOFT argument form, with no new command id` —
   `commandOwnerDomains` 为空（共享基座）、mechanical/bim 允许、catalog 只有 `LOFT` 前缀行、
   `ARGUMENT_COMMANDS.LOFT.parse('CLOSED') === true`、`parse('CLOSED X') === false`。
4. `the row command is admitted as LOFT CLOSED and forwarded unchanged by runItem` —
   `admitCommandText` 准入 `LOFT CLOSED`，并源码断言 `runItem` 的
   `if (item.command) return shell.runCommand(item.command);`。
5. `Closed Loft copy resolves in both catalogs without hard-coded source Chinese` — 双目录精确文案、
   既有 hint 仍含 `LOFT CLOSED`、键非空、ribbon/menu 源码无 CJK。

同步的精确断言（保留强度，只按新事实改数）：

| 测试文件 | 断言 | 旧 → 新 |
|---|---|---|
| `mechanical-help-center.test.ts` | 去重条目数 `expected.length` / `MECHANICAL_HELP_ENTRIES.length` | 164 → **165** |
| 同上 | 显式 hintKey 首行数 `explicit.length` | 34 → **35** |
| 同上 | 无 hintKey 候选数 `candidates.length` | 130 → 130（不变） |
| 同上 | 候选被真实 catalog 支撑数 `backed.length` | 9 → 9（不变） |
| 同上 | 可见 hint 行数（`mechanicalHelpHintText(tEn, entry) !== null`） | 43 → **44**（35 显式 + 9 回退） |
| 同上 | 隐藏候选数（hintKey 非 null 但文本缺失） | 121 → 121（不变） |
| 同上 | 可见 hint 行精确列表 `visibleEn` | 在 `'command:LOFT'` 与 `'command:THICKEN'` 之间加入 `'command:LOFT CLOSED'` |
| `mechanical-help-simplified.test.ts` | `rows.length` / `MECHANICAL_HELP_ENTRIES.length` | 164 → **165** |
| 同上 | `explicit.length` / `candidates.length` / `backed.length` | 34 → **35** / 130 / 9 |
| 同上 | `visible.length` | 43 → **44** |
| 同上 | 隐藏候选数 | 121 → 121（不变） |
| `mechanical-simplified-commandmanager.test.ts` | Help Center 条目数 | 164 → **165** |

说明：`mechanical-loft-closed` 条目带显式 `hintKey: 'draw.kind.loft.hint'`，所以计入
“显式 hintKey 首行”而不是命名候选；该 hintKey 在真实 catalog 中存在，所以计入可见 hint 行。
`mechanical-help-simplified.test.ts` 中此前登记的简化行/分类断言不受影响（新行来自普通 ribbon
的 Features 类别；SKETCH 仍是唯一 simplified-only 行）。

未改动但受影响的既有测试经读源码确认仍应通过（**NOT RUN**）：

- `mechanical-domain.test.ts` 的“每个 item 一个 token”按首 token 查已知命令，`LOFT` 在
  `PRE_CATALOG_COMMANDS`；`LOFT CLOSED` 通过。其 `entry.command === 'LOFT'` 过滤不包含新条目。
- `mechanical-entrypoints.test.ts` 按首 token 判断已知命令/域归属，`LOFT CLOSED` 通过；
  不同命令计数 +1（≥100 断言只增不减）。
- `domain-ribbon-placement.test.ts` 同样按首 token 查表，通过。
- `mechanical-copy-clean.test.ts`、`domain-pending-copy.test.ts`、
  `ui-copy-clean-batch5.test.ts`、`ui-copy-clean-batch10.test.ts`：不新增 `draw.kind.*`，
  键/digest/计数不变；两个 i18n 键集仍一致。
- `loft-closed-argument.test.ts`：命令语法与 `draw.kind.loft.hint` 未改。
- 图标/布局：`polyline` 是既有图标名；新行为小按钮（`large` 省略），与同组 SWEEP/LOFT/THICKEN
  布局一致，无 ribbon 宽度/行数的精确断言受影响。

## 5. 边界

- 仅加前端入口：ribbon 与菜单把 `LOFT CLOSED` 送入既有命令漏斗；不修改 Rust、命令语法、
  放样几何、事务/撤销或 `.ymodel` 格式。
- 选中 ≥3 截面、顶点数一致、截面排序等全部由宿主检查；少于 3 节按 `loft.closed_sections`
  拒绝，本入口不新增前端校验、不伪造错误。
- 按钮选择门槛仍是既有 `LOFT` 的 2 个选择；用户只选 2 节时命令可点并按宿主规则拒绝，这是
  既有 gating 契约，未在本 lane 修改。
- 不新增命令 ID；catalog 仅保留 `LOFT` 基座行；Help Center 新增一行 `LOFT CLOSED`（165 行）。
- hint 复用 `draw.kind.loft.hint`（r124 已含闭合放样说明与 `loft.closed_sections`），不新增
  `draw.kind.*` 键，避免 `ui-copy-clean-batch5/10` 计数与 digest 变动。

## 6. 主控验证命令（全部 NOT RUN）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r125-loftclosedui/apps/desktop-ui

node --test \
  test/mechanical-loft-closed.test.ts \
  test/loft-closed-argument.test.ts \
  test/mechanical-help-center.test.ts \
  test/mechanical-help-simplified.test.ts \
  test/mechanical-simplified-commandmanager.test.ts \
  test/mechanical-domain.test.ts \
  test/mechanical-entrypoints.test.ts \
  test/domain-ribbon-placement.test.ts \
  test/mechanical-copy-clean.test.ts \
  test/domain-pending-copy.test.ts \
  test/ui-copy-clean-batch5.test.ts \
  test/ui-copy-clean-batch10.test.ts

npm test
npm run build

cd ../..
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

`cargo` 无 Rust 源码改动，主控若合并后仍按常规跑 `cargo fmt --all -- --check` 与
`python3 scripts/check-command-docs.py` 即可。

## 7. 风险点

- 全部前端测试/构建/tsc 与门禁脚本未运行；若新测试的导入路径或字段名有误，优先看
  `mechanical-loft-closed.test.ts` 对 `RibbonItem` 可空字段（`large`/`pendingKey`/`action`）的
  断言，以及 `admitCommandText` 的 `loaded` status 形状是否与 `loft-closed-argument.test.ts`
  的夹具一致。
- Help Center 的 165/35/44 计数是按源码遍历规则手工推导（新条目带显式 `hintKey` 且该键在
  catalog 中存在，菜单重复条目被完整命令串去重）；若主控运行后实际计数不同，以运行输出为准
  同步三个测试文件。
- 菜单条目也带 `hintKey`；若后续 Help Center 变更对重复条目采用不同 hintKey 归并策略，需重新
  核对该 165 行计数。
- 共享基座 `LOFT` 现有的 2 选择门槛没有放宽或收紧；闭合放样的 3 截面规则仍由宿主唯一判定，
  UI 不会在按钮上预先拦截。
