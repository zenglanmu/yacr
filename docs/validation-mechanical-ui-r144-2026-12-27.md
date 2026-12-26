# 机械设计域 UI / 能力复刻第 144 轮验收（2026-12-27）

本轮 1 条 lane（`distancefaceedge`，Rust assembly；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `b1d878e4f` | **MATE DISTANCE 平面面 + 平行直线边距离**（lane `distancefaceedge`，10 文件）：`assembly/mate_distance.rs`（370 行）新增 `face_edge_distance_delta`（Face/Edge 两方向），r142 私有 `face_axis_delta` 泛化为 `face_line_distance_delta`（轴/边共用；轴行为不变）：要求线方向与平面法向垂直（`|dot(d, n)| ≤ 1e-9`，否则 None）；`value` 有限 ≥0；`signed = dot(line_anchor − plane_anchor, n)`；`side = if signed<−1e-12 { −1 } else { 1 }`；`target = if flipped { −side*v } else { side*v }`；Face 先（移动边组件）`translation(n·shift)`、Edge 先（移动平面组件）`translation(n·(−shift))`——纯平移无旋转；`value=0` 边落平面（MATEFLIP 预校验 value>0 过滤拒绝）；`assembly_mate.rs`（998 行）normal 分支 Distance 块开头调用 `face_edge_distance_delta`（Edge/Edge 仍 `line_pair_distance_delta`、Face/Face 不变、非平行边落原 `_ => None`）；`app_assembly.rs`（**1000 行零增长**）`face_line = (first_face && (second_axis || second_edge)) || ((first_axis || first_edge) && second_face)`（原 `face_axis` 泛化），`degenerate`/`valid` 纳入，消息追加 “or a planar face reference and a linear edge reference parallel to it”（保留旧子串）；其它 Distance 组合不变；`mate_flip.rs`/`transform_is_noop.rs`/`cad-domain/src/assembly.rs` 仅注释；无 schema/minor/命令/前端语法变化；i18n 未改；旧拒绝组同步（`assembly_distance_face.rs` 删 `(face100, edge101)` 4→3 组函数更名、`assembly_distance_edge.rs` 删 `edge-face/face-edge` 8→6 组函数更名）；新 `assembly_distance_face_edge.rs` 727 行 7 项（面先/边先、负侧、value 0+MATEFLIP 拒绝、不平行双向拒绝+平行仍合法、值/三元素拒绝、保存重开稳态）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r144-distancefaceedge.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 装配“距离”配合支持平面与（与平面平行的）直线边之间距离：只平移一个组件（边到平面指定距离，
  或平面移到距边指定距离处）；`MATEFLIP` 切到平面另一侧；边与平面不平行则拒绝并说明。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-domain --all-targets --locked       PASS
cargo test -p cad-app --test assembly_distance_face_edge --locked PASS 7 passed
cargo test -p cad-app --test assembly_distance_face_axis --locked PASS 8 passed
cargo test -p cad-app --test assembly_distance_edge --locked      PASS 6 passed
cargo test -p cad-app --test assembly_distance_face --locked      PASS 7 passed
cargo test -p cad-app --test assembly_distance_point --locked     PASS 6 passed
cargo test -p cad-app --test assembly_distance_center --locked    PASS 5 passed
cargo test -p cad-app --test assembly_distance_line_center --locked PASS 7 passed
cargo test -p cad-app --test assembly_distance_axis --locked      PASS 8 passed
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
python3 scripts/check-file-size.py                                PASS 7349 files, limit 1000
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
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 156 → **157**）；`.ymodel` minor 保持
**97**。

边界：平面–边距离要求边所在直线平行于平面（`|dot|≤1e-9`），不平行拒绝；仅平移无旋转；`value=0`
边落平面（MATEFLIP 对 0 拒绝）；边按支撑线计距（线段端点不参与）；其它 Distance 组合不变；
`app_assembly.rs` 恰好 1000 行（零增长；后续追加需先压缩）；`draw.kind.mateflip.hint` 未列平面–边
对（文档写明）。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/
`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
