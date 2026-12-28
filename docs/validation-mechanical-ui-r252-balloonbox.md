# 机械设计域能力复刻第 252 轮 lane 记录（`balloonbox`，2026-12-28）

分支 `solidworks/r252-balloonbox`（基于 main `4bcb9e8cb`，含前 251 轮全部工作）。
本文件是子智能体 lane 的实现与测试设计记录；**本轮 lane 未运行任何 cargo / npm / tsc /
门禁 / 截图命令，所有验证均为 NOT RUN**，由主控在工作树运行后回填结果。

## 1. 目标与几何（读源码确认）

`BALLOON` 的 `SHAPE` 选项新增 `BOX`（官方 Balloon `Box` 形状为矩形，区别于现有轴对齐方形
`SQUARE`），本轮用确定性固定矩形：

- `BalloonShape::Box`（token `box`；`from_token` 大小写不敏感接受
  `BOX` / `box` / 混合大小写；`Default` 仍 `Circle`）。
- 几何：中心 `(x, y)`、半宽 `R = 5 mm`、半高 `R/2 = 2.5 mm`，顶点
  `(x−R, y−R/2) → (x+R, y−R/2) → (x+R, y+R/2) → (x−R, y+R/2)` 闭合，4 条 `AcDbLine`
  （layer 0、`SpaceId::Paper(layout)`、`draw_order = 810`、按顶点序分配 id）。
  中心 `(35, 200)` 时为 `(30,197.5)→(40,197.5)→(40,202.5)→(30,202.5)→(30,197.5)`。
- 无 leader 写 5 个对象：4 条轮廓 LINE + 居中 TEXT（item 十进制文本、position `(x, y)`、
  Center/Middle、height 3.0、layer 0、Paper、`draw_order = 810`）——`draw_balloon` 的
  `shape =>` 通配经 `push_balloon_polygon` 自动覆盖 Box，无需新增分支。
- 有 leader 写 8 个对象：以上 5 个 + leader LINE（`draw_order 811`，起点 rim、终点
  `(tx,ty)`）+ 两段 V 箭头（812/813）。
- leader rim：`balloon_rim` 把 `Box` 与 `Flag`/`FlagTriangle` 并列入
  `matches!` → `polygon_ray_rim(&outline_vertices(shape, x, y), x, y, ux, uy)` 逐边求最近正交点，
  矩形四边精确。例（中心 `(35,200)`）：
  目标 `(80,200)`→`(40,200)`；`(35,260)`→`(35,202.5)`；`(0,200)`→`(30,200)`；
  `(35,140)`→`(35,197.5)`；`(80,220)`→`(40, 200 + 20/9)`；`(80,180)`→`(40, 200 − 20/9)`。
- `sides`/`vertex_offset`/`unreachable!` 分支并列 `Box`，保持穷尽；`Circle`/`CircularSplitLine`
  半径 rim 及其它多边形/旗形公式不变。
- 诊断仍 1 条 `drawing.balloon_created`，走既有非 Circle 通用模板：
  `BALLOON: wrote item {item} as a 5 mm paper box outline at ({x} , {y})[ with a leader line and V arrow to ({tx} , {ty})]; ...`
  （`{shape}` = `as_token()` = `box`）。
- `SHAPE CIRCLE` 默认几何/消息/对象数不变；其它 9 种形状不变。
- `BalloonShape` 无 serde/持久化派生，无新命令 ID / schema / minor。

## 2. 改动文件（行数）

| 文件 | 行数 | 改动 |
|---|---|---|
| `crates/cad-app/src/command_payload/symbols.rs` | 170→176 | `BalloonShape` 加 `Box`（文档：矩形半宽 `R`、半高 `R/2`）；`as_token` 返回 `"box"`；`from_token` 大小写不敏感接受 `BOX`；语法文档列表扩 10 项。 |
| `crates/cad-app/src/app_drawing_symbols_balloon.rs` | 282→295 | 模块注释补 box；`outline_vertices` 加 `Box =>` 4 顶点（半高 `R/2`）；`balloon_rim` 的 `matches!` 并入 `Box` 走 `polygon_ray_rim`；`sides`/`vertex_offset` 的 `unreachable!`/列表分支并列 `Box`；既有形状分支/公式不变。 |
| `crates/cad-app/src/app_drawing_symbols.rs` | 975 | 仅 `draw_balloon` 文档注释把 box 列入闭合 LINE 轮廓形状（行数不变；通配分支自动处理 Box）。 |
| `crates/cad-ui-core/src/session/drawing_arguments/symbols_argument.rs` | 305 | 模块/函数文档与 `drawing.balloon_argument` 拒绝文案列表加 `|BOX`（解析走 `from_token` 自动接受；`split_whitespace` 保持单 token）。 |
| `crates/cad-ui-core/i18n/zh-CN.json` | — | 新增 `drawing.balloon.shape.box` = `方框`；键总数 11100→**11101**。 |
| `crates/cad-ui-core/i18n/en.json` | — | 新增 `drawing.balloon.shape.box` = `Box`；键总数 11100→**11101**。 |
| `apps/desktop-ui/src/commands/argument-extras-grammar.ts` | 503→504 | `BALLOON_SHAPES` 加 `'BOX'`；注释 9→10 项与完整列表。 |
| `apps/desktop-ui/src/domains/drawing/symbols.ts` | 253 | `BALLOON_SHAPES` 加 `'BOX'`；`BalloonShape` 联合自动扩展；注释 nine→ten。 |
| `apps/desktop-ui/src/domains/drawing/SymbolsPanel.tsx` | 333→334 | `BALLOON_SHAPE_OPTIONS` 加 `{ token:'BOX', labelKey:'drawing.balloon.shape.box' }`（select 10 项）；头部注释语法列表更新。 |
| `AGENTS.md` | — | `BALLOON` 句语法列表补 `|BOX`；补“SHAPE 共 10 项”、方框几何（中心 `(x,y)`、半宽 R=5、半高 R/2=2.5、4 顶点、5/8 对象、layer 0/Paper/810、leader 逐边求交）。 |
| `docs/validation-mechanical-ui-r252-balloonbox.md` | 本文件 | 本轮 lane 记录（NOT RUN）。 |

无新命令 ID/参数/payload 字段/schema/minor/诊断码/插件/依赖；不触碰 998/999/989/992/954/957/900/859
边缘文件（`app_drawing_symbols.rs` 975 行 ≤1000）。

## 3. 旧测试同步（旧 → 新）

1. `crates/cad-ui-core/src/session/tests/tests_commands/drawing_symbol_arguments.rs`（403→411）：
   - 两处 `BALLOON takes <item> <x> <y> [LEADER <tx> <ty>] [SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON|DIAMOND|FLAG|PENTAGON|FLAG_TRIANGLE|CIRCULAR_SPLIT_LINE]`
     → 末尾加 `|BOX`；
   - 接受矩阵 +5（`SHAPE BOX`、`shape box`、`Shape BoX`、`LEADER 80 220 SHAPE BOX`、`SHAPE BOX LEADER 80 220`）；
   - 拒绝矩阵 +3（重复 `SHAPE BOX SHAPE BOX`、未知 `SHAPE BOXS`、`SHAPE BOXES`）；原有 `SHAPE OCTAGON`、`CIRCULAR_SPLIT_LINES` 等断言保持。
2. `crates/cad-app/src/tests/drawing/balloon_shape.rs`（885→968）：
   - 模块文档形状列表加 `|BOX`；
   - 新增 2 个测试（见第 4 节），测试数 15→17；
   - 拒绝矩阵 `polygon_leader_targets_on_the_centre_or_rim_are_refused_without_writing` 加 center `[35,200]` 与 rim `[40,200]`/`[35,202.5]`/`[30,197.5]` 4 条（`drawing.symbol_position`，零写入、revision 不变）；
   - `circle_shape_keeps_the_default_circle_geometry_and_message` 追加 `from_token("BOX"|"box"|"BoX")` 与 `as_token() == "box"`，以及 `from_token("BOXS")`/`from_token("BOXES")` 为 `None`；其余既有形状断言不动。
3. `apps/desktop-ui/test/drawing-symbols-panel.test.ts`（748→752）：
   - 测试名 `one of nine` → `one of ten`；
   - helper 输出 +2（`BOX` 无 leader、小写 `box`+leader）；
   - 非法形状清单 +`BOXS`/`BOXES`（保留 `OCTAGON`/`FLAG_TRIANGLES`/`CIRCULAR_SPLIT_LINES` 等）；
   - 面板键列表 +`drawing.balloon.shape.box`；双语文案期望映射 +`['方框','Box']`；
   - `zhKeys.length` 10→11；`BALLOON_SHAPES` 期望 9→10 项；提示语 all nine→all ten outlines。
4. `apps/desktop-ui/test/drawing-domain.test.ts`（399→407）：BALLOON 语法矩阵 +5 接受、+3 拒绝（重复、`BOXS`、`BOXES`）；既有断言保持。
5. i18n 总数（11100→**11101**）：
   - `apps/desktop-ui/test/pending-copy.test.ts`：`TOTAL_KEYS` 11100→11101；测试名 11100→11101；
   - `apps/desktop-ui/test/detail-ellipse-panel.test.ts`：测试名与 2 处键数 11100→11101；
   - `apps/desktop-ui/test/detail-scale.test.ts`：测试名与 2 处键数 11100→11101；
   - `apps/desktop-ui/test/revision-table-export.test.ts`：2 处键数 11100→11101；
   - `apps/desktop-ui/test/table-list-exports.test.ts`：2 处键数 11100→11101。

## 4. 新测试矩阵

`crates/cad-app/src/tests/drawing/balloon_shape.rs`：

- `box_balloon_writes_four_rectangle_edges_and_centered_text`（无 leader，item 7，center (35,200)）：
  - 5 objects；全部 `Paper(LayoutId(1))`、`LayerId(0)`、`draw_order 810`；
  - 4 条 `AcDbLine`：`(30,197.5)→(40,197.5)→(40,202.5)→(30,202.5)→(30,197.5)`（首尾闭合）；
  - `AcDbText` `"7"` 居中 (35,200)、height 3.0；
  - 诊断 1 条 `drawing.balloon_created`，消息精确
    `BALLOON: wrote item 7 as a 5 mm paper box outline at (35 , 200); leaders, associative BOM links and a symbol library are NOT IMPLEMENTED`；
  - revision +1；undo 后 symbol band 0 条。
- `box_leaders_start_on_the_rectangle_rim`（6 个方向）：`[80,200]`→`(40,200)`；`[35,260]`→`(35,202.5)`；`[0,200]`→`(30,200)`；`[35,140]`→`(35,197.5)`；`[80,220]`→`(40, 200 + 20/9)`；`[80,180]`→`(40, 200 − 20/9)`。
  - 8 objects：4 轮廓线 + text + 811/812/813；leader 起点精确等于 rim、终点等于 target；
  - 消息含 `mm paper box outline` 与 `with a leader line and V arrow to`；每个用例 undo。

`crates/cad-ui-core/src/session/tests/tests_commands/drawing_symbol_arguments.rs`：接受 5 条 + 拒绝 3 条（见第 3 节）。
前端 `drawing-domain.test.ts` 接受 5 条 + 拒绝 3 条；`drawing-symbols-panel.test.ts` helper 输出 +2、非法清单 +2、键/文案/数量同步。
i18n 两目录键集一致且各 11101 键（本轮 site 文档另记）。

## 5. 主控验证命令（本轮 lane 全部 NOT RUN）

```text
cargo test -p cad-app --lib balloon
cargo test -p cad-ui-core --lib balloon_argument
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

未运行（均 NOT RUN）：以上全部命令、全量 `cargo test --workspace`、其它 crate clippy、wasm/web 构建、宿主探针/截图。

## 6. 证据边界与风险

- 子智能体未运行任何 cargo / npm / tsc / 门禁 / 截图；本轮结论仅来自读源码与静态检查（i18n JSON 可解析且两目录均 11101 键、行数均 ≤1000、形状列表/断言人工核对）。
- 方框几何为确定性定义（中心 `(x,y)`、半宽 R=5、半高 R/2=2.5、4 条 LINE + 居中文字），未从官方帮助/截图逐像素比对；无填充、无关联 BOM/符号库；官方其它形状（Underline、None、Square Circle Inspection、DoubleArrow、FixedSym、ArcBracket 等）仍未实现。
- `app_drawing_symbols.rs` 975 行（接近 1000 行上限，本轮未增行；后续再加形状分支需抽出 helper）；`balloon_shape.rs` 968 行（≤1000，余 32 行）；`symbols.rs` 176 行、`app_drawing_symbols_balloon.rs` 295 行。
- 诊断消息沿用通用非 Circle 模板的 `box outline` 措辞；矩形宽高比 2:1 为本轮确定性约定（官方 Box 的纵横比未逐像素核对）。
- 未做渲染/像素验证；`Box` 与既有 `Square` 的语义差异仅在形状 token、顶点几何（矩形 vs 正方形）和 i18n 文案上体现。

## 主控验证（2026-12-29）

- `cargo fmt --all` 格式化 `app_drawing_symbols_balloon.rs`；`cargo fmt --all -- --check` 通过。
- `cargo test -p cad-app --lib balloon` 22 passed、`cad-ui-core --lib balloon_argument` 2、`cad-app --lib` 5457 / 3 ignored、`cad-ui-core --lib` 1612 / 1 ignored、10-crate clippy、fmt、`npm test` 6761、`npm run build` OK、门禁（i18n 11101、file-size 7496、architecture 42）通过。
