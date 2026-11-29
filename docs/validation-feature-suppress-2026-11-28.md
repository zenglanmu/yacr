# 特征抑制/回滚：`FEATURESUPPRESS` / `FEATUREUNSUPPRESS`（2026-11-28）

给已应用特征历史加一个真实的抑制路径：抑制一条特征时隐藏它的目标 body、在树中标记 `suppressed`
并过滤同一 target 的后续行；抑制标志写入 `tables/feature-history.json`，撤销/重开恢复。

## 1. 已接线

- **命令**：`FEATURESUPPRESS <order>` / `FEATUREUNSUPPRESS <order>`（Work-only）解析为
  `FeatureToggle { order, suppressed }`；未知 order 按 `feature.suppress_missing`、非 body target 按
  `feature.suppress_not_body` 拒绝。
- **隐藏**：目标 body 的 display state 透明度写入 `Explicit(0.0)`（完全透明），这是**可撤销**的一半；
  一个 revision、一个撤销步。行标志 `suppressed` 同时更新。
- **撤销/重开**：Undo/Redo 恢复 display state 后，`reconcile_suppression` 按目标透明度回写行标志，
  因此撤销抑制会恢复 row/body；保存后重开读取 `suppressed` flag 与持久化的透明度，树仍过滤。
  未抑制时透明度恢复为 `ByLayer`（原显式透明度不保留，已声明）。
- **树**：`live_feature_history` 保留被抑制行（`status=suppressed`）并过滤同一 target 后续行；
  `cad_mechanical_tree` 不输出被抑制 target 的 body 行。UI 在行右侧显示“值 · 已抑制”。
- **持久化**：`tables/feature-history.json` 行新增可选 `suppressed: true`（缺省 false），仍在
  minor 38 的未发布表内。
- **UI**：FeatureManager 工具栏在“重建”旁新增“抑制/解除抑制”，复用 order 输入。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::extrude_profile::feature_suppress` | PASS（**2 passed**：抑制写透明度/行标志、undo 恢复；unsuppress 恢复 ByLayer、未知 order 拒绝） |
| `cargo test -p cad-app --test feature_history_roundtrip --locked` | PASS（**3 passed**：`suppressed` 行与目标透明度保存/重开） |
| `cargo test -p cad-host --lib --locked` | PASS（**512 passed**：抑制行 `suppressed`、下游行/body 过滤） |
| `cargo test -p cad-app --lib --locked` | PASS（**3617 passed**） |
| `cargo test -p cad-domain --locked` | PASS（**295 passed**） |
| `cargo test -p cad-ui-core --locked` | PASS（**1007 passed**，275 条命令词表） |
| `cargo test -p cad-store-zip --lib --locked` / `app-web --lib` | PASS（**49 / 155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2183 passed**，抑制/解除命令行与 `suppressed` 状态标签） |
| `cargo fmt --all -- --check` / clippy / file-size / i18n / architecture / command-docs / fixture-manifest | PASS |
| 域 chrome 基线 | **6/6 0.000%**（软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/mechanical-feature-suppress.png`，打开
`mechanical-feature-suppress.ymodel`（两次真实拉伸 8/12，抑制 order 0）。树显示
“拉伸 8.00 · 已抑制”与“拉伸 12.00”，只列出一个 body（#10 被抑制隐藏），画布只剩 12 高的实体；
工具栏有“重建/抑制/解除抑制”。

## 3. NOT VERIFIED / 不在范围

- 抑制只隐藏**一条历史行的 target** 并过滤同一 target 的后续行；没有依赖图重算、回滚到某特征、
  跨 target 的下游传播、配置/系列表抑制。
- 未抑制时目标透明度回到 `ByLayer`，不恢复抑制前的显式透明度。
- 旋转/放样/扫描/圆角/孔/阵列仍无求值器；真实 GPU、真机与其他载体运行时 NOT VERIFIED；
  截图仅软件 Chromium 布局证据。
