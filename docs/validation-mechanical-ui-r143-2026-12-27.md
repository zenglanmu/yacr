# 机械设计域 UI / 能力复刻第 143 轮验收（2026-12-27）

本轮 1 条 lane（`distancelinecenter`，Rust assembly；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `607824c9d` | **MATE DISTANCE 直线（轴/边）与球心距离**（lane `distancelinecenter`，13 文件）：`assembly/mate_distance.rs`（330 行）新增 `line_center_distance_delta(line_anchor, line_direction, center_anchor, value, center_moves, flipped)` 与 `line_center_pair_distance_delta`（四顺序分发）+ 私有确定性 `perpendicular_to`：`d=normalized(dir)?`；`v=center−anchor`；`perp=v−d·dot(v,d)`；`dist=|perp|`；`radial=perp/dist`（中心在线上 dist≈0 → 确定性垂直方向）；`value` 有限 ≥0；`target = flipped ? −value : value`；Center 移动（Center 为第二参）平移 `radial·(target−dist)`、直线移动（Axis/Edge 为第二参）平移 `radial·(dist−target)`——纯平移无旋转；`value=0` 中心落线（MATEFLIP 预校验 value>0 过滤拒绝）；稳态 flipped=false → shift 0 幂等；`assembly_mate.rs`（996 行）Axis 块在 `face_axis` 后、normal 分支在 `face_or_center` 后新增 Distance 调用；`app_assembly.rs`（恰好 1000 行）`face_center` 扩展含 line–centre 四顺序组合（`first_edge/second_edge` 定义加入），`degenerate` 不变，消息加入 “a cylindrical/conical axis or a linear edge reference and a spherical centre reference” 并保留旧子串；其它 Distance 组合不变；`mate_flip.rs`/`transform_is_noop.rs`/`cad-domain/src/assembly.rs` 仅注释；无 schema/minor/命令/前端语法变化；i18n 未改；旧拒绝组同步（`assembly_distance_point.rs` 删球心+轴/边 4 项 7→6；`assembly_distance_axis.rs` 5→3；`assembly_distance_center.rs` 删 4 空循环组 5→5 函数更名；`assembly_distance_edge.rs` 10→8；`assembly_distance_face_axis.rs` 4→2），球+球/面+球仍合法；新 `assembly_distance_line_center.rs` 839 行 7 项（中心先轴后轴移动 6→4/flip x=10/翻回 x=2/第三次 flip+undo；轴先中心后球心 (4,0,2)/flip x=−4/翻回；边–球心两顺序；value 0 轴 x=6/边 z=2+MATEFLIP 拒绝零写入；中心在线确定性方向 +Z 轴→+Y/+X 边→+Z；保存重开（flipped 侧 x=−4、稳态无写）；回归/拒绝（球+球与面+球合法；面+不平行轴拒绝含新消息子串；None/−5/NaN/∞ invalid_value；三元素 needs_two_components））。 |
| `628bc5c46` | 主控修复：新测试 `assert_eq!(undo_depth(controller), depth, label)` 非字面量（E0308/format arg）→ `"{label}"`；clippy 未用变量 `back`（两处同名：用于 `applied_message(&back)` 的一处保留 `back`、未用处 `_back`）；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r143-distancelinecenter.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 装配“距离”配合支持球面（球心/点）到圆柱/圆锥轴线或直线边的距离：只平移一个组件沿垂直方向
  到指定距离；`MATEFLIP` 把中心/直线移到直线另一侧；点在线上时按固定垂直方向分开；球心+球心、
  平面+球心等既有组合保持。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-domain --all-targets --locked       PASS
cargo test -p cad-app --test assembly_distance_line_center --locked PASS 7 passed
cargo test -p cad-app --test assembly_distance_point --locked     PASS 6 passed
cargo test -p cad-app --test assembly_distance_axis --locked      PASS 8 passed
cargo test -p cad-app --test assembly_distance_center --locked    PASS 5 passed
cargo test -p cad-app --test assembly_distance_edge --locked      PASS 6 passed
cargo test -p cad-app --test assembly_distance_face_axis --locked PASS 8 passed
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
python3 scripts/check-file-size.py                                PASS 7348 files, limit 1000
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
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 155 → **156**）；`.ymodel` minor 保持
**97**。

边界：点到直线（轴/边支持线）距离；仅平移无旋转；中心在线上用确定性垂直方向；`MATEFLIP` 另一侧
（value=0 拒绝）；`mate_distance.rs` 复写了 `mate_tangent.rs` 私有 `perpendicular_to`（两处规则需
同步）；`app_assembly.rs` 恰好 1000 行（后续追加需先压缩）；`draw.kind.mateflip.hint` 未列该对
（文档写明）。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/
`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
