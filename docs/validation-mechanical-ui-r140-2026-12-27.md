# 机械设计域 UI / 能力复刻第 140 轮验收（2026-12-27）

本轮 1 条 lane（`distancepoint`，Rust assembly；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `d270888eb` | **MATE DISTANCE 平面面 + 球心距离**（lane `distancepoint`，7 文件）：`assembly_mate.rs`（999 行）在 `sub_element_delta` Axis 块后新增 `MateKind::Distance` 的 `(Face{anchor,normal}, Center{anchor,..})` 与 `(Center, Face)` 两顺序分支：`n=normalized(plane_normal)?`、`v=value.filter(finite && ≥0)?`、`signed=dot(center_anchor−plane_anchor, n)`、`side = if signed<−1e-12 { −1 } else { 1 }`、`target = if flipped { −side*v } else { side*v }`；Face 先（移动球/点组件）平移 `n·(target−signed)`、Center 先（移动平面组件）平移 `n·(signed−target)`，纯平移无旋转（与平面–球相切 r110 同构但用 value）；`value=0` 点落平面（MATEFLIP 预校验对 0 距离沿用 value>0 过滤拒绝，与面–面一致）；其它 Center 组合仍拒；Face–Face/Axis–Axis/Edge–Edge Distance 与其它 kind 不变；`app_assembly.rs`（997 行）新增 `face_center = (first_center && second 是 Face) || (second_center && first 是 Face)`，Distance 合法条件含 `face_center`（`degenerate` 仍只对 axis/edge 对），消息更新含 “or a planar face reference and a spherical centre reference”；`mate_flip.rs`/`transform_is_noop.rs`/`cad-domain/src/assembly.rs` 仅注释；无 schema/minor/命令/前端语法变化；i18n 未改；新 `assembly_distance_point.rs` 940 行 7 项（平面先移动球+翻转/undo/幂等；球先移动平面+翻转；负侧保持/翻转；value 0 落平面+MATEFLIP 拒绝；8 组拒绝（平面+轴/轴+平面/球+轴/轴+球/球+球两顺序/球+边/边+球）`distance_reference` 零写入；值/元素计数拒绝；翻转保存重开）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r140-distancepoint.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 装配“距离”配合支持平面与球面（球心/点）之间距离：只平移一个组件（球在平面上方/下方指定
  距离，或平面移到距球心指定距离处）；`MATEFLIP` 切到平面另一侧；平面+轴/球心+球心等组合仍拒绝
  并说明原因。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-domain --all-targets --locked       PASS
cargo test -p cad-app --test assembly_distance_point --locked     PASS 7 passed
cargo test -p cad-app --test assembly_distance_face --locked      PASS 7 passed
cargo test -p cad-app --test assembly_distance_axis --locked      PASS 8 passed
cargo test -p cad-app --test assembly_distance_edge --locked      PASS 6 passed
cargo test -p cad-app --test assembly_tangent_sphere --locked     PASS 6 passed
cargo test -p cad-app --test assembly_mate_flip_more --locked     PASS 10 passed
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
python3 scripts/check-file-size.py                                PASS 7344 files, limit 1000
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
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 152 → **153**）；`.ymodel` minor 保持
**97**。

边界：平面面 + 球心（点）距离 = 中心到平面有符号距离绝对值；纯平移无旋转；`value=0` 两侧重合
（MATEFLIP 对 0 距离拒绝，与面–面一致）；平面+轴/球心+球心/球心+边等仍拒；`assembly_mate.rs` 999、
`app_assembly.rs` 997 行（紧）；`draw.kind.mateflip.hint` 未列点对（文档写明）。`plugins/ai-agent`
本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，
推送前必须先在 `yacr-ai-agent` 远端发布。
