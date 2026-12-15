# 第三方来源与许可

- acadrust：正式 0.6.9，唯一依赖入口 cad-connector-acadrust；未修改上游，未使用 Cargo patch。
  上游 <https://github.com/hakanaktt/acadrust>。DWG/DXF 导入与实验性 DWG 导出都经该适配层；
  采用 API 与对外分发前审计锁定包许可及其传递依赖。
- tobj 4.0.5：Wavefront OBJ 读取器，MIT，上游 <https://github.com/Twinklebear/tobj>。
  仅由 `cad-connector-mesh` 依赖；`default-features = false`（不启用 `ahash`）以保持
  `wasm32-unknown-unknown` 可编译。
- stl_io 0.11.0：ASCII/二进制 STL 读取器，MIT，上游 <https://github.com/hmeyer/stl_io>。
  仅由 `cad-connector-mesh` 依赖；纯 Rust、无传递依赖。
- cadkit-dgn / cadkit-core 0.5.4：Bentley DGN V7（ISFF）/ V8（OLE-CFB）的 clean-room
  读取器与中性 `Document` 模型，**MIT OR Apache-2.0**，上游
  <https://github.com/TNYCL/cadkit>。仅由 `cad-connector-dgn` 依赖；版本在 workspace 中
  **精确固定**（`=0.5.4`），`cadkit-dgn` 关闭默认 `write` feature（不引入 V8 writer 与可选
  `cfb`）。读取路径是纯 Rust、无 C 依赖、上游 `unsafe_code = forbid`；**未修改上游源码、
  无 Cargo patch、无 vendoring**。它是 2026-10 才出现的 0.x crate（单一维护者），因此只按
  `docs/dgn.md` 声明的边界提供**矢量文档导入**，不宣称 V8i/CONNECT/ORD 或真实 MicroStation
  兼容；其传递依赖（`flate2`/`miniz_oxide`、`encoding_rs`、`serde`/`serde_json`、
  `thiserror` 等）的实际版本与许可证见 Cargo.lock，分发前需做完整依赖审计。
- solidcore 1.0.1 / solidcore-ops / solidcore-record / solidcore-convert / solidcore-tess
  0.1.0（git）：SMLib 的纯 Rust 移植（NURBS B-rep 内核、可移植 record、编辑算子、NURBS 显示
  网格器），**Apache-2.0**（上游 `LICENSE` + `NOTICE`，版权 NVIDIA CORPORATION &
  AFFILIATES 的上游 SMLib 移植来源见上游 `ATTRIBUTION.md`），上游
  <https://github.com/tangency-labs/solidcore>，**固定 git revision**
  `f4351c352ce73b33552d15bb330cae94820f7fa8`。仅由 `cad-kernel-solidcore` 依赖
  （`solidcore-ops` 传递引入内核 `solidcore` 与转换层 `solidcore-convert`；`solidcore-tess`
  由该 crate 的显示网格器直接依赖；同一 pin 还传递引入 `solidcore-kernel`、`solidcore-numerics`、
  `solidcore-blend`、`solidcore-offset`、`solidcore-sweep` 等上游 crate 与 `cad-geom`/`cad-mesh`/
  `cad-values`/`cad-refusals`，全部 Apache-2.0、同一仓库）。
  选择 git 而非 crates.io：crates.io 1.0.1 是更旧的单 crate 发布，不含本接缝需要的
  `solidcore-ops`（`Body`/记录构建）与 `CancelToken` 取消钩子，这些 crate 上游声明
  `publish = false`。**未修改上游源码、无 Cargo patch、无 vendoring**；`Cargo.lock` 记录该 git
  revision。它是 API 自陈 experimental 的内核，本仓库只按 ADR-0036 已落地的范围（平面与解析曲面
  基本体、拉伸、布尔、质量属性、单边倒角、单面偏置；圆角/抽壳与 NURBS 编辑未接）使用它，其传递
  依赖的实际版本与许可证见 Cargo.lock，分发前需做完整依赖审计。
- manifold-rust 0.19.6：Manifold 3D 几何库（C++ v3.5.4）的**纯 Rust 移植**，并带有上游没有的
  robust 精确有理数引擎（网格布尔、构造器、2D cross-section、凸包、Minkowski、SDF、
  smooth/refine/simplify、朝向/实体重建修复、取消与进度），**Apache-2.0**，上游
  <https://github.com/larsbrubaker/manifold-rust>。仅由 `cad-kernel-manifold` 依赖
  （`scripts/check-architecture.py` 强制该唯一所有者；只有载体 app 可运行时依赖该适配 crate）；
  版本在 workspace 中**精确固定**（`=0.19.6`），**不启用 `parallel`**（默认顺序路径确定且
  wasm 可用），未修改上游源码、无 Cargo patch、无 vendoring。它以纯 Rust 编入
  `wasm32-unknown-unknown`，不引入 C/C++ 工具链。上游是 2026-07 才出现的 0.x 项目（pre-1.0），
  本仓库只按 ADR-0061 的接缝使用它；其传递依赖（`clipper2-rust`、`dashu-int`/`dashu-ratio`、
  `num-traits`、`rustc-hash` 等）的实际版本与许可证见 Cargo.lock，分发前需做完整依赖审计。
- cadmpeg-codec-step 0.6.12：ISO 10303-21（STEP，AP203/AP214/AP242）Part 21 解码器，
  Apache-2.0，上游 <https://github.com/cadmpeg/cadmpeg>。仅由 `cad-connector-step` 依赖；未修改。
- structured-zstd 0.4.3：纯 Rust 的 RFC 8878 zstd 编解码器，Apache-2.0，上游
  <https://github.com/structured-world/structured-zstd>。仅由 `cad-store-zip` 依赖，
  用于 `.ymodel` JSON 条目的 zstd 帧；workspace 中**精确固定**（`=0.4.3`），
  `default-features = false, features = ["std"]`（不引入 CLI、字典训练、legacy 解码或
  SIMD kernel 依赖），可编 `wasm32-unknown-unknown`。未修改上游源码、无 Cargo patch。
  其输出是标准 zstd 帧，C `zstd` / `ruzstd` 均可读取；实际版本与许可证见 Cargo.lock。- cadmpeg-ir 0.6.12：cadmpeg 的中立 CAD IR（拓扑、单位、产品/occurrence、loss 报告与
  `Codec` 契约），Apache-2.0，同一上游。仅由 `cad-connector-step` 直接依赖（`Codec`/
  `DecodeOptions` 定义在此 crate，不在 codec crate）；未修改。
- cadmpeg-tessellate 0.6.12：cadmpeg 的 B-rep 逐面三角化器，Apache-2.0，同一上游。
  仅由 `cad-connector-step` 依赖；未修改。三个 cadmpeg crate 都未启用额外 feature。
- ifc-lite-core / ifc-lite-geometry 28.3.0：IFC（IFC2X3/IFC4/IFC4X3）Part 21 读取器与
  建筑几何网格化器，**MPL-2.0**，上游 <https://github.com/LTplus-AG/ifc-lite>。仅由
  `cad-connector-ifc` 依赖；版本在 workspace 中**精确固定**（`=28.3.0`），未启用额外 feature；
  **两个 crate 的文件均未修改**（未打补丁、未复制其源码，也不修改其源文件）。MPL-2.0 是
  文件级 copyleft：披露义务针对被修改的源文件，本仓库不作任何修改，仅以编译产物形式链接；
  其源码可从上游与 crates.io 取得。该 crate 内含若干传递依赖（如 `i_overlay`、
  `geometry-predicates`、`nalgebra`）；实际版本与许可证见 Cargo.lock，分发前需做完整依赖审计。
- ifc-lite-export / ifc-lite-processing 28.3.0：同一上游的 IFC4 导出计划执行器（skeleton、
  `Disposition::Add`、`IfcTriangulatedFaceSet` 写出）与几何处理管线，**MPL-2.0**，上游
  <https://github.com/LTplus-AG/ifc-lite>。`ifc-lite-export` 仅由 `cad-connector-ifc` 的 IFC4
  writer 依赖；`ifc-lite-processing` 在同一 workspace 中一并固定，使 `ifc-lite-export` 的 caret
  依赖不能把 28.3.0 家族漂移到读取器 `=28.3.0` 之外。两者版本在 workspace 中**精确固定**
  （`=28.3.0`），未启用额外 feature（28.3.0 的默认 feature 会编入 CityJSON 写出器与其传递
  依赖 `i_overlay`，以及 `ifc-lite-processing` 的 native result cache；运行时默认不启用缓存）；
  **上游文件均未修改**（未打补丁、未复制其源码）。MPL-2.0
  是文件级 copyleft：本仓库不作任何修改，仅以编译产物形式链接；其源码可从上游与 crates.io
  取得。其传递依赖的实际版本与许可证见 Cargo.lock，分发前需做完整依赖审计。
- rvt 0.27.0：Autodesk Revit（`.rvt`/`.rte`/`.rfa`/`.rft`）的 clean-room 读取器与
  IFC4/glTF/plan-SVG 导出器，**Apache-2.0**，上游 <https://github.com/DrunkOnJava/rvt-rs>。
  仅由 `cad-connector-rvt` 依赖；版本在 workspace 中**精确固定**（`=0.27.0`），启用上游的
  `unstable-research` feature（暴露 `rvt::research` 的 views/sheets/viewports 与
  feature-gated `rvt-views`，不增加依赖）。**当前依赖的源码未修改**：早期 `vendor/rvt`
  透明度补丁已由上游 PR #2109（0.26.0）与 #2187（0.27.0）取代，见 `docs/rvt-patches.md`
  与 ADR-0035。
  它是 **preview** 读取器：2008–2023 的构件体是包围盒，2024/2025 为 `partial`，
  2026/2027 为 `experimental`，家族文件没有几何；本仓库不把其输出用于测量。
  其传递依赖（`cfb`、`earcut`、`quick-xml`、`md-5`、`sha2` 等）的实际版本与许可证见
  Cargo.lock，分发前需做完整依赖审计。
- gltf 1.4.1（含 `gltf-json` 1.4.1、`gltf-derive` 1.4.1）：glTF 2.0 / GLB 读取器与
  文档校验器，**MIT OR Apache-2.0**，上游 <https://github.com/gltf-rs/gltf>。由
  `cad-connector-gltf`（用户可见的 `.gltf`/`.glb` 导入 lane）与 `cad-connector-rvt`（读取 `rvt`
  生成的**内部**单缓冲 GLB）依赖；`default-features = false` 并只启用
  `utils`/`names`/`extras`（`extras` 只读 `rvt` 材质的 `colourSource`/`alphaSource`
  来源字段），因此不引入 `image` 及其编解码依赖；版本在 workspace 中**精确固定**（`=1.4.1`），
  **未修改上游源码**（未打补丁、未复制其源码）。
- draco-oxide（`draco-oxide-decoder` / `draco-oxide-core` 0.1.0-alpha.12）：纯 Rust 的
  Draco 几何解码器，**MIT OR Apache-2.0**，上游
  <https://github.com/reearth/draco-oxide>。仅由 `cad-connector-gltf` 依赖，用于
  `KHR_draco_mesh_compression` 的**解码**（`default-features = false` + `dequantize`，
  不含编码器、点云与 `image`/OBJ 依赖）；版本在 workspace 中**精确固定**（`=0.1.0-alpha.12`），
  **未修改上游源码、未打补丁、未做 vendoring**。它是 alpha 预发布版本：API 可能随 alpha 变动，
  升级时必须重新跑 Draco 契约夹具（`fixtures/gltf/draco-triangle.glb`）。
- base64 0.22.1：Base64 编解码，**MIT OR Apache-2.0**，上游
  <https://github.com/marshallpierce/rust-base64>。由 `cad-connector-gltf` 依赖
  （`.gltf` 的 `data:` buffer 解码与 JSON `.gltf` 的 buffer 内嵌为 base64 data URI）；
  该版本已在 `Cargo.lock` 中（既有传递依赖），workspace 以 `base64 = "0.22"`
  声明，**未修改上游源码**。
- png 0.18.1：PNG 编解码，**MIT OR Apache-2.0**，上游 <https://github.com/image-rs/png>。
  由 `cad-connector-ifc`（IFC 纹理 RGBA8 → 确定性 PNG，ADR-0038）与既有图像解码路径
  （`cad-resources`/`cad-platform`/`cad-render-wgpu`）依赖；workspace 以
  `png = "0.18"` 声明，`Cargo.lock` 解析为 0.18.1，**未修改上游源码、未打补丁、未做 vendoring**。
- sha2 0.11.1：SHA-256 摘要，**MIT OR Apache-2.0**，上游
  <https://github.com/RustCrypto/hashes>。由 `cad-connector-core`（文档纹理的内容寻址键）、
  `cad-store-zip`（`.ymodel` entry 的 `sha256` 校验）与 `cad-host`（保存冲突检测）直接依赖
  （`cad-connector-acadrust` 既有依赖沿用）；workspace 以 `sha2 = "0.11"` 声明，`Cargo.lock`
  解析为 0.11.1，**未修改上游源码、未打补丁、未做 vendoring**。（`Cargo.lock` 中的
  `sha2 0.10.9` 来自 `rvt` 等传递依赖，不是本仓库的直接依赖。）
- skpwright 0.6.0：SketchUp（`.skp`）的 clean-room 读取器，**GPL-3.0-only**，上游
  <https://github.com/hew3d/skpwright>。仅由 `cad-connector-skp` 依赖；版本在 workspace 中
  **精确固定**（`=0.6.0`），未启用额外 feature，上游源码**未修改**（未打补丁、未复制其源码）；
  它只有**一个**依赖 `miniz_oxide`（纯 Rust），本仓库的导入 lane 也是纯 Rust、无平台依赖。
  它是 **preview** 读取器：输出三角形、实例变换、tag、材质颜色/不透明度与**正面**基色纹理
  字节（ADR-0038 起由本仓库导入为文档纹理 + UV0）；本仓库不导入边/曲线、场景、剖切面、标注，
  背面纹理与外部图像引用按名报告，不把其输出用于测量。主仓许可是 **AGPL-3.0**，
  可与 GPL-3.0 代码组合（AGPLv3 §13）；**skpwright 部分对下游仍按 GPLv3 分发**，不因组合而
  改许可。其唯一传递依赖的实际版本见 Cargo.lock，分发前需做完整依赖审计。
- MiniCAD：轻量开源 2D/3D CAD，仅作为功能与实现参考；未复制其源码，也不是构建或运行时依赖。
- wgpu / Tauri / GTK：桌面 UI 与渲染技术方向。wgpu 仅由 `cad-render-wgpu` 依赖；桌面宿主使用
  Tauri 2（WebView）+ GTK3/WebKitGTK 4.1 + 原生 GTK/wgpu CAD 分区。
  具体版本与传递依赖见 Cargo.lock；
  依赖许可证需建立分发审计。
- OpenCADStudio：历史上曾作为功能规格与 UI 交互参考；该参考练习已于 2026-10-15 结束，本地参考目录 `docs/ui-requirements/` 已移除。其不作为源码采用来源，未复制其代码；此前调查记录保留在 `docs/migration-map.md`，其中记录未复制代码；不构成新的源码/资源复制授权。
- glam/serde/serde_json/thiserror 等实际依赖见 Cargo.lock；依赖许可证需建立分发审计。
- QCAD `flange` 测试样本：`fixtures/dxf/qcad-flange/{flange.dxf,flange.png,flange.pdf}`，
  来自 <https://github.com/qcad/qcad> 的 `examples/`（`master` `dcf5754b`，2026-10-03 经
  操作者代理下载；字节数与 SHA-256 见同目录 `SOURCE.md`）。QCAD `LICENSE.txt` 声明 QCAD 3
  源码为 GPLv3（附加例外）、图标与文档为 CC BY 3.0；`examples/` 无逐文件声明，按上述条款
  使用并保留本署名。仅作渲染回归输入与人工参考，不表示与 QCAD/RibbonSoft 存在关联或背书。
- Khronos `BoxVertexColors.glb` 测试样本：`fixtures/gltf/BoxVertexColors.glb`，来自
  <https://github.com/KhronosGroup/glTF-Sample-Assets> 的
  `Models/BoxVertexColors/glTF-Binary/BoxVertexColors.glb`（固定提交
  `5bad5aaa0bbb5d0f9cdc934e626f27d0df1e79b8`，2026-11-30 下载；1,924 字节，SHA-256
  `9c48227f33b0ba2fbcf23b98ebf60d1c8ae0c6e6c5281e0aa3cc58affee10382`，源与许可细节见
  `fixtures/gltf/SOURCE.md`）。上游模型 README 标注
  `© 2023, Public. Creative Commons Zero v1.0 Universal`，作者 Marco Hutter
  (<https://github.com/javagl/>)；按 **CC0 1.0** 原样分发、未修改。该文件仅作外部 glTF 导入
  契约夹具（一个闭合单位立方体，含 `COLOR_0`），不表示 Khronos 或作者与本仓库存在关联或背书，
  也不是 glTF/vendor 兼容性或渲染验收证据。
- `fonts/NotoSansCJKsc-Regular.otf`：Noto Sans CJK SC Regular，来自
  <https://github.com/notofonts/noto-cjk> 固定提交
  `f8d157532fbfaeda587e826d4cd5b21a49186f7c` 的
  `Sans/OTF/SimplifiedChinese/NotoSansCJKsc-Regular.otf`，原样分发、未修改。
  字节数 16437364，SHA-256
  `2c76254f6fc379fddfce0a7e84fb5385bb135d3e399294f6eeb6680d0365b74b`，
  SIL Open Font License 1.1（文本见 `fonts/NotoSansCJK-OFL.txt`），版权行
  `Copyright 2014-2021 Adobe (http://www.adobe.com/), with Reserved Font Name 'Source'.`。
  未修改即无需按 RFN 改名；仅作为缺字时的默认 CJK 回退轮廓面随发布包分发。
- 未捆绑用户图纸、厂商插件或专有字体；已捆绑的开源 QCAD 样本来源与许可独立核对，
  不由主仓库许可推断。
- `fonts/osifont.ttf`：QCAD（<https://github.com/qcad/qcad>）`fonts/osifont.ttf` 的副本，
  原始字体项目 osifont（<https://github.com/hikikomori82/osifont>），GNU GPL v3 附字体例外。
  下载日期 2026-10-09 经 jsDelivr；来源 URL、字节数与 SHA-256 见 `fonts/SOURCE.md`。
  本仓库为 AGPL-3，可与 GPL 组件组合；仅作为 CAD 文字默认轮廓回退面随发布包分发。
- `@earendil-works/pi-ai` 1.10.0：AI Agent 侧栏的 LLM 协议/流式工具调用引擎，MIT，上游
  <https://github.com/earendil-works/pi>（npm 包精确固定为 `1.10.0`，未修改；仅前端按需加载其
  `models` 与懒加载 OpenAI-completions 适配器，传递依赖版本见 `apps/desktop-ui/package-lock.json`）。
