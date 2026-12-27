# 机械设计域 UI / 能力复刻第 155 轮验收（2026-12-27）

本轮 1 条 lane（`blindrebuild`，Rust 宿主：特征重建保留盲切深度；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `33a16cd28` | **特征重建保留盲切深度**（lane `blindrebuild`，9 文件）：新 `app_extrude/extrude_cut_scope.rs`（80 行）`resolve_cut_scope(profile_z, min_z, max_z, requested, symmetric) -> CutScope{distance, direction_z, centered}`（盲切 `Some+!symmetric`：depth 原样、`center_z − profile_z ≥ −1e-12 → +Z else −Z`、不居中；`None` 贯通：`up = profile_z <= center_z`、reach+margin（`margin=max(extent*0.25,1)`）、对称 `2*(reach+margin)` 居中 +Z；`Some+centered` 对称按总宽）；`app_extrude.rs` 注册并重导出 helper；`extrude_cut_selected.rs` 改调 `resolve_cut_scope`（内核请求/诊断/事务不变）；**历史行 value 对齐**：`Some(distance)` 仅当 `symmetric || blind_depth.is_some()`，裸全部贯通写 `None`（此前裸贯通也写 Some(计算距离)、与盲切不可区分），盲切 `Some(depth)`，对称贯通 `Some(total)+symmetric=true`（无 schema/minor）；`feature_rebuild.rs`（361 行）`BooleanSubtract` 分支：非对称 `Some(d)` 且 symmetric=false → 盲切 d（`validate_extrude_cut_depth`：≤0/非有限/>1e6 → `extrudecut.depth_invalid`，事务前失败不写 revision/undo/行值）；非对称 `None` → 既有贯通重算 reach 并回写 None；`symmetric=true` → 既有 mid-plane；`FEATUREEDIT`/`FEATUREDELETE`/`FEATUREREORDER`/`ROLLBACK`/`ROLLFORWARD` 同一 `rebuild_feature_chain`；重建方向基于当前重建 B-rep z 范围（`brep_z_bounds`）；`BooleanSubtract` 唯一写方是 `EXTRUDECUT`；测试新 `extrude_cut_rebuild.rs` 676 行 6 项（盲切保留 depth/方向 +Z/−Z 夹具、None 贯通重算 reach、非法历史深度拒绝、EXTRUDE 20→EXTRUDECUT 5→FEATUREEDIT base 30 端到端、snapshot 重开后仍盲切 5）；同步 `extrude_cut_depth.rs`/`exact_target.rs` 裸贯通历史行 value `Some(12.5)/Some(2.0)`→`None`、`rebuild_chain.rs` 原“重算下游切”改断言盲切 depth 保留 + 新增 None 贯通重算/非法深度拒绝；无新命令 ID/i18n/前端/插件改动。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r155-blindrebuild.md`；本轮无布局/命令名变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 编辑基础拉伸（重定义厚度）后重建，后续**盲切拉伸切除**保留其指定深度（方向按重建后目标体
  中心重新确定）；全部贯通切除仍按当前体重新贯穿；对称（中面）切除保持原有语义。
- 历史行值约定调整（内部持久化）：裸全部贯通行不再记录计算出的贯穿距离（`None`），以与盲切
  深度区分；不影响用户可见操作。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --test extrude_cut_rebuild --locked         PASS 6 passed
cargo test -p cad-app --test extrude_cut_depth --locked           PASS 8 passed
cargo test -p cad-app --lib feature --locked                      PASS 36 passed
cargo test -p cad-app --lib drawing::extrude_profile --locked     PASS 49 passed
cargo test -p cad-app --test feature_history_roundtrip --locked   PASS 4 passed
cargo test -p cad-app --test feature_rollback_marker --locked     PASS 1 passed
cargo test -p cad-app --lib --locked                              PASS 5012 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1555 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11006 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7366 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；
`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实内核
盲切体积测试（`cad-cli-tools/tests/solid_extrude_cut.rs` 未改未跑）；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的源码/合同/单元测试、clippy、fmt 与门禁；不能推广为真实 GPU、
真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 166 → **167**）；`.ymodel` minor 保持
**97**。

边界：重建方向基于当前重建 B-rep z 范围（非显示网格）；基础变薄/切空按几何实际不额外报错；
非对称 `Some(d)` 盲切 d（非法 d 拒绝事务前）、非对称 `None` 全部贯通重算、`symmetric=true` 中面；
**旧档案兼容**：旧版本非对称裸贯通行（Some 旧计算距离）重开重建会按旧深度盲切、基础变厚后不再
自动贯通（无 schema 字段可区分，已记录）；新裸贯通历史行 value=None，`cad-host` 树对真实裸贯通行
的 parameters/value 投影变为无参数（既有测试都是手工行）；`FEATUREEDIT` 对 cut 行先校验
positive+finite（不含 ≤1e6），>1e6 由重建阶段 `extrudecut.depth_invalid` 拒绝；真实内核盲切体积
未断言（fake modeler 只钉命令层）；`feature_edit.rs` 注释“cut 被拒绝”与 `feature_history.rs` 通用
value 描述未在本轮文件范围，未改。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/
`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
