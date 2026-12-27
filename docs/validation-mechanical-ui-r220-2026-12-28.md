# 机械设计域 UI / 能力复刻第 220 轮验收（2026-12-28）

本轮 1 条 lane（`tableexports`，Rust + 前端：新增 `MATLISTEXPORT <path.csv>`/`SHEETLISTEXPORT <path.csv>` 两个扩展命令，把材料清单/图纸清单按纸面表同列导出 CSV，并给 Drawing Tables 面板加导出按钮；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `6bbe3ae7d`） | **MATLISTEXPORT / SHEETLISTEXPORT**（42 文件）：新 cad-ui-core `matlist_export.rs`（131 行）/`sheetlist_export.rs`（133 行）；派生行共用 `cad_app::material_list_rows`/`sheet_list_rows`（`app_drawing_paper_tables.rs` 723 行）；扩展命令 ID 两个（`MatListExport`/`SheetListExport`；`extended.rs` 999 行、selectors、requires_work_mode；`app_dispatch.rs` 无路径 IPC 拒绝 `*.needs_path`）；`argument_table.rs`/`command_table/io.rs`/`argument_command.rs`；前端 `argument-drawing-sheet-grammar.ts`（45 行）、`catalog-mechanical.ts` 65 行、`command-text.ts` 359 行、`tables.ts` 101 行、`DrawingTablesPanel.tsx` 369 行；i18n 两目录 +2 键（11079→11081、label 930→932、digest 更新）；`AGENTS.md`、台账第 131 行；测试：cad-ui-core `table_list_exports.rs` 600 行 12 项、cad-app `table_list_exports.rs` 40 行 2 项、前端 `table-list-exports.test.ts` 150 行、既有精确列表/计数同步。 |
| 主控修复 | ① `material_drawing` 夹具补 `builder.insert_texture(TEXTURE_KEY, …)`（原先 `material.texture_unknown` 导致 4 个 MATLISTEXPORT 测试失败）；② 回退 `command-domains.ts` 的 mechanical 归属（lane 加入后触发 `agent-plugin.test.ts` 插件子模块 `command-ownership.ts` 镜像相等断言；本轮不改子模块）→ 两命令为共享基座；新测试改写为共享基座断言（各域准入、owner 为空）；③ 修正改写测试残留语法错误；④ `cargo fmt --all`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r220-tableexports.md`；本轮无布局变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- Drawing Tables 面板现有“导出 CSV”按钮（与焊件切割清单导出一致）：可把材料清单
  （MATERIAL/COLOR/TRANSPARENCY/TEXTURE 列）与图纸清单（SHEET/NAME/ENTITIES/FORMAT 列）导出为
  CSV；命令行也可用 `MATLISTEXPORT <path.csv>` / `SHEETLISTEXPORT <path.csv>`。输出为 RFC 4180
  CSV（逗号/引号/换行按规范转义、CRLF 行结束），内容与纸面表格同源同顺序；导出只写文件、不改图纸；
  无材料/无纸面布局、缺路径、非 `.csv`、无文件系统/写入失败都有明确拒绝信息；两命令可在任何应用域使用
  （共享基座）。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked       PASS
cargo test -p cad-ui-core --lib matlist --locked                    PASS 7 passed
cargo test -p cad-ui-core --lib sheetlist --locked                  PASS 7 passed
cargo test -p cad-ui-core --lib table_list --locked                 PASS 12 passed
cargo test -p cad-ui-core --lib weldcutlist --locked                PASS 7 passed
cargo test -p cad-ui-core --lib extended --locked                   PASS 8 passed
cargo test -p cad-app --lib extended --locked                       PASS 331 passed
cargo test -p cad-app --lib table_list_exports --locked             PASS 2 passed
cargo test -p cad-app --lib --locked                                PASS 5309 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                            PASS 1595 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                             PASS 403 passed
cargo test -p cad-db --lib --locked                                 PASS 608 passed
cargo test -p cad-constraint --lib --locked                         PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked                 PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1           PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                          PASS
(cd apps/desktop-ui && npm test)                                    PASS 6738 passed / 0 failed（含 tsc；较上轮 +5）
(cd apps/desktop-ui && npm run build)                               PASS
python3 scripts/check-i18n.py                                       PASS 11081 keys, 2 catalogs
python3 scripts/check-file-size.py                                  PASS 7463 files, limit 1000
python3 scripts/check-file-naming.py                                PASS
python3 scripts/check-command-docs.py                               PASS 0 mismatches
python3 scripts/check-architecture.py                               PASS 42 packages
```

未运行：`cargo build -p app-linux`/宿主探针截图（本轮未新增截图；前端已构建，未重建宿主，UI 面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、门禁与前端测试/构建；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮新增 2 个命令（新命令 ID 计数 33 → **35/100**；能力计数 224 → **226**）；`.ymodel` minor 保持 **97**；无 schema 变更。

边界：两命令按共享基座准入（`commandOwnerDomains` 空，各域可用；原计划归 mechanical 因插件子模块 `plugins/ai-agent/src/domains/command-ownership.ts` 镜像未同步而回退）；`SHEETLISTEXPORT` 的 FORMAT 列取 `current_sheet_format(...).token()`（夹具只覆盖无边框空串分支，非空 token 由既有测试覆盖）；`drawing.layouts()` 为 `BTreeMap<LayoutId, Layout>` 升序（与纸面表同源）；两导出按钮复用 `drawing.tables.export_path`/`export_invalid` 文案键；`extended.rs` 999 行、`app_drawing_paper_tables.rs` 723 行、`matlist_export.rs` 131 行、`sheetlist_export.rs` 133 行、`table_list_exports.rs` 600 行、`DrawingTablesPanel.tsx` 369 行、`tables.ts` 101 行、`table-list-exports.test.ts` 150 行；`argument-commands.ts` 999 行（未动）、`mechanical-hole.test.ts` 996 行；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
