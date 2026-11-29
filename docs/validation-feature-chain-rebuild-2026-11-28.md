# 特征链重建：EXTRUDECUT / SHELL + 下游重算（2026-11-28）

`FEATUREEDIT` 现在重放目标 body 的整条已应用链：从 base EXTRUDE 开始，按顺序重跑
EXTRUDECUT/SHELL；编辑任一行的 value 后，下游 cut 的贯穿距离从当前 body 重新计算，shell 使用
编辑值/记录值。最终 B-rep 在**一个 revision/一个撤销步**内替换 body，并更新各行 value。

## 1. 已接线

- **链重放**（`feature_rebuild.rs`）：按 order 取同一 target 的行；必须有唯一的 base Extrude，
  之前不存在其它操作；base 距离来自编辑值或记录值。之后：
  - `BooleanSubtract`：构建 cutter profile，方向按 profile z 与当前 body z 中心重新决定；
    未编辑时重算 through-all reach + margin，编辑时使用给定正值；执行 extrude + subtract，
    行 value 写回有效距离。
  - `Shell`：从当前 B-rep 的轴对齐盒重算 cavity（默认 top opening），执行 primitive + subtract；
    非盒体按 `shell.requires_axis_aligned_box` 拒绝；行 value 写回 wall。
  - 第二个 Extrude / Fillet / 其它操作按 `feature.rebuild_unsupported` 拒绝。
- **命令**：`FEATUREEDIT <order> <value>` 对 Extrude 使用 signed 距离校验，对 cut/shell 要求正
  有限值；未知 order/body 按 `feature.edit_missing`、无 base 按 `feature.rebuild_missing_base`
  拒绝。几何与所有行 value 同步更新。
- **撤销/持久化**：一次事务/撤销步；行 value 随 `tables/feature-history.json` 保存，重开后仍
  显示重建后的距离。撤销恢复 body；base Extrude 的 value 在 Undo/Redo 后由 body z 跨度回写
  （cut/shell 的 value 是请求/重算值，不做几何反推）。
- **不支持的编辑**：圆角/孔/阵列/旋转/放样/扫描、第二个 base extrude、非盒体 shell 都显式拒绝。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::extrude_profile::rebuild_chain` | PASS（**2 passed**：编辑 cut 重跑 base+cutter 并更新行；编辑 base 重算下游 cut；撤销一步） |
| `cargo test -p cad-app --lib --locked tests::drawing::extrude_profile::feature_edit` | PASS（**2 passed**，extrude 重建回归 + unsupported Fillet 拒绝） |
| `cargo test -p cad-app --lib --locked` | PASS（**3619 passed**） |
| `cargo test -p cad-domain --locked` | PASS（**295 passed**） |
| `cargo test -p cad-host --lib --locked` | PASS（**512 passed**） |
| `cargo test -p cad-ui-core --locked` | PASS（**1007 passed**） |
| `cargo test -p cad-store-zip --lib --locked` / `app-web --lib` | PASS（**49 / 155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2183 passed**） |
| `cargo fmt --all -- --check` / clippy / file-size / i18n / architecture / command-docs / fixture-manifest | PASS |
| 域 chrome 基线 | **6/6 0.000%**（软件 Chromium） |

**验收截图**：
- `apps/desktop-ui/test/golden/ui/mechanical-feature-cut-rebuild.png`：100×60 拉伸 8 后切出
  20×20 盲孔；`FEATUREEDIT 1 4` 重跑 cut，树显示 `拉伸 8.00` / `差集 4.00`，画布显示 4 深的盲孔。
- `apps/desktop-ui/test/golden/ui/mechanical-feature-shell-rebuild.png`：同一盒拉伸 8 后抽壳，
  `FEATUREEDIT 1 2` 把壁厚改为 2；树显示 `拉伸 8.00` / `抽壳 2.00`，画布为 2 壁厚开口盒。

## 3. NOT VERIFIED / 不在范围

- 链只理解 base Extrude + EXTRUDECUT/SHELL；没有一般依赖图、特征重排、回滚到某特征、圆角/孔/
  阵列/旋转/放样/扫描求值；shell 只支持轴对齐盒并使用默认 top opening（不存拾取面）。
- cut/shell 的 value 在撤销后不做几何反推（它们不是可直接从 body 恢复的参数）。
- 真实 GPU、真机与其他载体运行时 NOT VERIFIED；截图仅软件 Chromium 布局证据。
