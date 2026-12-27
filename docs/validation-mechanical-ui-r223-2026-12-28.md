# 机械设计域 UI / 能力复刻第 223 轮验收（2026-12-28）

本轮 1 条 lane（`noteborder`，Rust + 前端：`DRAWNOTE` 增加可选 `BORDER` 矩形边框，语法/payload/host/面板/i18n/测试全链路；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `9765c57c3`） | **`DRAWNOTE [BORDER]`**（22 文件）：`drawtitle_argument.rs`（818→839 行）新增纯解析 `parse_drawnote_argument`；`DrawNoteInput` 加 `border: bool`（payload 文案更新）；`app_drawing_note.rs`（311 行）border=true 写 4 条纸面 LINE（draw_order 795、padding 1.0、估宽 chars×3.5×0.7、layer 0、Paper、z=0；顺序底/右/顶/左）；无 border 行为/文案逐字不变；border 文案追加 ` with a rectangular border (4 paper lines)`；同一事务/一步 undo；无 schema/minor/命令 ID；前端 `argument-bom-grammar.ts` 谓词接受首 `BORDER`、`note.ts` helper 末尾加可选 border、`NotePanel.tsx` 加边框复选框、新 i18n 键 `drawing.note.border`（11081→11082）、`ARGUMENT_COMMANDS` 326 不变；`AGENTS.md` DRAWNOTE 句；测试：cad-ui-core 2 项、cad-app 新 border 测试（几何/顺序/undo/redo/拒绝/保存重开）、前端新增/同步；旧测试同步（语法串含 `[BORDER]`、`DrawNoteInput` 加 `border:false`、NotePanel 调用扫描、i18n 总数 11082、`argument-bom`/`case-preserving` 追加用例）。 |
| 主控修复 | cad-ui-core 新测试 `"TWO  SPACES"` 期望按解析器实际（`rest.join(" ")` 折叠连续空白）改为 `"TWO SPACES"`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r223-noteborder.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 图纸注释可加矩形边框：命令行 `DRAWNOTE BORDER <x> <y> [LEADER <tx> <ty>] <text>`，或注释面板勾选
  “边框”后插入；边框为 4 条纸面线（与文字/引线同一撤销步骤），宽度按每字符 3.5×0.7 mm 估算、四周
  留 1 mm；不勾选框选/不写 `BORDER` 时与以前完全一致；`BORDER` 只在命令名后的第一个词生效（作为
  文本中的 `BORDER` 仍按普通文字处理）。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked        PASS
cargo test -p cad-ui-core --lib note --locked                       PASS 7 passed
cargo test -p cad-app --lib note --locked                           PASS 13 passed
cargo test -p cad-app --test drawing_note --locked                  PASS 2 passed
cargo test -p cad-app --lib --locked                                PASS 5327 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                            PASS 1597 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                          PASS
(cd apps/desktop-ui && npm test)                                    PASS 6739 passed / 0 failed（含 tsc；较上轮 +1）
(cd apps/desktop-ui && npm run build)                               PASS
python3 scripts/check-i18n.py                                       PASS 11082 keys, 2 catalogs
python3 scripts/check-file-size.py                                  PASS 7464 files, limit 1000
python3 scripts/check-file-naming.py                                PASS
python3 scripts/check-command-docs.py                               PASS 0 mismatches
python3 scripts/check-architecture.py                               PASS 42 packages
```

未运行：Rust 其他 crate 全量（本轮无改动，沿用上一轮 403/608/72/712/744 基线）；`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主，UI 面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、门禁与前端测试/构建；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **35/100**；能力计数 228 → **229**）；`.ymodel` minor 保持 **97**；无 schema 变更。

边界：`BORDER` 仅首 token 生效（首词为 `BORDER` 的文本无法用该语法直接表达）；估宽为声明值（每字符 0.7×3.5 mm，ASCII/CJK 同权，无字体度量，宽字形可能超出边框）；`LEADER` 后两 token 非数字仍拒绝（无文本回退，旧行为）；无 on-sheet 边界检查（与 note/leader 一致）；795 被 4 条边框共用（未来需避让）；`NotePanel` hint/invalid 旧文案未提边框（仅新增标签键）；`app_drawing_note.rs` 311 行、`drawtitle_argument.rs` 839 行、`note_arguments.rs` 244 行、`tests/drawing/note.rs` 561 行、`cad-app/tests/drawing_note.rs` 273 行、`note.ts` 32 行、`NotePanel.tsx` 85 行、`drawing-note.test.ts` 181 行、`argument-bom.test.ts` 430 行；`app_drawing_detail.rs` 998 行、`argument-commands.ts` 999 行未动；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
