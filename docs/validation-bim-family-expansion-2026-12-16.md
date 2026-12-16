# BIM 家族导入、构件扩展与族库 — 验证记录（2026-12-16）

范围：`rvt` 升级到 0.29.0 + `.rfa`/`.rft` `PartAtom` 家族元数据导入；10 条原生 BIM 构件命令
（`CEILING`/`STAIR`/`RAMP`/`FOOTING`/`DUCT`/`CABLETRAY`/`PIPE`/`CONDUIT`/`BIMAREA`/`BIMSPACE`）；
`cad_status.bimFamilies` 投影与 React 族库/项目浏览器/功能区接线；双语言 i18n；以及移除既有
跟踪的 Python `.pyc` 并加 `.gitignore`。决策见
[`adr/0121-bim-family-and-elements.md`](adr/0121-bim-family-and-elements.md)，`rvt` 依赖台账见
[`rvt-patches.md`](rvt-patches.md)。

**证据边界（先写）**：本轮没有任何真实 `.rfa`/`.rft`/`.rvt` 样本（`YACR_TEST_RVT` 未设置），家族解析只有
合成 CFB + `PartAtom` 夹具证据；新 BIM 命令的 `cad-app` 契约测试使用 fake extrude modeler，**未在真实
`solidcore` 内核上端到端运行**；没有真实窗口/GPU/浏览器/其它载体运行；`cargo test --workspace` 未运行。
这些均 **NOT RUN / NOT VERIFIED**，不代表产品验收。

## 1. 改动范围

| 层 | 改动 |
|---|---|
| `Cargo.toml` / `Cargo.lock` | `rvt` `=0.27.0` → `=0.29.0`（仍启用 `unstable-research`）；`serde_json` 随上游要求 1.0.154 → 1.0.157；无 `[patch.crates-io]` |
| `crates/cad-connector-rvt` | 新 `family.rs` / `semantics/family.rs`：`PartAtom` 家族名/类别/taxonomy/OmniClass/类型/参数 → `BimDefinition::Type`（`class=FamilyType`，psets `Family`/`Revit Type Parameters`/`Revit Type Parameter Metadata`）；`decode_to_glb` 对家族尝试 `run_export`（`with_family_extrusions(true)`），无几何时以**零实体文档**返回元数据（`Partial`，`import.rvt.family_metadata` + `import.rvt.family_metadata_only` + 可选 `import.rvt.family_export_failed`），`PartAtom` 不可读仍按 `import.rvt.family_no_geometry` 拒绝；家族路径 release 状态 `experimental`（上限 `Unverified`） |
| `crates/cad-app` | 新 `CommandId`/`ArchCommand`/输入类型；新 `app_arch/{circulation,footing,mep,region}.rs`；`slab.rs` 加 `Ceiling`；`framing.rs` 抽 `perpendicular`；10 条命令均经 `exact_solid` + `insert_with_bim`，单 revision/单撤销，BIM `native`/`declared` psets；新契约测试 `tests/drawing/bim_expansion.rs` + `mep_runs.rs` |
| `crates/cad-ui-core` | 10 个选择器/参数选择子/解析模块（`drawing_arguments/*`）与路由；`CadStatus.bim_families`（camelCase `bimFamilies`）及 `CadBimFamilyStatus::from_database`；新 parser/状态投影测试 |
| `crates/cad-ui-core/i18n` | 两份目录新增 `bim.panel.families` / `bim.families.*` / `bim.dock.tree.{types,instances}`；更新 `bim.pending.mep` 与类型选择器提示（4688 键，键集/占位符一致） |
| `apps/desktop-ui` | 10 个 ribbon pending 行改为真实命令；命令目录/域准入/参数语法；`bimFamilies` TS 类型/解析/`bimFamiliesOf`；项目浏览器族类型子行与选择动作；新“族库”托盘（`BimFamilies.tsx`/`family-model.ts`/`family-select.ts`）；类型选择器只读显示 `bim_type`；测试与 fixture 更新 |
| `plugins/ai-agent` | 仅工作树修改 `src/domains/command-ownership.ts`，把 10 个 BIM 选择器加入插件命令归属镜像以匹配宿主域表（子模块提交**未提交/未推送**） |
| 文档/卫生 | `docs/adr/0121-bim-family-and-elements.md`、`docs/rvt-patches.md`、`docs/compatibility.md`、`docs/application-domains.md`、本记录；`git rm` 5 个既有跟踪的 `__pycache__/*.pyc`，`.gitignore` 加 `__pycache__/`、`*.pyc` |

顺带修复（既有工作区编译/格式债务）：`apps/app-android/src-tauri/src/plugin_store.rs` 的
`AndroidPluginStore` 补齐 `PluginStore::read_config/write_config` 委托（`cad-platform` 已定义但 Android 实现遗漏）；
`cargo fmt --all` 修正 `crates/cad-desktop-shell/src/plugins/tests.rs` 的已有格式差异。

## 2. 已运行（逐条命令与结果）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-connector-rvt --locked` | exit 0 — **51 passed**, 0 failed（含家族元数据零几何导入、Unreadable PartAtom 拒绝、语义/GLB/视图夹具） |
| `cargo clippy -p cad-connector-rvt --all-targets --locked -- -D warnings` | exit 0 |
| `cargo check -p cad-connector-rvt --target wasm32-unknown-unknown --locked` | exit 0 |
| `cargo test -p cad-app --locked --lib bim_expansion -- --test-threads=1` | exit 0 — **9 passed**, 0 failed（STAIR 修复后复跑；含 10 circles/volume 2.5 与远端竖边断言） |
| `cargo test -p cad-app --locked --lib architecture -- --test-threads=1` | exit 0 — **16 passed**, 0 failed（ROOM/WALL/FLOOR/DOOR/LEVEL 回归） |
| `cargo clippy -p cad-app --all-targets --locked -- -D warnings` | exit 0 |
| `cargo test -p cad-ui-core --locked` | exit 0 — **1104 passed**, 1 ignored + 1 + 6 integration（含 10 个 parser/词汇契约与 `bimFamilies` 投影测试） |
| `cargo clippy -p cad-ui-core --all-targets --locked -- -D warnings` | exit 0 |
| `cargo check -p cad-ui-core --target wasm32-unknown-unknown --locked` | exit 0 |
| `cargo test -p cad-host --locked bim -- --test-threads=1` | exit 0 — **19 passed**, 0 failed |
| `cargo check --workspace --all-targets --locked` | exit 0（补 `AndroidPluginStore` 后复跑；覆盖 Linux/Windows/macOS/Android/iOS/web 所有 target 编译） |
| `cargo fmt --all -- --check` | exit 0（`cargo fmt --all` 后） |
| `(cd apps/desktop-ui && npm test)` | exit 0 — **2613 passed**, 0 failed（tsc + plugin-api/plugins tsconfig + 全部 node tests；改插件归属镜像后复跑） |
| `python3 scripts/check-i18n.py` | exit 0 — `4688 keys, 2 catalogs, keys/placeholders consistent` |
| `python3 scripts/check-command-docs.py` | exit 0 — `OK: 0 mismatches` |
| `python3 scripts/check-architecture.py` | exit 0 — `42 packages, acyclic and core boundaries intact` |
| `python3 scripts/check-tauri-capabilities.py` | exit 0 |
| `python3 scripts/check-fixture-manifest.py` | exit 0 — `50 fixture(s)` |
| `python3 scripts/check-file-size.py` | exit 0 — `5536 code file(s), limit 1000 lines` |
| `python3 scripts/check-file-naming.py && python3 scripts/test-check-file-naming.py` | exit 0 |

## 3. NOT RUN / NOT VERIFIED

- **真实 Revit 家族/项目文件**：`YACR_TEST_RVT` 未设；真实 `.rfa`/`.rft` 的 `PartAtom` 形态、类型参数、
  导出失败路径与家族几何 **NOT VERIFIED**。`rmeadvancedsampleproject.rvt` 等真实样本未在升 0.29 后重跑；
  启用 `with_family_extrusions(true)` 后真实项目的几何/耗时变化 **NOT RUN**。
- **真实内核端到端**：10 条新 BIM 命令的 `cad-app` 测试只断言发给 fake extrude modeler 的剖面/方向/
  距离与数据库行；真实 `solidcore` 对本轮阶梯闭合剖面与整圆管道剖面的端到端执行 **NOT RUN**（仅既有
  `cad-kernel-solidcore` 的矩形/整圆 `ExtrudeProfile` 测试作为内核能力先例）。
- **运行时界面/载体**：Linux/Windows/macOS/Android/Web 的真实窗口、真实 GPU、像素、族库面板交互、
  `cad_select_entities` 跨载体分页查询均 **NOT VERIFIED**；前端证据仅 Node 契约测试。
- **全量测试**：`cargo test --workspace --locked -- --test-threads=1` **NOT RUN**。
- **插件子模块**：`plugins/ai-agent` 的归属镜像修改仅在本地工作树，未提交/未推送到上游仓库；推送前须
  按 AGENTS 契约提交并发布子模块 commit。
- **Python `.pyc`**：5 个被跟踪文件已从版本库移除（`git rm`），`.gitignore` 已忽略；脚本重新生成的
  `__pycache__` 不再进入 Git。
