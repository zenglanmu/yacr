# 机械设计域 UI / 能力复刻第 242 轮验收（2026-12-28）

本轮 1 条 lane（`modelitemsview`，Rust + i18n hint：`DRAWMODELITEMS` 按所选投影视图出模型项目；worktree 隔离，完成后清理），主控合并、修复测试类型/索引/消息期望并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `3ac2598ed`） | **模型项目选择视图**（7 文件）：`app_drawing_items_model.rs` 638 行新增 `selected_view_viewport`（整实体选择同一 `VIEW_*` 层、匹配 viewport 未冻结 VIEW 层、否则回退第一视图）；其余投影/可见性/消息不变；新 `model_items_view.rs` 655 行 6 项（FRONT 右带、TOP/模型/混合回退、同层多选、不可映射/跨图纸回退、STANDARD FRONT 第二视口/RIGHT 第三视口）；i18n `drawing.item.model_items.hint` zh/en 文案更新（键数不变）；`AGENTS.md`。 |
| 主控修复 | 测试 tuple 索引 `left[1][0]`→`left.1[0]` 等；仅线几何诊断消息断言改 `wrote 4 linear dimension(s)`/`visible model lines`；`cargo fmt --all`；lane 验证文档追加修正节。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r242-modelitemsview.md`；本轮无布局变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- “模型项目”（DRAWMODELITEMS）现在会跟随所选的投影视图：在图纸上选中某个投影视图（`VIEW_FRONT`/
  `VIEW_RIGHT`/`VIEW_ISO` 等）里的对象后运行，会把模型尺寸写到**该视图**（例如前视图在右侧视图区、
  标准三视图的右视图在第三视口）；选顶视图/模型对象/跨视图混合/无法映射的选择或未选择时仍使用第一个
  受支持视图（与之前一致）。提示文案同步说明；仍然只写静态纸面尺寸、一个事务/一步撤销。
- `DRAWSMARTDIM` 本轮不变（仍用第一视图）。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                      PASS
cargo test -p cad-app --lib model_items --locked                   PASS 29 passed
cargo test -p cad-app --lib drawing --locked                       PASS 2750 passed
cargo test -p cad-app --lib view --locked                          PASS 615 passed
cargo test -p cad-app --lib --locked                               PASS 5416 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1612 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
(cd apps/desktop-ui && npm test)                                   PASS 6761 passed / 0 failed（含 tsc）
python3 scripts/check-i18n.py                                      PASS 11097 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7490 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：其他 crate 全量（本轮无改动，沿用上一轮 10-crate clippy/各基线）；`npm run build`（本轮无前端运行时代码改动，仅 i18n 文案；上一轮已构建）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与前端测试（含 tsc）；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控修正节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 246 → **247**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：**所选旋转/轴测 viewport 仅用其 `model_to_paper`（均匀缩放+平移，无视图旋转）映射原始模型 XY 点，未先做 DRAWVIEW 同向投影旋转**——因此仅落入该 viewport fit 包络内的源点会写入；3D 轴测/旋转视图的真实方向投影语义未新增（与既有第一视图规则一致，后续可按需另开）；DRAWVIEW 后手工新建的 `VIEW_*` 层不在 override map 中会使未冻结 VIEW 层多于一个 → 保守回退第一视图；同一 `VIEW_*` 层多选允许用该视图；诊断消息逐字不变不区分视图；`DRAWSMARTDIM` 仍用第一视图；`app_drawing_items_model.rs` 638 行、`model_items_view.rs` 655 行、`tests/drawing/mod.rs` 691 行；未触碰 998/999/989/992/954/859 边缘文件；无渲染/像素验证。
