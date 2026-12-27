# 机械设计域 UI / 能力复刻第 148 轮验收（2026-12-27）

本轮 1 条 lane（`parallelaxisedge`，Rust assembly；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `6e29eb29e` | **MATE PARALLEL 轴–边混合线性平行**（lane `parallelaxisedge`，11 文件）：`assembly/mate_line.rs`（78 行）新增 `line_parallel_delta(first_direction, second_anchor, second_direction, flipped)`：`normalized` → `target = if flipped {−d1} else {d1}` → `rotation_between(d2,target)` → `rotated_about(second_anchor)`（仅旋转无平移，与 r122 Axis/Axis 一致；稳态幂等）；`assembly_mate.rs`（**1000 行零增长**）私有 `linear_reference(MateRef)`；Axis 块内 `(Axis,Axis)` 解构前新增 `kind == Parallel` 分支，经 helper 处理 Axis–Axis/Axis–Edge/Edge–Axis 并调 `line_parallel_delta`；删除原 Axis/Axis 内联 Parallel 分支（行为等价）；Coincident 分支复用同一 helper；Edge–Edge/面–面 Parallel 仍 normal 分支不变；`mate_parallel.rs`（30 行）`require_parallel_pair` 合法 = Face+Face 或任意两线性参考（Edge/Edge、Axis/Axis、Axis/Edge、Edge/Axis），消息更新为 `assembly.mate.parallel_reference: a parallel mate needs two planar face references, two linear edge references, or two cylindrical/conical axis or linear edge references`；`app_assembly.rs` 未改（1000 行）；仅注释：`assembly.rs`/`mate_flip.rs`/`transform_is_noop.rs`/`crates/cad-domain/src/assembly.rs`；无 schema/minor/命令/前端语法变化；i18n 未改；旧拒绝组同步（`assembly_parallel_axis.rs` 拒绝数组 8→7 移除 axis+edge 一项，函数更名；`assembly_mate_tests.rs` 新增 Parallel(Axis,Edge)/(Edge,Axis,flipped) 为 Some、Parallel(Axis,Face) 仍 None，函数更名）；新 `assembly_parallel_axis_edge.rs` 909 行 7 项（轴先边后边转 Z 锚点 (5,4,8) 不变/轴体不变/undo/稳态/翻转/翻回；边先轴后轴转 X 锚点不变/边体不变/翻转；圆锥轴 radius None–边双向；初始已平行无写入；保存重开保留 flipped 行；11 组拒绝（平面+轴/边、球心组合等）零写入；面–面/边–边/轴–轴回归）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r148-parallelaxisedge.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 装配“平行”配合支持轴线与直线边互相平行（轴–轴、边–边、轴–边任意组合）：只旋转第二组件（绕
  第二参考锚点），位置自由；`MATEFLIP` 反向第二方向仍平行；平面/球心与线性参考的混合仍拒绝并
  说明。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --test assembly_parallel_axis_edge --locked PASS 7 passed
cargo test -p cad-app --test assembly_parallel_axis --locked      PASS 7 passed
cargo test -p cad-app --test assembly_sphere_concentric --locked  PASS 8 passed
cargo test -p cad-app --test assembly_coincident_line --locked    PASS 9 passed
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
python3 scripts/check-file-size.py                                PASS 7354 files, limit 1000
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
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 160 → **161**）；`.ymodel` minor 保持
**97**。

边界：任意两个线性参考（Axis/Edge 任意混合）平行；仅旋转第二组件（绕第二参考锚点），无平移、
位置自由；Face+线性混合仍拒；轴向滑动/绕轴自由；`MATEFLIP` 反向仍平行；`app_assembly.rs`、
`assembly_mate.rs` 均恰好 1000 行（后续须先压缩）；`draw.kind.mateflip.hint` 仍写“轴线平行配合”
未同步轴/边线性（文档写明）。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/
`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
