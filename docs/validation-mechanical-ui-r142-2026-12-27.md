# 机械设计域 UI / 能力复刻第 142 轮验收（2026-12-27）

本轮 1 条 lane（`distancefaceaxis`，Rust assembly；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `b350cd181` | **MATE DISTANCE 平面面 + 平行轴线距离**（lane `distancefaceaxis`，10 文件）：`assembly/mate_distance.rs`（201 行）新增 `face_axis_distance_delta`/`face_axis_delta`：一参 `Face { anchor, normal }`、另一参 `Axis { anchor, direction, .. }`（圆柱/圆锥任意），要求轴线与平面平行（`|dot(d, n)| ≤ 1e-9`，否则 None）；`value` 有限 ≥0；`signed = dot(axis_anchor − plane_anchor, n)`；`side = if signed<−1e-12 { −1 } else { 1 }`；`target = if flipped { −side*v } else { side*v }`；Face 先（移动轴组件）`translation(n·(target−signed))`、Axis 先（移动平面组件）`translation(n·(signed−target))`——纯平移无旋转（轴向/法向不变）；`value=0` 轴落平面（MATEFLIP 预校验 value>0 过滤拒绝，与其它 Distance 一致）；`assembly_mate.rs`（984 行）Axis 块在 `(Axis,Axis)` 解包前对 Distance 调 `face_axis_distance_delta`；不平行轴/其它组合 None；`app_assembly.rs`（999 行）新增 `face_axis = (first_face && second_axis) || (first_axis && second_face)`，`degenerate` 预检扩到 `face_axis`，Distance 合法含 `face_axis`，消息更新含 “a planar face reference and an axis parallel to it”；其它 Distance 组合不变；`mate_flip.rs`/`transform_is_noop.rs`/`cad-domain/src/assembly.rs` 仅注释；无 schema/minor/命令/前端语法变化；i18n 未改；旧拒绝组同步（`assembly_distance_point.rs` 6→4、`assembly_distance_axis.rs` 7→5，删平行“平面+轴/轴+平面”项）；`assembly_distance_face.rs` 的不平行轴拒绝仍成立；新 `assembly_distance_face_axis.rs` 906 行 8 项（面先/轴先、负侧、圆锥 `radius None` 两顺序、value 0+MATEFLIP 拒绝、不平行轴/轴+球心拒绝零写入、平面+球心与双球心回归、值/三元素拒绝、保存重开+稳态无写）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r142-distancefaceaxis.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 装配“距离”配合支持平面与（与平面平行的）圆柱/圆锥轴线之间距离：只平移一个组件（轴到平面
  指定距离，或平面移到距轴指定距离处）；`MATEFLIP` 切到平面另一侧；轴与平面不平行则拒绝并说明。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-domain --all-targets --locked       PASS
cargo test -p cad-app --test assembly_distance_face_axis --locked PASS 8 passed
cargo test -p cad-app --test assembly_distance_point --locked     PASS 7 passed
cargo test -p cad-app --test assembly_distance_axis --locked      PASS 8 passed
cargo test -p cad-app --test assembly_distance_face --locked      PASS 7 passed
cargo test -p cad-app --test assembly_distance_edge --locked      PASS 6 passed
cargo test -p cad-app --test assembly_distance_center --locked    PASS 5 passed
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
python3 scripts/check-file-size.py                                PASS 7347 files, limit 1000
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
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 154 → **155**）；`.ymodel` minor 保持
**97**。

边界：平面–轴距离要求轴线平行于平面（`|dot|≤1e-9`），不平行拒绝；仅平移无旋转；`value=0` 轴落
平面（MATEFLIP 对 0 拒绝）；其它 Distance 组合不变；`draw.kind.mateflip.hint` 未列平面–轴对（文档
写明）；`assembly_mate.rs` 984、`app_assembly.rs` 999 行（紧）。`plugins/ai-agent` 本地提交
（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前
必须先在 `yacr-ai-agent` 远端发布。
