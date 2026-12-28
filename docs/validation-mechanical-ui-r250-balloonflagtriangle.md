# 机械设计域能力复刻第 250 轮 lane 记录（`balloonflagtriangle`，2026-12-28）

分支 `solidworks/r250-balloonflagtriangle`（基于 main `6d55afe90`，含前 249 轮全部工作）。
本文件是子智能体 lane 的实现与测试设计记录；**本轮 lane 未运行任何 cargo / npm / tsc /
门禁 / 截图命令，所有验证均为 NOT RUN**，由主控在工作树运行后回填结果。

## 1. 目标与几何（读源码确认）

`BALLOON` 的 `SHAPE` 选项新增 `FLAG_TRIANGLE`（官方 shape 名称 `Flag - Triangle`，向右指的三角旗）：

- 顶点（逆时针，闭合 3 条纸面 `LINE`）：
  `(x−R, y−R) → (x+R, y) → (x−R, y+R) → 闭合`，`R = 5 mm`；
  中心 `(35, 200)` 时为 `(30,195) → (40,200) → (30,205) → (30,195)`。
- `outline_vertices(FlagTriangle)` 返回 3 个顶点；`push_balloon_polygon` 逐边写 `AcDbLine`
  （layer 0、`SpaceId::Paper(layout)`、draw_order 810、按顶点序分配 id），随后写居中
  `AcDbText`（height 3.0、item 十进制、draw_order 810），行为与既有形状一致。
  对象数：无 leader 4（3 LINE + 1 TEXT）；有 leader 7（+ leader LINE 811 + 两段 V 箭头 812/813）。
- `balloon_rim`：`Flag | FlagTriangle` 均走 `polygon_ray_rim(&outline_vertices(shape,x,y), ...)`
  逐边求交（`t = cross(A−O,E)/cross(U,E)`、`s = cross(A−O,U)/cross(U,E)`，跳过平行边，
  `t > 1e-12` 且 `s ∈ [−1e-12, 1+1e-12]`，取最小正 `t`）；FlagTriangle 非正多边形，
  不使用 `sides`/`vertex_offset` 正多边形公式（`balloon_rim` 中对应 `unreachable!()` 分支
  已并列 `FlagTriangle`，所有 `match` 保持穷尽）。
- 精确 rim 例（center `(35,200)`，`R=5`，由 `polygon_ray_rim` 计算）：
  - 方向 `(1,0)`（target `(80,200)`）→ 尖点 `(40,200)`，reach 5；
  - 方向 `(−1,0)`（target `(0,200)`）→ 左边中点 `(30,200)`；
  - 方向 `(0,1)`（target `(35,260)`）→ 上斜边 `(35,202.5)`；
  - 方向 `(0,−1)`（target `(35,140)`）→ 下斜边 `(35,197.5)`；
  - target `(75,220)`（斜率 0.5）→ `(37.5,201.25)`；
  - target `(55,220)`（45° 方向）→ `(35 + 5/3, 200 + 5/3) = (36.6667, 201.6667)`；
  - target `(55,240)`（斜率 2）→ `(36,202)`；
  - target `(75,180)`（斜率 −0.5）→ `(37.5,198.75)`；
  - target `(15,180)`（225° 方向）→ 顶点 `(30,195)`。
- 诊断仍 1 条 `drawing.balloon_created`，非 Circle 模板沿用既有
  `BALLOON: wrote item {item} as a 5 mm paper {shape} outline at ({x} , {y})[ with a leader line and V arrow to ({tx} , {ty})]; ...`，
  新增 `{shape}` = `flag_triangle`（`as_token()`）。
- `SHAPE FLAG_TRIANGLE` 与既有形状同样支持 `LEADER`/无 `LEADER`（任意顺序，各至多一次）；
  `TOKEN` 含下划线但 `split_whitespace` 保持单 token，`from_token` 大小写不敏感接受
  `FLAG_TRIANGLE`/`flag_triangle`/混合大小写；`SHAPE CIRCLE` 等同默认，Circle 几何/消息/对象数逐字不变。
- `BalloonShape` 无 serde/持久化派生（仅 IPC 枚举），新增变体不影响 `.ymodel` minor/schema。

## 2. 改动文件

| 文件 | 行数 | 改动 |
|---|---|---|
| `crates/cad-app/src/command_payload/symbols.rs` | 155→162 | `BalloonShape` 加 `FlagTriangle`（文档：right-pointing flag triangle，顶点 `(x−R,y−R)/(x+R,y)/(x−R,y+R)`）；`as_token` 返回 `"flag_triangle"`；`from_token` 大小写不敏感接受 `FLAG_TRIANGLE`；语法文档列表扩 8 项。 |
| `crates/cad-app/src/app_drawing_symbols_balloon.rs` | 270→279 | 模块注释补三角旗；`outline_vertices` 加 FlagTriangle 3 顶点；`balloon_rim` 条件改为 `Flag | FlagTriangle` 均走 `polygon_ray_rim`；`sides`/`vertex_offset`/`unreachable!` 分支并列 `FlagTriangle` 保持穷尽；既有形状分支/公式逐字不变。 |
| `crates/cad-app/src/app_drawing_symbols.rs` | 954 | 仅 `draw_balloon` 文档注释补 flag triangle；行数不变，Circle/多边形分支无需改动。 |
| `crates/cad-ui-core/src/session/drawing_arguments/symbols_argument.rs` | 305 | 模块/函数文档与 `drawing.balloon_argument` 拒绝文案列表加 `FLAG_TRIANGLE`（解析仍走 `from_token` 自动接受；`split_whitespace` 保持下划线 token 完整）。 |
| `crates/cad-ui-core/i18n/zh-CN.json` | — | 新增 `drawing.balloon.shape.flag_triangle` = `三角旗形`；键总数 11098→**11099**。 |
| `crates/cad-ui-core/i18n/en.json` | — | 新增 `drawing.balloon.shape.flag_triangle` = `Flag - Triangle`；键总数 11098→**11099**。 |
| `apps/desktop-ui/src/commands/argument-extras-grammar.ts` | 501→502 | `BALLOON_SHAPES` 加 `'FLAG_TRIANGLE'`；注释 7→8 项与完整列表。 |
| `apps/desktop-ui/src/domains/drawing/symbols.ts` | 253 | `BALLOON_SHAPES` 加 `'FLAG_TRIANGLE'`；`BalloonShape` 联合自动扩展；注释 7→8。 |
| `apps/desktop-ui/src/domains/drawing/SymbolsPanel.tsx` | 331→332 | `BALLOON_SHAPE_OPTIONS` 加 `{ token:'FLAG_TRIANGLE', labelKey:'drawing.balloon.shape.flag_triangle' }`（select 8 项）；头部注释语法列表更新。 |
| `AGENTS.md` | — | `BALLOON` 句语法列表补 `FLAG_TRIANGLE`；补“SHAPE 共 8 项”、三角旗形 3 条 LINE 顶点/闭合/向右指/R=5 与逐边精确求交说明。 |
| `docs/validation-mechanical-ui-r250-balloonflagtriangle.md` | 本文件 | 本轮 lane 记录（NOT RUN）。 |

测试改动：

| 文件 | 行数 | 改动 |
|---|---|---|
| `crates/cad-ui-core/src/session/tests/tests_commands/drawing_symbol_arguments.rs` | 390→396 | 两处拒绝文案断言含 `[SHAPE CIRCLE\|SQUARE\|TRIANGLE\|HEXAGON\|DIAMOND\|FLAG\|PENTAGON\|FLAG_TRIANGLE]`；接受矩阵 +5（`SHAPE FLAG_TRIANGLE`、`shape flag_triangle`、`Shape FlAg_TrIaNgLe`、LEADER+SHAPE FLAG_TRIANGLE、SHAPE FLAG_TRIANGLE+LEADER）；拒绝矩阵 +1 重复 `SHAPE FLAG_TRIANGLE SHAPE FLAG_TRIANGLE`；既有 `SHAPE OCTAGON` 等拒绝保持。 |
| `crates/cad-app/src/tests/drawing/balloon_shape.rs` | 615→738 | 模块注释列表扩 8；新增 `flag_triangle_balloon_writes_three_closed_edges_and_centered_text`（3 顶点闭合/4 对象/消息/undo）；新增 `flag_triangle_leaders_start_at_the_exact_outline_rim`（9 例精确 rim，7 对象、811/812/813、消息、undo）；拒绝矩阵加 FlagTriangle 中心与 3 个 rim；Circle 测试加 `from_token("FLAG_TRIANGLE"|"flag_triangle")` 与 `as_token()`。测试数 11→13。 |
| `apps/desktop-ui/test/drawing-symbols-panel.test.ts` | 740→744 | 测试名 seven→eight；helper 输出加 `FLAG_TRIANGLE`（含小写 `flag_triangle`+leader）；非法形状加 `FLAG_TRIANGLES`（保留 `OCTAGON` 等）；面板键列表 +`drawing.balloon.shape.flag_triangle`；双语文案期望映射 +`['三角旗形','Flag - Triangle']`；`zhKeys.length` 8→9；`BALLOON_SHAPES` 期望 7→8 项；提示语 all seven→all eight outlines。 |
| `apps/desktop-ui/test/drawing-domain.test.ts` | 385→392 | BALLOON 语法矩阵 +5 接受（`SHAPE FLAG_TRIANGLE`、小写、混合大小写、LEADER 两顺序）；+2 拒绝（重复 `SHAPE FLAG_TRIANGLE`、`SHAPE FLAG_TRIANGLES`）；既有 `SHAPE OCTAGON` 拒绝保持。 |
| `apps/desktop-ui/test/pending-copy.test.ts` | 89 | `TOTAL_KEYS` 11098→11099；测试名 11098→11099。 |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts` | 275 | 测试名与 2 处键数 11098→11099。 |
| `apps/desktop-ui/test/detail-scale.test.ts` | 181 | 测试名与 2 处键数 11098→11099。 |
| `apps/desktop-ui/test/revision-table-export.test.ts` | 133 | 2 处键数 11098→11099。 |
| `apps/desktop-ui/test/table-list-exports.test.ts` | 156 | 2 处键数 11098→11099。 |

无新命令 ID/参数/payload 字段/schema/minor/诊断码/插件/依赖/i18n 键外 UI 写路径；
不触碰 998/999/989/992/954/957/900/859 边缘文件（`app_drawing_symbols.rs` 保持 954 行）；
`balloon_shape.rs` 738 行 ≤1000。

## 3. 旧测试同步（旧 → 新）

1. `crates/cad-ui-core/src/session/tests/tests_commands/drawing_symbol_arguments.rs`：
   - 两处 `BALLOON takes <item> <x> <y> [LEADER <tx> <ty>] [SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON|DIAMOND|FLAG|PENTAGON]`
     → 末尾加 `|FLAG_TRIANGLE`；
   - 接受矩阵 +5 项、拒绝矩阵 +1 项（重复 `SHAPE FLAG_TRIANGLE`）；原 `SHAPE OCTAGON`、重复
     `SHAPE PENTAGON SHAPE PENTAGON` 等断言未改。
2. `crates/cad-app/src/tests/drawing/balloon_shape.rs`：
   - 模块注释 `...|PENTAGON]` → `...|PENTAGON|FLAG_TRIANGLE]`（注释）；
   - 无旧断言被放宽；`polygon_leader_targets_on_the_centre_or_rim_are_refused_without_writing`
     的 case 矩阵 +4（FlagTriangle 中心 1、rim 3），`circle_shape_...` 的 token 断言 +3。
3. 前端 `drawing-symbols-panel.test.ts`：测试名 `one of seven` → `one of eight`；
   `zhKeys.length` 8→9；`BALLOON_SHAPES` 期望 7→8 项；`all seven outlines` → `all eight outlines`；
   非法形状清单新增 `FLAG_TRIANGLES`（原 `OCTAGON`/`DIAMONDS`/`FLAGGY` 保持）；其余旧断言未改。
4. 前端 `drawing-domain.test.ts`：矩阵 +5 接受 / +2 拒绝；原 `SHAPE OCTAGON` 等拒绝保留。
5. 5 个 i18n 总数测试：`11098` → `11099`（`pending-copy` 的 `TOTAL_KEYS` 与测试名、
   `detail-ellipse-panel`、`detail-scale`、`revision-table-export`、`table-list-exports`）。

未放宽任何既有断言；Circle/既有方形/三角形/六边形/菱形/旗形/五边形的几何、rim、消息与对象数断言未改。

## 4. 新测试矩阵（预期，待主控运行确认）

Rust `cad-app`（`balloon_shape.rs`）：

- `flag_triangle_balloon_writes_three_closed_edges_and_centered_text`：无 leader、item 7、
  center (35,200)，outcome 4 对象；前 3 行为 `AcDbLine`（layer 0、Paper(1)、draw_order 810），
  端点依次 `(30,195)→(40,200)→(30,205)→(30,195)`；第 4 行为 `AcDbText`，文本 `7`、中心
  (35,200)、height 3.0；诊断 `drawing.balloon_created` 文案
  `BALLOON: wrote item 7 as a 5 mm paper flag_triangle outline at (35 , 200); leaders, associative BOM links and a symbol library are NOT IMPLEMENTED`；
  revision +1；一次 Undo 后纸面符号带归零。
- `flag_triangle_leaders_start_at_the_exact_outline_rim`（9 例，均 7 对象、leader LINE 811、
  两箭头 812/813、起点精确 rim、终点 target、消息含 `mm paper flag_triangle outline` 与
  `with a leader line and V arrow to`、Undo 清理）：
  `[80,200]→(40,200)`；`[0,200]→(30,200)`；`[35,260]→(35,202.5)`；
  `[35,140]→(35,197.5)`；`[75,220]→(37.5,201.25)`；`[55,220]→(35+5/3,200+5/3)`；
  `[55,240]→(36,202)`；`[75,180]→(37.5,198.75)`；`[15,180]→(30,195)`。
- `polygon_leader_targets_on_the_centre_or_rim_are_refused_without_writing` 新增：
  FlagTriangle + centre (35,200) → `drawing.symbol_position` 含 `centre`；
  FlagTriangle + `(40,200)` / `(30,200)` / `(35,202.5)` → 含 `rim`；零写入/修订不变/符号带 0。
- `circle_shape_keeps_the_default_circle_geometry_and_message`：
  `from_token("FLAG_TRIANGLE")`/`from_token("flag_triangle")` = `Some(FlagTriangle)`，
  `FlagTriangle.as_token() == "flag_triangle"`；Circle/默认不变。
- 既有 Square/Triangle/Hexagon/Diamond/Flag/Pentagon/Circle 用例保持原断言（回归）。

Rust `cad-ui-core`（`drawing_symbol_arguments.rs`）：

- 接受（到空 session 的 `drawing.no_sheet`/`drawing.missing_layer` 门）：
  `3 35 200 SHAPE FLAG_TRIANGLE`、`3 35 200 shape flag_triangle`、`3 35 200 Shape FlAg_TrIaNgLe`、
  `3 35 200 LEADER 80 220 SHAPE FLAG_TRIANGLE`、`3 35 200 SHAPE FLAG_TRIANGLE LEADER 80 220`。
- 拒绝（`drawing.balloon_argument` 且消息含 8 形状语法）：
  `3 35 200 SHAPE FLAG_TRIANGLE SHAPE FLAG_TRIANGLE`、既有 `SHAPE OCTAGON`、`SHAPE`/重复/
  `DIAMONDS`/`FLAGGY`/多余 token/非法 LEADER 矩阵。
- 两处旧语法列表断言已扩 8 项（未放宽）。

前端：

- `drawing-symbols-panel.test.ts`：
  - `balloonCommand(1,35,200,'','','FLAG_TRIANGLE') === 'BALLOON 1 35 200 SHAPE FLAG_TRIANGLE'`；
  - `balloonCommand('7','35','200',' 80.5 ','-12.25','flag_triangle') === 'BALLOON 7 35 200 LEADER 80.5 -12.25 SHAPE FLAG_TRIANGLE'`；
  - `OCTAGON`、`FLAG_TRIANGLES` 与空串/CIRCLE SQUARE/SHAPE/DIAMONDS/FLAGGY → `null`；
  - 面板源扫描含新 labelKey；双语文案含 `三角旗形`/`Flag - Triangle`；
    `drawing.balloon.shape*` 键数 9；`BALLOON_SHAPES` 顺序 8 项。
- `drawing-domain.test.ts`：小写/混合大小写 `FLAG_TRIANGLE` 接受，LEADER 两种顺序接受；
  重复 `SHAPE FLAG_TRIANGLE`、未知 `SHAPE FLAG_TRIANGLES`/`SHAPE OCTAGON` 拒绝。
- i18n 总数 5 处测试：键数 11099，zh/en 键集一致（`pending-copy` 全键集排序相等）。

## 5. 主控验证命令（NOT RUN）

```bash
cargo test -p cad-app --lib balloon --locked
cargo test -p cad-ui-core --lib balloon_argument --locked
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-architecture.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
```

## 6. 边界与风险点

- 仅静态纸张轮廓：不关联 BOM、无符号库、无关联更新；与既有形状一致。
- 三角旗形是简单凸三角形（3 条直线边），`polygon_ray_rim` 逐边求交即可；中心位于轮廓内
  （(35,200) 在 x=35 处 y 范围 197.5..202.5），射线的最近正交点唯一；对角线顶点方向
  （如 225°→(30,195)）两相邻边同 `t`，取任一均得同一点，测试容差 1e-9。
- `balloon_rim` 中 FlagTriangle 不进正多边形 `sides`/`vertex_offset` 分支（其 `unreachable!()`
  已并列 FlagTriangle），编译期穷尽；`balloon_message` 泛型分支用 `as_token()` 输出
  `flag_triangle`。
- `from_token` 以完整字符串 `eq_ignore_ascii_case("FLAG_TRIANGLE")` 匹配，`FLAG` 不会误吞下划线
  token；`split_whitespace` 不拆分下划线。
- `BalloonShape` 不参与 serde/持久化；无 `FORMAT_MINOR`/schema 变化。
- `app_drawing_symbols.rs` 改的仅文档注释且行数保持 954；Exhaustive `match` 仅有 Circle 特判与
  通配 `shape =>`，FlagTriangle 自动走 `push_balloon_polygon` 与消息通配分支。
- 未运行任何构建/测试/截图；上述“预期”需主控实际运行确认，尤其 `symbols_argument.rs`
  长错误文案行经 `cargo fmt` 后的换行与测试字符串是否保持匹配（本 lane 已按原样单行修改，
  若 fmt 重排字符串内容不变）。
- 未新增命令 ID（保持 36/100）、能力计数/`.ymodel` minor（保持 98）不变；无新插件/依赖。

## 主控验证（2026-12-29）

- `cargo fmt --all -- --check` 通过（lane 已 rustfmt）；`cargo check -p cad-app -p cad-ui-core --all-targets --locked` 通过。
- `cargo test -p cad-app --lib balloon` 18 passed；`cad-ui-core --lib balloon_argument` 2 passed；`cad-app --lib` 5453 / 3 ignored；`cad-ui-core --lib` 1612 / 1 ignored；10-crate clippy、fmt、`npm test` 6761 passed、`npm run build` OK、门禁（i18n 11099、file-size 7496、architecture 42）通过。
