# Part 特征历史：EXTRUDE / EXTRUDECUT / SHELL 的已应用栈（`.ymodel` minor 38）（2026-11-28）

`tables/features.json` 每个元素只允许一条参数化定义，无法表达同一 body 上的
extrude → cut 链。本轮新增**已应用特征历史**表：真实命令成功后记录 order/operation/target/
inputs/value，设计树投影为 `applied` 行，保存/重开保持，撤销时按 target 是否存在过滤。

## 1. 已接线

- **记录**：`EXTRUDE`、`EXTRUDECUT`、`SHELL` 成功后把一条
  `{order, operation: extrude|boolean_subtract|shell, target, inputs, value?}` 追加到会话
  `feature_history`。order 单调递增；inputs 去重且不含 target；value 为挤出距离/贯穿距离/
  计算壁厚。
- **投影**：`cad_mechanical_tree` 先按 order 投影历史行（`kind: "feature"`, `status: "applied"`,
  `inputs` 为仍存在的输入数，`parameters` 为 0/1 表示是否带 value），再投影
  `tables/features.json` 的 `schema_only` 参数化定义，最后是 body 行。
- **撤销安全**：撤销只还原元素，不删除会话行；投影与保存都只保留 target 仍存在的行。
  撤销 → 行消失；redo 恢复同一 entity id → 行复现，不产生重复行。被删除的输入不再计数。
- **持久化**：新表 `tables/feature-history.json`，`FORMAT_MINOR` **38**（无历史文档仍取原来的
  4/5/…/37）。打开时严格解码（未知键/操作、重复 order、非有限 value、self-input 按
  `feature_history.*` 拒绝），并过滤 target 已不存在的行；损坏表以
  `feature_history.table` 拒绝打开。
- **UI**：`mechanicalStatusKey` 新增 `applied` → `mechanical.status.applied`（“已应用”）。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --test feature_history_roundtrip --locked` | PASS（**2 passed**：保存/重开保留 target/inputs/value；target 消失时不写、打开时过滤） |
| `cargo test -p cad-app --lib --locked` | PASS（**3605 passed**，其中 EXTRUDE/EXTRUDECUT/SHELL 用例断言记录的 operation/target/inputs/value） |
| `cargo test -p cad-host --lib --locked` | PASS（**511 passed**：历史行在 schema 特征之前、`applied` 状态、悬空 target 被过滤） |
| `cargo test -p cad-store-zip --test feature_history_minor --locked` | PASS（**2 passed**：历史表取 minor 38，普通文档仍为 4） |
| `cargo test -p cad-store-zip --test constraints_minor --locked` | PASS（**6 passed**，mates 仍取 37） |
| `cargo test -p cad-store-zip --lib --locked` | PASS（**49 passed**） |
| `cargo test -p cad-domain --locked` | PASS（**294 passed**） |
| `cargo test -p cad-ui-core --locked` | PASS（**1007 passed**） |
| `cargo test -p app-web --lib --locked` | PASS（**155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2178 passed**：`applied` 状态标签 + 既有机械域契约） |
| `cargo fmt --all -- --check` / clippy（受影响 crate）/ file-size / i18n / architecture / command-docs / fixture-manifest | PASS |
| 域 chrome 基线 | **5/5 0.000%**（软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/mechanical-feature-history.png`，打开
`mechanical-feature-history.ymodel`（四线草图、body `#100`、三条历史：`extrude`/`boolean_subtract`/
`shell`）。FeatureManager 显示“草图1 / 凸台·基体(3) / 拉伸 / 差集 / 抽壳 / 实体 / 实体 #100”，
历史行按命令顺序排列，状态为 `applied`（悬停标题“已应用”）。

## 3. NOT VERIFIED / 不在范围

- 历史行是**已应用记录**，不是参数化重建：改参数不会重跑 extrude/cut/shell，也没有
  “回滚到该特征/编辑特征”操作；`evaluate_feature` 仍按 `rel.not_implemented` 拒绝。
- 面/边/轴拾取配合、工程图/焊件/仿真域仍缺失；真实 GPU、真机与 Windows/macOS/Android 运行时
  NOT VERIFIED；截图是软件 Chromium，仅布局/DOM 证据。
