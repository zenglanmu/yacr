# 机械设计域 UI / 能力复刻第 284 轮验收（Symbols 工具区过滤 lane，NOT RUN）

本轮并行 lane `symboltool`（worktree `r284-symboltool`，分支 `solidworks/r284-symboltool`，基于 main `45eedc576`）：
工程图 Markup（标记）页签的六个符号按钮（零件序号/基准要素/几何公差/表面粗糙度/孔标注/焊接符号）
分别打开 Symbols 面板并只显示对应工具区；总“工程图符号”按钮仍显示全部六个工具区。
**本 lane 未运行任何测试、构建、类型检查或截图（全部 NOT RUN）**，仅编辑源码/测试/文档并提交；
验证由主控执行。

## 1. 本 lane 改动

| 文件 | 改动 |
|---|---|
| `apps/desktop-ui/src/domains/drawing/symbol-tool.ts`（新增，72 行） | 纯 store：`DrawingSymbolTool` 六值联合、`requestDrawingSymbolTool`/`currentDrawingSymbolTool`/`clearDrawingSymbolTool`/`resetDrawingSymbolToolStore`、`subscribeDrawingSymbolToolStore`/`drawingSymbolToolSnapshot`；无 DOM/React 依赖，初始 `null`=全部工具。 |
| `apps/desktop-ui/src/ribbon/actions.ts`（397→409 行） | `SHELL_ACTIONS` 新增 `drawingBalloon`/`drawingDatumFeature`/`drawingGeomTol`/`drawingSurfaceFinish`/`drawingHoleCallout`/`drawingWeldSymbol`，值同名；`drawingSymbols`/`drawingNote` 不变。 |
| `apps/desktop-ui/src/chrome/panel-actions.ts`（142→175 行） | `PANEL_ACTIONS` 新增六个工具实现（`requestDrawingSymbolTool(...)` + `focusTrayPanel('drawing.symbols')`）；`drawingSymbols` 改为 `clearDrawingSymbolTool()` + `focusTrayPanel('drawing.symbols')`；`drawingNote` 不变。 |
| `apps/desktop-ui/src/domains/mechanical/ribbon.ts`（580→582 行） | Markup 六行 action 改为各自新 token（labelKey/icon/weld hintKey/顺序不变）；symbols 总行仍 `drawingSymbols`；note 仍 `drawingNote`；command 行仍 6；面板仍 14 行。 |
| `apps/desktop-ui/src/domains/drawing/SymbolsPanel.tsx`（347→393 行） | 订阅 `symbol-tool` store（`useSyncExternalStore`）；六个工具块各包入 `<section className="drawing-symbols__tool" data-symbol-tool="..." hidden={activeTool !== null && activeTool !== '<tool>'}>`；总 hint/no_sheet/error/X-Y 共享坐标留在 section 外；state/按钮/提交逻辑不变。 |
| `apps/desktop-ui/src/style.css`（+5 行，6196 行） | `.drawing-symbols__tool { display: contents; }`（全部显示时子字段仍是 `.drawing-fields` 的直接 flex 项，间距与原布局一致）与 `.drawing-symbols__tool[hidden] { display: none; }`（`hidden` 生效）。 |
| `apps/desktop-ui/test/mechanical-markup-layout-tabs.test.ts`（592→656 行） | 六行 action 期望改新 token；SHELL_ACTIONS/PANEL_ACTIONS 断言；总按钮清空；Help 六条新 action 条目断言。 |
| `apps/desktop-ui/test/mechanical-symbol-tool.test.ts`（新增，210 行） | 新测试矩阵（见第 4 节）。 |
| `apps/desktop-ui/test/mechanical-help-center.test.ts`（584 行） | Help 条目 172→178（2 处）。 |
| `apps/desktop-ui/test/mechanical-help-simplified.test.ts`（308 行） | 条目 172→178、explicit 37→38、candidates 135→140、visible 47→48、隐藏 125→130。 |
| `apps/desktop-ui/test/mechanical-help-center-fallback.test.ts`（249 行） | explicit 37→38、candidates 135→140、visible 47→48、隐藏 125→130、条目 172→178；visibleEn 在 `command:REVCLOUDPROPERTIES` 与 `command:LAYOUT LIST` 之间插入 `action:drawingWeldSymbol`。 |
| `apps/desktop-ui/test/mechanical-simplified-commandmanager.test.ts`（869 行） | Help 条目 172→178。 |
| `AGENTS.md` | Markup 句补“六个符号按钮分别打开 Symbols 面板对应工具区，总工程图符号显示全部六类”。 |
| `docs/validation-mechanical-ui-r284-symboltool.md` | 本文件（NOT RUN）。 |

无 Rust/后端/命令 ID/schema/minor/插件/依赖改动；i18n 键数保持 **11123**（未改 `crates/cad-ui-core/i18n/*`）。

## 2. 六行 Markup action（旧 → 新）

| 行 id | 旧 action | 新 action | 行号/说明 |
|---|---|---|---|
| `mechanical.markup.balloon` | `drawingSymbols` | `drawingBalloon` | 保留 `draw.kind.balloon`/`circle` |
| `mechanical.markup.datum_feature` | `drawingSymbols` | `drawingDatumFeature` | 保留 `draw.kind.datumfeature`/`axes` |
| `mechanical.markup.geom_tol` | `drawingSymbols` | `drawingGeomTol` | 保留 `draw.kind.geomtol`/`check` |
| `mechanical.markup.surface_finish` | `drawingSymbols` | `drawingSurfaceFinish` | 保留 `draw.kind.surfacefinish`/`check` |
| `mechanical.markup.hole_callout` | `drawingSymbols` | `drawingHoleCallout` | 保留 `draw.kind.holecallout`/`pencil` |
| `mechanical.markup.weld_symbol` | `drawingSymbols` | `drawingWeldSymbol` | 保留 `drawing.item.weld_symbol`/`hatch`、`hintKey: drawing.item.weld_symbol.hint` |

不变：`mechanical.markup.symbols` → `drawingSymbols`；`mechanical.markup.note` → `drawingNote`；六个 command 行
（REVCLOUD/REVCLOUDPROPERTIES/DRAWSMARTDIM/DRAWMODELITEMS/CENTERMARK/CENTERLINE）；`MARKUP_ACTIONS` 仍 8 行、
command 仍 6 行、面板仍 14 行。

## 3. Help Center 计数推导（按 `mechanical-help.ts` 首现去重）

遍历顺序为普通 ribbon（drawing → markup → layout …）→ Simplified → 菜单。六个新 action token 各自首现于
Markup 对应行，均为新条目（+6）：

- `drawingWeldSymbol` 首现行带显式 `hintKey: drawing.item.weld_symbol.hint`（catalog 有该键）→ explicit +1、visible +1；
- `drawingBalloon`/`drawingDatumFeature`/`drawingGeomTol`/`drawingSurfaceFinish`/`drawingHoleCallout` 无显式
  hint，命名候选分别为 `draw.kind.balloon.hint`/`draw.kind.datumfeature.hint`/`draw.kind.geomtol.hint`/
  `draw.kind.surfacefinish.hint`/`draw.kind.holecallout.hint`，catalog 均无这些键（保持隐藏）→ candidates +5、backed 不变；
- `drawingSymbols` 仍首现于 Drawing 页签 `mechanical.drawing_symbols`（不变）；`drawingNote` 仍首现于
  Markup `mechanical.markup.note`（不变）；六个 command 条目（BALLOON 等）仍为 null 不变。

计数：entries 172→**178**；explicit 37→**38**；candidates 135→**140**；backed 10→**10**；visible 47→**48**；
隐藏候选 125→**130**。visibleEn 顺序新增 `action:drawingWeldSymbol`，位于 `command:REVCLOUDPROPERTIES` 后、
`command:LAYOUT LIST` 前（Markup 行在 Layout 页签之前）。

## 4. 新测试矩阵（`mechanical-symbol-tool.test.ts`）

1. store 初始 `null`；逐工具 `request`→`current`/snapshot；`clear`→null；`reset`→null/revision 0。
2. 订阅通知：request 两次、clear 一次、重复 clear 无操作、request+reset 各一次（共 5 次）；unsubscribe 生效。
3. Markup 行：14 行/6 command/8 action；总 Symbols 行 `drawingSymbols`；六行 id/action/labelKey/icon/command undefined/pending undefined；weld hint 保留；`SHELL_ACTIONS` 六值同名。
4. `PANEL_ACTIONS` 六动作各设对应 `currentDrawingSymbolTool()` 且 `focusedPanel='drawing.symbols'`/`trayHidden=false`；总 `drawingSymbols` 清 `null`；`drawingNote` 不改工具并聚焦 `drawing.note_panel`。
5. `SymbolsPanel.tsx`：六个 `data-symbol-tool` 与六个精确 `hidden={activeTool !== null && activeTool !== '...'}`、仅 6 个 section、订阅 store、共享 `drawing-fields` 根保留、总 hint 在 section 外、weld 标题在 section 内、无硬编码中文、≤1000 行；`style.css` 含 `display: contents` 与 `[hidden] { display: none; }` 两条规则。
6. `symbol-tool.ts` 纯 store（无 React/DOM/window、无中文、≤200 行）；zh/en 目录键数均 11123 且键集一致；五个 `draw.kind.*.hint` 均不存在（确认未新增键）。

## 5. 主控验证命令（全部 NOT RUN）

```bash
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

## 6. 风险点

- 全部前端执行验证 NOT RUN：新测试与旧测试的计数/顺序按源码推导（Help 172→178 等），需主控 `npm test` 实测确认。
- `SymbolsPanel` 用 `<section hidden>` + `style.css` 的 `display: contents`/`[hidden] { display: none; }` 过滤；新增样式须保持 `[hidden]` 规则优先。
- 工具过滤是会话级 store：通过总 Symbols 按钮（Drawing 页签与 Markup 页签两处 `drawingSymbols`）均会清空；直接点托盘列表进入 Symbols 面板时保留上次过滤（非本轮要求，未处理）。

## 主控验证（2026-12-29）

- 主控验证：`npm test` 6840 passed / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11123、file-size 7571、architecture 42、file-naming、command-docs 0 mismatches）通过；无 Rust 改动，未跑 cargo。
- 主控真实宿主证据：重建 debug host 嵌入 r284 dist 后，用 `scripts/capture-full.sh --no-build` + Weston headless 打开 `drawing-mechanical.ymodel`，probe 点 Markup → 零件序号；读回 `balloonButton=true`、sections 六项中 `balloon.hidden=false`、其余五项 hidden=true、可见标签仅序号项目/形状/序号引线目标X/Y/气泡大小、error=no error；产出 `docs/evidence/mechanical-ui-r284-2026-12-29/r284-balloon-tool.png`（1600×931，152898 bytes）与日志；截图确认只显示零件序号工具区。
