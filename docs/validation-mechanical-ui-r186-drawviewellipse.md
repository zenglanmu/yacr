# 第 186 轮机械设计域：`DRAWVIEW` 源 ELLIPSE 精确投影

分支：`solidworks/r186-drawviewellipse`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r186-drawviewellipse`，基于 main
`ea9fc7efa`，含第 185 轮全部工作）。

**本 lane 的编译、测试、check、clippy、fmt、截图与门禁脚本全部 NOT RUN**：
只编辑了源码、测试、`AGENTS.md` 与本文档，所有验证由主控统一运行。运行事实全部
NOT VERIFIED。

## 事实确认：`SemanticGeometry::Ellipse` 字段与参数化

`crates/cad-domain/src/semantic.rs:135-147`：

```
Ellipse {
    center: Point3,
    normal: Point3,
    major_axis: Point3,
    ratio: f64,
    start: f64,
    sweep: f64,
}
```

- `major_axis` 是**向量**（方向 × 长半轴长度），不是单位方向 + 单独 `rx`；没有
  独立 `rx`/`ry` 字段。`ratio` 是短/长半轴长度比（无单独字段约束，本轮按
  `ratio.abs()` 使用，输出始终为正的 `s2/s1`）。
- 参数化与 `cad-geometry` tessellator
  （`crates/cad-geometry/src/tessellate/tessellate_geometry.rs`）及
  `cad_db::transform_geometry`（`crates/cad-db/src/transform/similarity_tolerance.rs`）
  一致：
  `p(t) = center + major_axis·cos t + minor·sin t`，
  `minor = ellipse_minor_direction(normal, major_axis / |major_axis|)·|major_axis|·|ratio|`，
  其中 `ellipse_minor_direction(n, m) = normalize(cross(normalize(n), normalize(m)))`；
  法向与长轴平行时回退 `normalize(cross(+Z, m))`，再退 `(1,0,0)`。该方向公式在
  `app_drawing_view_curves.rs` 与 `app_drawing_sheet/sheet_w.rs` 内按
  `cad_geometry` 的同一约定复刻（`cad_geometry::ellipse_minor_dir` 为 crate 私有，
  无法直接调用）。
- `Ellipse` **支持部分椭圆弧**：`start`/`sweep` 为有符号参数区间
  （`tests/drawing/break_at_point_extra.rs`、`divide_ellipse.rs`、
  `grips_ellipse` 等夹具即部分弧），因此按 r175 `Arc` 的方式迁移参数。
  `|sweep| >= 2π - 1e-12`（与 tessellator 的 full 判定一致）视为**整圈**。

## 投影分类规则（精确，无采样近似）

`crates/cad-app/src/app_drawing_view_curves.rs` 把 r175 的 `project_frame` 泛化为
`project_conic(center, normal, major_axis, ratio, arc, rotation)`：

- `CIRCLE`：`major_axis = arbitrary_axis(normal).u * |radius|`、`ratio = 1`、
  `arc = None`；`ARC`：同一帧 + `arc = Some((start, sweep))`；因此圆/弧路径与 r175
  数值等价（同一 `principal_axes`/阈值/参数映射）。
- `ELLIPSE { center, normal, major_axis, ratio, start, sweep }`：
  `ratio` 取 `abs`；`full_turn(sweep)` 时 `arc = None`（整圈），否则
  `Some((start, sweep))`。
- `minor_vec = ellipse_minor_direction(normal, major_axis / |major_axis|) *
  |major_axis| * ratio`；`c3 = R·center`；`A = (R·major_axis).xy`、
  `B = (R·minor_vec).xy`（`R` 为视图 model→paper 旋转，含 FRONT/RIGHT/LEFT/BACK/
  BOTTOM 的反射）。
- 对 `MᵀM`（`M=[A B]`）做与 r175 相同的 2×2 对称特征分解：λ1 ≥ λ2，
  `s1 = √λ1`、`s2 = √λ2`、`θ = atan2(ey, ex)`、`w1 = (A·ex + B·ey)/s1`、
  `mirrored = det(A, B) < 0`。
- 相对容差 `1e-12`：
  - `s2 <= 1e-12·s1`（侧视退化）：输出 `LINE`，过投影中心
    `center2 = (c3.x, c3.y, 0)`、方向 `w1`；整圈范围 `[-amplitude, amplitude]`
    （`amplitude = hypot(A·w1, B·w1)`）；部分区间用既有 `arc_range`，包含端点与
    区间内 `delta + kπ` 内部极值；`hi - lo <= 1e-12` 跳过（`None`）。
  - `s1 - s2 <= 1e-12·s1`（圆像）：整圈 → `CIRCLE { center2, normal=(0,0,1),
    radius=s1 }`；部分弧 → `ARC`，`alpha = atan2(A.y, A.x)`，
    非镜像 `(start + alpha, sweep)`、镜像 `(alpha - start, -sweep)`。
  - 其余（倾斜）：`ELLIPSE { center2, normal=(0,0,1), major_axis=w1·s1,
    ratio=s2/s1 }`；部分弧非镜像 `(start - θ, sweep)`、镜像 `(θ - start, -sweep)`；
    整圈 `start = 0, sweep = 2π`。
- 源退化：`|major_axis|` 非有限或 `<= 1e-12`、`ratio` 非有限、`s1 <= 1e-12`
  → 返回 `None`（跳过，与 r175 圆/弧规则一致：不生成零长度副本，最终仍由
  `drawing.view_empty` 拒绝）。
- `copy_type_key`：源/输出同 discriminant 保留源 `type_key`；跨类按输出种类写
  `AcDbLine`/`AcDbCircle`/`AcDbArc`/`AcDbEllipse`（本轮补 Circle/Arc；源 ELLIPSE
  部分弧投成圆像时输出 `AcDbArc`）。
- `copyable` 加入 `SemanticGeometry::Ellipse { .. }`（顶层模型层筛选沿用 r185
  `is_model_source_layer`，两处源扫描共用）。
- `model_bounds`（`crates/cad-app/src/app_drawing_sheet/sheet_w.rs`）新增 ELLIPSE
  的精确 XY 包围范围（`half_x = hypot(major.x, minor.x)`、
  `half_y = hypot(major.y, minor.y)`，按实际 `normal` 计算 minor 方向），使仅含
  Ellipse 的模型也能通过 `MAKEDRAWING`（其 `drawing.empty_model` 检查）与
  `DRAWVIEW`；投影副本的 `bounds_of` 沿用 r175 Ellipse AABB（副本 `normal=+Z`）。
- `flatten` 不再用于 ELLIPSE：ELLIPSE 直接走 `project_conic`，不会被“只清 z”的
  `flatten` 压平；`flatten` 的 Ellipse 分支保留供既有调用方使用。
- 无新诊断码、无 `approx` 近似标注；无 schema / `.ymodel` minor / 命令 ID /
  i18n / 前端 / 插件变化。

## 文件清单

- `crates/cad-app/src/app_drawing_view_curves.rs`（313 → 397 行）：模块文档、
  `project_conic`、`full_turn`、`ellipse_minor_direction`、`copy_type_key` 扩展。
- `crates/cad-app/src/app_drawing_view.rs`（907 → 908 行）：`copyable` 加
  `Ellipse` 与注释更新。
- `crates/cad-app/src/app_drawing_sheet/sheet_w.rs`（504 → 563 行）：
  `model_bounds` 加 ELLIPSE + `ellipse_xy_half_extent` 辅助。
- `crates/cad-app/src/tests/drawing/view_ellipse_source.rs`（新，758 行）。
- `crates/cad-app/src/tests/drawing/mod.rs`：注册 `mod view_ellipse_source;`。
- `crates/cad-app/tests/drawing_projected_view.rs`（778 → 946 行）：新增
  `ellipse_database` 与 `drawview_projects_an_ellipse_and_survives_reopen`。
- `AGENTS.md`：`DRAWVIEW` 句加入 `ELLIPSE` 精确投影与整圈/部分弧规则。
- `docs/validation-mechanical-ui-r186-drawviewellipse.md`（本文）。

## 测试新增（全部 NOT RUN）

`crates/cad-app/src/tests/drawing/view_ellipse_source.rs` 复用
`view_curves_helpers` 的 `sheet_app`/`make_sheet`/`run`/`drawview`/
`layer_entities`/`entity`/`assert_ellipse`/`assert_segment`/
`assert_circle_set_matches_projection`/`assert_arc_matches_projection`/
`assert_view_centered`：

1. `drawview_top_keeps_an_xy_ellipse_exact_and_canonicalises_a_full_sweep`：
   TOP（identity）XY 椭圆（major 沿 +X 与 30°；ratio 0.5）输出精确 ELLIPSE
   （center (10,20)、major/ratio/start 0/sweep 2π）；整圈 `start=1.1, sweep=-2π`
   规范化为 `0/2π`；FRONT 侧视为沿 X 的直径线段（半长按 `hypot(major.x,
   major.y·ratio)`，含旋转 major 的两轴贡献）。
2. `drawview_side_elevations_collapse_an_xy_ellipse_to_diameters`：FRONT/RIGHT/
   LEFT/BACK 四方向 XY 椭圆退化为 `LINE`（`AcDbLine`），分别断言
   `(2,3)-(18,3)`、`(16,3)-(24,3)`、`(-24,3)-(-16,3)`、`(-18,3)-(-2,3)`；
   VIEW_TOP 保持精确 ELLIPSE；viewports=2。
3. `drawview_bottom_keeps_an_xy_ellipse_parallel`：BOTTOM 平行视图保持 ELLIPSE
   （center (10,-20)、major (8,0)、ratio 0.5、整圈规范 0/2π），并以源椭圆 16 点
   投影验证共面。
4. `drawview_projects_a_tilted_ellipse_plane_to_an_exact_ellipse_or_line`：
   `normal=(0,1/√2,1/√2)`、major=(3,0,0)、ratio 0.5：
   TOP → ELLIPSE center (4,5) major (3,0) ratio √2/4；
   FRONT（3D 反射）→ ELLIPSE center (4,6) 同形状；
   RIGHT 侧视 → LINE `((5-1.5/√2, 6+1.5/√2),(5+1.5/√2, 6-1.5/√2))`；
   所有整椭圆以 `assert_circle_set_matches_projection` 验证源点投影一致。
5. `drawview_projects_a_circular_ellipse_image_to_a_circle_or_arc`：
   ratio=1 的 XY 椭圆（等价圆）→ VIEW_TOP `CIRCLE` r=5（`AcDbCircle`）、FRONT
   `LINE`；关于短轴倾斜使 TOP 像为圆的椭圆（normal=(-sinφ,0,cosφ)、
   major=(rx cosφ,0,rx sinφ)、cosφ=4/8）→ 整圈 `CIRCLE` r=4、部分弧
   `ARC` r=4（start/sweep 按投影映射，`AcDbArc`），FRONT 侧视为 LINE 并断言
   端点。
6. `drawview_projects_partial_ellipse_arcs_with_the_same_mapping_as_arcs`：
   倾斜部分椭圆弧 TOP 非镜像 `(start, sweep)`、FRONT 镜像 `(-start, -sweep)`；
   BOTTOM 镜像平面临界 `(start→-start, sweep→-sweep)`；FRONT 侧视部分弧区间
   覆盖端点与内部极值（`[π/6, 2π/3]` → `[-4, 4√3]`，
   `[3π/4, 5π/4]` → `[-8, -4√2]`）；每个弧以 `assert_arc_matches_projection`
   验证 0/0.25/0.5/0.75/1 采样点与源投影一致（误差 1e-9）。
7. `drawview_ellipse_copies_follow_source_order_keep_draw_order_and_class_keys`：
   混合源（LINE + XY ELLIPSE + ratio=1 ELLIPSE + CIRCLE + ARC + POINT）：
   top 顺序/`draw_order`/`type_key` 为 `line/ellipse/circle/circle/arc/point`
   （Ellipse→Ellipse 保留 `AcDbEllipse`、Ellipse→Circle 写 `AcDbCircle`）；
   front 全为 `LINE`（`AcDbLine`，含源 Ellipse→Line）加 POINT；12 个副本。
8. `drawview_accepts_an_ellipse_only_model_and_fits_both_projections`：仅
   ELLIPSE 模型 `MAKEDRAWING` + `DRAWVIEW FRONT` 成功（诊断
   `drawing.view_created`，非 `drawing.view_empty`）；top ELLIPSE / front LINE；
   viewports=2；两个 viewport 分别以 `assert_view_centered` 断言居中
   （top (10,20)、front (10,0)，基于投影后副本 bbox）。
9. `drawview_standard_projects_an_xy_ellipse_onto_three_layers`：`DRAWVIEW
   STANDARD`：VIEW_TOP ELLIPSE、VIEW_FRONT LINE `(2,3)-(18,3)`、VIEW_RIGHT LINE
   `(16,3)-(24,3)`；3 viewports 各自居中。
10. `crates/cad-app/tests/drawing_projected_view.rs` 新增
    `drawview_projects_an_ellipse_and_survives_reopen`：XY 椭圆源 `DRAWVIEW
    FRONT` 后 top ELLIPSE/front LINE（端点 x=2..18、y=0），经
    `snapshot_document`/`install_snapshot` 保存重开后 viewports=2、两副本
    仍为 ELLIPSE/LINE 且 `type_key` 保持。

## 旧测试同步核对（只读 grep，不改断言）

- `tests/drawing/view_curves.rs`、`view_source_filter.rs`、
  `tests/drawing_projected_view.rs` 无 `SemanticGeometry::Ellipse` 模型源夹具；
  r175 的 CIRCLE/ARC 断言与 r185 的源过滤断言在统一 `project_conic` 下数值等价
  （圆/弧输入映射、特征分解、容差、`copy_type_key` 同类保留规则不变），无需同步。
- 含 `SemanticGeometry::Ellipse` 且执行 `MAKEDRAWING`/`DETAILVIEW` 的既有测试
  （`detail_ellipse.rs`、`detail_ellipse_rotated.rs`、
  `tests/drawing_detail_view.rs`、`smart_dim_ellipse.rs`）：Ellipse 均为
  `DETAIL_*`/`DETAILMARK_*` 边界（在 `MAKEDRAWING` 之后由 `DETAILVIEW` 创建），
  或 `smart_dim_ellipse.rs` 的模型椭圆落在 0..100×0..60 矩形包围盒内（ratio=1.5
  等退化拒绝用例不依赖视口比例）；`model_bounds` 新增 ELLIPSE 不改变这些夹具的
  既有包围盒/断言。`DRAWVIEW` 无既有 Ellipse 源用例。
- `detail_*`/`drawing_detail_view.rs` 每个文档只创建一次 detail 边界；无“椭圆
  detail 之后再 `DRAWVIEW`/`MAKEDRAWING`”的用例（r185 已过滤 `DETAIL_` 源）。
- 因此本轮未修改任何旧测试断言；仅新增注册与集成用例。

## 主控验证命令（本 lane 全部 NOT RUN，由主控执行）

```text
cargo test -p cad-app --lib view_ellipse_source --locked
cargo test -p cad-app --lib view --locked
cargo test -p cad-app --lib drawing --locked
cargo test -p cad-app --test drawing_projected_view --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

## 证据边界与风险点

- 全部断言为 Rust 合成夹具（lib 单元测试 + 保存/重开集成测试），未经主控运行前
  NOT VERIFIED；无 GPU/UI/像素/真机结论。
- 椭圆的 `minor` 方向按 `cad_geometry` 私有 `ellipse_minor_dir` 的同一公式在
  `cad-app` 内复刻；若未来 `cad-geometry` 的 minor 约定变更，需要同步
  `app_drawing_view_curves.rs` 与 `app_drawing_sheet/sheet_w.rs` 两处。
- 投影像为圆/椭圆的判定使用相对容差 `1e-12`（与 r175 CIRCLE/ARC 相同）；几何上
  非圆椭圆经短轴倾斜投影成像为圆时输出 `CIRCLE`/`ARC`，参数映射在容差内与投影
  一致。
- 源 ELLIPSE 的 `start`/`sweep` 若为非有限值，除 `full_turn` 判定为 false 外未
  额外校验（与既有 `Arc` 路径一致）。
- 整圈判定 `|sweep| >= 2π - 1e-12` 沿用 tessellator/r175 规则；接近整圈但略小
  的 sweep 按部分弧精确投影，不规范化。
- `model_bounds` 新增 ELLIPSE 也会让 `DETAILVIEW`/`SECTIONVIEW`/`NEWSHEET` 的
  父视图拟合把模型椭圆计入范围（与此前 CIRCLE/ARC 一致，属一致性修正）；未新增
  旧夹具受影响证据（见上节）。
- 未运行全量测试、wasm/web 构建或其它平台交叉编译。
