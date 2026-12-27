# 机械设计域 UI / 能力复刻第 162 轮验收（2026-12-27）

本轮 1 条 lane（`sheetformatalreadyclean`，Rust 图纸：`SHEETFORMAT <同当前格式>` 清理/修复脏图纸且幂等；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `eb07d0448` | **`SHEETFORMAT <同当前格式>` 清理/修复脏图纸（幂等）**（lane `sheetformatalreadyclean`，7 文件）：`app_drawing_sheet/sheet_format.rs`（469 行）：`current == target` 时先判定“干净”：①layer 0 paper LINE 匹配 70 条标准模板线段的实体总数恰为 14 且目标 14 段各恰 1 条（缺边/重复/其它格式残留/多出不干净）；②每字段 `DrawingTitleField` 在 5 个格式宽度的标准锚点上的 Paper TEXT 集合为 0（允许缺字段）或恰 1 条且在目标锚点（重复/非目标标准锚点不干净；拖离锚点文本忽略）；干净 → 既有 `drawing.sheet_format_unchanged` 零写入早返回；不干净（同格式缺边/叠加/重复线/重复或错位标题/陈旧文本）→ 迁移：删 70 条模板匹配线、插入 target 14 条；**标题迁移源优先级**：旧锚点第一条 → 目标锚点第一条 → 任一标准锚点第一条（源存在→移动至目标锚点；仅位置变化记 `moved`/update；其余标准锚点文本删为陈旧）；源不存在且无任何标准锚点文本 → 不动；诊断 `drawing.sheet_format`（同格式清理显示 `A4 -> A4`、`0/N title text rows moved`，不再 unchanged）；一步事务/一步 undo（恢复叠加线/缺边/陈旧文本/原标题位置）；**幂等**（迁移后再执行同格式为 unchanged 零写入）；`current_sheet_format`/`sheet_size`/非 active sheet 未改；无 schema/minor/命令/前端/i18n 变化；旧测试同步：`sheet_format_overlap.rs`（unchanged 叠加 → `same_format_overlap_is_cleaned_to_one_target_frame`：objects=14、仅 14 条 A4、3 条 A4 标题、A3 标题清空；无源字段不动 → `a_field_without_old_anchor_source_moves_its_standard_anchor_text_to_the_target`）、`sheet_format_partial.rs`（缺边同格式 unchanged → `sheetformat_same_format_repairs_a_partial_frame_and_another_run_is_unchanged`：objects=14、`A3 -> A3`、再执行 unchanged、undo 恢复 13 线；多完整框 A3+A4 仅边框 + `SHEETFORMAT A4` 改为同格式清理）；`sheet_format.rs`/`sheet_size_borders.rs`/`sheet_numbers.rs`/`drawing_sheet.rs` 未改；新 `sheet_format_clean.rs` 944 行 6 项 + `sheet_format_clean_titles.rs` 367 行 5 项（干净单框 unchanged；叠加 current==target 清理+undo+幂等；缺边 current==target 补齐+幂等；重复模板线/重复标题去重；无源字段目标锚点文本保留/其它标准锚点文本移到目标；非模板线/视图/视口/拖离文本保留；多完整框 target 同格式清理/跨格式迁移）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r162-sheetformatalreadyclean.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 图纸边框缺边、叠着多套图框、模板线重复或标题文本重复/错位时，执行 `SHEETFORMAT <当前格式>`
  现在会清理/补齐为标准 14 条模板线并把每个标题字段归位到目标锚点（每字段至多 1 条）；图纸已经
  干净时仍提示“已是该格式”不改动；清理后再执行同格式保持“已是该格式”；清理可一步撤销。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --lib sheet_format_clean --locked           PASS 11 passed
cargo test -p cad-app --lib drawing::sheet_format --locked        PASS 42 passed
cargo test -p cad-app --lib drawing --locked                      PASS 2409 passed
cargo test -p cad-app --lib sheet --locked                        PASS 108 passed
cargo test -p cad-app --lib --locked                              PASS 5067 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1558 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11006 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7378 files, limit 1000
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
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 173 → **174**）；`.ymodel` minor 保持
**97**。

边界：干净判定按精确模板坐标（70 条模板线互异；模板坐标相同的手绘 layer0 paper 线会被计入）；
拖离标准锚点的标题文本不参与判定也不移动；源标题优先级 旧锚点→目标锚点→任一标准锚点第一条
（无源且无标准锚点文本则不动）；同格式清理诊断显示 `A4 -> A4` 非 unchanged；仅干净图纸发
`drawing.sheet_format_unchanged`；`current_sheet_format` 多完整框仍 ALL 顺序第一个；`SHEETFORMAT`
仍仅活动图纸；行为变化：r157 缺边同格式现在补齐、r158 同格式叠加现在清理。`plugins/ai-agent`
本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，
推送前必须先在 `yacr-ai-agent` 远端发布。
