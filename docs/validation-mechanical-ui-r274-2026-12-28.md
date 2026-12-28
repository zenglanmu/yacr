# 机械设计域 UI / 能力复刻第 274 轮验收（2026-12-28）

本轮 2 条并行 lane：`notepad`（`DRAWNOTE PADDING <mm>` 边框内边距 + Note 面板/前端/解析）与 `detaildiag`（DETAILVIEW 创建诊断改用实际字母）；worktree 隔离、分别提交，主控合并、修复测试编译/旧假设/2 处 clippy、fmt 并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `6bdd53072` | **DRAWNOTE PADDING**（32 文件）：`drawnote_argument.rs` 266 行新增 `PADDING` 解析（0..=1000，缺省 1.0；`drawing.note_padding`/`drawing.note_argument`）；`app_drawing_note.rs` 409 行按 padding 计算边框四边（LEFT/CENTER/RIGHT 对齐组合）；`note.ts` 79 行第 10 可选参数；`NotePanel.tsx` 110 行内边距输入；`argument-bom-grammar.ts` 640 行；i18n +1 → **11121**；新测试 host 510 + ui-core 268 + 前端 133 行；旧测试补 `padding: None`/第 10 参/11121；`AGENTS.md`。 |
| `8d20bf0c6` | **DETAILVIEW 诊断字母**：`app_drawing_detail.rs` 817 行 4 处诊断 `A label` → `{letter} label`（首 A 不变、第二 B）；`detail_poly.rs` 1 处旧断言旧→新；`detail_letters.rs` 381 行追加诊断断言；`AGENTS.md` 补诊断字母。 |
| 主控修复 | 新测试编译：`drawnote_justify.rs` helper `padding: Option<f64>`/initializer/7 调用补 `None`；`note.rs` payload 文案断言补 `justify, padding`；clippy `manual_range_contains`（`app_drawing_note.rs`/`drawnote_argument.rs`）；`cargo fmt --all`；lane 验证文档追加主控验证节。 |
| 本轮验证 | 本文件 + 两条 lane 验证文档；本轮无截图（Note 面板输入/诊断为文本级验证）。 |

## 2. 本轮用户可见变化

- 注释边框（`BORDER`）新增可选内边距：`DRAWNOTE BORDER 35 200 PADDING 2 ...` 让边框与文字留出 2 mm；
  `PADDING 0` 使边框紧贴文字；缺省仍 1 mm（旧几何完全不变）；Note 面板新增“边框内边距（mm，可选）”输入，
  可与旋转、高度、文本对齐（LEFT/CENTER/RIGHT）任意组合。
- 同一图纸第二个局部视图（`DETAIL B`）的创建诊断不再错误写成 “A label”，而是按实际字母显示 “B label”；
  第一个局部视图的 `A label` 文案保持不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked       PASS
cargo test -p cad-app --lib drawnote --locked                      PASS 37 passed
cargo test -p cad-app --lib detail --locked                        PASS 117 passed
cargo test -p cad-ui-core --lib note --locked                      PASS 23 passed
cargo test -p cad-app --lib --locked                               PASS 5564 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1645 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
(cd apps/desktop-ui && npm test)                                   PASS 6815 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11121 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7546 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：其他 crate 全量（沿用上一轮 clippy/各基线）；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；`cargo build -p app-linux`/宿主探针截图；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、前端测试/构建与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 280 → **281**：DRAWNOTE PADDING；detail 诊断字母是修正）；`.ymodel` minor 保持 **99**；无 schema 变更；i18n 11120 → **11121**。

边界：`PADDING` 仅在 `HEIGHT`/`ANGLE`/`JUSTIFY` 所在关键字位置生效（`DRAWNOTE ... PADDING ...` 现在进入关键字形式；手写旧文本需 `TEXT` 前缀，Note 面板 helper 自动处理）；`PADDING` 缺省 1.0、`PADDING 1` 与缺省几何/诊断逐字相同、`PADDING 0` 贴边；非数/负/超 1000 → `drawing.note_padding`，缺值/重复 → `drawing.note_argument`；padding 仅影响 BORDER 的 left/right/bottom/top（width 仍按字符数×h×0.7 估算），不改变 TEXT 插入点、ANGLE 旋转中心、LEADER 起点/箭头、对象顺序/诊断；无 BORDER 时 padding 校验但无写入效果；`drawNoteCommand` 第 10 位置可选参数（旧 8/9 参兼容）；`DETAILVIEW` 诊断仅替换标签摘要 `A`→实际字母，首 detail `A label` 逐字保持，第二 detail `B label`，`drawing.detail_created` 诊断码/其余文案不变；`drawnote_argument.rs` **266 行**、`app_drawing_note.rs` 409、`note.ts` 79、`NotePanel.tsx` 110、`argument-bom-grammar.ts` 640、`app_drawing_detail.rs` 817、`detail_letters.rs` 381；`drawnote_justify_arguments.rs` 270、`note_arguments.rs` 842、`drawing-note.test.ts` 503、`argument-bom.test.ts` 541；未做 DOM/像素截图验证（Note 面板内边距输入无真实截图）。
