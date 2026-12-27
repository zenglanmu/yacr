# 机械设计域 UI / 能力复刻第 202 轮验收（2026-12-27）

本轮 1 条 lane（`bomrollupreason`，Rust 图纸：`BOMROLLUP` 冲突诊断按格标注原因 `values differ` / `missing or blank`；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `f1a34b093`） | **BOMROLLUP 冲突原因标注**（lane `bomrollupreason`，6 文件）：`app_drawing_bom_rollup.rs`（387 行）：私有 `ConflictReason { ValuesDiffer, MissingOrBlank }`（label `"values differ"`/`"missing or blank"`）；`PartGroup.conflicts` → `BTreeMap<String, ConflictReason>`；冲突判定/粘滞/集合不变，仅首次插入分类：`(Some(a), Some(b)) if a != b` → values differ，其余（Some/None、None/Some）→ missing or blank；消息模板不变、列表项改 `PART/KEY (reason)`、仍 8 项上限 + `, ... (+N more)`（N=count−8，未列项不标原因）、count=总冲突数；`created` 文案/实体/行/顺序与诊断顺序不变；无 schema/minor/命令 ID/i18n/前端/插件/依赖/新诊断码；`AGENTS.md` BOMROLLUP 句补原因/上限/more；新测试 `bom_rollup_conflict_reason.rs` 435 行 9 项（values differ AL vs CU；missing main/blank 两项；首行缺失后行有值 → missing or blank；一致仅 created；全缺失/空白静默；3 冲突排序消息；9 冲突列 8 项带原因 + `(+1 more)`/总计数 9；冲突留空但 WEIGHT 一致+派生 10.00 仍渲染；诊断顺序 `[created, conflict]`）；旧 `bom_rollup_conflict_diagnostic.rs`（565 行）逐处断言同步（每项加原因后缀，旧断言未放宽）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r202-bomrollupreason.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 跨图纸汇总 BOM（`BOMROLLUP`）的“来源冲突”提示现在会说明每个冲突原因：来源行值不同显示
  `PART/COL (values differ)`，某来源行缺该列或为空白显示 `PART/COL (missing or blank)`；仍最多列 8 项、
  超出以 `... (+N more)` 计数；冲突格的留空与派生列计算/行数/表格外观不变。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                      PASS
cargo test -p cad-app --lib bom_rollup --locked                   PASS 25 passed
cargo test -p cad-app --lib bomrollup --locked                    PASS 27 passed
cargo test -p cad-app --lib rollup --locked                       PASS 29 passed
cargo test -p cad-app --test drawing_bom_rollup --locked          PASS 3 passed
cargo test -p cad-app --lib --locked                              PASS 5268 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1580 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11036 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7431 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 209 → **210**）；`.ymodel` minor 保持 **97**。

边界：`ConflictReason` 仅首次冲突时分类（粘滞冲突不重分类）；“missing or blank”合并了缺失与空白两种来源（不细分空白/缺列/首行缺失）；`(+N more)` 的隐藏项不标原因；冲突集合与旧实现逐格一致（分类不改判定）；消息前缀/结构未变但列表项格式变化（旧精确断言已同步）；无持久化/渲染字节变化；`app_drawing_bom_rollup.rs` 387 行；`command_payload.rs` 999 行、`command_id/extended.rs` 1000 行、`command_id/ids.rs` 998 行；`mechanical-hole.test.ts` 996 行；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
