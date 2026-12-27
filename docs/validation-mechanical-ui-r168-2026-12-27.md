# 机械设计域 UI / 能力复刻第 168 轮验收（2026-12-27）

本轮 1 条 lane（`extrudecutrealkernel`，真实内核 solidcore 盲切 `EXTRUDECUT <depth>` 几何契约测试；worktree 隔离，完成后清理），主控合并、修复并验收。本轮还修复了一个真实内核适配缺陷（布尔结果保留内核记录，使切出的体可测量质量属性）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `816a98ca4` | **真实内核盲切几何契约测试**（lane `extrudecutrealkernel`，2 文件）：新 `crates/cad-cli-tools/tests/solid_extrude_cut_blind.rs`（523 行 7 测试，真实 `SolidCoreModeler`/`SolidCoreTessellator` + 真布尔；`MassProperties` 体积相对容差 1e-6、质心 z 绝对容差 1e-3、bbox 网格 ±1e-6）：盒 80×60×40 + 圆轮廓 r=15：裸 `EXTRUDECUT` 体积 ≈ 192000−9000π（163725.666…）、bbox 不变、面数增加、`extrudecut.applied`、历史行 `BooleanSubtract`/`value=None`/`symmetric=false`、target/inputs；`EXTRUDECUT 10`（z=0 底面轮廓→+Z）体积 ≈ 192000−2250π（184931.416…）、质心 z≈20.57334、revision+1/undo+1、历史 `value=Some(10.0)`、`symmetric=false`、一步 UNDO 精确恢复原 B-rep 与体积；深度 40/50 与裸贯通一致；顶面轮廓 z=40→−Z 切 10 深（质心 z≈19.42666）；盒外 z=−5/z=45 轮廓 depth 10 仅切重叠 5 深（体积 ≈ 192000−1125π，质心 z≈20.32818/19.67182 证明方向）；snapshot 重开后体积/历史（`value=Some(10.0)`、`symmetric=false`）保留；非法深度（0/−1/−0.001/NaN/+∞/1000000.1）`extrudecut.depth_invalid` 零写入（revision/undo/feature_history/B-rep 不变）。 |
| `2a3c5d45c` | 主控修复：① lane 测试首次编译失败（`SolidOperation::MassProperties { brep, .. }` 需 `&BrepData` → `brep: &brep`）；② 失败根因是**真实内核适配缺陷**：boolean 结果 `brep.kernel_record` 未附加（仅 `revolve_profile` 附加）→ 对布尔结果再次 `lift`（`MassProperties` 质量属性/MASSPROP、再次布尔）时 `record::to_record` 重建的记录不满足 solidcore canonical use 顺序，报 `solid.lift_unsupported ... portable B-rep: edge's primary use is not its first`（切出的体无法测质量）；`crates/cad-kernel-solidcore/src/ops/boolean.rs` 在 `unlift(&record)` 后追加 `brep.kernel_record = serde_json::to_value(&record).ok(); super::remember_record(&brep, &record);`（与 `revolve_profile` 一致）→ 后续 lift 复用内核记录 verbatim，切后质量属性/再次布尔工作（记录随 `.ymodel` 既有 kernel-record known/57 sidecar 持久化，无 schema/minor 变化）；③ `measure` helper 改为对非 Success 的 outcome 打 debug 信息；④ `cargo fmt --all`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r168-extrudecutrealkernel.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- `EXTRUDECUT <depth>` 盲切在真实内核（solidcore）下的几何与体积得到验证：从轮廓平面朝目标体
  侧切指定深度（底面/顶面/盒外轮廓方向规则）、深度≥厚度等同全部贯通、体积/质心/bbox/历史行/撤销/
  保存重开/非法深度拒绝均符合预期。
- 布尔运算（拉伸切除等）结果现在保留内核记录：切出的实体可以执行 `MASSPROP`（质量属性）等后续
  内核操作（此前会因记录重导出顺序问题失败）；保存/重开保持（既有 kernel-record sidecar）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo test -p cad-cli-tools --test solid_extrude_cut_blind --locked PASS 7 passed（修复后）
cargo test -p cad-cli-tools --test solid_extrude_cut --locked      PASS 1 passed
cargo test -p cad-cli-tools --test solid_shell --locked            PASS 1 passed
cargo test -p cad-cli-tools --test solid_boolean_multi_shell --locked PASS 3 passed
cargo test -p cad-kernel-solidcore --lib --locked                  PASS 70 passed
cargo test -p cad-app --lib --locked                               PASS 5086 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1563 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                            PASS 403 passed
cargo test -p cad-db --lib --locked                                PASS 608 passed
cargo test -p cad-constraint --lib --locked                        PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked                PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1          PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
python3 scripts/check-i18n.py                                      PASS 11009 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7384 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；
`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU /
物理显示器 / OS 键鼠验收；真实内核其它布尔算子（Union/Intersect）质量属性内的 `kernel_record` 行为仅由上述测试间接覆盖。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的真实 solidcore 内核测试、库测试、clippy（含 `cad-kernel-solidcore`/`cad-cli-tools`）、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 179 → **180**）；`.ymodel` minor 保持 **97**。

边界：真实内核测试为同进程 `solidcore`（`install_snapshot` 快照重开，未验证跨进程 `.ymodel` 文件往返）；体积容差 1e-6 相对（内核 `RELATIVE_ACCURACY`）、质心 1e-3；面数仅断言 > before；布尔结果附加 `kernel_record` 后保存会写入既有 kernel-record sidecar（体积略增，无 schema/minor 变化）；未给 chamfer/fillet/offset/extrude 等其它算子补 `kernel_record`（其质量属性 lift 若同样受 canonical 顺序影响，需后续验证；revolve 已有）；`MassProperties` 失败时对外仍为 `massprop.body_not_liftable`（本轮修复后布尔结果不再触发该路径）。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
