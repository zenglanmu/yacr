# 机械设计域 UI / 能力复刻第 136 轮验收（2026-12-27）

本轮 1 条 lane（`angleaxis`，Rust assembly；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `1f0cc6fa9` | **MATE ANGLE 两轴线夹角**（lane `angleaxis`，9 文件）：`assembly_mate.rs::sub_element_delta` `Axis/Axis` 分支在 Perpendicular 后新增 Angle → 复用 `mate_flip.rs::angle_side_delta(kind, value, first_direction, second_direction, second_anchor, flipped)`（与面/边 Angle 同一 helper）：`direction_at_angle(first, second, ±radians)`（⟂ 方向取自当前第二轴投影 → +a/−a 两侧均为 unflipped 稳态不动点）、`rotation_between` 绕 `second_anchor` 仅旋转无平移；`flipped`（MATEFLIP）一次性镜像到另一侧（sin≈0 即 0°/180° → None → `mateflip.unsupported_reference` 零写入）；Angle 是 one-shot（`transform_is_noop.rs` 既有，稳态 flipped=false）→ 幂等；`app_assembly.rs`（998 行）子元素校验改为 `matches!(kind, MateKind::Angle | MateKind::Perpendicular) && first_axis && second_axis` 合法分支，`concentric_reference` 通用消息补 “an angle, parallel or perpendicular…”；轴+面/轴+球心/球心+球心仍拒；`MATE ANGLE` 非法值既有码不变；面/边与整组件 Angle 不变；`crates/cad-domain/src/assembly.rs` 仅注释；无 schema/minor/命令/前端语法变化；i18n `draw.kind.mateflip.hint` 两目录补角度双轴一句（键集不变）；新 `assembly_angle_axis.rs` 7 项（圆柱–圆柱 30° 仅旋转+幂等+undo；60°→30°；圆柱/圆锥双向+锥–锥 45°；MATEFLIP 镜像与 undo；重开保持值+翻转侧+稳态无写；非法值与混搭拒绝零写入；0°/180° 翻转预校验拒绝）+ 模块单测 1。 |
| `234b22747` | 主控：`cargo fmt --all`（`assembly_angle_axis.rs` 格式）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r136-angleaxis.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 装配“角度”配合支持两个圆柱/圆锥面的轴线夹角（绕第二组件轴锚点旋转，位置自由）；`MATEFLIP`
  把夹角镜像到另一侧（0°/180° 没有另一侧，翻转被拒绝）；轴与平面/球心组合仍拒绝并有说明。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-domain --all-targets --locked       PASS
cargo test -p cad-app --test assembly_angle_axis --locked         PASS 7 passed
cargo test -p cad-app --lib assembly --locked                     PASS 73 passed
cargo test -p cad-app --test assembly_mate_flip_more --locked     PASS 10 passed
cargo test -p cad-app --test assembly_mateflip_index --locked     PASS 6 passed
cargo test -p cad-app --test assembly_roundtrip --locked          PASS 25 passed
cargo test -p cad-app --test assembly_perpendicular_axis --locked PASS 5 passed
cargo test -p cad-app --test assembly_parallel_axis --locked      PASS 7 passed
cargo test -p cad-app --test assembly_concentric_mate --locked    PASS 5 passed
cargo test -p cad-app --test assembly_cone_concentric --locked    PASS 6 passed
cargo test -p cad-app --test assembly_sphere_concentric --locked  PASS 8 passed
cargo test -p cad-app --lib --locked                              PASS 5008 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1552 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6557 passed / 0 failed（含 tsc）
python3 scripts/check-i18n.py                                     PASS 10998 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7341 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：`npm run build` / `cargo build -p app-linux`（仅 i18n hint 文本 + Rust；未重建，未做宿主探针）；
`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU /
物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的源码/合同/单元测试、clippy、fmt、`npm test`（含 tsc）与门禁；
不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的
NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 149 → **150**）；
`.ymodel` minor 保持 **97**。

边界：两轴夹角仅约束方向（绕锚点旋转、位置/相交不强制）；`angle_side_delta` 的 `direction_at_angle`
取当前第二轴投影方向 → 未翻转稳态兼容 ±a 两侧，`MATEFLIP` 一次性镜像（0°/180° 无另一侧）；
轴+面/轴+球心/球心+球心仍拒；`concentric_reference` 消息补一句（仓库内仅子串断言）；i18n
`draw.kind.mateflip.hint` 补角度双轴一句（键集不变）。`plugins/ai-agent` 本地提交（`7972997`/
`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在
`yacr-ai-agent` 远端发布。
