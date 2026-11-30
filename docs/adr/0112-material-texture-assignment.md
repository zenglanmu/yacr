# ADR-0112：材质行纹理与渲染期平面 UV

- 状态：**已接受（决策，2026-11-30）**；**已实现（Rust/前端契约；Linux 真机证据见文末）**
- 关联：ADR-0038/0039（Mesh 纹理/PBR）、ADR-0062/0079/0081/0099/0100（文档材质/涂刷/编辑）、
  ADR-0111（文档纹理库读取）、ADR-0109（宿主读取 seam）

## 背景

ADR-0111 让托盘读到了文档真实拥有的纹理 key，但 `tables/materials.json` 的材质行仍然只有
颜色与透明度：材质无法引用纹理，`PAINT` 只能涂平面色，渲染器只采样连接器写在 `Mesh.texture`
上的纹理。要让“材质带贴图、涂到实体/网格面”成立，需要一条文档级引用、一条命令、一条读取，
以及渲染期把材质纹理落到 display primitive 上。

## 决策

### 1. 文档 schema：材质行可选纹理 key（`.ymodel` minor 55）

- `Material` 增加 `texture: Option<String>`；key 与 `Mesh.texture`/`cad_textures` 完全同一个
  字符串（`<32 位小写 hex>.png|jpg`），由既有 `is_valid_texture_key` 校验，非法值按
  `material.texture_invalid` 拒绝。
- `tables/materials.json` 的行只在 `Some` 时写 `"texture"`；读取按严格可选字符串解析
  （`"texture": 5` 是错误而不是丢弃）。
- `FORMAT_MINOR` 升到 **55**（`FORMAT_MINOR_MATERIAL_TEXTURES`），只在文档真的有带纹理材质时
  写入该档；minor < 55 的归档若出现 `"texture"` 行，读取侧按 `unsupported_minor` 拒绝，不静默
  保留或丢弃。
- 快照校验要求纹理 key **存在于同一文档的 `textures/`**：缺失按 `material.texture_unknown`
  拒绝。多个材质可以引用同一张纹理；纹理本身仍由连接器导入（ADR-0111 边界不变）。
- 删除材质行照旧清掉其实体/面赋值；纹理字节不随材质行删除而回收（内容寻址的文档纹理库）。

### 2. 命令：`MATERIAL <name> TEXTURE <key|NONE>`

- 与既有 `RENAME/COLOR/TRANSPARENCY/DELETE` 同一语法层与同一编辑路径：
  一个命令 = 一次表写入 = 一次 revision = 一步撤销；`TEXTURE <同值>` 是 `material.no_change`。
- 语法只接受**一个 token**（或 `NONE`）；引号、空尾、多余 token 在语法层拒绝。
- 命令层再校验 key **存在于当前文档**，缺失按 `material.texture_unknown` 拒绝且不写文档。
  领域层只管格式（canonical key），快照层管“文档里真的存在”。
- `PAINT <name>` 不变：它只负责实体/面赋值；是否显示纹理由渲染期读取材质行决定，不改写网格
  几何，也不需要额外的“纹理赋值”命令。
- `cad_materials` 行增加 `texture`、`entities`、`faces`（`{entity, face}`）；赋值证据直接来自
  这张读取，不依赖显示表示。托盘 Edit 表单新增纹理 key 输入（`MATERIAL ... TEXTURE`），
  非 canonical key 由前端拒绝而不是猜测。

### 3. 渲染：材质纹理覆盖 display primitive，平面 UV 只补缺失参数化

- 整实体材质：`expand_entity` 读取 `Material.texture`，在 transform/clip/逐面拆分**之前**把
  key 套到 `DisplayPrimitive::Mesh` / `MeshWithStoredEdges` 上，并按网格 XY 包围盒生成
  `[0,1]` 平面 UV（零/非有限跨度取 0，保证有限）。在 transform 前生成意味着 INSERT/块实例共用
  同一套 UV。
- 逐面材质：`face_paint::split_mesh` 在拆组前若有任一带纹理的面材质且网格没有 UV，则生成一次
  平面 UV；每个 fragment 的 `submesh.texture` 取面材质的 key，未涂面回退实体/网格纹理。
- **importer 参数化优先**：网格已有 UV（glTF/SKP）时保留原 UV，材质纹理只替换 key；没有 UV
  的网格才生成平面 UV。`Mesh.texture` 在无材质纹理时原样保留。
- 文本 glyph（`MeshWithoutEdgeOverlay`）保持平面颜色，不生成 UV/纹理。
- 不写回几何：纹理与 UV 只存在于显示表示；`cad-db` 的网格仍只有顶点/三角形/面键。

## 不在本 ADR 范围（本轮切片边界）

- **独立纹理文件导入**（从任意图片文件插入 `textures/`）、纹理缩略图/尺寸解码、纹理拖放；
  纹理仍只来自 glTF/SKP 连接器。
- UV 编辑器/投影工具（球形/柱面/跟随面）、纹理平铺比例/偏移/旋转、每面独立 UV 变换；
  平面 XY 只是缺失参数化时的确定性填充。
- 非网格实体的纹理（线、文字、标注、精确 B-Rep 面）、材质球预览与 SketchUp 风格贴图着色。
- 逐面纹理的像素级/采样正确性验收：本轮只有表示层契约与命令/读取证据，没有像素或性能结论。

## 后果

- 材质行可以引用已导入纹理，`PAINT` 之后渲染器按材质采样；命令/读取层能独立证明赋值，
  显示层由 fragment 契约测试守住 texture key 与 UV 对齐。
- 低档归档不会静默携带纹理字段：要么升到 minor 55，要么按 `unsupported_minor` 拒绝。
- 未导入纹理的文档不会出现“假装有贴图”的材质行；`material.texture_unknown` 是稳定拒绝标记。

Linux 证据（2026-11-30，`--sequence materials`，
`/tmp/opencode/linux-materials-texture-20261130T210410`）：真实 `app-linux`（Vulkan，
`Quadro P620`，Mailbox）打开 `house.skp`，`cad_textures` 读出 4 张 JPEG；选中
`SkpPreviewMesh #64` 后 `PAINT Red` 创建文档行并写入整实体赋值，`MATERIAL "Red" TEXTURE
<key>` 让 `cad_materials` 同时读回该 key 与 `entities:[64]`，`TEXTURE NONE` 读回 `null`，
再设置同一 key 成功。命令/读取级 PASS；纹理在窗口中的视觉结果、UV 方向/比例与 `.ymodel`
真机保存→重开往返 NOT VERIFIED。详见
[`docs/validation-linux-material-texture-2026-11-30.md`](../validation-linux-material-texture-2026-11-30.md)。
