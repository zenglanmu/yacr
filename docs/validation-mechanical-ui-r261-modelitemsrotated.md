# 机械设计域能力复刻第 261 轮：`DRAWMODELITEMS` 选中 `DRAWVIEW ... ROTATE` 旋转副本视图（lane `modelitemsrotated`，2026-12-28）

**验证状态：NOT RUN。** 本 lane 只编辑文件并执行 `git status`/`git diff`/`git commit`，未运行任何
`cargo test` / `cargo check` / `cargo build` / `cargo clippy` / `cargo fmt`、`npm test` / `npm run build` /
`tsc`、截图或其它构建/运行验证；下列测试与门禁结果由主控在合并后运行并记录。

分支：`solidworks/r261-modelitemsrotated`；基线：`main` `24bad3114`（含前 260 轮）。

## 1. 改动文件

| 文件 | 变化 |
|---|---|
| `crates/cad-app/src/lib/lib_document.rs` | 345→**357 行**：`Application` 新增 `pub(crate) drawing_view_rotations` 内存字段（见 §2）；`Default` 仍走 `Application::new()` |
| `crates/cad-app/src/application.rs` | 261→**263 行**：`Application::new()` 初始化空 `BTreeMap` |
| `crates/cad-app/src/app_drawing_view.rs` | 920→**941 行**：`draw_view` 在 `ROTATE` 分支保留旋转前投影包围盒中心；分配层 id 后、commit 前清除该层旧记录，commit 成功后写入 `(角度, 中心)`；未旋转/`ROTATE 0` 分支不写入（旧键已清）；`draw_standard_views` commit 后清除三层的旧记录（见 §2） |
| `crates/cad-app/src/app_drawing_items_model.rs` | 674→**754 行**：新增 `rotate_view_point`/`rotate_view_vector`/`displayed_copy_layer`；`selected_view_viewport` 返回选中 `LayerId`；`draw_model_items` 查会话记录并把额外纸面旋转复用到 LINE/CIRCLE/ARC/ELLIPSE（见 §3） |
| `crates/cad-app/src/host/documents.rs` | 283→**286 行**：`reset_for_new_content` 清空 `drawing_view_rotations`（Open/New/Close/替换文档后记录不跨文档残留） |
| `crates/cad-app/src/tests/drawing/model_items_rotated.rs` | 新增 **703 行**：5 个新测试（见 §4） |
| `crates/cad-app/src/tests/drawing/mod.rs` | 710→**715 行**：注册 `mod model_items_rotated` 及注释 |
| `AGENTS.md` | `DRAWMODELITEMS` 句补充：选中由 `DRAWVIEW ... ROTATE` 生成的 `VIEW_*` 复制层时按会话内记录的 `(角度, 旋转前投影包围盒中心)` 在 viewport 之前再做纸面内旋转；`ROTATE 0`/未旋转/`DRAWVIEW STANDARD`/提交失败/重画无旋转视图清除；仅内存、不随 `.ymodel` 保存，重开后回退旧未旋转投影（限制） |
| `docs/validation-mechanical-ui-r261-modelitemsrotated.md` | 本文件（NOT RUN） |

无新命令 ID/参数/schema/minor/插件/依赖/i18n 键；无前端改动；`docs/compatibility.md` 与
`docs/mechanical-command-target.md` 由主控更新。

## 2. 会话记录：键、写入与清理

字段（`Application`，`pub(crate)`）：

```rust
pub(crate) drawing_view_rotations: BTreeMap<
    (DocumentId, cad_domain::LayoutId, cad_domain::LayerId),
    (f64, (f64, f64)),
>,
```

- 键：`(document_id, layout_id, front_layer)`；`front_layer` 是 `DRAWVIEW` 为 `VIEW_<dir>` 副本分配的
  `LayerId`（`VIEW_TOP` 与其它图层不记）。值：`(degrees, (center_x, center_y))`，`degrees` 为请求的任意
  有限度数值（不归一化，与 `DRAWVIEW` 旋转矩阵一致），中心为旋转前投影副本包围盒中心
  `((front_min.x+front_max.x)*0.5, (front_min.y+front_max.y)*0.5)`。
- 写入：仅 `draw_view` 的 `rotate_angle = rotate.filter(|a| *a != 0.0)` 为 `Some` 时，在 `publish_candidate`
  **成功之后**写入。未旋转、`ROTATE 0` 不写入。
- 清理：
  1. `draw_view` 在 `publish_candidate` 之前无条件 `remove` 该 `front_layer` 的键；提交失败时旧键已被清，
     不会留下旋转记录；无旋转/`ROTATE 0` 在成功提交后也不会再写回，因此该层回退未旋转行为。
  2. `draw_standard_views`（`DRAWVIEW STANDARD`，不允许 `ROTATE`）在提交后清除 `top_layer`/`front_layer`/
     `right_layer` 三层的旧键，避免 undo 后重用层 id 时误用旧记录。
  3. `HostController::reset_for_new_content`（`close_document`、Open/New 替换、快照安装等共用）清空整张
     map，保证文件重开/文档替换后记录丢失、选中旋转视图回退旧行为。
- 不持久化：`.ymodel` 不读写该字段；save/open 往返后 map 为空（`reset_for_new_content` 清空），旋转视图
  在重开后只能按未旋转投影处理，这是本轮如实的限制（见 §6）。

## 3. `DRAWMODELITEMS` 的额外旋转应用

1. `selected_view_viewport` 的返回值由 `(SupportedView, Transform3)` 改为
   `(SupportedView, Transform3, LayerId)`；旋转/视图/裁剪验证规则不变。`draw_model_items` 在选中成功时用
   `(document_id, layout, selected_layer)` 查 `self.drawing_view_rotations`；未选/无效选择回退到
   `first_supported_view` 时，用 `displayed_copy_layer(drawing, view.1)` 求该 viewport 唯一未冻结的复制几何层
   再查同一 map（当前命令下第一个受支持 view 通常显示 `VIEW_TOP`，无记录 → `None`）。
2. 投影管道新增 `to_paper(view_point) = viewport.model_to_paper(rotate_view_point(view_point, extra_rotation))`，
   其中 `rotate_view_point` 对已进入该视图投影平面的点（`flatten_view_point` 后）按 `(angle, (cx, cy))` 做
   与 `DRAWVIEW` 副本 `transform_geometry` 完全同式的 XY 旋转：`rad = degrees.to_radians()`、
   `x = cx + cos*dx - sin*dy`、`y = cy + sin*dx + cos*dy`、`z` 不变；`degrees` 不归一化。`None` 逐字返回
   输入点（未旋转路径与原实现逐字相同）。
   - **LINE**：`a = to_paper(flatten(start))`、`b = to_paper(flatten(end))`；`inside` 过滤、`ItemKey` 去重、
     `distance` 真实模型长度、`DIM_OFFSET=6` 偏移与越界翻转保持旧逻辑。
   - **CIRCLE**：`view_center = flatten(center)`；`paper_center = to_paper(view_center)`；
     `radius_edge = to_paper(view_center + (radius, 0, 0))`；`paper_radius` 与 `inside`/去重/直径值保持旧逻辑
     （中心与半径边缘同受旋转，纸面半径不变）；`normal_faces_view` 仍用投影旋转后的法向（Z 轴纸面旋转不改变
     其 x/y=0 判定）。
   - **ARC**：`paper_center = to_paper(view_center)`；`mid = arc_point(model center/normal/radius, start+sweep/2)`
     仍在模型帧计算，`paper_mid = to_paper(flatten(mid))`；`inside`、`paper_radius`、去重键与真实半径值保持；
     圆弧中点随副本整体旋转到旋转后位置。
   - **ELLIPSE**：`view_normal = rotate_view_vector(rotation.apply_vector(normal), extra)`、
     `view_major = rotate_view_vector(rotation.apply_vector(major_axis), extra)`（纸面 Z 轴旋转，保留 z 分量，
     真实长轴直径不变）、`view_center = rotate_view_point(flatten(center), extra)`；送入既有
     `plan_ellipse_major_dimension(&view_center, &view_normal, &view_major, ratio, start, sweep, viewport)`
     （helper 内部 `paper_center/paper_plus` 即 `viewport.model_to_paper(旋转后中心/中心+长轴)`），随后
     `paper_center = viewport.model_to_paper(view_center)` 用于 `ItemKey` 去重；无法面向视图/非整圈等拒绝
     由 helper 原样返回并 `continue`。
3. 纸面越界跳过（`inside`、`on_sheet`、`generated_on_sheet`）、`MODEL_ITEM_CAP=64`、`drawitem.cap`/
   `drawitem.nothing` 诊断、`ItemKey` 同几何去重、模型测量值（LINE 长度/CIRCLE 直径/ARC 半径/ELLIPSE 长轴直径）
   全部保持。`viewport.paper_bounds()`/裁剪区与 `layer_overrides` 不因额外旋转改变（viewport 本身已按旋转后
   包围盒 fit）。
4. 诊断文案不变（`drawing.model_items`，`wrote N dimension(s)/linear dimension(s)` 等），未新增自动诊断。

## 4. 新增测试矩阵（`model_items_rotated.rs`）

辅助：`app_with_model`/`run_command`/`execute`/`drawview_rotated`（`scale=1.0` + `rotate`）/
`view_copy`/`rotation_record`（按 `(DocumentId(1), active layout, 层名)` 查 map）/`viewport_transform`/
`written_entities`/`written_texts`/`written_geometries`/`assert_has_line`/`assert_has_text`，以及按
`DRAWMODELITEMS` 写入规则复算的 `expected_dimension_line(_from_points)`（6 mm 法向偏移、越界翻转、1.6 mm
文字偏移）、`expected_diameter_leader`（45° rim + 4 mm）、`expected_arc_leader`（旋转后 midpoint + 4 mm）、
`expected_ellipse_leader`（旋转后长轴端点 + 4 mm）。

1. `unrotated_and_rotate_zero_views_match_and_record_nothing`：
   - 模型 LINE `(0,0,0)→(10,0,0)`；分别 `DRAWVIEW FRONT`（无 ROTATE）与 `DRAWVIEW FRONT ROTATE 0`，
     选中 `VIEW_FRONT` 副本执行 `DRAWMODELITEMS`；
   - 两次 `rotation_record == None`；各 4 个对象、文字 `["10.00"]`；尺寸线/文字等于按未旋转投影和该 viewport
     复算的期望；两次写入几何逐项相等（`ROTATE 0` 与未旋转输出逐字一致）。
2. `front_rotate_90_moves_the_line_dimension_to_the_rotated_copy`：
   - 同一 LINE 分别无旋转与 `ROTATE 90`；旋转后 `rotation_record == Some((90.0, (5.0, 0.0)))`（旋转前投影
     包围盒中心 `(5,0)`）；
   - 两输出对象数相同（4）、文字均 `["10.00"]`（真实长度）；写入几何集合不同（位置随副本旋转）；
   - 旋转输出含有按 `extra = Some((90.0, (5.0, 0.0)))` 复算的尺寸线和文字；且不含按
     `extra = None`（同 viewport）复算的尺寸线（不会落在未旋转位置）。
3. `front_rotate_90_rotates_line_circle_arc_and_ellipse_dimensions`：
   - 模型 LINE `(0,0,0)→(10,0,0)` + FRONT 面向视图的 CIRCLE（center `(0,0,10)`、normal `(0,1,0)`、r=10）、
     ARC（center `(0,0,10)`、normal `(0,1,0)`、r=5、start 0、sweep π）、ELLIPSE（center `(0,0,10)`、
     normal `(0,1,0)`、major `(10,0,0)`、ratio 0.5、整圈）；`DRAWVIEW FRONT ROTATE 90`；
   - `rotation_record == Some((90.0, (0.0, 10.0)))`（混合投影包围盒中心）；`DRAWMODELITEMS` 写 10 个对象
     （LINE 4 + 其余各 2），文字排序 `["10.00","R5.00","Ø20.00","Ø20.00"]`（真实测量值）；
   - 逐一断言：旋转后 LINE 尺寸线/文字、圆 leader rim→anchor 与 `Ø20.00`、弧 leader mid→anchor 与 `R5.00`、
     椭圆 leader 长轴端点→anchor 与 `Ø20.00` 均等于按 `extra = Some((90.0, (0.0, 10.0)))` 复算的期望位置；
     诊断 `drawing.model_items` 含 `wrote 4 dimension(s)` 与 `visible model geometry`。
4. `redrawing_a_view_without_rotation_clears_the_rotation_record`：
   - 对 `redraw ∈ {None, Some(0.0)}`：LINE fixture → `MAKEDRAWING` → `DRAWVIEW FRONT ROTATE 90`
     （断言记录 `Some((90.0, (5.0, 0.0)))`）→ `Undo`；
   - 预先向 map 写入未来 `VIEW_FRONT` 层（`drawing.next_layer_id().0 + 1`）的陈旧记录
     `(45.0, (1.0, 2.0))`，再执行无旋转/`ROTATE 0` 的 `DRAWVIEW FRONT`；断言该键已被删除且按层名查
     `rotation_record == None`；
   - 选中新 `VIEW_FRONT` 副本执行 `DRAWMODELITEMS`：4 对象、`["10.00"]`，尺寸线/文字等于未加额外旋转的
     期望位置（回退未旋转投影）。
5. `unselected_first_view_fallback_ignores_the_front_rotation_record`：
   - `DRAWVIEW FRONT ROTATE 90` 后清空选择（`session.selection.clear()`）执行 `DRAWMODELITEMS`；
   - 仍按第一个受支持视图（viewport 0 顶部视图，identity 投影、无额外旋转）写 4 个对象、`["10.00"]`，
     尺寸线/文字等于用 viewport 0 对 `(0,0,0)→(10,0,0)` 按顶层投影复算的位置；不套用 `VIEW_FRONT` 的记录。

## 5. 旧测试同步（逐个旧 → 新）

**无旧测试改动。** `model_items*.rs`、`view_rotate.rs` 及全部其它既有测试未改；未旋转路径在
`extra_rotation == None` 时 `rotate_view_point`/`rotate_view_vector` 原样返回输入，`selected_view_viewport`
仍返回相同 `(viewport, rotation)`，`displayed_copy_layer` 对无复制层/未旋转视图返回不产生记录的层或 `None`，
因此现有 `DRAWMODELITEMS` 断言（位置、对象数、文字、诊断、去重、cap、过滤、copy-view 选择）逐字保持。
`view_rotate.rs`（DRAWVIEW 自身 90/30/45 度旋转、ROTATE 0、STANDARD 拒绝、非有限拒绝）不受影响：
`draw_view` 只新增 map 记录与提交前清键，不改变副本几何、viewport 矩阵或诊断文本。

## 6. 限制（如实记录）

1. 旋转记录仅存在于当前进程的 `Application` 内存；不写 `.ymodel`，不随保存/重开恢复。重开文件后所有
   `VIEW_*` 选择都按未旋转投影处理（旧行为），旋转副本的 `DRAWMODELITEMS` 结果会落在未旋转几何位置，与
   副本不一致；文档/后续轮次若需持久化须另立 schema/minor。
2. 记录仅对 `VIEW_<dir>` 复制层生效（`SECTION_*`/`DETAIL_*` 无 `ROTATE` 概念）；`DRAWVIEW STANDARD` 永远
   无旋转记录。
3. undo `DRAWVIEW ROTATE` 本身不清 map（redo 可恢复并继续匹配同层 id）；但随后无旋转重画或
   `DRAWVIEW STANDARD` 会清对应层 id 记录，文档关闭/重开/替换由 `reset_for_new_content` 清空整张 map。
   层 id 单调递增（`next_layer_id`），正常同一会话内不会重用已撤销层 id；测试用预埋键显式覆盖清理逻辑。
4. 同一 `DRAWVIEW` 图纸最多两个 viewport（一个 side view）；多视图图层/不可映射/无效选择的回退规则不变，
   额外旋转只在唯一选中且被会话记录的层上生效。

## 7. 主控验证命令

```bash
cargo test -p cad-app --lib model_items
cargo test -p cad-app --lib draw_model
cargo check -p cad-app --all-targets --locked
# 10-crate clippy（按主控既定 crate 列表，-D warnings）
cargo fmt --all -- --check
python3 scripts/check-architecture.py
python3 scripts/check-tauri-capabilities.py
python3 scripts/check-fixture-manifest.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py && python3 scripts/test-check-file-naming.py
python3 scripts/check-command-docs.py && python3 scripts/test-check-command-docs.py
python3 scripts/check-i18n.py
cargo check --workspace --all-targets --locked
cargo check --workspace --lib --target wasm32-unknown-unknown --locked
```

## 8. 风险点

1. **未编译/未 fmt/clippy**：本 lane 未运行任何 cargo/npm 命令。新代码的借用/类型推断（`selected.map` →
   `or_else(first_supported_view)` 的 `SupportedView<'a>` 生命周期、`displayed_copy_layer` 的
   `&BTreeMap<LayerId,bool>` 参数、闭包 `to_paper` 与后续 `viewport.as_ref()` 共享借用）按 `cargo` 检查
   前需主控首次编译确认；手工排版可能与 `cargo fmt --check` 有差异。
2. **测试对层号分配的假设**：`redrawing_a_view_without_rotation_clears_the_rotation_record` 用
   `drawing.next_layer_id().0 + 1` 预埋未来 `VIEW_FRONT` 层键，依赖 `draw_view` 固定 `top = next_layer_id()`、
   `front = top + 1` 且 undo 不回退层计数器的现状；若未来层分配改动需同步测试（同时说明清理逻辑本身在
   `draw_view` 提交前无条件 remove）。
3. **当前首个受支持视图回退**：`draw_model_items` 回退 `first_supported_view` 时会查该 viewport 唯一未冻结
   复制层（`displayed_copy_layer`）的记录；当前 `DRAWVIEW`/`STANDARD` 布局的第一个 viewport 都显示
   `VIEW_TOP`（无记录），所以实际等价旧行为；若未来命令让首 viewport 显示被 `ROTATE` 的复制层，则该回退
   也会应用其旋转（与“按该视图的选择”语义一致，但属于当前命令组合未覆盖的新组合）。
4. **测试几何/纸面适配**：旋转 90 的 LINE 与混合曲线 fixture 依赖生成的尺寸实体落在 A4 图纸内；
   若主控运行发现 `drawitem.nothing` 或对象数变化，应检查视口 fit/偏移翻向（已完成期望 helper 与 writer
   同式复算，但未运行验证）。

## 主控验证（2026-12-29）

- `cargo fmt --all` 格式化 `lib_document.rs`/`model_items_rotated.rs`；`cargo fmt --all -- --check` 通过。
- 主控验证：`cad-app --lib model_items` 45 passed、`cad-app --lib` 5488 / 3 ignored、`cad-ui-core --lib` 1616 / 1 ignored、10-crate clippy、fmt、门禁（i18n 11105、file-size 7501、architecture 42）通过；本轮无前端改动（沿用 `npm test` 6763 基线）。
