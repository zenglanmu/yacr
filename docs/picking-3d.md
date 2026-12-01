# 三维拾取（screen ray → hit test，F14/F05）

规范 v2.0 §3.1 F14 / §8.5；审计 F05（INSERT 实例区分）与 F14（三维直接几何拾取）。
本文记录 **CPU 精确拾取** 的实现契约、容差来源，以及**明确未实现**的部分。GPU 侧
渲染边界见 `docs/render-3d.md`，相机/投影见 `docs/view-3d.md`。

拾取是**纯 CPU 几何**，不依赖 GPU 回读（规范 §8.5），因此在 WebGL2 后端与无设备的
宿主中行为一致。实现分为两层：

- `cad-spatial::pick`：与数据库无关的射线命中数学（线段距离、三角形求交、最近命中合并）；
- `cad-app::picking`：把相机像素变成射线的数据库侧装配（遍历 model space、展开 INSERT、
  累积 `InstancePath`、从 `TolerancePolicy` 推导世界容差）。

## 管线

```
逻辑像素 ──Camera::screen_to_ray──▶ 世界 Ray3
                                    │
      cad-app::drawing_pick_items ──┤ 每个 PickItem = SelectionRef + 几何 + 累积变换
                                    ▼
                        cad_spatial::pick_closest
                                    │
                        最近的 PickHit + skipped[]（原因）
```

`pick_at_screen` 是端到端入口：像素无效/视口退化 → `InvalidInput`（绝不返回空命中
冒充成功）；射线或容差退化 → `InvalidInput`；其余情况返回
`PickReport { hit: Option<PickHit>, skipped: Vec<SkippedGeometry> }`。

### 深度排序

按**沿射线的距离**取最近命中，而不是第一个找到的候选：

- `distance` 是命中点沿单位射线方向的参数（`>= 0`）；
- `offset` 是命中点到射线的**垂直距离**，仅用于**同深度**（同 `distance`）时的排序，
  使同一平面上的两个候选按射线真正接近程度决胜。

`PickHit.source` 是完整的 `SelectionRef`：`document + entity + instance + sub_element`。

### 实例区分（审计 F05）

`INSERT` 通过块定义展开，累积变换为 `父变换 × 插入变换`，插入链记为子实体的
`InstancePath`（由外到内的插入实体 id）。因此**同一块的两次放置**产生两个身份不同的
`SelectionRef`（`instance` 不同），命中携带对应路径，两个实例可分离。
展开受 `cad_db::MAX_INSTANCE_DEPTH` 限制并切断环，与 `DrawingDatabase::bounds` 同规；
超出深度或成环的分支**被跳过**，不产生命中。

## 容差

世界容差由 `cad_app::picking::pick_tolerance` 从 `TolerancePolicy` 推导：

| 投影 | 每逻辑像素的世界尺寸 | 世界容差 |
|---|---|---|
| 正交 | `scale`（世界单位/像素） | `interaction_logical_pixels × scale` |
| 透视 | `2·d·tan(fov/2) / height`，`d` 为相机到目标距离 | `interaction_logical_pixels × 该值` |

结果下限为 `TolerancePolicy::computation_world`（拾取绝不比数值谓词容差更紧），且必须
有限且为正；视口尺寸或投影退化 → `InvalidInput`。

- **线段/曲线**：命中条件为点到射线距离 `≤ tolerance`（`ray_segment_closest`）；
- **三角形**：Möller–Trumbore，命中点必在射线上，`offset = 0`。

## 背面策略（显式）

`BackFacePolicy` 必须由调用方显式给出：

- `Cull`（默认，匹配渲染器 `cull_mode = Back`）：世界外法向背向射线原点的三角形被忽略；
- `DoubleSided`：单面片/开放面两侧都算命中。

法向在**世界坐标**上用三角形绕序叉积计算，所以镜像变换（负行列式）导致的绕序翻转
不会把背面误判为正面。

## 支持与明确跳过

| 几何 | 处理 | `precision` |
|---|---|---|
| `Line`、`Point` | 解析线段/点距离 | `Analytic` |
| `Polyline`（含 bulge） | 离散为折线后逐段测距 | `Approximate` |
| `Circle`、`Arc`、`Ellipse`、`Spline` | `cad_geometry::tessellate_geometry` 离散后逐段测距 | `Approximate { error_bound = tolerance }` |
| `Text` | 同上（占位框边，非真实字形轮廓） | `Approximate` |
| `Mesh` | 逐三角形 Möller–Trumbore，取最近；命中三角形经 `face_sources` 映射为子元素 | `Analytic` |
| `Body3d` | **显示缓存**：逐三角形 Möller–Trumbore（与 `Mesh` 同路径）+ 存储边线折线逐段测距，**取最近**；命中三角形经显示缓存 `face_sources` 映射为子元素；缓存为空则如实 `Miss`（不从显示几何反推解析面） | 取**显示缓存**的 `precision`（剖分缓存通常是 `Approximate`）；来源标签按 body 精确性（精确体 `KernelMesh`、仅显示 `DirectMesh`） |
| `Compound` | 递归取最近子命中；至少一个子几何可测即视为可测 | 取子命中精度 |
| `Insert` | **本层不测**，由 `cad-app` 展开后逐子几何测试 | — |
| `Opaque` | **跳过**，`skipped.reason = "opaque"` | — |

> `Compound` 中不可测试的子几何（如 `Opaque`）若同组另有可测子几何，则只报告命中，
> 不单列该子几何的跳过原因（`pick_closest` 的 `skipped` 是条目级）。这是已知的信息
> 粒度限制，不是伪造命中。

`skipped` 中的条目带机器可读 `reason`（永不是翻译散文），与 `Miss` 严格区分：跳过
表示"无法精确测试"，`Miss` 表示"测试了但没命中"。**任何情况下都不会为不支持的几何
伪造命中。**

## 空间索引

`cad_spatial::GridSpatialIndex` 只做 AABB 粗筛（`ray_candidates`）。
`cad_app::picking::filter_by_index` 按**完整身份**（entity + instance + sub_element）
把候选精确映射回 `PickItem`，不会用同块的另一个实例顶替；精确阶段随后在候选上运行。
`sensor` 级精度由精确阶段保证，索引不改变结果。

## 子元素（mesh 面）选择

`PickItem` 标识**实体 + 实例**，命中几何决定**子元素**。对 `Mesh`，精确阶段用
Möller–Trumbore 找到最近的三角形索引 `i`（`Mesh::triangles` 的下标），再读取
`Mesh::face_sources[i]`：

- `Some(Some(id))` → `PickHit.source.sub_element = Some(id)`，即
  `SubElementId { source_key, topology_revision }`，来自**生产者的稳定键**；
- `Some(None)` → `None` + `sub_element_reason = "mesh-face-source-missing"`；
- 列表比三角形少（下标越界）→ `None` + `"mesh-face-source-index-out-of-range"`；
- 根本没有 `face_sources`（空列表）→ `None` + `"mesh-face-sources-absent"`。

**`Body3d` 面**走**同一条**映射：`BrepTessellator` 为每个显示三角形写
`brep:face:<shell>/<face>`（`topology_revision` 是占位 `Revision(0)`，不是拓扑版本），因此
body 的整实体拾取与子面高亮复用 mesh 路径，不需要第二套面身份。缺失 / 过短 / 该三角形为
`None` 时同样报 `mesh-face-sources-absent` / `mesh-face-source-missing` /
`mesh-face-source-index-out-of-range`；`body-face-identity-unmodelled` **不再**由 body 分支产出
（只为旧显示缓存保留）。

`GeometryHit::sub_element` / `PickHit::sub_element_reason` 都携带该结果；
`pick_closest` 把子元素合并进 `source`：若 `PickItem` 已经给出 `sub_element`（调用方
已收窄到某个面），则**保留调用方身份**，几何不会静默改指另一个面。

`sub_element_reason` 只在几何**可做子元素寻址**（mesh 面）而无法解析时出现；线段/曲线/
点没有子元素概念，`sub_element` 与 `sub_element_reason` 都是 `None`，这不是缺口。

**稳定性**：块内 mesh 的两个 INSERT 实例命中同一面时，`sub_element` 相同，仅
`InstancePath` 不同；因此"同一块的两次放置"与"同一 mesh 的两个面"由
`entity + instance + sub_element` 三元组精确区分（`cad-app::picking` 的
`sub_element_is_stable_across_two_insert_instances`、`two_faces_of_one_mesh_are_distinct_identities`）。

### edge 子元素（明确未实现）

域模型只给 mesh **面**提供了 `face_sources`；`Mesh` 没有 `edge_sources`，
`TessellationMesh::edges` 也没有稳定键。因此**边的子元素无法解析**：一次线段/edge 命中
保持 `sub_element = None`（整实体），不伪造 edge id。要支持需先在域/导入层引入稳定的
edge 源键，属于后续工作。

## 选择高亮（`cad-scene::highlight`）

高亮是**派生**的、只读的覆盖层：给定 `&[SelectionRef]` 与权威
`DisplayRepresentation`（由调用方持有，`SceneCache` 不变），
`cad_scene::highlight_batches` 生成复用 `RenderBatch` 的覆盖批次。

- **整实体**：直线/曲线片段 → `Lines` 批次；mesh 片段 → 全部三角形；块参照（INSERT）自己没有
  拾取项，选中它时 flags resolver 把其成员按 `instance = [insert…]` 展开为 SELECTED flags
  （嵌套受 `MAX_INSTANCE_DEPTH` 限制），因此不产生 `highlight.unresolved`、也不再静默无高亮；
- **mesh 面**：只发射 `face_sources[i] == 选中 id` 的三角形，顶点按选中三角形压缩、
  以局部原点重建，`sources` 携带精确的 `entity + instance + sub_element`；
- `draw_order` 从 `HighlightOptions::draw_order`（默认 `HIGHLIGHT_DRAW_ORDER = 900_000`）
  起逐批 +1，**在绘图（0）之后、批注覆盖层（1_000_000）之前**；`alpha` 默认 `0.55`，
  颜色默认 `DEFAULT_HIGHLIGHT_COLOR`（暖色）并置 `color_unresolved = false`；
- **空选择 / 全隐藏选择**：产出**空覆盖层**（`batches` 为空），不是伪造批次；
- **隐藏**由调用方的 `visible(&SelectionRef)` 判定，静默跳过（会话选择，不是缺口）；
- **完全透明**（`alpha <= 0`，渲染器判为不可见）→ 不产生批次，记 `highlight.invisible`；
- 选中项不在表示中 → `highlight.unresolved`（`Missing`）；面找不到稳定源 →
  `highlight.face-missing`（`Missing`）；网格边（`mesh:edge:` key）→
  `highlight.edge-unsupported`（`Partial`，本构建只有面覆盖层、不画边覆盖层；边本身已解析，
  不是 `Missing`，不抬成宿主错误横幅）；Text/Image/Instance 图元 →
  `highlight.unsupported`（`Partial`）；子元素引用的目标片段不是网格（如
  `VSCURRENT WIREFRAME` 下的边线 only body）→ `highlight.primitive-unsupported`（`Partial`，
  不会误报 `face-missing`）。

进程确定性：选择按给定顺序、片段按迭代顺序、三角形按升序处理，相同输入必产出相同的
批次序列。

**已补齐（原为缺口）**：`RenderBatch` 现有逐批 RGB（`color` 字段），
`highlight_batches` 把 `HighlightOptions::color` 写入每个覆盖批次并置
`color_unresolved = false`，所以高亮既靠 draw_order/alpha 也靠颜色区分。

## 明确未实现（不是空成功）

- **GPU 深度测试对照**：拾取是 CPU 侧、基于语义几何的结果，**未**与 GPU 深度缓冲/
  深度回读比对。二者在理想情况下应一致，但本环境**无法运行 GPU**，不宣称一致。
- **曲面精确求交**：圆/弧/椭圆/样条按弦高容差离散后做线段测距，属于**近似**命中；
  报告 `Precision::Approximate`，并在 `error_bound` 中给出离散容差。真正的解析曲线
  求交未实现。
- **文字字形轮廓**：`Text` 使用占位框边，不是真实排版轮廓。
- **edge 子元素**：域模型无稳定 edge 源键，edge 命中保持整实体 `sub_element = None`
  （见上）；只有 mesh **面**可寻址。
- **高亮颜色（已补齐）**：`RenderBatch` 现有逐批 `color`，`highlight_batches` 写入
  `HighlightOptions::color`；不再只靠 draw_order + alpha。
- **高亮接线**：`cad-app::render_scene::overlay::selection_highlight` 与
  `CadView::set_selection_highlight` 已把选择集接到覆盖层（见 `docs/ui.md` §2、
  `docs/panels.md` §3.3）；把画布点击接到 `pick_at_screen` 仍属宿主工作流。
- **mesh 几何来源**：数据库不携带网格来源（Direct/Kernel/Proxy），`PickItem` 对 `Mesh`
  统一标 `GeometrySource::DirectMesh`，其余标 `Analytic`；这是**保守标签**而非实证来源。
- **OBB / 变换后紧包围盒索引**：索引按世界坐标 AABB，未做实例级 OBB 剔除。
- **宿主接线**：把画布点击接到 `pick_at_screen`（并去掉逻辑/物理像素与安全区的歧义）
  仍属宿主（`apps/**`）与交互工作流，未在本轮完成。

## 测试

`cad-spatial`：
`segment_hit_and_miss_with_tolerance`、`tolerance_scales_the_segment_hit_window`、
`segment_behind_the_origin_is_a_miss`、`mesh_triangle_hit_respects_back_face_policy`、
`mesh_pick_returns_the_closest_triangle`、`closest_of_many_is_returned_not_the_first`、
`instance_path_is_carried_on_the_hit`、`opaque_geometry_is_skipped_with_a_reason`、
`insert_is_not_silently_claimed_as_a_hit`、`degenerate_ray_and_tolerance_are_refused`、
`transform_is_applied_before_testing`、`circle_is_tessellated_and_marked_approximate`。

`cad-app`：
`insert_expansion_carries_distinct_instance_paths`、`two_insert_instances_are_separable_by_the_hit`、
`screen_pick_uses_camera_ray_and_returns_closest`、`perspective_pick_hits_3d_geometry_along_the_view_ray`、
`screen_pick_misses_empty_space_without_a_wrong_hit`、
`pick_tolerance_scales_with_orthographic_zoom`、
`pick_tolerance_scales_inversely_with_perspective_height`、
`pick_tolerance_never_drops_below_the_predicate_tolerance`、
`degenerate_viewport_has_no_pick_tolerance`、`invalid_screen_pixel_is_rejected_not_empty`、
`filter_by_index_keeps_identity_exact`、
`screen_pick_propagates_the_mesh_face_sub_element`、
`mesh_without_a_face_source_is_unresolved_with_a_reason`、
`sub_element_is_stable_across_two_insert_instances`、
`a_face_selection_differs_from_its_entity_and_from_an_edge`；集成契约
`screen_pick_produces_a_selection_ref_the_select_command_accepts`（`tests/contracts.rs`）。

`cad-spatial` 子元素：
`mesh_face_hit_resolves_the_stable_sub_element`、
`mesh_face_without_a_source_is_unresolved_with_a_reason`、
`pick_closest_puts_the_resolved_sub_element_on_the_hit_source`、
`two_faces_of_one_mesh_are_distinct_identities`、
`line_hits_have_no_sub_element_and_no_reason`、
`body_face_hit_resolves_the_stable_sub_element`、
`body_face_without_sources_is_unresolved_with_a_reason`、
`body_edge_hits_have_no_sub_element_and_no_reason`。

`cad-scene` 高亮（`crates/cad-scene/src/highlight.rs`）：
`empty_selection_is_an_explicit_empty_overlay`、
`entity_selection_emits_an_overlay_batch_with_a_distinct_draw_order`、
`mesh_face_selection_emits_only_that_face`、
`two_faces_of_one_mesh_highlight_independently`、
`whole_mesh_selection_emits_both_triangles`、
`face_without_a_stable_source_is_reported_not_drawn`、
`hidden_selection_contributes_nothing_and_is_not_a_gap`、
`fully_transparent_selection_is_reported_but_contributes_no_batch`、
`selection_absent_from_the_representations_is_reported`、
`insert_instances_highlight_independently`、
`unsupported_primitive_is_reported_not_faked`、`overlay_alpha_is_sanitised`。
