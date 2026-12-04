# ADR-0114：大体量显示——纹理驻留、边线 LOD 与簇层级（借鉴 Nanite 的可移植部分）

- 状态：**已实现 P0–P4（2026-12-04）；P3 为按批次簇 LOD，P4 为 native 视锥剔除（无 HZB）**。实现与证据见
  `docs/validation-adr-0114-2026-12-04.md`；本文保留原始决策与阶段计划。
- 关联：ADR-0026（GPU 内存记账与预算）、ADR-0038（网格基色纹理与图像注册）、
  ADR-0045 / ADR-0049 / ADR-0050 / ADR-0051（真实边、显示边、吸附与写出）、
  ADR-0057（提交后释放 CPU payload）、ADR-0061（网格布尔与预览网格）、
  `docs/performance.md`、`docs/compatibility.md`
- 影响：`cad-render-wgpu`（纹理驻留、簇剔除、LOD 选择）、`cad-engine`（渐进上传、
  预算与诊断）、`cad-scene`（批次/纹理键与可见性）、`cad-platform`（图像解码缓存）、
  `cad-app` / `cad-host`（纹理源数据与设置）、`apps/app-web`（WebGL2 无 compute 的回退）
- **不改变**：`cad-db` 是唯一权威；精确 B-Rep / 精确边 / 拾取 / 测量 / 吸附 / 导出 /
  HLR 的数据源；`.ymodel` schema 与 `FORMAT_MINOR`；`import.maxMeshEdges`
  （ADR-0049 D5 修订）仍是导入期的拒绝边界。

---

## 0. 背景：一个真实文件把“预算拒绝”暴露出来

真实模型 `260831-南科大.skp`（90,692,618 bytes，仓库外）：

- 29,073 个实体；1,900,334 个面；2,525,302 条存储边段；989 个 geometry run / 29,046 个
  placement；渲染批次请求 34 个不同纹理键（25 个成功解码，9 个解析不到，状态 `resource.missing`）。
- 导入预算：旧 reader 默认 2,000,000 段只差 3 段就拒绝；已按 ADR-0049 D5 修订改为
  **8,000,000**，并新增 `import.maxMeshEdges` 供用户调高。
- 显示预算：Linux Wayland `native-below`、P620（4 GiB）、默认 80% GPU 预算下，导入成功后
  **呈现失败**：

  ```text
  gpu-memory-refused: origin=application-budget category=image-texture
  used=4,068,154,900 cap=3,435,973,836
  ```

  显式取消上限后可以呈现（渐进上传到 28,713/28,713，`complete=true`），说明模型本身可画，
  缺的是**预算内的驻留策略**，不是数据损坏。

`--gpu-memory-detail`（取消上限的那次运行）的渲染器自记账，
不是驱动 VRAM：

| 项 | 字节 |
|---|---:|
| total | 4,450,318,040 |
| texture | 3,412,665,120 |
| image-texture | 3,397,919,516 |
| buffer | 1,037,652,920 |
| stream | 401,069,332 |
| vertex | 592,140,668 |

结论：这个文件的主要压力是**纹理驻留**（约 3.4 GB 记账），几何缓冲区约 1 GB；三角形只有
约 200 万。只做 mesh 简化解决不了它，只做纹理降采样又会在放大时丢细节。

## 1. 原则（先定边界，再谈算法）

### D1 — 显示派生，权威不动

`cad-db` 的 `BodyDisplay.mesh` / `BodyDisplay.edges`、精确 B-Rep、精确边仍是权威显示/交互
数据。本 ADR 新增的 LOD、簇、驻留页全部是**渲染派生缓存**：

- 拾取、吸附、测量、导出、HLR、`.ymodel` 保存**不得**读简化后的代理几何；
- 拾取继续读 `BodyDisplay`（现有契约）；如未来为拾取单独保留精确显示网格，必须显式拆分
  `display` 与 `lod`，不能在原字段上原地替换；
- 任何“为了省内存改权威数据”的实现都违反铁律 2。

### D2 — 任何降级都必须可观测

不允许“超预算就悄悄变糊/变少”。每个降级路径都要有稳定码、真实计数和（LOD 时的）误差界：

| 场景 | 稳定码（计划） | 语义 |
|---|---|---|
| 纹理按预算降级/换页 | `render.texture.residency` | 本帧驻留的 mip/页、被降级/淘汰的键数与字节 |
| 纹理最终退化为无纹理 | `render.texture.fallback` | 该键在当前预算下连最低级别都放不下，绘制材质色 |
| 边线因预算/屏幕空间裁剪 | `render.edge.lod` | 被跳过的段数/估算像素长度 |
| 网格簇 LOD | `render.mesh.cluster_lod` | 选中层级、误差界、簇数 |
| 载入/换页未完成 | `render.residency.pending` | 仍在队列的页/字节（不是失败） |

诊断值必须来自真实计数器；UI 只保留状态标签，详细边界仍写在内部文档。

### D3 — 预算优先，先驻留后算法

现有 `GpuMemoryLedger` + `GpuBudgetConfig` 是唯一预算权威。驻留策略必须在**分配前**决定
“这一页要不要进 GPU”，而不是先全传再拒绝。渐进上传、`refuse_at`、`budget_scale` 已有接缝，
本 ADR 复用它们。

## 2. 分阶段路线

### P0 — 先量清楚（不改渲染结果）

- 把 `GpuMemoryReport` 的分类、`mesh_textures.bytes`、边段数、每帧请求/保留的簇数与三角形数
  接到一处可查询的 `RenderResidencyStats`；宿主只在诊断抽屉/日志显示。
- 目标：能回答“这一帧的瓶颈是纹理、边线还是三角形”，而不是用总预算猜。
- 退出条件：同一文件在默认/取消预算两种运行下都能给出分类数字；无行为变化。

### P1 — 纹理驻留（本文件的第一优先级）

**数据源**：`cad-db` 的文档纹理字节是完整数据（压缩的 JPEG/PNG），已经在文档里；
`DecodedImageCache` 是**有界缓存**（当前 `ResourceLimits::total_bytes` 默认 256 MiB），
不是权威。所以“内存中保留完整数据”指**源字节**，不需要把全部解码 RGBA 常驻 RAM
（这个文件的解码 RGBA 约 3.4 GB，常驻会直接把内存打满）。

**GPU 驻留**：

- 以 **mip 级别/页** 为驻留单位，而不是“整张纹理上传或永久降采样”。
- 优先级 = 可见批次的屏幕投影面积 × texel 密度 × 材质角色（基色 > 自发光 > PBR 数据）；
  远景/小面积纹理只驻留低级别，近景/大屏占比升到 level 0。
- 换页在现有的渐进上传切片里做：**先淘汰、后上传**，每 tick 有界；离开视口的键按 LRU 降级，
  不与当前帧抢预算。
- 预算分配：几何/边线保留固定下限（例如 `max(384 MiB, cap/8)`），剩余给纹理；不再用固定
  75% 的拍脑袋比例，比例值由 P0 的实测决定。
- **永不把降采样后的级别写回 level 0 作为永久替换**；CPU 侧仍持有源字节，放大或重新可见时
  重新解码/上传原图。只有“连最低 mip + 1×1 都放不下”才退化为材质色，并记
  `render.texture.fallback`。
- 纹理键与 `Arc::ptr_eq` 的复用规则保留；换页淘汰只影响 GPU 纹理对象，不影响文档/缓存身份。

**对 Web / X11 `dom-canvas`**：WebGL2 没有 compute，纹理换页仍可做（只是 CPU 调度）；
必须显式报告当前 tier，不得假装与 native 同一路径。

**退出条件**：该文件在 80% 预算下打开并呈现；近景纹理 level 0 可见；诊断报告被降级的键与
字节；无永久性 level-0 替换。

### P2 — 边线驻留与线段 LOD

边线是独立于三角形的负载（本文件 2,525,302 段），不能被 mesh LOD 顺带解决。

- 存储边仍在 `BodyDisplay.edges`，拾取/吸附/测量继续读原值。
- 渲染侧按空间块切分线段页，做：
  - 屏幕空间长度剔除（亚像素段不提交）；
  - 视锥/遮挡裁剪；
  - 只在**显示索引**里合并共线段，不改存储边。
- 线段页与 mesh 簇共用预算和换页队列；超预算时按“屏幕长度 × 可见性”保留。
- 诊断：`render.edge.lod`，给真实跳过段数与估算像素长度。
- 退出条件：同文件边线不再阻塞首帧；缩放到局部时该区域的边仍是全精度。

### P3 — 网格簇层级与 LOD（面向更大的 mesh）

借鉴 Nanite 的 **cluster hierarchy + screen-space error**，但不做它的软件光栅器。

- 把 `BodyDisplay.mesh` 切成约 128 三角形的簇，建层次包围盒；在导入后或后台惰性构建，
  结果只存在渲染缓存，不写 `.ymodel`。
- 简化用有界误差的 QEM/聚类；平面 CAD 面与曲面分开处理；允许配置“禁用 LOD”的精确视图。
- 选择：屏幕空间误差阈值 + 视锥/遮挡；**CPU 选择先行**（所有载体可用），native 之后再
  GPU 化。
- 裂缝：簇边界用一致的简化约束或裙边；误差界写进诊断，不能宣称“无损”。
- 拾取、测量、导出继续用原 `BodyDisplay.mesh` / B-Rep；LOD 网格永不进入这些路径。
- 诊断：`render.mesh.cluster_lod`（层级、误差、簇数、三角形数）。
- 退出条件：千万三角形级模型的帧提交量按屏幕占比下降，且交互精度路径不变。

### P4 — GPU 驱动剔除与虚拟几何（native only）

- native wgpu：compute 做簇/页的视锥与 HZB 两级遮挡剔除、indirect draw、LOD 选择；
  纹理页/几何页统一走“预算内驻留”队列。
- Web/WebGL2：没有 compute，保留 CPU 分块剔除与 P1/P2 的 CPU 换页；能力差异以
  `renderTier` / `render.clusterCulling` 明示，不会静默变成另一条渲染语义。
- **不做** Nanite 的软件光栅器（亚像素三角形）和完整 visibility buffer，除非未来实测证明
  overdraw / 小三角形是主瓶颈；CAD 的线框、半透明、选择高亮需要独立路径。

## 3. 为什么不是别的方案

- **只提高 GPU 预算/永久降采样**：本文件在 4 GiB 卡上要么拒绝，要么放大后永久变糊；
  与“内存保留完整数据、GPU 按 LOD 驻留”的目标冲突。
- **完整 Nanite**：页面表、软件光栅、visibility buffer、材质解析的复杂度远超当前收益；
  我们的瓶颈排序是纹理 → 边线 → 三角形，不是亚像素三角形。
- **先做 mesh LOD**：本文件 200 万三角形，几何约 1 GB；不做纹理驻留仍会超预算。
- **把简化结果写回文档**：改变权威显示数据，违反铁律 2 与 D1。

## 4. 载体与契约

- 共享层定义契约与测试（`cad-render-wgpu` 的驻留报告/预算、`cad-engine` 的上传与诊断、
  `cad-scene` 的键/可见性）；`cad-desktop-shell`/前端只做展示，不各自实现一套。
- `native-below`（Linux/Windows/macOS/Android）与 `dom-canvas`（Web/X11）共用同一份
  “驻留决策”输入（可见性、屏幕误差、预算），但执行器可以是 GPU 或 CPU。
- 某载体没有某能力时按稳定标记拒绝/降级（例如无 compute 的 GPU 剔除），不得静默回退成
  另一套像素结果。
- 设置面：本轮只新增 `importMaxMeshEdges`（导入边界）；显示侧的预算仍是
  `view.gpuBudget.percent`，不新增用户必须理解的 LOD 滑杆。

## 5. 验证计划与证据边界

- **P0**：分类计数器与现有 `GpuMemoryReport` 的契约测试；同一场景两次运行数值一致。
- **P1**：GPU 契约测试（小预算下选级别、淘汰/重传、无永久 level-0 替换、fallback 命名）；
  真实文件在 Linux native 的窗口冒烟（不是像素/性能验收）。
- **P2**：线段页/剔除的单元与 GPU 契约；存储边不变的断言。
- **P3**：簇构建/选择/误差界的纯函数测试；拾取/测量不读 LOD 的契约测试。
- **P4**：native GPU 剔除契约；Web 显式 capability 拒绝/CPU 路径测试。
- **本轮状态**：只有本 ADR；**没有实现、没有运行证据**。后续每阶段必须在
  `docs/validation-*.md` 记录命令、退出码与边界；模拟器/软件渲染/无头浏览器结论不得写成
  真机/GPU/像素/性能结论。

## 5.1 实现状态（2026-12-04）

- **P0 已实现**：`RenderResidencyStats` + `Renderer/engine` 只读访问器 + CLI
  `render-residency:` 稳定行；`FrameStats` 增加边线 LOD 计数。
- **P1 已实现（mip 级别）**：分配前按预算选 skip，相机变化时按屏幕面积重排，最多
  4 张/帧；只从保留的 `DecodedImage` 重建，不永久写回降采样 level 0。同时修正
  `texture_alloc_bytes` 的 mip 计费（逐层求和，而非 level 0 × 层数）——旧计费把
  5143×5148 RGBA 链记为 1.38 GB，真实约 140 MB，是原 3.4 GB 纹理预算压力的主因。
- **P2 已实现（批次级）**：整批线段完全离屏或投影 < 0.75 px 且 ≥256 段时本帧跳过；
  存储边与拾取/测量/导出路径不变。
- **P3 已实现（按批次）**：对 20k..=4M 三角形的无纹理/无顶点色/PBR 网格，用顶点
  聚类生成 3 级简化网格（每级带世界误差界），按屏幕误差 ≤2 px 选择；原始网格与
  原缓冲区保留给拾取/测量/导出。约 128 三角形空间簇用于诊断与 P4 剔除。200×200 以上
  的**合并小批次**当前不建 LOD（会在后续按 chunk 覆盖）。
- **P4 已实现（native 视锥剔除）**：native wgpu 在 `MULTI_DRAW_INDIRECT_COUNT` 可用时，
  compute 对选中 LOD 级别的簇做 6 平面视锥剔除并写 compacted `DrawIndexedIndirectArgs`，
  渲染用 `multi_draw_indexed_indirect_count`。**没有 HZB 遮挡剔除、没有 visibility
  buffer/软件光栅器**；wasm/WebGL2 或无该 feature 时显式回退为整级绘制
  （`culling=cpu`），不冒充同一路径。
- **P1b 已实现（按需解码）**：宿主安装 `TextureSourceMap`；cache miss 时按需解码，
  大图只保留压缩源字节，驻留升级时再解码；真实 SKP 从 25 张纹理变为 **34 张全部驻留**，
  `decode-count=9`。PNG/JPEG 仍是整图解码。
- **P3b 已实现（按 chunk LOD）**：merged chunk 之后建 3 级简化（聚类键含 pick key/
  flags/量化颜色，不跨实体焊接），原始 chunk 保留给拾取；`fixtures/complex-test.dwg`
  的 `chunk-triangles=1,612,949`（`chunks=1326`），与关闭 chunk LOD 只差 3 像素。
  真实 SKP 的大量批次带纹理，不进入 flat-merge，因此不触发 P3b。
- **P1c tile 页仍未实现**：驻留仍是整张纹理的 mip 级别；atlas + page table + shader
  的独立一轮见 §8.3。
- **默认加大**：mesh 帧预算 8M 顶点/2M 三角形 → **32M/8M**，帧上传字节 4 MiB →
  **64 MiB**；导入边段默认 8M → **16M**（仍可配置、仍按名拒绝）。
- 验证与 NOT VERIFIED 边界见 `docs/validation-adr-0114-2026-12-04.md`。

## 6. 后果与风险

- 收益：4 GiB 卡可以打开并近景保持全分辨率；大 mesh 的帧提交量随屏幕占比下降；降级路径
  可解释、可测试。
- 风险：换页抖动（需要优先级与滞回）、解码延迟（CPU 侧缓存/后台解码）、LOD 裂缝与轮廓
  跳变（误差界 + 精确视图开关）、Web 与 native 的 tier 分叉（显式能力标记）。
- 不解决：精确 B-Rep 的 HLR、测量精度、导入格式语义；这些仍走各自权威路径。

## 7. 开放问题（实现前定）

1. 纹理驻留单位先做“整张纹理的 mip 级别”，还是直接上 tile 页？前者改动小，后者才接近
   虚拟纹理；建议 P1 先做 mip 级别，实测不够再分页。
2. `DecodedImageCache` 的 256 MiB 总预算是否随驻留策略调整，还是改为“按需解码 + 小 LRU”？
   倾向后者：源字节在 `cad-db`，解码缓存不需要覆盖全模型。
3. 网格 LOD 在导入期构建还是后台惰性构建？导入期会增加打开延迟，后台需要取消/陈旧检查；
   建议先惰性、只在模型超过阈值时构建。
4. 精确视图（测量/出图/隐藏线）是否强制关闭 LOD？建议是，并以设置或命令显式切换。

## 8. 下一轮方案（2026-12-04 决定）

P0–P4 已经落地，但有两处按当前实现仍是**有界版本**：

- 纹理驻留是整张纹理的 **mip 级别**，不是 tile 页；按需解码尚未接入；
- P3 是**按批次** LOD，真实 29k 小批次 SketchUp 场景不触发（它们进入 flat-merge）。

下一轮按以下顺序完整实现；每一阶段都保持“渲染派生、权威不动”：

### 8.1 P1b — 按需解码（先做，shader 中性）

**目标**：`DecodedImageCache` 的 256 MiB 上限不再让一张纹理永久 unresolved；大纹理
只在需要时解码，不再把所有解码 RGBA 常驻。

- 新增 `TextureSource`：内容寻址的 `ResourceKey -> Arc<[u8]>`（压缩 PNG/JPEG 源字节），
  由宿主从 `cad-db.textures()`（Web/CLI 同源）填充，经 `RenderSessionHandle` 或
  `Renderer::set_texture_sources` 安装；不把 `cad-db` 句柄带进渲染线程。
- 上传/驻留重建在 cache miss 时从源字节解码；`ResourceLimits` 用“单张图可解码”的
  显式上限，不再受 256 MiB 缓存总和限制。
- 解码预算：上传期每 tick、运行期每帧都有上限（张数/字节）；超出的键保留为
  `pending`，下一帧继续，不阻塞当前帧。
- 源字节保留策略：小图可同时保留 `DecodedImage`；超过阈值的大图只保留源字节，
  重建时按需解码，避免 4K 纹理把 CPU 撑满。
- 诊断：`render.texture.decode`（已解码/待解码字节）、`render.texture.fallback`
  （连最低 mip 都不放行）；`RenderResidencyStats` 增加 pending decode 计数。
- 载体：native 与 `dom-canvas` 共用 provider；没有源字节的载体仍然只读解码缓存，
  不伪装成按需解码。

### 8.2 P3b — per-chunk LOD（再做的收益点）

**目标**：覆盖 29k 小批次进入 merged chunk 的场景，同时不破坏拾取/测量/导出。

- 在 `cad-render-wgpu` 的 merged mesh 构建之后（`MeshChunkData`），按空间簇
  （约 128 三角形）建立 chunk 级 LOD；每个简化级别带世界误差界。
- **身份约束**：聚类不跨实体/不跨语义组；LOD 顶点保留可回退的实体代表或把
  per-entity 高亮从原始 chunk 走。拾取、测量、导出继续读原始 `GpuMeshChunk`。
- **裂缝约束**：chunk 边界顶点锁定；必要时加裙边。允许按屏幕误差在 chunk 内选
  不同簇级别，但边界簇必须一致。
- 选择：CPU 先行，屏幕误差阈值 + 视锥；native P4 再对簇做 indirect 剔除。
- 保留 per-batch LOD 作为**单个大网格 batch**的快速路径；两种粒度分开统计：
  `render.mesh.cluster_lod.batch` / `render.mesh.cluster_lod.chunk`。
- 退出条件：真实 29k 小批次 SKP 的 `mesh-triangles_selected` 明显小于原值，且拾取/
  测量/导出读原始数据；跨 chunk 视觉裂缝有显式误差界/裙边证据。

### 8.3 P1c — tile 页虚拟纹理（最后做，改 shader）

**目标**：按 tile 驻留，而不是整张 mip 级别；远景/小屏占比只驻留低级别 tile。

- **GPU 结构**：atlas（一个或多个大纹理）+ page table（tile 坐标 → atlas slot）；
  shader 从 UV 算 tile、查 page table、采样 atlas。native 与 WebGL2 共用这套
  CPU 调度；WebGL2 没有 sparse/bindless，atlas + page table 是唯一可移植路径。
- **mip**：per-tile mip 或 atlas 内 tile mip 布局；必须定义接缝/过滤规则，
  不允许“看起来还行”的无界近似。
- **页预算**：tile 页面进入现有 `GpuMemoryLedger`；先淘汰后上传，按屏幕面积 ×
  texel 密度 × 材质角色排序；页面数与 atlas 碎片计入诊断。
- **按需解码**：tile 级解码需要 tiled 源；若源仍是 PNG/JPEG，则首次仍整图解码，
  只是 GPU/CPU 驻留按 tile。是否在 `.ymodel` 写 tiled 源作为独立 ADR 决策，
  本轮先不改变 `FORMAT_MINOR`。
- **诊断**：`render.texture.page`（驻留/淘汰页、atlas 碎片）、`render.texture.decode`
  （按需解码）、`render.texture.fallback`。Web 显式报告 atlas tier，不冒充 native。
- **边界**：拾取/测量/导出不读 tile 代理；tile 页只是显示派生缓存。没有 tile 源的
  载体必须显式拒绝或退回 mip 级，并报告 tier。

### 8.4 验收顺序与证据

1. **P1b**：cache miss 的纹理能按需解码；同一真实 SKP 在 80% 预算下打开；
   解码 pending/预算可观测；没有永久 level-0 替换。
2. **P3b**：29k 小批次场景 `mesh_triangles_selected` 下降；拾取/测量/导出仍读原始
   chunk；跨 chunk 裂缝有误差界/裙边证据。
3. **P1c**：真实 SKP 的 tile 驻留/淘汰可观测；近景 tile 为高 mip、远景为低 mip；
   WebGL2 显式 atlas tier；像素/性能验收仍按各自载体记录，不跨载体推广。

每阶段都在 `docs/validation-*.md` 记录命令、退出码、真实文件/合成场景和 NOT VERIFIED
边界；窗口截图/软件渲染/模拟器结论不得写成 GPU、真机或性能验收。
