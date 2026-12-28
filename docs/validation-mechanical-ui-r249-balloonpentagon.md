# 机械设计域能力复刻第 249 轮 lane 记录（`balloonpentagon`，2026-12-28）

分支 `solidworks/r249-balloonpentagon`（基于 main `354f6cbf8`，含前 248 轮全部工作）。
本文件是子智能体 lane 的实现与测试设计记录；**本轮 lane 未运行任何 cargo / npm / tsc /
门禁 / 截图命令，所有验证均为 NOT RUN**，由主控在工作树运行后回填结果。

## 1. 目标与几何（读源码确认）

`BALLOON` 的 `SHAPE` 选项新增 `PENTAGON`（正五边形、尖顶向上、顶点在半径 5 mm 圆上）：

- 顶点（逆时针，闭合 5 条纸面 `LINE`）：
  `(x, y+R)`（90°）→ `(x+R·cos162°, y+R·sin162°)`（162°）→
  `(x+R·cos234°, y+R·sin234°)`（234°）→ `(x+R·cos306°, y+R·sin306°)`（306°）→
  `(x+R·cos18°, y+R·sin18°)`（18°），`R = 5 mm`。
- `outline_vertices(Pentagon)` 使用 `first = π/2`、`step = 2π/5`，`k = 0..5` 逐点
  `(x + R·cos(first + k·step), y + R·sin(first + k·step))`；`push_balloon_polygon` 逐边写
  `AcDbLine`（layer 0、`SpaceId::Paper(layout)`、draw_order 810、按顶点序分配 id），
  随后写居中 `AcDbText`（height 3.0、item 十进制、draw_order 810），行为与既有正多边形一致。
  对象数：无 leader 6（5 LINE + 1 TEXT）；有 leader 9（+ leader LINE 811 + 两段 V 箭头 812/813）。
- `balloon_rim` 复用既有多边形精确公式：`sides = 5`、`vertex_offset = π/2`（首顶点 90°），
  边法向 `φ = π/2 + (2k+1)·π/5`，最近法向
  `k = round((θ − π/2 − π/5) / (2π/5))`，`reach = R·cos(π/5) / cos(wrap(θ − φ))`；
  顶点处射线仍落在顶点（如 90° → `(x, y+R)`），恒定半径外接圆与 outline_vertices 一致。
- 诊断仍 1 条 `drawing.balloon_created`，非 Circle 模板沿用既有
  `BALLOON: wrote item {item} as a 5 mm paper {shape} outline at ({x} , {y})[ with a leader line and V arrow to ({tx} , {ty})]; ...`，
  新增 `{shape}` = `pentagon`。
- `SHAPE PENTAGON` 与既有形状同样支持 `LEADER`/无 `LEADER`（任意顺序，各至多一次）；
  `SHAPE CIRCLE` 等同默认，Circle 几何/消息/对象数逐字不变。
- `BalloonShape` 无 serde/持久化派生（仅 IPC 枚举），新增变体不影响 `.ymodel` minor/schema。

## 2. 改动文件

| 文件 | 行数 | 改动 |
|---|---|---|
| `crates/cad-app/src/command_payload/symbols.rs` | 150→155 | `BalloonShape` 加 `Pentagon`（文档：regular pentagon point up, vertices 90°/162°/234°/306°/18°）；`as_token` 返回 `"pentagon"`；`from_token` 大小写不敏感接受 `PENTAGON`；语法文档列表扩 7 项。 |
| `crates/cad-app/src/app_drawing_symbols_balloon.rs` | 254→270 | 模块注释补五边形；`outline_vertices` 加 Pentagon（首角 π/2、步长 2π/5、5 点）；`balloon_rim` 正多边形表加 `sides=5`、`vertex_offset=π/2`；既有形状分支/公式逐字不变。 |
| `crates/cad-app/src/app_drawing_symbols.rs` | 954 | 仅 `draw_balloon` 文档注释补 pentagon；Circle/多边形分支无需改动。 |
| `crates/cad-ui-core/src/session/drawing_arguments/symbols_argument.rs` | 305 | 模块/函数文档与 `drawing.balloon_argument` 拒绝对话列表加 `PENTAGON`（解析仍走 `from_token` 自动接受）。 |
| `crates/cad-ui-core/i18n/zh-CN.json` | — | 新增 `drawing.balloon.shape.pentagon` = `五边形`；键总数 11097→**11098**。 |
| `crates/cad-ui-core/i18n/en.json` | — | 新增 `drawing.balloon.shape.pentagon` = `Pentagon`；键总数 11097→**11098**。 |
| `apps/desktop-ui/src/commands/argument-extras-grammar.ts` | 493→501 | `BALLOON_SHAPES` 加 `'PENTAGON'`；注释 6→7 项与完整列表。 |
| `apps/desktop-ui/src/domains/drawing/symbols.ts` | 253 | `BALLOON_SHAPES` 加 `'PENTAGON'`；`BalloonShape` 联合自动扩展；注释 6→7。 |
| `apps/desktop-ui/src/domains/drawing/SymbolsPanel.tsx` | 330→331 | `BALLOON_SHAPE_OPTIONS` 加 `{ token:'PENTAGON', labelKey:'drawing.balloon.shape.pentagon' }`（select 7 项）；头部注释语法列表更新。 |
| `AGENTS.md` | — | `BALLOON` 句语法列表补 `PENTAGON`；补五边形 5 条 LINE 顶点顺序/角度/尖顶向上/半径 5 mm 说明。 |
| `docs/validation-mechanical-ui-r249-balloonpentagon.md` | 本文件 | 本轮 lane 记录（NOT RUN）。 |

测试改动：

| 文件 | 行数 | 改动 |
|---|---|---|
| `crates/cad-ui-core/src/session/tests/tests_commands/drawing_symbol_arguments.rs` | 384→390 | 两处拒绝文案断言含 `[SHAPE CIRCLE\|SQUARE\|TRIANGLE\|HEXAGON\|DIAMOND\|FLAG\|PENTAGON]`；接受矩阵 +5（`SHAPE PENTAGON`、`shape pentagon`、`Shape PeNtAgOn`、LEADER+SHAPE PENTAGON/SHAPE PENTAGON+LEADER）；原拒绝 `SHAPE PENTAGON` 移除（现已接受）→ 新增拒绝 `SHAPE OCTAGON` 与重复 `SHAPE PENTAGON SHAPE PENTAGON`。 |
| `crates/cad-app/src/tests/drawing/balloon_shape.rs` | 552→615 | 模块注释列表扩 7；新增 `pentagon_balloon_writes_five_closed_edges_and_centered_text`（5 顶点/5 条闭合 LINE+居中 TEXT/消息/undo）；`polygon_leaders_start_at_the_exact_outline_rim` 加 3 例 Pentagon（向上顶点、162° 顶点、正右方向边中点 `(35+5·cos(π/5)/cos(π/10), 200)`，对象数 9、811/812/813、消息）；拒绝矩阵加 Pentagon 中心与 `(35,205)` 顶点 rim；Circle 测试的 `from_token("pentagon")` 旧断言 `None` → `Some(Pentagon)`，并加 `PENTAGON` 大小写与 `as_token()`。测试数 10→11。 |
| `apps/desktop-ui/test/drawing-symbols-panel.test.ts` | 736→740 | 测试名 six→seven；helper 输出加 `PENTAGON`（含小写 `pentagon`+leader）；非法形状 `PENTAGON`→`OCTAGON`；面板键列表 +`drawing.balloon.shape.pentagon`；双语文案期望映射 +`['五边形','Pentagon']`；`zhKeys.length` 7→8；`BALLOON_SHAPES` 期望 6→7 项；提示语 six→seven outlines。 |
| `apps/desktop-ui/test/drawing-domain.test.ts` | 379→385 | BALLOON 语法矩阵：原 `SHAPE PENTAGON` false → true；+4 接受（`shape pentagon`、`Shape PeNtAgOn`、LEADER+SHAPE PENTAGON 两顺序）；+2 拒绝（`SHAPE OCTAGON`、重复 `SHAPE PENTAGON SHAPE PENTAGON`）。 |
| `apps/desktop-ui/test/pending-copy.test.ts` | 89 | `TOTAL_KEYS` 11097→11098；测试名 11097→11098。 |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts` | 275 | 测试名与 2 处键数 11097→11098。 |
| `apps/desktop-ui/test/detail-scale.test.ts` | 181 | 测试名与 2 处键数 11097→11098。 |
| `apps/desktop-ui/test/revision-table-export.test.ts` | 133 | 2 处键数 11097→11098。 |
| `apps/desktop-ui/test/table-list-exports.test.ts` | 156 | 2 处键数 11097→11098。 |

无新命令 ID/参数/payload 字段/schema/minor/诊断码/插件/依赖/i18n 键外 UI 写路径；
不触碰 998/999/989/992/954/957/900/859 边缘文件。

## 3. 旧测试同步（旧 → 新）

1. `crates/cad-app/src/tests/drawing/balloon_shape.rs`：`from_token("pentagon")` 断言
   `None` → `Some(crate::BalloonShape::Pentagon)`。
2. `crates/cad-ui-core/src/session/tests/tests_commands/drawing_symbol_arguments.rs`：
   - 两处 `BALLOON takes <item> <x> <y> [LEADER <tx> <ty>] [SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON|DIAMOND|FLAG]`
     → 末尾加 `|PENTAGON`；
   - 拒绝清单中的 `"3 35 200 SHAPE PENTAGON"` 移到接受清单（并新增 `shape pentagon`、
     `Shape PeNtAgOn`、两种 LEADER 顺序），拒绝清单改以 `SHAPE OCTAGON` 与重复 PENTAGON 覆盖。
3. 前端 `drawing-symbols-panel.test.ts`：`'a balloon line can name one of six …'` →
   `… one of seven …`；非法形状清单 `'PENTAGON'` → `'OCTAGON'`；键列表/期望映射/键数 7→8；
   `BALLOON_SHAPES` 期望 6→7 项；"all six outlines" → "all seven outlines"。
4. 前端 `drawing-domain.test.ts`：`balloon('3 35 200 SHAPE PENTAGON')` `false` → `true`。
5. 5 个 i18n 总数测试：`11097` → `11098`（`pending-copy` 的 `TOTAL_KEYS` 与测试名、
   `detail-ellipse-panel`、`detail-scale`、`revision-table-export`、`table-list-exports`）。

未放宽任何既有断言；Circle/既有方形/三角形/六边形/菱形/旗形的几何、rim、消息与对象数断言未改。

## 4. 新测试矩阵（预期，待主控运行确认）

Rust `cad-app`（`balloon_shape.rs`）：

- `pentagon_balloon_writes_five_closed_edges_and_centered_text`：无 leader、item 7、
  center (35,200)，outcome 6 对象；前 5 行为 `AcDbLine`（layer 0、Paper(1)、draw_order 810），
  端点依次为 90°/162°/234°/306°/18° 顶点且最后一条闭合回首点；第 6 行为 `AcDbText`，
  文本 `7`、中心 (35,200)、height 3.0；诊断 `drawing.balloon_created` 文案
  `BALLOON: wrote item 7 as a 5 mm paper pentagon outline at (35 , 200); leaders, associative BOM links and a symbol library are NOT IMPLEMENTED`；
  revision +1；一次 Undo 后纸面符号带归零。
- `polygon_leaders_start_at_the_exact_outline_rim` 新增：
  - Pentagon + target (35,260) → rim `(35,205)`（向上顶点），9 对象；
  - Pentagon + target 沿 162° 方向距离 10 → rim 为 162° 顶点，9 对象；
  - Pentagon + target (80,200) → rim `(35 + 5·cos(π/5)/cos(π/10), 200)`
    （= 35 + 5·cos36°/cos18° ≈ 39.253254…），9 对象；
  - 均校验 leader LINE draw_order 811、两箭头 812/813 起点为 rim、终点为 target、
    消息含 `mm paper pentagon outline` 与 `with a leader line and V arrow to`，Undo 清理。
- `polygon_leader_targets_on_the_centre_or_rim_are_refused_without_writing` 新增：
  Pentagon + centre (35,200) → `drawing.symbol_position` 含 `centre`；
  Pentagon + (35,205)（顶点 rim）→ 含 `rim`；零写入/修订不变/符号带 0。
- `circle_shape_keeps_the_default_circle_geometry_and_message`：原 token 断言更新后，
  `from_token("pentagon")`/`from_token("PENTAGON")` 均为 `Some(Pentagon)`，
  `Pentagon.as_token() == "pentagon"`。
- 既有 Square/Triangle/Hexagon/Diamond/Flag/Circle 用例保持原断言（回归）。

Rust `cad-ui-core`（`drawing_symbol_arguments.rs`）：

- 接受（到空 session 的 `drawing.no_sheet`/`drawing.missing_layer` 门）：
  `3 35 200 SHAPE PENTAGON`、`3 35 200 shape pentagon`、`3 35 200 Shape PeNtAgOn`、
  `3 35 200 LEADER 80 220 SHAPE PENTAGON`、`3 35 200 SHAPE PENTAGON LEADER 80 220`。
- 拒绝（`drawing.balloon_argument` 且消息含 7 形状语法）：
  `3 35 200 SHAPE OCTAGON`、`3 35 200 SHAPE PENTAGON SHAPE PENTAGON`，以及既有
  `SHAPE`/重复/`DIAMONDS`/`FLAGGY`/多余 token/非法 LEADER 矩阵。
- 两处旧语法列表断言已扩 7 项（未放宽）。

前端：

- `drawing-symbols-panel.test.ts`：
  - `balloonCommand(1,35,200,'','','PENTAGON') === 'BALLOON 1 35 200 SHAPE PENTAGON'`；
  - `balloonCommand('7','35','200',' 80.5 ','-12.25','pentagon') === 'BALLOON 7 35 200 LEADER 80.5 -12.25 SHAPE PENTAGON'`；
  - `OCTAGON` 与空串/CIRCLE SQUARE/SHAPE/DIAMONDS/FLAGGY → `null`；
  - 面板源扫描含新 labelKey；双语文案含 `五边形`/`Pentagon`；
    `drawing.balloon.shape*` 键数 8；`BALLOON_SHAPES` 顺序 7 项。
- `drawing-domain.test.ts`：小写/混合大小写 `PENTAGON` 接受，LEADER 两种顺序接受；
  重复 `SHAPE PENTAGON`、未知 `SHAPE OCTAGON` 拒绝。
- i18n 总数 5 处测试：键数 11098，zh/en 键集一致（`pending-copy` 全键集排序相等）。

## 5. 主控验证命令（NOT RUN）

```bash
cargo test -p cad-app --lib balloon
cargo test -p cad-ui-core --lib balloon_argument
cargo test -p cad-ui-core --lib symbols
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings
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
- 五边形顶点由浮点三角函数生成（`cos`/`sin`），与既有手工根式形状相比存在末位舍入差；
  测试用同一公式 + 1e-9 容差，rim 精确公式与 outline 顶点角度一致。
- `balloon_rim` 在方向恰好平分两相邻边法向（如 90° 顶点方向）时 `round(-0.5) = -1`
  （Rust round half away from zero），两侧法向给出相同 `reach = R`，结果与顶点一致。
- `BalloonShape` 不参与 serde/持久化；无 `FORMAT_MINOR`/schema 变化。
- `app_drawing_symbols.rs` 改的仅文档注释，Exhaustive `match` 仅有 Circle 特判与通配
  `shape =>`，Pentagon 自动走 `push_balloon_polygon` 与消息通配分支。
- 未运行任何构建/测试/截图；上述“预期”需主控实际运行确认，尤其 `symbols_argument.rs`
  长错误文案行经 `cargo fmt` 后的换行与测试字符串是否保持匹配（本 lane 已按原样单行修改，
  若 fmt 重排字符串内容不变）。

## 主控验证（2026-12-29）

- `cargo fmt --all -- --check` 通过（lane 已 rustfmt）；`cargo check -p cad-app -p cad-ui-core --all-targets --locked` 通过。
- `cargo test -p cad-app --lib balloon` 16 passed；`cad-ui-core --lib balloon_argument` 2 passed；`cad-app --lib` 5451 / 3 ignored；`cad-ui-core --lib` 1612 / 1 ignored；10-crate clippy、fmt、`npm test` 6761 passed、`npm run build` OK、门禁（i18n 11098、file-size 7496、architecture 42）通过。
