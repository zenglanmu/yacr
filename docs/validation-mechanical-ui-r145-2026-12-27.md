# 机械设计域 UI / 能力复刻第 145 轮验收（2026-12-27）

本轮 1 条 lane（`distanceaxisedge`，Rust assembly；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `8a535329c` | **MATE DISTANCE 轴–直线边距离**（lane `distanceaxisedge`，11 文件）：`assembly/mate_distance.rs`（414 行）新增 `axis_edge_distance_delta`（仅匹配 `(Axis, Edge)`/`(Edge, Axis)`，原样调用 `assembly_mate::line_pair_distance_delta`，不新写公式；第二参考所在组件平移）；`assembly_mate.rs`（998 行，零增长）Axis 块 Distance 分支改为 `[face_axis, line_center_pair, axis_edge]` 数组 `flatten().next()`；轴–边两顺序命中；其它 kind/组合逐字不变；`app_assembly.rs`（**1000 行零增长**）`line_pair = (first_axis\|\|first_edge)&&(second_axis\|\|second_edge)`，`degenerate` 预检 `(line_pair\|\|face_line)`，`valid = face_face\|\|line_pair\|\|face_center\|\|face_line`，`distance_reference` 消息新增轴–边两顺序并保留旧子串；其它 Distance 组合不变；`mate_flip.rs`/`transform_is_noop.rs`/`cad-domain/src/assembly.rs` 仅注释；无 schema/minor/命令/前端语法变化；i18n 未改；旧拒绝组同步（`assembly_distance_edge.rs` 删 211 圆柱与 200 边 edge-axis/axis-edge 2 项 6→4 组函数更名、去掉 211 fixture/`cylinder_body`/`FACE` 常量；`assembly_distance_face.rs` 删 101 边+102 轴 edge-axis 1 项 3→2 组函数更名）；新 `assembly_distance_axis_edge.rs` 999 行 8 项（异面两顺序、平行、value 0+MATEFLIP 拒绝、圆锥 radius None 两顺序、保存重开+稳态无写、8 组拒绝含共线/不平行面、值与三元素拒绝）。 |
| `ff6166b7e` | 主控修复：新测试 3 处 `let back = mateflip(...)` 中 2 处未用（clippy 未用变量）→ 未用处改 `_back`、用于 `applied_message(&back)` 的一处保留 `back`；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r145-distanceaxisedge.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 装配“距离”配合支持圆柱/圆锥轴线与直线边之间距离（两条支撑直线：异面公垂线距离或平行垂直
  距离）：只平移第二组件；`MATEFLIP` 切到另一侧；轴线与边共线/重合（无唯一方向）拒绝并说明。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --test assembly_distance_axis_edge --locked PASS 8 passed
cargo test -p cad-app --test assembly_distance_edge --locked      PASS 6 passed
cargo test -p cad-app --test assembly_distance_face --locked      PASS 7 passed
cargo test -p cad-app --test assembly_distance_axis --locked      PASS 8 passed
cargo test -p cad-app --test assembly_distance_face_axis --locked PASS 8 passed
cargo test -p cad-app --test assembly_distance_face_edge --locked PASS 7 passed
cargo test -p cad-app --test assembly_distance_point --locked     PASS 6 passed
cargo test -p cad-app --test assembly_distance_center --locked    PASS 5 passed
cargo test -p cad-app --test assembly_distance_line_center --locked PASS 7 passed
cargo test -p cad-app --lib assembly --locked                     PASS 73 passed
cargo test -p cad-app --lib --locked                              PASS 5008 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1552 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 10997 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7350 files, limit 1000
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
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 157 → **158**）；`.ymodel` minor 保持
**97**。

边界：轴–边距离按两支撑直线（异面公垂线/平行垂直距离）计算，线段端点不参与；共线/重合拒绝；
仅平移第二组件；`value=0` 相交/重合（共线仍拒）；`app_assembly.rs` 1000、`assembly_mate.rs` 998
行（紧；后续追加需先压缩）；`draw.kind.mateflip.hint` 未列轴–边（文档写明）。`plugins/ai-agent`
本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，
推送前必须先在 `yacr-ai-agent` 远端发布。
