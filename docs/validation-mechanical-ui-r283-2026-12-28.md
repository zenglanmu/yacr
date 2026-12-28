# 机械设计域 UI / 能力复刻第 283 轮验收（2026-12-28）

本轮 1 条后端 lane：`conecylflip`（`MATE TANGENT` 圆锥–圆柱 flipped 仅 cylinder-first 的真实第二切平面族；cone-first 明确拒绝）；worktree 隔离提交，主控审查首版假翻转后要求重写，最终合并、编译/测试/旧测试同步/clippy/fmt/门禁验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `649e28912` | **cone–cylinder flipped（cylinder-first）**（8 文件）：`mate_tangent_cone_cylinder.rs` 761→**850 行**（flipped 固定法向几何/幂等；cone-first 恢复拒绝；2 个旧拒绝单测同步）；`mate_tangent_cone.rs` 990→**994 行**（文档）；`assembly_tangent_flip.rs` 949→**990 行**（旧 cone+cylinder 拒绝保留一例，新增 cylinder+cone 翻转成功）；`mate_tangent_cone_pair_tests.rs` **582 行**；`app_assembly.rs` 997 行不变（文案/注释）；`cad-domain/src/assembly.rs` 737 行（文档）；`AGENTS.md`；lane 文档。 |
| 主控审查 | 首版 `96c0f8689` cone-first `v'=-v` 只是 s 标号反转、同一对无向平面，MATEFLIP 会 applied 但恒等；已要求退回并 `--amend` 为 `d53f36b93`/cherry-pick `649e28912`，仅 cylinder-first flipped 真实第二族；cone-first flipped 保持明确拒绝零写入。 |
| 本轮验证 | 本文件 + lane 验证文档；本轮无截图。 |

## 2. 本轮用户可见变化

- 装配体相切配合中，先选圆柱面、后选圆锥面的圆锥–圆柱配合现在支持 `MATEFLIP` 翻转：固定一个确定性的相切法向，
  将圆锥绕顶点旋转并平移到圆柱的另一侧切平面，形成第二个稳态相切族（多次求解幂等）。
- 先选圆锥、后选圆柱的 flipped 仍明确拒绝（这两种选择顺序的无向切平面族实际相同，无法给出独立翻转解），
  拒绝时返回 `mateflip.tangent_unsupported` 且不切换/不写入/不产生撤销。普通（未翻转）两顺序与旧配对行为不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-domain --all-targets --locked       PASS
cargo test -p cad-app --lib tangent --locked                      PASS 77 passed / 1 ignored
cargo test -p cad-app --test assembly_tangent_flip --locked       PASS 8 passed
cargo test -p cad-app --test assembly_tangent_cone --locked       PASS 6 passed
cargo test -p cad-app --test assembly_tangent_cylinder --locked   PASS 7 passed
cargo test -p cad-app --lib --locked                              PASS 5611 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1657 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11123 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7569 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`（本轮无前端/i18n 改动，沿用 r281 的 6834 / build OK 基线）；其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；host 重建/截图；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 289 → **290**：MATE TANGENT cone–cylinder flipped（cylinder-first））；`.ymodel` minor 保持 **99**；无 schema/i18n 变更（11123）。

边界：cone-first flipped 明确拒绝（无独立翻转族；`MATEFLIP` 不写入/不切换/不 undo）；cylinder-first flipped 固定 `n=perpendicular_to(e)`（不随 apex 移动、幂等）、平面 `n·(x−C)=+R`、cone 轴 `d'=sinθ n+cosθ u`（u 为 d 投影或 fallback）、apex 到 `n·(A'−C)=R`；apex 在圆柱轴上退化时与 unflipped fallback 同解（单测断言矩阵相等）；`tangent_pair_supported_cone_cylinder` 仍按 unflipped；`tangent_is_plane_cylinder` 仍 false（稳态 flag 求解，不在 one-shot 列表）；`match` 测试为合成几何单元 + 旧 integration 回归，无真实 B-rep 端到端 cone–cylinder 集成测试；`mate_tangent_cone_cylinder.rs` 850、`mate_tangent_cone.rs` 994、`assembly_tangent_flip.rs` 990、`mate_tangent_cone_pair_tests.rs` 582、`app_assembly.rs` 997、`cad-domain/src/assembly.rs` 737；本轮无截图。
