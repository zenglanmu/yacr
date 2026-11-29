# glTF Draco 与 STEP 环序/定向抢救验证记录（2026-11-29）

范围：[ADR-0105](adr/0105-gltf-draco-step-loop-salvage.md)。

- `cad-connector-gltf`：`KHR_draco_mesh_compression` 导入；只补齐 Draco accessor 的
  `bufferView` 占位并从 `extensionsRequired` 移除该扩展，其余文档仍由 `gltf` 1.4.1
  常规校验；几何由 `draco-oxide-decoder` / `draco-oxide-core` `=0.1.0-alpha.12`
  （`default-features = false` + `dequantize`）解码成中性网格。
- `cad-connector-step`：仅当第一次解码 0 面且报告含
  `topology.root-rejected` + `edge loop continuity` 时，对 Part 21 文本做有界环序修复
  （重排 `EDGE_LOOP` 成员、翻转必要的 `ORIENTED_EDGE` 标志），并按 `PLANE` 法向与
  `FACE_OUTER_BOUND`/`FACE_BOUND` 角色反向纠正顺时针环；第二次解码成功才采用，记
  `import.step.loop_order_repaired` 并 `Partial`。

环境：Linux x86_64，Rust 1.99.1（`rust-toolchain.toml`），`--locked`。没有真实 GPU
渲染/UI 打开验证；以下“真实文件”都是导入路径（`cad-cli-tools scan`），不是产品验收。

## 1. 契约测试与静态检查

| 命令 | 结果 |
|---|---|
| `cargo test --locked -p cad-connector-gltf` | **exit 0**（77 passed，含 `draco_compressed_glb_decodes_into_a_mesh` 与 `draco_json_gltf_with_an_embedded_buffer_decodes`） |
| `cargo clippy --locked -p cad-connector-gltf --all-targets -- -D warnings` | **exit 0** |
| `cargo check --locked -p cad-connector-gltf --target wasm32-unknown-unknown` | **exit 0**（Draco 解码依赖可编译到 wasm32） |
| `cargo test --locked -p cad-connector-step` | **exit 0**（18 passed，含 4 个 salvage 契约 + 1 个顺时针环定向契约） |
| `cargo clippy --locked -p cad-connector-step --all-targets -- -D warnings` | **exit 0** |
| `cargo fmt -p cad-connector-gltf -- --check` | **exit 0** |
| `cargo fmt -p cad-connector-step -- --check` | **exit 0** |
| `python3 scripts/check-architecture.py` | **exit 0**（41 packages，边界完整） |
| `python3 scripts/check-fixture-manifest.py` | **exit 0**（49 fixtures） |
| `python3 scripts/check-i18n.py` | **exit 0** |
| `python3 scripts/check-file-size.py` | **exit 1**：仅既有越界文件 `crates/cad-app/src/app_weldment.rs`（2007）、`crates/cad-app/src/constraint.rs`（1572）；本轮文件均在 1000 行内（gltf `scene.rs` 987、`draco.rs` 459；step `salvage.rs` 973、`lib.rs` 939、`tests.rs` 435） |

新增契约夹具：`fixtures/gltf/draco-triangle.glb`（1,196 B，合成 triangle，Draco
`KHR_draco_mesh_compression` required；GLB 与内嵌 `data:` buffer 的 JSON `.gltf` 两条路径
都使用它）。已登记 `fixtures/manifest`。

## 2. 真实文件导入（本地手工，未提交、非 CI）

文件：`fixtures/perseverance_rover.glb`（约 5 MB，公开 NASA Perseverance 资产，Draco
压缩，`EXT_texture_webp` 可选且每个 texture 有 JPEG 回退）与
`fixtures/perseverance_rover.step`（约 164 MB，由前者转换出的 AP214 扁平 B-rep）。
两个文件都**未提交**，不是厂商样本，也不是产品验收。

```
cargo run --locked -p cad-cli-tools -- scan fixtures/perseverance_rover.glb
```

exit **0**：

- `entities = 252`；`units = Meter`。
- `completeness = partial`（36 项），全部是既有如实损失：
  `import.gltf.normal_scale_not_imported`、`import.gltf.degenerate_triangle`、
  `import.gltf.skin_ignored` / `animation_ignored`，以及 Draco 的 `JOINTS_0`/`WEIGHTS_0`
  → `import.gltf.draco_attribute_unsupported`。
- 没有 `import.gltf.draco_decode` / `draco_buffer` / `draco_attribute_missing`；
  没有纹理拒绝（texture 的 JPEG 回退被导入，WebP 本身未被解码）。

```
cargo run --locked -p cad-cli-tools -- scan fixtures/perseverance_rover.step
```

exit **0**：

- `entities = 252`，`units = Millimeter`，`completeness = partial`。
- `diagnostics = 192`：**0** `import.step.face_refused`、**0** `import.step.empty_body`；
  189 条既有 `import.step.loss.topology.shell-disconnected-faces` warning、1 条
  `import.step.loop_order_repaired`、1 条 `import.step.units_canonicalised`、1 条
  `import.step.loss.decode.opaque-record-preserved`。
- 修复计数来自导入报告：132,665 个环重排、154,684 个方向标志翻转、15,696 个环因
  平面法向/外环角色被整条反向；坐标、曲线、face id 未改。
- 独立符号审计（对修复后的字节用同一 Newell 公式）为 199,467 正面积 / 0 负面积。
- 修复前同一导入为 0 面（`import.step.no_brep_faces`）；只做连续性重排、不做定向时，
  199,467 面中 100,509 面被 tessellator 以 “no outer loop …” 拒绝。

## 3. NOT RUN

- 全量 workspace 测试与全量门禁（`cargo test --workspace`、workspace clippy/check、
  `check-workflows.py` 等）：**NOT RUN**。
- 桌面 UI 真正打开这两个文件、窗口渲染、GPU/像素/性能：**NOT RUN**。
- Windows/macOS/Android/Web 的运行时：**NOT RUN**。
- 真实厂商 STEP/IFC/Revit 样本对照：**NOT RUN**；本轮 STEP 文件是 GLB 转换产物。
- `EXT_texture_webp` / WebP 解码、蒙皮/动画导入：**NOT IMPLEMENTED**（本仓库没有相应通道）。

## 4. 结论边界

- 本轮证明的是：这两个本地样本在 Linux 的导入路径上不再失败，失败会以稳定标记显式
  报告。它不证明所有 Draco 资产、所有 AP214 导出器、所有平台或渲染结果。
- 兼容性表与 ADR-0105 已记录诊断码与边界；UI/发行说明不应复制这些细节。
