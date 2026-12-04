# ADR-0114 实现记录：纹理驻留、边线 LOD、预算加大（2026-12-04）

覆盖 **P0（驻留计数）、P1（纹理 mip 级驻留）、P2（批次级屏幕空间边线 LOD）** 与默认
mesh/边预算加大；P3（网格簇层级/QEM LOD）与 P4（GPU 驱动剔除/虚拟几何）**未实现**。
本记录的命令、退出码与边界只属于本轮 Linux + 真实 Quadro P620 的有界运行，不是像素、
性能或其它载体验收。

## 1. 改动

- **P0 计数**：新增 `cad_render_wgpu::RenderResidencyStats`（纹理驻留键/降级键/mip skip/
  字节/预算/fallback、驻留渲染线段总数/跳过数/估算像素、簇计数占位），
  `Renderer::residency_stats()` 与 `RenderSessionHandle::residency_stats()` 只读暴露；
  CLI `--gpu-memory-detail` 打印稳定 `render-residency:` 行。`FrameStats` 增加
  `edge_segments_total/edge_segments_skipped/edge_pixels_skipped`。全部来自真实计数器。
- **P1 纹理驻留**：
  - `texture_alloc_bytes` 修正为**逐 mip 求和**（旧实现把 level 0 × mip 层数计费，
    5143×5148 RGBA 链被记成 1.38 GB，真实约 140 MB）。
  - `upload_mesh_textures` 在任何分配前按 `max(384 MiB, cap/8, 实测非纹理字节)` 保留几何/
    边线，剩余为 mesh 纹理预算；超预算时按纹理像素数分配初始 mip skip。
  - `Renderer::refresh_texture_residency` 在相机/设备代变化时按屏幕投影面积 × texel 数
    重排 mip 级别；每帧最多重建 4 张，降级/淘汰先于升级，始终从保留的
    `DecodedImage` 重建，**不把降采样写回 level 0**。`render.texture.fallback` 语义由
    `RenderResidencyStats::texture_fallbacks` 暴露。
- **P2 边线 LOD**：`edge_lod::plan_edge_lod` 以**批次**为粒度，把整批线段的投影范围
  完全离屏或低于 0.75 px（且该批 ≥256 段）的线 run 本帧跳过；存储边、拾取/吸附/测量/
  导出不变。单线/小批次永不隐藏，避免像素契约依赖舍入。
- **预算加大**：`DEFAULT_MAX_VERTICES` / `SceneBudget::max_vertices_per_frame`
  **8M → 32M**；`DEFAULT_MAX_TRIANGLES` / `SceneBudget::max_triangles_per_frame`
  **2M → 8M**；`upload_bytes_per_frame` **4 MiB → 64 MiB**；
  `DEFAULT_MAX_MESH_EDGES` 与 `import.maxMeshEdges` 默认 **8M → 16M**（范围仍
  100,000..=100,000,000，越界按 `settings.invalid_value` 拒绝）。
- **P3 网格簇 LOD**：`mesh_lod` 对 20k..=4M 三角形的纯网格批次做顶点聚类简化，
  3 级、每级有世界误差界与约 128 三角形的空间簇；帧按屏幕误差 ≤2 px 选择级别，
  原始缓冲区保留给拾取/测量/导出。LOD 候选不再进入 flat-merge（否则会失去按批次
  选择和绘制所需的身份）。
- **P4 native GPU 簇剔除**：`mesh_cluster_cull.wgsl` + compute pipeline 做 6 平面
  视锥剔除，compact 写 `DrawIndexedIndirectArgs`，渲染走
  `multi_draw_indexed_indirect_count`；设备创建在 adapter 支持时请求
  `MULTI_DRAW_INDIRECT_COUNT`。无该能力（wasm/WebGL2/适配器不支持）显式回退为
  整级绘制，`render-residency` 报 `culling=cpu`。
- **P1b 按需解码**：`TextureSourceMap`（`ResourceKey -> 压缩 PNG/JPEG 字节`）由宿主从
  `cad-db.textures()` 安装；渲染器在 `DecodedImageCache` miss 时按需解码，超过
  `MAX_RETAINED_DECODED_BYTES` 的大图只保留源字节，驻留升级时再解码。诊断
  `render-residency` 的 `decode-count`/`decode-bytes`。
- **P3b 按 chunk LOD**：merged `MeshChunkData` 之后建 3 级简化（聚类键含 pick key、
  flags、量化颜色，不跨实体焊接），帧按屏幕误差选级；原始 chunk 缓冲保留给拾取/测量/
  导出；`culling=chunk` 路径在 universal tier 用整 chunk 简化 index buffer 绘制。
- 新契约：`texture_residency`（5）、`texture_source`（2）、`edge_lod`（3）、
  `mesh_lod`（6）、`gpu_memory::tests` 的 mip 求和、WGSL compute 校验；
  `cad-host`/`cad-app`/前端/桌面壳相关默认值断言同步更新。

## 2. 真实文件（仓库外）

样本：`/home/zenglanmu/下载/260831-南科大.skp`（90,692,618 bytes，29,073 实体）。

### 2.1 默认 80% 预算渲染（修复后）

```bash
./target/debug/cad-cli-tools render "/home/zenglanmu/下载/260831-南科大.skp" \
  --view isometric --png /tmp/opencode/adr0114/large-fitted.png \
  --gpu-budget-percent 80 --gpu-memory-detail
```

退出码 **0**。stderr：

```text
gpu-memory: total=1411690536 buffer=1039422392 texture=372268144 peak=1411690536
            budget=3435973836 cap=3435973836 vram=4294967296 percent=80
            budget_source=vram-percent source=accounted
            allocator_total=1428610720 reserved=2013265920
gpu-memory-detail: ... image-texture=357522540 ...
render-residency: textures=25 downgraded=0 mip-skips=0 texture-bytes=357522540
            budget=2383902992 fallbacks=0 pending=0
            edge-segments=3681294 edge-skipped=2261326 edge-pixels=237308
```

对比 ADR-0114 §0 的旧失败：同一文件在 80% 预算下曾 `used=4,068,154,900 >
cap=3,435,973,836`。修正后总账 **1.41 GB**，无需取消预算，纹理全部 level 0。
`--gpu-memory-detail` 的 `image-texture` 现在是逐 mip 真实和，不再是 level 0 × 层数。

### 2.2 紧预算下的纹理降级路径

```bash
./target/debug/cad-cli-tools render ... --gpu-budget-mb 1200 --gpu-memory-detail
```

规划行：`budget=221097024 ... plan_bytes=221097024 downgraded=21 fallbacks=0`，说明
P1 确实在分配前降级了 21 张纹理；该次最终在 `depth-target` 上按预算拒绝（几何+渲染
目标本身超过 1.2 GB），**不是**纹理驻留失败。它证明降级路径可执行，也说明小预算下
渲染目标仍是独立约束。

## 3. Linux Wayland 宿主

```bash
cargo build --release --locked -p app-linux --bin yacr --features tauri/custom-protocol
YACR_PROBE_CAD_LOG=1 YACR_PROBE_NO_MAXIMIZE=1 timeout --signal=INT 160 \
  ./target/release/yacr --open "/home/zenglanmu/下载/260831-南科大.skp"
```

- 日志：`resident_batches=29073`；渐进上传到 `prog=Some(28713)/Some(28713)`，
  `complete=true`；出现 **0** 次 `gpu-memory-refused` / `cad present failed`。
- 同一命令对 `fixtures/skp/house.skp` 也能进入 `resident_batches` 非零的渲染。
- **NOT VERIFIED**：窗口未截图，`cad_status` 探针的 `documentLabel` 在该次日志中仍为
  `null`（原生渲染循环已呈现 current_scene）；没有像素、视觉、FPS/性能或真机结论。

## 4. 跑过的命令与结果

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-render-wgpu --lib -- --test-threads=1` | **380 passed, 0 failed**（5 ignored；串行，GPU 用例并行会 SIGSEGV） |
| `cargo test -p cad-engine --lib -- --test-threads=1` | **136 passed**（16 ignored） |
| `cargo test -p cad-cli-tools --lib` | **42 passed** |
| `cargo test -p cad-scene --lib` | **97 passed** |
| `cargo test -p cad-connector-skp --lib` | **93 passed** |
| `cargo test -p cad-host --lib settings` | **108 passed** |
| `cargo test -p cad-app --lib viewer_config` | **53 passed** |
| `cargo test -p cad-desktop-shell --test setting_commands` | **9 passed** |
| `(cd apps/desktop-ui && npm test)` | **2248 passed** |
| `cargo clippy -p cad-render-wgpu --all-targets -- -D warnings` | 0 |
| `cargo clippy -p cad-engine -p cad-cli-tools -p cad-scene -p cad-connector-skp -p cad-app -p cad-host -p cad-ui-core --all-targets -- -D warnings` | 0 |
| 真实文件 `render --gpu-budget-percent 80` | exit **0**，见 §2.1 |
| 真实文件宿主 Wayland 90 s（P3/P4 最终树） | 无 GPU 预算拒绝，28,713/28,713 完成，4,688 帧 |
| 合成 1.62M 三角形 OBJ `render --gpu-memory-detail` | exit **0**；`mesh-triangles=98,869`，`clusters=773/12,657`，`cluster-error=1.91`，`culling=gpu`，与 P4 前图像逐像素相同 |
| `cargo test -p cad-render-wgpu --test headless_render -- --test-threads=1` | **56 passed** |
| `cargo test -p cad-render-wgpu --test wgsl_validation` | **17 passed**（含 compute shader） |
| 真实 SKP `render --gpu-budget-percent 80`（P1b） | exit **0**；`textures=34`、`decode-count=9`、`decode-bytes=153,124,636`、总账 1.62 GB |
| `fixtures/complex-test.dwg`（P3b） | exit **0**；`chunks=1326`、`chunk-triangles=1,612,949`、`chunk-clusters=13,414/57,388`；与 `YACR_CHUNK_LOD_OFF=1` 只差 3 像素 |

全量 `cargo test --workspace` 与全量门禁 **NOT RUN**。

## 5. 明确边界 / NOT VERIFIED

- **P3 有两种粒度**：大 batch 走按批次 LOD；可合并的 opaque 无纹理小批次走按 chunk LOD
  （`chunks=1326` 的 DWG 已验证）。真实 SKP 的大量批次带纹理，按现有架构不进入 flat
  merge，因此该文件仍不触发 P3b；这需要纹理批次合并/UV 保持，未做。逐簇选择、QEM 边
  折叠与跨 chunk 裙边未做。
- **P4 只有视锥剔除**：没有 HZB/遮挡剔除、visibility buffer 或软件光栅器；映射到
  `multi_draw_indexed_indirect_count`，不是 Nanite 的完整虚拟几何。缺少 feature 的
  载体明确 `culling=cpu`。
- **P2 是批次级**，不是逐段：一个大幅在屏批次内部的亚像素段仍会提交。真正的线段页/
  逐段合并需要帧时重打包或 shader 可见位，未做。
- **P1c tile 页虚拟纹理未实现**：P1b 按需解码已实现，但驻留仍是整张纹理的 mip 级别，
  不是 atlas + page table 的 tile 页；tile 页需要 shader/atlas/page-table 的独立一轮。
- **按需解码的边界**：源字节来自宿主的 `cad-db` 映射；PNG/JPEG 仍是整图解码，tile 级
  解码需要 tiled 源，未做。
- **载体**：Windows/macOS/Android/Web 未运行，仅编译/既有契约；无 GPU/像素/性能验收。
- 窗口未截图；`--probe` 不是视觉证据。
