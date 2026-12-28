# 机械设计域 UI / 能力复刻第 233 轮验收（2026-12-28）

本轮 1 条 lane（`noteheight`，Rust + 前端 + i18n：`DRAWNOTE` 增加 `HEIGHT <mm>` 文字高度选项与 NotePanel 输入；worktree 隔离，完成后清理），主控合并、验证并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `0abe50412`） | **DRAWNOTE HEIGHT**（23 文件，+780/-56）：`DrawNoteInput.height: Option<f64>`（None=3.5）；`draw_note` 校验 finite `0<h<=1000`（`drawing.note_height`）并用 h 设置 TEXT 高度、边框宽 `chars*h*0.7`/top `y+h+1`（leader/箭头 3.0mm 不变）；诊断按实际高度（默认仍 `3.5 mm`）；`parse_drawnote_argument` 在 LEADER 后/文本前解析可选 `HEIGHT <mm>`；`note.ts` `drawNoteCommand(..., height='')`；`NotePanel` 高度输入 + `drawing.note_panel.height` 键 + invalid 文案；语法镜像 `isDrawNoteArgument`；i18n 11090→11091；新测试：cad-ui-core 2 项、cad-app 4 项、前端矩阵/panel/总键同步；`AGENTS.md` DRAWNOTE 句。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r233-noteheight.md`；本轮无截图探针（静态纸张几何由测试钉住）。 |

## 2. 本轮用户可见变化

- 工程图注释（DRAWNOTE）现在可指定文字高度（毫米）：命令行 `DRAWNOTE [BORDER] x y [LEADER <tx> <ty>] [HEIGHT <mm>] <text>`，
  “注释”面板新增“文字高度（毫米，可选）”输入（留空=默认 3.5 mm）；文字实体高度用该值，带边框时
  边框宽与上边随高度缩放；引线与箭头长度不变；默认不填时几何与提示和以前完全一致。
- 非法高度（≤0、>1000、非数）会给出明确提示并拒绝写入（不产生实体/撤销步）。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked        PASS
cargo test -p cad-ui-core --lib note --locked                       PASS 9 passed
cargo test -p cad-app --lib note --locked                           PASS 17 passed
cargo test -p cad-app --lib --locked                                PASS 5382 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                            PASS 1611 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                          PASS
(cd apps/desktop-ui && npm test)                                    PASS 6757 passed / 0 failed（含 tsc；较上轮 +2）
(cd apps/desktop-ui && npm run build)                               PASS
python3 scripts/check-i18n.py                                       PASS 11091 keys, 2 catalogs
python3 scripts/check-file-size.py                                  PASS 7482 files, limit 1000
python3 scripts/check-file-naming.py                                PASS
python3 scripts/check-command-docs.py                               PASS 0 mismatches
python3 scripts/check-architecture.py                               PASS 42 packages
```

未运行：Rust 其他 crate 全量（本轮无改动，沿用上一轮 403/608/72/712/744 等基线）；`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主，UI 观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与前端测试/构建；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 238 → **239**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：`HEIGHT` 关键字只在坐标/LEADER 后、文本前生效（首词 HEIGHT 必须跟合法数值，文本以 HEIGHT 开头无法直接表达）；边框宽度仍为声明式估计（无字体度量）；诊断高度用 f64 默认显示（3.5→`3.5`、5.0→`5`）；无 on-sheet 越界检查；`app_drawing_note.rs` 326 行、`drawtitle_argument.rs` 880 行、`note.rs` 805 行、`note_arguments.rs` 383 行、`note.ts` 42 行、`NotePanel.tsx` 90 行、`drawing-note.test.ts` 236 行、`argument-bom.test.ts` 457 行；`app_drawing_detail.rs` 998 行、`argument-commands.ts` 999 行、`mechanical-help-center.test.ts` 989 行、`mechanical-hole.test.ts` 992 行未动；无渲染/像素验证。子模块：`plugins/ai-agent` 本地 10 个提交已推到 GitHub（`8adc046..b70ad82 main -> main`，`origin/main` 同步），`plugins/tch` `42baabe` 已与 `origin/main` 同步；`.githooks/pre-push` + `scripts/pre-push-submodules.py` 已安装（`core.hooksPath=.githooks`），`test-pre-push-submodules.py` 7 项 OK，pre-push dry-run 对当前 HEAD 通过（两个子模块 gitlink 均已可达）。
