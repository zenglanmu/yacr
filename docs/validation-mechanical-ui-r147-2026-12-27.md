# 机械设计域 UI / 能力复刻第 147 轮验收（2026-12-27）

本轮 1 条 lane（`coincidentline`，Rust assembly；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `c6a2ba944` | **MATE COINCIDENT 轴/边线性参考共线**（lane `coincidentline`，12 文件）：新 `assembly/mate_line.rs`（52 行）`line_coincident_delta` 逐项复刻原 Concentric `(Axis,Axis)` 公式（`target=±d1`、`rotation_between`、`rotated_about(second_anchor)`、`closest = first_anchor + d1·dot(second_anchor−first_anchor, d1)`、`T(closest−second_anchor)·rotated`）；`assembly.rs` 注册 `mod mate_line;`；`assembly_mate.rs`（**1000 行**）Axis 块内新增 `kind == Coincident` 分支（Axis/Edge 取 `(anchor, direction)` 调 helper，覆盖 Axis–Axis/Axis–Edge/Edge–Axis），`(Axis,Axis)` Concentric 改调同一 helper（行为不变）；Edge–Edge/Face–Face/Face–Edge Coincident 不变；`app_assembly.rs`（**1000 行零增长**）`line_pair` 提为公共局部（Distance/Symmetric 原表达式不变），末尾 else 链新增空分支 `kind == Coincident && line_pair && (first_axis || second_axis)`，axis 拒绝消息补 “by a coincident mate when both references are linear (axis/edge)”；`mate_flip.rs`/`transform_is_noop.rs`/`crates/cad-domain/src/assembly.rs` 仅注释；无 schema/minor/命令/前端语法变化；i18n 未改；旧拒绝组同步（`assembly_concentric_mate.rs`/`assembly_cone_concentric.rs` 各移除旧轴+Coincident 拒绝用例、`assembly_mate_tests.rs` `Coincident(Axis,Axis)`/`(Edge,Axis)` 改 Some、`(Axis,Face)` 仍 None；球+球/面+边仍拒）；新 `assembly_coincident_line.rs` 1000 行 9 项（轴–轴 对齐/仅第二动/undo/稳态/翻转/翻回/轴向滑动；轴–边；边–轴；圆锥轴（radius None）与边双向；初始已共线无写；保存重开（flipped=true row）；拒绝（球–轴/轴–球/球–球/平面–轴/轴–平面 → concentric_reference 新消息；面+边 → reference_mix）；Edge–Edge 既有路径+翻转）。 |
| `1f6effda6` | 主控修复：clippy `type_complexity`（新测试 `let cases: [([(u128, Option<&str>); 2], &str); 5]` → 去掉显式类型注解，保持 1000 行）；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r147-coincidentline.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 装配“重合”配合支持圆柱/圆锥轴线与直线边互相共线（轴–轴、轴–边、边–轴）：第二组件被旋转 +
  平移到第一参考所在直线上（方向对齐；`MATEFLIP` 反向轴线方向仍共线）；球心/平面与轴线的重合
  组合仍拒绝并说明。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --test assembly_coincident_line --locked    PASS 9 passed
cargo test -p cad-app --test assembly_concentric_mate --locked    PASS 5 passed
cargo test -p cad-app --test assembly_cone_concentric --locked    PASS 6 passed
cargo test -p cad-app --test assembly_face_mate --locked          PASS 7 passed
cargo test -p cad-app --test assembly_mate_flip_more --locked     PASS 10 passed
cargo test -p cad-app --test assembly_roundtrip --locked          PASS 25 passed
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
python3 scripts/check-file-size.py                                PASS 7353 files, limit 1000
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
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 159 → **160**）；`.ymodel` minor 保持
**97**。

边界：两条线性参考（Axis/Edge 任意混合）共线；Edge–Edge 与 Face/Edge 的 Coincident 走既有路径；
球心/平面+轴仍拒；仅第二组件移动；`MATEFLIP` 反向仍共线；新 `line_coincident_delta` 对方向再
归一化（与旧 Concentric 内联 1 ULP 级差异，容差 1e-9）；`app_assembly.rs`、`assembly_mate.rs`、
`assembly_coincident_line.rs` 均**恰好 1000 行**（后续追加须先压缩）；`draw.kind.mateflip.hint` 未
改。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/
`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
