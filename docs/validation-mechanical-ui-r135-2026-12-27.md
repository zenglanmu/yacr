# 机械设计域 UI / 能力复刻第 135 轮验收（2026-12-27）

本轮 1 条 lane（`perpendicularaxis`，Rust assembly；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `e57d21681` | **MATE PERPENDICULAR 两轴线垂直**（lane `perpendicularaxis`，10 文件）：`assembly_mate.rs::sub_element_delta` `Axis/Axis` 分支新增 Perpendicular：`target = direction_at_angle(first_direction, second_direction, FRAC_PI_2)`（与第一轴成 90°、尽量靠当前第二轴；共线确定性垂直方向）、`flipped` 取反（MATEFLIP 反向轴线方向）、`rotation_between(second_direction, target)` 绕 `second_anchor` 仅旋转无平移；Concentric/Parallel 不变；`transform_is_noop.rs` 既有 one-shot（`Angle | Perpendicular` 稳态 flipped=false）→ 幂等；`app_assembly.rs`（999 行）新增 `else if kind == MateKind::Perpendicular && first_axis && second_axis {}` 合法分支，`concentric_reference` 消息补 “by a parallel or perpendicular mate when both references are axes”；轴+面/轴+球心/球心+球心仍拒；Face/Edge 与整组件 Perpendicular 不变；`cad-domain/src/assembly.rs` 仅注释；i18n `draw.kind.mateflip.hint` 两目录补轴线垂直翻转说明（键集不变）；`assembly_cone_concentric.rs` 拒绝循环移除 Perpendicular（现合法）；新 `assembly_perpendicular_axis.rs` 5 项（圆柱–圆柱垂直+仅旋转+锚点不动+undo/幂等；圆柱/圆锥双向+锥–锥；MATEFLIP 反向/翻回/undo；保存重开保持垂直与翻转态+稳态无写；轴+面/轴+球心/球心+球心 `concentric_reference` 零写入）+ 模块单测 1；无 schema/minor/命令/前端语法变化。 |
| `d567a3d7e` | 主控：`cargo fmt --all`（`assembly_cone_concentric.rs` 格式）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r135-perpendicularaxis.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 装配“垂直”配合支持两个圆柱/圆锥面的轴线互相垂直（只旋转第二组件，轴线位置自由）；`MATEFLIP`
  把第二轴方向反向（仍垂直）；轴与平面/球心的组合仍拒绝并有说明。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-domain -p cad-ui-core --all-targets --locked PASS
cargo test -p cad-app --test assembly_perpendicular_axis --locked  PASS 5 passed
cargo test -p cad-app --lib assembly --locked                     PASS 72 passed
cargo test -p cad-app --test assembly_cone_concentric --locked    PASS 6 passed
cargo test -p cad-app --test assembly_sphere_concentric --locked  PASS 8 passed
cargo test -p cad-app --test assembly_concentric_mate --locked    PASS 5 passed
cargo test -p cad-app --test assembly_parallel_axis --locked      PASS 7 passed
cargo test -p cad-app --test assembly_mate_flip_more --locked     PASS 10 passed
cargo test -p cad-app --test assembly_roundtrip --locked          PASS 25 passed
cargo test -p cad-app --lib --locked                              PASS 5007 passed / 0 failed / 3 ignored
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
python3 scripts/check-file-size.py                                PASS 7340 files, limit 1000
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
NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 148 → **149**）；
`.ymodel` minor 保持 **97**。

边界：两轴垂直仅约束方向（`dot≈0`），位置/相交不强制，仅旋转第二组件；`direction_at_angle`
在 first 与 current 张成平面内取与 first 成 90° 的最近方向（两轴共线时确定性垂直方向）；轴+面/
轴+球心/球心+球心仍拒；`concentric_reference` 消息新增一句（仓库内仅子串断言）；i18n
`draw.kind.mateflip.hint` 补垂直轴线翻转说明（键集不变）。`plugins/ai-agent` 本地提交（`7972997`/
`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在
`yacr-ai-agent` 远端发布。
