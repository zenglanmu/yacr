# rvt 补丁台账（已关闭：无补丁）

> **当前状态（2026-12-29）：没有 `rvt` 补丁。** workspace 精确钉住 **0.31.0**（crates.io），
> 根 `Cargo.toml` 不再有 `[patch.crates-io]`，`vendor/rvt` 与 `scripts/test-rvt-patch.sh`
> 已删除。ADR-0035 保留为历史决策，`scripts/check-architecture.py` 的补丁策略仍然生效：
> 将来若重新打补丁，只允许 `acadrust`/`rvt`，必须重新登记本文件并固定版本/路径。

## 1. 关闭依据

原补丁 `rvt-alpha-1` 只改 `src/ifc/gltf.rs`：整块预览体在“多材质 / 单材质但颜色未读到 /
单 profile / 层集”时沿用类别色板，但 alpha 取**最透明**的已读材质。关闭依据：

- 本仓提交的上游 PR **#2109** 于 **2026-11-20** 合并（`bc89a55b`），进入 **0.26.0**
  （2026-11-27 发布），并保留到 **0.27.0**（2026-11-30 发布）。上游现在有
  `all_transparent_alpha`。
- **规则不完全相同**：0.26.0 只在“所有材质都读到且都透明”时取 alpha（取其中最不透明的），
  混合玻璃 + 不透明材质的整块构件保持类别 alpha；上游在 review 中明确拒绝“整块画成玻璃”。
  0.27.0 的 #2187 另外把 Revit 2024、从保存图形绘制的门/窗/灯具按材质拆成多个 primitive，
  玻璃取其材质 alpha、其余不透明；记录盒（未读到保存图形）仍是整块类别 alpha。
- 0.27.0 仍不写纹理（无 `images`/`textures`/`TEXCOORD_0`），原补丁也没有、且不应增加纹理。
- 实测（本机 Linux，2026-12-03；真实样本未提交）：

  | 样本 | 0.25.0 + 本补丁 | 0.27.0（无补丁） | 说明 |
  |---|---|---|---|
  | `rmeadvancedsampleproject.rvt`（Revit 2024，39,055,360 B） | meshes=6783, triangles=3317956, explicit_opacity=746 | meshes=6932, triangles=3540172, explicit_opacity=729 | 少 17 个显式不透明度，对应旧补丁整块涂成玻璃的混合材质体（推断，与 17 个玻璃门的旧记录吻合）；诊断 `import.rvt.alpha_chosen` 仍存在 |
  | `racbasicsampleproject.rvt`（19,722,240 B） | meshes=556, triangles=1420810, explicit_opacity=115 | meshes=578, triangles=1437160, explicit_opacity=88 | 少 27；几何随 0.26/0.27 的保存图形读取增加 |

  `cargo test -p cad-connector-rvt --locked`：**48 passed**；`cargo check -p cad-connector-rvt
  --all-targets` 与 `--target wasm32-unknown-unknown` 通过；连接器源码未因 0.27.0 改动。
  完整命令与 NOT RUN 项见 `docs/validation-rvt-2026-12-03.md`。

## 1b. 0.27.0 → 0.29.0（2026-12-16）

- 上游 **0.28.0 / 0.29.0** 无 `[patch]`；`Cargo.toml` 改为 `=0.29.0`，`Cargo.lock` 同步更新
  （`rvt` 0.29.0 要求 `serde_json >= 1.0.157`）。
- 0.29.0 新增 `rvt::research::symbol_graphics`（家族符号保存图形）、`research::geo_location`、
  视图目录的 `ViewFrame`/`CropSides`/图纸参数与修订/视口标题族字段；`ExportOptions` 新增
  `site`（仍默认关闭，连接器未开启）。`cad-connector-rvt` 在 `decode_to_glb` 中开启
  `.with_family_extrusions(true)`，让上游在可复现保存网格时用家族自身拉伸取代保存网格。
- 家族文件（`.rfa`/`.rft`）不再一律拒绝：连接器解析 `PartAtom` 的家族名/类别/taxonomy/
  OmniClass/类型表与类型参数，映射为 `BimDefinition::Type`（`class = "FamilyType"`，pset
  `Family` / `Revit Type Parameters` / `Revit Type Parameter Metadata`）；无几何时以真实的
  零实体文档导入并记 `import.rvt.family_metadata` + `import.rvt.family_metadata_only`
  （`Partial`，不伪造几何）；`PartAtom` 不可读仍按 `import.rvt.family_no_geometry` 拒绝。
  `run_export` 仍对家族尝试（上游 0.29 仅覆盖独立 2020 革命体），失败记
  `import.rvt.family_export_failed` 并继续元数据导入。家族路径的 release 状态统一记
  `experimental`（上限 `Unverified`）。
- 验证见 `docs/validation-bim-family-expansion-2026-12-16.md`（本轮）；真实 `.rfa` 样本仍
  **NOT VERIFIED**。

## 1c. 0.29.0 → 0.31.0（2026-12-29）

- 上游 **0.30.0 / 0.31.0**（均 2026-12-23 发布）无 `[patch]`；`Cargo.toml` 改为 `=0.31.0`，
  `Cargo.lock` 同步（`rvt` 0.29.0 → 0.31.0，并新增 `cfb` 0.17.0 依赖）。`unstable-research`
  与 `ExportOptions`/`research` 等已用 API 未变，**`cad-connector-rvt` 源码零改动**。
- 0.30.0 主要让导出更接近 Revit 自己的结果：材质/房间/楼层对更多元素一致；Revit 2023+
  的梁按 Revit 的切割结束；2024 的墙让位于切它的柱；墙包含几乎全部幕墙洞口；2015–2023
  的保存文件从其自身记录取类型/楼梯/楼层。新增导出内容：钢筋、MEP 空间、场地族与
  toposolid、电缆桥架、柔性风管、管/风管附件、给排水设备、通信设备、保温层、梁系统与
  桁架、轴网线、HVAC 分区、门的开启方向。
- 0.31.0 让 2015–2022 的保存文件也按保存图形绘制（此前只有 2023+）；多层墙的各层在
  大多数转角/接头处按 Revit 的终止位置结束；多元素共享的网格只写一次（BIM4LCA 办公
  文件 IFC 123→77 MB、GLB 69→35 MB）。
- 影响边界：仍**不写纹理**（无 `images`/`textures`/`TEXCOORD_0`），PBR 仍为按材质名的
  启发式（`import.rvt.pbr_heuristic`），`ExportOptions.site` 仍保持关闭；`cad-connector-rvt`
  仍把 GLB 作为内部交接格式。已读流/诊断/export notes 契约不变。
- 验证：`cargo test -p cad-connector-rvt --offline --locked`（51 passed）、
  `cargo test -p cad-app --lib --offline --locked`（5832 passed/3 ignored）、
  `cargo check --workspace --lib --offline --locked` exit 0；详见
  `docs/validation-rvt-031-upgrade-2026-12-29.md`。真实 RVT 样本上的新导出一致性
  （0.30/0.31 的上游指标）**NOT VERIFIED**（本地无真实 .rvt 样本运行）；其余载体运行时
  **NOT VERIFIED**。

## 2. 已知差异与后续工作

- **混合材质的整块构件不再整块透明**。这是上游的有意选择；旧补丁的观感（整扇玻璃门透明）
  与上游规则（门框应不透明）冲突。若要更精确，只能等上游在更多记录盒上读到保存图形，或在
  本仓实现逐 primitive 拆分。
- **连接器尚未消费逐 primitive 材质**。0.27.0 对 #2187 的元素写出多个 primitive；当前
  `cad-connector-rvt` 要求同一 node 的所有 primitive 材质一致，不一致时退回 `ByLayer` 并记
  `import.rvt.material_ignored`。这是显式降级，不是静默成功；两个本地样本都没有触发。
  后续若要在预览里显示“玻璃 + 门框”，需要在 GLB reader 与 `cad-db` 的逐面材质（ADR-0081）
  之间增加映射。
- **research API 已启用**：`rvt = { version = "=0.31.0", features = ["unstable-research"] }`
  暴露 `rvt::research`（views/sheets/viewports、`symbol_graphics`、`geo_location` 等）与
  feature-gated `rvt-views`。除 views 已在 `source_views` 使用外，其余新面未接线；使用前需
  另立 seam 与契约测试。

## 3. 将来重新打补丁时

1. 先证明必要性：写清上游版本、复现、为何升级或工作区规避不可行。
2. 只允许 `acadrust` / `rvt`；版本/revision 固定，补丁源用仓库内固定路径（不接受浮动分支）。
3. 在本文件重新建立台账行：上游版本/rev、路径、改动文件、理由、行为差异、已运行测试、
   NOT RUN、上游 issue/PR、移除条件。
4. 同步契约测试与 `docs/validation*.md`；`scripts/check-architecture.py` 会强制台账存在、
   版本匹配、`Cargo.lock` 解析自该路径。
