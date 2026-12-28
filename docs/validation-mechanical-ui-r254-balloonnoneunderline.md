# 机械设计域能力复刻第 254 轮 lane 记录（`balloonnoneunderline`，2026-12-28）

分支 `solidworks/r254-balloonnoneunderline`（基于 main `e0ee19a8e`，含前 253 轮全部工作）。
本文件是子智能体 lane 的实现与测试设计记录；**本轮 lane 未运行任何 cargo / npm / tsc /
门禁 / 截图命令，所有验证均为 NOT RUN**，由主控在工作树运行后回填结果。

## 1. 目标与几何（读源码确认）

`BALLOON` 的 `SHAPE` 选项新增 `NONE`（官方 `None`）与 `UNDERLINE`（官方 `Underline`），
同时把 `draw_balloon` 的形状写入 match 抽到 `app_drawing_symbols_balloon.rs` 的
`write_balloon_shape` helper，使 `app_drawing_symbols.rs` 从 995 行降到 948 行（≤950）。

- `BalloonShape::None`（token `none`）、`BalloonShape::Underline`（token `underline`）；
  `from_token` 大小写不敏感（`NONE`/`none`/`NoNe`、`UNDERLINE`/`underline`/`UnDeRlInE`），
  `NONES`/`UNDERLINES`/`UNDERLINED`/`NONE_`/`NO_NE`/`UNDER_LINE` 为 `None`；`Default` 仍 `Circle`。
- 文本外接框（不可见，仅用于 leader rim；同 `None`/`Underline`）：
  `half_w = max(1.0, digits × 3.0 × 0.7 / 2 + 1.0)`，`half_h = 3.0 / 2 + 1.0 = 2.5`，
  `digits = item` 十进制位数；框顶点 `(x−half_w,y−half_h)→(x+half_w,y−half_h)→
  (x+half_w,y+half_h)→(x−half_w,y+half_h)`。例：item=7 → `half_w=2.05`，右边界
  `x=37.05`；item=42 → 3.1；item=123 → 4.15；item=1000 → 5.2。
- **None**：无边框，只写居中 TEXT（item 十进制文本，position `(x, y)`、Center/Middle、
  height 3.0 mm、layer 0/Paper/draw_order 810）；无 leader 1 个对象，有 leader 4 个对象
  （TEXT + 811 leader LINE + 812/813 两段 V 箭头）。
- **Underline**：写一条文本下方水平下划线 LINE
  `(x−half_w, y−half_h)→(x+half_w, y−half_h)`，再写居中 TEXT（顺序钉为 **LINE→TEXT**，
  与其它轮廓形状“形状行在前、文字最后”一致；两者 layer 0/Paper/draw_order 810）；
  item=7 时下划线 `(32.95,197.5)→(37.05,197.5)`；无 leader 2 个对象，有 leader 5 个对象
  （+811/812/813）。
- leader rim：`balloon_rim` 新增 `item: u32` 参数，`None`/`Underline` 走文本框四顶点
  `polygon_ray_rim` 逐边求交取最近正交点；`balloon_leader_rim` 新增 `item: u32` 参数，
  既有形状忽略 item。示例（item=7，中心 `(35,200)`）：目标 `(80,200)` → `(37.05,200)`；
  `(35,260)` → `(35,202.5)`；`(40,205)`（45° 方向）→ `(37.05,202.05)`；
  `(39.1,205)`（框角方向）→ `(37.05,202.5)`；`(80,220)` →
  `(37.05, 200 + 2.05×20/45)`。
- 诊断仍 1 条 `drawing.balloon_created`；`None`/`Underline` 使用专门英文消息（不叫 outline）：
  - None 无 leader：`BALLOON: wrote item {item} as a 3 mm paper none text at ({x} , {y}); leaders, associative BOM links and a symbol library are NOT IMPLEMENTED`
  - None 有 leader：`BALLOON: wrote item {item} as a 3 mm paper none text at ({x} , {y}) with a leader line and V arrow to ({tx} , {ty}); associative BOM links and a symbol library are NOT IMPLEMENTED`
  - Underline 无 leader：`BALLOON: wrote item {item} as a 3 mm paper underline text and its underline at ({x} , {y}); leaders, associative BOM links and a symbol library are NOT IMPLEMENTED`
  - Underline 有 leader：`BALLOON: wrote item {item} as a 3 mm paper underline text and its underline at ({x} , {y}) with a leader line and V arrow to ({tx} , {ty}); associative BOM links and a symbol library are NOT IMPLEMENTED`
- `SHAPE CIRCLE` 默认与其它 11 种既有形状的几何、对象顺序/数量、消息、诊断逐字保持；
  `BalloonShape` 无 serde/持久化派生；无新命令 ID/schema/minor/插件/依赖。

## 2. 重构拆分位置与行数

- `crates/cad-app/src/app_drawing_symbols_balloon.rs`（342→486）：
  - 新增 `text_box_half_extents(item) -> (f64, f64)`（pub(crate)）与私有
    `text_box_vertices(x, y, item)`；新增常量 `TEXT_BOX_PADDING=1.0`、
    `TEXT_DIGIT_WIDTH_FACTOR=0.7`、`TEXT_BOX_MIN_HALF_WIDTH=1.0`。
  - 新增 `pub(crate) fn write_balloon_shape(candidate, layout, entities, shape, item, x, y)`，
    完整承接原 `draw_balloon` 的形状 match：Circle、CircularSplitLine、SquareSplitLine、
    None、Underline、以及 `shape =>` 多边形/polygon+text 分支；每个分支的 entity id 分配
    顺序与原实现一致（Circle：圆 id→文字 id；CircularSplitLine：圆→线→文字；
    SquareSplitLine：5 轮廓/分割线 id→文字；Underline：下划线 id→文字；None：文字 id；
    其余多边形：轮廓 id→文字）。返回 `()`（无失败路径，按现有 helper 风格）。
  - `outline_vertices` 将 `None`/`Underline` 并入返回空的形状；
    `balloon_rim(shape, x, y, item, ux, uy)` 与
    `balloon_leader_rim(shape, x, y, item, tx, ty)` 的既有形状分支不改。
  - `balloon_message` 在通用 `(shape, ...)` 兜底臂之前新增 4 个 None/Underline 精确消息臂
    （其中 `{height}` = `SYMBOL_TEXT_HEIGHT` = 3.0）。
- `crates/cad-app/src/app_drawing_symbols.rs`（995→948）：
  - `SYMBOL_ORDER`、`SYMBOL_TEXT_HEIGHT`、`circle`、`line`、`centered_text` 改
    `pub(crate)` 供 balloon 模块复用；`line` 保持单行（100 列），`centered_text` 多行签名。
  - 导入改为 `use crate::app_drawing_symbols_balloon::{balloon_leader_rim, balloon_message, write_balloon_shape};`
    （移除不再使用的 `push_balloon_polygon`/`push_square_split_line`/`BALLOON_RADIUS`）。
  - `draw_balloon` 保留 payload/sheet/坐标/item/文档/层校验、`balloon_leader_rim` 计算
    （传入 `input.item`）、`write_balloon_shape` 调用、leader push、commit、诊断；
    移除约 60 行形状 match。
- `crates/cad-ui-core/src/session/drawing_arguments/symbols_argument.rs`（305 行）：
  模块/函数文档与 `drawing.balloon_argument` 拒绝文案 13 项（末加 `|NONE|UNDERLINE`）；
  解析仍走 `BalloonShape::from_token` 自动接受。
- `crates/cad-app/src/command_payload/symbols.rs`（184→202）：枚举加 `None`/`Underline`，
  `as_token` 返回 `"none"`/`"underline"`，`from_token` 大小写不敏感接受，语法文档列表 13 项。

## 3. 改动文件（行数）

| 文件 | 行数 | 改动 |
|---|---|---|
| `crates/cad-app/src/command_payload/symbols.rs` | 184→202 | `BalloonShape` 加 `None`/`Underline` 与文档；`as_token`/`from_token`；语法列表 13 项。 |
| `crates/cad-app/src/app_drawing_symbols_balloon.rs` | 342→486 | 文本外接框 helper、`write_balloon_shape`、`balloon_rim`/`balloon_leader_rim` 加 `item`、4 条 None/Underline 消息。 |
| `crates/cad-app/src/app_drawing_symbols.rs` | 995→948 | 抽走形状 match；helper 可见性改 `pub(crate)`；`draw_balloon` 传 `item`。 |
| `crates/cad-app/src/tests/drawing/balloon_none_underline.rs` | 新增 601 | 新测试文件（10 个测试，见第 5 节）。 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 708→709 | 注册 `mod balloon_none_underline;`。 |
| `crates/cad-ui-core/src/session/drawing_arguments/symbols_argument.rs` | 305 | 文档与拒绝文案 13 项。 |
| `crates/cad-ui-core/src/session/tests/tests_commands/drawing_symbol_arguments.rs` | 419→434 | 两处拒绝文案 +`|NONE|UNDERLINE`；接受 +10；拒绝 +5。 |
| `crates/cad-ui-core/i18n/zh-CN.json` | — | 新增 `drawing.balloon.shape.none`=`无`、`drawing.balloon.shape.underline`=`下划线`；键总数 11102→**11104**。 |
| `crates/cad-ui-core/i18n/en.json` | — | 新增 `drawing.balloon.shape.none`=`None`、`drawing.balloon.shape.underline`=`Underline`；键总数 11102→**11104**。 |
| `apps/desktop-ui/src/commands/argument-extras-grammar.ts` | 505→507 | `BALLOON_SHAPES` 加 `NONE`/`UNDERLINE`；注释 11→13 项与完整列表。 |
| `apps/desktop-ui/src/domains/drawing/symbols.ts` | 253 | `BALLOON_SHAPES` 加 `NONE`/`UNDERLINE`；注释“十三个 static balloon style tokens”。 |
| `apps/desktop-ui/src/domains/drawing/SymbolsPanel.tsx` | 335→337 | `BALLOON_SHAPE_OPTIONS` 加 `NONE`/`UNDERLINE` 两项（select 13 项）；头部注释语法列表更新。 |
| `apps/desktop-ui/test/drawing-symbols-panel.test.ts` | 756→764 | 见第 4 节。 |
| `apps/desktop-ui/test/drawing-domain.test.ts` | 415→431 | BALLOON 语法矩阵 +10 接受、+6 拒绝。 |
| `apps/desktop-ui/test/pending-copy.test.ts` | — | `TOTAL_KEYS` 与测试名 11102→11104。 |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts` | — | 测试名与 2 处键数 11102→11104。 |
| `apps/desktop-ui/test/detail-scale.test.ts` | — | 测试名与 2 处键数 11102→11104。 |
| `apps/desktop-ui/test/revision-table-export.test.ts` | — | 2 处键数 11102→11104。 |
| `apps/desktop-ui/test/table-list-exports.test.ts` | — | 2 处键数 11102→11104。 |
| `AGENTS.md` | 569→572 | `BALLOON` 语法列表补 `|NONE|UNDERLINE`；`SHAPE` 共 13 项；补 None/Underline 几何、文本外接框公式与对象数；rim 句并入“文本外接框逐边求交”。 |
| `docs/validation-mechanical-ui-r254-balloonnoneunderline.md` | 本文件 | 本轮 lane 记录（NOT RUN）。 |

无新命令 ID/参数/payload 字段/schema/minor/诊断码/插件/依赖；不触碰 998/999/989/992/954/975/957/900/859/968 边缘文件（`balloon_shape.rs` 968 行未改、`balloon_square_split.rs` 308 行未改）。

## 4. 旧测试同步（旧 → 新）

1. `crates/cad-ui-core/src/session/tests/tests_commands/drawing_symbol_arguments.rs`（419→434）：
   - 两处 `...CIRCULAR_SPLIT_LINE|BOX|SQUARE_SPLIT_LINE]` → `...CIRCULAR_SPLIT_LINE|BOX|SQUARE_SPLIT_LINE|NONE|UNDERLINE]`；
   - 接受矩阵 +10：NONE 5 条（大写、小写、混合、LEADER 前置、LEADER 后置）+
     UNDERLINE 5 条（同款）；
   - 拒绝矩阵 +5：重复 `SHAPE NONE SHAPE NONE`、`SHAPE NONES`、
     重复 `SHAPE UNDERLINE SHAPE UNDERLINE`、`SHAPE UNDERLINES`、`SHAPE UNDERLINED`；
     旧断言保持。
2. `apps/desktop-ui/test/drawing-symbols-panel.test.ts`（756→764）：
   - 测试名 `one of eleven static paper outline shapes` → `one of thirteen static paper shapes`；
   - helper 输出 +4：`NONE` 无 leader、`UNDERLINE` 无 leader、小写 `none`+leader、小写 `underline`+leader；
   - 非法形状清单 +`NONES`/`UNDERLINES`（保留 `OCTAGON`/`BOXS`/`BOXES` 等）；
   - 面板键列表 +`drawing.balloon.shape.none`/`drawing.balloon.shape.underline`；
   - 双语文案期望映射 +`['无','None']`、`['下划线','Underline']`；
   - `zhKeys.length` 12→14；`BALLOON_SHAPES` 期望 11→13 项；
     提示语 `all eleven outlines` → `all thirteen styles`。
3. `apps/desktop-ui/test/drawing-domain.test.ts`（415→431）：BALLOON 语法矩阵 +10 接受
   （NONE/UNDERLINE 大写、小写、混合、LEADER 两顺序）、+6 拒绝（两个重复、`NONES`、
   `UNDERLINES`、`UNDERLINED`、`SHAPE NONE SHAPE UNDERLINE`）；既有断言保持。
4. i18n 总数（11102→**11104**）：
   - `pending-copy.test.ts`：`TOTAL_KEYS` 与测试名 11102→11104；
   - `detail-ellipse-panel.test.ts`：测试名与 2 处键数 11102→11104；
   - `detail-scale.test.ts`：测试名与 2 处键数 11102→11104；
   - `revision-table-export.test.ts`：2 处键数 11102→11104；
   - `table-list-exports.test.ts`：2 处键数 11102→11104。
5. `balloon_shape.rs` 与 `balloon_square_split.rs` **未改**：grep 确认没有测试直接调用
   `balloon_rim`/`balloon_leader_rim`/`outline_vertices`/`balloon_message`；只有
   `app_drawing_symbols.rs` 调用 `balloon_leader_rim`，已同步传入 `input.item`。

## 5. 新测试矩阵（`balloon_none_underline.rs`，10 个测试）

1. `none_balloon_writes_only_the_centered_item_text`：中心 `(35,200)`、item 7、无 leader；
   1 个对象（TEXT 居中、height 3.0、Center/Middle、layer 0/Paper/810）；精确消息
   `...as a 3 mm paper none text at (35 , 200); leaders, ...`；revision+1；undo 移除。
2. `none_leaders_start_on_the_text_box_rim`：7 个方向（右 → `(37.05,200)`、上 → `(35,202.5)`、
   左 → `(32.95,200)`、下 → `(35,197.5)`、45° → `(37.05,202.05)`、框角 → `(37.05,202.5)`、
   任意方向 → `(37.05, 200+2.05×20/45)`）；每例 4 对象（TEXT+811/812/813）、起点精确 rim、
   终点 target、消息含 none+leader、undo。
3. `none_leader_message_is_exact_for_the_rightward_target`：右向目标 `(80,200)` 精确 leader 消息。
4. `underline_balloon_writes_underline_line_then_centered_text`：无 leader 2 对象，顺序钉为
   LINE→TEXT；LINE `(32.95,197.5)→(37.05,197.5)`、layer 0/Paper/810；TEXT 居中 "7" height 3.0；
   精确消息 `...as a 3 mm paper underline text and its underline at (35 , 200); leaders, ...`；
   revision+1；undo 移除 2 对象。
5. `underline_leaders_start_on_the_text_box_rim`：右/上/45°/框角四方向；每例 5 对象
   （LINE+TEXT+811/812/813）、leader 起点 rim、终点 target、消息含 underline+leader、undo。
6. `underline_leader_message_is_exact_for_the_rightward_target`：右向目标精确 leader 消息。
7. `multi_digit_items_size_the_text_box_by_decimal_digits`：item 7/42/123/1000 →
   `half_w` 2.05/3.1/4.15/5.2；None leader 起点 `(35+half_w,200)` 与消息；
   Underline 下划线 `(35−half_w,197.5)→(35+half_w,197.5)`；逐例 undo。
8. `none_and_underline_tokens_round_trip_and_default_stays_circle`：from_token 大写/小写/
   混合、as_token、未知词 `NONES`/`NONE_`/`NO_NE`/`UNDERLINES`/`UNDERLINED`/`UNDER_LINE`
   为 `None`、`Default` 仍 `Circle`。
9. `none_and_underline_leaders_on_the_centre_or_rim_are_refused_without_writing`：两形状 ×
   中心/左右上下 rim/框角 rim 均按 `drawing.symbol_position` 拒绝（含 `centre`/`rim` 文案），
   零写入、revision 不变。
10. `none_and_underline_keep_the_sheet_item_and_layer_gates`：item 0→`drawing.balloon_item`；
    NaN/inf 坐标与 NaN leader→`drawing.symbol_position`；Model 空间→`drawing.no_sheet`；
    无 layer 0 图纸→`drawing.missing_layer`；零写入。

## 6. 主控验证命令（本轮全部 NOT RUN）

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

## 7. 风险点

- `balloon_rim`/`balloon_leader_rim` 签名加了 `item: u32`（既有形状忽略）；grep 确认仓库内
  只有 `app_drawing_symbols.rs` 一处 `balloon_leader_rim` 调用已同步，旧测试没有直接调用。
- **测试设计纠偏**：任务描述中的“45° 到框角”不成立——文本框是 2.05×2.5 的矩形，45° 射线
  先命中右边界（`(37.05,202.05)`），框角方向是 `(2.05,2.5)`（测试用目标 `(39.1,205)`）。
  两条方向都分别断言。
- None/Underline 无 leader 只写 1/2 个对象；有 leader 写 4/5 个（811/812/813 顺序不变）。
  Underline 的 LINE→TEXT 顺序已钉在测试里；若后续要与 TEXT→LINE 对齐需同步改 `write_balloon_shape`
  与 `balloon_none_underline.rs`。
- `write_balloon_shape` 返回 `()`（无失败路径）；`app_drawing_symbols.rs` 现在 948 行（目标 ≤950）；
  `app_drawing_symbols_balloon.rs` 486 行、新测试文件 601 行，均 <1000。
- 新测试文件复制了 `balloon_shape.rs` 的私有 helper 并另加 `assert_centered_text`（断言
  Center/Middle 对齐与 3 mm 高度）；`balloon_shape.rs`/`balloon_square_split.rs` 保持原样。
- 所有前端测试按 13 项形状 / 14 个 shape i18n 键（含父键）与 11104 总键数更新；
  若主控此前轮次有额外键数变动需以实际文件为准。
- 未运行任何编译/测试，Rust 语法与 TS 可剥离语法仅按静态阅读确认；由主控运行验证。

## 主控验证（2026-12-29）

- `cargo fmt --all` 格式化 `app_drawing_symbols.rs`/`app_drawing_symbols_balloon.rs`/`balloon_none_underline.rs`；`cargo fmt --all -- --check` 通过。
- `cargo test -p cad-app --lib balloon` 36 passed、`cad-ui-core --lib balloon_argument` 2、`cad-app --lib` 5471 / 3 ignored、`cad-ui-core --lib` 1612 / 1 ignored、10-crate clippy、fmt、`npm test` 6761、`npm run build` OK、门禁（i18n 11104、file-size 7498、architecture 42）通过。
