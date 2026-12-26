# 机械设计域 UI / 能力复刻第 146 轮验收（2026-12-27）

本轮 1 条 lane（`symmetrylinear`，Rust assembly；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `98c017bd8` | **MATE SYMMETRIC 两线性参考关于平面面对称**（lane `symmetrylinear`，6 文件）：`assembly/mate_symmetric.rs`（337 行）新增 `line_reference` + `symmetric_line_delta(first, second, plane)`：反射 `reflect_dir(d)=d−n·2·dot(d,n)`、`reflect_point(a)=a−n·2·dot(a−p,n)`；第一线性参考（Edge/Axis）镜像直线 `(a1', d1')`；第二参考对齐目标直线：目标方向 `d1'` 或 `−d1'` 中与当前 `d2` 点积更大者、`rotation_between(d2, target_d)` 绕 `second_anchor` 旋转、再平移 `−perp` 使锚点落镜像直线（沿方向自由）；`translation.matrix_mul(&rotated)`；`symmetric_delta`：`flipped` 仍拒绝；两参均为 Edge/Axis 转 linear helper，否则落既有 Face/Face/Face（逐字不变）；`app_assembly.rs`（**恰好 1000 行零增长**）Symmetric 校验 = `matches!(third_ref, Some(Face)) && (face_face || line_pair)`（合法 `(Face,Face,Face)` 或 `(Edge/Axis, Edge/Axis, Face)` 任意混合）；消息 `a symmetric mate needs two planar faces, or two linear edge/axis references, and one planar symmetry face`（其余 3 处措辞同步、保留旧子串）；对称平面不能属第二组件/arity 3/components 保持；`crates/cad-domain/src/assembly.rs` 仅注释；`transform_is_noop.rs`/`mate_flip.rs` 未改（Symmetric 3 元素 path 已通用；Symmetric 不翻转 → `MATEFLIP` 仍 `mateflip.unsupported_kind`）；无 schema/minor/命令/前端语法变化；i18n 未改；新 `assembly_symmetric_linear.rs` 994 行 6 项（Axis–Axis 平移+旋转/稳态/undo/MATEFLIP；Edge–Edge 旋转+平移；Edge–Axis 与 Axis–Edge；斜平面 x+z=0 Axis–Axis 与 Edge–Edge；12 组拒绝 + 对称平面属第二组件；snapshot 保存重开重解+稳态）+ 模块单测 1；旧拒绝组核对（Face+线性+Face 混合仍拒；Center/Axis+Face+Face 仍拒）；`assembly_symmetric_mate.rs` 仅注释。 |
| `639a22afb` | 主控修复：斜平面测试镜像锚点期望写错（(5,0,6) 到 x+z=0 距离 11/√2，反射 `a−2·(11/√2)·n = (−6,0,−5)`，原测试误写 `(5−11/√2,0,6−11/√2)`）→ 改为 `(-6,0,-5)` 并修正注释；clippy：未用 `s` 移除、`200\|201\|202` → `200..=202`、两处 `*refs` → `refs`（auto-deref）；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r146-symmetrylinear.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 装配“对称”配合支持两条直线参考（圆柱/圆锥轴线或直线边，任意混合）关于一个平面面对称：
  第二参考会被镜像到第一参考关于平面的镜像位置（方向共线、位置在镜像直线上）；对称配合不能
  `MATEFLIP`（仍提示不支持翻转）；平面–面–平面形式与既有拒绝组合保持不变。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --test assembly_symmetric_linear --locked   PASS 6 passed
cargo test -p cad-app --test assembly_symmetric_mate --locked     PASS 7 passed
cargo test -p cad-app --lib assembly --locked                     PASS 74 passed
cargo test -p cad-app --test assembly_roundtrip --locked          PASS 25 passed
cargo test -p cad-app --test assembly_cone_concentric --locked    PASS 6 passed
cargo test -p cad-app --test assembly_sphere_concentric --locked  PASS 8 passed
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
python3 scripts/check-file-size.py                                PASS 7351 files, limit 1000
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
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 158 → **159**）；`.ymodel` minor 保持
**97**。

边界：两线性参考关于平面面对称（任意 Edge/Axis 混合）；第三参考必须是平面面；Symmetry 沿方向
位置自由（第一参考与平面组件不动、仅第二组件移动）；Symmetric 不可翻转；Face+线性+Face 与
Center 参与仍拒；`app_assembly.rs` 恰好 1000 行（零增长，后续须先压缩）；新测试 994 行；
`draw.kind.mateflip.hint` 未改（Symmetric 不翻转）。`plugins/ai-agent` 本地提交（`7972997`/
`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在
`yacr-ai-agent` 远端发布。
