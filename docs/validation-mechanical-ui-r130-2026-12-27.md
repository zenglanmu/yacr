# 机械设计域 UI / 能力复刻第 130 轮验收（2026-12-27）

本轮 1 条 lane（`tangentcone`，Rust assembly；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `18162453c` | **MATE TANGENT 圆锥–平面**（lane `tangentcone`，12 文件）：`MateRef::Axis` 新增 `half_angle: Option<f64>` + `apex: Option<Point3>`（`resolve_mate_ref`：Cylinder None/None；Cone `half_angle=atan2(sin_half,cos_half)`、`apex=placement.apply(origin−axis·(radius·cos_half/sin_half))`）；新 `assembly/mate_tangent_cone.rs`（492 行）：`plane_cone_delta`（移动圆锥：`u=unit(d−dot(n,d)n)`（退化 `perpendicular_to(n)`）、`d'=unit(side·sinθ·n+cosθ·u)`、`R=rotation_between(d,d')` 绕顶点 A 旋转 + 沿 n 平移 `−dot(n,A−p)`）、`cone_plane_delta`（移动平面：`n'=unit(side·sinθ·d+cosθ·unit(n−dot(n,d)d))`、`R=rotation_between(n,n')` 绕平面锚点 p 旋转 + 沿 n' 平移 `dot(n',A−p)` 使平面过顶点）；θ∈(0°,90°]、sin>0、cos≥0、apex 有限（非法 → Some(None) 拒绝）；`tangent_delta` 先分发；`tangent_is_plane_cylinder` 将 Face+Axis 圆锥列为 one-shot（steady 强制 flipped=false → 幂等）；`MATEFLIP` 预校验通过 → 切另一族；`tangent_pair_supported` 接受 Face + Axis{radius None, half_angle Some, apex Some}（两顺序）；其它拒绝不变（cone+cone/cone+sphere/cone+edge）；`app_assembly.rs`（996 行）消息补圆锥；`MateRef::Axis` 构造点/解构同步（`assembly_mate_tests.rs`/`mate_symmetric.rs` 等）；旧“圆锥+平面 tangent 拒绝”断言移除（`assembly_cone_concentric.rs`/`assembly_tangent_flip.rs` 改 cone+cone/cone+cylinder，夹具加第二圆锥 103）；无 schema/minor/命令/前端；测试新 `assembly_tangent_cone.rs` 5 项（平面先圆锥后/圆锥先平面后、两顺序 MATEFLIP（顶点仍在平面且 dot 符号翻转）、翻转后保存重开、8 组拒绝零写入）+ 模块单测 4。 |
| `74105021f` | 主控修复：模块单测 `degenerate_or_invalid_cone_axes_are_refused` 对 `half_angle: None` 的未知轴误期望 `tangent_delta_cone(...)` 为 `Some(...)`（实际按“未处理”返回 `None`，落入其它分支后以 radius None 拒绝）→ 改断言 `is_none()`（not handled）；`tangent_pair_supported_cone` 补半角/apex 有限性校验（之前 `Some(NaN)` 等被当成合法对；现 `valid_cone_ref`：有限、>0、≤π/2、apex 有限）；clippy：`assembly_mate.rs` 两处 `radius: _` 冗余通配移除、`assembly_tangent_cone.rs` 未用变量 `_sin_half` 与 `type_complexity` allow；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r130-tangentcone.md`；本轮无前端/命令/UI 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 装配“相切”配合支持“圆锥面 + 平面”（平面沿圆锥的一条母线相切）；`MATEFLIP` 可在镜像的另一
  族相切平面之间切换；圆锥+圆锥、圆锥+球、圆锥+边仍拒绝并说明原因。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-domain --all-targets --locked       PASS
cargo test -p cad-app --test assembly_tangent_cone --locked       PASS 5 passed
cargo test -p cad-app --lib assembly --locked                     PASS 67 passed
cargo test -p cad-app --test assembly_tangent_flip --locked       PASS 6 passed
cargo test -p cad-app --test assembly_tangent_mate --locked       PASS 7 passed
cargo test -p cad-app --test assembly_tangent_cylinder --locked   PASS 7 passed
cargo test -p cad-app --test assembly_tangent_sphere --locked     PASS 6 passed
cargo test -p cad-app --test assembly_tangent_sphere_pair --locked PASS 6 passed
cargo test -p cad-app --test assembly_tangent_sphere_axis --locked PASS 7 passed
cargo test -p cad-app --test assembly_cone_concentric --locked    PASS 6 passed
cargo test -p cad-app --test assembly_mateflip_index --locked     PASS 6 passed
cargo test -p cad-app --test assembly_roundtrip --locked          PASS 25 passed
cargo test -p cad-app --lib --locked                              PASS 5000 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1551 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11006 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7334 files, limit 1000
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
命令名（新命令 ID 计数保持 **33/100**；能力计数 144 → **145**）；`.ymodel` minor 保持 **97**。

边界：平面–圆锥相切条件（顶点在平面且法向与轴成 `side·sinθ`）；θ∈(0°,90°]；两族 `side`（MATEFLIP
切换）；不约束切点位置/绕轴自转；半角经 `atan2` 存储再 `sin_cos` 还原（误差 ~1e-16）；轴/法向
平行时用 `perpendicular_to` 确定性回退；负 scale 反射 placement 沿用既有约定未额外测试；i18n
`draw.kind.mateflip.hint` 未列圆锥–平面。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/
`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
