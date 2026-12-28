# 机械设计域能力复刻第 278 轮：Markup 页签加入修订云两行（lane `markuprevcloud`，2026-12-29）

**验证状态：NOT RUN。** 本 lane 只编辑文件，未运行任何 `cargo test` / `cargo build` / `cargo check`、
`cargo clippy` / `cargo fmt`、`npm test` / `npm run build` / `tsc` 或截图；下列测试与门禁结果由主控在合并后运行并记录。

分支：`solidworks/r278-markuprevcloud`；基线：`main` `6973f97f0`（含前 277 轮）。

## 1. 改动文件

| 文件 | 变化 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/ribbon.ts` | 575→**579 行**：Markup 面板 `MARKUP_ANNOTATE` 在 `mechanical.markup.symbols` 动作行之后、`mechanical.markup.note` 之前新增两行；模块注释说明复用共享基座命令与既有 hint |
| `apps/desktop-ui/test/mechanical-markup-layout-tabs.test.ts` | 352→**471 行**：`MARKUP_COMMANDS` 11→13、`EXPLICIT_HINTS` 4→6、共享基座检查加入两命令、Help Center expected 7→9，并新增专门测试（见 §4） |
| `apps/desktop-ui/test/mechanical-help-center.test.ts` | 584 行不变：Help 行数 175→177（2 处） |
| `apps/desktop-ui/test/mechanical-help-simplified.test.ts` | 308 行不变：Help 计数矩阵 175→177、35→37、45→47（`candidates` 140 / `backed` 10 / `missing` 130 不变） |
| `apps/desktop-ui/test/mechanical-help-center-fallback.test.ts` | 248→**249 行**：`explicit` 35→37、visible 45→47、行数 175→177；`visibleEn` 精确列表在 `command:WELDSYMBOL` 之后加入 `command:REVCLOUD`、`command:REVCLOUDPROPERTIES` |
| `apps/desktop-ui/test/mechanical-simplified-commandmanager.test.ts` | 869 行不变：Help 行数 175→177 |
| `AGENTS.md` | 594→**596 行**：Markup 页签句补“修订云（`REVCLOUD`）与修订云特性（`REVCLOUDPROPERTIES`）两行复用共享基座命令及其既有 catalog 标签/图标/提示” |
| `docs/validation-mechanical-ui-r278-markuprevcloud.md` | 本文件（NOT RUN） |

未改：命令 ID（`REVCLOUD` / `REVCLOUDPROPERTIES` 均为共享基座既有命令）、i18n 键（保持 **11123**）、
schema、`.ymodel` minor、后端、插件、依赖、fixture（`mechanical-2024.json` 只 pin 页签与面板 id，
不 pin Markup 面板行列表）、`docs/compatibility.md`、`docs/mechanical-command-target.md`（主控写）。

## 2. 新增行与放置

`MARKUP_ANNOTATE`（`mechanical.markup.panel`）顺序：

1. `mechanical.markup.symbols`（既有动作行，打开 Symbols 面板）
2. **`mechanical.markup.revcloud`**：`command: 'REVCLOUD'`，`labelKey: 'draw.kind.revcloud'`，`icon: 'polyline'`，`hintKey: 'draw.kind.revcloud.hint'`
3. **`mechanical.markup.revcloud_properties`**：`command: 'REVCLOUDPROPERTIES'`，`labelKey: 'draw.kind.revcloudproperties'`，`icon: 'properties'`，`hintKey: 'draw.kind.revcloudproperties.hint'`
4. `mechanical.markup.note` … `mechanical.markup.center_line`（原有 11 行相对顺序不变）

两行均只复用既有 `COMMAND_CATALOG` 条目（labelKey/icon 逐字相同）、既有 i18n 键与其 `.hint`，
无新 command ID / i18n 键 / schema / pending row。hintKey 遵循既有惯例：catalog 确实存在该 `.hint`
时在行上显式写出（与 `drawing.item.weld_symbol.hint` 等行一致）。

## 3. 旧测试同步（逐个旧 → 新）

| 测试文件 | 旧 | 新 |
|---|---|---|
| `mechanical-markup-layout-tabs.test.ts` | `MARKUP_COMMANDS` 11 行 | 13 行（新增两行置于数组最前） |
| 同上 | `EXPLICIT_HINTS` 4 项 | 6 项（加两行 hintKey） |
| 同上 | 共享基座列表 `['CENTERMARK','CENTERLINE','LAYOUT LIST']` | 加上 `'REVCLOUD'`、`'REVCLOUDPROPERTIES'`（`commandOwnerDomains` 为空） |
| 同上 | `markupPanel.items.length === MARKUP_COMMANDS.length + 1`（12） | 由常量自动变为 14，断言不放宽 |
| 同上 | Help expected 7 条（DRAWNOTE…LAYOUT LIST） | 9 条，新增 `REVCLOUD`→`mechanical.markup.revcloud` / `mechanical.tab.markup`、`REVCLOUDPROPERTIES`→`mechanical.markup.revcloud_properties` / `mechanical.tab.markup` |
| `mechanical-help-center.test.ts` | 175 行（expected.length 与导出长度） | 177 行（两处） |
| `mechanical-help-simplified.test.ts` | rows 175 / entries 175 / explicit 35 / candidates 140 / backed 10 / visible 45 / missing 130 | 177 / 177 / 37 / 140 / 10 / 47 / 130 |
| `mechanical-help-center-fallback.test.ts` | explicit 35 / visible 45 / entries 175 | 37 / 47 / 177 |
| 同上 | `visibleEn` 列表顺序 | 在 `command:WELDSYMBOL` 之后、`command:LAYOUT LIST` 之前插入 `command:REVCLOUD`、`command:REVCLOUDPROPERTIES`（Markup 位于 Drawing 之后、Layout 之前，两行在 Markup 面板内按新增顺序） |
| `mechanical-simplified-commandmanager.test.ts` | `MECHANICAL_HELP_ENTRIES.length === 175` | 177 |

`candidates`（140）、`backed`（10）、`missing`（130）不变的原因：两行携带显式 `hintKey`（计入
explicit），其 `.hint` 在 catalog 中已存在（计入 visible），不进入命名候选回退。

## 4. 新增测试矩阵（`mechanical-markup-layout-tabs.test.ts` 新测试）

测试名：`the Markup revision-cloud rows reuse the shared-base commands and their real gating`

- 两行存在且 `command` / `labelKey` / `icon` / `hintKey` 精确匹配；`action`、`pendingKey`、
  `standardView`、`viewPreset` 均为 `undefined`（单一 dispatch token、非 pending）。
- `commandOwnerDomains(command)` 长度为 0（共享基座），`commandAllowedInDomain(command, 'mechanical') === true`。
- `COMMAND_CATALOG` 中已有对应条目且 labelKey/icon 一致（未新增命令）。
- Help Center 条目 id 为首次 Markup 行 id（`mechanical.markup.revcloud` /
  `mechanical.markup.revcloud_properties`）、category 为 `mechanical.tab.markup`、hintKey 正确。
- Markup 面板行 id 全局唯一（`new Set(...).size === items.length`）。
- `REVCLOUD` gating：选择数 1 + 打开文档 → `admitted`；选择数 0 → `unavailable`，
  `reasonKey === 'draw.kind.revcloud.hint'`；带坐标构造形式 `REVCLOUD RECT 0,0 10,10` 在选择数 0
  且有文档时 `admitted`（只放宽计数门槛）。
- `REVCLOUDPROPERTIES` gating：裸命令与 `REVCLOUDPROPERTIES 20` 在打开文档时 `admitted`；
  `REVCLOUDPROPERTIES abc` → `unsupported` / `command.unsupported`；无文档 → `unavailable` /
  `plot.no_document`（document-scoped 既有规则）。

## 5. 主控验证命令（合并后运行）

```bash
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

## 6. 风险点与边界

- Help Center 计数按当前基线 175 实测为 177；若主控在合并前已引入其它 Help 行，需按实际重算
  （explicit / visible / rows / entries；`candidates` 只随非显式 hint 行变化）。
- `visibleEn` 精确顺序依赖 `MECHANICAL_RIBBON_TABS` 中 Markup 位于 Drawing 之后、Layout 之前，
  以及 Markup 面板内两行为连续新增行；既有 tab 顺序测试继续 pin 该顺序。
- `REVCLOUD` 裸按钮仍按既有 `SELECTION_REQUIREMENTS` 要求恰选 1 个对象，无选择时本地禁用并使用
  `draw.kind.revcloud.hint`；坐标构造形式经命令行输入才放宽计数（共享基座既有行为，本轮未改）。
- `REVCLOUDPROPERTIES` 是 document-scoped 命令（无文档按 `plot.no_document` 拒绝），裸运行报告
  会话弧长令牌（既有行为）。
- 无 fixture 行级改动；未运行任何前端测试/构建/门禁/截图，所有运行结果由主控补齐。

## 主控验证（2026-12-29）

- 主控验证：`npm test` 6833 passed / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11123、file-size 7560、architecture 42、file-naming、command-docs 0 mismatches）通过；无 Rust 改动，未跑 cargo。
