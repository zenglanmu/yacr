# ADR-0111：文档纹理库读取（`cad_textures`）

- 状态：**已接受（决策，2026-11-30）**；**已实现（2026-11-30，Rust/宿主契约；Linux 真机证据见文末）**
- 关联：ADR-0038/0039（Mesh 纹理/PBR）、ADR-0062/0079/0081（文档材质/涂刷）、ADR-0109（宿主读取 seam）

## 背景

glTF 与 SKP 连接器已经把 base-colour 纹理字节存进文档（`DrawingDatabase::textures`，
`.ymodel` 的 `textures/<key>`），`Mesh.texture`/UV0 也由连接器填充、渲染器按该通道采样。
但材质托盘只有扁平的 `tables/materials.json` 行，没有读取**文档里实际有什么纹理**的通道；
材质库无法列出/引用已经导入的纹理。

## 决策

- 新增 `cad_textures` 读取（`kind: "textures"`），走现有 request-carrying `HostRead` seam：
  - 返回每个文档纹理的 **key**（`<sha256>.<png|jpg>`，与 `Mesh.texture`/材质行同一个字符串）和
    **字节数**；不返回字节、不解码图片；
  - 上限 `TEXTURE_LIST_MAX_ROWS = 1024`；`total` 是全部 key 数，`truncated` 明确页面是否截断；
  - 无文档 → 空列表（诚实的“没有纹理”），不是错误；没有 seam 的载体按
    `unsupported-runtime: textures` 具名拒绝，不返回空列表冒充“没有纹理”。
- 共享实现：`HostReadRequest::Textures` / `HostReadAnswer::Textures` + `CadSession::textures`
  + `cad_ui_core::texture::TexturesResponse`；每个载体的 `HostReadFn` 闭包不需要新增文件，
   按 ADR-0109 的 seam 规则只走既有闭包。
- 不改变 `.ymodel` 档位：纹理字节与 key 已经是既有格式；本读取只是列表投影。

## 不在本 ADR 范围（本轮切片边界）

- **纹理文件导入命令**（从任意图片文件插入 `DrawingDatabase::textures`）：本轮没有新增
  host 二进制队列；已导入的文档纹理来自 glTF/SKP 连接器。
- **材质行引用纹理**（`tables/materials.json` 的 texture 字段 / minor 提升）、`PAINT` 把纹理
  赋给实体或网格面、UV 生成与逐面纹理 fragment。——以上已由 ADR-0112（minor 55）实现，
  读取通道本身不变。
- 纹理缩略图/尺寸解码、材质库 UI 列表、跨载体导入；编辑器/GPU 采样改动（现有 `Mesh.texture`
  采样路径保持不变）。

## 后果

- 材质库/证据可以读取文档真实拥有的纹理 key 与大小，为下一步“材质行 + 赋值”提供权威列表。
- 不把“读到列表”写成“纹理已能赋给材质/面”；也不把 connector 导入的纹理冒充独立纹理导入 UI。

Linux 证据（2026-11-30，`--sequence materials`，
`/tmp/opencode/linux-materials-20261130T194912`）：真实 `app-linux` 打开 `house.skp`，
`cad_textures` 返回 4 个 JPEG key（17,984 / 16,975 / 50,990 / 1,820,445 字节），
`total:4` / `truncated:false`；`cad_materials` 为空。Rust 契约另有 host 纹理列表、无文档空列表、
wire kind round-trip/no-lane marker 用例。
