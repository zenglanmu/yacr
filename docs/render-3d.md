# 3D 网格渲染路径（实现契约，GPU 未运行）

规范 §3.1 F14 / §5.2 / §8；审计 F14 与 F12。本文记录 GPU 侧三维网格路径的**实现
边界**，区分已实现、显式未实现和只能在真实设备上验证的部分。

## 已实现（静态可验证）

### 场景侧的拓扑与数据（`cad-scene`）

`RenderBatch` 现在携带：

- `topology: RenderTopology`（`Lines` / `Mesh` / `MeshEdges`），审计指出的“Scene 无
  拓扑标记”由此闭合；
- `normals`：每个网格顶点一个法向，长度与 `vertices` 一致；
- `indices`：三角形拓扑索引，网格顶点**去重**（不再按三角形角点重复）；
- `edges`：线框叠加的**逐段端点位置**（相对 `local_origin`），两两相邻位置为一段
  （独立端点点对，不是折线）；每个来源内部去重（body 用存储边线，普通网格由三角形拓扑
  去重推导），空表示不画线框；
- `mirrored`：源变换是否负行列式（镜像绕序）；
- `alpha`：逐对象常量透明度，当前恒为 1.0（见“显式未实现”）。

`SceneCache::build` 会丢弃越界索引构成的三角形，而不是上传非法拓扑。

### HATCH 多环填充（`cad-geometry` → `cad-connector-acadrust` → `cad-representation`）

`cad_domain::hatch::fill_rings` 按**奇偶规则**填充多环 HATCH：环按包含深度分层（该函数用 **0 基**：偶数深度为实体，
等价于 1 基的**奇数深度**；ADR-0018 用 1 基表述，勿差一）、
奇数深度为孔、更深偶数深度为岛。实现是 y 波段梯形分解（波段只取顶点纵坐标，段内边单调，交点按序两两配对），
每对生成两个一致的逆时针三角形，因此孔和岛都无需脆弱的桥接。结果用从嵌套关系推导的奇偶面积做交叉校验；
不匹配即返回 `FillError::Degenerate`，绝不返回错误填充。

- 预算：合并顶点数超过 `MAX_FILL_POINTS` 返回 `Budget`；三角形数超过 `MAX_FILL_TRIANGLES` 返回 `TooComplex`。
- 线圈简化按 HATCH 自身范围缩放；模式填充（`pattern_polylines`）同样按奇偶规则排除孔与岛。
- importer 只在 `fill_rings` 成功时追加 `SemanticGeometry::Mesh`，失败（预算/退化/非有限/退化平面法向）
  一律追加边界并报告 `Completeness::Partial`（boundary only），不伪造填充。
- `cad-representation` 把该 compound 的 Mesh 子几何走既有 `DisplayPrimitive::Mesh` 路径，
  边界环同时保留为 `Lines`（契约测试 `multi_ring_hatch_fill_flows_through_the_mesh_path`）。

**未完成**：非平面边界不可由 OCS 边的 2D 表达表示，故此处只报告退化平面法向为 Partial；真正 3D 非共面
HATCH 的检测需要上游提供 3D 边界。渐变 HATCH 仍只绘制边界。

### 顶点/索引预算（`SceneBudget`）

新增 `max_vertices_per_frame`、`max_triangles_per_frame`。`cad_scene::FrameBudget`
与 `FrameUsage` 提供逐批累计，超限返回带 category/requested/limit 的
`BudgetExceeded`。渲染器提交前调用 `plan_from_gpu`，超限产生诊断码
`render.frame_over_budget`（`render.frame_over_budget` 属于结构化诊断，不是散文）。
**超限时保留已接受的批次并明确报告被跳过的批次数，绝不静默丢弃。**

### GPU 管线（`cad-render-wgpu`）

- **线条管线** `cad-lines-pipeline`：`LineList`，`cull_mode = None`。
- **网格管线** `cad-mesh-pipeline`：`TriangleList`，`Depth32Float` 深度附件，
  `depth_compare = Less`，`cull_mode = Back`。
- **镜像变体** `cad-mesh-pipeline-mirrored`：与网格管线同 shader，仅
  `front_face = Cw`。当批次的 `mirrored` 为真时选用它，使背面剔除仍剔除真正不可见的
  一侧（审计“镜像绕序”）。
- **线框叠加**：网格批次的线框从 `RenderBatch::edges` 的独立端点点对（相邻两个位置为
  一段）展开成反锯齿 line quad，逐来源去重（body 的存储边线，或普通网格的三角形拓扑
  推导）；不再有 `sorted_edge_indices` 或 `u32` 边索引缓冲。边位置按 12 B/位置计费，
  line quad 缓冲在上传预算中单独计入。
- **深度缓冲**：`ensure_target` 随颜色附件一同创建并清空深度纹理。

### 法向修复（显式规则）

`geometry::repaired_normals`：

1. 法向长度与顶点数一致且全部有限、非退化 → 归一化后直接使用；
2. 否则（缺失、数量不符、NaN、零向量）→ 用 `cad_geometry::compute_vertex_normals`
   从索引三角形做面积加权平均重算；
3. 重算仍得到零向量（只被退化三角形触及）→ 使用固定单位法向兜底，shader 永远看不到
   NaN 或零长度向量。

`normals_need_repair` 暴露是否需要修复，便于上层报告。

### 3D 相机（`geometry::Camera3d`）

右手系 look-at + 透视投影，裁剪空间 z 在 `[0, 1]`（wgpu 约定），列主序与 WGSL
`mat4x4<f32>` 一致。退化配置（eye==target、up 平行视线、非正 near/far、非法 aspect）
返回 `None`，`render_3d` 返回 `RenderError::Frame` 且不提交任何 GPU 工作。

### 着色（诚实声明）

`mesh.wgsl` 仅做：固定 -Z 方向平行光（headlight）的 `N·L` 漫反射 + 常量环境项。
**不声称** PBR、环境光照、镜面高光或任何基于物理的正确性。法向按世界法向插值处理，
仅适用于当前平面/轨道视角路径。

### 设备丢失（F12-adjacent）

`render` / `render_3d` 返回 `Result<FrameStats, RenderError>`：

- `RenderError::DeviceLost` — 设备丢失/后端失败；派生资源已清除；
- `RenderError::Frame` — 单帧校验或参数错误，设备与批次仍有效；
- `RenderError::NotInitialized` — 未初始化或缺少派生资源。

宿主观测到设备丢失时调用 `Renderer::note_device_lost(detail)`，它清空派生 GPU 资源并
置位。`rebuild_device` 同样只拆除并返回 Err，绝不带着丢失的批次静默重建。

## 显式未实现

- **透明/半透明排序**：场景侧尚无实体透明度数据通路，`alpha` 恒为 1.0。管线使用
  `ALPHA_BLENDING` 并把 `alpha` 传入 shader，但**没有**按深度排序透明批次，也未实现
  正确的透明合成顺序。审计要求的“透明”因此标注为未实现，而非假成功。
- **完整隐藏线算法**：仅背面剔除 + 深度测试，不是 HLR（规范明确允许）。
- **边线偏移（line offset）**：线框叠加与实体面共面时可能出现 z-fighting；未实现
  深度偏移。
- **3D 拾取**（2026-10-21 更正）：宿主的 hover/点击选择走 **CPU 射线**漏斗
  （`pick_at_screen_with_visibility` → `Camera::screen_to_ray` → `pick_ray`，透视容差由 depth+FOV 推出），
  **真机已验证**：3D 点击选中 ACIS 实体（`AcDb3dSolid`，24 顶点/12 三角形），空白处点击清空选择（非残留），
  2D 对照选中同一实体，`error` 全程 null。GPU ID pass（`docs/picking-gpu-id-pass.md`）是另一条路径，尚未被宿主使用。
- **Mesh/Polyface 完整适配**：本路径只消费 `DisplayPrimitive::Mesh`；importer 的类型
  适配不在本工作范围内。

## 验证状态

- 纯逻辑单元测试（绕序翻转决策、法向重算/兜底、预算累计、3D 投影、边索引去重）：
  已运行并通过（`cargo test`）。
- WGSL 校验：用与 `wgpu 30.0.1` 同版本的 `naga` 在离线测试中解析并校验两个 shader
  文件，另有故意错误 shader 的对照测试。仅静态校验，**不编译管线、不执行 draw**。
- **GPU 提交无法在本环境验证**：没有可用适配器/设备初始化路径，管线创建、深度精度、
  镜像剔除和透明合成的真实行为均未运行验证。不得据此宣称渲染正确。

## 分页预算与每帧活动预算（2026-10-17）

逐条证据见 `docs/validation-frame-pacing-2026-10-17.md`；决策与基线见 `docs/render-optimization-backlog.md`。

- **两个预算**：`Renderer::frame_budget` 是**未 pacing 的上限**（静态默认 32,000,000 顶点 /
  8,000,000 三角形（ADR-0114，2026-12-04 加大））；`active_frame_budget()` 是分页规划点**实际使用**的**活动预算**——上限乘上
  自适应 `scale` 的结果。`max_bytes` **不**随 scale 缩放。
- **三种 `pacing=` 状态**（`FrameStats::pacing`，逐帧上报）：
  `active`（渐进渲染 + 有完成信号：活动预算是缩放预算，每帧喂控制器）、
  `at-ceiling`（非渐进帧：整场景按上限规划，无可 pace）、
  `disabled-no-completion-signal`（无完成信号，如 wasm 非阻塞 poll：用静态上限，预算与 pacing
  之前**逐位一致**）。**pick/snap 不 pacing**（用上限）。
- **控制器**（`crates/cad-render-wgpu/src/pacing.rs`，纯状态机）：输入是每帧实测
  `cpu_ms + wait_ms`，目标默认 13 ms，±5% 死区，连续 2 次超目标 `×0.75`、连续 8 次低于目标
  `×1.08`，`scale ∈ [0.05, 4.0]`。**不得**改用 tick 间隔（被 vsync 量化，会形成极限环）。
- **成本模型在仅后缀提交上存活（2026-10-17 落地）**：控制器**只在基座变更时**重置
  （`commit_upload` 的 `if keep_prefix == 0 { self.reset_pacing(); }`，`renderer_impl.rs:2284-2303`，
  与 pick 表增量路径同一判别式）。引擎**每次相机 settle** 发出的**后缀 overlay 提交**（延迟参考网格刷新，
  只追加一条 overlay 批）**不**重置它——因为**一次 settle 不是一次成本剖面变化**：后缀提交只重传瞬态
  overlay 范围、**不改变基座 draw 成本剖面**。此前每次提交都重置，导致**每次 settle 把已学 `scale` 打回
  `1.0`**、控制器**永不收敛**、渐进页始终顶点过重（**实测**全览帧 `draw_calls≈2720`、`gpu_ms 15.80`）。
  `reset_pacing` **只清成本模型学习状态**（`scale`/`cost_ema_ms`/`over_under_streak`/`seeded`），
  **restart-pending 是另一路信号、对后缀提交被保留**；**未引入 dirty/invalidation 标志**（启发式成本模型，
  非正确性状态，**铁律 4**）。逐条证据见 `docs/validation-pacing-suffix-commit-2026-10-17.md`。
- **清屏页图像先预留**：图像只在清屏页绘制（续页 `LoadOp::Load`，避免 alpha 累积）。清屏页现在**先**
  按活动预算预留**整幅图像记账**（paced 预算装不下全部图像时回落**上限**），几何再填剩余 ⇒ 页切分
  **不会**把图像丢在续页上。绘制顺序不变（图像仍最后）。
- **`over_budget` 不再意味着"慢"**：它的字面含义始终是"本帧**计划**越过了**活动**预算"，诊断码仍是
  `render.frame_over_budget`。`budget_scale` / `budget_target_ms` / `budget_cost_ema_ms` /
  `budget_verts` / `budget_tris` / `pacing` 字段（追加在 `pulled={}` 之后）负责**分类**：撞上按页
  顶点/三角形上限（如饱和在 ≈2.0M 三角形）会报超预算，**但该帧可以完全在 60 fps 预算之内**
  （`debug-default-fonts.dwg`：`over_budget=true` 473/479 帧，`wait_ms > 16.6 ms` 仅 0.4%，
  每帧 ≈5 ms，**实测**）。被**进度下限**强制而越界的一页带原因 `pacing-floor`。
- **块级视锥剔除**（backlog §P1，2026-10-17 落地）：被剔除的 chunk 的 run **计零**顶点/三角形且
  **不被光栅化**，故活动预算只对**实际提交**的图元计费（不在此重复谓词/pad 细节，见
  `docs/validation-chunk-culling-2026-10-17.md` 与 `docs/render-order.md` 的记账单位节）。
- **测量专用 GPU 帧时间（P0，2026-10-17 落地）**：`gpu_ms` **仅在显式 opt-in**（环境变量
  `YACR_PROBE_GPU_TIME`，**只在宿主读取**、逐层显式透传）打开时为**真时间戳**；逐帧行尾带
  `gpu_time=enabled|disabled|unsupported(<FEATURE>)` token，关闭时 `gpu_ms` 为 `None`（**不填估算值**）。
  本机（P620/Vulkan）实测 **`wait_ms` ≈ 93% 是真实 GPU 执行**（present/queue 仅约 6–7%）。逐条证据见
  `docs/validation-gpu-time-2026-10-17.md`。
- **每帧 plan 成本（N1e，2026-10-17 落地）**：分页规划现**与可见工作量成正比**——只走可见 chunk 的批
  ∪ 无条件计费的批（`always_active`），由它们的空隙导出被接受前缀，字节边界用**前缀和二分**；无剔除或估计
  活动批 **> 4096** 时回退**原线性游走**（缩放出去的大页行为不变）。**字节计费仍按批粒度**——被完全剔除的
  已转换批**仍计字节**（不是免费的）。逐条证据见 `docs/validation-plan-cost-2026-10-17.md`。
- **每帧 uniform/encode 成本（N1e 后续，2026-10-17 落地）**：uniform/encode 路径**不再随被接受页规模增长**
  ——只有**无 run 的批**拿每批 uniform slot（有 run 的批走 stream/chunk/arc slot；全剔除的批什么都不发），
  per-stream/chunk/conic slot **只为可见 chunk 写**、经运行 slot 计数器**压缩**（settled 页 `total_slots`
  **41,322 → 1**）；每帧 `EncodeEmitMask` 标记参与编码的批（planner 活动集的**超集**，故绝不丢 draw/flush），
  被完全剔除的已转换批在其 ~200 B `GpuBatch` 被读取**之前**即跳过。settled 1-draw 页的 CPU 现约 **≈2 ms**
  （**实测**；`uniform_ms` **6.071 → 0.151**、`encode_ms` **5.365 → 0.656**）。逐条证据见
  `docs/validation-uniform-encode-skip-2026-10-17.md`。
- **字段澄清（探针口径）**：`[probe] cad-stages` 的 **`apply_us` 不是 GPU draw、也不是交互帧渲染成本**——
  它是 `apply_ready_updates` 的**墙钟**（`gtk_bridge.rs:926-932` → `render/mod.rs:1137` →
  `runtime.rs:494`），即**有界分块的场景增量 CPU 暂存**（每次 **≤4 slice 或 ≤8 ms**，`runtime.rs:576-612`，
  由 `prepare_upload_batches` 主导）；`presented=false` 的 `apply_us` 是**一次性批量应用**（如
  `complex-test.dwg` 的 166k 批），**不是**逐帧渲染开销。
