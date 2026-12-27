# 验证记录：机械设计域第 179 轮 — `DETAILVIEW` 弧段本身完全在边界内即复制为精确 ARC（lane `detailarcexact`）

分支：`solidworks/r179-detailarcexact`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r179-detailarcexact`，基于 main `ef034b024`，
含第 178 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：只编辑了文件，所有验证由主控统一运行。
运行事实全部 **NOT VERIFIED**。无 schema/minor、无新命令 ID、无新诊断码（沿用
`drawing.detail_created` / `drawing.detail_approx` / `drawing.detail_empty`）、无 i18n/前端/插件/依赖改动。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/app_drawing_detail_curves.rs`（341 → 513 行） | 新增 `ARC_SAMPLE_MIN = 16`、`arc_fully_inside(center, radius, start, sweep, boundary) -> bool`、`visit_congruent(lo, hi, base, period, visit)`、`arc_inside_samples(sweep)`；`Copies::add` 的 `SemanticGeometry::Arc` 分支改用 `arc_fully_inside`（CIRCLE 仍用 `circle_fully_inside`）；命中 exact 逻辑不变（`exact.push(geometry.clone())` 返回，不采样、不增 `curves`、不出 `drawing.detail_approx`）；未命中仍走原 64 弦/弧采样裁剪/`curves` 计数路径；模块文档、`Copies.exact`/`add` 文档、`circle_fully_inside` 文档同步（整圆判定仅用于 CIRCLE，ARC 用弧段判定、整圈回退整圆） |
| `crates/cad-app/src/tests/drawing/detail_arc_inside.rs`（新增，675 行，9 个 `#[test]`）+ `crates/cad-app/src/tests/drawing/mod.rs`（注册 `mod detail_arc_inside;`） | 见 §3 |
| `crates/cad-app/src/tests/drawing/detail_exact_curves.rs` | 仅模块头注释同步（CIRCLE 整圆 / ARC 弧段），断言逐字未改（既有夹具结果不变，见 §4） |
| `AGENTS.md`（DETAILVIEW 句一行） | “整圆完全位于边界内的 CIRCLE/ARC 直接复制为精确实体” → “圆或整段圆弧完全位于边界内的 CIRCLE/ARC 直接复制为精确实体（弧按弧段判定，圆按整圆；椭圆/多边形边界按弧采样保守判定）”，其余逐字保持 |
| `docs/validation-mechanical-ui-r179-detailarcexact.md`（新增） | 本记录 |

未改 `app_drawing_detail.rs`（仍 991 行 ≤1000）；未改 `app_drawing_detail_poly.rs`/`app_drawing_detail_ellipse.rs`。
`app_drawing_detail_curves.rs` 513 行、新测试 675 行（均 ≤1000）。无 `part<数字>` 命名、无 `enum`/`namespace`/参数属性、新诊断文案为英文（仅复用既有码）。

## 2. 弧段判定规则（`arc_fully_inside`）

前置（与原 `add` 跳过条件一致）：中心 `x/y` 与半径必须有限且半径 `> 0`；`start`/`sweep` 有限；`|sweep| <= 1e-9` 视为退化 → `false`（原行为：上游 `add` 已跳过，函数内再次守卫）。
整圈阈值：`|sweep| >= TAU - 1e-9`（与 `arc_segments` 的“整圈”阈值逐字一致）→ 直接 `circle_fully_inside(center, radius, boundary)`（整圆判定）。
否则：`start = start.rem_euclid(TAU)`（仅判定内部归一化，不改实体保存的 start/sweep），`end = start + sweep`，参数区间 `[lo, hi] = [min(start,end), max(start,end)]`（负 sweep 与跨 0 弧均在同一闭区间上处理）。
余量 `M = INSIDE_MARGIN = 1e-6`（与 r174 一致）。

| 边界 | 判定 | 精确/保守 |
|---|---|---|
| `Circle { center: bc, radius: R }` | `R` 非有限 → false；`limit = R - M`；`limit < 0` 或 `limit²` 非有限 → false；在候选角求弧上点到 `bc` 的最大距离平方：弧两端 `start`/`end`，以及所有落在 `[lo, hi]` 的 `φ + 2πk`（`φ = atan2(c.y - bc.y, c.x - bc.x)`，`|c - bc| == 0` 时跳过该候选，端点已给最大距离 `r`）；要求 `max_dist² <= limit²` | **精确**（最大值只可能出现在端点或最远方向 `t ≡ φ`） |
| `Rect { min, max }` | 在候选角求 `x(t)=cx+r cos t`、`y(t)=cy+r sin t` 的 min/max：弧两端，以及落在 `[lo, hi]` 的 `0 + πk`（cos 极值）与 `π/2 + πk`（sin 极值）；要求 `max_x <= max.x - M && min_x >= min.x + M && max_y <= max.y - M && min_y >= min.y + M` | **精确**（极值只可能出现在端点或这些角） |
| `Ellipse { center, rx, ry, angle }` | 先整圆快路径 `circle_fully_inside` → true；否则沿用 r174 的椭圆参数校验（ec/rx/ry/angle 有限、rx/ry > 0，否则 false），在弧上采样（含两端）`n = max(16, ceil(|sweep|/TAU * 128))` 点，逐点逆旋转/缩放 `u=(dx cos+dy sin)/rx`、`v=(-dx sin+dy cos)/ry`，全部 `u²+v² <= 1 - M` | **保守采样**（宁 false 不误 true；在两条采样点之间穿出的极短凸起可能漏判，与 r174 整圆采样同级理论边界） |
| `Poly { vertices }` | 先整圆快路径 `circle_fully_inside` → true；否则同样本密度逐点要求 `point_strictly_inside`（严格内部，触边/穿边/顶点触边 → false） | **保守采样**（严格内部，凹多边形自然成立） |

`visit_congruent(lo, hi, base, period, visit)`：`angle = lo + (base - lo).rem_euclid(period)`，`while angle <= hi { visit(angle); angle += period; }`（区间短于一个整圈，最多访问 2–3 个候选角）。跨 0 弧（如 `start=5.5, sweep=1.5`，区间 `[5.5, 7.0]`，含 `2π`）与负 sweep（如 `start=3π/2, sweep=-π`，区间 `[π/2, 3π/2]`）均在 `[lo, hi]` 上找候选；`Circle` 边界的 `t=2π` 与 `Rect` 边界的 `t=2π`（cos 极值）都会被 `visit_congruent` 命中。

`Copies::add` 分派：`Arc` 分支 `if arc_fully_inside(center, *radius, *start, *sweep, boundary)` → `exact.push(geometry.clone())` 返回；`Circle` 分支仍 `circle_fully_inside(center, *radius, boundary)`；其余不变。`
exact_entity` 未改（`AcDbArc`/`AcDbCircle`，保留原 center/normal/radius/start/sweep）。

## 3. 新测试夹具与数值（`detail_arc_inside.rs`，9 项）

helper 复制 `detail_exact_curves.rs`：`base_builder`（layer 0）、`model_circle/model_arc/model_point`（normal +Z，point z=0）、`execute`、`detail_circle/detail_rect/detail_poly/detail_ellipse`（`CommandPayload::DetailView(...)`）、`detail_layer`/`detail_lines`/`approx_message`；新增 `exact_arc`（按 layer 找 center/radius/start/sweep 精确匹配的 ARC 并返回实体，缺省 panic `exact ARC copy at ...`）、`arc_entities`（detail 层 Arc 计数）、`exact_arc_normals`、`ellipse_detail_case`、`ONE_APPROXIMATED_CURVE` 文案常量。

| 测试 | 夹具/数值 | 断言 |
|---|---|---|
| ① `circle_boundary_copies_an_arc_inside_even_when_its_full_circle_leaves` | 边界圆 (0,0) R=10；ARC center (8,0) r=5 `start=π/2, sweep=π`（左半圆，max 距原点 `sqrt(89)≈9.434 < 10`，整圆最远 13 > 10；r174 整圆判定 false） | detail 层无 LINE；精确 ARC（type_key `AcDbArc`、layer、space `Model`、draw_order 8000、center (8,0)、radius 5、start/sweep 原样、normal (0,0,1)）；诊断仅 `drawing.detail_created`，`(3 rows)`，无 `drawing.detail_approx` |
| ② `circle_boundary_keeps_an_arc_that_leaves_the_boundary_as_chords` | 同圆右半 `start=-π/2, sweep=π`（最右 (13,0) > 10） | detail 层 LINE 非空且所有端点 `x²+y² <= 100+1e-6`；detail 层 Arc 数 0；`approx_message == "DETAILVIEW: copied 1 CIRCLE/ARC curve(s) as clipped line-segment approximations"` |
| ③ `rect_boundary_copies_the_inside_half_arc_and_approximates_the_crossing_half` | 矩形 [−10,10]²；左半 `(8,0) r=5 start=π/2 sweep=π`（x∈[3,8]、y∈[−5,5] 全内；整圆 x 到 13 > 10）→ 精确；右半 `start=-π/2 sweep=π` → 穿矩形 | 左半：`detail_lines` 恰 4 条（仅边界），精确 ARC draw_order 8000，rows `(6 rows)`，无 approx；右半：LINE > 4 且端点落 `[-10-1e-6, 10+1e-6]²`，Arc 数 0，approx 1 圈 |
| ④ `ellipse_boundaries_copy_an_inside_arc_exactly_for_axis_aligned_and_rotated_forms` | 椭圆 (0,0) rx=20 ry=10，`angle_deg` ∈ {0, 30}；弧中心 = 长轴方向 16 处，r=5，半圆朝椭圆中心：0° → center (16,0) `start=π/2, sweep=π`；30° → center `(16cos30°, 16sin30°)` `start=30°+90°=120°, sweep=π`。局部坐标弧上 `u²+v²` 最大 `0.89 <= 1-1e-6`，整圆最远 `(21,0)` → `(21/20)²=1.1025 > 1`（整圆快路径 false） | 无 LINE；精确 ARC（type_key/layer/space/draw_order 8000）；诊断仅 `detail_created`，`(3 rows)`，无 approx |
| ⑤ `ellipse_boundaries_keep_a_crossing_arc_as_chords` | 同上 0°/30°，弧取反半圆（`start+π, sweep=π`，含局部 `t=0` → 整圆最远点） | LINE 非空，端点 `u²+v² <= 1+1e-6`（两角度各自逆旋转）；Arc 数 0；approx 1 圈 |
| ⑥ `polygon_boundary_copies_a_contained_arc_and_approximates_touching_or_crossing_ones` | 方形 [−10,10]²；左半弧 center (cx,0) r=5 `start=π/2 sweep=π`；`(cx, expect_exact)` ∈ {(8, true), (10, false), (12, false)}：cx=8 弧 x∈[3,8] 严格内、整圆 x 到 13 在外；cx=10 端点 (10,±5) 触 x=10 边（`point_strictly_inside` false）；cx=12 弧穿 x=10 | 精确：LINE 恰 4、精确 ARC draw_order 8000、`(6 rows)`、无 approx；触/穿：LINE > 4、端点 `point_in_or_on_polygon`、Arc 数 0、approx 1 圈 |
| ⑦ `full_turn_arcs_keep_the_whole_circle_decision` | 边界圆 (0,0) R=10；ARC `(0,0) r=4 start=0 sweep=TAU`（整圆内）→ 精确；ARC `(8,0) r=4 start=0 sweep=TAU`（整圆最远 12 > 10）→ 近似 | 内：无 LINE、精确 ARC（保留 sweep=TAU，type_key `AcDbArc`）、无 approx；外：LINE 非空且端点 r ≤ 10、Arc 数 0、approx 1 圈 |
| ⑧ `negative_sweeps_and_arcs_crossing_angle_zero_are_judged_on_their_interval` | (a) 负 sweep 内：边界圆 R=10，ARC `(8,0) r=5 start=3π/2 sweep=-π` → 精确；(b) 负 sweep 外：`start=π/2 sweep=-π`（右半到 13）→ 近似；(c) 跨 0 内：矩形 x∈[4,13.5] y∈[−4,4]，ARC `(8,0) r=5 start=5.5 sweep=1.5`（区间 [5.5, 7.0] 跨 2π；弧 x∈[~11.543,13]、y∈[~−3.527,~3.285]，整圆 x∈[3,13]/y∈[−5,5] 不满足）→ 精确；(d) 跨 0 外：同弧对边界圆 R=10（含 t=2π → (13,0)）→ 近似 | (a) 无 LINE、精确 ARC 保留 `start=3π/2, sweep=-π`、无 approx；(b) LINE 非空、Arc 数 0、approx 1 圈；(c) LINE 恰 4（仅边界）、精确 ARC 保留 `start=5.5, sweep=1.5`、无 approx；(d) LINE 非空、Arc 数 0、approx 1 圈 |
| ⑨ `mixed_detail_orders_exact_and_approximated_arcs_and_counts_only_approximated_ones` | 边界圆 (0,0) R=10；模型实体按序：CIRCLE (0,0) r=3（精确）、ARC `(8,0) r=5 start=π/2 sweep=π`（精确）、ARC `(8,0) r=5 start=-π/2 sweep=π`（近似，32 弦裁剪）、POINT (1,1) | `lines.len() > 1`（实测推导 4 条裁剪段）；无序断言：精确 CIRCLE draw_order `8000+lines+1`、精确 ARC `+2`、边界 CIRCLE `+3`、`DETAIL A` 标签 `+4`（point 占 `+0`）；`detail_created` rows = `lines + 1 + 2 + 1 + 1`；诊断恰 2：`detail_created` + `detail_approx`，approx 文案为 1 圈；detail 层 Arc 数恰 1（仅内半弧精确） |

## 4. 旧测试同步（旧→新）

- **无需改断言的既有弧用例**（grep 核对全部 detail 测试文件与集成测试）：
  - `src/tests/drawing/detail_exact_curves.rs`：② `circle_boundary_copies_a_wholly_inside_arc_exactly` 的 ARC (1,2) r=3 `start=0.5 sweep=1.2`（`sqrt(5)+3 ≈ 5.236 <= 10−M`）新判定仍 **精确**（旧→新：精确→精确）；⑨ mixed 的 ARC `(8,0) r=4 start=0 sweep=π/2` 最大值在 t=0 为 12 > 10，弧本身穿边界，新判定仍 **近似**（旧→新：近似→近似）；行数/顺序/approx 计数断言不变（文件仅模块头注释同步）。
  - `src/tests/drawing/detail_curves.rs`：ARC `(4,0) r=6 start=0 sweep=π/2` 弧最远 t=0 距圆心 10 > 8，仍近似（3 条裁剪段，旧→新：近似→近似）；ARC `(20,0) r=5` 全在外仍 0 副本、不计 `curves`。
  - `tests/drawing_detail_view.rs`（保存/重开）：夹具 ARC `(50,30) r=5 start=0 sweep=π/2` 整圆在 r=15 边界内（5 ≤ 15−M），新判定仍 **精确**；lines=1、精确 CIRCLE/ARC 字段断言不变。
  - `detail.rs`、`detail_rect.rs`、`detail_poly.rs`、`detail_ellipse.rs`、`detail_ellipse_rotated.rs`、`detail_source_filter.rs`、`multisheet.rs`、`sheet_view_region.rs`：grep 无 `SemanticGeometry::Arc` 夹具，结果不变。
- 无其它文件依赖 `drawing.detail_approx` 计数或 detail rows 中的弧：只有上述文件含 detail 弧夹具；若隐藏夹具存在“弧在边界内但整圆不在”的用例，会由近似变为精确（rows/approx 计数随之变化），本 lane 未发现此类夹具，需主控跑测试后确认。
- `detail_exact_curves.rs` 模块头注释：旧“an ARC uses its full circle, so an arc inside the boundary whose circle is not stays approximated” → 新“CIRCLE 整圆 / ARC 弧段（r179）”。

## 5. 主控验证命令（本 lane 未运行）

```text
cargo test -p cad-app --lib detail --locked
cargo test -p cad-app --test drawing_detail_view --locked
cargo test -p cad-app --lib drawing --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

## 6. 风险点

- **Ellipse/Poly 采样保守性的理论边界**：弧上采样 `max(16, ceil(|sweep|/TAU * 128))` 点 + 余量 `1e-6`；若弧在两条采样点之间穿出椭圆/多边形极短凸起，可能被误判为在内（与 r174 整圆 128 点采样同级；Poly 另有 `point_on_segment` 1e-9 级容差）。按 lane 规格采用“保守但宁 false 不误 true 的采样近似”；需要严格解析判定时可后续替换。
- **Circle/Rect 精确判定的浮点**：候选角通过 `visit_congruent` 在归一化 `[lo, hi]`（短于一个整圈）里找 `base + k·period`；端点比较使用 `M = 1e-6`，贴边/余量内仍判 false（保守）。`start.rem_euclid(TAU)` 仅用于判定；原实体 start/sweep 原样保留，与采样（`arc_segments` 使用 ds.start 原值）在极端大角度下可能有 `~1e-16` 级角度差，被 `1e-6` 余量覆盖。
- **Circle 边界 `limit²` 溢出守卫**：`R` 极大（`>~1.3e154`）时 `limit²` 非有限 → 返回 false（保守）。
- **`full_turn` 阈值**：沿用 `TAU - 1e-9`（与 `arc_segments` 一致）；`sweep = TAU - 5e-9` 这类近整圈仍走弧段判定（区间略短于一整圈，合法）；`sweep` 超过一整圈直接整圆判定。
- **既有测试计数**：所有既有弧夹具结果不变（§4）；如主控跑全量发现其它隐含依赖旧“整圆条件”的 detail 弧计数断言，按新事实同步（弧在边界内但整圆不在 → 精确 ARC、行数增加、approx 计数减 1）。
- **未运行编译/测试/rustfmt**：新测试文件与 `app_drawing_detail_curves.rs` 的格式（如 `exact_arc` 的 match 臂、长行换行）可能被 rustfmt 重排；clippy 可能提示 `exact_arc` 参数数量/闭包写法等，需要主控确认或 `cargo fmt --all` 修正。逻辑与断言意图已按上述数值手工核对。
