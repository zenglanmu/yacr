# 机械域特征回滚：ROLLBACK / ROLLFORWARD（2026-11-29）

`ROLLBACK <order>` 把已应用特征历史截到该 order，并**只重建到这一行**：base EXTURDE 与它之前的
cut/shell 重跑，下游行保留在历史/树里但不再求值，所以 body 真的回到回滚状态。
`ROLLFORWARD` 清掉标记并重建完整链。标记持久化为 `tables/feature-rollback.json`（minor 42），
树把下游行标成 `rolled_back`。

## 1. 已接线

- **命令**（`app_feature_rollback.rs`）：
  - `ROLLBACK <order>`：要求存在已应用历史且**只有一个 target body**（`feature.rollback_empty` /
    `feature.rollback_multiple_targets`）；`order` 必须是已应用行（`feature.rollback_missing`）
    且严格早于最后一行（`feature.rollback_tail`）。重建 `order <= marker` 的行，替换 body，
    一个 revision/一步撤销。
  - `ROLLFORWARD`：无标记按 `feature.rollback_not_rolled` 拒绝；否则重建完整链、清标记。
- **重建**：`rebuild_feature_chain` 增加 `limit: Option<u32>`，链求值器（base EXTRUDE +
  EXTRUDECUT/SHELL）沿用既有规则；不支持的操作仍按 `feature.rebuild_unsupported` 拒绝。
- **持久化**：`tables/feature-rollback.json` 一行 `{order}`（minor **42**），打开时装回
  `session.feature_rollback`；没有该表即未回滚。行值/历史表不变。
- **FeatureManager 树**：历史行 `order` 大于标记时状态为 `rolled_back`，前端显示“已回滚”并申请
  `is-rolled-back` 样式；`ROLLFORWARD` 后恢复 `applied`。
- **前端**：机械域 FeatureManager 工具栏新增“回滚”（`ROLLBACK <order>`）与“前滚”
  （`ROLLFORWARD`），复用 order 输入框。
- **明确未实现**：多 target body 回滚、回滚到草图/特征之间（只以已应用行 order 为界）、回滚状态的
  撤销一致性（撤销只恢复 body，标记仍保留，和 BOM/mate 会话元数据一致）、参数化特征表求值。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::extrude_profile::rollback` | PASS（**3 passed**：回滚只跑 base、前滚跑 base+cutter+subtract；tail/missing/empty/not-rolled 拒绝；多 target 拒绝） |
| `cargo test -p cad-app --test feature_rollback_marker --locked` | PASS（**1 passed**：标记保存/安装后恢复，历史仍在） |
| `cargo test -p cad-host --lib --locked a_rollback_marker` | PASS（**1 passed**：下游行 `rolled_back`，清标记后恢复 `applied`） |
| `cargo test -p cad-store-zip --test feature_rollback_minor --locked` | PASS（**1 passed**：有标记 → minor 42 并往返） |
| `cargo test -p cad-app --lib --locked` / `cad-app --locked` | PASS（**3641 passed**；全部集成测试通过） |
| `cargo test -p cad-host --lib` / `cad-ui-core` / `cad-domain` / store / `app-web` | PASS（**513 / 1007 / 295 / 49 / 155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2191 passed**：回滚命令行、`rolled_back` 状态键） |
| `cargo fmt --all -- --check` / clippy（6 crate，`-D warnings`） / file-size / i18n（3951 keys） / architecture / command-docs / fixture-manifest / `git diff --check` | PASS |
| 域 chrome 基线 | **6/6 0.000%**（mechanical/assembly 基线因工具栏新增按钮已更新；软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/mechanical-feature-rollback.png`。fixture 为真实
solidcore 拉伸 8 + EXTRUDECUT，再 `ROLLBACK 0`：树显示 `拉伸 8.00` 与 `差集 · 已回滚`，
3D 视图里的实体是无槽的 8 高拉伸（本轮回滚只重跑 base），工具栏含回滚/前滚按钮。

## 3. NOT VERIFIED / 不在范围

- 只支持单 target body；无一般依赖图/多体回滚/回滚到任意特征位置；下游行只“不参与重建”，
  不删除其值。
- 回滚标记是会话元数据：撤销回滚步只恢复 B-rep，标记不随撤销回退（与 BOM/mate 表一致，已记录）。
- 截图是软件 Chromium 的布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android/Web 运行时
  **NOT VERIFIED**。焊件与仿真域仍未实现。
