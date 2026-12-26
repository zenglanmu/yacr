# 机械设计域 UI / 能力复刻第 131 轮验收（2026-12-27）

本轮 1 条 lane（`tangentcones`，Rust assembly；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `6d2cabb9c` | **MATE TANGENT 圆锥–球**（lane `tangentcones`，12 文件）：`mate_tangent_cone.rs`（911 行）新增圆锥–球：球心相对圆锥 `u_c=dot(C−A,d)`、`v=(C−A)−u_c·d`、`ρ_c=|v|`、`e=v/ρ_c`（ρ_c≤1e-12 → `perpendicular_to(d)`）；有符号距离 `f=ρ_c·cosθ−u_c·sinθ`（外正）；相切 `f=side·r_s`（side 由当前 f 符号，flipped 取反）；梯度单位向量 `g=cosθ·e−sinθ·d`；球后 `t=side·r_s−f` → `translation(g·t)`；圆锥后 `τ=g·(f−side·r_s)` → `translation(τ)`；正 nappe 约束 `u_T=u_c'+side·r_s·sinθ ≥ 0`（不满足 → 拒绝，`MATE TANGENT` 处 `assembly.mate.tangent_reference` 零写入）；轴上内切奇异构型落到轴上目标站位 `u*=r_s/sinθ`（位移 `−ρ·e+(u*−u)·d`）一次求解/幂等；`tangent_is_plane_cylinder` 增加 Center+Axis{radius None, half_angle Some} 两顺序 one-shot；`MATEFLIP` 预校验通过 → 外切↔内切；pair 支持依赖正 nappe 解；圆锥+圆锥/圆锥+边 仍拒；`mate_tangent.rs`（992 行）分发/文档；`app_assembly.rs`（996 行）消息补圆锥–球；`cad-domain/src/assembly.rs` 仅注释；旧“球–圆锥拒绝”断言移除（`assembly_tangent_cone.rs`/`assembly_tangent_sphere.rs`/`assembly_tangent_sphere_pair.rs`/`assembly_tangent_sphere_axis.rs`/`assembly_sphere_concentric.rs`/`assembly_tangent_flip.rs` 同步）；新 `assembly_tangent_cone_sphere.rs` 7 项（两顺序外切、轴上内切两顺序、MATEFLIP 往返+undo、保存重开保持族、锥顶以下拒绝、cone+cone/cone+edge 拒绝）+ 模块单测 4；无 schema/minor/命令/前端。 |
| `102beca38` | 主控修复：重开测试 `rows[0]["flipped"]` 对 false 行为 `Null`（表只在 true 时写 flipped）→ 用 `get("flipped").and_then(as_bool).unwrap_or(false)` 断言；clippy：测试未用变量 `_radius_before`（两处同名变量区分）、`type_complexity` allow；`cargo fmt --all` 后 `mate_tangent.rs` 1006 行、`assembly_sphere_concentric.rs` 1003 行超 1000 门禁 → 压缩两文件模块文档块（999/1000 以内）；其余 fmt 同步。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r131-tangentcones.md`；本轮无前端/命令/UI 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 装配“相切”配合支持“圆锥面 + 球面”：球与圆锥侧面外切（球在锥外）或内切（球在锥内）；
  `MATEFLIP` 在外切/内切两族之间切换；切点须落在圆锥的正 nappe 上（球在锥顶后方被拒绝并说明原因）；
  圆锥+圆锥、圆锥+边仍拒绝。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-domain --all-targets --locked       PASS
cargo test -p cad-app --test assembly_tangent_cone_sphere --locked PASS 7 passed
cargo test -p cad-app --lib assembly --locked                     PASS 71 passed
cargo test -p cad-app --test assembly_tangent_cone --locked       PASS 5 passed
cargo test -p cad-app --test assembly_tangent_sphere --locked     PASS 6 passed
cargo test -p cad-app --test assembly_tangent_sphere_pair --locked PASS 6 passed
cargo test -p cad-app --test assembly_tangent_sphere_axis --locked PASS 7 passed
cargo test -p cad-app --test assembly_tangent_flip --locked       PASS 6 passed
cargo test -p cad-app --test assembly_sphere_concentric --locked  PASS 8 passed
cargo test -p cad-app --test assembly_cone_concentric --locked    PASS 6 passed
cargo test -p cad-app --test assembly_mate_flip_more --locked     PASS 10 passed
cargo test -p cad-app --test assembly_mateflip_index --locked     PASS 6 passed
cargo test -p cad-app --lib --locked                              PASS 5004 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1551 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11006 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7335 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n/命令语法变化）；
`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU /
物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、clippy 与 fmt；不能推广为真实 GPU、真机、
物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增
命令名（新命令 ID 计数保持 **33/100**；能力计数 145 → **146**）；`.ymodel` minor 保持 **97**。

边界：圆锥–球侧面相切（正 nappe、`u_T≥0`）；两族 side（外切 +r_s / 内切 −r_s，MATEFLIP 切换）；
轴上内切奇异构型按“轴上目标站位”一步解；不约束绕轴/额外自由度；pair 支持依赖当前几何存在正
nappe 解；i18n `draw.kind.mateflip.hint` 未列圆锥–球。`plugins/ai-agent` 本地提交（`7972997`/
`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在
`yacr-ai-agent` 远端发布。
