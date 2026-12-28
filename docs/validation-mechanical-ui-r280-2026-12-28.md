# 机械设计域 UI / 能力复刻第 280 轮验收（2026-12-28）

本轮 1 条后端 lane：`tangentconecone`（`MATE TANGENT` 新增圆锥侧面–圆锥侧面相切，两种选择顺序 + flipped 两切平面族）；worktree 隔离提交，主控合并、编译/测试/旧测试同步/clippy/fmt/门禁验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `7d3727419` | **cone–cone 相切**（13 文件）：新 `mate_tangent_cone_pair.rs` **217 行** + 新测试 `mate_tangent_cone_pair_tests.rs` **580 行**（7 项）；`mate_tangent_cone.rs` 960→**990 行**（委托/文档/旧测试）；`mate_tangent_cone_cylinder.rs` **761 行**（回归测试）；`mate_tangent.rs` 1000 行不变（仅文档）；`assembly.rs` **49 行**；`app_assembly.rs` 997 行不变（文案）；`cad-domain/src/assembly.rs` **737 行**（文档）；`assembly_tangent_cone.rs` **965 行**（新两顺序集成测试）、`assembly_tangent_cone_sphere.rs` **975 行**、`assembly_tangent_flip.rs` **949 行**（cone+cone 翻转成功新测试）；`AGENTS.md`；lane 验证文档。 |
| 主控验证 | 定向单元/集成测试全通过（见下）；lane 文档追加主控验证节；`cargo fmt --all`。 |
| 本轮验证 | 本文件；本轮无截图（几何为 Rust 单元/集成测试级验证）。 |

## 2. 本轮用户可见变化

- 装配体 **相切配合** 新增“圆锥面–圆锥面”组合：固定第一圆锥，按当前是普通/翻转切平面族，第二圆锥绕其顶点旋转
  并平移到共同接触母线上，使两锥面在共同切平面两侧相切（共享接触母线）；两种选择顺序都支持；
  现有 `MATEFLIP` 可在两族间切换；畸形半角/半径/顶点/轴线（含 θ=90° 仅在此组合拒绝）明确拒绝。
  原有 cone–cylinder 相切仍仅支持外部 unflipped 族；其他相切配对行为不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-domain --all-targets --locked       PASS
cargo test -p cad-app --lib tangent --locked                      PASS 77 passed / 1 ignored
cargo test -p cad-app --test assembly_tangent_flip --locked       PASS 7 passed
cargo test -p cad-app --test assembly_tangent_cone --locked       PASS 6 passed
cargo test -p cad-app --test assembly_tangent_cone_sphere --locked PASS 7 passed
cargo test -p cad-app --test assembly_tangent_cylinder --locked   PASS 7 passed
cargo test -p cad-app --lib --locked                              PASS 5611 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1657 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11123 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7564 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`（本轮无前端/i18n 改动，沿用 r278 的 6833 / build OK 基线）；其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；host 重建/截图；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 287 → **288**：MATE TANGENT cone–cone）；`.ymodel` minor 保持 **99**；无 schema/i18n 变更（11123）。

边界：cone–cone 采用共同切平面 + 共享接触母线：固定 C1，`s=flipped?-1:+1`，`n=s·sinθ1·d1+cosθ1·w1`（`w1=perpendicular_to(d1)` 确定性）、`r1=normalize(d1-(d1·n)n)`（正 nappe）、第二锥轴 `d2'=-s·sinθ2·n+cosθ2·r1`、apex `A2'=A1+t·r1`（当前投影 `t>1e-9` 保留否则 1.0）；delta 先绕 A2 旋转 d2→d2' 再平移 A2→A2'；两锥分居 P 两侧、共享母线、t>0 且 r1·d2'=cosθ2；再解 identity、重复矩阵逐位同；两选择顺序均支持；flipped 为稳态家族 flag（MATEFLIP 切换后按新 flag 求解另一族）；仅 cone–cone 拒绝 θ=π/2 与 >π/2/≤0/NaN，旧 plane/cone、sphere/cone 仍接受 θ=π/2；radius 必须 None、apex 有限、方向可归一化；`tangent_pair_supported_cone` 按 unflipped 评估；cone–cylinder flipped 仍拒绝；`t` 回退 1.0 为自由度上的确定性选择（会丢失原轴向位置）；混合 `radius Some + half_angle Some + apex Some` 与合法 cone 配会被判 Some(None)（此前落入双圆柱分支，真实 resolve_mate_ref 不产生该组合）；仅合成几何测试 + 旧集成回归，无真实 B-rep 端到端 cone–cone 集成测试；`mate_tangent_cone_pair.rs` 217、tests 580、`mate_tangent_cone.rs` 990、`mate_tangent_cone_cylinder.rs` 761、`mate_tangent.rs` 1000、`assembly.rs` 49、`app_assembly.rs` 997、`cad-domain/src/assembly.rs` 737、`assembly_tangent_cone.rs` 965、`assembly_tangent_cone_sphere.rs` 975、`assembly_tangent_flip.rs` 949；本轮无截图。
