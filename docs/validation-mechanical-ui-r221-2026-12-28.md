# 机械设计域 UI / 能力复刻第 221 轮验收（2026-12-28）

本轮 1 条 lane（`bomrollupreasons`，Rust cad-app：`BOMROLLUP` 冲突原因由 `missing or blank` 细分为 `column missing`/`blank cell`，`values differ` 不变；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `3e98bb355`） | **BOMROLLUP 冲突原因细分**（5 文件）：`app_drawing_bom_rollup.rs`（387→435 行）：`ConflictReason { ValuesDiffer, ColumnMissing, BlankCell }`；`CellState { Value(String), Missing, Blank }` + `cell_state(row,key)`；`PartGroup.cells` 三态；合并规则（首行记三态；Value vs Missing → `column missing`；Value vs Blank → `blank cell`；Value vs Value 不同 → `values differ`；None vs None 不冲突并保留首个无值类型；冲突粘滞）；`BomRow.values`/渲染/派生/JSON 行为不变；无 schema/minor/命令 ID/i18n/前端/插件/依赖/新诊断码；`AGENTS.md` BOMROLLUP 句更新；测试：`bom_rollup_conflict_reason.rs`（435→564 行）新增 4 项、6 项旧测试按新标签更新；`bom_rollup_conflict_diagnostic.rs` 2 项按新标签更新；其它断言未动。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r221-bomrollupreasons.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 跨图纸 BOM 汇总的冲突诊断现在能区分原因：来源行**缺少该额外列**显示 `(column missing)`，来源行该列
  **为空白**显示 `(blank cell)`，两来源值不同仍显示 `(values differ)`；若多个无值来源行先于值出现，按
  首个无值行归类；无值来源之间不产生冲突（静默）；冲突格留空、数量/8 项上限与 `... (+N more)`、派生列
  与纸面/保存行为不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                      PASS
cargo test -p cad-app --lib bom_rollup --locked                    PASS 29 passed
cargo test -p cad-app --lib bom --locked                           PASS 52 passed
cargo test -p cad-app --lib --locked                               PASS 5313 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1595 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
python3 scripts/check-i18n.py                                      PASS 11081 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7463 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：Rust 其他 crate 全量（cad-domain/cad-db/cad-constraint/cad-connector-acadrust/cad-host 本轮无改动，沿用上一轮 403/608/72/712/744 基线）；`npm test`/`npm run build`（本轮无前端改动）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **35/100**；能力计数 226 → **227**）；`.ymodel` minor 保持 **97**；无 schema 变更。

边界：`missing or blank` 旧标签被 `column missing`/`blank cell` 取代（全仓 Rust/TS/TSX 无该文案消费者，仅历史验证文档保留旧文）；首个无值行类型保留策略（missing 先于 blank → `column missing`；blank 先于 missing → `blank cell`）为确定性约定并由测试钉住；`app_drawing_bom_rollup.rs` 435 行、`bom_rollup_conflict_reason.rs` 564 行、`bom_rollup_conflict_diagnostic.rs` 565 行；`argument-commands.ts` 999 行（未动）；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
