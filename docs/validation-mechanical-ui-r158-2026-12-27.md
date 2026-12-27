# 机械设计域 UI / 能力复刻第 158 轮验收（2026-12-27）

本轮 1 条 lane（`sheetformatcleanup`，Rust 图纸：`SHEETFORMAT` 清除所有标准图框模板线与陈旧标题文本；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `aa8f45ea8` | **`SHEETFORMAT` 清除所有标准图框模板线与陈旧标题文本**（lane `sheetformatcleanup`，4 文件）：`app_drawing_sheet/sheet_format.rs`（387 行）：迁移时线删除收集 `SheetFormat::ALL` 全部 5 格式 `template_lines`（70 条）·删除 layer 0 paper-space LINE 中 `same_segment` 匹配任一者的所有实体（单框行为同旧；多框/残缺框/target 已有线全清；非模板自定义线、其它图层、Model 空间线保留）；标题文本逐 field（Title/Sheet/Scale）：源 = 旧锚点（`old_width = current.width()`）第一个 Paper TEXT；源存在 → 移动到 `anchor_on(new_width)`，并删除除源外在任一标准格式锚点（5 个 `format.width()`）的所有 Paper TEXT（目标锚点陈旧文本、其它格式/重复文本）；源不存在 → 字段完全不动（不移动/不删除/不发明）；拖离标准锚点的文本不动；`current == target` unchanged 早返回保持（叠加框不清理，已测）；`current_sheet_format`/r157 缺边识别/`sheet_size`/`view_region` 未改；诊断 `drawing.sheet_format` 消息/计数（inserted 14、moved n）未改（被删陈旧文本不计入 message）；无 schema/minor/命令/前端/i18n 变化；旧断言无需同步；新 `src/tests/drawing/sheet_format_overlap.rs` 967 行 10 项（单框回归+undo、A4+A3 叠加→A3（14 条 A3 无重复、标题取 A4 源、undo 恢复 28 线+6 文本）、A4+A3→A2、A3+A4 顺序→A3、叠加且 current==target unchanged 保留 28 线、A4 完整+A3 顶边→A3、无源字段不动、源存在+目标/其它标准锚点陈旧文本删除、非模板线/其它层/Model 线/偏离锚点文本保留、MAKEDRAWING 视口与默认标题迁移）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r158-sheetformatcleanup.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 图纸上叠着多套标准图框（复制/手工/旧遗留）时，执行 `SHEETFORMAT <格式>` 会把所有旧标准图框
  模板线和“标准锚点”上的陈旧标题文本清掉再写入目标图框（只留下目标 14 条模板线、每字段一条标题
  文本）；非模板自定义线、其它图层/模型空间实体、用户拖离锚点的文本保留；当前格式与目标相同的
  情况仍提示“已是该格式”且不改动图纸（叠加框不清理）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --lib drawing::sheet_format_overlap --locked PASS 10 passed
cargo test -p cad-app --lib drawing::sheet_format_partial --locked PASS 9 passed
cargo test -p cad-app --lib drawing --locked                      PASS 2382 passed
cargo test -p cad-app --lib sheet --locked                        PASS 96 passed
cargo test -p cad-app --lib --locked                              PASS 5040 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1555 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11006 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7369 files, limit 1000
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
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 169 → **170**）；`.ymodel` minor 保持
**97**。

边界：unchanged 分支（current==target）不清理叠加框/陈旧文本；无源字段保留其它标准锚点手工文本
（可能不在目标锚点）；与 70 条模板坐标相同的手绘 layer 0 paper 线会被视为模板线删除（既有精确
匹配边界）；标题文本匹配不限图层（沿用既有锚点识别）；被删陈旧文本不计入诊断 message 计数；
多完整框并存时 current 仍按 `SheetFormat::ALL` 顺序第一个（r157 语义）。`plugins/ai-agent` 本地
提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，
推送前必须先在 `yacr-ai-agent` 远端发布。
