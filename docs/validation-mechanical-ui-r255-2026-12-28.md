# 机械设计域 UI / 能力复刻第 255 轮验收（2026-12-28）

本轮 1 条 lane（`drawnoteangle`，Rust + 前端语法 + i18n 提示：`DRAWNOTE` 新增可选 `ANGLE <deg>` 文本旋转；worktree 隔离，完成后清理），主控合并、修复测试解构/fmt 并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `6c72abc21`） | **DRAWNOTE ANGLE**（14 文件）：`DrawNoteInput.angle: Option<f64>`；`draw_note` 校验有限并设 TEXT `rotation = deg.to_radians()`（只旋转文字，BORDER/LEADER 保持轴对齐）；`parse_drawnote_argument` 在 HEIGHT 后、文本前解析 `ANGLE <deg>`，错误码 `drawing.note_angle`；`drawtitle_argument.rs` 957 行；前端 `isDrawNoteArgument` 加 ANGLE（`argument-bom-grammar.ts` 596 行）；`argument-bom.test.ts` 486 行；新 `drawnote_angle.rs` 394 行 6 项；`note_arguments.rs` 531 行；`AGENTS.md`；i18n hint 文案更新（键数不变）。 |
| 主控修复 | `drawnote_angle.rs` BORDER 循环 zip 嵌套解构 → `for ((plain_entity, rotated_entity), (start, end))`；`cargo fmt --all`；lane 验证文档追加修正节。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r255-drawnoteangle.md`；本轮无布局 CSS 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 工程图注释命令支持旋转文字：`DRAWNOTE 35 200 ANGLE 30 文字`（或 `HEIGHT 5 ANGLE -45 文字`）会把注释文字按
  指定角度（度）旋转并写入图纸；角度可为任意有限值（负角/大角/0，0 等同未给），其余参数（边框、引线/箭头、
  高度、坐标）行为不变，边框与引线仍保持轴对齐纸面几何。命令行输入（含 `ANGLE` 关键字）在界面准入层同步
  接受；提示文案已说明该选项。非数字/NaN/无穷角度给出明确提示且不写入。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked       PASS
cargo test -p cad-app --lib drawnote_angle --locked                PASS 6 passed
cargo test -p cad-app --lib note --locked                          PASS 23 passed
cargo test -p cad-ui-core --lib note --locked                      PASS 11 passed
cargo test -p cad-app --lib --locked                               PASS 5477 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1614 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
(cd apps/desktop-ui && npm test)                                   PASS 6761 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11104 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7499 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：其他 crate 全量（本轮无改动，沿用上一轮 clippy/各基线）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与前端测试/构建；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控修正节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 258 → **259**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：ANGLE 固定顺序在 HEIGHT 后、文本前；`HEIGHT` 或 `ANGLE` 作为文本首词无法直接表达（与既有 HEIGHT 相同的歧义规则）；`ANGLE` 在 HEIGHT 之前时按固定顺序成为文本的一部分；只旋转 TEXT 本身，BORDER 边框（按未旋转估宽/高度）与 LEADER 箭头不旋转，可能视觉上文字越出边框；旋转角存 `deg.to_radians()` 不归一化（负角保留负弧度）；诊断消息不含角度（逐字不变）；前端 Note 面板未加角度输入（命令行 only，界面准入层接受 ANGLE）；`drawtitle_argument.rs` **957 行**（接近限）、`app_drawing_note.rs` 345 行、`drawnote_angle.rs` 394 行、`note_arguments.rs` 531 行、`argument-bom-grammar.ts` 596 行、`argument-bom.test.ts` 486 行；无渲染/像素验证。
