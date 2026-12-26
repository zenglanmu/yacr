# 机械设计域 UI / 能力复刻第 139 轮验收（2026-12-27）

本轮 1 条 lane（`distanceedge`，Rust assembly；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `b6d8acb9b` | **MATE DISTANCE 两直线边距离**（lane `distanceedge`，8 文件）：`assembly_mate.rs`（985 行）新增共享 `line_pair_distance_delta(first_anchor, first_dir, second_anchor, second_dir, value, flipped)`（从 r138 Axis/Axis Distance 原样抽出）：`value` 有限 ≥0；`n = normalized(cross(d1,d2))`（异面）或平行时锚点垂直分离方向（共线/重合 → None）；`signed=dot(offset,n)`、`side = if signed < −1e-12 { −1 } else { 1 }`、`target_signed = if flipped { −side*value } else { side*value }`、`shift`、`Transform3::translation(n·shift)`（仅平移第二组件沿 n、不旋转）；Axis/Axis 改调 helper（r138 逐字不变）；Distance normal 分支 `!is_face`（Edge/Edge）调同一 helper（两直线**支持线**距离；线段端点不参与——边界）；`app_assembly.rs`（993 行）Distance 合法 = `(face&&face) || (first_axis&&second_axis) || (first_edge&&second_edge)`，`face_face`/`edge_pair` 提前定义并复用 `same_kind`，退化预检 `(axis_pair || edge_pair) && sub_element_delta(...).is_none()`；消息更新为 `assembly.mate.distance_reference: a distance mate needs two planar face references, two cylindrical/conical axis face references or two linear edge references with a unique separation direction when applied to sub-elements`；混合组合仍拒；面–面 Distance 不变；`mate_flip.rs`/`transform_is_noop.rs`/`cad-domain/src/assembly.rs` 仅注释；无 schema/minor/命令/前端语法变化；i18n 未改；旧 `assembly_distance_face.rs` edge–edge 拒绝用例改 edge–axis；新 `assembly_distance_edge.rs` 926 行 6 项（平行边 8→5 仅平移+undo+幂等+MATEFLIP 两侧；异面边 X vs Z 距离 2 公垂线+公式断言/翻转/undo；value 0 重合/相交且 MATEFLIP 拒绝；10 组拒绝（边+面/面+边/边+轴/轴+边/边+球心/球心+边/共线双向/重合双向）`distance_reference` 零写入；无值/负/NaN/∞ 与 3 元素既有码；保存重开保持+稳态无写）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r139-distanceedge.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 装配“距离”配合支持两条直线边之间距离（平行或异面边：沿公共垂线只平移第二组件，距离 = 指定
  值；按两边所在直线计算）；`MATEFLIP` 把第二边移到另一侧；共线/重合边、边+面/轴/球心组合拒绝
  并说明原因。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-domain --all-targets --locked       PASS
cargo test -p cad-app --test assembly_distance_edge --locked      PASS 6 passed
cargo test -p cad-app --test assembly_distance_axis --locked      PASS 8 passed
cargo test -p cad-app --test assembly_distance_face --locked      PASS 7 passed
cargo test -p cad-app --lib assembly --locked                     PASS 73 passed
cargo test -p cad-app --test assembly_mate_flip_more --locked     PASS 10 passed
cargo test -p cad-app --test assembly_roundtrip --locked          PASS 25 passed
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
python3 scripts/check-file-size.py                                PASS 7343 files, limit 1000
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
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 151 → **152**）；`.ymodel` minor 保持
**97**。

边界：两直线边距离按**支撑直线**计算（异面公垂线/平行垂直距离），线段端点不参与；共线/重合边
拒绝；仅平移第二组件；`value=0` 相交/重合（共线仍拒）；轴+面/球心等混合仍拒；`draw.kind.mateflip.hint`
未列边对（文档写明）。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/
`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
