# 机械设计域能力复刻第 275 轮 lane 记录（`noteborderstyle`，2026-12-28）

分支 `solidworks/r275-noteborderstyle`（基于 main `5715d230c`）。
本文件是子智能体 lane 记录；**本轮 lane 未运行任何 cargo test / cargo build / cargo check /
clippy / npm test / npm run build / tsc / 截图 / 门禁命令，所有验证均为 NOT RUN**，
由主控在工作树运行后回填结果。

## 1. 目标与实现

`DRAWNOTE` 的 `BORDER` 新增可选边框样式：
`DRAWNOTE [BORDER [BOX|CIRCLE|TRIANGLE|HEXAGON|DIAMOND|PENTAGON]] x y ...`。
缺省、旧 `BORDER` 与 `BORDER BOX` 的旧 4 条矩形 LINE 几何、对象顺序、诊断逐字不变。
无新命令 ID / schema / `.ymodel` minor / 插件 / 依赖。`docs/compatibility.md` 与
`docs/mechanical-command-target.md` 由主控写。

### 1.1 语法与解析（`drawnote_argument.rs`）

- 仅当首词为 `BORDER`（大小写不敏感）且其后首个 token 是 6 个样式名之一时，消耗为
  `border_shape`；`BORDER 35 200 NOTE`、`border 35.5 -200 NOTE` 仍走旧坐标解析，
  `border_shape = None`。
- `BORDER BOX` 解析为 `Some(BorderShape::Box)`，几何/诊断与 `None` 相同。
- `BORDER FOO 35 200 NOTE`、`BORDER x 200 NOTE` 保持旧坐标错误 `drawing.note_position`
  （未新增 `drawing.note_border` 错误码）；`BORDER`/`BORDER 35`/`BORDER BOX`/`BORDER BOX 35`
  仍 `drawing.note_argument`；`BORDER CIRCLE 35 200` 仍 `drawing.note_empty`。
- `BORDER` 出现在坐标之后（`35 200 BORDER`）仍是文本；文本/关键字顺序、`TEXT` 标记与
  旧错误文案逐字不变。解析失败为零写入。
- `DrawNoteInput` 新增 `border_shape: Option<BorderShape>`；`BorderShape` 定义于
  `cad-app::app_drawing_note` 并由 `cad-app` 根导出。

### 1.2 Host 几何与诊断（`app_drawing_note.rs`）

基于同一未旋转边框矩形 `[left,right]×[bottom,top]`（`width=right-left`、
`height=top-bottom`、`cx=(left+right)/2`、`cy=(bottom+top)/2`），所有边框实体
layer 0 / `SpaceId::Paper(layout)` / draw_order 795 / 同事务；TEXT 仍先写（800），
leader LINE/两段 V 箭头仍按 790/791/792 位于 TEXT 与边框之间。

- `BOX`（`None` 或 `Some(Box)`）：旧 4 LINE 顶点顺序
  `(left,bottom)→(right,bottom)→(right,top)→(left,top)→闭合`；诊断逐字
  `with a rectangular border (4 paper lines)`。
- `CIRCLE`：1 个 `SemanticGeometry::Ellipse`（`AcDbEllipse`），
  center `((left+right)/2,(bottom+top)/2,0)`，normal `(0,0,1)`，start 0、sweep TAU；
  长半轴取实际较长边（width≥height 时 `(width/2,0)`、ratio=height/width，否则
  `(0,height/2)`、ratio=width/height），使 `ratio∈(0,1]` 且包围盒=边框矩形；
  诊断 `with a circular border (1 paper ellipse)`。
- `TRIANGLE`：3 LINE，顶点 `(left,bottom)→(right,bottom)→(cx,top)→闭合`。
- `DIAMOND`：4 LINE，`(cx,top)→(right,cy)→(cx,bottom)→(left,cy)→闭合`。
- `HEXAGON`：6 LINE，
  `(left+0.25w,bottom)→(left+0.75w,bottom)→(right,cy)→(left+0.75w,top)→(left+0.25w,top)→(left,cy)→闭合`。
- `PENTAGON`：5 LINE，
  `(cx,top)→(right,top-0.25h)→(left+0.8w,bottom)→(left+0.2w,bottom)→(left,top-0.25h)→闭合`。
- 所有顶点/椭圆中心/长半轴在 `ANGLE != 0` 时绕 `(x,y)` 旋转（与旧 BOX 公式一致），
  `ANGLE 0` 精确上述坐标；ratio 不变、normal 仍 +Z。LEADER/箭头不旋转、几何不变。
- `JUSTIFY`/`PADDING`/`HEIGHT` 的宽度估算与边框矩形公式不变，样式仅改变轮廓连接方式。
- 新形状诊断分别为 `with a triangular border (3 paper lines)`、
  `with a diamond border (4 paper lines)`、`with a hexagonal border (6 paper lines)`、
  `with a pentagonal border (5 paper lines)`。
- `border=false` 时 `border_shape` 校验后无效果（不写边框、仍只有 TEXT）。payload 错误
  文案的字段列表加入 `border_shape`。

### 1.3 前端（`apps/desktop-ui`）

- `note.ts`：`drawNoteCommand` 新增第 11 可选参数 `borderShape = ''`。空/空白或
  `box`（大小写不敏感）在 `border=true` 时输出旧 `DRAWNOTE BORDER` 逐字不变；其余 5 样式
  输出 canonical `DRAWNOTE BORDER <UPPER>`；非法样式或 `border=false` 却给样式返回 `null`
  （不派发）。
- `NotePanel.tsx`：新增“边框样式”下拉（默认 + Box/Circle/Triangle/Hexagon/Diamond/Pentagon），
  选中非默认样式自动勾选边框，取消边框会清空样式；helper 仍 11 参调用。
- `argument-bom-grammar.ts`：`isDrawNoteArgument` 在 `BORDER` 后接受 6 个样式 token（大小写
  不敏感）并继续解析坐标/`LEADER`/关键字/`TEXT`；未知 token 与旧拒绝一致。
- i18n：仅新增 1 键 `drawing.note_panel.border_style`（zh `边框样式` / en `Border style`），
  总数 11121 → **11122**；六个样式选项复用既有 `drawing.balloon.shape.box|circle|triangle|
  hexagon|diamond|pentagon`，默认项复用 `drawing.note_panel.justify_default`。

### 1.4 文件与行数（编辑前 → 后）

| 文件 | 行数 | 说明 |
|---|---|---|
| `crates/cad-ui-core/src/session/drawing_arguments/drawnote_argument.rs` | 266 → **297** | 形状解析、`border_shape` 字段/文档 |
| `crates/cad-app/src/app_drawing_note.rs` | 403 → **602** | `BorderShape`、几何、诊断、payload 文案 |
| `crates/cad-app/src/lib.rs` | +1 行修改 | 导出 `BorderShape` |
| `crates/cad-ui-core/src/session/tests/tests_commands/drawnote_border_style_arguments.rs`（新） | **197** | 6 样式/默认/旧路径/未知 token/组合测试 |
| `crates/cad-ui-core/src/session/tests/tests_commands.rs` | 131 → **132** | 注册模块 |
| `crates/cad-app/src/tests/drawing/drawnote_border_style.rs`（新） | **669** | Host 6 样式几何/旋转/诊断/撤销测试 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 748 → **749** | 注册模块 |
| `crates/cad-app/src/tests/drawing/note.rs` | 817 → **823** | 4 处 `border_shape: None` + payload 文案断言更新 |
| `crates/cad-app/src/tests/drawing/drawnote_angle.rs` / `drawnote_justify.rs` / `drawnote_padding.rs` | 各 +1 | 构造补 `border_shape: None` |
| `crates/cad-app/tests/drawing_note.rs` / `drawing_multisheet.rs` | +3 / +1 | 构造补 `border_shape: None`（无断言改动） |
| `crates/cad-ui-core/src/session/tests/tests_commands/note_arguments.rs` | 842 → **860** | 18 处 `border_shape: None`（无断言改动） |
| `crates/cad-ui-core/src/session/tests/tests_commands/drawnote_justify_arguments.rs` | +3 | 3 处 `border_shape: None` |
| `crates/cad-ui-core/src/session/tests/tests_commands/drawnote_padding_arguments.rs` | +3 | 3 处 `border_shape: None` |
| `apps/desktop-ui/src/domains/drawing/note.ts` | 79 → **92** | 第 11 参数 + 校验 |
| `apps/desktop-ui/src/domains/drawing/NotePanel.tsx` | 110 → **134** | 样式下拉、边框联动 |
| `apps/desktop-ui/src/commands/argument-bom-grammar.ts` | 640 → **649** | `BORDER [SHAPE]` 语法 |
| `apps/desktop-ui/test/drawing-note.test.ts` | 503 → **570** | helper 形状测试、面板断言更新、键断言 |
| `apps/desktop-ui/test/argument-bom.test.ts` | 541 → **550** | DRAWNOTE CASE 接受/拒绝 + canonical 列表 |
| `apps/desktop-ui/test/mechanical-note-border-style.test.ts`（新） | **168** | helper/predicate/面板/目录/行数无中文 |
| `apps/desktop-ui/test/*.test.ts`（10 个既有总计测试） | 11121 → **11122** | 键数总计同步（含测试名/注释中的数字） |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | 11121 → **11122** 键 | 新增 `drawing.note_panel.border_style` |
| `AGENTS.md` | DRAWNOTE 句 | 语法/几何/诊断/面板/helper/i18n |
| `docs/validation-mechanical-ui-r275-noteborderstyle.md`（新） | — | 本文件（NOT RUN） |

所有文件 ≤1000 行。

### 1.5 旧测试同步（逐个 旧 → 新）

- `note_arguments.rs`：18 个 `DrawNoteInput` 期望字面量补 `border_shape: None`（断言值不变）。
- `drawnote_padding_arguments.rs`：3 个期望字面量补 `border_shape: None`。
- `drawnote_justify_arguments.rs`：3 个期望字面量补 `border_shape: None`。
- `crates/cad-app/src/tests/drawing/note.rs`：4 个构造补 `border_shape: None`；
  payload mismatch 断言字段列表
  `DrawNote { x, y, leader, text, border, height, angle, justify, padding }`
  → `DrawNote { x, y, leader, text, border, border_shape, height, angle, justify, padding }`。
- `drawnote_angle.rs` / `drawnote_justify.rs` / `drawnote_padding.rs`：各 1 个构造补字段。
- `crates/cad-app/tests/drawing_note.rs`：3 个构造补字段；`drawing_multisheet.rs`：1 个。
- `apps/desktop-ui/test/drawing-note.test.ts`：面板 helper 调用断言 10 参 → 11 参；
  `setBorder(event.currentTarget.checked)` 断言改为 `const next = ...; if (!next) setBorderShape('');`；
  `<option>` 计数 4 → 11（4 justify + 7 样式）；键列表新增 `drawing.note_panel.border_style`，
  并补 balloon shape 键存在/复制断言；新增 helper 形状测试。
- `apps/desktop-ui/test/argument-bom.test.ts`：DRAWNOTE CASE accepted 新增 6 条（含 `BORDER
  BOX/circle/Triangle/HEXAGON/DIAMOND/PENTAGON`），refused 新增 8 条（缺坐标/缺文本/未知样式/
  无 BORDER 的首词样式等）；ADMITTED canonical 新增 2 条。
- 10 个既有 i18n 总计测试：11121 → 11122。
- 旧 `BORDER` 几何/诊断断言未放宽（`note.rs`/`drawnote_padding.rs` 中 `rectangular border
  (4 paper lines)` 及 800/790/791/792/795 顺序保持）。

### 1.6 新测试矩阵

- 解析：`drawnote_border_style_arguments.rs` 覆盖 6 样式大小写、默认 None、`BORDER BOX`、
  `BORDER 10 20` 旧路径、未知 token 旧 `note_position`、缺坐标/缺文本、与 LEADER/
  HEIGHT/ANGLE/JUSTIFY/PADDING/TEXT 组合。
- Host：`drawnote_border_style.rs` 覆盖 BOX/None 逐字等价（几何/诊断）、CIRCLE 单 ELLIPSE
  的 center/normal/major_axis/ratio/start/sweep/包围盒（宽>高与高>宽两例）、TRIANGLE/DIAMOND/
  HEXAGON/PENTAGON 顶点与闭合顺序、layer 0/Paper/795、justify+padding+height 组合、
  ANGLE 90 旋转（多边形顶点与椭圆 center/axis）、LEADER/箭头顺序与几何不变、六边形
  LEADER 场景一事务撤销、`border=false` 时 shape 无效果。
- 前端：`drawing-note.test.ts` helper 输出/校验；`argument-bom.test.ts` 接受/拒绝；
  `mechanical-note-border-style.test.ts` helper/predicate/面板源码/键复用与 11122/行数无中文。

## 2. 主控验证命令（本 lane 全部 NOT RUN）

```bash
cargo test -p cad-app --lib drawnote
cargo test -p cad-ui-core --lib note
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
python3 scripts/check-architecture.py
python3 scripts/check-command-docs.py
```

## 3. 风险点

- 本 lane 未运行编译器/测试：`BorderShape` 导出、新测试文件与前端断言均需主控实测；
  Rust 结构体字段顺序、格式化（fmt）可能需微调。
- 未知样式 token 选择保留旧 `drawing.note_position` 而非新增 `drawing.note_border`，
  与任务允许的两种方案之一一致；前端以 `isDrawNoteArgument` 本地拒绝。
- `BORDER BOX` 在前端 helper 中规范化为旧 `DRAWNOTE BORDER` 输出，因此 `BORDER BOX` 只
  经命令行源码/解析测试覆盖；宿主诊断仍逐字旧文案。
- 样式与边框的联动在面板是“选样式自动勾选边框、取消边框清空样式”；若后续需要保留已选
  样式但关闭边框，需调整测试与 helper 规则（当前 helper 对无边框的样式返回 null）。
- `docs/compatibility.md` / `docs/mechanical-command-target.md` 未改（由主控负责）。

## 主控验证修正（2026-12-29）

- 主控修复：`interference_argument.rs` `interferencecheck_argument` 改 `pub(crate)`（被 `point_style/argument_command.rs` 调用）；`app_drawing_note.rs` CIRCLE 边框椭圆改用边框矩形 `box_width=right-left`/`box_height=top-bottom` 计算长半轴与 ratio（原误用不含 padding 的文字 width）；`interference_ignore_hidden.rs` 两体过滤诊断期望改为 2 bounds + 1 volume；前端旧断言同步（Note 面板调用 11 参含 `borderShape`、`setBorderShape(next)`；interference 键数 11121→11122）；`snap_grid` argument selector 期望列表补 `INTERFERENCECHECK`；`cargo fmt --all`。
- 主控验证：`cad-app --lib interference` 28 passed、`cad-ui-core --lib interference` 3、`cad-app --lib drawnote` 44、`cad-ui-core --lib note` 28、`cad-app --lib` 5579 / 3 ignored、`cad-ui-core --lib` 1653 / 1 ignored、10-crate clippy、fmt、`npm test` 6825 / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11122、file-size 7554、architecture 42）通过。
