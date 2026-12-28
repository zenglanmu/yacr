# 机械设计域能力复刻第 269 轮 lane 记录（`ribbonmarkup`，2026-12-28）

分支 `solidworks/r269-ribbonmarkup`（基于 main `7e8d1681a`，含前 268 轮全部工作）。
本文件是子智能体 lane 的实现与测试设计记录；**本轮 lane 未运行任何 cargo test / cargo build /
cargo check / cargo fmt / clippy / npm test / npm run build / tsc / 门禁 / 截图命令，所有验证均为
NOT RUN**，由主控在工作树运行后回填结果。

## 1. 目标

机械域 CommandManager 原有七页（Features、Sketch、Assembly、Drawing、Evaluate、View、Options）。
官方工程图上下文还带 **Markup（标记）** 与 **Layout（布局）** 两页。本轮只在
`apps/desktop-ui/src/domains/mechanical/ribbon.ts` 增加前端 ribbon 页签与由**既有真实命令 /
`SHELL_ACTIONS`** 组成的按钮行：不新增后端命令、不新增 command ID/schema/minor、不放 pending /
假按钮、不改简化接口固定四页集、不改其它域。

## 2. 实现

### 2.1 新增页签与面板

| 项 | 值 |
|---|---|
| Markup tab | id `mechanical.markup`，labelKey `mechanical.tab.markup`（en `Markup` / zh `标记`），icon `pencil`，panel id `mechanical.markup.panel`，panel titleKey `mechanical.panel.markup` |
| Layout tab | id `mechanical.layout`，labelKey `mechanical.tab.layout`（en `Layout` / zh `布局`），icon `layers`，panel id `mechanical.layout.panel`，panel titleKey `mechanical.panel.layout` |

工程图上下文 `DRAWING_RIBBON_TABS` 顺序：
`[DRAWING_TAB, MARKUP_TAB, LAYOUT_TAB, SKETCH_TAB, EVALUATE_TAB, VIEW_TAB, OPTIONS_TAB]`；
全量注册表 `MECHANICAL_RIBBON_TABS` 同为九页并在 `DRAWING_TAB` 后加入 `MARKUP_TAB` /
`LAYOUT_TAB`。`PART_RIBBON_TABS` / `ASSEMBLY_RIBBON_TABS` 不含两页。
简化接口 `SIMPLIFIED_DRAWING_TABS` 保持固定四页
`[BASIC_DRAWING_TAB, DRAWING_TAB, SKETCH_TAB, EVALUATE_TAB]`，源码注释已说明两页仅属完整 band。

### 2.2 Markup 行（全部复用既有 command / action、labelKey、icon、hintKey）

| 行 id | dispatch | labelKey | icon | hintKey |
|---|---|---|---|---|
| `mechanical.markup.symbols` | action `drawingSymbols` | `drawing.panel.symbols` | `check` | — |
| `mechanical.markup.note` | `DRAWNOTE` | `draw.kind.drawnote` | `pencil` | — |
| `mechanical.markup.balloon` | `BALLOON` | `draw.kind.balloon` | `circle` | — |
| `mechanical.markup.datum_feature` | `DATUMFEATURE` | `draw.kind.datumfeature` | `axes` | — |
| `mechanical.markup.geom_tol` | `GEOMTOL` | `draw.kind.geomtol` | `check` | — |
| `mechanical.markup.surface_finish` | `SURFACEFINISH` | `draw.kind.surfacefinish` | `check` | — |
| `mechanical.markup.hole_callout` | `HOLECALLOUT` | `draw.kind.holecallout` | `pencil` | — |
| `mechanical.markup.weld_symbol` | `WELDSYMBOL` | `drawing.item.weld_symbol` | `hatch` | `drawing.item.weld_symbol.hint` |
| `mechanical.markup.smart_dimension` | `DRAWSMARTDIM` | `drawing.item.smart_dimension` | `dimlinear` | `drawing.item.smart_dimension.hint` |
| `mechanical.markup.model_items` | `DRAWMODELITEMS` | `drawing.item.model_items` | `list` | `drawing.item.model_items.hint` |
| `mechanical.markup.center_mark` | `CENTERMARK` | `drawing.item.center_mark` | `circle` | — |
| `mechanical.markup.center_line` | `CENTERLINE` | `drawing.item.center_line` | `line` | — |

`mechanical.markup.symbols` 打开既有的工程图符号面板（该面板负责坐标/文本并派发
`BALLOON`/`DATUMFEATURE`/`GEOMTOL`/`SURFACEFINISH`/`HOLECALLOUT`）；其余行是既有真实命令 token
（`DRAWNOTE` / `BALLOON` / `DATUMFEATURE` / `GEOMTOL` / `SURFACEFINISH` / `HOLECALLOUT` 由
`catalog-mechanical.ts` 与 `catalog-draw-annotate.ts` 收录，`CENTERMARK`/`CENTERLINE` 为共享基座），
参数化 placement 命令仍由宿主按既有 `drawing.*` 参数诊断处理，未新增命令。

### 2.3 Layout 行

| 行 id | dispatch | labelKey | icon | hintKey |
|---|---|---|---|---|
| `mechanical.layout.new_sheet` | `NEWSHEET` | `drawing.item.new_sheet` | `plus` | — |
| `mechanical.layout.layout_list` | `LAYOUT LIST` | `draw.kind.layout` | `drawing` | — |
| `mechanical.layout.bom` | `DRAWBOM` | `drawing.item.bom` | `table` | — |
| `mechanical.layout.standard_3_view` | `DRAWVIEW STANDARD` | `mechanical.item.standard_3_view` | `viewTop` | `mechanical.item.standard_3_view.hint` |
| `mechanical.layout.drawing_tables` | action `drawingTables` | `drawing.panel.tables` | `table` | — |
| `mechanical.layout.view_palette` | action `viewPalette` | `drawing.panel.view_palette` | `drawing` | — |

`LAYOUT` 裸命令没有无参可执行形式（宿主 `parse_layout_argument` 要求 LIST/NEW/RENAME/DELETE/SET/COPY），
因此使用真实可执行的 selector 形式 `LAYOUT LIST`；`SHEETFORMAT` 同样需要 `<A4..A0>` 参数、由
Sheets 面板派发，未摆成无参行。

### 2.4 i18n

`crates/cad-ui-core/i18n/en.json` / `zh-CN.json` 新增 4 个键（两侧键集一致）：

| key | en | zh-CN |
|---|---|---|
| `mechanical.tab.markup` | Markup | 标记 |
| `mechanical.tab.layout` | Layout | 布局 |
| `mechanical.panel.markup` | Markup | 标记 |
| `mechanical.panel.layout` | Layout | 布局 |

键总数 **11106 → 11110**；行标签全部复用既有键，无新增行 i18n 键。

### 2.5 文件改动

| 文件 | 改动 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/ribbon.ts` | 新增 `MARKUP_ANNOTATE` / `LAYOUT_SHEET` panel、`MARKUP_TAB` / `LAYOUT_TAB`、全量九页注册、drawing 上下文七页集；更新注释 |
| `apps/desktop-ui/test/fixtures/mechanical-2024.json` | `ribbonOrder` 在 `mechanical.drawing` 后加 `mechanical.markup`/`mechanical.layout`；`tabs` 加两页 panel 列表 |
| `crates/cad-ui-core/i18n/en.json` / `zh-CN.json` | 新增 4 键，11106 → 11110 |
| `apps/desktop-ui/test/mechanical-markup-layout-tabs.test.ts` | 新增测试（见 §3.3） |
| 测试同步 | 见 §3.1 / §3.2 的逐个旧→新 |
| `AGENTS.md` | 机械域句补充工程图 Markup/Layout 页签 |
| `docs/validation-mechanical-ui-r269-ribbonmarkup.md` | 本文件（NOT RUN） |

## 3. 测试同步与新增

### 3.1 旧断言同步（逐个旧→新）

- `apps/desktop-ui/test/mechanical-domain.test.ts`
  - 测试名 `the seven CommandManager tabs…` → `the nine CommandManager tabs…`
  - `MECHANICAL_RIBBON_TABS.length, 7` → `9`
- `apps/desktop-ui/test/mechanical-simplified-commandmanager.test.ts`
  - `MECHANICAL_RIBBON_TABS.length, 7` → `9`（含消息 `seven tabs` → `nine tabs`）
  - 普通页签 id 列表：在 `mechanical.drawing` 后加 `mechanical.markup`、`mechanical.layout`
  - drawing 上下文普通集 ids：`[drawing, sketch, evaluate, view, options]` → `[drawing, markup, layout, sketch, evaluate, view, options]`
  - part/assembly `absent` 列表补充 `mechanical.markup`、`mechanical.layout`
  - 每 kind `tabs.length, 5` → `ids.length`（part 5 / assembly 5 / drawing 7）；distinct 检查同样用 `ids.length`
  - 全量 `7` → `9`（消息 `seven-tab` → `nine-tab`；覆盖集消息 `seven registered tabs` → `nine registered tabs`）
  - `MECHANICAL_HELP_ENTRIES.length, 168` → `175`
  - 关闭简化后顺序列表在 `drawing` 后加 `markup`、`layout`（消息 `seven tabs` → `nine tabs`）
  - chrome 选择消息 `registered seven tabs` → `registered nine tabs`
- `apps/desktop-ui/test/mechanical-help-center.test.ts`
  - `expected.length, 168` / `MECHANICAL_HELP_ENTRIES.length, 168`（两处）→ `175`（消息同步）
  - 缺失命名候选数 `124` → `130`（消息同步）
- `apps/desktop-ui/test/mechanical-help-simplified.test.ts`
  - `rows.length, 168` / `MECHANICAL_HELP_ENTRIES.length, 168` → `175`
  - explicit 保持 `35`；candidates `133` → `140`；backed `9` → `10`；visible `44` → `45`
  - 缺失候选 `124` → `130`
- i18n 键总数（全部 7 个测试文件）
  - `pending-copy.test.ts`：`TOTAL_KEYS = 11106` → `11110`；测试名 `11106-key set` → `11110-key set`
  - `detail-ellipse-panel.test.ts`：测试名 `11106-key set` → `11110-key set`；`zh/en length 11106` → `11110`
  - `detail-scale.test.ts`：测试名 `11106-key set` → `11110-key set`；`zh/en length 11106` → `11110`
  - `revision-table-export.test.ts`：`zh/en length 11106` → `11110`
  - `table-list-exports.test.ts`：`zh/en length 11106` → `11110`
  - `mechanical-hole-npt-thread.test.ts`：`zh/en length 11106` → `11110`（消息 `stays 11106` → `stays 11110`）
  - `mechanical-hole-bspt-thread.test.ts`：`zh/en length 11106` → `11110`（消息同步）

### 3.2 Help Center 派生计数说明

Help Center 对 `command:`/`action:` 去重，首次出现优先。Markup/Layout 新增 7 个首次出现的
command 条目：`DRAWNOTE`、`BALLOON`、`DATUMFEATURE`、`GEOMTOL`、`SURFACEFINISH`、`HOLECALLOUT`
（category `mechanical.tab.markup`）与 `LAYOUT LIST`（category `mechanical.tab.layout`）；
其余行（`WELDSYMBOL`/`DRAWSMARTDIM`/`DRAWMODELITEMS`/`CENTERMARK`/`CENTERLINE`/`NEWSHEET`/
`DRAWBOM`/`DRAWVIEW STANDARD`/`drawingSymbols`/`drawingTables`/`viewPalette`）在 Drawing 页已出现，
保持首次 Drawing 分类。因此条目 168 → 175；`LAYOUT LIST` 的 labelKey `draw.kind.layout` 带真实
`draw.kind.layout.hint`，backed/visible 各 +1，其余 6 个候选缺失保持隐藏。

### 3.3 新增测试 `mechanical-markup-layout-tabs.test.ts`

1. 页签注册与上下文：全量九页顺序、drawing 七页顺序、part/assembly 不含两页、drawing 集复用同一
   registered tab 对象、简化 drawing 固定四页且不含两页。
2. 面板与行：两 tab 的 labelKey/icon、panel id/titleKey、行数；Markup 12 行、Layout 6 行的 exact
   command/action、labelKey、icon、hintKey；全部行无 `pendingKey` 且恰有一个 dispatch token。
3. 真实命令准入与唯一性：15 个 command 都在 `COMMAND_CATALOG`（或其 base selector）、
   `commandOwnerDomains` 为 `[]` 或含 `mechanical`、`commandAllowedInDomain(..., 'mechanical')` 为真；
   12 个 mechanical-only 命令 owner 为 `['mechanical']`；`CENTERMARK`/`CENTERLINE`/`LAYOUT LIST`
   共享基座；用 `HOST_NAMES` 经 `admitCommandText` 验证全部 command 行前端准入 `admitted`；
   tab/panel/row id 在 ribbon+menu 全局唯一，新行 id 与 simplified 行不冲突。
4. i18n：四个新键中英精确值、两 catalog 键集一致、新页签/面板/行全部键在两侧存在且非空。
5. Help Center：两个新 category 出现；7 个新 command 条目 category/id 精确；
   Markup/Layout 的每个 command 与 action 都能在 `MECHANICAL_HELP_ENTRIES` 找到。

## 4. 未运行验证（主控执行）

以下命令本轮 lane **NOT RUN**：

```bash
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

## 5. 风险点

- 参数化 placement 命令（`DRAWNOTE`/`BALLOON`/`DATUMFEATURE`/`GEOMTOL`/`SURFACEFINISH`/`HOLECALLOUT`）
  作为无参 ribbon 行派发时，由宿主既有 `drawing.*` 参数诊断拒绝缺参调用；既有 Symbols 面板 action 仍
  提供坐标/文本的完整输入路径。未新增任何命令或参数语法。
- `LAYOUT LIST` 是已注册 selector 形式；不使用裸 `LAYOUT`（宿主语法要求子命令）。
- Help Center 的 7 个新增条目使 168→175、缺失候选 124→130、visible 44→45 等派生计数同步变化；
  若主控运行后出现帮助分类相关断言失败，请按 §3.2 的首次出现规则核对。
- 机械域 ribbon.ts 行数仍在 1000 行门禁内（本轮新增 ~60 行）；测试文件均 ≤1000 行。

## 主控合并验证（2026-12-29）

- 与 `holethreadgroup` lane 合并后 i18n 最终 11115 键：`detail-ellipse-panel.test.ts`/`detail-scale.test.ts`/`mechanical-hole-bspt-thread.test.ts`/`mechanical-hole-npt-thread.test.ts`/`pending-copy.test.ts`/`revision-table-export.test.ts`/`table-list-exports.test.ts` 总计断言 11110/11111 → 11115；`mechanical-help-center.test.ts` 同步 candidates 133→140、backed 9→10、visible 44→45、新增 `command:LAYOUT LIST` 与 `draw.kind.layout.hint` 顺序；`mechanical-markup-layout-tabs.test.ts` 行/面板唯一性按 ribbon 与 menu 分开断言（menu 有意复用 ribbon panel 对象）且新增行 id 不再与自身集合比较。
- 主控验证：`npm test` 6801 passed / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11115、file-size 7526、architecture 42）通过、`cad-ui-core --lib` 1637 / 1 ignored。
