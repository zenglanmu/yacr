# ADR-0105：glTF Draco 解码与 STEP 环序抢救

- 状态：已采纳（2026-11-29）
- 关联：ADR-0038（网格基色纹理）、ADR-0039（网格 PBR）、`docs/compatibility.md`

## 背景

两个真实样本在本仓库的导入路径上失败，而参考实现（Babylon.js）可以加载：

1. `fixtures/perseverance_rover.glb` 是合法的 glTF 2.0，但把
   `KHR_draco_mesh_compression` 列为 `extensionsRequired`。它没有任何
   accessor `bufferView`（顶点只在 Draco 流里），而 `gltf` 1.4.1 既不支持 Draco
   扩展，也要求每个非 sparse accessor 有 `bufferView`，因此在解析阶段直接拒绝。
2. 由该 GLB 转换出的 `fixtures/perseverance_rover.step` 是 AP214 B-rep（252 个
   root、199,467 个 `ADVANCED_FACE`），但转换器把每个 `EDGE_LOOP` 的
   `ORIENTED_EDGE` 成员按自身构造顺序写出，既没有首尾相接，也没有把闭合边翻转。
   `cadmpeg` 0.6.12 因此拒绝全部 252 个 root，报告 0 面；适配器按
   `import.step.no_brep_faces` 拒绝。文件本身没有缺边、开环或自交：每个环的无向边
   集合都恰好是一个闭合环。

## 决策

### glTF：只解码，不绕过校验

- 在 workspace 中精确固定 `draco-oxide-decoder` / `draco-oxide-core`
  `=0.1.0-alpha.12`（`default-features = false` + `dequantize`，不含编码器、点云、
  `image`/OBJ 依赖）。它是纯 Rust、MIT OR Apache-2.0，已通过
  `wasm32-unknown-unknown` 编译；上游源码未修改、未 patch、未 vendoring。
- `cad-connector-gltf::draco::prepare_document` 只做两件必要的事：
  1. 对 Draco primitive 的 glTF accessor，若缺少 `bufferView`，填入扩展自己的压缩
     bufferView 作为占位（该 accessor 的 typed reader **永不**用于 Draco primitive）；
  2. 从 `extensionsRequired` 移除 `KHR_draco_mesh_compression`。
  其余结构仍由 `gltf::Gltf::from_slice` 的常规校验检查，因此这不是通用校验绕过。
- 几何由 `draco-oxide` 解码：POSITION、NORMAL、COLOR_0、所有 `TEXCOORD_n` 与
  triangle indices 进入与未压缩路径完全相同的中性网格管线（节点世界变换、CAD
  `+Z up` 转换、退化三角形过滤、材质/纹理/PBR 处理）。压缩字节不写入文档。
- 诚实边界：流损坏/越界按 `import.gltf.draco_decode` / `import.gltf.draco_buffer`
  拒绝；扩展引用了流里不存在的 attribute 按 `import.gltf.draco_attribute_missing`
  拒绝；`JOINTS_0`/`WEIGHTS_0` 等没有中性网格通道的语义按
  `import.gltf.draco_attribute_unsupported` 记诊断并降为 `Partial`，不静默丢弃。
- 纹理仍遵循既有规则：GLB bufferView / base64 `data:` URI 的 PNG/JPEG 才导入。
  `EXT_texture_webp` 不是 required；若文档同时提供 JPEG 回退（如本样本），使用回退
  图像，不声称 WebP 已被解码。

### STEP：有界环序抢救，第二次解码

- 仅在以下条件全部满足时尝试：第一次解码得到 0 面；报告里存在
  `topology.root-rejected` 且消息含 `edge loop continuity`。
- 用行级 Part 21 扫描重建每个 `EDGE_LOOP`：只重排该环的 `ORIENTED_EDGE` 成员顺序，
  并只翻转必须翻转的 `.T.`/`.F.`。顶点坐标、`EDGE_CURVE`、`FACE`、实体 id 和所有
  其它行逐字保留。不能组成单一闭合环的环保持原样。
- 闭合顺序还不够：`cadmpeg-tessellate` 只把**正面积**环当作外环，顺时针环会被当成
  孔洞（只有孔洞的面被拒绝）。因此对解析得到的 `ADVANCED_FACE` / `FACE_OUTER_BOUND` /
  `FACE_BOUND` / `PLANE` / `AXIS2_PLACEMENT_3D` / `DIRECTION` / `VERTEX_POINT` /
  `CARTESIAN_POINT`，用边的顶点坐标计算 Newell 法向，并与
  `effective_normal = face_sense × plane_axis` 比较；当符号与 bound 的外/孔角色不符时，
  **整条环反向**（成员顺序反转并翻转每个 `ORIENTED_EDGE` 标志）。非 `PLANE` 表面、
  近零面积或解析不到的环保持原样。真实样本修复后独立审计为 199,467 个正面积 / 0 个负面积。
- 第二次解码成功才采用新结果，并记 `import.step.loop_order_repaired`（消息包含修复的
  环数与翻转数）并降为 `Partial`；第二次仍失败则丢弃修复结果，继续按原
  `import.step.no_brep_faces` 拒绝。修复不是通用容错：缺边、开环、自交、非 Part 21
  结构都不会被“猜”成几何。
- 该路径不修改用户文件；修复只发生在导入内存中的临时字节上。

## 后果

- 用户可见的 `.glb`/`.gltf` 现在可以打开 Draco 压缩资产；`JOINTS_0`/`WEIGHTS_0`
  仍不导入（本仓库没有蒙皮/骨骼通道），并按名报告。
- `draco-oxide` 是 alpha 预发布依赖：升级必须重新跑
  `fixtures/gltf/draco-triangle.glb` 的 GLB/JSON 两条契约。
- STEP 的环序修复只在第一次解码 0 面时触发，正常文件没有额外行为；`Partial` 与稳定
  诊断保证调用方知道几何来自修复后的输入。
- 证据边界：契约测试是合成的（`fixtures/gltf/draco-triangle.glb` 与
  `fixtures/step/ap214-sheet.p21` 的内存扰动）；Perseverance 两个样本是本地手工验证、
  未提交、非 CI，不是厂商验收。
