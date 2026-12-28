# 机械设计域能力复刻第 243 轮 lane 记录（`modelitemsprojection`，2026-12-28）

分支 `solidworks/r243-modelitemsprojection`（基于 main `bdd824808`，含前 242 轮全部工作）。
本文件是子智能体 lane 的实现与测试设计记录；**本轮 lane 未运行任何 cargo / npm / 门禁 / 截图命令，
所有验证均为 NOT RUN**，由主控在工作树运行后回填结果。

## 1. 目标与现状（读源码确认）

第 242 轮 `DRAWMODELITEMS` 选中 `VIEW_*` 副本层时只改用该视图的 viewport 变换/裁剪区，模型点仍按原始
模型坐标直接送入 `viewport.model_to_paper`，未做 `DRAWVIEW` 同向投影旋转。本轮把选中 `VIEW_<方向>`
视图时的出图流程改为与 `DRAWVIEW` 投影副本一致：

- `crates/cad-app/src/app_drawing_view_rotation.rs` 已有 `projection_rotation(direction) -> Option<Transform3>`，
  覆盖 `FRONT/RIGHT/LEFT/BACK/BOTTOM/ISO/DIMETRIC/TRIMETRIC`（纯线性正交矩阵，无平移）；
  `DRAWVIEW` 的 `VIEW_<direction>` 副本与 `DRAWVIEW STANDARD` 的 `VIEW_FRONT`/`VIEW_RIGHT` 都用它；
  `VIEW_TOP` 副本使用 identity。
- `Transform3::apply_point` / `apply_vector`（`crates/cad-domain/src/lib/lib_mesh.rs`）；`DRAWVIEW` 用
  `flatten` 丢弃深度 z；viewport 的 `model_to_paper` 是均匀缩放+平移（x/y 与 z 无关）。
- `selected_view_viewport`（`app_drawing_items_model.rs`）负责判定整实体选择同一 `VIEW_*` 层并匹配
  该层唯一未冻结的 viewport，本轮额外返回所选层的方向旋转。

## 2. 实现

### `crates/cad-app/src/app_drawing_items_model.rs`

- 新增 `view_layer_rotation(layer_name)`（`pub(crate)` 供测试直接核对映射）：`VIEW_TOP` → identity；
  其它 `VIEW_<token>` → `projection_rotation(token)`；未知 token / 非 `VIEW_` 前缀 → `None`。
- `selected_view_viewport` 返回 `Option<(SupportedView<'a>, Transform3)>`；所选层方向无法映射时返回
  `None`，调用方回退第一受支持视图 + identity。
- `draw_model_items`：`(viewport, rotation)` 由选中视图或 `first_supported_view + Transform3::identity()`
  得到；未选、`VIEW_TOP`、模型/混合/不可映射/跨图纸回退均为 identity（与既有行为逐字兼容）。
- 新增 `flatten_view_point(rotation, point)`：`rotation.apply_point(p)` 后 z 置 0（与投影副本 flatten 一致）。
- 各几何分支：
  - **LINE**：`a/b = viewport.model_to_paper(flatten_view_point(&rotation, start/end))`；`distance` 保持真 3D
    长度；inside/key/plan 不变。
  - **CIRCLE**：`normal_faces_view(&rotation.apply_vector(normal))`；圆心 `view_center =
    flatten_view_point(&rotation, center)`；`paper_center = model_to_paper(view_center)`；半径端点直接在
    视图面构造 `view_center + (radius, 0, 0)` 再送入 viewport（identity 时与旧 `center + (radius,0,z)` 等价）；
    `diameter = 2*radius` 保持原值；key 用旋转后 paper center/radius。
  - **ARC**：旋转后法向 `normal_faces_view`；`view_center` 同上；模型 `mid = arc_point(center, normal,
    radius, mid_angle)` 再旋转压平送入 viewport；key 的 `start/sweep` 保持原模型值；`radius` 保持原值。
  - **ELLIPSE**：`view_center`（旋转压平）/`view_normal`（旋转）/`view_major`（旋转）送入
    `plan_ellipse_major_dimension`（其内部按旋转后法向做 `normal_faces_view`）；key 的 paper center 用
    旋转后 view_center；`diameter` 来自旋转后长轴长度（正交旋转保长，`Ø.2f` 格式不变）。
- 诊断文案（`drawing.model_items`）逐字未改；无新命令 ID / schema / i18n 键 / 依赖。
- `DRAWSMARTDIM` 不改。

### 文档

- `AGENTS.md` DRAWMODELITEMS 句补：选中 `VIEW_<DIR>` 时先按 `DRAWVIEW` 同款 `projection_rotation`
  旋转压平模型点/曲线法向/轴再送入该 viewport（与副本投影一致），`VIEW_TOP`/未选/回退为 identity；
  模型测量值保持真实模型尺寸；旋转后法向不面向视图的圆/弧/椭圆跳过。
- 本文件（lane 记录，NOT RUN）。

## 3. 测试

### 3.1 更新 `crates/cad-app/src/tests/drawing/model_items_view.rs`（旧 → 新）

既有 fixture 都是平面 XY 矩形，按真实 FRONT/RIGHT 旋转后投影退化/重叠，断言按新事实精算更新：

1. `model_items_with_a_selected_front_view_copy_use_the_right_band_viewport`
   - 旧：平面 XY 矩形 `(-50,-30)-(50,30)` 选 `VIEW_FRONT` → **16 objects**（4 条线×4 行）、诊断
     `wrote 4 linear dimension(s)`、与未选 baseline 的 objects/texts/消息相等。
   - 新：FRONT 把 (x,y,0) 映到 (x,0,-y)：两条水平边重叠去重为一条、两条竖直边退化点写前被跳过 →
     **4 objects**（1 条线性尺寸：尺寸线+两刻度+文本），文本仅 `"100.00"`（真 3D 长度），诊断
     `wrote 1 linear dimension(s)`；尺寸线端点用 `view_point("FRONT", ...)` + viewport[1]
     `model_to_paper` 计算并仍校验位于右带 viewport 裁剪区；未选 baseline 仍为 **16 objects** /
     `wrote 4 linear dimension(s)` / 文本 `["100.00","100.00","60.00","60.00"]`。
   - `paper_texts` 辅助改为 `annotation_texts`（纸面 draw_order ≥ 100，排除标题栏 TEXT）以便精确比较。
2. `two_copies_on_the_same_view_layer_still_use_that_view_viewport`
   - 旧：**16 objects** → 新：**4 objects**（同上 FRONT 退化/去重）；仍断言全部落点在前视图 viewport 裁剪区内。
3. `standard_front_selection_uses_the_second_viewport`
   - 旧：**16 objects**，尺寸线按原 p(-50,-10)→p(50,-10) → 新：**4 objects**，文本 `["100.00"]`，
     尺寸线端点改用 `view_point("FRONT", p(...))`；clip/band 位置断言保持（仍校验第二视口带内）。
4. `standard_right_selection_uses_the_third_viewport`
   - 旧：矩形 `(-10,-30)-(10,30)` 选 `VIEW_RIGHT` → **16 objects**，尺寸线按 p(-10,-30)→p(10,-30) →
     新：RIGHT 把 (x,y,0) 映到 (y,0,-x)：底/顶水平边退化为点，右/左竖直边重叠去重，仅第 2 条线存活
     （真 3D 长度 60）→ **4 objects**，文本 `["60.00"]`，尺寸线端点用
     `view_point("RIGHT", p(10,-30))`/`p(10,30)`；viewport 裁剪区断言保持。
5. 以下测试保持不变（identity 行为逐字保持）：
   - `top_view_model_and_mixed_view_layer_selections_fall_back_to_the_first_view`（VIEW_TOP/模型/混合/
     instance 回退）；
   - `view_layers_without_a_matching_viewport_fall_back_to_the_first_view`（VIEW_CUSTOM/跨图纸回退）。
   `model_items.rs` / `model_items_curves.rs` / `model_items_filter.rs` / `model_items_after_view.rs` 未改断言。

### 3.2 新增 `crates/cad-app/src/tests/drawing/model_items_projection.rs`（已注册 `tests/drawing/mod.rs`）

- `view_layer_rotation_maps_top_to_identity_and_declines_unknown_tokens`：`VIEW_TOP` identity；8 个方向复用
  `projection_rotation`；`VIEW_CUSTOM`/`0` 返回 None。
- 3D 线 fixture `X(-50,-30,10)->(50,-30,10)`、`Y(-50,-30,0)->(-50,30,0)`、`Z(0,0,0)->(0,0,20)`：
  - `front_selection_rotates_3d_lines_before_projecting`：X/Z 存活（文本 `100.00`/`20.00`），Y 边-on 跳过；
    尺寸线与文本位置按 FRONT 旋转 + viewport[1] 精算，8 objects，`wrote 2 linear dimension(s)`。
  - `right_selection_rotates_3d_lines_before_projecting`：Y/Z 存活（`60.00`/`20.00`），X 边-on 跳过；
    8 objects，`wrote 2 linear dimension(s)`。
  - `iso_selection_projects_all_three_axis_lines`：三条线均非退化，文本 `100.00`/`20.00`/`60.00`
    （模型真值），12 objects，`wrote 3 linear dimension(s)`。
- 曲线：
  - `front_selection_dimensions_face_on_curves_and_skips_edge_on_ones`：FRONT 下 XZ 平面（normal +Y）
    CIRCLE r10 / ARC r5 / ELLIPSE major10 ratio0.5 旋转后法向 ±Z → 生成 `Ø20.00`/`R5.00`/`Ø20.00`
    （文本真模型值），XY 平面（normal +Z）三类曲线旋转后法向非 ±Z → 跳过；6 objects，`wrote 3 dimension(s)`；
    直径/半径/长轴 leader 端点与文本位置均按旋转后坐标精算。
  - `right_selection_skips_the_xy_circle_and_dimensions_a_yz_circle`：RIGHT 下 XY 圆（normal +Z）跳过、
    YZ 圆（normal +X）生成 `Ø20.00`；2 objects。
  - `iso_selection_skips_the_tilted_xy_circle_and_dimensions_the_z_line`：ISO 下 XY 圆（normal +Z）旋转后
    法向非 ±Z 跳过，Z 线写 `20.00`；4 objects，`wrote 1 dimension(s)`。

## 4. 主控验证命令（NOT RUN，待主控运行）

```bash
cargo test -p cad-app --lib model_items --locked
cargo test -p cad-app --lib draw_smart --locked
cargo test -p cad-app --lib smart_dim --locked
cargo test -p cad-app --lib drawing --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-architecture.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

## 5. 风险点 / 证据边界

- 本轮 lane **NOT RUN**：所有断言/坐标均为按源码公式手工推导，需主控实际运行确认。
- 选中视图旋转后，平面模型在侧向投影会退化/重叠（既有 r242 测试 16→4 即此）；这是与 `DRAWVIEW`
  投影副本一致的新事实，未放宽断言（改为精确新值 + 新增 3D fixture）。
- `VIEW_<direction>` 为未知 token（如手工 `VIEW_CUSTOM`）即使 viewport 未冻结也回退第一视图 identity
  （保守）；默认 `MAKEDRAWING` viewport 冻结既有 `VIEW_*` 层，照旧回退。
- 旋转后法向不面向视图的圆/弧/椭圆（侧视 XY 圆、ISO 倾斜圆等）跳过，与既有 `normal_faces_view` 规则一致。
- 模型测量值仍为真实模型尺寸；诊断消息逐字未改，不区分视图。
- 行数：`app_drawing_items_model.rs` 686、`model_items_view.rs` 699、`model_items_projection.rs` 729
  （均 ≤1000）；未触碰 998/999/989/992/954/859 边缘文件。无渲染/像素/真实 GPU 证据；`DRAWSMARTDIM` 不变。

## 主控验证修正（2026-12-28）

- `app_drawing_items_model.rs`：`selected_view_viewport` 返回 `(SupportedView, rotation)`，与原 `first_supported_view`（`(Box<ViewportTransform>, &overrides)`）嵌套 → 解构改为 `let ((viewport, _), rotation)`；`cargo fmt --all`。
- 主控验证：`cargo check -p cad-app --all-targets --locked` 通过；`cad-app --lib model_items` 36 passed、`--lib drawing` 2757、`--lib view` 616、`cad-app --lib` 5423 / 3 ignored、`cad-ui-core --lib` 1612 / 1 ignored、10-crate clippy、fmt、门禁（i18n 11097、file-size 7491、architecture 42）通过。
