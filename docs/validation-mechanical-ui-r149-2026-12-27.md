# 机械设计域 UI / 能力复刻第 149 轮验收（2026-12-27）

本轮 1 条 lane（`angleperpaxisedge`，Rust assembly；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `855f582c0` | **MATE PERPENDICULAR / MATE ANGLE 轴–边混合线性参考**（lane `angleperpaxisedge`，8 文件）：`assembly/mate_line.rs`（130 行）新增 `line_perpendicular_delta(first_direction, second_anchor, second_direction, flipped)`（`direction_at_angle(..., FRAC_PI_2)`、flipped 取反、`rotation_between`、`rotated_about(second_anchor)`，仅旋转）与 `line_angle_delta(first_direction, second_anchor, second_direction, value, flipped)`（复用 `mate_flip::angle_side_delta(MateKind::Angle, value, …)`；value 0..=180、sin≈0 flip None）；`assembly_mate.rs`（987 行）Axis 块在 Coincident 后、Parallel 后、`(Axis,Axis)` 解构前新增 `kind == Perpendicular \|\| kind == Angle` 分支，经 `linear_reference` 覆盖 Axis–Axis/Axis–Edge/Edge–Axis，分别调新 helper；删除原 Axis/Axis 内联 Perpendicular/Angle（行为逐字等价）；`app_assembly.rs`（997 行）校验条件 `matches!(kind, Angle \| Perpendicular) && line_pair`（新增 Axis–Edge/Edge–Axis；Edge–Edge 仍走 normal 分支；Face–Face 仍合法）；通用 `concentric_reference` 消息 “when both references are axes” → “when both references are linear (axis/edge)”（保留 Coincident 子串）；其它组合仍拒；`mate_flip.rs`/`transform_is_noop.rs`/`crates/cad-domain/src/assembly.rs` 仅注释；无 schema/minor/命令/前端语法变化；i18n 未改；旧拒绝组 grep 无需移除；新 `assembly_angle_perpendicular_axis_edge.rs` 987 行 9 项（Axis–Edge/Edge–Axis Perpendicular（初始共线 → 确定性 +Y 回退、锚点不变、第一组件不动、undo/幂等/MATEFLIP 反向与翻回/undo flag）；圆锥轴 `radius: None`–边 Perpendicular；Axis–Edge Angle 30°（镜像、clip/叉积侧别、undo/幂等/翻回）；Edge–Axis Angle 45°；初始已满足无写入；保存重开（Perp/Angle 含 flipped 行 + 稳态无写）；拒绝（无值/-1/180.5/NaN invalid_value；平面+轴双向、球心+轴双向、球心+边双向、轴体平面 face+边双向分别 concentric_reference/reference_mix；3 元素 needs_two_components；零写入）；Angle 0/180 MATEFLIP 拒绝零写入）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r149-angleperpaxisedge.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 装配“垂直”与“角度”配合支持轴线与直线边任意组合（轴–轴、轴–边、边–轴）：只旋转第二组件
  （绕第二参考锚点），位置自由；`MATEFLIP` 对垂直反向第二方向、对角度镜像到另一侧（0°/180°
  无另一侧被拒绝）；面/球心与轴线的混合仍拒绝并说明。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --test assembly_angle_perpendicular_axis_edge --locked PASS 9 passed
cargo test -p cad-app --test assembly_angle_axis --locked         PASS 7 passed
cargo test -p cad-app --test assembly_perpendicular_axis --locked PASS 5 passed
cargo test -p cad-app --test assembly_parallel_axis_edge --locked PASS 7 passed
cargo test -p cad-app --test assembly_face_mate --locked          PASS 7 passed
cargo test -p cad-app --test assembly_mate_flip_more --locked     PASS 10 passed
cargo test -p cad-app --test assembly_coincident_line --locked    PASS 9 passed
cargo test -p cad-app --lib assembly --locked                     PASS 74 passed
cargo test -p cad-app --lib --locked                              PASS 5009 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1552 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 10997 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7355 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n/命令语法变化）；
`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU /
物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的源码/合同/单元测试、clippy、fmt 与门禁；不能推广为真实 GPU、
真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 161 → **162**）；`.ymodel` minor 保持
**97**。

边界：两线性参考（Axis/Edge 任意混合）垂直/夹角；独立 Edge–Edge 与 Face+Edge 的既有 Angle/
Perpendicular 走 normal 分支不变；仅旋转第二组件（绕第二参考锚点）、位置自由；`MATEFLIP` 垂直
反向、角度镜像（0°/180° 拒绝）；Face+Axis/球心组合仍拒；`app_assembly.rs` 997、`assembly_mate.rs`
987 行（接近上限）；`draw.kind.mateflip.hint` 未改。`plugins/ai-agent` 本地提交（`7972997`/
`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在
`yacr-ai-agent` 远端发布。
