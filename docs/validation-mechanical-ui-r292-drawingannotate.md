# 机械设计域 UI / 能力复刻第 292 轮（lane `drawingannotate`）验证记录（NOT RUN）

本 lane 只编辑文件，**未运行** cargo test/build/check、npm test/build/tsc、任何截图或门禁；全部验证由主控执行。

## 1. 范围

Drawing 页签的“注释”面板（`mechanical.drawing.annotate`）补入两个真实工具按钮：

- `mechanical.drawing_note`：`labelKey: draw.kind.drawnote`、`icon: pencil`、`action: SHELL_ACTIONS.drawingNote`，
  打开既有 Note 托盘面板（`drawing.note_panel`，面板派发真实 `DRAWNOTE`）。
- `mechanical.drawing_balloon`：`labelKey: draw.kind.balloon`、`icon: circle`、`action: SHELL_ACTIONS.drawingBalloon`，
  打开既有 Symbols 托盘面板（`drawing.symbols`）的 Balloon 工具区（面板派发真实 `BALLOON`）。

两行位于 `mechanical.center_line` 之后、`mechanical.drawing_symbols` 总行之前，面板 `DRAWING_ANNOTATE` 实际
**11 → 13 行**（任务说明写“13→15”是误计数；以源码与实际计数为准）。两行均无 `command`、无 `pendingKey`、无
`hintKey`；行 id 唯一。`DRAWNOTE`/`BALLOON` 命令仍在命令行可用。

无新命令 ID、无 i18n 键（保持 11127）、无 schema/minor/后端/依赖/插件变更；`SHELL_ACTIONS` 与
`PANEL_ACTIONS` 复用既有 `drawingNote`/`drawingBalloon`，`ribbon/actions.ts`（423 行）与
`chrome/panel-actions.ts`（183 行）未改；`mechanical.drawing_symbols` 总行保持不变。

### 改动文件

- `apps/desktop-ui/src/domains/mechanical/ribbon.ts`（588 → **595 行**）：`DRAWING_ANNOTATE` 在
  `mechanical.center_line` 之后、`mechanical.drawing_symbols` 之前新增上述两 action 行与注释。
- `apps/desktop-ui/test/mechanical-markup-layout-tabs.test.ts`（656 行，仅 2 处旧→新）：Help Center
  `drawingNote`/`drawingBalloon` action 条目的首见 id/category 随 Drawing 页签先行而变化（见 §2）。
- `apps/desktop-ui/test/mechanical-drawing-annotate-buttons.test.ts`（**新增，210 行**）：见 §3。
- `AGENTS.md`（613 行）：Drawing 页签段补注释面板的图纸注释/零件序号按钮及打开的已有面板/派发命令。
- `docs/validation-mechanical-ui-r292-drawingannotate.md`（本文件）：NOT RUN 验证记录。

## 2. 旧测试同步（旧 → 新）

Help Center 按首见 token 去重，`MECHANICAL_RIBBON_TABS` 中 Drawing 页签先于 Markup 页签遍历，因此
Drawing 新增的同一 action token 抢先成为首见：

| 文件 | 旧 | 新 |
|---|---|---|
| `apps/desktop-ui/test/mechanical-markup-layout-tabs.test.ts` | `drawingNote`: `'mechanical.markup.note'`, `'mechanical.tab.markup'` | `drawingNote`: `'mechanical.drawing_note'`, `'mechanical.tab.drawing'` |
| 同上 | `drawingBalloon`: `'mechanical.markup.balloon'`, `'mechanical.tab.markup'` | `drawingBalloon`: `'mechanical.drawing_balloon'`, `'mechanical.tab.drawing'` |

两 token 的 `labelKey`（`draw.kind.drawnote`/`draw.kind.balloon`）、`icon`（`pencil`/`circle`）与命名候选
`hintKey`（`draw.kind.drawnote.hint`/`draw.kind.balloon.hint`）不变；两行仍无显式 `hintKey`，两个 `.hint`
键仍不在目录中。

Help 计数按实际推导**不变**（新行复用既有 token，不新增条目；无显式 hintKey，显式/候选分类不变）：

- entries / rows：**180**（不变）
- explicit hints：**38**（不变）
- candidates：**142**（不变）
- backed：**10**（不变）
- visible hints：**48**（不变）
- hidden candidates：**132**（不变）

`mechanical-help-center.test.ts`/`mechanical-help-simplified.test.ts`/`mechanical-help-center-fallback.test.ts`/
`mechanical-simplified-commandmanager.test.ts` 的计数与 expected 遍历均自洽，无需改动；`mechanical-2024.json`
只 pin 页签/面板 id，不 pin 行，无需改；Markup 面板的行列表/计数（14 行，8 action）未变，无需改。

## 3. 新测试矩阵（`apps/desktop-ui/test/mechanical-drawing-annotate-buttons.test.ts`，210 行）

| 测试 | 覆盖 |
|---|---|
| `the Drawing Annotation panel carries the Note and Balloon action rows` | `DRAWING_ANNOTATE` 13 行精确 id 顺序（Note、Balloon 在 center_line 后、drawing_symbols 前）；行 id 唯一；仅 3 个 action 行（drawing_note/drawing_balloon/drawing_symbols）；10 个既有 command 行保留；两新行 action/labelKey/icon 精确、command/pendingKey/hintKey 均 undefined；drawing_symbols 总行不变 |
| `the shell and panel actions focus the existing Note and Symbols panels` | `SHELL_ACTIONS.drawingNote === 'drawingNote'`、`drawingBalloon === 'drawingBalloon'`；`PANEL_ACTIONS.drawingNote()` → `focusedPanel='drawing.note_panel'`、`trayHidden=false` 且不触碰 symbol tool；`PANEL_ACTIONS.drawingBalloon()` → `focusedPanel='drawing.symbols'`、`trayHidden=false`、`currentDrawingSymbolTool()==='balloon'` |
| `the Note and Symbols tray panels keep their real dispatch funnels` | 托盘 `drawing.note_panel`（kind drawingNote/titleKey drawing.panel.note）与 `drawing.symbols`（kind drawingSymbols/titleKey drawing.panel.symbols）；NotePanel 源含 `drawNoteCommand(`/`invoke('cad_command'`，note.ts 含 `DRAWNOTE`；SymbolsPanel 源含 `balloonCommand(`/`invoke('cad_command'`/`data-symbol-tool="balloon"`，symbols.ts 含 `BALLOON` |
| `the Help Center first occurrences move to the Drawing tab action rows` | drawingNote/drawingBalloon Help action 条目首见 id=`mechanical.drawing_note`/`mechanical.drawing_balloon`、category=`mechanical.tab.drawing`、labelKey/icon/hintKey 精确；每 token 仅一条且 Drawing 顺序；Markup 两行仍持同 token；entries 仍 180；en/zh 标签值（Drawing Note/Balloon、图纸注释/零件序号）；两 `.hint` 键不存在；双目录键数 11127 |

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

- 主控验证：`npm test` 6853 passed / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11127、file-size 7594、architecture 42、file-naming、command-docs 0 mismatches）通过；无 Rust 改动，未跑 cargo。
