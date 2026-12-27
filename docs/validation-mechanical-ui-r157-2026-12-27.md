# 机械设计域 UI / 能力复刻第 157 轮验收（2026-12-27）

本轮 1 条 lane（`sheetformatpartial`，Rust 图纸：`SHEETFORMAT`/格式识别支持部分边框；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `af89f411b` | **`SHEETFORMAT` 支持边框不完整图纸**（lane `sheetformatpartial`，5 文件）：`app_drawing_sheet/sheet_format.rs`（352 行）`current_sheet_format`：完整 4 边框优先（`SheetFormat::ALL` 顺序第一个）；否则按每格式统计存在的模板边框线段（layer 0 paper LINE、`same_segment` 双向；20 条模板边框线两两不同、任一条边唯一标识格式）→ 匹配数最大且唯一 ≥1 返回；并列最大或 0 → None；视图框/标题栏/杂线不计；`SHEETFORMAT <A4..A0>`：None → `drawing.sheet_frame_missing` 零写入；`current == target` → `drawing.sheet_format_unchanged` 零写入且不修复缺边；否则删除匹配旧格式 14 条模板线的现有线（缺失跳过）、插入目标 14 条（order 0–13），标题文本按 `old_width = current.width()` 锚点匹配后移到目标锚点（`anchor_matches` 约束；r156 `sheet_size` 协同），自定义 layer0 paper 线、VIEW 层视图线/视口 clip 坐标保持；一步事务/一步 undo（恢复原不完整旧框与标题位置）；`SHEETFORMAT` 仍仅活动图纸；无 schema/minor/命令/前端/i18n 变化；旧拒绝夹具同步：`src/tests/drawing/sheet_format.rs` 原 A4 缺左边（3 条边框）断言 `sheet_frame_missing` 在新规则下不再是拒绝 → 改名 `sheetformat_refuses_a_sheet_without_a_standard_border_line`、夹具改为仅 A4 视图框底边+标题栏外底边 2 条非边框线（仍断言 `sheet_frame_missing`/零写入/2 条线，并新增 `current_sheet_format == None`），未放宽断言；新 `src/tests/drawing/sheet_format_partial.rs` 864 行 9 项（完整框回归；A3 删任一边/删 3 条留任一边/删 2 条 → 识别 A3；A3 缺边 → `SHEETFORMAT A2`/A4 成功：目标 14 线齐全/旧残留不重复/标题锚点移动/自定义与视图视口保持/一步 undo；缺边 + 同格式 → unchanged 不修复；无边/歧义（A3 顶边+A4 底边）→ None 拒绝；多完整框 ALL 顺序（A4+A3→A4、A2+A3→A3）；A3 缺底边 `sheet_width`=420 与 r156 协同）。 |
| `8e81a6787` | 主控修复：新测试 helper `(mut app, mut session, _)` unused mut → `(app, mut session, _)`（clippy）；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r157-sheetformatpartial.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 图纸边框缺 1–3 条边时，`SHEETFORMAT <格式>` 仍能识别旧格式并把图框/视图框/标题栏/标题文本迁移
  到目标格式（旧模板线缺失的跳过、目标写全 14 条；视图/视口/自定义线坐标保持）；无边或残留
  不同格式边框并列时仍拒绝并提示无标准图框；同格式命令保持不变（不修复缺边）；`cad_status.sheetFormat`
  同样从部分边框识别。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --lib drawing::sheet_format_partial --locked PASS 9 passed
cargo test -p cad-app --lib drawing::sheet_size_borders --locked  PASS 9 passed
cargo test -p cad-app --lib drawing --locked                      PASS 2372 passed
cargo test -p cad-app --lib sheet --locked                        PASS 86 passed
cargo test -p cad-app --lib --locked                              PASS 5030 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1555 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11006 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7368 files, limit 1000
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
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 168 → **169**）；`.ymodel` minor 保持
**97**。

边界：手绘线若精确等于某标准边框模板线段会被计入/识别（既有模板匹配启发式）；并列保守拒绝；
同格式缺边走 unchanged 不修复；多完整框并存只迁移 ALL 顺序第一个完整框（其它完整框线残留，既有
语义）；只剩底边或左边单条时 r156 `sheet_size` 仍整体回退 A4（有意语义）但 `current_sheet_format`
仍识别格式，SHEETFORMAT 用 `current.width()` 找旧标题锚点并迁移；`SHEETFORMAT` 仍仅活动图纸。
`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/
`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
