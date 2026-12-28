# 机械设计域能力复刻第 262 轮：`DRAWMODELITEMS` 倾斜 CIRCLE/ARC 按投影椭圆/椭圆弧位置生成尺寸（lane `tiltedcurves`，2026-12-28）

**验证状态：NOT RUN。** 本 lane 只编辑文件并执行 `git status`/`git diff`/`git commit`，未运行任何
`cargo test` / `cargo check` / `cargo build` / `cargo clippy` / `cargo fmt`、`npm test` / `npm run build` /
`tsc`、截图或其它构建/运行验证；下列测试与门禁结果由主控在合并后运行并记录。

分支：`solidworks/r262-tiltedcurves`；基线：`main` `68d664ecf`（含前 261 轮，含 r261 的
`DRAWVIEW ... ROTATE` 额外旋转记录）。

## 1. 改动文件

| 文件 | 变化 |
|---|---|
| `crates/cad-app/src/app_drawing_items_model.rs` | 752→**826 行**：CIRCLE/ARC 分支不再用 `normal_faces_view` 一律跳过倾斜曲线；按视图法向单位化的 `(nx, ny, nz)` 分成 facing（旧圆/弧路径）、边缘侧视（跳过）、倾斜（CIRCLE 走 `ModelItem::Ellipse`，ARC 走既有 `ModelItem::Arc` 但 leader 用投影弧中点）；r261 的 `extra_rotation` 在新路径继续应用（见 §2） |
| `crates/cad-app/src/tests/drawing/model_items_tilted_curves.rs` | 新增 **617 行**：4 个新测试（见 §4） |
| `crates/cad-app/src/tests/drawing/model_items_projection.rs` | 722→**784 行**：模块注释更新；新增 `expected_tilted_circle_leader`；旧测试 `iso_selection_skips_the_tilted_xy_circle_and_dimensions_the_z_line` 更名并同步新事实（见 §3） |
| `crates/cad-app/src/tests/drawing/mod.rs` | 715→**719 行**：注册 `mod model_items_tilted_curves`（含 3 行注释） |
| `AGENTS.md` | `DRAWMODELITEMS` 句更新：倾斜圆/弧按投影椭圆/椭圆弧位置生成尺寸（真实直径/半径；侧视边仍跳过；源码 ELLIPSE 行为不变） |
| `docs/validation-mechanical-ui-r262-tiltedcurves.md` | 本文件（NOT RUN） |

无新命令 ID/参数/payload/schema/minor/插件/依赖/i18n 键；无前端改动；`docs/compatibility.md` 与
`docs/mechanical-command-target.md` 由主控更新。

## 2. 几何规则（`draw_model_items`）

对每个模型 CIRCLE/ARC，先取 `view_normal = rotation.apply_vector(normal)`（`rotation` 是选中的
`VIEW_<dir>` 层方向旋转或第一视图 identity），再按 `normal_len = |view_normal|` 归一化；法向长度
非有限或 `<= 1e-12` 跳过（与旧 `normal_faces_view` 的退化拒绝一致）。`nz = view_normal.z / normal_len`。

### 2.1 CIRCLE

- **Facing（`normal_faces_view(&view_normal)` 为真，即 |nx|,|ny| ≤ 1e-9，|nz|≈1）**：保留旧路径逐字不变：
  `view_center = flatten_view_point(&rotation, center)`，`paper_center = to_paper(view_center)`，
  半径边缘点 `to_paper(view_center + (radius, 0, 0))`，`paper_radius = hypot(edge - center)`，
  `ModelItem::Circle { center, paper_radius, diameter = 2·radius }`（45° rim leader + `Ø` 文本）。
- **侧视（`|nz| <= 1e-9`）**：跳过，不生成项（投影退化为线段）。
- **倾斜（其余，即 0<|nz|<1）**：
  - `view_center = rotate_view_point(flatten_view_point(&rotation, center), extra_rotation)`；
  - `normal_xy = hypot(nx, ny)`；非有限或 `<= 1e-9` 跳过；
  - 投影椭圆长轴向量（view 坐标，长度 = 真实半径 `r`）：
    `major_view = r · (-ny, nx, 0) / hypot(nx, ny)`（在圆平面内、垂直于法向的纸面投影）；
  - `view_major = rotate_view_vector(major_view, extra_rotation)`（无平移，z 保留=0）；
  - `ratio = |nz|`（minor/major 半轴比；倾斜非 facing 时落在 (0,1]）；
  - 调用既有 `plan_ellipse_major_dimension(&view_center, &paper_normal, &view_major, ratio, 0.0, TAU, viewport.as_ref())`。
    **注意**：helper 的 `normal` 仅用于 `normal_faces_view` 朝向校验；倾斜圆投影后的椭圆位于纸面，
    其自身平面法向是 ±Z，因此传 `paper_normal = (0, 0, sign(nz))`，倾斜信息由 `view_major` 与
    `ratio` 承载。`view_major` 长度 `r` → helper 算出的 `diameter = 2·r`（真实直径，不是投影缩短值）；
    helper 规划 `paper_major = viewport.model_to_paper(view_center + view_major)`、4 mm 锚点偏移与
    paper_bounds 内检查；出错（含视图裁剪外）→ 跳过，不新增诊断；
  - 去重键 `ItemKey::Ellipse(round(paper_center.x), round(paper_center.y), round(paper_major.x),
    round(paper_major.y), round(diameter), round(ratio))`；超出 `MODEL_ITEM_CAP` → `drawitem.cap`；
  - 写入 `ModelItem::Ellipse(planned)`（既有椭圆长轴直径 leader + `Ø` 文本，值 `Ø2r`）。
- 投影源 ELLIPSE 分支完全未改：仍按原 `normal_faces_view` 规则（倾斜源椭圆继续跳过）。

### 2.2 ARC

- **Facing 与倾斜共用同一投影路径（旧 facing 结果逐字不变）**；`|nz| <= 1e-9`（侧视）跳过；
  法向退化跳过：
  - `view_center = flatten_view_point(&rotation, center)`，`paper_center = to_paper(view_center)`（含
    extra 旋转；不在 `inside` 内跳过）；
  - `mid = arc_point(center, normal, radius, start + sweep/2)`，
    `paper_mid = to_paper(flatten_view_point(&rotation, mid))`（含 extra 旋转；不在 `inside` 内跳过）；
  - `paper_radius = hypot(paper_mid - paper_center)`，**仅用于退化判定**（投影后弧中点与中心距离，
    不是真实半径值）；非有限或 `<= 1e-9` 跳过；
  - `ModelItem::Arc { mid: (paper_mid.x, paper_mid.y), radius }`，其中 `radius` 是真实模型半径 →
    文本 `R<radius>.2f`（如 `R5.00`）；leader 从投影后的弧中点到 `mid + (4, 4)`；
  - 去重键、`MODEL_ITEM_CAP` 与旧规则相同。

### 2.3 测量值与其它规则

- 模型测量值保持真实：CIRCLE 倾斜项 `diameter = 2r`（文本 `Ø`）、ARC `radius = r`（文本 `R`）；
  LINE 真三维长度、源 ELLIPSE 长轴直径不变。
- `ModelItem` 枚举、实体写入 helper（`diameter_dimension_entities` / `radius_dimension_entities` /
  `ellipse_major_dimension_entities`）、draw_order 顺序、cap、去重、`generated_on_sheet`/viewport
  `paper_bounds` 过滤、`drawitem.nothing`/`drawitem.cap` 与 `drawing.model_items` 诊断消息均未改。
- r261 的 `extra_rotation`（`Application::drawing_view_rotations`）在 CIRCLE 倾斜路径对
  `view_center` 用 `rotate_view_point`、对 `major_view` 用 `rotate_view_vector`（z 保留 0），再送入
  `plan_ellipse_major_dimension`；ARC 路径沿用 `to_paper` 闭包（该闭包本来就在
  `viewport.model_to_paper` 之前应用 `rotate_view_point`）；LINE/源 ELLIPSE 旧路径不变。

## 3. 旧→新测试同步

仅 `crates/cad-app/src/tests/drawing/model_items_projection.rs` 的旧测试明确断言倾斜圆跳过，按新事实更新：

| 旧 | 新 |
|---|---|
| 测试名 `iso_selection_skips_the_tilted_xy_circle_and_dimensions_the_z_line` | 更名 `iso_selection_dimensions_the_tilted_xy_circle_and_the_z_line` |
| `outcome.objects.len() == 4`（Z 线 4 行，倾斜圆跳过） | `== 6`（Z 线 4 行 + 倾斜圆 projected-ellipse leader/text 2 行） |
| `written_texts == ["20.00"]` | `["20.00", "Ø20.00"]`（倾斜圆真实直径 Ø20.00） |
| 无圆 leader/text 位置断言 | 新增 `expected_tilted_circle_leader("ISO", ..., center (0,0,5), normal +Z, r=10)`：断言 leader 从投影椭圆长轴端点出发、文本 `Ø20.00` 在 4 mm 外锚点 |
| 诊断 `wrote 1 dimension(s)` | `wrote 2 dimension(s)` |

模块注释由“法向不面向视图的曲线跳过”更新为“侧视（edge-on）跳过；倾斜圆/弧按投影椭圆/椭圆弧位置生成尺寸”。
其余 `model_items_*` 旧断言保持不变：

- `model_items_curves::model_items_skips_off_plane_outside_and_degenerate_curves_but_keeps_the_line`：顶视 identity
  下 `normal = +X` 的圆 `|nz| = 0`，仍侧视跳过；测试事项不变。
- `model_items_projection::front_selection_dimensions_face_on_curves_and_skips_edge_on_ones`：FRONT 下 XY 圆/弧
  normal +Z 的 `nz = 0`，仍跳过；XZ 圆/弧 facing 走旧路径。
- `model_items_projection::right_selection_skips_the_xy_circle_and_dimensions_a_yz_circle`：RIGHT 下 XY 圆
  `nz = 0` 仍跳过；YZ 圆 facing。
- `model_items_rotated` 全部（FRONT 圆/弧/椭圆 normal +Y 为 facing，额外旋转保持 z 法向）不变。
- `model_items_after_view`、`model_items_view`、`model_items_copy_views`、`model_items_filter`、
  `model_items`、`sheet_view_region` 未涉及倾斜圆/弧，全部保持。

## 4. 新测试矩阵（`model_items_tilted_curves.rs`，4 项）

1. `iso_tilted_circle_and_arc_write_true_size_dimensions_at_projected_positions`
   - fixture：XY CIRCLE center (0,0,0) normal +Z r=5；XY ARC center (20,0,0) normal +Z r=5
     start=0 sweep=π/2；`MAKEDRAWING` + `DRAWVIEW ISO`，选中 `VIEW_ISO` 副本层，`DRAWMODELITEMS`。
   - 断言：4 objects（圆/弧各 leader+text）；`written_texts == ["R5.00", "Ø10.00"]`；viewport[1]；
     圆 leader 从 `paper_major = viewport.model_to_paper(view_center + r·(-ny,nx,0)/hypot)` 到 4 mm
     锚点、文本 `Ø10.00`；弧 leader 从
     `viewport.model_to_paper(view_frame_point("ISO", arc_point(..., mid)))` 到 4 mm 锚点、文本
     `R5.00`；诊断 `wrote 2 dimension(s)` / `visible model geometry`；entity_count +4。
2. `front_facing_circle_and_arc_keep_the_old_circular_radius_path`
   - fixture：XY CIRCLE center (50,40) normal +Z r=5；XY ARC center (20,50) normal +Z r=8 start=0 sweep=π/2；
     `MAKEDRAWING`（默认顶视 identity）、不选择直接 `DRAWMODELITEMS`。
   - 断言：4 objects；文本 `["R8.00", "Ø10.00"]`；圆 leader 用旧 45° rim 公式（paper center +
     paper_radius/√2）、文本在 rim+(4,4)；弧 leader 从 `paper_mid = viewport.model_to_paper(arc_point(...))`
     到 `mid+(4,4)`；诊断 `wrote 2 dimension(s)`。
3. `side_on_circle_and_arc_are_still_skipped`
   - fixture：XY CIRCLE center (0,0,5) normal +Z r=10；XY ARC center (0,0,10) normal +Z r=5
     start=0 sweep=π/2；`MAKEDRAWING` + `DRAWVIEW FRONT`，选中 `VIEW_FRONT` 副本层，`DRAWMODELITEMS`。
   - 断言：FRONT 下 `nz = 0`，圆/弧均跳过；返回 `drawitem.nothing` 且消息含
     `no visible model geometry to dimension`；revision/entity_count 不变；纸面无 `Ø`/`R` 前缀文本。
4. `iso_tilted_curves_with_extra_view_rotation_align`
   - fixture 同 1；`MAKEDRAWING` + `DRAWVIEW ISO ROTATE 30`，`rotation_record("VIEW_ISO")` 为
     `Some((30.0, center))`；选中 `VIEW_ISO` 副本层，`DRAWMODELITEMS`。
   - 断言：4 objects；文本 `["R5.00", "Ø10.00"]`；圆/弧位置按手工
     `rotate_view_point`/`rotate_view_vector`（30°、记录中心）复算的精确 leader/text 命中；旋转后输出
     不含未旋转投影的圆 leader；诊断 `wrote 2 dimension(s)`。

## 5. 主控验证命令（合并后运行，本 lane 未运行）

```text
cargo test -p cad-app --lib model_items
cargo test -p cad-app --lib draw_model
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-architecture.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

## 6. 边界与风险点

- 本 lane **未运行任何**编译/测试/格式化/门禁/截图；上表结果为 NOT RUN，需主控合并后实跑；
  `model_items_tilted_curves.rs` 的精确坐标公式与 `model_items_projection.rs` 更新测试未经
  `cargo test` 校验，属于主要风险点（尤其 viewport[1] 的 paper_bounds 内含性、旋转记录的
  bounds 中心、ISO 弧中点的 `arbitrary_axis` 约定）。
- `plan_ellipse_major_dimension` 未改；倾斜圆传的是投影椭圆自身的纸面法向 `(0,0,±1)` 而非原始
  倾斜法向（helper 只接受 facing 法向），倾斜由 `ratio = |nz|` 与 `major_view` 表达，已在 §2.1 记录。
- 侧视判定阈值 `|nz| <= 1e-9`、倾斜 `hypot(nx,ny) <= 1e-9` 与旧 `normal_faces_view` 的 1e-9
  阈值一致；退化法向/非有限跳过沿用旧规则，不新增诊断。
- 只改 `DRAWMODELITEMS`；`DRAWSMARTDIM` 模型源仍用旧的 facing 规则（本轮不改）；源 ELLIPSE
  倾斜跳过行为保持。
- 新测试未运行；`app_drawing_items_model.rs` 826 行、`model_items_tilted_curves.rs` 617 行（<1000），
  未触碰 998/999/989/986/970/968/957/900/859 边缘文件。

## 主控验证修正（2026-12-29）

- `cargo fmt --all` 格式化 `model_items_projection.rs`/`model_items_tilted_curves.rs`/`tests_commands.rs`。
- 主控验证：`cad-app --lib model_items` 49 passed、`cad-app --lib` 5498 / 3 ignored、`cad-ui-core --lib` 1620 / 1 ignored、10-crate clippy、fmt、门禁（i18n 11105、file-size 7505、architecture 42）通过。
