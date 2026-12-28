# 机械设计域 UI / 能力复刻第 279 轮验收（2026-12-28）

本轮 1 条后端 lane：`tangentcyl`（`MATE TANGENT` 新增圆锥侧面–圆柱侧面相切，两种选择顺序）；worktree 隔离提交，主控合并、编译/测试/回归/clippy/fmt/门禁验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `c2102b09f` | **cone–cylinder 相切**（7 文件）：新 `mate_tangent_cone_cylinder.rs` **758 行**（几何实现 + 8 项测试）；`mate_tangent_cone.rs` 943→**960 行** 仅委托 supported/delta；`assembly.rs` 46 行注册模块；`mate_tangent.rs` 1000 行不变；`app_assembly.rs` 997 行不变（3 处文案/ MATEFLIP 文档补 cone/cylinder）；`AGENTS.md` MATE 句；lane 验证文档 170 行。 |
| 主控验证 | 定向 `cad-app --lib tangent` 70 passed / 1 ignored；4 个旧 integration测试 6+5+7+7 全通过；全量 cad-app 5604 / 3 ignored、cad-ui-core 1657 / 1 ignored；10-crate clippy、fmt、门禁全通过；lane 文档追加主控验证节。 |
| 本轮验证 | 本文件；本轮无截图（几何为 Rust 单元/集成测试级验证）。 |

## 2. 本轮用户可见变化

- 装配体 **相切配合** 新增“圆锥面–圆柱面”组合：圆柱面可相对圆锥侧面求外切（共同切平面两侧异侧），
  两种选择顺序均可求解（先选圆锥时圆柱平移；先选圆柱时圆锥绕 apex 旋转并平移）；
  退化输入（半角/半径/apex/轴向非法或圆锥过陡）明确拒绝；`MATEFLIP` 对 cone–cylinder 明确拒绝
  `mateflip.tangent_unsupported` 且不写入。旧 plane/cone、sphere/cone、sphere/cylinder 等相切组合行为不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                      PASS
cargo test -p cad-app --lib tangent --locked                      PASS 70 passed / 1 ignored
cargo test -p cad-app --test assembly_tangent_flip --locked       PASS 6 passed
cargo test -p cad-app --test assembly_tangent_cone --locked       PASS 5 passed
cargo test -p cad-app --test assembly_tangent_cone_sphere --locked PASS 7 passed
cargo test -p cad-app --test assembly_tangent_cylinder --locked   PASS 7 passed
cargo test -p cad-app --lib --locked                              PASS 5604 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1657 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11123 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7562 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`（本轮无前端/i18n 改动，沿用 r278 的 6833 / build OK 基线）；其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；host 重建/截图；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 286 → **287**：MATE TANGENT cone–cylinder）；`.ymodel` minor 保持 **99**；无 schema/i18n 变更（11123）。

边界：cone–cylinder 采用共同切平面外切族：`n·d=s·sinθ`、`n⊥e`、`n·(C−A)=−s·R`；cone-first 纯平移（h=|d−(d·e)e|，h<=1e-12 或 h<sinθ 拒绝，按残差选族并列 +1），cylinder-first 绕 apex 旋转+平移（n=radial/rho，零径向 fallback，n·d'=sinθ，apex 到平面距离 R）；两顺序 unflipped 幂等（已解再解 identity）；**flipped 两顺序均拒绝**（返回 Some(None)；`MATEFLIP` 校验 `mateflip.tangent_unsupported`，不切换/不写入/不 undo；旧 flip 拒绝测试不变）；极端小半径 R≤1e-12 时 cylinder-first 锚点径向可能落入 fallback 导致非严格 identity（正常建模尺度无影响）；仅合成几何单元测试 + 旧 integration 回归，未新增真实 B-rep 端到端 `MATE TANGENT` 集成测试；`mate_tangent_cone_cylinder.rs` 758、`mate_tangent_cone.rs` 960、`assembly.rs` 46、`mate_tangent.rs` 1000、`app_assembly.rs` 997；本轮无截图。
