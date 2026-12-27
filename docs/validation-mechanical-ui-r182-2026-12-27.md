# 机械设计域 UI / 能力复刻第 182 轮验收（2026-12-27）

本轮 1 条 lane（`rollupconflictdiag`，纯 Rust 图纸：`BOMROLLUP` 额外列来源不一致时新增 `drawing.bom_rollup_conflict` 诊断；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `9627ecf8a` | **`BOMROLLUP` 冲突诊断**（lane `rollupconflictdiag`，6 文件）：`app_drawing_bom_rollup.rs`：聚合结构 `PartGroup.values: BTreeMap<String, Option<String>>` + `conflicts: BTreeSet<String>`；只比较当前 `session.bom_columns` 列键；`trim()` 非空为有效值否则 None；首行记约定值（不冲突），后续行逐键比较：相等保持、不等（不同值/Some vs None）→ 冲突、value 移除且粘滞；全体缺失/空白不写值无冲突；数量/派生渲染不变；`drawing.bom_rollup_created` 首条文案逐字不变；冲突非空时追加恰一条 `drawing.bom_rollup_conflict`（`BOMROLLUP: {count} extra-column cell(s) left blank because source rows disagree: {list}`；`PART/KEY` 排序、最多 8 项、超出 `, ... (+N more)`）；无冲突仍 1 条诊断；无 schema/minor/命令 ID/i18n/前端/插件/依赖；新 `bom_rollup_conflict_diagnostic.rs` 535 行 11 项（一致/不同/缺失空白/trim/3 来源粘滞/多零件多列排序+截断/全空白静默/派生与数量不变/重跑刷新/JSON 不持久冲突 key）+ `tests/drawing_bom_rollup.rs` 保存/重开冲突留空用例；既有测试无需改（仅 `.find/.any` created）；`AGENTS.md` BOMROLLUP 句同步。 |
| `cca6f247a` | 主控修复：`cargo fmt --all`（长 format 行、测试格式）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r182-rollupconflictdiag.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 跨图纸 BOM 汇总（`BOMROLLUP`）在额外列来源不一致（值不同，或某些来源缺失/空白）时单元格照旧留空，
  现在命令结果会追加明确提示：哪些零件的哪些额外列因来源不一致留空（按零件/列排序，最多列 8 项，
  其余以 `... (+N more)` 摘要）；一致值（含 trim 后相同）仍正常汇总，全体来源都无值的列不提示。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --lib bom_rollup --locked                   PASS 16 passed
cargo test -p cad-app --test drawing_bom_rollup --locked          PASS 3 passed
cargo test -p cad-app --lib --locked                              PASS 5155 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1576 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11024 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7404 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的源码/合同/单元测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 191 → **192**）；`.ymodel` minor 保持 **97**。

边界：冲突诊断不区分“不同值/缺失/空白”原因；诊断列表最多 8 项+摘要；`drawing.bom_rollup_created` 的 `extra column(s) rolled up` 计数仍为文档列总数（未改，以免破坏旧断言）；冲突时单元格留空与 `values` 不持久化冲突键的行为不变；删除列的休眠行值不参与比较；冲突诊断消息为英文（Rust 诊断，不走 UI i18n）；既有 4 个场景现在多出 conflict 诊断（旧断言仅查找 created、不校验 len）。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
