# 机械设计域 UI / 能力复刻第 281 轮验收（Markup 面板路由 lane，NOT RUN）

本轮并行 lane `markuppanel`（worktree `r281-markuppanel`，分支 `solidworks/r281-markuppanel`，基于 main `14613129b`）：
把工程图 Markup（标记）页签的图纸注释、零件序号、基准要素、几何公差、表面粗糙度、孔标注、焊接符号按钮
从“派发缺参数的裸命令”改为打开已有的真实托盘面板（Note / Symbols）。**本 lane 未运行任何测试、构建、类型检查或截图（全部 NOT RUN）**，
仅编辑源码/测试/文档并提交；验证由主控执行。

## 1. 本 lane 改动

| 文件 | 改动 |
|---|---|
| `apps/desktop-ui/src/ribbon/actions.ts`（397 行） | `SHELL_ACTIONS` 新增 `drawingNote: 'drawingNote'`（紧邻 `drawingSymbols`）。 |
| `apps/desktop-ui/src/chrome/panel-actions.ts`（142 行） | `PANEL_ACTIONS` 新增 `drawingNote: () => focusTrayPanel('drawing.note_panel')`（紧邻 `drawingSymbols`）；`drawingSymbols` 仍聚焦 `drawing.symbols`。 |
| `apps/desktop-ui/src/domains/mechanical/ribbon.ts`（580 行） | `MARKUP_ANNOTATE` 行改动（见下），面板注释同步；无新行/新命令 ID/i18n 键。 |
| `apps/desktop-ui/test/mechanical-markup-layout-tabs.test.ts`（592 行） | 命令/动作行拆分，Help 期望与新增契约测试（见第 3、4 节）。 |
| `apps/desktop-ui/test/mechanical-help-center.test.ts`（584 行） | Help 条目 pin 177 → 172（2 处）。 |
| `apps/desktop-ui/test/mechanical-help-simplified.test.ts`（308 行） | 条目 177 → 172、候选 140 → 135、隐藏 130 → 125。 |
| `apps/desktop-ui/test/mechanical-help-center-fallback.test.ts`（249 行） | 候选 140 → 135、隐藏 130 → 125、条目 177 → 172。 |
| `apps/desktop-ui/test/mechanical-simplified-commandmanager.test.ts`（869 行） | Help 条目 pin 177 → 172。 |
| `AGENTS.md` | Markup 句补充 Note/Symbols 面板路由与仍直接派发的六条命令。 |

无 Rust/后端/命令 ID/schema/minor/插件/依赖改动；i18n 键数保持 **11123**（未改 `crates/cad-ui-core/i18n/*`，未新增 hint key）。

### Markup 行（`mechanical.markup.panel`，共 14 行，`command` 13 → 6，`action` 1 → 8）

作用域：`MARKUP_ANNOTATE` 位于 drawing 上下文的 Markup 页签（仅在 drawing 出现，Simplified 固定四页集不变）。

行改为 action：

- `mechanical.markup.note`：`action: SHELL_ACTIONS.drawingNote`（移除 `command: 'DRAWNOTE'`；保留 labelKey `draw.kind.drawnote`、icon `pencil`；不加 hintKey，与原 symbols action 风格一致，避免新增 i18n 键）。打开 `drawing.note_panel`（kind `drawingNote`，标题 `drawing.panel.note`）。
- `mechanical.markup.balloon`：`action: SHELL_ACTIONS.drawingSymbols`（保留 `draw.kind.balloon`/`circle`）。
- `mechanical.markup.datum_feature`：`action: SHELL_ACTIONS.drawingSymbols`（保留 `draw.kind.datumfeature`/`axes`）。
- `mechanical.markup.geom_tol`：`action: SHELL_ACTIONS.drawingSymbols`（保留 `draw.kind.geomtol`/`check`）。
- `mechanical.markup.surface_finish`：`action: SHELL_ACTIONS.drawingSymbols`（保留 `draw.kind.surfacefinish`/`check`）。
- `mechanical.markup.hole_callout`：`action: SHELL_ACTIONS.drawingSymbols`（保留 `draw.kind.holecallout`/`pencil`）。
- `mechanical.markup.weld_symbol`：`action: SHELL_ACTIONS.drawingSymbols`（保留 `drawing.item.weld_symbol`/`hatch`；**保留** `hintKey: 'drawing.item.weld_symbol.hint'`，即既有帮助文本，不新增键）。打开 `drawing.symbols`（kind `drawingSymbols`，标题 `drawing.panel.symbols`）。

`mechanical.markup.symbols` 保持 `action: SHELL_ACTIONS.drawingSymbols`。

保留 command 行（6 条，顺序不变）：

- `mechanical.markup.revcloud`（`REVCLOUD`，hint `draw.kind.revcloud.hint`）
- `mechanical.markup.revcloud_properties`（`REVCLOUDPROPERTIES`，hint `draw.kind.revcloudproperties.hint`）
- `mechanical.markup.smart_dimension`（`DRAWSMARTDIM`，hint `drawing.item.smart_dimension.hint`）
- `mechanical.markup.model_items`（`DRAWMODELITEMS`，hint `drawing.item.model_items.hint`）
- `mechanical.markup.center_mark`（`CENTERMARK`）
- `mechanical.markup.center_line`（`CENTERLINE`）

`DRAWNOTE`/`BALLOON`/`DATUMFEATURE`/`GEOMTOL`/`SURFACEFINISH`/`HOLECALLOUT`/`WELDSYMBOL` 命令本身仍在共享 catalog 与 mechanical 域所有权表中（仅 ribbon 按钮改为面板动作；`WELDSYMBOL` 仍由 Drawing 页签 `mechanical.weld_symbol` 行直接派发）。

面板：`drawing.note_panel`（`DrawingNoteBody`，已有 X/Y/文本/边框/对齐/内边距/旋转角度/样式等字段）与 `drawing.symbols`（`SymbolsPanel`，唯一拥有 `BALLOON`/`DATUMFEATURE`/`GEOMTOL`/`SURFACEFINISH`/`HOLECALLOUT`/`WELDSYMBOL` 纸面坐标/文本/类型与真实命令派发的面板）均为既有托盘条目，未改动 tray/body。

## 2. Help Center 计数推导（按实际 `mechanical-help.ts` 首现去重逻辑）

Help 条目按 dispatch token（`command:` + 大写值 / `action:` + 值）去重，遍历顺序为普通 ribbon（含 Markup）→ Simplified → 菜单。
本轮 Markup 改动对 Help 的影响：

- 移除 5 个 command 条目：`BALLOON`、`DATUMFEATURE`、`GEOMTOL`、`SURFACEFINISH`、`HOLECALLOUT`（它们之前只在 Markup 行出现；这 5 行改为 `drawingSymbols`，与 Drawing 页签 `mechanical.drawing_symbols` 已产生的 action 条目去重）。
- `DRAWNOTE` command 条目移除，新增 `drawingNote` action 条目（首现 id `mechanical.markup.note`，category `mechanical.tab.markup`，labelKey `draw.kind.drawnote`，hintKey 候选 `draw.kind.drawnote.hint`），净 0。
- `WELDSYMBOL` command 条目仍存在且仍首现于 Drawing 页签 `mechanical.weld_symbol`（`mechanical.tab.drawing`，显式 hint `drawing.item.weld_symbol.hint`）；Markup 行改为 action 不再影响该条目（同为 `drawingSymbols` 去重）。
- `drawingSymbols` action 条目首现仍为 Drawing 页签 `mechanical.drawing_symbols`（category `mechanical.tab.drawing`，labelKey `drawing.panel.symbols`，hintKey 候选 `drawing.panel.symbols.hint`，两个 hint 候选都不在 catalog 中，保持隐藏）。

因此实际计数：条目 **177 → 172**；显式 hint 首行 **37 不变**；候选首行 **140 → 135**；被 catalog 支持的候选项 **10 不变**；可见 hint **47 不变**（37 + 10）；隐藏候选 **130 → 125**。i18n 键数保持 11123。

## 3. 旧测试同步（逐个旧 → 新）

- `mechanical-markup-layout-tabs.test.ts`
  - `MARKUP_COMMANDS` 13 行 → 6 行（revcloud、revcloud_properties、smart_dimension、model_items、center_mark、center_line；删除 DRAWNOTE/BALLOON/DATUMFEATURE/GEOMTOL/SURFACEFINISH/HOLECALLOUT/WELDSYMBOL 7 个命令行）。
  - 新增 `MARKUP_ACTIONS`（8 行：symbols、note、balloon、datum_feature、geom_tol、surface_finish、hole_callout、weld_symbol）；`LAYOUT_ACTIONS` 从原 `ACTION_ROWS` 拆出（drawing_tables、view_palette）；`ACTION_ROWS = [...MARKUP_ACTIONS, ...LAYOUT_ACTIONS]`。
  - `markupPanel.items.length` 断言：`MARKUP_COMMANDS.length + 1` → `MARKUP_COMMANDS.length + MARKUP_ACTIONS.length`（= 14）；`layoutPanel.items.length`：`LAYOUT_COMMANDS.length + 2` → `+ LAYOUT_ACTIONS.length`（= 6）。
  - 面板行断言：原只逐行核对 layout action；新增逐行核对 `MARKUP_ACTIONS`（action/labelKey/icon/command undefined/pendingKey undefined），layout 改为核对 `LAYOUT_ACTIONS`。
  - `EXPLICIT_HINTS`：`mechanical.markup.weld_symbol` 保留（action 行仍带 `drawing.item.weld_symbol.hint`）；其余 5 条不变。
  - Help 期望列表：删除 `DRAWNOTE`、`BALLOON`、`DATUMFEATURE`、`GEOMTOL`、`SURFACEFINISH`、`HOLECALLOUT` 6 条 command 期望；新增 action 断言 `drawingSymbols`（首现 `mechanical.drawing_symbols`，`mechanical.tab.drawing`，labelKey `drawing.panel.symbols`，hintKey `drawing.panel.symbols.hint`）与 `drawingNote`（首现 `mechanical.markup.note`，`mechanical.tab.markup`，labelKey `draw.kind.drawnote`，hintKey `draw.kind.drawnote.hint`）；新增 6 个 command 条目为 null 的断言；新增 `WELDSYMBOL` 仍为 command、首现 `mechanical.weld_symbol`、category `mechanical.tab.drawing`、hint 不变的断言。
  - 其余断言（布局页签顺序、简化四页集、REVCLOUD/REVCLOUDPROPERTIES 共享基座与准入、命令域所有权列表、行 id 唯一）未放宽，保留。
- `mechanical-help-center.test.ts`：`expected.length` 177 → 172；`MECHANICAL_HELP_ENTRIES.length` 177 → 172。
- `mechanical-help-simplified.test.ts`：`rows.length` 177 → 172；`MECHANICAL_HELP_ENTRIES.length` 177 → 172；`candidates.length` 140 → 135；隐藏候选 130 → 125；`explicit` 37、`backed` 10、`visible` 47 不变（保留原断言）。
- `mechanical-help-center-fallback.test.ts`：`candidates.length` 140 → 135；隐藏候选 130 → 125；`MECHANICAL_HELP_ENTRIES.length` 177 → 172；可见 hint 列表与 `backed` hintKey 列表不变（`command:WELDSYMBOL` 仍可见，来自 Drawing 页签行）。
- `mechanical-simplified-commandmanager.test.ts`：`MECHANICAL_HELP_ENTRIES.length` 177 → 172。
- 未改 `drawing-symbols-panel.test.ts`（仍核对 Drawing 页签 `mechanical.drawing_symbols` action 与面板接线；Markup 行另由本 lane 测试覆盖）；未改 `mechanical-domain.test.ts`/`mechanical-entrypoints.test.ts`/`domain-ribbon-placement.test.ts`/`fixtures/mechanical-2024.json`（均只 pin 页签/面板/托盘结构，不 pin Markup 行命令；`domain-round50-truth.test.ts` 的 `SHELL_ACTIONS.drawingSymbols` 文档 pin 仍满足）。

## 4. 新测试矩阵（`mechanical-markup-layout-tabs.test.ts` 新增/强化）

新增测试 `the Markup Note and Symbol buttons open the real tray panels instead of firing bare commands`：

1. Markup 面板仍 14 行；command 行精确为 6 条且顺序为 revcloud、revcloud_properties、smart_dimension、model_items、center_mark、center_line；action 行 8 行。
2. 8 个 action 行逐行精确断言 row id、action、labelKey、icon（note → `drawingNote`；symbols 与六符号工具 → `drawingSymbols`），且 `command === undefined`、`pendingKey === undefined`。
3. `mechanical.markup.weld_symbol` 保留 hintKey `drawing.item.weld_symbol.hint`；`mechanical.markup.note` 无 hintKey（不新增 i18n 键）。
4. Markup 行 id 唯一（14 行）。
5. `SHELL_ACTIONS.drawingNote === 'drawingNote'`、`SHELL_ACTIONS.drawingSymbols === 'drawingSymbols'`；`PANEL_ACTIONS.drawingNote` 与 `PANEL_ACTIONS.drawingSymbols` 均为函数。
6. 托盘面板存在：`drawing.note_panel`（kind `drawingNote`，titleKey `drawing.panel.note`）与 `drawing.symbols`（kind `drawingSymbols`，titleKey `drawing.panel.symbols`）。
7. 调用 `PANEL_ACTIONS.drawingNote()` 后 `focusedPanel === 'drawing.note_panel'`、`trayHidden === false`；`PANEL_ACTIONS.drawingSymbols()` 后 `focusedPanel === 'drawing.symbols'`、`trayHidden === false`（均 `resetDomainStore()` 隔离）。

既有测试新增的 Help 断言（同文件 Help Center 用例）：action `drawingNote`/`drawingSymbols` 条目字段精确；6 个命令条目为 null；`WELDSYMBOL` 仍为 Drawing 页签 command 条目。

未新增其它测试文件；未运行。

## 5. 主控验证命令（本 lane 全部 NOT RUN）

```bash
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

本 lane 未运行：`npm test`、`npm run build`、`tsc`、`cargo test/check/build`、Python 门禁、截图/桌面运行。

## 6. 风险点

- Help 条目 177 → 172 是静态推导（去重遍历实际代码逻辑）；若主控实际运行发现计数不同，以实际为准同步 4 个 Help 测试中的计数。
- `drawingNote` 为新 action token，已同时加入 `SHELL_ACTIONS`（行校验/Help）与 `PANEL_ACTIONS`（实际聚焦）；未新增任何命令 ID、i18n 键、schema/minor。
- Markup 页签的 Note/Symbols 行复用既有面板：面板内的命令派发语法不变（`DRAWNOTE …`、`BALLOON …` 等），仅按钮改为聚焦面板；`drawingSymbols` 六符号工具都打开同一 Symbols 面板，用户需在面板内选择对应工具（与 Drawing 页签既有行为一致）。
- `mechanical-markup-layout-tabs.test.ts` 592 行、`ribbon.ts` 580 行、Help tests 584/308/249/869 行，均低于 1000 行门限；未触及接近 1000 行的文件。

## 主控验证（2026-12-29）

- 主控验证：`npm test` 6834 passed / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11123、file-size 7564、architecture 42、file-naming、command-docs 0 mismatches）通过；无 Rust 改动，未跑 cargo。
- 主控真实宿主证据：重建 debug host 嵌入 r281 dist 后，用 `scripts/capture-full.sh --no-build` + Weston headless 打开 `drawing-mechanical.ymodel`，probe 点 Markup → 图纸注释；读回 `noteButton=true`、`notePanel=true`、`borderChecked=true`、`justifyValue="center"`、`paddingValue="2.5"`、`shapeValue="circle"`、`error=no error`；产出 `docs/evidence/mechanical-ui-r281-2026-12-29/r281-note-panel.png`（1600×931，161828 bytes）与日志。截图显示 Note 面板（X/Y/引线/文本/高度/旋转角度/文本对齐=居中/内边距=2.5）；边框样式在可见区下方，由读回值确认已联动勾选边框。仅布局/DOM 证据。
