# 验证记录：机械设计域第 190 轮 — `DRAWVIEW` 投影源支持 SPLINE（lane `drawviewspline`）

分支：`solidworks/r190-drawviewspline`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r190-drawviewspline`，基于 main `4dacf24e2`，
含第 189 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：只编辑了文件（仅用 `rustfmt` 对改动
Rust 文件做了同版格式化），所有验证由主控统一运行。运行事实全部 **NOT VERIFIED**。无 schema/minor、
无新命令 ID、无新诊断码（仍为 `drawing.view_created` / `drawing.view_empty` 等既有码）、无 i18n/
前端/插件/依赖改动。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/app_drawing_view_curves.rs`（398 → 441 行） | 模块文档补 SPLINE 仿射不变性精确投影说明；`project_geometry` 新增 `SemanticGeometry::Spline` 分支（控制点经视图 `rotation.apply_point` 变换后 z 置 0；`degree/knots/weights/closed` 原样克隆；不校验 NURBS 数据）；`copy_type_key` 文档补 SPLINE 同类保留源 key 并新增 `Spline → "AcDbSpline"` 分支 |
| `crates/cad-app/src/app_drawing_view.rs`（909 → 926 行） | `copyable` 纳入 `SemanticGeometry::Spline { .. }` 并更新注释；`flatten` 新增 SPLINE 分支（控制点 z=0，供其它路径使用，`project_geometry` 的 SPLINE 分支不依赖它）；`bounds_of` 新增 SPLINE 分支（压平后副本控制点的 XY 包围盒，保守控制凸包包围，非精确曲线 AABB）并补文档 |
| `crates/cad-app/src/tests/drawing/view_spline_source.rs`（新增 791 行，10 个 `#[test]`）+ `crates/cad-app/src/tests/drawing/mod.rs`（注册 `mod view_spline_source;`） | 见 §3 |
| `AGENTS.md`（DRAWVIEW 句） | 补“源 SPLINE 按 NURBS 仿射不变性精确投影（控制点随视图旋转并压平 z，保留阶数/节点/权重/闭合；压平后控制点作视口包围盒）” |
| `docs/validation-mechanical-ui-r190-drawviewspline.md`（新增） | 本记录 |

所有改动文件均 ≤1000 行。未改 `app_drawing_sheet`（r189 的 `model_bounds` 已含 SPLINE 控制点 XY）、
未改 schema/minor、命令 ID、i18n、前端、插件。无 `part<数字>` 命名、无 `enum`/`namespace`/参数属性、
新诊断文案无新增（复用既有英文文案）。

## 2. 投影 / 类型 key / bounds / flatten

### 2.1 数学依据

视图旋转 `rotation` 是仿射变换，压平 `z = 0` 是线性投影。NURBS 曲线
`C(t) = Σ N_{i,p}(t) w_i P_i / Σ N_{i,p}(t) w_i` 在任意仿射映射 `A` 下满足
`A(C(t)) = Σ N_{i,p}(t) w_i A(P_i) / Σ N_{i,p}(t) w_i`（节点与权重不变），所以
“控制点随视图旋转并压平 z、保留阶数/节点/权重/闭合”得到的 2D NURBS 是精确投影，
无采样、无重拟合、无参数化改变。侧视（edge-on）下控制点可能压平为共线/重合多边形，
仍是有效 SPLINE 实体，且是正确几何像。

### 2.2 `project_geometry`（`app_drawing_view_curves.rs`）

- 新分支匹配 `SemanticGeometry::Spline { degree, knots, control_points, weights, closed }`：
  每个控制点 `rotation.apply_point(*point)` 后写入 `Point3 { x: mapped.x, y: mapped.y, z: 0.0 }`；
  `degree` 拷贝、`knots`/`weights` 克隆、`closed` 拷贝。
- **无条件返回 `Some(Spline)`**：与 LINE 的 `MIN_EXTENT` 跳过规则不同，退化/共线样条不跳过，
  不新增诊断。
- **不做 NURBS 校验**：control_points 为空/仅 1 个、weights 为空/长度不匹配、节点不匹配、
  非有限坐标等均按原样复制（只变换控制点 xy 并压平 z），不调用 `transform_geometry`（后者会经
  `validate_geometry` 拒绝非法样条定义），从而与“复制为 spline 实体、不额外拒绝”一致。
  `control_points` 为空时 `bounds_of` 不贡献包围，若模型仅剩此类样条仍会 `drawing.view_empty`。

### 2.3 `copy_type_key`

- 源与输出同为 `SemanticGeometry::Spline`（判别式相同）→ 保留源 `type_key`（通常 `AcDbSpline`）。
- 匹配分支另加 `SemanticGeometry::Spline { .. } => "AcDbSpline"`，与其它投影输出 kind 的显式
  映射并列（当前 SPLINE 不会跨类）。

### 2.4 `bounds_of` / 视口 fit

- `bounds_of` 在**投影后的副本**（`top_copies` / `front_copies` / `right_copies`）上调用，副本
  控制点已压平 z=0，因此 SPLINE 分支直接对 `control_points` 的 x/y 取 min/max。
- 这是**保守控制凸包包围盒**（曲线位于控制点凸包内），不是精确曲线 AABB；与 ELLIPSE 的解析
  半轴 AABB 不同。视口 fit 居中因此按控制点包围盒中心。文档与测试注释写明。

### 2.5 `flatten`

- `flatten` 仅被 `project_geometry` 的 LINE/POLYLINE/POINT 分支使用；椭圆与 SPLINE 不经它。
- 仍为 `flatten` 新增 SPLINE 分支（控制点 z=0），使该工具函数对所有已支持几何保持扁平语义。

## 3. 新测试（`view_spline_source.rs`，10 项）

helper：`spline_raw(degree, knots, control_points, weights, closed)`、`flattened_projection(direction, points)`
（按 `view_curves_helpers::projected` 的视图映射求期望控制点并 z=0）、`assert_spline(...)`（逐项断言
degree/knots/控制点 x/y、z 严格 `== 0.0`、weights、closed，type 非 SPLINE 即 panic）。
夹具复制 r186 `view_ellipse_source.rs` 的 `sheet_app` / `make_sheet` / `run` / `drawview` /
`layer_entities` / `assert_view_centered` 与 `entity`。

| 测试 | 夹具/数值 | 断言 |
|---|---|---|
| ① `drawview_top_keeps_an_xy_spline_exact` | XY 二次 arch `(0,0),(2,4),(4,0)`，weights 全 1，clamped knots，`DRAWVIEW FRONT` | `drawing.view_created` 唯一诊断；VIEW_TOP 1 行、type_key `AcDbSpline`、draw_order 7、degree/knots/控制点/weights/closed 与源逐项相等且 z=0；VIEW_FRONT 1 行压平；总实体数 3（源+2 副本） |
| ② `drawview_front_projects_spline_control_points_and_flattens_depth` | (a) XY 样条；(b) 3D 样条控制点 z≠0 `(1,2,5),(3,4,6),(5,2,7)` | (a) TOP 原样、FRONT 控制点 `(x,0,0)`；(b) TOP `(x,y,0)`、FRONT `(x,z,0)`；degree/knots/weights/closed 保持 |
| ③ `drawview_side_elevations_map_spline_control_points` | 3D 控制点 `(1,2,3),(4,-5,6),(7,8,-9)` 对 RIGHT/LEFT/BACK/BOTTOM | 各侧层 1 行 SPLINE、type_key `AcDbSpline`、控制点 = `projected(direction, p)` 压平；VIEW_TOP 恒为 `(x,y,0)` |
| ④ `drawview_keeps_an_edge_on_degenerate_spline_as_a_spline` | 控制点 `(5,0,0),(5,4,0),(5,8,0)`（FRONT 压平全部重合） | 不跳过：VIEW_FRONT 1 行 SPLINE，3 个控制点全 `(5,0,0)`，degree/knots/weights/closed 保持；唯一诊断 `drawing.view_created`；VIEW_TOP 原样 |
| ⑤ `drawview_preserves_closed_and_rational_spline_data` | `closed=true`、degree 3、weights `[1,2,1,1]`、4 控制点 | TOP/FRONT 均保留 weights 与 `closed=true`、knots/degree，控制点按视图压平 |
| ⑥ `drawview_accepts_a_spline_only_model_and_fits_both_projections` | 仅 SPLINE `(10,20,0),(12,24,0),(14,20,0)` + `MAKEDRAWING` + `DRAWVIEW FRONT` | 成功（非 `view_empty`）、唯一诊断 `drawing.view_created`；VIEW_TOP/VIEW_FRONT 各 1 行 `AcDbSpline`；2 个 viewport；fit 居中 TOP `(12,22)`、FRONT `(12,0)`（控制点包围盒中心） |
| ⑦ `drawview_spline_copies_keep_source_order_draw_order_and_class_keys` | LINE(order 11)+SPLINE(12)+CIRCLE(13) | 6 个对象；VIEW_TOP type_key `[AcDbLine, AcDbSpline, AcDbCircle]`、draw_order `[11,12,13]`；VIEW_FRONT `[AcDbLine, AcDbSpline, AcDbLine]`（圆侧视成线段、样条保持类）、draw_order 不变；front 样条控制点压平 |
| ⑧ `drawview_standard_projects_a_spline_onto_three_layers` | 3D 样条 `(10,20,3),(12,22,5),(14,20,3)` + `STANDARD` | 3 个 viewport；VIEW_TOP/FRONT/RIGHT 各 1 行 `AcDbSpline` 且控制点按 TOP/FRONT/RIGHT 压平；fit 居中 `(12,21)`/`(12,4)`/`(21,4)` |
| ⑨ `drawview_copies_malformed_splines_verbatim_without_nurbs_validation` | (a) 1 个控制点 degree 2 weights `[1]`；(b) 空控制点/空 knots/空 weights；(c) 3 控制点但 weights 只有 2 个；各配一条 LINE 保持可绘制 | 均不拒绝：VIEW_TOP/VIEW_FRONT 各 2 行，SPLINE 行 type_key `AcDbSpline` 且 degree/knots/控制点/weights/closed 按源原样（仅 xy 投影、z=0）保留；空样条仍被复制 |
| ⑩ `projected_spline_copies_survive_save_and_reinstall` | 仅 3D SPLINE + `MAKEDRAWING` + `DRAWVIEW FRONT` → `HostController::snapshot_document` / `install_snapshot` | 重开后 VIEW_TOP/VIEW_FRONT 各 1 行 `AcDbSpline`；degree/knots/weights/closed 保持，控制点等于 TOP/FRONT 投影（z=0） |

旧测试同步：grep `SemanticGeometry::Spline`、`view_empty`、`Spline` 于
`view_curves.rs`/`view_ellipse_source.rs`/`view_source_filter.rs`/`drawing_projected_view.rs` 未发现
任何针对 DRAWVIEW 的 SPLINE 旧用例或断言（`view_source_filter` 的 `view_empty` 用例只用 Body3d +
SECTION 副本，不受影响）；`copyable` 注释已同步。无需修改旧测试。

## 4. 主控验证命令（本 lane 均 NOT RUN）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r190-drawviewspline
cargo test -p cad-app --lib view_spline_source
cargo test -p cad-app --lib view
cargo test -p cad-app --lib drawing
cargo test -p cad-app --test drawing_projected_view
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-app --all-targets --locked -- -D warnings
# 10-crate clippy（与主控一致，见 AGENTS.md 全量门禁）
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

## 5. 风险点 / 待主控确认

1. **不校验 NURBS**：DRAWVIEW 现在会复制结构非法的 SPLINE 定义（空控制点、weights 长度不匹配、
   非有限坐标、非单调节点等），只对控制点做仿射映射与压平。这是本轮要求“不额外拒绝、原样保留”
   的直接结果；若下游渲染/导出对非法 SPLINE 敏感，需要另立诊断或过滤（未做）。
2. **保守包围盒**：样条视口 fit 用控制点凸包 AABB，可能比曲线真实范围大；这是与 ELLIPSE 解析
   AABB 不同的保守策略，已写入代码文档与 AGENTS.md。
3. **退化样条不跳过**：共线/重合控制点的样条仍输出 SPLINE（含侧视压平），不会触发
   `drawing.view_empty`（只要至少一组控制点有限）；仅控制点为空的样条不贡献 bounds。
4. **未用 `cad_db::transform_geometry`**：其 `validate_geometry` 会拒绝非法样条，与本轮“不校验”
   冲突，因此 SPLINE 分支在 `app_drawing_view_curves` 直接逐点映射。
5. 本 lane 未运行任何 cargo/npm/门禁/截图；编译、测试、fmt/clippy、`check-file-size.py` 结果由主控
   验证。`rustfmt --edition 2021` 仅格式化本 lane 改动的 4 个 Rust 文件（未改其它文件）。
