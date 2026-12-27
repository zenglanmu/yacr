# 机械设计域 UI / 能力复刻第 150 轮验收（2026-12-27）

本轮 1 条 lane（`symmetrypoint`，Rust assembly；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `da7bffb39` | **MATE SYMMETRIC 两球心关于平面面对称**（lane `symmetrypoint`，6 文件）：`assembly/mate_symmetric.rs`（427 行）新增 `symmetric_point_delta(first_anchor, second_anchor, plane_anchor, plane_normal)`：`n=normalized(n)?`、`target=reflect_point(a1)=a1−n·2·dot(a1−p,n)`、`Transform3::translation(target−a2)` 纯平移无旋转；`symmetric_delta` 在 flipped 拒绝与线性分支后新增 `(Center, Center, Face)` 分支；Face/Face/Face 与线性路径逐字不变；其它 Center 混合/第三非 Face 仍 None；`app_assembly.rs`（997 行零增长）`valid = matches!(third_ref, Some(Face)) && (face_face \|\| line_pair \|\| (first_center && second_center))`；3 处 `symmetric_reference` 消息同步为 `... two planar faces, two linear edge/axis references, or two spherical centre references, and one planar symmetry face`（旧前缀/子串保留）；对称平面不能属第二组件、arity 3/components/值校验不变；`crates/cad-domain/src/assembly.rs` 仅注释；`transform_is_noop.rs`/`mate_flip.rs` 未改（Symmetric 不翻转 → `MATEFLIP` `mateflip.unsupported_kind: symmetric`）；无 schema/minor/命令/前端语法变化；i18n 未改；旧拒绝组核对（4 个旧测试文件均无 Center+Center+Face 拒绝用例）；新 `assembly_symmetric_center.rs` 877 行 6 项（Center–Center–Plane z=0（A(0,0,6)、B(3,0,10)→(0,0,−6)，仅平移、矩阵/半径不变、undo、稳态无写、MATEFLIP 拒绝零写入、undo 恢复）；斜平面 x+z=0（A(5,0,6)→(−6,0,−5)、B(0,0,0) 平移到该点）；初始已镜像无写；保存重开（rows kind symmetric/components/sub_elements，无 value/flipped；重解回镜像点、重复无写）；11 组拒绝（Center+Axis/Edge+Face 双向、Center+Face+Face 双向、Center+Center+Edge/Axis、2/4 引用、whole component 第三参；对称平面属第二组件）；标量 `assembly.mate.value` 与 Viewer `PermissionDenied` 零写入）+ 模块单测 2；`assembly_symmetric_mate.rs` 仅模块注释指向新测试。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r150-symmetrypoint.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 装配“对称”配合支持两个球面（球心/点）关于一个平面面对称：第二球心被平移到第一球心关于平面
  的镜像点（只平移第二组件）；对称配合不能 `MATEFLIP`（提示不支持翻转）；球心与边/轴或面混合、
  对称平面不属于第二组件等拒绝组合保持不变。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --test assembly_symmetric_center --locked   PASS 6 passed
cargo test -p cad-app --test assembly_symmetric_linear --locked   PASS 6 passed
cargo test -p cad-app --test assembly_symmetric_mate --locked     PASS 7 passed
cargo test -p cad-app --test assembly_sphere_concentric --locked  PASS 8 passed
cargo test -p cad-app --test assembly_cone_concentric --locked    PASS 6 passed
cargo test -p cad-app --test assembly_mate_flip_more --locked     PASS 10 passed
cargo test -p cad-app --lib assembly --locked                     PASS 75 passed
cargo test -p cad-app --lib --locked                              PASS 5010 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1552 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 10997 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7356 files, limit 1000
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
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 162 → **163**）；`.ymodel` minor 保持
**97**。

边界：两球心关于平面面对称（第二球心 = 第一球心的镜像点），仅平移第二组件；Symmetric 不可翻转；
Center 与线性/面混合、第三参考非平面面、对称平面属第二组件仍拒；Face/Face/Face 与线性对称不变；
`app_assembly.rs` 997 行（紧；后续追加须先压缩）；`draw.kind.mateflip.hint` 未改。`plugins/ai-agent`
本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，
推送前必须先在 `yacr-ai-agent` 远端发布。
