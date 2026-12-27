# 机械设计域 UI / 能力复刻第 166 轮验收（2026-12-27）

本轮 1 条 lane（`sheetlistformat`，Rust 图纸：`SHEETLIST` 静态表增加图纸格式列；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `0bcdcbbeb` | **`SHEETLIST` 增加 FORMAT 列**（lane `sheetlistformat`，5 文件）：`app_drawing_paper_tables.rs`（651 行）表头 `SHEET/NAME/ENTITIES/FORMAT`、列宽 `[15.0, 60.0, 20.0, 15.0]`（总宽 110mm）；每行 `[index+1, layout.name, layout_entities(layout.id).len(), format]`，`format = current_sheet_format(&drawing, layout.id).map(|f| f.token().to_string()).unwrap_or_default()`（r157 规则；无标准框 → 空字符串，按既有 `render_table` 仍写出空文本 AcDbText 单元格，与 BIMTABLE 空单元格一致）；模块文档更新；保持 order 910、layer 0、paper space、一事务/一步 undo、重跑只替换 910 band、`MAX_ROWS=24` 超限 `drawing.tables.cap`、`drawing.tables.no_sheets`；其它 4 张表不变；无 schema/minor/命令/前端/i18n/插件；旧断言同步：`weldcutlist.rs::sheetlist_writes_the_layout_index` 扩展查 `SHEET/NAME/ENTITIES/FORMAT/Sheet1/0`、1 个空 FORMAT TEXT 单元格、8 条线；`bimtable.rs` 未改；新 `src/tests/drawing/sheet_list_format.rs` 422 行 6 项（单 A4 坐标/线数/实体数/undo；A4+A3+空纸三图纸 FORMAT `"A4"/"A3"/""`；A3 缺底边仍 `"A3"`；无布局 `no_sheets`；24 布局成功/25 布局 `cap` 拒绝；重跑替换旧表坐标 `(116.2,31.2)`）。 |
| `5c5815f68` | 主控修复：`sheetlist_rerun_replaces_only_its_own_band` 第二表（anchor 20,30）FORMAT 文本坐标误写 `(106.2,31.2)` → `(116.2,31.2)`（第四列 x=20+1.2+15+60+20）；测试通过。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r166-sheetlistformat.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- `SHEETLIST <x> <y>` 生成的图纸索引表新增 **FORMAT** 列：每张图纸显示其识别出的图框格式
  （A4/A3/A2/A1/A0；边框不完整但可识别也显示；没有标准图框的图纸该格为空）。列宽 15mm，表格总宽
  110mm；其它列（序号/名称/实体数）与重跑/撤销/上限行为不变。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --lib sheet_list_format --locked            PASS 6 passed（修复后）
cargo test -p cad-app --lib sheet_list --locked                   PASS（修复后随 drawing 通过）
cargo test -p cad-app --lib drawing --locked                      PASS（修复后）
cargo test -p cad-app --lib --locked                              PASS 5086 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1561 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11008 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7382 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；
`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU /
物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的源码/合同/单元测试、clippy、fmt 与门禁；不能推广为真实 GPU、
真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 177 → **178**）；`.ymodel` minor 保持
**97**。

边界：FORMAT 列来自 r157 `current_sheet_format`（完整标准框优先 ALL 顺序、缺边唯一最大、否则空；
手绘线与模板坐标相同可能影响识别）；无标准框写出空文本单元格（非省略单元格）；表格宽度由 100mm
增至 110mm；`MAX_ROWS=24`/重跑/撤销/`no_sheets` 保持；`bimtable.rs` 等其它表测试未受影响。
`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/
`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
