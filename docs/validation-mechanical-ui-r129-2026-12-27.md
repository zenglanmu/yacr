# 机械设计域 UI / 能力复刻第 129 轮验收（2026-12-27）

本轮 1 条 lane（`holefacetopology`，Rust 几何；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `14f11bf3e` | **HOLE FACE 单环简单性 + 内环嵌套精确化**（lane `holefacetopology`，10 文件）：`face_intersect.rs`（883 行）新增 `exact_ring_self_intersects(loop_, frame) -> Option<bool>`：全部边经 `edge_to_2d`（任一不可转 → None）；单边环 = 整圆 / proper 弧（`arc_angles` 保证 sweep∈(0,2π)，整圈弧 NotProper→None）→ `Some(false)`；多边环：非相邻边对复用 `edges_intersect`（交叉/端点/T/共线重叠/相切/重合弧），相邻边对只允许共同端点集合接触（线+半圆、两半圆共享两端点合法；其余解析交点/端点落对方内部/共线折返/同圆正长度弧重叠 → `Some(true)`）；容差 1e-9；`face_region.rs`（936 行）：`validate_ring_simplicity`：`Some(true)` 用既有消息拒绝（`outer/inner ... self-intersects`，逐字不变）；`Some(false)` 跳过该环采样 `ring_is_simple`（曲线环采样伪影不再误拒）；`None` 保留采样；`classify_outer_loop` 的 `nested` 两处改用 `vertex_strictly_inside_ring`（None 回退采样）；嵌套消息逐字不变；未改跨环相交/分类/中心材料/面积/距离/孔圆适配；无 schema/minor/payload/前端；测试新 `hole_face_topology.rs` 6 项（helper：正方形线环 false、领结线环 true、双弧椭圆环/整圆/半圆直线环 false、相邻线-弧第二交点 true、两弧第二交点 true、共线重叠/折返 true、非相邻 T 接触 true、Unsupported None；端到端：既有自交拒绝消息/零写入、简单曲线环成功、内环嵌套零写入、既有 hole_face 全回归）；`face_inside.rs`/`face_distance.rs`/`hole_face_exact.rs`/`hole_face_inside.rs`/`hole_face_selfintersect.rs` 仅文档/头注释。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r129-holefacetopology.md`；本轮无前端/命令/UI 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- `HOLE FACE`：由直线/圆/弧围成的面在“单环是否自交”“两内环是否嵌套”上不再受采样多边形伪影影响
  （真实自交/嵌套仍按原错误原因拒绝；Unsupported 环仍回退采样）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --lib hole_face --locked                    PASS 85 passed
cargo test -p cad-app --lib --locked                              PASS 4996 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1551 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11006 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7332 files, limit 1000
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
命令名（新命令 ID 计数保持 **33/100**；能力计数 143 → **144**）；`.ymodel` minor 保持 **97**。

边界：精确判定作用于 Line/Circle/Arc 环的曲线与端点（Unsupported 环回退采样）；相邻边“合法接触”
按共同端点集合定义（线+半圆/两半圆共享两端点合法）；单弧 sweep>2π 防御分支经 `edge_to_2d` 不可达；
倾斜（非常规 XY 投影）的圆/弧按既有映射哲学处理。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/
`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在
`yacr-ai-agent` 远端发布。
