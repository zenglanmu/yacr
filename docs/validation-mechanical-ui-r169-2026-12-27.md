# 机械设计域 UI / 能力复刻第 169 轮验收（2026-12-27）

本轮 1 条 lane（`kernelrecordops`，Rust 内核适配加固：各 solidcore 算子保留内核记录 + 单壳/精确 pcurve 守卫 + 真实内核 MASSPROP/记录测试；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `fb70260e5` | **solidcore 各算子保留内核记录（单壳守卫）+ 实测**（lane `kernelrecordops`，10 文件）：`cad-kernel-solidcore/src/ops/mod.rs` 新增 `keep_record(brep, record)`（单壳且无 placement 才写 `kernel_record` + `remember_record`）；`boolean.rs`/`revolve_profile.rs` 改用之；`chamfer.rs`/`fillet.rs`/`offset_face.rs`/`extrude_profile.rs` `unlift` 成功后调用；`primitive.rs` 仅 curved 路径（CYLINDER/SPHERE/CONE/TORUS）；`ops/mod.rs` 新增 crate 内单测 `keep_record_writes_only_for_a_single_unplaced_shell`（单壳写入且 lift Ok；两 shell 不写且 lift Err；placed 不写）；新 `crates/cad-cli-tools/tests/solid_kernel_record_lift.rs` 515 行 3 测试（A：真实内核 BOX 80×60×40 + r=15 圆 → `EXTRUDECUT 10` → `CommandId::MassProp` 成功（无 `massprop.body_*`、message 不含 `body_not_liftable`）、`massprop.object` 行 object=body、`volume≈192000−2250π`（1e-6）、brep `kernel_record.is_some()`；B：ExtrudeProfile 20×10×5→记录 Some+体积 1000；Fillet 20³ 底边 r=2→8000−(4−π)·20；Chamfer 20³ 顶边 2×2→7960；OffsetFace 顶面外移 5→10000（均 1e-6）；C：`Extrude` 命令→记录 Some+MASSPROP 体积 2000、`snapshot.has_kernel_record()==true`、`install_snapshot` 重开后记录/体积保持）。 |
| `d09ab4561` | 主控修复（真实内核不变量）：首次运行内核集成测试 `cad-kernel-solidcore --test curved` 发现 r168 的无条件 `kernel_record` 附加使既有 `a_trimmed_face_cut_off_the_quarter_grid_is_refused_by_name` 失败（off-grid 锥修剪应拒绝 `solid.pcurve_not_exact`，不得用拟合 pcurve 测量，却经内核记录绕过并测出体积 π）；`keep_record` 增加精确 pcurve 门：先调 `record::to_record(brep, tolerance)`，仅当 `Ok` 或拒绝码为 `LIFT_UNSUPPORTED`（中性写出器结构/规范使用顺序拒绝，内核记录自带合法 use 顺序）才写记录；`PCURVE_NOT_EXACT` 等其它拒绝不写记录（下一次 lift 按既有规则拒绝）。修复后：内核全量测试通过、`solid_kernel_record_lift` 3 passed、`solid_extrude_cut_blind` 7 passed、`curved` 8 passed；`cargo fmt --all` 通过。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r169-kernelrecordops.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 拉伸/倒圆/倒角/抽壳偏移/曲面基本体/旋转/布尔等真实内核结果保留内核记录（单壳、无 placement、
  且中性几何能以精确 pcurve 提升；off-grid 修剪仍如实拒绝 `solid.pcurve_not_exact`，不会用拟合
  pcurve 静默测量）。
- 拉伸切除（布尔减）后的实体可用 `MASSPROP` 测量体积（r168 的修复经用户命令路径验证：盲切 10 深
  体积 = 盒 192000 − 2250π）；拉伸/倒圆/倒角/偏移后的质量属性与快照保存重开保持。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo test -p cad-kernel-solidcore --locked                       PASS（lib 71 + 集成 3/22/8/9/6/2/5/1 等全部）
cargo test -p cad-cli-tools --test solid_kernel_record_lift --locked PASS 3 passed
cargo test -p cad-cli-tools --test solid_extrude_cut_blind --locked PASS 7 passed
cargo test -p cad-cli-tools --test solid_extrude_cut --test solid_shell --test solid_boolean_multi_shell --test solid_revolve --test solid_options --locked PASS（1/1/3/1/5）
cargo check -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked PASS
cargo test -p cad-app --lib --locked                              PASS 5086 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1563 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11009 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7385 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；
`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU /
物理显示器 / OS 键鼠验收；`solid_command` 集成测试（未在本轮选择列表中运行；其 BOX/WEDGE 相等断言不受影响，lane 已核对）。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的真实 solidcore 内核测试（lib + 集成）、`cad-cli-tools` 真实内核测试、库测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 180 → **181**）；`.ymodel` minor 保持 **97**。

边界：`keep_record` 门以 `to_record` 成功或拒绝码 `LIFT_UNSUPPORTED` 为允许条件（`PCURVE_NOT_EXACT` 等拒绝不写记录）；单壳且无 placement 守卫（多壳结果不带记录，下一次 lift 仍拒绝）；`primitive.rs` authored 路径（BOX/WEDGE/PYRAMID）不附加；真实内核测试为同进程快照/`install_snapshot`（未验证跨进程 `.ymodel` 文件）；带记录体保存会写入既有 minor-57 kernel-record sidecar（体积略增，无 schema/minor 变化）；`solid_command` 集成测试未在本轮运行；off-grid 修剪拒绝路径由既有 `curved` 测试覆盖；性能影响（每次算子结果多做一次中性 `to_record` 检查）未评估。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
