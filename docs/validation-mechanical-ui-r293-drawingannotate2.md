# 机械设计域 UI / 能力复刻第 293 轮（lane `drawingannotate2`）验证记录（NOT RUN）

本 lane 只编辑文件，**未运行** cargo test/build/check、npm test/build/tsc、任何截图或门禁；全部验证由主控执行。

## 1. 范围

Drawing 页签的“注释”面板（`mechanical.drawing.annotate`）补齐其余五个符号工具按钮，与 Markup 页签的
六个符号按钮一致，每行打开已有 Symbols 托盘面板（`drawing.symbols`）并只显示对应工具区：

- `mechanical.drawing_datum_feature`：`labelKey: draw.kind.datumfeature`、`icon: axes`、
  `action: SHELL_ACTIONS.drawingDatumFeature`（基准要素，`datum_feature`）。
- `mechanical.drawing_geom_tol`：`labelKey: draw.kind.geomtol`、`icon: check`、
  `action: SHELL_ACTIONS.drawingGeomTol`（几何公差，`geom_tol`）。
- `mechanical.drawing_surface_finish`：`labelKey: draw.kind.surfacefinish`、`icon: check`、
  `action: SHELL_ACTIONS.drawingSurfaceFinish`（表面粗糙度，`surface_finish`）。
- `mechanical.drawing_hole_callout`：`labelKey: draw.kind.holecallout`、`icon: pencil`、
  `action: SHELL_ACTIONS.drawingHoleCallout`（孔标注，`hole_callout`）。
- `mechanical.drawing_weld_symbol`：`labelKey: drawing.item.weld_symbol`、`icon: hatch`、
  `action: SHELL_ACTIONS.drawingWeldSymbol`、`hintKey: drawing.item.weld_symbol.hint`（焊接符号，
  `weld_symbol`；沿用 Markup 行与 BOM 行的既有 hint）。

五行位于 `mechanical.drawing_balloon` 之后、`mechanical.drawing_symbols` 总行之前；面板 `DRAWING_ANNOTATE`
实际 **13 → 18 行**（action 行 3 → 8，其中新增 5 行；command 行仍 10）。`mechanical.drawing_symbols` 总行保留，
清除工具过滤并显示全部六类。五行均无 `command`、无 `pendingKey`；行 id 唯一。`SHELL_ACTIONS` 五个 token
早已存在，`PANEL_ACTIONS` 早已设置 `focusTrayPanel('drawing.symbols')` 与对应
`requestDrawingSymbolTool(...)`，本轮不改 `actions.ts`/`panel-actions.ts`。

无新命令 ID/action/i18n 键（目录键数保持 11127）、无 schema/minor/后端/依赖/插件变更。

### 改动文件

- `apps/desktop-ui/src/domains/mechanical/ribbon.ts`（595 → **603 行**）：`DRAWING_ANNOTATE` 在
  `drawing_balloon` 之后、`drawing_symbols` 之前新增上述五 action 行，并更新相邻注释。
- `apps/desktop-ui/test/mechanical-drawing-annotate-buttons.test.ts`（210 → **330 行**）：行列表/计数/action/
  command 同步与新增覆盖（见 §3）。
- `apps/desktop-ui/test/mechanical-markup-layout-tabs.test.ts`（656 行，仅 5 处旧→新）：Help Center 五个符号
  action 条目的首见 id/category 随 Drawing 页签先行而变化（见 §2）。
- `AGENTS.md`（613 行）：Drawing 页签段补“第 293 轮”注释面板五个符号按钮及打开的 Symbols 工具区。
- `docs/validation-mechanical-ui-r293-drawingannotate2.md`（本文件）：NOT RUN 验证记录。

## 2. 旧测试同步（旧 → 新）

Help Center 按首见 token 去重，`MECHANICAL_RIBBON_TABS` 中 Drawing 页签先于 Markup 页签遍历，因此
Drawing 新增行抢先成为首见：

| 文件 | 旧 | 新 |
|---|---|---|
| `apps/desktop-ui/test/mechanical-markup-layout-tabs.test.ts` | `drawingDatumFeature`: `'mechanical.markup.datum_feature'`, `'mechanical.tab.markup'` | `'mechanical.drawing_datum_feature'`, `'mechanical.tab.drawing'` |
| 同上 | `drawingGeomTol`: `'mechanical.markup.geom_tol'`, `'mechanical.tab.markup'` | `'mechanical.drawing_geom_tol'`, `'mechanical.tab.drawing'` |
| 同上 | `drawingSurfaceFinish`: `'mechanical.markup.surface_finish'`, `'mechanical.tab.markup'` | `'mechanical.drawing_surface_finish'`, `'mechanical.tab.drawing'` |
| 同上 | `drawingHoleCallout`: `'mechanical.markup.hole_callout'`, `'mechanical.tab.markup'` | `'mechanical.drawing_hole_callout'`, `'mechanical.tab.drawing'` |
| 同上 | `drawingWeldSymbol`: `'mechanical.markup.weld_symbol'`, `'mechanical.tab.markup'` | `'mechanical.drawing_weld_symbol'`, `'mechanical.tab.drawing'` |

五 token 的 `labelKey`（`draw.kind.datumfeature`/`draw.kind.geomtol`/`draw.kind.surfacefinish`/
`draw.kind.holecallout`/`drawing.item.weld_symbol`）、`icon`（`axes`/`check`/`check`/`pencil`/`hatch`）与
`hintKey`（前四个为命名候选 `draw.kind.*.hint`，weld 为显式 `drawing.item.weld_symbol.hint`，均不变）；
前四个 `.hint` 键仍不在目录中，weld hint 存在于 en/zh。

Help 计数按实际推导**不变**（新行复用既有 token，不新增条目；weld 新行保留显式 `hintKey`，显式/候选分类不变）：

- entries / rows：**180**（不变）
- explicit hints：**38**（不变；weld 首见行保留显式 hintKey）
- candidates：**142**（不变）
- backed：**10**（不变）
- visible hints：**48**（不变）
- hidden candidates：**132**（不变）

`mechanical-help-center.test.ts`/`mechanical-help-simplified.test.ts`/`mechanical-help-center-fallback.test.ts`/
`mechanical-simplified-commandmanager.test.ts` 的计数与 expected 遍历均自洽，无需改动；`mechanical-2024.json`
只 pin 页签/面板 id，不 pin 行，无需改；`mechanical-symbol-tool.test.ts`、`drawing-symbols-panel.test.ts` 与
Markup 面板的行列表/计数（14 行，8 action）未变，无需改。`mechanical-drawing-annotate-buttons.test.ts` 旧断言
同步（13→18 行、3→8 action、action 行 id 列表）并扩展（见 §3）。

## 3. 新测试矩阵（`apps/desktop-ui/test/mechanical-drawing-annotate-buttons.test.ts`，330 行）

| 测试 | 覆盖 |
|---|---|
| `the Drawing Annotation panel carries the Note and six symbol action rows` | `DRAWING_ANNOTATE` 18 行精确 id 顺序（Note、Balloon、五个符号行在 center_line 后、drawing_symbols 前）；行 id 唯一；8 个 action 行（note/balloon/datum/geom/surface/hole/weld/symbols）；10 个既有 command 行保留；七行 action/labelKey/icon 精确、command/pendingKey undefined；前六行 hintKey undefined，weld 保留 `drawing.item.weld_symbol.hint`；drawing_symbols 总行不变 |
| `the shell and panel actions focus the existing Note and Symbols panels` | 六个 `SHELL_ACTIONS` 符号 token 值；`PANEL_ACTIONS.drawingNote()`、`drawingBalloon()` 原断言；五个新 action 调用后 `focusedPanel='drawing.symbols'`、`trayHidden=false`、`currentDrawingSymbolTool()` 分别为 `datum_feature`/`geom_tol`/`surface_finish`/`hole_callout`/`weld_symbol` |
| `the Note and Symbols tray panels keep their real dispatch funnels` | 原 Note/Symbols 面板 kind/titleKey 与源码派发断言（未改） |
| `the Help Center first occurrences move to the Drawing tab action rows` | note/balloon 原断言；五 token Help action 首见 id=`mechanical.drawing_datum_feature`/`mechanical.drawing_geom_tol`/`mechanical.drawing_surface_finish`/`mechanical.drawing_hole_callout`/`mechanical.drawing_weld_symbol`、category=`mechanical.tab.drawing`、labelKey/icon/hintKey 精确；每 token 仅一条且 Drawing 顺序；Markup 五行仍持同 token；entries 仍 180；en/zh 五个标签双语言值；四个新 `.hint` 不存在，weld `.hint` 存在；双目录键数 11127 |

## 4. 主控验证命令（本 lane NOT RUN）

```bash
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

## 主控验证（2026-12-29）

- 主控修复：`mechanical-help-center-fallback.test.ts` 可见 hint 行精确列表同步（`action:drawingWeldSymbol` 首现移到 `command:DRAWMODELITEMS` 后、`command:WELDSYMBOL` 前）；`npm test` 6853 passed / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11127、file-size 7594、architecture 42、file-naming、command-docs 0 mismatches）通过；无 Rust 改动，未跑 cargo。
