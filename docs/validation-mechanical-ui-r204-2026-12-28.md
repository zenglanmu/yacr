# 机械设计域 UI / 能力复刻第 204 轮验收（2026-12-28）

本轮 1 条 lane（`featureshellrealkernel`，真实 solidcore 内核：`FEATUREEDIT` 对 Shell 行的重建契约测试；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `f08055e1b`） | **真实内核壳行 FEATUREEDIT 契约测试**（lane `featureshellrealkernel`，2 文件，**未改 src**）：新 `crates/cad-cli-tools/tests/solid_feature_edit_shell.rs` 963 行 7 项（复用 `common::solid_feature_ops_helpers`）：fixture 真实 `EXTRUDE` 40×30×20（24000）+ `SHELLBOX`（`CommandPayload::None`，`ExtendedCommandId::Shell`）；壁厚 `SHELL_WALL_RATIO` 0.1×20=2.0；`DEFAULT_OPENING=+Z` 顶面开口、cavity 穿出顶面一个壁厚（z 到 22），交叠 36×26×18 → 初始体积 **7152**；历史 Extrude order0 `[1..4]` `Some(20)`、Shell order1 `target=body`、`inputs=[]`、`value=Some(2.0)`、`symmetric=false`；诊断 `shell.applied`（含 `+Z`、`with a 2 wall`）；单壳/面数>6/`kernel_record`；FEATUREEDIT wall 2→3（34×24×17）→ **10128**，重开后再 3→4（32×22×16）→ **12736**；校验 `feature.edit_value`（finite && >0 && <= MAX_EXTRUDE_DISTANCE 1e6）：0/−1/NaN/+∞/1_000_000.1 内核前拒绝零写入；`1000` 通过校验后 `cavity_box` 以 `shell.wall_too_large:` 拒绝（未在真实内核执行 1e6）；成功诊断 `feature.edited`、revision+1/undo+1、Shell 行 value=3.0、Extrude 行不变、`kernel_record` 保留、单壳；undo 恢复 B-rep/体积 7152（Extrude 行重推 20，**Shell 行保持 `Some(3.0)`**，几何为 wall 2）；redo 回 10128/revision+3/undo_depth +1；`snapshot_document`（`has_kernel_record()==true`）→`install_snapshot` 后历史 value 3.0/体积 10128/kernel_record，重开后再编辑到 4（12736）；下游 cut（base+shell2+圆 cut r5@(20,15) `EXTRUDECUT 8`，圆在空腔足迹内只切底板）闭式 **7152−50π**；编辑 shell→3 后重放 cut 得 **10128−75π**，cut 行 inputs/order/value 不变，快照重开保留 3 行与体积，undo 回 7152−50π；两 target（第二矩形 20×10 @x[100,120] `EXTRUDE 5` 体积 1000，历史 order1；A base order0、A shell order2；编辑 order2 只重建 A→10128，B 体积 1000 且 exact B-rep 逐字段不变）。 |
| （fix 提交） | 主控修复：`cargo fmt --all`（shell 编辑测试断言换行）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r204-featureshellrealkernel.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 无新增控件/命令；真实内核下确认了壳体特征（`SHELLBOX`）的壁厚编辑（`FEATUREEDIT`）：打开顶面的
  盒体抽壳默认壁厚 2mm（40×30×20 盒体积 7152），把壁厚改为 3 后体积 10128、改为 4 后 12736，历史行
  值同步更新、Extrude 行不变；过厚壁（如 1000）在调用内核前以 `shell.wall_too_large` 拒绝且不写入；
  撤销恢复原几何/体积（历史行值按既有语义保持编辑后值）；重开快照保留编辑结果并可继续编辑；下游圆孔
  切除在壁厚变化后正确重放（7152−50π → 10128−75π）；另一实体不受影响。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-cli-tools --all-targets --locked           PASS
cargo test -p cad-cli-tools --test solid_feature_edit_shell --locked PASS 7 passed
cargo test -p cad-cli-tools --test solid_feature_edit_cut --locked PASS 5 passed
cargo test -p cad-cli-tools --test solid_feature_ops --locked PASS 8 passed
cargo test -p cad-cli-tools --test solid_shell --locked      PASS 3 passed
cargo test -p cad-app --lib --locked                         PASS 5276 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                     PASS 1580 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                      PASS 403 passed
cargo test -p cad-db --lib --locked                          PASS 608 passed
cargo test -p cad-constraint --lib --locked                  PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked          PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1    PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                   PASS
python3 scripts/check-i18n.py                                PASS 11036 keys, 2 catalogs
python3 scripts/check-file-size.py                           PASS 7433 files, limit 1000
python3 scripts/check-file-naming.py                         PASS
python3 scripts/check-command-docs.py                        PASS 0 mismatches
python3 scripts/check-architecture.py                        PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的真实 solidcore 内核集成测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 211 → **212**）；`.ymodel` minor 保持 **97**。

边界：只加测试未改 src；`FEATUREEDIT` 壳行真实内核验证基于**盒体单壳轴对齐六平面** `SHELLBOX`（`axis_aligned_box` 要求）与顶面开口（`DEFAULT_OPENING=+Z`），非盒体/开口面选择/通用 offset-shell 仍不支持（solidcore `shell:false`）；undo 恢复 B-rep/体积但 **Shell 行 value 保持编辑后值**（历史元数据不随 undo 回退，r177 同类语义）；1000 拒绝在 `cavity_box` 校验（内核调用前），未在真实内核执行 1e6 壁厚（大壁厚性能未验证）；下游 cut 体积闭式基于“圆在空腔足迹内只切底板（wall<cut depth）”假设；开口壳顶面带内环/拆分四边形的布尔单壳与 MassProperties 精度在 1e-6 相对容差内通过；真实内核测试为同进程 `snapshot/install`（非跨进程 `.ymodel` 文件往返）；`solid_feature_edit_shell.rs` 963 行；`command_payload.rs` 999 行、`command_id/extended.rs` 1000 行、`command_id/ids.rs` 998 行、`app_drawing_detail.rs` 995 行、`mechanical-hole.test.ts` 996 行；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
