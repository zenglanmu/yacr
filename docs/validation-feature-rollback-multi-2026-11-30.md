# 多体特征回滚：ROLLBACK / ROLLFORWARD（minor 52，2026-11-30）

`ROLLBACK <order>` 现在处理**多个 target body**：对每个带下游行的 body 各重建到 marker，
`ROLLFORWARD` 清全部标记并重建完整链。标记按 target 持久化为
`tables/feature-rollback.json` 行 `{target,order}`（minor 52），FeatureManager 按 body 标记
`rolled_back`。

## 1. 已接线

- **ROLLBACK**：marker 必须是某个已应用行；必须 ≥ 每个 live target 的 base 行
  （`feature.rollback_before_base`）、< 全局最后一行（`feature.rollback_tail`）。对每个存在
  `order > marker` 行的 target 调 `rebuild_feature_chain(limit=marker)`；没有下游行的 body 不改
  几何但仍记录标记。所有重建 body 在一个事务/一步撤销内替换。
- **ROLLFORWARD**：对每个标记 target 且存在 `order > marker` 行的 body 重建完整链；清空全部标记。
- **持久化**：`tables/feature-rollback.json` 每 target 一行 `{target,order}`（minor **52**）；
  打开旧 minor-42 的单行 `{order}` 时，若 live target 唯一则绑定到它，否则按
  `feature.rollback_target` 拒绝。
- **FeatureManager**：每行按其 target 的标记判定 `rolled_back`（不是全局开关）；多 body 可同时
  存在 applied 与 rolled_back 行。
- **前端**：命令与树标签不变（仍为 `rolled_back` 行），多 body 时每 body 分别显示。
- **明确未实现**：跨 body 依赖（父子特征）、回滚到 base 之前（body 删除）、参数化特征表求值、
  多体布尔/装配级回滚。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::extrude_profile::rollback` | PASS（**3 passed**：双 body 回滚只重建第二 body、**base 前 marker 拒绝**、前滚清标记；单 body 回归） |
| `cargo test -p cad-app --test feature_rollback_marker --locked` | PASS（**1 passed**：per-target 标记保存/安装） |
| `cargo test -p cad-host --lib --locked`（含 `a_multi_body_rollback_marks_only_the_matching_targets`） | PASS（**520 passed**：按 body 区分 `applied`/`rolled_back`） |
| `cargo test -p cad-store-zip --test feature_rollback_minor --locked` | PASS（**2 passed**：旧 42 与 per-target 52 档） |
| `cargo test -p cad-app --lib --locked` | PASS（**3654 passed**） |
| `cad-ui-core` / `cad-domain` / store / `app-web` | PASS（**1007 / 295 / 49 / 155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2199 passed**） |
| `cargo check --workspace --all-targets --locked` | PASS |
| fmt / clippy（6 crate，`-D warnings`）/ file-size / i18n（3980 keys）/ architecture / command-docs / fixture-manifest / `git diff --check` | PASS |
| 域 chrome 基线 | **6/6 0.000%**（基线未变；软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/mechanical-multibody-rollback.png`。fixture 为两个
独立拉伸 body，A 在 order 2 切槽、B 在 order 3 切槽，`ROLLBACK 2`：左侧 A 保留槽、右侧 B 回到
无槽拉伸；FeatureManager 显示两行拉伸、一行 `差集 10.00` 与一行 `差集 10.00 · 已回滚`，实体 2 个。

## 3. NOT VERIFIED / 不在范围

- 无跨 body 依赖图、父子特征、回滚到 base 前（删除 body）、参数化特征表求值与装配级回滚。
- 标记是会话元数据；撤销只恢复几何，不回退标记（与既有约定一致，已在文档声明）。
- 截图是软件 Chromium 的布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android/Web 运行时
  **NOT VERIFIED**。仿真域与焊件端部修剪等未实现能力保持 pending。
