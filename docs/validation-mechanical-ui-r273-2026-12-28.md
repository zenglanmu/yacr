# 机械设计域 UI / 能力复刻第 273 轮验收（2026-12-28）

本轮 2 条并行 lane：`notejustify`（`DRAWNOTE JUSTIFY LEFT|CENTER|RIGHT` 文本对齐 + Note 面板下拉）与 `sectionletter`（`SECTIONVIEW` 字母按整份文档递增 A/B…）；worktree 隔离、分别提交，主控合并、修复测试编译错误、fmt 并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `16a5f55ac` | **SECTIONVIEW 文档级字母递增**（5 文件）：`app_drawing_section.rs` 897→926 行 `next_section_letter`（全文档 `SECTION_` 层数 → A/B…Z，>25 `drawing.section_letter`）；标签 `SECTION <L>-<L>`/CUTMARK 字母；诊断 `two {letter} labels`；新 `section_letters.rs` 446 行 6 项；`tests/drawing/mod.rs` 746；`AGENTS.md`。 |
| `7556ebb23` | **DRAWNOTE JUSTIFY**（31 文件）：解析拆 `drawnote_argument.rs` 226 行，`drawtitle_argument.rs` 981→800；`app_drawing_note.rs` 389 行 `h_align` + 对齐边框左右；`note.ts` 69 行第 9 参数；`NotePanel` 105 行对齐下拉；`argument-bom-grammar.ts` 628 行；i18n +5 → **11120**；新测试 host 434 + ui-core 266 + 前端 133 行；旧测试补 `justify: None` 字段/总计 11120；`AGENTS.md`。 |
| 主控修复 | 新测试编译错误：`drawnote_justify.rs` `let right: f64`；`section_letters.rs` `(*...drawing).clone()`；`cargo fmt --all`；lane 验证文档追加主控验证节。 |
| 本轮验证 | 本文件 + 两条 lane 验证文档；本轮无截图（无布局/视觉大改，Note 面板下拉/标签行为为文本级验证）。 |

## 2. 本轮用户可见变化

- 注释（`DRAWNOTE`）现在可以设置文本对齐：`JUSTIFY LEFT`（默认，与旧行为完全相同）、`JUSTIFY CENTER`、`JUSTIFY RIGHT`。
  文本框（`BORDER`）会随对齐方式围绕插入点居中或靠右；旋转角度、引线、高度仍可任意组合；Note 面板新增“文本对齐”下拉。
- 剖视图标签按整份文档递增：第一张剖视为 `SECTION A-A`（父视图标记 `A`），同一文档第二张图纸的新剖视图为
  `SECTION B-B`（标记 `B`），不再重复 `A-A`；每张图纸仍最多一个剖视图，26 个字母用尽后明确拒绝不写入。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked       PASS
cargo test -p cad-app --lib drawnote --locked                      PASS 29 passed
cargo test -p cad-app --lib section --locked                       PASS 114 passed
cargo test -p cad-ui-core --lib note --locked                      PASS 19 passed
cargo test -p cad-app --lib --locked                               PASS 5556 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1641 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
(cd apps/desktop-ui && npm test)                                   PASS 6808 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11120 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7543 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：其他 crate 全量（沿用上一轮 clippy/各基线）；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；`cargo build -p app-linux`/宿主探针截图；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、前端测试/构建与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 278 → **280**：DRAWNOTE JUSTIFY 对齐 + SECTIONVIEW 文档级字母）；`.ymodel` minor 保持 **99**；无 schema 变更；i18n 11115 → **11120**。

边界：`JUSTIFY` 仅在 `HEIGHT`/`ANGLE` 所在的关键字位置生效（`DRAWNOTE 35 200 JUSTIFY ...` 现在解析为对齐关键字而不是旧文本；Note 面板 helper 自动给以 JUSTIFY 开头的文本加 `TEXT ` 前缀，手写命令行旧文本需显式 `TEXT`，与 HEIGHT/ANGLE 同款歧义边界）；`JUSTIFY` 非法值 `drawing.note_justify`，缺值/重复 `drawing.note_argument`；`JUSTIFY LEFT`/省略几何逐字相同；CENTER/RIGHT 只改 TEXT `h_align` 与 BORDER 左右（width 仍按字符数×h×0.7 估算），LEADER 起点/箭头不随对齐改变；`drawNoteCommand` 第 9 位置可选参数（旧 8 参兼容）；`drawtitle_argument.rs` 981→800、新 `drawnote_argument.rs` 226；`app_drawing_note.rs` 389；`SECTIONVIEW` 字母按全文档全部 `SECTION_` 层数计数（用户自建/删除 sheet 遗留的 `SECTION_` 层也会推进字母；旧档若有此类层，其原 sheet 旧行为已可能触发 `drawing.section_exists`）；26 字母 A-Z 用尽按 `drawing.section_letter` 拒绝且零写入；每 sheet 最多一个 section / 3+ viewport `section_limit` / 同 sheet 第二 section `section_exists` 优先级保持不变；`app_drawing_section.rs` **926 行**、`section_letters.rs` 446 行、`tests/drawing/mod.rs` 746 行；`mechanical-note-justify.test.ts` 133 行、`drawing-note.test.ts` 437、`argument-bom.test.ts` 525；未做 DOM/像素截图验证（Note 面板对齐下拉/新标签无截图）。
