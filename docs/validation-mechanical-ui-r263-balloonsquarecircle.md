# 机械设计域能力复刻第 263 轮 lane 记录（`balloonsquarecircle`，2026-12-28）

分支 `solidworks/r263-balloonsquarecircle`（基于 main `cb8c6b213`，含前 262 轮全部工作）。
本文件是子智能体 lane 的实现与测试设计记录；**本轮 lane 未运行任何 cargo / npm / tsc /
门禁 / 截图命令，所有验证均为 NOT RUN**，由主控在工作树运行后回填结果。

## 1. 目标与几何（读源码确认）

`BALLOON` 的 `SHAPE` 选项新增官方第 14 种形状 `SQUARE_CIRCLE_INSPECTION`（SolidWorks
`swBS_SquareCircleInspection`，显示名 `Square Circle Inspection`）。

- `BalloonShape::SquareCircleInspection`（token `square_circle_inspection`）；
  `from_token` 大小写不敏感接受 `SQUARE_CIRCLE_INSPECTION`、`square_circle_inspection`、
  `SqUaRe_CiRcLe_InSpEcTiOn`；`SQUARE_CIRCLE_INSPECTIONS`、
  `SQUARECIRCLEINSPECTION`、`SQUARE_CIRCLE_INSPECT` 为 `None`；`Default` 仍 `Circle`。
- 几何：与现有 `Square` 同几何的轴对齐方形轮廓（4 条 `AcDbLine`，`half = R/√2`，R=5，
  顶点 `(x−half,y−half)→(x+half,y−half)→(x+half,y+half)→(x−half,y+half)` 闭合）+ 内切圆
  （圆心 `(x, y)`、半径 `half = R/√2` 的 `AcDbCircle`）+ 居中 item `TEXT`（item 7 → `"7"`，
  height 3.0、Center/Middle、position `(x, y)`）。
- 对象顺序钉为 **4 条轮廓 LINE → 圆 → TEXT**（entity id 分配顺序相同）；无 leader 共
  **6** 个对象，有 leader 时再加 LINE 811 / 两段 V 箭头 812/813 共 **9** 个对象；全部
  layer 0 / Paper / `draw_order` 810。
- leader rim：内切圆半径 `half = R/√2`，视线从圆心沿单位方向 `(ux, uy)` 命中圆
  `(x + half·ux, y + half·uy)`（右/上/左/下为圆与方形的切点；45° 方向为 `(x+R/2, y+R/2)`）。
- 诊断仍 1 条 `drawing.balloon_created`，走通用模板：
  - 无 leader：`BALLOON: wrote item {item} as a 5 mm paper square_circle_inspection outline at ({x} , {y}); leaders, associative BOM links and a symbol library are NOT IMPLEMENTED`
  - 有 leader：`BALLOON: wrote item {item} as a 5 mm paper square_circle_inspection outline at ({x} , {y}) with a leader line and V arrow to ({tx} , {ty}); associative BOM links and a symbol library are NOT IMPLEMENTED`
- 其它 13 种形状（含 `SHAPE CIRCLE` 默认）的几何、对象顺序/数量、诊断消息逐字保持；无新命令
  ID / 参数 / payload 字段 / schema / `.ymodel` minor / 持久化 / 诊断码 / 插件 / 依赖
  （`BalloonShape` 无 serde 派生）。

## 2. 实现位置

- `crates/cad-app/src/command_payload/symbols.rs`（202→**211**）：枚举末尾加
  `SquareCircleInspection` 与文档；`as_token` 返回 `"square_circle_inspection"`；
  `from_token` 新增大小写不敏感分支；`BalloonInput` 语法文档列表追加第 14 项。
- `crates/cad-app/src/app_drawing_symbols_balloon.rs`（485→**500**）：
  - `outline_vertices` 将 `SquareCircleInspection` 并入 `Square` 顶点分支（4 顶点、`half=R/√2`）。
  - `write_balloon_shape` 在通配臂之前新增专门分支：先 `push_balloon_polygon(...)` 写 4 条
    轮廓 LINE（复用 `outline_vertices`），再分配圆 id、TEXT id，写半径 `R/√2` 的圆与居中
    TEXT，保证对象 id 顺序 4 LINE→Circle→TEXT。
  - `balloon_rim` 的 `reach` 新增 `SquareCircleInspection => BALLOON_RADIUS / √2`，
    rim 返回 `(x + reach·ux, y + reach·uy)`；`sides`/`vertex_offset` 的内部 `unreachable!`
    列表并列新变体保持穷尽。
  - `balloon_message` 不新增专门分支，落通用 `(shape, Some/None)` 模板，token 打印正确。
- `crates/cad-app/src/app_drawing_symbols.rs`（950→**951**）：仅 `draw_balloon` 文档注释
  补一句新形状说明，**无行为改动**；新逻辑全部留在 balloon 文件。
- `crates/cad-ui-core/src/session/drawing_arguments/symbols_argument.rs`（305 行）：模块
  文档、函数文档与 `drawing.balloon_argument` 拒绝文案列表扩到 14 项
  `[SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON|DIAMOND|FLAG|PENTAGON|FLAG_TRIANGLE|CIRCULAR_SPLIT_LINE|BOX|SQUARE_SPLIT_LINE|NONE|UNDERLINE|SQUARE_CIRCLE_INSPECTION]`；
  解析仍经 `BalloonShape::from_token` 自动接受。
- i18n：
  - `crates/cad-ui-core/i18n/zh-CN.json` 新增
    `drawing.balloon.shape.square_circle_inspection` = `方形圆检验`；
  - `crates/cad-ui-core/i18n/en.json` 新增同名键 = `Square Circle Inspection`；
  - 键总数 11105→**11106**，两目录键集一致。
- 前端：
  - `apps/desktop-ui/src/commands/argument-extras-grammar.ts`（507→**508**）：
    `BALLOON_SHAPES` 末尾加 `SQUARE_CIRCLE_INSPECTION`；文档语法列表与
    “thirteen style words”→“fourteen style words”。
  - `apps/desktop-ui/src/domains/drawing/symbols.ts`（253 行）：`BALLOON_SHAPES` 末尾加
    `SQUARE_CIRCLE_INSPECTION`（14 项，token 顺序与宿主一致）；注释 thirteen→fourteen。
  - `apps/desktop-ui/src/domains/drawing/SymbolsPanel.tsx`（337→**338**）：头部语法列表
    更新；`BALLOON_SHAPE_OPTIONS` 末尾加
    `{ token: 'SQUARE_CIRCLE_INSPECTION', labelKey: 'drawing.balloon.shape.square_circle_inspection' }`
    （select 14 项）。

## 3. 改动文件（行数）

| 文件 | 行数 | 改动 |
|---|---|---|
| `crates/cad-app/src/command_payload/symbols.rs` | 202→211 | `BalloonShape` 加 `SquareCircleInspection`；token `as_token`/`from_token`；语法列表 14 项。 |
| `crates/cad-app/src/app_drawing_symbols_balloon.rs` | 485→500 | `outline_vertices` 复用方形顶点；`write_balloon_shape` 专门写入 4 LINE→Circle→TEXT；`balloon_rim` 半径 `R/√2` 圆 rim；穷尽 match 更新。 |
| `crates/cad-app/src/app_drawing_symbols.rs` | 950→951 | 仅 `draw_balloon` 注释补新形状一句；行为不变。 |
| `crates/cad-app/src/tests/drawing/balloon_square_circle.rs` | 新增 348 | 新测试文件（4 个测试，见第 5 节）。 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 721→722 | 注册 `mod balloon_square_circle;`。 |
| `crates/cad-ui-core/src/session/drawing_arguments/symbols_argument.rs` | 305 | 文档与 `drawing.balloon_argument` 拒绝文案 14 项。 |
| `crates/cad-ui-core/src/session/tests/tests_commands/drawing_symbol_arguments.rs` | 434→443 | 两处拒绝文案 +`|SQUARE_CIRCLE_INSPECTION`；接受 +5；拒绝 +4。 |
| `crates/cad-ui-core/i18n/zh-CN.json` | — | 新增 `drawing.balloon.shape.square_circle_inspection`=`方形圆检验`；总数 11105→**11106**。 |
| `crates/cad-ui-core/i18n/en.json` | — | 新增同名键=`Square Circle Inspection`；总数 11105→**11106**。 |
| `apps/desktop-ui/src/commands/argument-extras-grammar.ts` | 507→508 | `BALLOON_SHAPES` 加 `SQUARE_CIRCLE_INSPECTION`；注释 13→14 项。 |
| `apps/desktop-ui/src/domains/drawing/symbols.ts` | 253 | `BALLOON_SHAPES` 加 `SQUARE_CIRCLE_INSPECTION`；注释 fourteen。 |
| `apps/desktop-ui/src/domains/drawing/SymbolsPanel.tsx` | 337→338 | 选项加 `SQUARE_CIRCLE_INSPECTION`（select 14 项）；头部语法列表更新。 |
| `apps/desktop-ui/test/drawing-symbols-panel.test.ts` | 764→768 | 见第 4 节。 |
| `apps/desktop-ui/test/drawing-domain.test.ts` | 436→444 | BALLOON 语法矩阵 +5 接受、+3 拒绝。 |
| `apps/desktop-ui/test/pending-copy.test.ts` | — | `TOTAL_KEYS` 与测试名 11105→11106。 |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts` | — | 测试名与 2 处键数 11105→11106。 |
| `apps/desktop-ui/test/detail-scale.test.ts` | — | 测试名与 2 处键数 11105→11106。 |
| `apps/desktop-ui/test/revision-table-export.test.ts` | — | 2 处键数 11105→11106。 |
| `apps/desktop-ui/test/table-list-exports.test.ts` | — | 2 处键数 11105→11106。 |
| `AGENTS.md` | 580→581 | BALLOON 语法列表补 `|SQUARE_CIRCLE_INSPECTION`；`SHAPE` 共 14 项；补方形圆检验几何、对象顺序/数量与内切圆 rim；rim 句补充。 |
| `docs/validation-mechanical-ui-r263-balloonsquarecircle.md` | 本文件 | 本轮 lane 记录（NOT RUN）。 |

无新命令 ID / schema / minor / 插件 / 依赖；不触碰 `app_drawing_symbols.rs` 行为、不触碰
998/999/989/986/970/968/957/900/859 边缘文件；新测试 348 行 ≤1000；`app_drawing_symbols.rs`
951 行 ≤1000。

## 4. 旧测试同步（旧 → 新）

1. `crates/cad-ui-core/src/session/tests/tests_commands/drawing_symbol_arguments.rs`（434→443）：
   - 两处语法串断言 `...|CIRCULAR_SPLIT_LINE|BOX|SQUARE_SPLIT_LINE|NONE|UNDERLINE]` →
     `...|NONE|UNDERLINE|SQUARE_CIRCLE_INSPECTION]`；
   - 接受矩阵 +5：`SQUARE_CIRCLE_INSPECTION` 大写、`shape square_circle_inspection`、
     `Shape SqUaRe_CiRcLe_InSpEcTiOn`、`LEADER 80 220 SHAPE SQUARE_CIRCLE_INSPECTION`、
     `SHAPE SQUARE_CIRCLE_INSPECTION LEADER 80 220`；
   - 拒绝矩阵 +4：重复 `SHAPE SQUARE_CIRCLE_INSPECTION SHAPE SQUARE_CIRCLE_INSPECTION`、
     `SHAPE SQUARE_CIRCLE_INSPECTIONS`、`SHAPE SQUARECIRCLEINSPECTION`、
     `SHAPE SQUARE_CIRCLE_INSPECT`；旧断言保持。
2. `apps/desktop-ui/test/drawing-symbols-panel.test.ts`（764→768）：
   - 测试名 `one of thirteen static paper shapes` → `one of fourteen static paper shapes`；
   - helper 输出 +2：`SQUARE_CIRCLE_INSPECTION` 无 leader、小写 `square_circle_inspection`+leader；
   - 非法形状清单 +`SQUARE_CIRCLE_INSPECTIONS`/`SQUARECIRCLEINSPECTION`；
   - 双语文案期望映射 +`['方形圆检验','Square Circle Inspection']`；
   - 面板渲染键列表 +`drawing.balloon.shape.square_circle_inspection`；
   - `zhKeys.length` 14→15；`BALLOON_SHAPES` 期望 13→14 项；
     提示语 `all thirteen styles` → `all fourteen styles`。
3. `apps/desktop-ui/test/drawing-domain.test.ts`（436→444）：BALLOON 语法矩阵 +5 接受
   （大写、小写、混合大小写、LEADER 两顺序）、+3 拒绝（重复、`SQUARE_CIRCLE_INSPECTIONS`、
   `SQUARECIRCLEINSPECTION`）。
4. i18n 总数测试（11105→11106）：
   - `pending-copy.test.ts`：`TOTAL_KEYS` 与测试名；
   - `detail-ellipse-panel.test.ts`：测试名 + 2 处断言；
   - `detail-scale.test.ts`：测试名 + 2 处断言；
   - `revision-table-export.test.ts`：2 处断言；
   - `table-list-exports.test.ts`：2 处断言。
   `draw.kind` 与 `ui-copy-clean-batch*` 计数不变。

## 5. 新测试矩阵（`crates/cad-app/src/tests/drawing/balloon_square_circle.rs`，348 行，4 项）

1. `square_circle_inspection_balloon_writes_square_circle_and_centered_text`：
   无 leader 6 个对象、type_key 顺序 4×`AcDbLine`→`AcDbCircle`→`AcDbText`；4 条轮廓端点按
   `Square` 顺序与 `half=5/√2` 精确；圆圆心 `(35,200)`、半径 `5/√2`；TEXT `"7"` 居中
   `(35,200)`、height 3.0；全部 layer 0 / Paper(LayoutId(1)) / draw_order 810；诊断
   `drawing.balloon_created` 消息逐字；revision+1；一次 Undo 清空 symbol band。
2. `square_circle_inspection_leaders_start_on_the_inscribed_circle_rim`：6 个方向/目标
   （右 `[80,200]`、上 `[35,260]`、左 `[0,200]`、下 `[35,140]`、45° `[65,230]`→
   `(35+R/2, 200+R/2)`、任意方向 `[80,220]`→`(35+half·45/norm, 200+half·20/norm)`）；
   每例 9 个对象、最后三行 draw_order 811/812/813、leader 起点精确内切圆 rim、终点等于目标、
   诊断消息逐字（含目标坐标）、逐例 Undo。
3. `square_circle_inspection_token_round_trips_and_rejects_unknown_words`：token 大写/小写/
   混合大小写 `from_token` 命中、`as_token()=="square_circle_inspection"`；
   `SQUARE_CIRCLE_INSPECTIONS`/`SQUARECIRCLEINSPECTION`/`SQUARE_CIRCLE_INSPECT` 为 `None`；
   `Default == Circle`。
4. `square_circle_inspection_leaders_on_the_centre_or_rim_are_refused_without_writing`：
   中心目标 + 4 个切点 rim 目标 + 45° 圆上 rim 目标均因 `drawing.symbol_position` 拒绝
   （detail 含 `centre`/`rim`）；revision 不变、symbol band 0 行。

## 6. 主控验证命令（NOT RUN，由主控执行）

```bash
cargo test -p cad-app --lib balloon
cargo test -p cad-ui-core --lib balloon_argument
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-command-docs.py
python3 scripts/check-tauri-capabilities.py
python3 scripts/check-fixture-manifest.py
python3 scripts/check-file-naming.py && python3 scripts/test-check-file-naming.py
```

## 7. 风险点

- 本轮未运行任何编译/测试；新变体在 `outline_vertices`、`write_balloon_shape`、
  `balloon_rim` 内层 `unreachable!` 列表的穷尽性，以及测试 float 断言需主控验证确认。
- 几何采用与 `Square` 同顶点序的 4 条轮廓 LINE + 内切圆；若主控期望官方 SW
  顺序/半径定义不同，仅需调 `write_balloon_shape` 专门分支与 `balloon_rim` 的 reach。
- `balloon_message` 复用通用 `outline` 文案（token 打印 `square_circle_inspection`）；
  新测试按该实际模板精确断言。
- 前端 i18n 中文名取 `方形圆检验`（en 固定 `Square Circle Inspection`）；如主控选择
  `方圆形检验`，需同步 zh-CN 与 `drawing-symbols-panel.test.ts` 期望映射一处。
- `BALLOON_SHAPES` 顺序与宿主 14 项一致；`app_drawing_symbols.rs` 951 行、新测试 348 行、
  `mod.rs` 722 行均在 1000 行预算内。
- 未触及 `docs/compatibility.md`/`docs/mechanical-command-target.md`（主控更新）。

## 主控验证（2026-12-29）

- `cargo fmt --all`（与 viewpersist lane 合并后）通过；`cad-app --lib balloon` 40 passed、`cad-ui-core --lib balloon_argument` 2、`npm test` 6772 / 0 failed（含 tsc）、`npm run build` OK、`cad-app --lib` 5508 / 3 ignored、`cad-ui-core --lib` 1620 / 1 ignored、10-crate clippy、门禁（i18n 11106、file-size 7511、architecture 42）通过。
