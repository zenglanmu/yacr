# 机械设计域 UI / 能力复刻第 260 轮验收（2026-12-28）

本轮 1 条 lane（`notekeywordorder`，Rust + 前端语法 + i18n hint：`DRAWNOTE` 的 `HEIGHT`/`ANGLE` 改为任意顺序、各至多一次；worktree 隔离，完成后清理），主控合并、修 clippy 与循环终止 bug 并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `081c01b75`） | **DRAWNOTE 关键字任意顺序**（10 文件）：`drawtitle_argument.rs` 957→970 行循环解析 HEIGHT/ANGLE 任意顺序、各至多一次；重复按 `drawing.note_argument ... at most once each` 拒绝；缺值/非法保持 `drawing.note_height`/`drawing.note_angle`；固定顺序行为逐字不变；前端 `argument-bom-grammar.ts` 596→609 行同规则；`note_arguments.rs` 685 行 +2 测试；`drawnote_angle.rs` 816 行新增两顺序等价测试；前端 `argument-bom.test.ts` 505 行（ADMITTED +7/REFUSED +12）；i18n hint 文案更新（键数不变）；`AGENTS.md`。 |
| 主控修复 | clippy `while_let_loop`：循环改 `while let Some(first) = note_words.first()`，并补回非关键字分支 `break`（首次改写漏 break 导致纯文本解析死循环，测试挂起，已终止进程并修复）；`cargo fmt --all`；lane 验证文档追加修正节。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r260-notekeywordorder.md`；本轮无布局 CSS 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 命令行写注释时 `HEIGHT <mm>` 与 `ANGLE <deg>` 可以任意顺序给出（各自至多一次），例如
  `DRAWNOTE 35 200 ANGLE 30 HEIGHT 5 SEE DETAIL` 与 `DRAWNOTE 35 200 HEIGHT 5 ANGLE 30 SEE DETAIL`
  写出完全相同的注释文字（旋转 30°、字高 5）与旋转边框；重复写两个 HEIGHT 或两个 ANGLE 会给出明确提示
  且不写入；缺值/非数字/非有限角度或高度仍按原有错误提示；固定的旧顺序完全兼容。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked       PASS
cargo test -p cad-app --lib drawnote --locked                      PASS 23 passed
cargo test -p cad-ui-core --lib note --locked                      PASS 13 passed
cargo test -p cad-app --lib --locked                               PASS 5483 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1616 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
(cd apps/desktop-ui && npm test)                                   PASS 6763 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11105 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7500 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：其他 crate 全量（本轮无改动，沿用上一轮 clippy/各基线）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与前端测试/构建；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控修正节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 262 → **263**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：关键字只识别位于坐标/LEADER 之后、文本首个非关键字词之前；文本中的 HEIGHT/ANGLE 保持文本；文本以 HEIGHT/ANGLE 开头仍无法直接表达（与旧歧义一致）；重复关键字错误使用 `drawing.note_argument`（无新错误码），缺值/非法优先按首个未记录关键字原错误码；前端语法对 `HEIGHT HEIGHT`/`ANGLE ANGLE` 返回 false（`command.unsupported`），宿主则报 `drawing.note_height`/`drawing.note_angle`（两端均拒绝，层级不同，与旧行为一致）；`drawtitle_argument.rs` 970 行（接近 1000）、`argument-bom-grammar.ts` 609 行、`note_arguments.rs` 685 行、`drawnote_angle.rs` 816 行；无渲染/像素验证。
