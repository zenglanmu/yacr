# 参数化特征重建：`FEATUREEDIT` 重跑 EXTRUDE（2026-11-28）

给已应用的拉伸特征一个真实的“编辑距离并重建”路径：用同一条历史记录的 profile 输入重跑
solidcore 内核，替换目标 body，并更新历史行的距离；几何与记录在同一 revision/撤销步内移动。

## 1. 已接线

- **命令**：`FEATUREEDIT <order> <distance>`（Work-only）解析为
  `CommandPayload::FeatureEdit { order, value }`。order 必须是 `u32`，距离必须有限且非零
  （沿用 `validate_extrude_distance` 的上限）。
- **重建**：取会话 `feature_history` 中对应 order 的行；只接受 `extrude`。用该行的 `inputs`
  作为 profile 重新走 `profile_from_refs`，以新距离的符号决定 ±Z，调用已注入的
  `SolidModeler::ExtrudeProfile`；结果 body 替换原目标元素（同一 entity id），一次事务、
  一个 revision、一个撤销步。
- **历史行**：成功后把该行的 `value` 更新为新距离；`cad_mechanical_tree` 的 `feature` 行新增
  `value` 字段，FeatureManager 在拉伸行右侧显示距离（例如 `18.00`）。
- **撤销一致性**：Undo/Redo 后按目标 body 的 display mesh z 跨度重新推导 extrude 行的值
  （该命令只接受 XY 平行 profile，z 跨度就是挤出距离），避免撤销后行值仍停在旧请求值。
  cut/shell 行不重建（`feature.edit_unsupported`：贯穿距离/壁厚不是用户参数）。
- **UI**：FeatureManager 工具栏新增“特征序号 / 距离 / 重建”三个控件，派发 `FEATUREEDIT`；
  其他特征操作（旋转/放样/扫描/圆角/抽壳距离等）仍无编辑入口，保持 pending。
- **验收 fixture**：`mechanical-feature-rebuild.ymodel`：100×60 矩形在 solidcore 上拉伸 8，
  再 `FEATUREEDIT 0 18` 重建；body 高 18，历史行显示 18.00。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::extrude_profile` | PASS（**27 passed**，含 FEATUREEDIT 重跑/单 revision/单撤销步/同 profile/历史值；缺失 order 与 cut 拒绝） |
| `cargo test -p cad-app --lib --locked feature_history` | PASS（**1 passed**：undo 后由 body z 跨度重推导 extrude 值） |
| `cargo test -p cad-app --lib --locked` | PASS（**3613 passed**） |
| `cargo test -p cad-host --lib --locked` | PASS（**511 passed**，树行含 value） |
| `cargo test -p cad-ui-core --locked` | PASS（**1007 passed**，272 条命令词表、树 wire `value` 往返） |
| `cargo test -p cad-domain --locked` | PASS（**294 passed**） |
| `cargo test -p cad-store-zip --lib --locked` | PASS（**49 passed**） |
| `cargo test -p app-web --lib --locked` | PASS（**155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2180 passed**，`FEATUREEDIT` 命令行构造/拒绝 + 树 `value` 归一化） |
| `cargo fmt --all -- --check` / clippy（受影响 crate）/ file-size / i18n / architecture / command-docs / fixture-manifest | PASS |
| 域 chrome 基线 | **6/6 0.000%**（软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/mechanical-feature-rebuild.png`，打开
`mechanical-feature-rebuild.ymodel`（真实 solidcore 拉伸后重建为 18）。FeatureManager 显示
草图、拉伸行右侧 `18.00`、实体 #5，以及“特征序号 / 距离 / 重建”工具栏；画布是 18 高的实体
（初始为 8）。

## 3. NOT VERIFIED / 不在范围

- 只重建 `extrude`。`EXTRUDECUT` 的贯穿距离、`SHELL` 的壁厚不是用户参数；
  `feature.edit_unsupported` 显式拒绝。旋转/放样/扫描/圆角/孔/阵列没有求值器，仍 pending。
- 没有特征回滚/抑制、依赖图重算（例如改拉伸后自动重跑后续 cut/shell）、参数表达式绑定或
  特征重命名。历史行仍以 target body 是否存在做撤销过滤。
- 截图是软件 Chromium，layout-only；真实 GPU、真机与 Windows/macOS/Android 运行时
  NOT VERIFIED。
