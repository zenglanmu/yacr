# 验证记录：机械设计域第 200 轮 — `DETAILVIEW` 模型源展开 `Body3d` 精确 B-rep 边（lane `detailbodyedges`）

分支：`solidworks/r200-detailbodyedges`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r200-detailbodyedges`，基于 main `7cb0e390b`，
含第 199 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：只编辑了文件，所有验证由主控统一运行。
运行事实全部 **NOT VERIFIED**。

无 schema/minor、无新命令 ID、无插件/依赖，无 i18n/前端变化。无新诊断码（沿用
`drawing.detail_created`/`drawing.detail_empty`/`drawing.detail_approx`，文案未改）。新 Rust 诊断英文。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/app_drawing_detail_curves.rs`（953 → 992 行，≤1000） | 新增 `add_model_sources(drawing, boundary, copies)`：扫描 `drawing.entities()`，跳过非 `SpaceId::Model` 与非 `is_model_source_layer`；对每个实体经 `crate::app_drawing_view_body::expand_source` 展开后复制到 `Copies`（每行经 `body_edge_geometry` 适配）；新增私有 `body_edge_geometry(geometry, body)`（体边 XY 平面规则 + −Z 弧换帧；非体源原样克隆）；`Copies::add_segment` 增加退化 XY 线段守卫（`(b−a).hypot ≤ 1e-9` 直接返回，不写零长度 LINE）；模块文档补 `add_model_sources`/体边规则并压缩重排既有段落（保持 1000 行内） |
| `crates/cad-app/src/app_drawing_detail.rs`（999 → 995 行，≤1000） | 原 10 行源循环（`SpaceId::Model` + `is_model_source_layer` 过滤 + `copies.add`）替换为 `crate::app_drawing_detail_curves::add_model_sources(&drawing, &boundary, &mut copies);`；模块文档补 `Body3d` 源说明 |
| `crates/cad-app/src/tests/drawing/detail_body_edges.rs`（新增 647 行） | 9 项 `DETAILVIEW` 体边测试（盒/圆柱/非 XY/穿边界近似/Unavailable 与全 Unsupported/混合顺序/−Z 弧/保存重开），复用 r199 手工 B-rep 夹具 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 注册 `mod detail_body_edges;`（按字母序，位于 `detail_arc_inside` 与 `detail_curves` 之间） |
| `AGENTS.md`（DETAILVIEW 句） | 补：源 `Body3d` 取精确 B-rep 去重边（同 DRAWVIEW 展开：placement、Line/Circle/Arc、Unsupported/Unavailable 不复制、无 display 回退）后按现有边界裁剪/精确复制/近似规则处理——体边 CIRCLE/ARC 仅模型 XY 平面（法向 ±Z）参与，−Z 弧换到 +Z 帧，其它平面跳过；体 LINE 按 XY 投影裁剪，竖直边退化成零长度不复制 |
| `docs/validation-mechanical-ui-r200-detailbodyedges.md`（新增） | 本记录 |

未改 r199 的 `view_body_edges.rs`/`view_body_curves.rs`/`view_body_edges_helpers.rs`；未改
`app_drawing_view_body.rs`（r199 展开 helper 保持原样，仅被 `add_model_sources` 调用）。
所有改动文件 ≤1000 行（最大 `app_drawing_detail.rs` 995 行）。无 `enum`/`namespace`/参数属性；
无 `part<数字>` 命名。

## 2. 实现（源收集与体边 XY 规则）

`app_drawing_detail.rs::detail_view`：

```rust
let mut copies = crate::app_drawing_detail_curves::Copies::default();
crate::app_drawing_detail_curves::add_model_sources(&drawing, &boundary, &mut copies);
if copies.is_empty() { /* 原 drawing.detail_empty 拒绝（文案不变） */ }
```

`add_model_sources`（`app_drawing_detail_curves.rs`）：

```rust
for entity in drawing.entities() {
    if entity.space != SpaceId::Model || !is_model_source_layer(drawing, entity.layer) {
        continue;
    }
    let body = matches!(entity.geometry, SemanticGeometry::Body3d(_));
    for expanded in crate::app_drawing_view_body::expand_source(entity) {
        if let Some(geometry) = body_edge_geometry(&expanded.geometry, body) {
            copies.add(&geometry, boundary);
        }
    }
}
```

- 非 `Body3d` 源：`expand_source` 对 `copyable` 几何返回 `vec![entity.clone()]`（LINE/POLYLINE/
  POINT/CIRCLE/ARC/ELLIPSE/SPLINE），`body_edge_geometry(.., false)` 原样返回克隆 → 与旧
  `copies.add(&entity.geometry, &boundary)` 完全同义（旧 2D 源行为不变）；其它几何 `expand_source`
  返回空 → 旧实现 `Copies::add` 的 `_ => {}` 同样忽略。
- `Body3d` 源：`expand_source` → `body_source_edges`：仅 `BodyExact::Exact` 产生边；
  `Unavailable` 体返回空（不回退 display mesh/edges）；`BrepCurve::Unsupported` 边跳过；placement
  已应用（r199 既有逻辑，未改）；共享边 1e-6 世界去重；输出 `SemanticGeometry::Line/Circle/Arc`。
  去重发生在 `DRAWVIEW` 的同一 helper 内，因此 DETAIL 对同一精确边也只复制一次（顶/底重合的
  *不同* 边仍各一份，例如盒体 z=0/z=20 的两条水平边在 XY 重叠 → 两份副本）。
- `body_edge_geometry(geometry, true)` 的 XY 平面适配：
  - `Circle`：`normal` 不是单位 ±Z（`|n.x|`、`|n.y|`、`||n.z|−1|` 均 ≤ `1e-9`，复用
    `XY_ELLIPSE_TOLERANCE`）→ 跳过（`None`）。法向 +Z 或 −Z 都保留原几何（整圆在 XY 点集与法向
    正负无关；−Z 底圆照常精确/采样）。
  - `Arc`：法向须为 ±Z（同容差），否则跳过；法向 +Z 原样保留（`arbitrary_axis(+Z) = (+X, +Y, +Z)`，
    与 `Copies::add` 的 XY 标准角一致）；法向 −Z 时按 `arbitrary_axis(−Z) = (−X, +Y, −Z)` 的帧
    换算为 +Z 帧：`normal = (0, 0, 1)`、`start' = π − start`、`sweep' = −sweep`（点集不重算：原帧
    角 θ 对应标准 XY 角 π − θ，sweep 方向翻转）。这样 −Z 弧既不会“照旧按 XY 标准角解释成错误弧”，
    也不必丢弃；测试 9 用端点 (15,15)→(20,20) 锁定。
  - `Line`：原样交给 `Copies::add`，按 `(start.x, start.y) → (end.x, end.y)` XY 投影裁剪；三维
    竖直边（沿 Z）投影为同一点 → `add_segment` 退化守卫跳过，不会写零长度 LINE。
  - 其它（理论上不会由 `body_source_edges` 产生）原样返回。
- **退化守卫**（对既有 2D 源也无害：DB 校验本就不允许零长度 LINE）：原 `clip_to_disc`/`clip_to_rect`
  对零长度线段在边界内返回 `(0, 1)`，原 `add_segment` 会因此 push 一条 `(a, a)` 的零长度 LINE，
  写库时被 `validate_geometry` 拒绝。现 `add_segment` 首行
  `if (b.0 - a.0).hypot(b.1 - a.1) <= 1e-9 { return; }`，竖向体边真正被忽略。
- `Copies::add` 的 Circle/Arc/Ellipse/Spline 精确/近似规则、`detail_empty` 文案
  （`LINE/POLYLINE/CIRCLE/ARC/ELLIPSE/SPLINE/POINT`，体边展开后就是这些 2D 类型，未加 “Body3d”）、
  `detail_approx` 文案（`CIRCLE/ARC/ELLIPSE/SPLINE curve(s)`，体边 Circle/Arc 计入 `curves`）、
  DETAIL 层写入（新 id、`DETAIL_<id>`、draw_order 8000+）、标记/标签/事务/一步 undo、诊断顺序
  （`detail_created` 先、`detail_approx` 后）全部未改；无隐藏线消除/关联性变化。

## 3. 测试夹具与断言（`detail_body_edges.rs`，未运行）

复用 r199 `view_body_edges_helpers`（`box_body_entity`/`exact_body_entity`/`single_face_brep`/
`line_curve`/`body_entity`/`point3`）与 `view_curves_helpers`（`sheet_app`/`make_sheet`/`run`/
`drawing`/`layer_entities`/`sorted_segment`/`assert_segment`/`close`）。所有体均使用
`box_display_mesh`（0..40 × 0..30 × 0..20 顶点）供 `MAKEDRAWING` 的 `model_bounds`。局部 helper：
`detail_circle`/`detail_rect`（`CommandPayload::DetailView`）、`detail_layer`（`DETAIL_` 前缀）、
`layer_rows`、`detail_lines`、`detail_circles`（`(cx, cy, normal.z, radius)` 排序）、
`approx_message`、`xy_circle`、`cylinder_body_entity`（top +Z / bottom −Z 圆 r=5 @ (20,15)，加
竖直 seam 线 (25,15,0)→(25,15,20)）。

1. `rect_detail_copies_exact_box_body_edges_and_skips_collapsed_vertical_edges`
   ：精确盒体（40×30×20）→ `MAKEDRAWING` → `DETAILVIEW RECT -5 -5 45 35` 成功；revision+1；
   diagnostics 恰 1 条 `drawing.detail_created`、无 `drawing.detail_approx`；message 含
   `detail view (13 rows)`；`objects.len()==18`（8 体边线段 + 4 矩形边界 + DETAIL A 标签 + 4 标记线 +
   标记 A 标签）；DETAIL 层 12 行全为 `AcDbLine`/`SpaceId::Model`/layer=detail；`segment_list` 逐项等于
   8 条体水平边（x 向 y=0/30 各 2 份、y 向 x=0/40 各 2 份；4 条 z 向边投影退化被跳过）+ 4 条矩形边界；
   存在 `DETAIL A` TEXT；一次 Undo 后无 `DETAIL_` 层。
2. `circle_detail_accepts_an_exact_body_only_model`
   ：仅精确盒体模型 → `DETAILVIEW CIRCLE 20 15 30` 成功（旧实现会 `drawing.detail_empty`）；
   diagnostics 1 条 `drawing.detail_created`，message 含 `detail view (10 rows)`；
   `objects.len()==12`；DETAIL 层 8 条 LINE（同一组 8 水平边）+ 唯一 CIRCLE（边界 (20,15) r30，
   normal.z=1）；viewports==2。
3. `circle_detail_copies_xy_body_circles_exactly_and_ignores_the_vertical_seam`
   ：圆柱夹具（2 个 XY 圆 + 竖直 seam）→ `DETAILVIEW CIRCLE 20 15 30`；diagnostics 1 条
   `drawing.detail_created`、无 approx；message 含 `detail view (4 rows)`；`objects.len()==6`；
   DETAIL 层 3 行全为 `AcDbCircle`；无 LINE（seam 竖向退化不写零长度线）；`detail_circles` 排序等于
   `[(20,15,−1,5), (20,15,1,5), (20,15,1,30)]`（顶圆 +Z 与底圆 −Z 都被原样精确复制 + 边界圆）。
4. `non_xy_body_circles_and_arcs_are_skipped_without_writing`
   ：单面 B-rep 含 normal (0,1,0) 的 XZ 圆 + normal (1,0,0) 的 YZ 弧 → `DETAILVIEW CIRCLE` 返回
   `drawing.detail_empty`；revision/实体数不变、无 `DETAIL_` 层、viewports 仍 1（不产生错误圆/弧，
   也无 XY 投影线）。
5. `body_circle_crossing_the_detail_boundary_is_sampled_once`
   ：XY 体圆 center (20,15) r=10 normal +Z，边界 CIRCLE (30,15) r=15（中心距 10，源圆出界）；
   `drawing.detail_approx` 文案逐字等于 `DETAILVIEW: copied 1 CIRCLE/ARC/ELLIPSE/SPLINE curve(s) as
   clipped line-segment approximations`；DETAIL 层 LINE > 10 条且每条端点都在圆盘 r=15（+1e-6）内；
   `detail_circles` 仅 `[(30,15,1,15)]`（只有边界圆，无错误精确 CIRCLE）。
6. `unavailable_and_all_unsupported_bodies_refuse_as_empty_without_display_fallback`
   ：两段独立 app：① `BodyKind::Unknown` + `BodyExact::Unavailable` + 非空 display.edges 折线
   （(0,0,0)→(40,0,0)）→ `detail_empty`，revision 不变、无 `DETAIL_` 层；② `BodyKind::Solid` 精确
   B-rep 仅 2 条 `BrepCurve::Unsupported`（INTVCURVE/PCURVE）→ `detail_empty`，revision 不变、
   无 `DETAIL_` 层、viewports 仍 1（无 display 回退）。
7. `mixed_body_and_plain_sources_keep_order_and_count_only_approximations`
   ：顺序 `[body10{XY 圆 (10,10) r2, LINE (5,15)→(25,15)}, 普通 LINE (10,5)→(20,5), 普通 CIRCLE
   (18,15) r3, body40{XY 圆 (25,10) r4 穿边界}]` → `DETAILVIEW CIRCLE 15 15 15`；diagnostics 恰 2：
   `[detail_created, detail_approx]`，approx 文案 = `ONE_APPROX`（只计 1 个穿越体圆）；DETAIL 层前两条
   LINE 依次是体线 `(5,15)→(25,15)`、普通线 `(10,5)→(20,5)`（体展开按 `drawing.entities()` 顺序插入，
   线段先于精确曲线写层）；随后为穿边界圆的裁剪弦（>2 条 LINE）；`detail_circles` 排序等于
   `[(10,10,1,2), (15,15,1,15), (18,15,1,3)]`（体圆精确 + 普通圆精确 + 边界圆）；`objects.len() ==
   lines.len() + 6`。
8. `bottom_face_xy_arc_with_negative_normal_is_copied_in_the_positive_z_frame`
   ：单面 B-rep 含 normal (0,0,−1) 的 XY 弧（center (20,15,0)、r5，端点 (15,15,0)→(20,20,0)；
   r199 转换为 +X 参考系下 start 0/sweep π/2），边界 CIRCLE (20,15) r30 → 精确弧；diagnostics 仅
   `detail_created`；DETAIL 层恰 1 条 `AcDbArc`（+ 边界圆；test 只筛 Arc）；几何断言：center (20,15,0)、
   **normal (0,0,1)**、radius 5、`start = π`、`sweep = −π/2`，按 `center + r(cos, sin)` 计算起点
   (15,15)、终点 (20,20)（与源边世界端点一致）。
9. `exact_body_edge_copies_survive_save_and_reinstall`
   ：`HostController::with_blank_document` 注入圆柱夹具（`DrawingDatabaseBuilder` layer 0 + body），
   `MAKEDRAWING` + `DETAILVIEW CIRCLE 20 15 30`，`snapshot_document` → 新 `HostController::install_snapshot`；
   重开后的 `DETAIL_` 层 3 行全为 CIRCLE，`detail_circles` 等于
   `[(20,15,−1,5), (20,15,1,5), (20,15,1,30)]`。

## 4. 旧测试同步（未改任何旧测试文件/断言）

- 旧 `detail_*` 测试夹具均为 2D 源（LINE/CIRCLE/ARC/ELLIPSE/SPLINE/POINT，ARC 法向 +Z）或无 `Body3d`；
  `add_model_sources` 对非体源等价于旧 `copies.add(&entity.geometry, &boundary)`，结果与行数不变。
- `detail_source_filter.rs` 的 `box_body` 是 `BodyExact::Unavailable` → `expand_source` 返回空，
  “只有 Unavailable 体”/“Unavailable 体 + SECTION 副本” 的 `drawing.detail_empty` 断言保持成立。
- 其它含 `Body3d` 的图纸测试夹具（`section.rs`、`sheet_view_region.rs`、`view_source_filter.rs`）同样
  是 `Unavailable`，无影响。
- `detail_empty`/`detail_approx` 文案未改（旧断言中的类型列表/曲线计数模板逐字保持）；`drawing.detail_created`
  的 `rows` 计数对纯 2D 源不变。
- `Copies::add_segment` 退化守卫对旧 2D 源无行为变化（有效 LINE/POLYLINE 线段投影长度 >1e-9；DB 校验
  禁止零长度 LINE 写入）。
- `app_drawing_view_body.rs` 未改，r199 的 `DRAWVIEW` 体边测试不受影响。
- 模块文档：`app_drawing_detail_curves.rs` 顶层文档压缩重排（保留全部既有规则要点），
  `app_drawing_detail.rs` 补 Body3d 段。

## 5. 主控验证命令（未运行，NOT RUN）

```bash
cargo test -p cad-app --lib detail_body_edges --locked
cargo test -p cad-app --lib detail --locked
cargo test -p cad-app --test drawing_detail_view --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

（若主控在合并前需要统一格式，运行 `cargo fmt --all`；本 lane 未运行。）

## 6. 风险点

- **无隐藏线消除**：体精确边全部（含被遮挡边）按 XY 投影进入 DETAIL，与 `DRAWVIEW` r199 同一静态
  语义；文档已写明。
- **非 XY 平面体边直接跳过（不投影）**：法向非 ±Z 的 Circle/Arc 不输出（既不当作 XY 圆/弧，也不
  采样成 XY 投影线/椭圆）；可能缺少侧向圆/弧的投影，但不会产生错误曲线。仅连线（LINE）按 XY 投影。
- **−Z 弧换帧**：依赖 `arbitrary_axis(−Z) = (−X, +Y, −Z)` 与 `SemanticGeometry::Arc` “绕 normal
  逆时针正 sweep” 约定；若未来改动 `arbitrary_axis` 或 Arc 约定，需同步 `body_edge_geometry` 的
  `start' = π − start`、`sweep' = −sweep`。精确副本的法向由 −Z 规范化为 +Z（XY 点集与原弧一致，
  但 `normal/start/sweep` 字段不同于源 b-rep 边）。
- **退化 XY 线段守卫**：`add_segment` 以 1e-9 判定退化，理论上过滤掉极短（≤1e-9 模型单位）的有效
  2D 线段（既有 LINE 裁剪同样用 1e-9 参数区间阈值；正常夹具不受影响）。
- **XY 重叠边不二次去重**：盒体 z=0/z=20 水平边、圆柱顶/底圆在 XY 重合，仍各写一份副本（与
  `DRAWVIEW` r199 “投影重合不同 B-rep 边保留多份”一致）；下游按行计数的命令会看到重复行。
- **体边 Circle/Arc 穿边界**：照旧 64 弦采样并计入 `drawing.detail_approx`（`curves` 计数按源 curve，
  一个体圆/弧只计 1），不区分来源。
- **Unavailable/Unsupported 不回退**：只 display 的体全部边为空 → `drawing.detail_empty`（零写入），
  若体 exact 仅含 Unsupported 边亦如此；`model_bounds` 仍用 display mesh，若 exact 体 display mesh
  为空会先 `drawing.empty_model`（既有行为）。
- **未运行验证**：上述“断言/预期”均为代码阅读与手工推导结论，主控运行前一律 NOT VERIFIED；
  `detail_body_edges.rs` 尚未经过 `cargo fmt`，格式可能需主控统一。
