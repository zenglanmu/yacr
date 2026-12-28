# 机械设计域能力复刻第 251 轮 lane 记录（`balloonsplitcircle`，2026-12-28）

分支 `solidworks/r251-balloonsplitcircle`（基于 main `d504be457`，含前 250 轮全部工作）。
本文件是子智能体 lane 的实现与测试设计记录；**本轮 lane 未运行任何 cargo / npm / tsc /
门禁 / 截图命令，所有验证均为 NOT RUN**，由主控在工作树运行后回填结果。

## 1. 目标与几何（读源码确认）

`BALLOON` 的 `SHAPE` 选项新增 `CIRCULAR_SPLIT_LINE`（官方 shape 名称 `Circular Split Line`，
圆形 + 穿过圆心的水平直径线）：

- `BalloonShape::CircularSplitLine`（token `circular_split_line`；`from_token` 大小写不敏感接受
  `CIRCULAR_SPLIT_LINE` / `circular_split_line` / 混合大小写；`Default` 仍 `Circle`）。
- 无 leader 写 3 个对象，id 与顺序为 **circle → line → text**：
  1. `AcDbCircle`：圆心 `(x, y)`、半径 `R = 5 mm`、法向 `+Z`、layer 0、`SpaceId::Paper(layout)`、
     `draw_order = 810`；
  2. `AcDbLine`：水平直径 `(x−R, y) → (x+R, y)`（中心 `(35,200)` 时为 `(30,200) → (40,200)`），
     layer 0、Paper、`draw_order = 810`；
  3. `AcDbText`：item 十进制文本、居中 `(x, y)`（Center/Middle）、height 3.0、layer 0、Paper、
     `draw_order = 810`。
- 有 leader 写 6 个对象：以上 3 个 + leader LINE（`drawing_order 811`，起点 rim、终点 `(tx,ty)`）
  + 两段 V 箭头（812/813）。
- leader rim：`balloon_rim` 中 `CircularSplitLine` 与 `Circle` 并列入 `BALLOON_RADIUS` 分支，
  reach 恒为 `R = 5`，rim = `(x, y) + 5·unit(target − center)`（无需逐边求交；水平直径线不改变
  rim）。`sides`/`vertex_offset` 的 `match` 把 `CircularSplitLine` 与 `Circle`/`Flag` 等一起列入
  `unreachable!()` 分支，保持穷尽。
- `outline_vertices(CircularSplitLine)` 返回空（非多边形；`push_balloon_polygon` 不会被调用），
  与 `Circle` 同列。
- 诊断仍 1 条 `drawing.balloon_created`，走既有非 Circle 通用模板：
  `BALLOON: wrote item {item} as a 5 mm paper circular_split_line outline at ({x} , {y})[ with a leader line and V arrow to ({tx} , {ty})]; ...`
  （`{shape}` = `as_token()` = `circular_split_line`）。
- `SHAPE CIRCLE` 默认几何/消息/对象数不变；其它 8 种多边形/旗形不变。
- `BalloonShape` 无 serde/持久化派生，无新命令 ID / schema / minor。

## 2. 改动文件（行数）

| 文件 | 行数 | 改动 |
|---|---|---|
| `crates/cad-app/src/command_payload/symbols.rs` | 162→170 | `BalloonShape` 加 `CircularSplitLine`（文档：5 mm 圆 + 水平直径 LINE `(x−R,y)→(x+R,y)`）；`as_token` 返回 `"circular_split_line"`；`from_token` 大小写不敏感接受 `CIRCULAR_SPLIT_LINE`；语法文档列表扩 9 项。 |
| `crates/cad-app/src/app_drawing_symbols_balloon.rs` | 279→282 | 模块注释补 circular split line；`outline_vertices` 中 `Circle \| CircularSplitLine => Vec::new()`；`balloon_rim` 的 reach 把 `CircularSplitLine` 并入 `Circle => BALLOON_RADIUS`；`sides`/`vertex_offset`/`unreachable!` 分支并列 `CircularSplitLine` 保持穷尽；既有形状分支/公式不变。 |
| `crates/cad-app/src/app_drawing_symbols.rs` | 954→975 | `draw_balloon` 文档注释补 circular split line；新增 `BalloonShape::CircularSplitLine =>` 分支，按 circle id → line id → text id 分配并 push `circle` / `line`（水平直径）/ `centered_text`；Circle 与其它形状分支不变。 |
| `crates/cad-ui-core/src/session/drawing_arguments/symbols_argument.rs` | 305 | 模块/函数文档与 `drawing.balloon_argument` 拒绝文案列表加 `CIRCULAR_SPLIT_LINE`（解析走 `from_token` 自动接受；`split_whitespace` 保持下划线 token 完整）。 |
| `crates/cad-ui-core/i18n/zh-CN.json` | — | 新增 `drawing.balloon.shape.circular_split_line` = `圆形分线`；键总数 11099→**11100**。 |
| `crates/cad-ui-core/i18n/en.json` | — | 新增 `drawing.balloon.shape.circular_split_line` = `Circular Split Line`；键总数 11099→**11100**。 |
| `apps/desktop-ui/src/commands/argument-extras-grammar.ts` | 502→503 | `BALLOON_SHAPES` 加 `'CIRCULAR_SPLIT_LINE'`；注释 8→9 项与完整列表。 |
| `apps/desktop-ui/src/domains/drawing/symbols.ts` | 253 | `BALLOON_SHAPES` 加 `'CIRCULAR_SPLIT_LINE'`；`BalloonShape` 联合自动扩展；注释 8→9。 |
| `apps/desktop-ui/src/domains/drawing/SymbolsPanel.tsx` | 332→333 | `BALLOON_SHAPE_OPTIONS` 加 `{ token:'CIRCULAR_SPLIT_LINE', labelKey:'drawing.balloon.shape.circular_split_line' }`（select 9 项）；头部注释语法列表更新。 |
| `AGENTS.md` | — | `BALLOON` 句语法列表补 `CIRCULAR_SPLIT_LINE`；补“SHAPE 共 9 项”、圆形分线几何（5 mm 圆 + 穿过圆心水平直径线、对象顺序/数量、layer 0/Paper/810、leader rim R=5）。 |
| `docs/validation-mechanical-ui-r251-balloonsplitcircle.md` | 本文件 | 本轮 lane 记录（NOT RUN）。 |

无新命令 ID/参数/payload 字段/schema/minor/诊断码/插件/依赖；不触碰 998/999/989/992/954/957/900/859
边缘文件（`app_drawing_symbols.rs` 975 行 ≤1000）。

## 3. 旧测试同步（旧 → 新）

1. `crates/cad-ui-core/src/session/tests/tests_commands/drawing_symbol_arguments.rs`（396→403）：
   - 两处 `BALLOON takes <item> <x> <y> [LEADER <tx> <ty>] [SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON|DIAMOND|FLAG|PENTAGON|FLAG_TRIANGLE]`
     → 末尾加 `|CIRCULAR_SPLIT_LINE`；
   - 接受矩阵 +5（`SHAPE CIRCULAR_SPLIT_LINE`、`shape circular_split_line`、`Shape CiRcUlAr_SpLiT_LiNe`、`LEADER 80 220 SHAPE CIRCULAR_SPLIT_LINE`、`SHAPE CIRCULAR_SPLIT_LINE LEADER 80 220`）；
   - 拒绝矩阵 +2（重复 `SHAPE CIRCULAR_SPLIT_LINE SHAPE CIRCULAR_SPLIT_LINE`、未知 `SHAPE CIRCULAR_SPLIT_LINES`）；原有 `SHAPE OCTAGON`、`FLAG_TRIANGLE` 重复等断言保持。
2. `crates/cad-app/src/tests/drawing/balloon_shape.rs`（738→876）：
   - 模块文档形状列表加 `CIRCULAR_SPLIT_LINE`；
   - 新增 2 个测试（见第 4 节），测试数 13→15；
   - 拒绝矩阵 `polygon_leader_targets_on_the_centre_or_rim_are_refused_without_writing` 加 center `[35,200]` 与 rim `[40,200]`/`[35,205]` 3 条（`drawing.symbol_position`，零写入、revision 不变）；
   - `circle_shape_keeps_the_default_circle_geometry_and_message` 追加 `from_token("CIRCULAR_SPLIT_LINE"|"circular_split_line"|"CiRcUlAr_SpLiT_LiNe")` 与 `as_token() == "circular_split_line"`；其余既有形状断言不动。
3. `apps/desktop-ui/test/drawing-symbols-panel.test.ts`（744→748）：
   - 测试名 `one of eight` → `one of nine`；
   - helper 输出 +2（`CIRCULAR_SPLIT_LINE` 无 leader、小写 `circular_split_line`+leader）；
   - 非法形状清单 +`CIRCULAR_SPLIT_LINES`（保留 `OCTAGON`/`FLAG_TRIANGLES` 等）；
   - 面板键列表 +`drawing.balloon.shape.circular_split_line`；双语文案期望映射 +`['圆形分线','Circular Split Line']`；
   - `zhKeys.length` 9→10；`BALLOON_SHAPES` 期望 8→9 项；提示语 all eight→all nine outlines。
4. `apps/desktop-ui/test/drawing-domain.test.ts`（392→399）：BALLOON 语法矩阵 +5 接受、+2 拒绝（重复、`CIRCULAR_SPLIT_LINES`）；既有断言保持。
5. i18n 总数（11099→**11100**）：
   - `apps/desktop-ui/test/pending-copy.test.ts`：`TOTAL_KEYS` 11099→11100；测试名 11099→11100；
   - `apps/desktop-ui/test/detail-ellipse-panel.test.ts`：测试名与 2 处键数 11099→11100；
   - `apps/desktop-ui/test/detail-scale.test.ts`：测试名与 2 处键数 11099→11100；
   - `apps/desktop-ui/test/revision-table-export.test.ts`：2 处键数 11099→11100；
   - `apps/desktop-ui/test/table-list-exports.test.ts`：2 处键数 11099→11100。

## 4. 新测试矩阵

`crates/cad-app/src/tests/drawing/balloon_shape.rs`：

- `circular_split_line_balloon_writes_circle_line_and_centered_text`（无 leader，item 7，center (35,200)）：
  - 3 objects；全部 `Paper(LayoutId(1))`、`LayerId(0)`、`draw_order 810`；
  - [0] `AcDbCircle` center (35,200,0)、normal (0,0,1)、radius 5；
  - [1] `AcDbLine` `(30,200) → (40,200)`；
  - [2] `AcDbText` `"7"` 居中 (35,200)、height 3.0；
  - 诊断 1 条 `drawing.balloon_created`，消息精确
    `BALLOON: wrote item 7 as a 5 mm paper circular_split_line outline at (35 , 200); leaders, associative BOM links and a symbol library are NOT IMPLEMENTED`；
  - revision +1；undo 后 symbol band 0 条。
- `circular_split_line_leaders_start_on_the_circle_rim`（4 个方向）：`[80,200]`→rim `(40,200)`；`[35,260]`→`(35,205)`；`[80,220]`→`(35+45/√97, 200+20/√97)`；`[0,200]`→`(30,200)`。
  - 6 objects：circle/line/text + 811/812/813；leader 起点精确等于 rim、终点等于 target；
  - 消息精确含 `with a leader line and V arrow to (80 , 200)` 等；每个用例 undo。

`crates/cad-ui-core/src/session/tests/tests_commands/drawing_symbol_arguments.rs`：接受 5 条 + 拒绝 2 条（见第 3 节）。
前端 `drawing-domain.test.ts` 接受 5 条 + 拒绝 2 条；`drawing-symbols-panel.test.ts` helper 输出 +2、非法清单 +1、键/文案/数量同步。
i18n 两目录键集一致且各 11100 键（本轮 site 文档另记）。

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

- 子智能体未运行任何 cargo / npm / tsc / 门禁 / 截图；本轮结论仅来自读源码与静态检查（i18n JSON 可解析且两目录均 11100 键、行数均 ≤1000、形状列表/断言人工核对）。
- 圆形分线几何为确定性定义（半径 5 mm 圆 + 水平直径线 + 居中文字），未从官方帮助/截图逐像素比对轮廓；无填充、无关联 BOM/符号库；官方其它形状仍未实现。
- `app_drawing_symbols.rs` 975 行（接近 1000 行上限，后续再加分支需抽出 helper）；`balloon_shape.rs` 876 行（≤1000）。
- 诊断消息为通用非 Circle 模板的 `circular_split_line outline` 措辞；若主控期望专门的“circle + split line”文案，需要另行调整（当前按 `as_token` 通用模板实现）。

## 主控验证（2026-12-29）

- `cargo fmt --all` 格式化 `balloon_shape.rs`；`cargo check -p cad-app -p cad-ui-core --all-targets --locked` 通过。
- 主控验证：`cad-app --lib balloon` 20 passed、`cad-ui-core --lib balloon_argument` 2、`cad-app --lib` 5455 / 3 ignored、`cad-ui-core --lib` 1612 / 1 ignored、10-crate clippy、fmt、`npm test` 6761、`npm run build` OK、门禁（i18n 11100、file-size 7496、architecture 42）通过。
