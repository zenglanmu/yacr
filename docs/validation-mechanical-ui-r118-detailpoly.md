# 第 118 轮 lane `detailpoly`：`DETAILVIEW POLY x1 y1 x2 y2 …` 验证记录

分支：`solidworks/r118-detailpoly`（基于 main `1821d6f8e`，含第 117 轮全部工作）。
本 lane 只编辑源码、测试与文档；**未运行**任何 `cargo test`/`cargo build`/`cargo check`、
`npm test`/`npm run build`/`npx tsc` 或截图命令。所有编译与测试验证由主控完成，状态 **NOT RUN**。

## 1. 交付内容

`DETAILVIEW POLY x1 y1 x2 y2 … xN yN` 新增任意**简单多边形**边界的局部视图；`DETAILVIEW cx cy r`
（圆）与 `DETAILVIEW RECT x1 y1 x2 y2`（矩形）行为、校验码/文案、实体数量/顺序/坐标逐字不变。
本 lane 不修改前端、i18n、`detail_panel.hint`、hole/assembly/sheet_format/参数/约束。

### 1.1 语法解析（`crates/cad-ui-core/src/session/drawing_arguments/`）

- 新增 `detail_poly_argument.rs`（`mod detail_poly_argument;` 注册于 `drawing_arguments.rs`）：
  `parse_detail_poly_argument(words, text) -> Result<DetailViewInput, String>`。
- `drawtitle_argument.rs::parse_detailview_argument` 在 `RECT` 分支之前识别首词（`eq_ignore_ascii_case("POLY")`）
  并转交新 helper；`RECT` 与圆形分支未改。
- 语法：`DETAILVIEW POLY x1 y1 x2 y2 … xN yN`，`POLY` 大小写不敏感；后跟**偶数个、至少 6 个**
  有限模型数值（≥3 个顶点，按输入顺序闭合为 `v[n-1]→v[0]`）。多顶点合法（无上限）。
- 拒绝（全部在 parser，`drawing.detail_argument:` 前缀）：
  - `POLY` 后无参、少于 6 个数、奇数个数、非数 token、`NaN`/`inf`、多余非数 token；
  - 消息统一：`drawing.detail_argument: DETAILVIEW POLY takes an even list of at least six finite
    model values (x1 y1 x2 y2 ...); got {text}`。
- `DETAILVIEW 1 2 3` 与 `DETAILVIEW RECT …` 的既有语法/拒绝文案逐字不变；`DETAILVIEW 1 2 3 4 5`
  仍走圆形分支拒绝。

### 1.2 payload 结构（`crates/cad-app/src/app_drawing_detail.rs`）

- `DetailViewInput` 加变体（同时去掉 `Copy` derive，改为 `Debug, Clone, PartialEq`；命令层
  `CommandPayload::DetailView(input) => input.clone()`）：
  ```rust
  pub enum DetailViewInput {
      Circle { center: [f64; 2], radius: f64 },
      Rect { min: [f64; 2], max: [f64; 2] },
      Poly { vertices: Vec<[f64; 2]> },
  }
  ```
  顶点类型与 `Rect` 的 `min/max` 同空间/同类型（模型 XY，`[f64; 2]`）。
- `CommandPayload::DetailView` 变体名、`command_payload.rs`（**保持 1000 行，未改**）不变。
- 错 payload 文案更新为 `DETAILVIEW takes a DetailViewInput circle, rect or poly payload`
  （仅 `drawing.detail_payload` 路径；既有测试未断言旧文案）。
- 其他 `DetailViewInput` 构造点（`detail.rs`/`detail_rect.rs`/`multisheet.rs`/
  `sheet_view_region.rs`/`crates/cad-app/tests/drawing_detail_view.rs`）只构造 `Circle`/`Rect`，
  无 exhaustive match，未改。

### 1.3 命令层校验（`crates/cad-app/src/app_drawing_detail.rs` + `app_drawing_detail_poly.rs`）

校验顺序：payload → 活动 paper sheet → 形状参数（含 `drawing.detail_poly`）→ 图纸存在 →
至少一个视口 → 视口数 < 3 → 裁剪非空 → 模型 bounds。所有校验在 `next_transaction_id`/分配 id
之前，失败零写入。

| 条件 | 码 | 备注 |
|---|---|---|
| 无活动 paper layout / layout 不存在 | `drawing.no_sheet` | 与圆/矩形一致 |
| 无已有视图 | `drawing.no_view` | 与圆/矩形一致 |
| 已有 3 个视口 | `drawing.detail_limit` | 与圆/矩形一致 |
| 圆形中心/半径 | `drawing.detail_center` / `drawing.detail_radius` | 逐字不变 |
| 矩形坐标/退化 | `drawing.detail_rect` | 逐字不变 |
| 多边形非法（见 1.4） | **`drawing.detail_poly`** | 消息 `drawing.detail_poly: the detail boundary is not a simple polygon (<reason>)` |
| 裁剪结果为空 | `drawing.detail_empty` | 圆/矩形原文案逐字不变；多边形 `the detail polygon contains no model LINE/POLYLINE geometry` |
| 模型无 bounds | `drawing.empty_model` | 与圆/矩形一致 |

多边形**不要求**落在模型 bounds 内（与矩形哲学一致）；只要裁剪结果非空即可。整体在模型外 →
`drawing.detail_empty`。

### 1.4 简单多边形校验（`app_drawing_detail_poly.rs::validate_polygon`）

按序检查（payload 直达也防）：

1. 顶点数 < 3 → `fewer than three vertices`；
2. 任一坐标非有限（`NaN`/`inf`；payload 直达）→ `non-finite coordinates`；
3. 任意边（含闭合边 `v[n-1]→v[0]`）相邻顶点距离 ≤ `1e-9`（坐标差平方 ≤ `1e-18`）→
   `repeated adjacent vertices`；
4. shoelace 有向面积绝对值/2 ≤ `1e-9`（或非有限）→ `zero area (collinear or degenerate)`；
5. 相邻边退化：在共享顶点 `cur` 处，`u = prev - cur`、`v = next - cur`；若 `u×v ≈ 0`
   （相对容差 `1e-12`）且 `u·v > 0`（同向，即折返/重叠超过共享端点）→
   `adjacent edges overlap or fold back`；反向共线（180° 直边）合法；
6. 自相交：任意两条**非相邻**边（`i` 与 `j`，`j >= i+2`；边 `0` 与边 `n-1` 相邻、跳过）若闭线段
   相交（真交叉，或任一端点落在对方线段上含共线重叠）→ `self-intersection between non-adjacent
   edges`。

交点/方向判定使用相对容差（`1e-12 * (|a|*|b| + 1)`）的缩放叉积；端点落在段上用 `1e-9` bbox 容差。
`drawing.detail_poly` 消息为 `the detail boundary is not a simple polygon (<上述 reason>)`。

### 1.5 裁剪算法（`app_drawing_detail_poly.rs::clip_to_polygon`）

与圆/矩形同一哲学：只处理模型空间（`SpaceId::Model`）的 `LINE` 与 `POLYLINE`；`POLYLINE` 逐段
裁剪、每段独立成 `LINE` 副本（不合并/不重连）；`POINT`/`CIRCLE`/`ARC` 等不复制。多边形**凹形**
时一条线段可产生多段（每段独立保留）。

对每条模型线段 `a + t(b - a), t ∈ [0,1]`：

1. 退化线段（`|b-a|² ≤ 1e-18`）→ 不产生区间（零长跳过；仅多边形路径，圆/矩形既有退化行为未动）。
2. **交点参数**：初始 `t = {0, 1}`；对每条多边形边 `p + s(q-p)`（闭区间）：
   - 非平行：`t = ((p-a)×e)/(d×e)`、`s = ((p-a)×d)/(d×e)`（`d=b-a`、`e=q-p`）；
     `t ∈ [-1e-12, 1+1e-12]` 且 `s ∈ [-1e-9, 1+1e-9]` 时加入 `t`（截到 `[0,1]`）；
   - 平行且共线（相对容差）：把边两端投影到 `d` 的 `t0/t1`，落在 `(0,1)` 的加入（使沿边界
     重叠的线段被拆成精确子区间）；
   - 平行不共线：无交点。端点/穿过顶点处因相邻两边的交点参数相同，去重后不产生伪区间。
3. `t` 升序排序（`total_cmp`），相邻差 ≤ `1e-12` 去重。
4. 对相邻 `t` 区间 `[lo, hi]`（`hi - lo > 1e-12`）取中点 `mid`，若 `point_strictly_inside(mid)` 则保留
   `(lo, hi)`；调用方再要求 `hi - lo > 1e-9`（与圆/矩形一致）并写出 `point_at(a,b,lo)`→
   `point_at(a,b,hi)` 的独立 LINE（原始起点/终点按 `t` 插值）。
5. **内测约定**：射线法向 `+x`，半开竖直规则 `(a.y > p.y) != (b.y > p.y)`（射线穿过顶点只计一次）；
   `x_intersect > p.x` 翻转奇偶。**边界上的点严格视为外部**（`point_on_segment` 先返回 false），
   因此沿边界重叠的子区间不保留；子区间中点若落在边界上视为外。
6. 线完全在内 → 单区间 `(0,1)` 整段原样保留；完全在外 → 无区间丢弃；相切/擦过顶点 → 只保留
   中点严格在内部的子区间。

### 1.6 写出实体（顺序/层/空间/draw_order）

一事务（`apply_drawing_changes_with_blocks_display_layers_and_layouts("detailview", ..)`）、一步撤销。

- `DETAIL_<id>` 图层（`candidate.next_layer_id()`，命名规则同圆/矩形）：
  - 裁剪副本 `LINE`（`SpaceId::Model`、该层、`draw_order = 8000 + index`，创建顺序在前）；
  - 多边形边界：按输入顺序的 `n` 条闭合 `LINE`（`v[i]→v[(i+1)%n]`，含最后一条回 `v[0]`），
    `SpaceId::Model`、该层、`draw_order` 紧接副本按 `8000 + index` 递增（同矩形：副本→边界→
    `DETAIL A`）；
  - `DETAIL A` 标签：`SpaceId::Paper(layout_id)`、`LayerId(0)`、高 4.0、`draw_order = 8000 + index`，
    位置沿用圆/矩形固定锚点 `(left_max + 14.0, min_y - 8.0)`（A4 = `(164, 52)`），不随多边形变化。
- `DETAILMARK_<n>` 图层（`LayerId(detail_layer.0 + 1)`）：
  - 多边形父视图标记：同一组 `n` 条闭合 `LINE`（`v[i]→v[(i+1)%n]`），`SpaceId::Model`、该层、
    `draw_order = 9600 + index`；
  - 父视图 `A` 标签：`SpaceId::Paper(layout_id)`、该层、`draw_order = 9610`，锚点 = 多边形
    **AABB 右上角** `(max_x, max_y)`（`polygon_bounds`），经父视口 model→paper 变换投影后沿 45°
    外移 `2 mm`（`DETAILMARK_LABEL_OFFSET = 2.0`，与圆/矩形同规则）。
  - 圆/矩形标记保持原样（CIRCLE / 4 LINEs、A 标签 9610、锚点 45° 圆周点 / 矩形右上角）。
- 局部视口 `fit_transform` 使用多边形 **AABB**（`Boundary::fit_bounds` 的 Poly 臂）映射到右带；
  其余视口逻辑（父视口 clip/变换、第二视图 `detail_band_split`、layer_overrides、跨图纸
  `freeze_layers_in_other_layouts`）逐字沿用圆/矩形路径。
- `outcome.objects` 列出所有新实体 id（副本、边界、`DETAIL A`、标记边界、标记 `A` 标签），顺序
  同 entities。
- 诊断：`drawing.detail_created` + 消息以 `DETAILVIEW POLY:` 开头：
  `DETAILVIEW POLY: added a {DETAIL_<id>} detail view ({detail_rows} rows) from the top model
  projected into the polygon and a {DETAILMARK_<n>} parent detail marker ({mark_rows} rows:
  boundary polygon and A label); rounded or arc boundaries, side-view details and associative
  updates are NOT IMPLEMENTED`。
  圆形/矩形诊断消息逐字不变。

### 1.7 边界（未实现，保持显式）

- 只支持**简单多边形**（无自相交、无退化/重叠相邻边、非零面积）；非简单多边形在写入前以
  `drawing.detail_poly` 拒绝。
- 不做圆角、带弧/样条边界的多边形（`POLY` 为纯直线边）；不做关联更新；不从侧视/剖视取局部；
  仍取顶部模型空间实体（与圆/矩形一致）。
- 多边形边界/AABB 不要求落在当前视图/模型 bounds 内；整体在外 → `detail_empty`。
- 不复制模型 `POINT`/`CIRCLE`/`ARC`（同圆/矩形）。
- 不做带洞多边形/多环（单连通简单多边形）；顶点重复（非相邻，如接触）按自相交拒绝。

## 2. 测试（已写，**NOT RUN**）

- 新增 `crates/cad-app/src/tests/drawing/detail_poly.rs`（注册于 `tests/drawing/mod.rs`）：
  1. `poly_detail_clips_the_top_geometry_to_the_simple_polygon`：三角形边界 `(20,10),(80,10),(20,50)`
     对既有 100x60 夹具裁剪：横线→`(20,25)-(57.5,25)`；竖线→`(40,10)-(40,110/3)`；内置段
     `(30,15)-(50,20)` 原样保留；外置段丢弃；斜线→`(20,35/3)-(195/4,185/6)`；折线逐段→
     `(20,12)-(30,12)`、`(30,12)-(30,35)`、`(30,35)-(42.5,35)`；内部 POINT 不复制；3 条边界 LINE 的
     坐标/Model 空间/`draw_order`（8007..8009）；`DETAIL A` 位置 `(164,52)`/Layer0/Paper/
     `draw_order 8010`；视口 `(160,60)-(277,190)` 与 layer override；`outcome.objects` 15 项；
     revision +1；诊断以 `DETAILVIEW POLY:` 开头；一步 undo 移除全部（含图层）回到单视口。
  2. `poly_detail_marks_the_parent_view_with_the_polygon_and_an_a_label`：`DETAILMARK_<n>` 上 3 条
     LINE（`draw_order` 9600..9602）+ `A`（9610）；标签位置按 AABB 右上角 `(80,50)` 投影
     `(122.4,146.6)` + 45° 外移 2 mm → `(123.8142135623731,148.0142135623731)`；父视口不冻结标记层、
     局部视口冻结；undo 移除标记层。
  3. `concave_poly_detail_splits_a_crossing_segment_into_two_copies`：U 形凹多边形
     `(10,10),(70,10),(70,50),(55,50),(55,25),(25,25),(25,50),(10,50)` 与横线 `y=35` → 两段
     `(10,35)-(25,35)`、`(55,35)-(70,35)`，不跨越缺口；8 条边界 LINE；`outcome.objects` 20 项；
     诊断 rows（11 / 9）；标记层 9 行。
  4. `poly_detail_after_a_side_view_takes_the_right_bottom_band`：`DRAWVIEW FRONT` 后多边形局部视图为
     第 3 视口，第 2 视口 clip `y >= 128`、局部视口 clip `y <= 120`；layer override 同矩形测试。
  5. `poly_detail_refuses_invalid_polygons_and_empty_areas_without_writing`：<3 顶点、`NaN`、重复相邻
     顶点、闭合重复、共线零面积、非零面积自相交蝴蝶结、相邻折返重叠 → `drawing.detail_poly` + `not a
     simple polygon` 且 revision/实体/图层/视口零变化；整体在外三角形 → `drawing.detail_empty` 零写入。
  6. `poly_detail_requires_an_active_paper_sheet`：无图纸 → `drawing.no_sheet`。
  7. `circle_and_rect_details_keep_their_messages_and_share_the_three_view_limit`：同一图纸上圆形
     诊断消息逐字等于旧格式（含 rows）；矩形作为第 3 视口诊断消息逐字等于旧格式；第 4 个多边形视图
     → `drawing.detail_limit`。
- 新增 `crates/cad-ui-core/src/session/tests/tests_commands/detail_poly_arguments.rs`（注册于
  `tests_commands.rs`）：
  - `DETAILVIEW POLY 0 0 10 0 10 10`（及小写 `poly`、4 顶点）解析为 `DetailViewInput::Poly`；
  - 圆 `10 10 20` 与矩形 `RECT 10 10 60 40` 解析仍不变；
  - `POLY` 无参、4 数、奇数、非数、`NaN`、`inf`、多余 token → `drawing.detail_argument` + POLY 文案；
  - session 层空会话下解析成功后落到 `drawing.no_sheet`/`drawing.no_view`（非 parser 拒绝）；
    奇数参数仍 parser 拒绝。
- 既有圆/矩形测试未改断言；`DetailViewInput` 新增变体不影响既有构造点。

## 3. 主控验证命令（**全部 NOT RUN**）

```text
cargo test -p cad-app --lib detail_poly --locked
cargo test -p cad-app --lib detail_rect --locked
cargo test -p cad-app --lib detail --locked
cargo test -p cad-app --test drawing_detail_view --locked
cargo test -p cad-ui-core --lib detail_poly_arguments --locked
cargo test -p cad-ui-core --lib detail_arguments --locked
cargo test -p cad-ui-core --lib detailview --locked
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

未运行：全部命令（本 lane 禁止运行构建/测试/截图）；未改前端，未运行 `npm test`/`npm run build`/
`npx tsc`；未运行截图。

## 4. 文件清单

- `crates/cad-app/src/app_drawing_detail.rs`（`DetailViewInput::Poly`、`DetailShape`、`Boundary::Poly`、
  Poly 写出/诊断；圆/矩形路径逐字保留）
- `crates/cad-app/src/app_drawing_detail_poly.rs`（新：简单多边形校验、AABB、裁剪、内测）
- `crates/cad-app/src/lib.rs`（`mod app_drawing_detail_poly;`）
- `crates/cad-app/src/tests/drawing/detail_poly.rs`（新）
- `crates/cad-app/src/tests/drawing/mod.rs`（注册 `detail_poly`）
- `crates/cad-ui-core/src/session/drawing_arguments.rs`（`mod detail_poly_argument;`）
- `crates/cad-ui-core/src/session/drawing_arguments/detail_poly_argument.rs`（新）
- `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs`（POLY 分支）
- `crates/cad-ui-core/src/session/tests/tests_commands.rs`（注册 `detail_poly_arguments`）
- `crates/cad-ui-core/src/session/tests/tests_commands/detail_poly_arguments.rs`（新）
- `docs/validation-mechanical-ui-r118-detailpoly.md`（新）

未改：`crates/cad-app/src/command_payload.rs`（保持 1000 行）、前端 `apps/desktop-ui`、
i18n catalog、`docs/compatibility.md`、hole/assembly/sheet_format/参数/约束模块。
