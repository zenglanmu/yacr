# 机械设计域第 289 轮 lane 记录（`drawviewsbuttons`，2026-12-29）

分支：`solidworks/r289-drawviewsbuttons`（基于 main `e55c31d7e`）。

本文件是子智能体 lane 记录：**未运行任何 `cargo test` / `cargo build` / `cargo check` /
`cargo clippy` / `cargo fmt` / `npm test` / `npm run build` / `tsc` / 截图 / 门禁脚本**，
所有验证均为 **NOT RUN**，由主控在工作树运行后回填结果。

## 1. 目标与范围

Drawing 页签的 Views 面板新增“剖面视图”和“局部视图”两个真实工具按钮，分别打开已存在的
Section 面板与 Detail 面板。两个面板此前已存在于机械托盘并带完整参数/提交逻辑
（Section：剖切线坐标、剖面线角度、剖面线缩放、视图比例、剖面线图案；Detail：圆/矩形/多边形/
椭圆边界与比例），分别派发真实 `SECTIONVIEW ...` / `DETAILVIEW ...` 命令；本轮只补 UI 入口，
不改面板字段、校验、提交漏斗或宿主命令。

无新命令 ID / 命令行词法 / schema / `.ymodel` minor / 后端 / i18n 键 / 插件 / 依赖；
i18n 键数保持 **11127**。`docs/compatibility.md` 与 `docs/mechanical-command-target.md`
由主控更新。

## 2. 实现文件

| 文件 | 行数（旧→新） | 变更 |
|---|---|---|
| `apps/desktop-ui/src/ribbon/actions.ts` | 409→**423** | `SHELL_ACTIONS` 在 `drawingNote` 后新增 `drawingSection: 'drawingSection'`、`drawingDetail: 'drawingDetail'`（注释说明面板派发 `SECTIONVIEW …`/`DETAILVIEW …`，ribbon 行不发无参数命令） |
| `apps/desktop-ui/src/chrome/panel-actions.ts` | 175→**183** | `PANEL_ACTIONS` 新增 `drawingSection: () => focusTrayPanel('drawing.section_panel')`、`drawingDetail: () => focusTrayPanel('drawing.detail_panel')`；不新增工具状态 |
| `apps/desktop-ui/src/domains/mechanical/ribbon.ts` | 582→**588** | `DRAWING_VIEWS` 在 `mechanical.standard_3_view` 之后、`mechanical.view_palette` 之前（官方 Drawing 页签“标准视图→派生视图→视图调色板”顺序）新增两行；面板行 11→**13** |
| `apps/desktop-ui/test/mechanical-drawing-views-buttons.test.ts` | 新 **177** | 新前端合约测试 5 项（见 §5） |
| `apps/desktop-ui/test/mechanical-help-center.test.ts` | 584→584 | 178→180（两处） |
| `apps/desktop-ui/test/mechanical-help-simplified.test.ts` | 308→308 | 178→180（两处）、140→142、130→132 |
| `apps/desktop-ui/test/mechanical-help-center-fallback.test.ts` | 249→249 | 140→142、130→132、178→180 |
| `apps/desktop-ui/test/mechanical-simplified-commandmanager.test.ts` | 869→869 | 178→180 |
| `AGENTS.md` | 605→605 | Drawing 页签/工具栏句补 Section/Detail 按钮打开已有面板并派发命令、命令行仍可用 |

新增行（`DRAWING_VIEWS`，`mechanical.drawing.views`）：

```ts
{ id: 'mechanical.section_view', labelKey: 'draw.kind.sectionview', icon: 'cut', action: SHELL_ACTIONS.drawingSection },
{ id: 'mechanical.detail_view', labelKey: 'draw.kind.detailview', icon: 'zoomIn', action: SHELL_ACTIONS.drawingDetail },
```

- 位置：`mechanical.projected_iso` → `mechanical.standard_3_view` →
  **`mechanical.section_view` → `mechanical.detail_view`** → `mechanical.view_palette` → `mechanical.vports`。
- 图标复用既有命令目录：`SECTIONVIEW` 为 `cut`、`DETAILVIEW` 为 `zoomIn`；
  `icons.tsx` 中均存在（`cut` 在 267 行、`zoomIn` 在 35 行）。
- 标签键 `draw.kind.sectionview`（Section View / 剖面视图）与 `draw.kind.detailview`
  （Detail View / 局部视图）已在 i18n 存在，无新键、无提示键。

托盘表（未改动，已存在）：

- `drawing.section_panel`：`kind: 'drawingSection'`、`titleKey: 'drawing.panel.section'`；
  `tray-body.tsx` 渲染 `DrawingSectionBody`，`SectionPanel.sectionViewCommand` → `invoke('cad_command')`。
- `drawing.detail_panel`：`kind: 'drawingDetail'`、`titleKey: 'drawing.panel.detail'`；
  `tray-body.tsx` 渲染 `DrawingDetailBody`，`DetailPanel` 的
  `detailViewCommand`/`detailRectCommand`/`detailPolyCommand`/`detailEllipseCommand` →
  `invoke('cad_command')`。

## 3. Help Center 计数推导

`mechanical-help.ts` 按首个 `kind:value` 去重遍历普通 ribbon → Simplified → menu。
`drawingSection`/`drawingDetail` 是新 action token（全仓此前只有托盘 kind 同名，无 action 行），
首现于普通 ribbon 的 Drawing Views 面板，且 `draw.kind.sectionview.hint` /
`draw.kind.detailview.hint` 在双语言 catalog 中均不存在，因此为 2 条新的候选、隐藏 hint：

| 计数 | 旧 | 新 |
|---|---|---|
| Help entries | 178 | **180** |
| explicit hintKey 行 | 38 | **38**（不变） |
| 候选（无 explicit hintKey） | 140 | **142** |
| 目录实际支持的候选 | 10 | **10**（不变） |
| 可见 hint 行 | 48 | **48**（不变） |
| 隐藏候选 | 130 | **132** |

新增 Help 条目（按实际遍历顺序）：

- `action:drawingSection`：id `mechanical.section_view`，category `mechanical.tab.drawing`，
  labelKey `draw.kind.sectionview`，icon `cut`，hintKey `draw.kind.sectionview.hint`。
- `action:drawingDetail`：id `mechanical.detail_view`，category `mechanical.tab.drawing`，
  labelKey `draw.kind.detailview`，icon `zoomIn`，hintKey `draw.kind.detailview.hint`。

## 4. 旧测试同步（逐个旧→新）

| 文件 | 旧断言 | 新断言 |
|---|---|---|
| `mechanical-help-center.test.ts` | `expected.length === 178`、`MECHANICAL_HELP_ENTRIES.length === 178`（消息 178 rows） | **180**（两处，消息 180 rows） |
| `mechanical-help-simplified.test.ts` | `rows.length === 178`、`MECHANICAL_HELP_ENTRIES.length === 178` | **180**（两处） |
| 同上 | `candidates.length === 140` | **142** |
| 同上 | 隐藏候选计数 **130** | **132** |
| `mechanical-help-center-fallback.test.ts` | `candidates.length === 140` | **142** |
| 同上 | 隐藏候选计数 **130** | **132** |
| 同上 | `MECHANICAL_HELP_ENTRIES.length === 178` | **180** |
| `mechanical-simplified-commandmanager.test.ts` | `MECHANICAL_HELP_ENTRIES.length === 178` | **180** |

`explicit 38`、`backed 10`、`visible 48`、可见 hint 精确列表均不变，未放宽；`explicitHint` 为
false 的两条新行没有生成 explicit hint。`mechanical-domain.test.ts`（fixture 只 pin 页签/面板/
托盘）、`drawing-domain.test.ts`、`mechanical-markup-layout-tabs.test.ts`（Markup/Layout 行）、
`mechanical-entrypoints.test.ts` 与 `mechanical-2024.json` 不需要修改：本轮未改页签/面板 id 顺序，
未新增命令行；新 action 会在既有“每个 action 是已知 shell token”检查中自然通过。

## 5. 新测试矩阵（`mechanical-drawing-views-buttons.test.ts`，5 项）

1. Drawing Views 面板 13 行精确 id 顺序（make_drawing/new_sheet/projected_* ×6/iso/
   standard_3_view/**section_view/detail_view**/view_palette/vports）；两新行的 id/labelKey/
   icon/action/command=undefined/pendingKey=undefined；13 个行 id 唯一。
2. `SHELL_ACTIONS.drawingSection === 'drawingSection'`、`drawingDetail === 'drawingDetail'`；
   `PANEL_ACTIONS` 两项为函数；调用后 `focusedPanel` 分别为
   `drawing.section_panel`/`drawing.detail_panel` 且 `trayHidden === false`。
3. 机械托盘仍含 `drawing.section_panel`（kind `drawingSection`、titleKey
   `drawing.panel.section`）与 `drawing.detail_panel`（kind `drawingDetail`、titleKey
   `drawing.panel.detail`）。
4. Help 首现：`mechanicalHelpEntryFor('action','drawingSection')` → id
   `mechanical.section_view`、category `mechanical.tab.drawing`、labelKey
   `draw.kind.sectionview`、icon `cut`、hintKey `draw.kind.sectionview.hint`；
   `drawingDetail` → id `mechanical.detail_view`、category `mechanical.tab.drawing`、labelKey
   `draw.kind.detailview`、icon `zoomIn`、hintKey `draw.kind.detailview.hint`；两 token 各一次、
   顺序为 Section 后 Detail；双语言标签值精确；两条 hint 均被隐藏；双 catalog 键数 11127。
5. `SECTIONVIEW`/`DETAILVIEW` 仍在 `COMMAND_CATALOG` 且 labelKey 正确；读源码断言
   `SectionPanel.tsx` 使用 `sectionViewCommand(` + `invoke('cad_command'`，
   `DetailPanel.tsx` 使用 `detailViewCommand(`/`detailRectCommand(`/`detailPolyCommand(`/
   `detailEllipseCommand(` + `invoke('cad_command'`（面板提交路径未变）。

## 6. 主控验证命令（全部 NOT RUN）

```bash
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

以上命令均**未运行**；主控完成后回填结果。本轮无 Rust 改动，无需 cargo 测试（若主控按全量
门禁执行则由主控决定范围）。

## 7. 风险点

- 未编译/未运行：前端测试与 `tsc` 未执行；新测试文件依赖 Node 类型剥离（只用了可擦除语法），
  需主控确认 `npm test` 通过。
- Help 计数 178→180、140→142、130→132 为按首见 token 去重逻辑推导：新增两 action token 在全仓
  此前只作为托盘 kind 存在，无其他 action 行；双语言无
  `draw.kind.sectionview.hint`/`draw.kind.detailview.hint`，故 visible 不变。
- 两行在 Drawing Views 面板中的位置选在 `standard_3_view` 之后、`view_palette` 之前；若主控要求
  与官方 SolidWorks 顺序不同，可仅调整这两行的相邻位置，不影响 Help 首现 id/category/labelKey。
- 新 action 只调用 `focusTrayPanel`，不修改面板参数/提交状态；面板重新打开保留其既有受控输入。
- 文件规模：`ribbon.ts` 588、`actions.ts` 423、`panel-actions.ts` 183、新测试 177，均 ≤1000；
  无新 i18n 键（11127）、无新命令 ID/schema/minor/后端/插件/依赖。
- 只写验证文档（NOT RUN）；`docs/compatibility.md` 与 `docs/mechanical-command-target.md`
  由主控更新。

## 主控验证（2026-12-29）

- 主控验证：`npm test` 6849 passed / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11127、file-size 7587、architecture 42、file-naming、command-docs 0 mismatches）通过；无 Rust 改动，未跑 cargo。
