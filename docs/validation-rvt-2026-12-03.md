# RVT：`rvt` 0.25.0 + 补丁 → 0.27.0，移除 `vendor/rvt`，启用 `unstable-research`

日期：2026-12-03。范围：`cad-connector-rvt` 的依赖升级与补丁移除；不改变 RVT 的
“预览”定位（测量恒 `Unsupported`，completeness 恒 `Partial`）。

## 1. 上游状态

- crates.io 最新：**0.27.0**（2026-11-30）；0.26.0 于 2026-11-27 发布。
- 本仓提交的 PR **#2109** 于 2026-11-20 合并（`bc89a55b`），随 **0.26.0** 发布：
  `all_transparent_alpha`，只有“所有材质都读到且都透明”的整块构件取 alpha（取最不透明者）。
- **0.27.0**：#2187 在 Revit 2024 的 GLB 里把从保存图形绘制的门/窗/灯具按材质拆成多个
  primitive（玻璃取其材质 alpha，其余不透明）；#2187 的记录盒限制仍适用。
- `v0.27.0...main` 的 21 个提交没有改 `src/ifc/gltf.rs`（glTF 输出不变）；master 新增
  `--site`/research/CI 内容，不影响本仓的 GLB 导入路径。

## 2. 本仓改动

- `Cargo.toml`：`rvt = { version = "=0.27.0", features = ["unstable-research"] }`；
  删除 `[patch.crates-io]` 与 `[workspace] exclude = ["vendor/rvt"]`；`Cargo.lock`
  解析到 registry 的 0.27.0（有 `source`/`checksum`）。
- 删除 `vendor/rvt/`（212 个文件）与 `scripts/test-rvt-patch.sh`；
  `.github/workflows/core.yml` 与 `scripts/lib/check_workflows/contracts.py` 移除该步骤。
- 文档：`AGENTS.md`、`docs/architecture.md`、`docs/compatibility.md`、
  `THIRD_PARTY_NOTICES.md`、ADR-0035（标记 Closed/Superseded）与
  `docs/rvt-patches.md`（改为关闭记录）。
- 连接器只改注释/诊断措辞（版本号 0.27.0；`alpha_chosen` 现在只描述类别默认 alpha）；
  没有运行时逻辑改动。

## 3. 已运行证据（本机 Linux，2026-12-03）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-connector-rvt --locked` | **48 passed, 0 failed**（exit 0） |
| `cargo clippy -p cad-connector-rvt --all-targets --locked -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo check -p cad-connector-rvt --target wasm32-unknown-unknown --locked` | exit 0 |
| `python3 scripts/check-architecture.py` | `Architecture OK: 41 packages`（exit 0） |
| `python3 scripts/check-workflows.py` | OK（exit 0） |
| `python3 scripts/test-ui-migration-guards.py` | 31 tests OK（exit 0） |
| `cargo tree -e features -p cad-connector-rvt --locked` | 含 `rvt feature "unstable-research"`（与 `default` 并列） |

真实样本（未提交）：

| 样本 / 用例 | 0.25.0 + 补丁（旧基线） | 0.27.0（本次） |
|---|---|---|
| `rmeadvancedsampleproject.rvt` / `a_real_revit_project_imports_when_supplied` | meshes=6783, triangles=3317956, explicit_opacity=746 | **meshes=6932, triangles=3540172, explicit_opacity=729**；`import.rvt.alpha_chosen` 存在；无 `import.rvt.material_ignored` |
| `racbasicsampleproject.rvt` / 同上 | meshes=556, triangles=1420810, explicit_opacity=115 | **meshes=578, triangles=1437160, explicit_opacity=88**；无 `material_ignored` |
| `rmeadvancedsampleproject.rvt` / `a_real_project_imports_bim_when_YACR_TEST_RVT_is_set` | elements=6783, element_psets=44928, with_level=6702, with_type=6650 | **elements=6932, element_psets=45822, with_level=6851, with_type=6799** |

解释（推断）：显式不透明度减少的 17（rmeadvanced）与 27（racbasic）是旧补丁把“混合玻璃 + 不透明
材质”的**整块**构件涂成玻璃的差异；上游 0.26.0 有意只对全透明材质取 alpha，0.27.0 仅在读到
保存图形时按材质拆分。两个样本都没有触发逐 primitive 路径，因此没有
`import.rvt.material_ignored`。

## 4. NOT RUN / 边界

- `cargo test --workspace --locked -- --test-threads=1` 与全量 clippy **NOT RUN**；
  只验证了改动 crate 与其依赖。Windows/macOS/Android/Web 运行时 **NOT RUN**（本改动没有
  平台代码；`unstable-research` 为空 feature）。
- 逐像素/GPU/真实 GPU 渲染 **NOT RUN**；Revit 透明度保真度仍 **NOT VERIFIED**（两个本地
  样本，没有第二份交叉验证）。
- 连接器**尚不支持**同一 node 的多个 primitive 使用不同材质（#2187 的拆分体）：
  仍按冲突处理、退回 `ByLayer` 并记 `import.rvt.material_ignored`；逐面材质映射（ADR-0081）
  未实现，列为后续工作。
- `python3 scripts/check-file-size.py` **失败（exit 1）**，但为既有问题、与本轮无关：
  `crates/cad-cli-tools/tests/section_props.rs`（1393）、
  `crates/cad-app/src/tests/drawing/section_props.rs`（1289）、
  `crates/cad-app/src/app_section_props.rs`（1223）均超过 1000 行，且本轮未修改。
