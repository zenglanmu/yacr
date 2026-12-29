# 机械设计域能力复刻第 304 轮（lane `balloonstackui`，NOT RUN）

本轮 lane `balloonstackui`（worktree `r304-balloonstackui`，分支 `solidworks/r304-balloonstackui`，基于 main `4171de858`）：
为第 303 轮已实现的 `BALLOONSTACK` 命令补真实图形入口——Symbols 面板新增“成组序号 / Stacked Balloons”工具区，
Drawing 注释面板与 Markup 页签各加一个“成组序号”按钮打开该工具区；复用现有气球形状、SIZE 控件、`draw.kind.balloonstack`
标签与现有 `cad_command` 派发漏斗。**本 lane 未运行任何 cargo test/build/check、npm test/build/tsc 或截图（全部 NOT RUN）**；
只编辑源码/测试/文档并提交，验证由主控执行。无新命令 ID、后端、schema/minor、插件或依赖改动。

## 1. 工具模型与命令构造（前端）

- `apps/desktop-ui/src/domains/drawing/symbol-tool.ts` 72→**77** 行：新增导出
  `DRAWING_SYMBOL_TOOLS = [{tool,labelKey}...]`，顺序
  `balloon` → **`balloon_stack`** → `datum_feature` → `geom_tol` → `surface_finish` → `hole_callout` → `weld_symbol`；
  `balloon_stack` 的显示名复用既有 `draw.kind.balloonstack`（zh `成组序号` / en `Stacked Balloons`）；
  `DrawingSymbolTool` 由该表派生，`null` 快照表示显示全部七个工具区；`requestDrawingSymbolTool` / `currentDrawingSymbolTool` /
  `clearDrawingSymbolTool` / `resetDrawingSymbolToolStore` / `subscribe...` 行为不变。
- `apps/desktop-ui/src/domains/drawing/symbols.ts` 269→**381** 行：新增
  `BALLOON_STACK_DIRECTIONS = ['UP','DOWN','LEFT','RIGHT']`、`BalloonStackDirection`、`BALLOON_STACK_MAX_ITEMS = 64`、
  `BalloonStackInput` 与纯函数 `balloonStackCommand(input)`。
  - 输入字段：`x`、`y`、`items`（逗号/空白分隔文本或显式数组）、`direction`（可空，默认 UP）、
    `spacing`（可空，默认 2 mm，有限且 `0..1000`）、`shape`（可空，默认 CIRCLE）、`size`（可空，TIGHT 或有限 `0 < size <= 1000`）、
    `leaders`（可空，逗号/空白分隔目标，或显式数组，必须恰 `2 * items.length` 个有限数）。
  - 输出规范顺序：`BALLOONSTACK <x> <y> <items...> [DIRECTION UP|DOWN|LEFT|RIGHT] [SPACING <mm>]
    [SHAPE <shape>] [SIZE TIGHT|<mm>] [LEADER <tx> <ty> ...]`；`CIRCLE` 与缺省可选字段不写关键字（沿用 `BALLOON` 默认语义），
    `DIRECTION`/`SHAPE`/`TIGHT` 大小写归一化，数字按 JS canonical number 输出。
  - 校验：items 仅 `/^[0-9]+$/` 且正整数、1..64 个（允许重复）；x/y/spacing 有限十进制/指数数（拒绝 NaN/Infinity/hex/空）；
    direction 四值；shape 14 种 `BALLOON_SHAPES`；size `TIGHT` 或 `(0,1000]`；leader 数量必须 `2*items.length` 且全部有限；
    任一非法返回 `null`，不生成无效命令。r303 前端 `isBalloonStackArgument` 与宿主解析语法逐 token 对应。

## 2. Symbols 面板工具区

- `apps/desktop-ui/src/domains/drawing/SymbolsPanel.tsx` 393→**498** 行：在气球工具区后新增
  `data-symbol-tool="balloon_stack"` 的第七个 `<section className="drawing-symbols__tool"
  hidden={activeTool !== null && activeTool !== 'balloon_stack'}>`，沿用 `display:contents` / `[hidden]` 过滤。
  - 字段：共享顶部 X/Y 起点（现有 `x`/`y` state）；`stackItems` 文本输入（默认 `1 2 3`）；方向下拉
    `UP|DOWN|LEFT|RIGHT`（默认 `UP`，标签新键 `drawing.balloon_stack.direction.up|down|left|right`）；`stackSpacing`
    数字输入（默认 `2`，min 0/max 1000）；形状下拉复用现有 `BALLOON_SHAPE_OPTIONS` 与 `drawing.balloon.shape`（默认 CIRCLE）；
    `stackSize` 文本框复用 `drawing.symbols.balloon_size`（默认空=TIGHT/mm 可选）；`stackLeaders` 文本框
    （`drawing.balloon_stack.leader`，默认空）；提交按钮 `drawing.balloon_stack.add`。
  - 渲染时用 `balloonStackCommand({x,y,items,direction,spacing,shape,size,leaders})` 生成 `stackCommand`；
    无效（`null`）时显示 `drawing.balloon_stack.invalid` 提示并 `disabled={!canInsert || stackCommand === null}`；
    点击 `onClick={() => void run(stackCommand, 'drawing.balloon_stack.invalid')}`，复用唯一 `invoke('cad_command', { command })`
    漏斗、非 ack `refusalText` 与 `role="alert"` 错误显示；无伪造命令/无第二漏斗。旧的六个工具区/字段/构造调用逐字未改。
- `symbols.ts` / `SymbolsPanel.tsx` 均 ≤1000 行，无硬编码中文；新增用户可见文案全部走 `t()`/labelKey 表。

## 3. Ribbon / shell action / 面板动作

- `apps/desktop-ui/src/ribbon/actions.ts` 423→**426** 行：`SHELL_ACTIONS` 新增 `drawingBalloonStack: 'drawingBalloonStack'`。
- `apps/desktop-ui/src/chrome/panel-actions.ts` 183→**187** 行：`PANEL_ACTIONS.drawingBalloonStack` 调用
  `requestDrawingSymbolTool('balloon_stack')` 后 `focusTrayPanel('drawing.symbols')`（同 `drawingBalloon` 模式）；`drawingSymbols`
  仍清除过滤显示全部。
- `apps/desktop-ui/src/domains/mechanical/ribbon.ts` 603→**605** 行：
  - `DRAWING_ANNOTATE`（Drawing 注释面板）在 `mechanical.drawing_balloon` 后插入
    `{ id:'mechanical.drawing_balloon_stack', labelKey:'draw.kind.balloonstack', icon:'circle', action:SHELL_ACTIONS.drawingBalloonStack }`
    （无 `command` / `hintKey` / `pendingKey`）；行数 **18→19**，action 行 **8→9**，command 行保持 **10**。
  - `MARKUP_ANNOTATE` 在 `mechanical.markup.balloon` 后插入
    `{ id:'mechanical.markup.balloon_stack', labelKey:'draw.kind.balloonstack', icon:'circle', action:SHELL_ACTIONS.drawingBalloonStack }`；
    行数 **14→15**，action 行 **8→9**，command 行保持 **6**。
  - 未新增 command 行，旧行顺序/旧行内容不变。

## 4. i18n 与 Help

- `crates/cad-ui-core/i18n/{en,zh-CN}.json` 各 +**10** 键，`drawing.balloon_stack.*` 前缀与现有 `drawing.symbols.*` /
  `drawing.balloon.*` 隔离；键数 **11128→11138**（物理行 11140）。新增键及精确值：
  - `items`：`Item numbers (comma or space separated, 1-64)` / `序号（逗号或空格分隔，1–64 个）`
  - `direction`：`Stack direction` / `堆叠方向`
  - `direction.up|down|left|right`：`Up/Down/Left/Right` / `向上/向下/向左/向右`
  - `spacing`：`Spacing (mm)` / `间距（mm）`
  - `leader`：`Leader targets (X Y pairs, optional)` / `引线目标（X Y 对，可选）`
  - `add`：`Add stacked balloons` / `添加成组序号`
  - `invalid`：`Check 1 to 64 positive integer items, finite paper coordinates, spacing 0 to 1000 and one leader target pair per item (or leave leader targets empty).` / `请检查 1–64 个正整数序号、有限的 paper 坐标、0 到 1000 的间距，以及每项一对引线目标（或留空引线目标）。`
- 复用既有 `draw.kind.balloonstack`（未加 `.hint`）、`drawing.balloon.shape` + 14 个形状键、`drawing.symbols.balloon_size`。
- Help：新 action token `drawingBalloonStack` 首次出现在 Drawing 行（Drawing 先于 Markup 遍历），旧行标 `draw.kind.balloonstack`、
  无 `hintKey`；`mechanical-help.ts` 生成候选 `draw.kind.balloonstack.hint`（目录不存在 → 隐藏）。因此：
  entries **180→181**，explicit **38 不变**，candidates **142→143**，backed **10 不变**，visible 可见 hint 行 **48 不变**，
  hidden **132→133**；`mechanicalHelpEntryFor('action','drawingBalloonStack')` 得到
  `id=mechanical.drawing_balloon_stack`、`category=mechanical.tab.drawing`、`labelKey=draw.kind.balloonstack`、`icon=circle`、
  `hintKey=draw.kind.balloonstack.hint`；Markup 同名 token 被去重不新增行。

## 5. 旧测试同步（逐个旧→新）

1. i18n 总数断言 `11128 → 11138`，共 **18 文件 45 处**（含注释/测试名中的当前总数文案）：`detail-ellipse-panel` 3、
   `detail-scale` 3、`mechanical-balloon-size` 2、`mechanical-balloon-stack` 2、`mechanical-drawing-annotate-buttons` 2、
   `mechanical-drawing-views-buttons` 2、`mechanical-hole-bspt-thread` 2、`mechanical-hole-npt-thread` 2、
   `mechanical-hole-thread-groups` 3、`mechanical-interference-ignore-hidden` 2、`mechanical-note-border-style` 2、
   `mechanical-note-justify` 4、`mechanical-note-padding` 4、`mechanical-section-pattern` 3、`mechanical-symbol-tool` 3、
   `pending-copy` 2、`revision-table-export` 2、`table-list-exports` 2。新 `mechanical-balloon-stack-ui.test.ts` 断言 11138。
2. `mechanical-symbol-tool.test.ts`：Markup 行数 `14→15`、action 行 `8→9`、过滤后符号行 `7→8`、`data-symbol-tool` 段数 `6→7`、
   `<section>` 数 `6→7`；`TOOLS` 增 `['balloon_stack','drawingBalloonStack']`，Markup 期望行在 balloon 后增
   `mechanical.markup.balloon_stack / drawingBalloonStack / draw.kind.balloonstack / circle`；文案“六个→七个”同步。
3. `mechanical-markup-layout-tabs.test.ts`：`MARKUP_ACTIONS` 在 balloon 后增 `mechanical.markup.balloon_stack`；
   Markup 行数 `14→15`、action 行 `8→9`；两处期望列表增该行；action token/面板动作循环增 `drawingBalloonStack`；
   Help 动作期望列表增 `drawingBalloonStack → mechanical.drawing_balloon_stack / mechanical.tab.drawing /
   draw.kind.balloonstack / draw.kind.balloonstack.hint`；“all six tool sections”→“all seven”。
4. `mechanical-drawing-annotate-buttons.test.ts`：`ANNOTATE_ROW_IDS` 在 `mechanical.drawing_balloon` 后增
   `mechanical.drawing_balloon_stack`；行数 `18→19`、action 行 `8→9`；actionRows/期望行列表增该行；action/PANEL_ACTIONS
   循环增 `drawingBalloonStack`；Help 断言增新 action 条目与去重列表；Help entries `180→181`；i18n 增
   `draw.kind.balloonstack` 双语断言。
5. `mechanical-help-center.test.ts`：Help entries `180→181`（2 处）。
6. `mechanical-help-simplified.test.ts`：entries/rows `180→181`（2 处），candidates `142→143`，hidden `132→133`；
   explicit 38 / backed 10 / visible 48 / visible 列表不变。
7. `mechanical-help-center-fallback.test.ts`：candidates `142→143`，hidden `132→133`，entries `180→181`；可见列表/backed 列表不变。
8. `mechanical-simplified-commandmanager.test.ts`：Help entries `180→181`。
9. 旧 `SymbolsPanel` 六工具/旧 ribbon 行/旧命令构造/旧 Help 可见列表断言未放宽；仅上述计数与新增行期望同步。

## 6. 新测试矩阵（`apps/desktop-ui/test/mechanical-balloon-stack-ui.test.ts`，408 行，10 项，全部 NOT RUN）

1. `DRAWING_SYMBOL_TOOLS` 顺序与 labelKey；方向表四值、item 上限 64。
2. store：初始 `null`、请求/清除/订阅通知、revision 递增、reset。
3. `balloonStackCommand` 默认最小命令、逗号/空白/数组 items、重复 item、r303 `ARGUMENT_COMMANDS.BALLOONSTACK` 解析与
   mechanical 域准入/跨域拒绝。
4. 全关键字 canonical 顺序（DIRECTION→SPACING→SHAPE→SIZE→LEADER）、大小写归一、14 形状（CIRCLE 省略）、
   空可选字段省略、leader 逐项对数、spacing 0/1000、size 数字。
5. 非法矩阵：空/0/负/小数/非数 items，64 接受/65 拒绝，坐标 NaN/Infinity/空/hex，direction/shape/spacing/size 非法，
   leader 数量/非有限拒绝。
6. SymbolsPanel 源断言：新 section/hidden 过滤、全部新键、方向选项键、复用 shape/size 键与选项、state 默认值、
   `balloonStackCommand({` 调用、无效禁用、`run(stackCommand, 'drawing.balloon_stack.invalid')`、唯一 `cad_command` 漏斗、
   7 sections、无中文、≤1000 行、旧六构造器保留。
7. Drawing/Markup 行数与插入位置（19/9/10、15/9/6）、新 action 行字段、SHELL_ACTIONS/PANEL_ACTIONS 聚焦与 `balloon_stack` 过滤/
   清除；Help 首次 Drawing 条目、去重、无 `.hint` 键。
8. i18n：11138 键、双目录 key 集相同、10 键精确双语值、`draw.kind.balloonstack` 双语值。
9. 旧六个符号构造器 legacy 输出逐字回归。
10. 三个源文件 ≤1000 行、无硬编码中文、store 无 React/DOM/window。

## 7. 主控验证命令（本 lane 全部 NOT RUN）

```bash
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
# 可选定向：
node --test apps/desktop-ui/test/mechanical-balloon-stack-ui.test.ts
node --test apps/desktop-ui/test/mechanical-balloon-stack.test.ts
```

## 8. 风险点

- 全部 TS 测试、tsc、构建、门禁与截图 NOT RUN；新测试的模拟/源断言计数按源码推导，需主控实测确认。
- Help 计数按 `mechanical-help.ts` 推导：新 action 无 `hintKey`，候选 `draw.kind.balloonstack.hint` 不存在，故 entries +1、
  candidates/hidden 各 +1，explicit/backed/visible 不变；若主控后续补 `draw.kind.balloonstack.hint`，需同步 Help 的 backed/visible 与
  fallback 列表。
- i18n 新增 10 键使总数变为 11138；若主控对连环 lane 的 i18n 计数有不同合并顺序，按实际键数再同步 18 个测试文件。
- 面板沿用共享 X/Y 起点（与其它六工具一致）而非在成组区重复一组坐标；需求说的“起点 X/Y”由面板顶部共享字段提供。
- 形状 CIRCLE 与空可选字段按 `BALLOON` 既有语义省略关键字；若主控要求显式写出 `SHAPE CIRCLE` 或 `SPACING 2`，需调整
  `balloonStackCommand` 与新测试（当前与 r303 解析/默认值等价）。
- 未改 `docs/compatibility.md` / `docs/mechanical-command-target.md`（按分工由主控写）；未改后端/命令 ID/schema/minor/插件。

## 主控验证（2026-12-29）

- 主控验证：`npm test` 6868 passed / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11138、file-size 7616、architecture 42、file-naming、command-docs 0 mismatches）通过；无 Rust 改动，未跑 cargo。
