# 机械设计域 UI / 能力复刻第 205 轮验收（2026-12-28）

本轮 1 条 lane（`truesuppression`，Rust 宿主：`FEATURESUPPRESS`/`FEATUREUNSUPPRESS` 真实几何重建（首个被抑制行前缀从基体重放）+ 显示隐藏 + undo/redo + 真实内核/假内核测试；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `0df1b00fa`） | **真实功能抑制几何重建**（lane `truesuppression`，7 文件）：`feature_suppress.rs`（277 行）：`rows_after` 仅 toggle 行标志；`base_order`/`first_suppressed` 计算；无 base 或 base 被抑制 → 显示-only 回退；非 base 首抑制 → 前缀行 `rebuild_feature_chain(edit=None, limit=None, session.generation)`；解除后无抑制且链有下游 → 全链重建，单行 base 链 → 显示-only；新 body 走 `solid_body(outcome.brep, self.solid_tessellator.as_deref())`；错误（无 modeler `Unsupported("unsupported-runtime: solid-modeler")` 等）前置零写入；发布后更新 target 行 value（同 FEATUREEDIT）并写行标志；`after_state.transparency = first_suppressed.is_some()? Explicit(0):ByLayer`；单事务 `update_entity`+显示状态 patch、`publish_candidate`；undo/redo 一步同时恢复几何与显示（`reconcile_suppression` 未改：undo ByLayer→flags false；redo Explicit0→该 target 所有行含 base suppressed）；诊断 code 不变、message 更新；`command_id/ids.rs` 2 行注释、`AGENTS.md` 描述同步；无 schema/minor/命令 ID/i18n/前端/插件/依赖/新诊断码；r192 `solid_feature_ops.rs` 3 项同步（抑制 cut 后 24000；undo/解除/重开恢复 24000−200π；其余不变）；新 `solid_feature_suppress_geometry.rs` 667 行 7 项（cut→24000 隐藏/解除 24000−200π；base+shell+cut 抑制 cut 7152、抑制 shell 24000、解除回 7152−50π；undo/redo 23371.68↔24000 与 flag；shell 链快照重开 7152→解除 7152−50π；双 cut 抑制1/2→24000、解除1→24000−200π 仍隐藏、解除2→24000−280π；base 显示-only、解除（有下游）全链 23371.68；无 modeler 非 base 拒绝零写入、base 显示-only 成功）；cad-app `feature_suppress.rs` 新增 4 项（FakeCutModeler 调用序列 1→累计 4；undo 无内核调用；无 modeler 零写入+base 回退；base 解除有下游全链），旧 2 项 base-only 未改。 |
| （fix 提交） | 主控修复：无 modeler 测试去掉 MassProp 断言（无 modeler 无法测量；保留 stored_brep/显示/历史/revision 零写入断言）；`const { assert!(SHELL_WALL < CUT_DEPTH, ...) }` 修 clippy `assertions_on_constants`；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r205-truesuppression.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 特征抑制现在会真正重算几何：在特征历史里抑制某一行（非 base）后，实体体按该行之前的特征链
  从真实内核重建（该行及其下游行不再参与），同时目标体保持隐藏；解除抑制后按剩余被抑制行的前缀
  重建或恢复完整链并显示；两条切除先后抑制/解除时按“首个被抑制行”逐步重建；base 行的抑制保持
  原有“仅隐藏不重建”的兼容行为；没有可用内核时，非 base 抑制会明确拒绝且不修改文档；撤销/重做
  一步恢复几何、显示与历史行标志；重开快照保留抑制状态并可在重开后解除恢复。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-cli-tools --all-targets --locked   PASS
cargo test -p cad-cli-tools --test solid_feature_suppress_geometry --locked PASS 7 passed
cargo test -p cad-cli-tools --test solid_feature_ops --locked    PASS 8 passed
cargo test -p cad-cli-tools --test solid_feature_edit_shell --locked PASS 7 passed
cargo test -p cad-cli-tools --test solid_feature_edit_cut --locked PASS 5 passed
cargo test -p cad-app --lib feature_suppress --locked             PASS 6 passed
cargo test -p cad-app --lib feature --locked                      PASS 40 passed
cargo test -p cad-app --lib --locked                              PASS 5280 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1580 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11036 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7434 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的真实 solidcore/假内核测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 212 → **213**）；`.ymodel` minor 保持 **97**。

边界：`FEATURESUPPRESS` 语义为“抑制首个被抑制行及其下游（前缀重建）+ 目标体隐藏”；base 行抑制/单行 base 链解除保持**显示-only**（不重建）；redo 后 `reconcile_suppression` 按整 target 透明度把 base 也置 suppressed（既有语义），此时再解除其它行会因 `first_suppressed == base_order` 走显示-only 且仍隐藏，需解除 base（链有下游会重放全链）；无 modeler 时非 base 抑制按 `Unsupported("unsupported-runtime: solid-modeler")` 拒绝零写入（base-only 显示路径仍可用）；`rebuild_feature_chain` 的依赖链仍限于 extrude/boolean-cut/shell 子集（不支持 revolve/loft base 重建，这类 target 走显示-only 回退）；抑制行 value 由重建结果回写（同 FEATUREEDIT）；真实内核测试为同进程 `snapshot/install`（非跨进程 `.ymodel` 文件往返）；`feature_suppress.rs` 277 行、`solid_feature_suppress_geometry.rs` 667 行；`command_payload.rs` 999 行、`command_id/extended.rs` 1000 行、`command_id/ids.rs` 998 行、`app_drawing_detail.rs` 995 行、`mechanical-hole.test.ts` 996 行；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
