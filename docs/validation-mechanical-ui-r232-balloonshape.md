# 机械设计域 UI / 能力复刻第 232 轮（lane `balloonshape`）验证记录（NOT RUN）

本 lane 只编辑文件，**未运行** cargo test/build/check、npm test/build/tsc、任何截图或门禁；全部验证由主控执行。

## 1. 范围

`BALLOON <item> <x> <y> [LEADER <tx> <ty>] [SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON]`
新增静态纸张轮廓形状（可选，默认 `CIRCLE`）。`SHAPE CIRCLE` 显式给出与省略完全等价。
无新命令 ID / schema / `.ymodel` minor / 插件 / 依赖 / 诊断码。

### Rust 文件

- `crates/cad-app/src/command_payload/symbols.rs`：新增公开枚举
  `BalloonShape { Circle, Square, Triangle, Hexagon }`（`Debug/Clone/Copy/PartialEq/Eq/Default`，
  默认 `Circle`；`as_token()` 返回小写诊断词 `circle/square/triangle/hexagon`，
  `from_token(&str)` 大小写不敏感解析四个词）；`BalloonInput` 新增 `pub shape: BalloonShape`。
- `crates/cad-app/src/command_payload.rs` / `crates/cad-app/src/lib.rs`：重导出
  `cad_app::BalloonShape`；`lib.rs` 注册新模块 `app_drawing_symbols_balloon`。
- `crates/cad-ui-core/src/session/drawing_arguments/symbols_argument.rs`：`BALLOON` 语法解析
  可选 `LEADER <tx> <ty>` 与可选 `SHAPE <word>`，任意顺序、各至多一次；缺省 `shape` 为
  `BalloonShape::Circle`；未知/重复/无值/多余 token 沿用 `drawing.balloon_argument` 拒绝。
  错误文案更新为
  `drawing.balloon_argument: BALLOON takes <item> <x> <y> [LEADER <tx> <ty>] [SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON]; got {text}`
  （旧子串 `<item> <x> <y> [LEADER <tx> <ty>]` 仍保留）。
- 新 `crates/cad-app/src/app_drawing_symbols_balloon.rs`（202 行）：轮廓顶点、多边形 LINE
  构建、精确 leader rim 交点、诊断消息构造；`app_drawing_symbols.rs` 的 `draw_balloon`
  只做调用与形状分派（该文件 964 → **960 行**）。

### 形状几何（纸张 mm，中心 `(x, y)`，外接圆半径 `R = 5`）

- 方形的顶点在 45° + k·90°（轴对齐）：
  `(x−R/√2, y−R/√2)`、`(x+R/√2, y−R/√2)`、`(x+R/√2, y+R/√2)`、`(x−R/√2, y+R/√2)`；
  闭合顺序为左下→右下→右上→左上→左下。
- 三角形的顶点在 90°、210°、330°（尖顶向上）：
  `(x, y+R)`、`(x−R√3/2, y−R/2)`、`(x+R√3/2, y−R/2)`；
  闭合顺序为顶点→左下→右下→顶点。
- 六边形的顶点在 k·60°（平顶）：
  `(x+R, y)`、`(x+R/2, y+R√3/2)`、`(x−R/2, y+R√3/2)`、`(x−R, y)`、
  `(x−R/2, y−R√3/2)`、`(x+R/2, y−R√3/2)`；闭合顺序按此逆时针。
- 轮廓 LINE：`type_key = "AcDbLine"`、`layer = LayerId(0)`、`space = SpaceId::Paper(layout)`、
  `draw_order = 810`（与既有 circle/text 同 `SYMBOL_ORDER`），每条边一条 `SemanticGeometry::Line`，
  首尾闭合；轮廓实体先分配 id，随后是居中的 item `TEXT`（高度 3.0、`draw_order = 810`、内容为
  item 十进制，不变）。
- Circle 默认路径保持原样：先 `AcDbCircle`（半径 5、draw_order 810）再 `TEXT`；无 leader 合计
  2 个对象，有 leader 合计 5 个（circle/text/leader LINE/两条 V 箭头）。

### leader rim 公式

- Circle：保持 `(x + R·ux, y + R·uy)`（既有公式逐字保持）。
- 正 n 边形：`theta = atan2(uy, ux)`；顶点角偏移 `alpha`（方形 `π/4`、三角形 `π/2`、六边形 `0`）；
  边外法向角 `phi_k = alpha + (2k+1)·π/n`（步长 `2π/n`），取使 `|wrap(theta − phi_k)| ≤ π/n`
  的最近边法向（等价 `k = round((theta − alpha − π/n) / (2π/n))`）；
  射线到边界的精确距离 `r = R·cos(π/n) / cos(theta − phi_k)`；rim
  `= (x + r·ux, y + r·uy)`。`ux, uy = (target − centre) / |target − centre|`。
- leader 校验与既有完全一致：目标有限、与中心距离 `> 1e-9`、rim 到目标距离 `> 1e-9`；
  拒绝码仍为 `drawing.symbol_position`，消息仍含 `finite` / `centre` / `rim`。
- leader LINE `draw_order = 811`，V 箭头两段 `812/813`，沿用 `push_leader` 不变。

### 实体数量/顺序/draw_order 与诊断

| 形状 | 无 leader 对象（顺序） | 有 leader 对象（顺序） |
|---|---|---|
| CIRCLE | 2：circle(810), text(810) | 5：circle(810), text(810), leader(811), arrow(812), arrow(813) |
| SQUARE | 5：4×LINE(810), text(810) | 8：4×LINE(810), text(810), leader(811), arrow(812), arrow(813) |
| TRIANGLE | 4：3×LINE(810), text(810) | 7：3×LINE(810), text(810), leader(811), arrow(812), arrow(813) |
| HEXAGON | 7：6×LINE(810), text(810) | 10：6×LINE(810), text(810), leader(811), arrow(812), arrow(813) |

- 诊断仍是一条 `drawing.balloon_created`。Circle 的消息模板**逐字未变**。
- 多边形消息模板（`{shape}` 为小写 token `square`/`triangle`/`hexagon`）：
  - 有 leader：`BALLOON: wrote item {item} as a 5 mm paper {shape} outline at ({x} , {y}) with a leader line and V arrow to ({tx} , {ty}); associative BOM links and a symbol library are NOT IMPLEMENTED`
  - 无 leader：`BALLOON: wrote item {item} as a 5 mm paper {shape} outline at ({x} , {y}); leaders, associative BOM links and a symbol library are NOT IMPLEMENTED`
- 一步事务/一步撤销：不新增事务，所有轮廓/文字/leader 仍经一次 `commit_symbol_entities`，
  undo 移除全部对象。

### 前端

- `apps/desktop-ui/src/commands/argument-extras-grammar.ts`：`isBalloonArgument` 镜像 Rust
  语法（三个必需 token；可选 `LEADER` 后两个有限小数；可选 `SHAPE` 后一个
  `CIRCLE|SQUARE|TRIANGLE|HEXAGON`，大小写不敏感；两尾任意顺序、各一次；未知/重复/多余拒绝）。
- `apps/desktop-ui/src/domains/drawing/symbols.ts`：新增
  `export const BALLOON_SHAPES = ['CIRCLE', 'SQUARE', 'TRIANGLE', 'HEXAGON'] as const` 与
  `export type BalloonShape`；`balloonCommand(item, x, y, leaderX = '', leaderY = '', shape = 'CIRCLE')`
  校验形状；`CIRCLE`（含显式给出）输出保持既有不带 `SHAPE` 的命令文本；非圆在
  `[LEADER ...]` 之后追加 ` SHAPE <TOKEN>`（canonical 末尾）；非法形状返回 `null`。
- `apps/desktop-ui/src/domains/drawing/SymbolsPanel.tsx`：新增形状 `<select>`
  （`drawing.balloon.shape` 标签），选项来自 `BALLOON_SHAPE_OPTIONS`（CIRCLE 默认），state
  `balloonShape` 默认 `'CIRCLE'`，派发
  `balloonCommand(item, x, y, balloonLeaderX, balloonLeaderY, balloonShape)`。
- i18n 两目录各 +5 键（11085 → **11090**）：
  `drawing.balloon.shape`（形状/Shape）、`drawing.balloon.shape.circle`（圆形/Circle）、
  `drawing.balloon.shape.square`（方形/Square）、`drawing.balloon.shape.triangle`（三角形/Triangle）、
  `drawing.balloon.shape.hexagon`（六边形/Hexagon）。`draw.kind` 计数与 flags 不变。
- `AGENTS.md` 补 `BALLOON ... [SHAPE ...]` 句。`docs/compatibility.md` /
  `docs/mechanical-command-target.md` 由主控写。

### 旧测试同步（旧 → 新）

| 文件 | 旧 | 新 |
|---|---|---|
| `crates/cad-ui-core/src/session/tests/tests_commands/drawing_symbol_arguments.rs` | 语法拒绝断言 contains `BALLOON takes <item> <x> <y> [LEADER <tx> <ty>]` | 同一断言扩为 contains `BALLOON takes <item> <x> <y> [LEADER <tx> <ty>] [SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON]`（未放宽）；新增独立测试函数，旧函数用例未删 |
| `crates/cad-app/src/tests/drawing/symbols.rs` | `BalloonInput { item, x, y, leader: None }` | 补 `shape: crate::BalloonShape::Circle`（断言未动） |
| `crates/cad-app/src/tests/drawing/balloon_leader.rs` | `BalloonInput { item, x, y, leader }` | 补 `shape: crate::BalloonShape::Circle`（Circle 几何/消息/对象断言逐字未动） |
| `apps/desktop-ui/test/drawing-symbols-panel.test.ts` | 源扫描正则 `balloonCommand\(item, x, y, balloonLeaderX, balloonLeaderY\)` | 改为 `balloonCommand\(item, x, y, balloonLeaderX, balloonLeaderY, balloonShape\)`；面板 key 列表补 5 个新键；新增形状 helper/select/i18n 测试；旧断言未放宽 |
| `apps/desktop-ui/test/drawing-domain.test.ts` | `BALLOON` 语法矩阵 | 追加 `SHAPE` 接受/拒绝用例，旧用例不变 |
| `apps/desktop-ui/test/pending-copy.test.ts` | `TOTAL_KEYS = 11085` 与测试名 `11085-key` | `11090` / `11090-key` |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts` | 测试名与 `Object.keys.length === 11085` | `11090` |
| `apps/desktop-ui/test/detail-scale.test.ts` | 测试名与 `Object.keys.length === 11085` | `11090` |
| `apps/desktop-ui/test/revision-table-export.test.ts` | `Object.keys.length === 11085` | `11090` |
| `apps/desktop-ui/test/table-list-exports.test.ts` | `Object.keys.length === 11085` | `11090` |

### 新测试矩阵

- `crates/cad-ui-core` `drawing_symbol_arguments.rs` 新测试
  `balloon_argument_accepts_one_optional_shape_tail_in_any_order`：接受 `SHAPE CIRCLE/SQUARE/TRIANGLE/HEXAGON`
  （大小写混合）、`LEADER`+`SHAPE` 两顺序、省略形状；拒绝 `SHAPE` 无值、重复 `SHAPE`、重复 `LEADER`、
  未知形状 `PENTAGON`、多余 token、`SHAPE` 后直接 `LEADER`。全部到空 session 的 sheet gate
  （`drawing.no_sheet`）或语法码，不进入 host。
- `crates/cad-app/src/tests/drawing/balloon_shape.rs`（444 行）7 项：
  `square_balloon_writes_four_closed_edges_and_centered_text`（4 条 LINE 精确端点顺序 + 文本 +
  逐字诊断 + 1 事务 revision + undo）；`triangle_balloon_writes_an_apex_up_outline`（3 条 LINE）；
  `hexagon_balloon_writes_a_flat_topped_six_edge_outline`（6 条 LINE）；
  `polygon_leaders_start_at_the_exact_outline_rim`（方形斜向/对角、三角形顶点/右边、
  六边形顶点/平顶边的 rim 精确交点；对象数 8/7/10；leader 811、箭头 812/813；消息含
  `mm paper <shape> outline` 与 leader 句；逐个 undo）；
  `polygon_leader_targets_on_the_centre_or_rim_are_refused_without_writing`（中心/边上目标拒绝且零写入）；
  `polygon_balloons_keep_the_existing_sheet_item_and_layer_gates`（item 0、NaN/Inf、model space、
  无 layer 0 的既有拒绝顺序）；`circle_shape_keeps_the_default_circle_geometry_and_message`
  （显式 `BalloonShape::Circle` 与默认相同；`as_token`/`from_token`/`Default`）。
- `crates/cad-app/src/tests/drawing/mod.rs` 注册 `mod balloon_shape;`。
- 前端 `drawing-symbols-panel.test.ts` 新测试：形状 helper（默认无 SHAPE、显式 CIRCLE 无 SHAPE、
  非圆追加 SHAPE、leader+shape 顺序、大小写归一、非法形状 null）；形状 i18n 精确中文/英文 +
  5 键集合。`drawing-domain.test.ts` 追加语法矩阵。
- `crates/cad-ui-core`/`cad-app` 既有 Circle 测试（对象数/id 顺序/诊断消息/rim/实体顺序）全部不改语义。

## 2. 主控验证命令（待运行，全部 NOT RUN）

```bash
cargo test -p cad-ui-core --lib balloon --locked
cargo test -p cad-app --lib balloon --locked
cargo test -p cad-app --lib symbol --locked
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-architecture.py
python3 scripts/check-tauri-capabilities.py
python3 scripts/check-fixture-manifest.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py && python3 scripts/test-check-file-naming.py
python3 scripts/check-command-docs.py && python3 scripts/test-check-command-docs.py
python3 scripts/check-i18n.py
```

## 3. 行数

- `crates/cad-app/src/app_drawing_symbols.rs`：964 → 960（≤1000）
- 新 `crates/cad-app/src/app_drawing_symbols_balloon.rs`：202
- 新 `crates/cad-app/src/tests/drawing/balloon_shape.rs`：444
- `crates/cad-ui-core/src/session/drawing_arguments/symbols_argument.rs`：301
- `crates/cad-ui-core/src/session/tests/tests_commands/drawing_symbol_arguments.rs`：375
- `apps/desktop-ui/src/domains/drawing/SymbolsPanel.tsx`：308 → 328
- `apps/desktop-ui/src/domains/drawing/symbols.ts`：238 → 253
- `apps/desktop-ui/src/commands/argument-extras-grammar.ts`：473 → 493
- `apps/desktop-ui/test/drawing-symbols-panel.test.ts`：682 → 722

## 4. 证据边界 / 风险点

- 本 lane 所有测试/构建/门禁均 **NOT RUN**；以上“期望值”是按几何解析、源码读取和既有测试推得，
  不是已运行结果。主控运行上述命令后以实际结果为准。
- 几何断言容差为 `1e-9`；多边形顶点方向处两条相邻边的法向并列，`round` 任取其一结果在
  浮点误差内一致；方形对角、三角形尖顶、六边形顶点/平顶方向均已被测试钉住。
- 多边形轮廓 LINE 与文字同用 `draw_order = 810`（未占用 809），以保持既有符号带过滤/测试；
  轮廓实体在对象列表中先于文字，leader 仍在 811..=813。
- `app_drawing_symbols.rs` 仍有约 40 行余量；`cargo fmt` 尚未运行，主控需执行
  `cargo fmt --all` 后再确认行数与格式。
- 无新命令 ID / schema / minor / 诊断码 / 插件 / 依赖；i18n 键数 11085 → 11090。
