# 机械设计域 UI / 能力复刻第 225 轮验收（2026-12-28）

本轮 1 条 lane（`revisiontableexport`，Rust + 前端：新增扩展命令 `REVISIONTABLEEXPORT <path.csv>`，把文档修订行按纸面 `REVISIONTABLE` 同列导出 CSV，并给 Drawing Tables 面板加导出按钮；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `331db3c86`） | **REVISIONTABLEEXPORT**（39 文件）：新 cad-ui-core `revisiontable_export.rs` 125 行；共享 `cad_app::revision_table_rows`（`app_drawing_paper_tables.rs` 736 行，纸面 handler 同源）；扩展命令 ID（`extended.rs` 998 行、selectors、Work-only、`app_dispatch.rs` 无路径拒绝 `revisiontableexport.needs_path`、ARGUMENT_SELECTORS/命令表/argument_command 分派）；CSV `REV,DESCRIPTION` 或 `REV,DESCRIPTION,DATE,APPROVED`（任一行有明细）；RFC 4180 复用 `push_record`；拒绝 `revisiontableexport.path`/`no_revisions`/`unsupported-runtime: revision-table-export`/`write_failed`；成功状态行与 `record_command`；不修改图纸；前端 `argument-drawing-sheet-grammar.ts`（47 行）、`catalog-mechanical.ts`（67 行）、`command-text.ts`（362 行）、`tables.ts`（116 行）、`DrawingTablesPanel.tsx`（379 行）、`catalog` 新行与 i18n 键 `draw.kind.revisiontableexport`（11082→11083、label 932→933、digest 更新）、`ARGUMENT_COMMANDS` 326→327、`helpers-host-names-a.ts`、`AGENTS.md`；测试：cad-ui-core `revision_table_export.rs` 360 行 7 项、cad-app `table_list_exports.rs` +1、前端 `revision-table-export.test.ts` 126 行 5 项、旧精确列表/计数/总数同步。 |
| 主控修复 | ① `revision_table_export.rs` `DatabaseId` 改从 `cad_domain` 导入（原误从 `cad_db`，编译失败）；② 两列表 CSV 断言补 `A,` 标签；③ `cargo fmt --all`（`session/mod.rs` 模块顺序、`tests_commands.rs`）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r225-revisiontableexport.md`；本轮无布局/命令 ID 之外的变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- Drawing Tables 面板新增“导出修订表”按钮；命令行可用 `REVISIONTABLEEXPORT <path.csv>`。输出 CSV 与纸面
  修订表列一致：普通时 `REV,DESCRIPTION`，任一行填写了日期/批准人时自动为 `REV,DESCRIPTION,DATE,APPROVED`
  （缺省空）；行序与文档修订行一致；RFC 4180 转义（逗号/引号/换行）；只写文件、不改图纸；无修订行、
  缺路径/非 `.csv`、无文件系统/写入失败都有明确拒绝；修订行先由 `REVISION` 添加。命令在任意应用域可用
  （共享基座）。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked       PASS
cargo test -p cad-ui-core --lib revision --locked                   PASS 25 passed
cargo test -p cad-ui-core --lib table_list --locked                 PASS 12 passed
cargo test -p cad-ui-core --lib extended --locked                   PASS 8 passed
cargo test -p cad-app --lib revision --locked                       PASS 95 passed
cargo test -p cad-app --lib table_list_exports --locked             PASS 3 passed
cargo test -p cad-app --lib extended --locked                       PASS 331 passed
cargo test -p cad-app --lib --locked                                PASS 5334 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                            PASS 1608 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                          PASS
(cd apps/desktop-ui && npm test)                                    PASS 6752 passed / 0 failed（含 tsc；较上轮 +5）
(cd apps/desktop-ui && npm run build)                               PASS
python3 scripts/check-i18n.py                                       PASS 11083 keys, 2 catalogs
python3 scripts/check-file-size.py                                  PASS 7470 files, limit 1000
python3 scripts/check-file-naming.py                                PASS
python3 scripts/check-command-docs.py                               PASS 0 mismatches
python3 scripts/check-architecture.py                               PASS 42 packages
```

未运行：Rust 其他 crate 全量（本轮无改动，沿用上一轮 403/608/72/712/744 基线）；`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主，UI 面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、门禁与前端测试/构建；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮新增 1 个命令（新命令 ID 计数 35 → **36/100**；能力计数 230 → **231**）；`.ymodel` minor 保持 **97**；无 schema 变更。

边界：`REVISIONTABLEEXPORT` 保持共享基座（`commandOwnerDomains` 空、各域准入；未改插件子模块 `command-ownership.ts`）；导出列随“任一行有 DATE/APPROVED 明细”整体切换为四列（与纸面表一致）；不带明细时日期/批准人不输出；行序 = `session.revisions`、不截断（上限由 `REVISION` 自身保证）；导出按钮复用 `drawing.tables.export_path`/`export_invalid` 文案键；`revision_table_export.rs` 125 行、`app_drawing_paper_tables.rs` 736 行、`extended.rs` 998 行、`revision_table_export.rs` 测试 360 行、`revision-table-export.test.ts` 126 行、`argument-drawing-sheet-grammar.ts` 47 行、`catalog-mechanical.ts` 67 行、`command-text.ts` 362 行、`tables.ts` 116 行、`DrawingTablesPanel.tsx` 379 行；`argument-commands.ts` 999 行、`app_drawing_detail.rs` 998 行未动；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
