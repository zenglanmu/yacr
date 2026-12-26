# 机械设计域 UI / 能力复刻第 128 轮验收（2026-12-27）

本轮 1 条 lane（`holefacecross`，Rust 几何；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `c8a48e077` | **HOLE FACE 精确跨环相交 + 外环分类**（lane `holefacecross`，7 文件）：新 `app_hole/face_intersect.rs`（493 行）：共享 `Edge2d`/`edge_to_2d`（自 `face_inside.rs` 移出，行为不变）+ `exact_rings_intersect(loop_a, loop_b, frame) -> Option<bool>`：Line–Line（闭环段：端点/T 接触、共线重叠）；Line–Circle/Arc（垂足/切线二次式，根点在段内且弧在扫角内）；Circle/Arc–Circle/Arc（分离/内含、同心同半径重合按扫角区间重叠、内切/外切、两交点）；每对边另做“端点落在对方曲线上（距 ≤1e-9 且角度在范围）”覆盖端点接触；容差 1e-9 绝对（角度 1e-9/r、段参数 1e-9/len）；`Unsupported`/倾斜/零半径/空环 → `None`；`face_region.rs`（911 行）：`#[path]` 声明 `face_intersect`；`FaceFrame` 提前；`classify_outer_loop` 改用 `face_inside::exact_point_strictly_inside_loop`（None 回退采样）判候选外环严格包含其它环采样顶点、内环在 outer 内复核同法（作用于**采样顶点**，非整曲线——边界）；inner–outer 与 inner–inner 两处 `rings_intersect` 检查改用 `exact_rings_intersect`（None 回退采样）；**保留**采样项：简单性、内环嵌套 `nested`、采样点列；错误消息/码逐字不变；`face_inside.rs` 仅移出转换 helper + 注释；无 schema/minor/payload/前端；测试新 `hole_face_cross.rs` 9 项（line-line/line-circle/arc、circle-circle、arc-arc、None 回退 helper 单测 + 端到端：sliver 内圆（r=4.995、中心距 5、方向 π/64）被接受（旧采样相交为 true 断言、精确形心、undo）、真实相切拒绝 `an inner loop crosses the outer loop`、越界（r=5 中心 (28,20)）拒绝 `no ring contains the others`、重叠内圆拒绝 `inner loops overlap`、不相交两内圆成功）；`hole_face_inside.rs` 仅头注释同步。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r128-holefacecross.md`；本轮无前端/命令/UI 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- `HOLE FACE`：外圆与其内接 64 边形之间“薄片”区域内的小内圆环面不再被错误拒绝（真实曲线不相交但
  采样多边形相交/顶点在采样外环之外的情形），可正常做面打孔；真实的相交/相切/越界/重叠仍拒绝并报
  原有错误原因。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --lib hole_face_cross --locked              PASS 9 passed
cargo test -p cad-app --lib hole_face --locked                    PASS 79 passed
cargo test -p cad-app --lib --locked                              PASS 4990 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1551 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11006 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7331 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`（本轮无前端/i18n/命令语法变化；上一轮通过 6547/0 与 build EXIT 0）；
`cargo build -p app-linux ...`（无 UI 改动，未重建）；`cargo test --workspace --locked` 全量；全量 clippy；
web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、clippy 与 fmt；不能推广为真实 GPU、真机、
物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增
命令名（新命令 ID 计数保持 **33/100**；能力计数 142 → **143**）；`.ymodel` minor 保持 **97**。

边界：外环分类与跨环相交的精确判定作用于 Line/Circle/Arc 环的采样顶点/曲线（Unsupported 环回退
采样）；环简单性（单环自交）与内环嵌套检查仍为采样多边形；倾斜（非常规 XY 投影）的圆/弧按既有
映射哲学处理。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/
`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
