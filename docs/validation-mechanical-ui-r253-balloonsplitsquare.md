# 机械设计域能力复刻第 253 轮 lane 记录（`balloonsplitsquare`，2026-12-28）

分支 `solidworks/r253-balloonsplitsquare`（基于 main `af47d1dd3`，含前 252 轮全部工作）。
本文件是子智能体 lane 的实现与测试设计记录；**本轮 lane 未运行任何 cargo / npm / tsc /
门禁 / 截图命令，所有验证均为 NOT RUN**，由主控在工作树运行后回填结果。

## 1. 目标与几何（读源码确认）

`BALLOON` 的 `SHAPE` 选项新增 `SQUARE_SPLIT_LINE`（官方 `Square Split Line` 形状），
本轮用确定性固定几何：

- `BalloonShape::SquareSplitLine`（token `square_split_line`；`from_token` 大小写不敏感接受
  `SQUARE_SPLIT_LINE` / `square_split_line` / 混合大小写；`Default` 仍 `Circle`）。
- 几何：与现有 `SQUARE` 同几何（轴对齐方形，半边长 `half = R/√2`，`R = 5 mm`），
  4 条闭合 `LINE` 轮廓顶点顺序 `(x−half,y−half)→(x+half,y−half)→(x+half,y+half)→(x−half,y+half)→(x−half,y−half)`，
  另加一条穿过中心的水平分割 `LINE` `(x−half,y)→(x+half,y)`。中心 `(35, 200)` 时
  `half ≈ 3.5355339`，分割线 `(31.4644661, 200)→(38.5355339, 200)`。
- 无 leader 写 6 个对象：4 条轮廓 LINE + 1 条分割 LINE + 居中 TEXT（item 十进制文本、
  position `(x, y)`、Center/Middle、height 3.0）。id 按“轮廓 4 边 → 分割线 → 文字”分配；
  全部 layer 0、`SpaceId::Paper(layout)`、`draw_order = 810`。
- 有 leader 写 9 个对象：以上 6 个 + leader LINE（`draw_order 811`，起点 rim、终点
  `(tx, ty)`）+ 两段 V 箭头（812/813）。
- leader rim：`balloon_rim` 将 `SquareSplitLine` 并入 `Square` 的 regular polygon 分支
  （`sides = 4`、`vertex_offset = π/4`），与方形完全相同的射线与边求交公式；无新增分支形态。
  例（中心 `(35, 200)`）：目标 `(80,200)`→`(35+half,200)`；`(35,260)`→`(35,200+half)`；
  `(65,230)`→`(35+half,200+half)`（角）；`(80,220)`→`(35+half, 200 + half·20/45)`。
- 诊断仍 1 条 `drawing.balloon_created`，走既有非 Circle 通用模板：
  `BALLOON: wrote item {item} as a 5 mm paper square_split_line outline at ({x} , {y})[ with a leader line and V arrow to ({tx} , {ty})]; ...`
  （`{shape}` = `as_token()` = `square_split_line`）。
- `SHAPE CIRCLE` 默认几何/消息/对象数不变；其它 10 种形状不变。
- `BalloonShape` 无 serde/持久化派生，无新命令 ID / schema / minor。

## 2. 改动文件（行数）

| 文件 | 行数 | 改动 |
|---|---|---|
| `crates/cad-app/src/command_payload/symbols.rs` | 176→184 | `BalloonShape` 加 `SquareSplitLine`（文档：轴对齐方形 + 中央水平分割线）；`as_token` 返回 `"square_split_line"`；`from_token` 大小写不敏感接受 `SQUARE_SPLIT_LINE`；语法文档列表扩 11 项。 |
| `crates/cad-app/src/app_drawing_symbols_balloon.rs` | 295→346 | 模块注释补 square split line；`outline_vertices` 将 `SquareSplitLine` 并入空列表（不写 generic 多边形）；新增 `push_square_split_line` helper（4 条轮廓 LINE + 1 条水平分割 LINE，按顶点序分配 id）；`balloon_rim` 的 `sides`/`vertex_offset`/`unreachable!` 分支并列 `SquareSplitLine`（`sides=4`、`vertex_offset=π/4`），保持命中 regular polygon 分支。 |
| `crates/cad-app/src/app_drawing_symbols.rs` | 975→995 | `draw_balloon` 新增 `BalloonShape::SquareSplitLine` 专门分支：调用 `push_square_split_line` 后分配文字 id 写居中 TEXT；导入 helper；注释补说明。 |
| `crates/cad-app/src/tests/drawing/balloon_square_split.rs` | 新增 308 | 新测试文件（4 个测试，见第 4 节）。 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 707→708 | 注册 `mod balloon_square_split;`。 |
| `crates/cad-ui-core/src/session/drawing_arguments/symbols_argument.rs` | 305 | 模块/函数文档与 `drawing.balloon_argument` 拒绝文案列表末加 `|SQUARE_SPLIT_LINE`（解析走 `from_token` 自动接受；`split_whitespace` 保持单 token）。 |
| `crates/cad-ui-core/src/session/tests/tests_commands/drawing_symbol_arguments.rs` | 411→419 | 两处拒绝文案 +`|SQUARE_SPLIT_LINE`；接受矩阵 +5；拒绝矩阵 +3。 |
| `crates/cad-ui-core/i18n/zh-CN.json` | — | 新增 `drawing.balloon.shape.square_split_line` = `方形分线`；键总数 11101→**11102**。 |
| `crates/cad-ui-core/i18n/en.json` | — | 新增 `drawing.balloon.shape.square_split_line` = `Square Split Line`；键总数 11101→**11102**。 |
| `apps/desktop-ui/src/commands/argument-extras-grammar.ts` | 504→505 | `BALLOON_SHAPES` 加 `'SQUARE_SPLIT_LINE'`；注释 10→11 项与完整列表。 |
| `apps/desktop-ui/src/domains/drawing/symbols.ts` | 253 | `BALLOON_SHAPES` 加 `'SQUARE_SPLIT_LINE'`；`BalloonShape` 联合自动扩展；注释 ten→eleven。 |
| `apps/desktop-ui/src/domains/drawing/SymbolsPanel.tsx` | 334→335 | `BALLOON_SHAPE_OPTIONS` 加 `{ token:'SQUARE_SPLIT_LINE', labelKey:'drawing.balloon.shape.square_split_line' }`（select 11 项）；头部注释语法列表更新。 |
| `apps/desktop-ui/test/drawing-symbols-panel.test.ts` | 752→756 | 测试名 `one of ten`→`one of eleven`；helper 输出 +2；非法形状清单 +`SQUARE_SPLIT_LINES`/`SQUARE_SPLITS`；面板键列表 +`drawing.balloon.shape.square_split_line`；双语文案期望映射 +`['方形分线','Square Split Line']`；`zhKeys.length` 11→12；`BALLOON_SHAPES` 期望 10→11 项；提示语 `all ten`→`all eleven`。 |
| `apps/desktop-ui/test/drawing-domain.test.ts` | 407→415 | BALLOON 语法矩阵 +5 接受、+3 拒绝（重复、`SQUARE_SPLIT_LINES`、`SQUARE_SPLITS`）；既有断言保持。 |
| `apps/desktop-ui/test/pending-copy.test.ts` | — | `TOTAL_KEYS` 11101→11102；测试名 11101→11102。 |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts` | — | 测试名与 2 处键数 11101→11102。 |
| `apps/desktop-ui/test/detail-scale.test.ts` | — | 测试名与 2 处键数 11101→11102。 |
| `apps/desktop-ui/test/revision-table-export.test.ts` | — | 2 处键数 11101→11102。 |
| `apps/desktop-ui/test/table-list-exports.test.ts` | — | 2 处键数 11101→11102。 |
| `AGENTS.md` | — | `BALLOON` 句语法列表补 `|SQUARE_SPLIT_LINE`；`SHAPE` 共 10→11 项；补方形分线几何（同方形半边长 R/√2、4 轮廓 + 1 水平分割线、6/9 对象、layer 0/Paper/810、leader rim 同方形）。 |
| `docs/validation-mechanical-ui-r253-balloonsplitsquare.md` | 本文件 | 本轮 lane 记录（NOT RUN）。 |

无新命令 ID/参数/payload 字段/schema/minor/诊断码/插件/依赖；不触碰 998/999/989/992/954/957/900/859
边缘文件（`app_drawing_symbols.rs` 995 行 ≤1000；`app_drawing_symbols_balloon.rs` 346 行；
新测试文件 ≤1000；`balloon_shape.rs` 968 行未改）。

## 3. 旧测试同步（旧 → 新）

1. `crates/cad-ui-core/src/session/tests/tests_commands/drawing_symbol_arguments.rs`（411→419）：
   - 两处 `...CIRCULAR_SPLIT_LINE|BOX]` → `...CIRCULAR_SPLIT_LINE|BOX|SQUARE_SPLIT_LINE]`；
   - 接受矩阵 +5：`SHAPE SQUARE_SPLIT_LINE`、`shape square_split_line`、
     `Shape SqUaRe_SpLiT_LiNe`、`LEADER 80 220 SHAPE SQUARE_SPLIT_LINE`、
     `SHAPE SQUARE_SPLIT_LINE LEADER 80 220`；
   - 拒绝矩阵 +3：重复 `SHAPE SQUARE_SPLIT_LINE SHAPE SQUARE_SPLIT_LINE`、
     `SHAPE SQUARE_SPLIT_LINES`、`SHAPE SQUARE_SPLITS`；旧断言保持。
2. `apps/desktop-ui/test/drawing-symbols-panel.test.ts`（752→756）：
   - 测试名 `one of ten` → `one of eleven`；
   - helper 输出 +2（`SQUARE_SPLIT_LINE` 无 leader、小写 `square_split_line`+leader）；
   - 非法形状清单 +`SQUARE_SPLIT_LINES`/`SQUARE_SPLITS`（保留 `OCTAGON`/`BOXS`/`BOXES` 等）；
   - 面板键列表 +`drawing.balloon.shape.square_split_line`；双语文案期望映射 +`['方形分线','Square Split Line']`；
   - `zhKeys.length` 11→12；`BALLOON_SHAPES` 期望 10→11 项；`all ten outlines` → `all eleven outlines`。
3. `apps/desktop-ui/test/drawing-domain.test.ts`（407→415）：BALLOON 语法矩阵 +5 接受、+3 拒绝；
   既有断言保持。
4. i18n 总数（11101→**11102**）：
   - `pending-copy.test.ts`：`TOTAL_KEYS` 与测试名 11101→11102；
   - `detail-ellipse-panel.test.ts`：测试名与 2 处键数 11101→11102；
   - `detail-scale.test.ts`：测试名与 2 处键数 11101→11102；
   - `revision-table-export.test.ts`：2 处键数 11101→11102；
   - `table-list-exports.test.ts`：2 处键数 11101→11102。

## 4. 新测试矩阵（`balloon_square_split.rs`，4 个测试）

1. `square_split_line_balloon_writes_square_split_line_and_centered_text`：
   中心 `(35, 200)`、`half = 5/√2`；无 leader 6 对象（4 轮廓 LINE 按 Square 顺序 + 水平分割
   LINE + 居中 TEXT "7" height 3.0）；type_key `AcDbLine`/`AcDbText`、layer 0、Paper、
   `draw_order 810`；消息精确
   `BALLOON: wrote item 7 as a 5 mm paper square_split_line outline at (35 , 200); leaders, associative BOM links and a symbol library are NOT IMPLEMENTED`；
   revision+1、undo 移除全部符号带实体。
2. `square_split_line_leaders_start_on_the_square_rim`：
   6 个方向（右、上、左、下、45° 角、任意 `min(half/|ux|, half/|uy|)` 方向）；
   每例 9 对象、811/812/813、起点精确 rim、终点 target、消息、undo。
3. `square_split_line_token_round_trips_and_rejects_unknown_words`：
   `from_token` 大写/小写/混合、`as_token()=="square_split_line"`、未知词
   `SQUARE_SPLIT_LINES`/`SQUARE_SPLITS`/`SQUARESPLITLINE` 为 `None`、`Default` 仍 `Circle`。
4. `square_split_line_leaders_on_the_centre_or_rim_are_refused_without_writing`：
   center `[35,200]`、rim `[35+half,200]`/`[35,200+half]`/`[35−half,200]` 均按
   `drawing.symbol_position` 拒绝（含 `centre`/`rim` 文案），零写入、revision 不变。

## 5. 主控验证命令（本轮全部 NOT RUN）

```bash
cargo test -p cad-app --lib balloon
cargo test -p cad-ui-core --lib balloon_argument
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-architecture.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py && python3 scripts/test-check-file-naming.py
python3 scripts/check-command-docs.py && python3 scripts/test-check-command-docs.py
python3 scripts/check-i18n.py
python3 scripts/check-fixture-manifest.py
```

（另按主控全量门禁要求跑 10-crate clippy 与所有门禁；本轮 lane 未运行。）

## 6. 风险点

- `app_drawing_symbols_balloon.rs` 的 `balloon_rim` 内层穷尽 match 已补 `SquareSplitLine`
  到 `sides`（与 `Square` 并列 4）、`vertex_offset`（与 `Square` 并列 π/4）及两个
  `unreachable!` 列表；外层 `_` 分支接住 `SquareSplitLine`。编译期应无 non-exhaustive。
- `outline_vertices(SquareSplitLine, ..)` 返回空，专门分支是唯一写入者；旧 generic 分支不会
  写 0 边。`push_square_split_line` 的顶点顺序与 `Square` 完全一致。
- 新测试文件复制了 `balloon_shape.rs` 的私有 helper（`balloon_app`/`run_shape` 等），
  两者不共享代码；若 helper 签名变更需同步。`balloon_shape.rs` 未改，保持 968 行。
- 所有前端测试按 11 项形状 / 12 项 shape i18n 键（含 `drawing.balloon.shape` 父键）与
  11102 总键数更新；若主控此前轮次有额外键数变动需以实际文件为准。
- 未运行任何编译/测试，Rust 语法与 TS 可剥离语法仅按静态阅读确认；由主控运行验证。

## 主控验证（2026-12-29）

- `cargo fmt --all` 格式化 `app_drawing_symbols_balloon.rs`；`cargo fmt --all -- --check` 通过。
- `cargo test -p cad-app --lib balloon` 26 passed、`cad-ui-core --lib balloon_argument` 2、`cad-app --lib` 5461 / 3 ignored、`cad-ui-core --lib` 1612 / 1 ignored、10-crate clippy、fmt、`npm test` 6761、`npm run build` OK、门禁（i18n 11102、file-size 7497、architecture 42）通过。
