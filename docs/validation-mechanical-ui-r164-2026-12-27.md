# 机械设计域 UI / 能力复刻第 164 轮验收（2026-12-27）

本轮 1 条 lane（`sheetformatall`，Rust 图纸 + 会话语法 + 前端命令行语法：`SHEETFORMAT <格式> ALL` 迁移/清理全部图纸；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `34a56ffaf` | **`SHEETFORMAT <格式> ALL` 迁移/清理全部图纸**（lane `sheetformatall`，11 文件）：新 payload `CommandPayload::SheetFormatAll(SheetFormat)`（`command_payload.rs` 保持 1000 行）；会话 `sheet_format_argument.rs`（87 行）：`SHEETFORMAT <fmt>` 既有 → `SheetFormat`；`<fmt> ALL`（`eq_ignore_ascii_case`）→ `SheetFormatAll`；错误文案含 `[ALL]`；`NEWSHEET`/`MAKEDRAWING` 仍仅单 token；host `sheet_format.rs`（722 行）：`SheetFormatAll` 遍历 `drawing.layouts()` 按 `LayoutId` 升序，每布局各自 `current_sheet_format`，`current != target || !sheet_format_is_clean(layout,target)` 才迁移/清理（r162 规则逐字复用：删该布局 70 条模板匹配 layer0 paper LINE、标题 旧锚点→目标锚点→任一标准锚点、插 target 14 条；视图/视口/自定义保持）；全部布局规划完成后单事务（一次 `next_transaction_id`、delete→update→insert、一次 commit、`scope.header()`）→ 一个 revision、一步 undo 恢复全部；任一布局无标准图框 → 写入前 `drawing.sheet_frame_missing`（消息 `SHEETFORMAT ALL: layout {id} has no standard frame; no layout was changed`）；空布局 → `drawing.no_sheet`；不读/不改 `session.active_space`（Model 活动也可、不切活动图纸）；全部干净已是目标 → `drawing.sheet_format_unchanged`（`SHEETFORMAT ALL: all {N} layout(s) are already {FMT}`）零写入；否则一条 `drawing.sheet_format` 汇总消息；objects = 新插入线 id（布局升序×template 顺序）+ moved 标题 id；单 token 行为逐字保留；无 schema/minor/命令 ID/新诊断码/i18n；前端 `argument-drawing-sheet-grammar.ts` `SHEETFORMAT` parse 接受 1 token 或 `<fmt> ALL`（大小写不敏感；`MAKEDRAWING`/`NEWSHEET` 仍仅 1 token）、`catalog.ts` 仅注释；`drawing-sheet-format.test.ts` 同步（`A4 X` 仍拒绝；新增 `A3 ALL`/`a3 all`/`A2 aLl`/`a0 ALL` 接受，`ALL`/`A3 ALL X`/`A3 ALL ALL`/`ALL A3`/`A4 ALLX` 拒绝；MAKEDRAWING/NEWSHEET 拒 `A3 ALL`/`ALL`）；cad-ui-core `sheet_format_arguments.rs` 267 行同步（`Ok((expected,false))` + ALL 解析/分派/拒绝）；cad-app 新 `sheet_format_all.rs` 893 行 5 项 + `sheet_format_all_context.rs` 224 行 4 项（两布局 A4+A3→A2+一步 undo/对象计数 34/诊断计数/自定义&层&Model 保持/活动不变；混合（干净跳过+缺边 A3 迁移+叠加 A4 清理，objects 31、migrated 2 of 3）；全干净 unchanged 幂等；某布局无框整拒（含 `layout 2` 子串、零写入）；同格式叠加清理+幂等+undo；单 token 仅活动图纸；Model 活动空间执行 ALL；空布局 `drawing.no_sheet`；MAKEDRAWING+NEWSHEET 双视口保持+undo）。 |
| `dffac9d81` | 主控修复：新测试 `session.active_space` move（`before_active` 改 `.clone()`，E0382 编译错）；clippy `redundant_closure`/`needless_borrows_for_generic_args`（`.ok_or_else(|| refuse())` → `.ok_or_else(refuse)`）；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r164-sheetformatall.md`；本轮无布局变化，未新增截图探针；`npm test`/`npm run build` 通过。 |

## 2. 本轮用户可见变化

- `SHEETFORMAT <格式> ALL`（命令行/前端语法接受）把文档里所有图纸迁移到目标格式并清理（各图纸按
  自身当前格式识别、干净且已是目标的跳过、缺边/叠加/陈旧标题按既有清理规则修复）；任一图纸无
  标准图框时整条命令拒绝且不改任何图纸；全部已是目标时提示已是目标；所有图纸改动一步撤销；不
  切换活动图纸（模型空间活动时也可执行）。单格式 `SHEETFORMAT <格式>` 仍只作用于活动图纸；图纸
  面板的格式下拉不变（仍单 token）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked      PASS
cargo test -p cad-app --lib sheet_format --locked                 PASS 55 passed
cargo test -p cad-ui-core --lib sheet_format --locked             PASS 9 passed
cargo test -p cad-app --lib --locked                              PASS 5080 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1561 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6569 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS（vite 构建成功）
python3 scripts/check-i18n.py                                     PASS 11006 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7380 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：`cargo build -p app-linux`/宿主探针截图（前端已构建，但未重建宿主、未做真实界面探针，UI 像素运行证据 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、Rust 8-crate clippy/fmt、库测试与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 175 → **176**）；`.ymodel` minor 保持 **97**。

边界：`ALL` 大小写不敏感；`NEWSHEET`/`MAKEDRAWING` 不接受 `ALL`；`SHEETFORMAT <fmt> ALL` 不要求活动空间为 Paper、不切换活动图纸；空布局 `drawing.no_sheet`；任一布局无标准图框整命令拒绝（零写入）；单事务/一步 undo；诊断一条汇总（`migrated M of N layout(s)`；同格式清理计入 migrated；全部干净 unchanged）；`SheetList.tsx` 面板仍只发单 token（仅活动图纸）；`command_id/ids.rs` 与 `argument_table.rs` 注释仍写 `SHEETFORMAT <A4|A3|A2|A1|A0>`（未同步的纯注释）；`command_payload.rs` 仍恰好 1000 行（后续追加需先压缩）。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
