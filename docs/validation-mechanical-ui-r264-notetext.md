# 机械设计域能力复刻第 264 轮 lane 记录（`notetext`，2026-12-28）

分支 `solidworks/r264-notetext`（基于 main `f062d75d7`，含前 263 轮全部工作）。
本文件是子智能体 lane 的实现与测试设计记录；**本轮 lane 未运行任何 cargo / npm / tsc /
门禁 / 截图命令，所有验证均为 NOT RUN**，由主控在工作树运行后回填结果。

## 1. 目标与行为（读源码确认）

`DRAWNOTE` 新增可选 `TEXT` 字面量前缀：语法
`DRAWNOTE [BORDER] x y [LEADER <tx> <ty>] ([HEIGHT <mm>] [ANGLE <deg>] 任意顺序各至多一次) [TEXT] <text>`。

- 解析顺序（`drawtitle_argument.rs::parse_drawnote_argument`）：`BORDER` → `x y` →
  可选 `LEADER <tx> <ty>` → 既有 `while let` 循环解析 `HEIGHT`/`ANGLE`（任意顺序、各至多一次、
  大小写不敏感）→ **新增**：若余下 token 的首个词大小写不敏感等于 `TEXT`，消耗该词，
  **其余全部 token 按原样以空格连接为文本**。
- 因此文本可安全以 `HEIGHT`/`ANGLE`/`TEXT` 开头：`35 200 TEXT HEIGHT 5` → 文本
  `HEIGHT 5`（height 未给）；`35 200 HEIGHT 5 ANGLE 30 TEXT ANGLE 2 NOTE` → 文本
  `ANGLE 2 NOTE`、height 5、angle 30、rotation 30°（未归一化）；`35 200 TEXT TEXT foo`
  → 文本 `TEXT foo`；`35 200 HEIGHT 5 TEXT TEXT` → 文本 `TEXT`、height 5。
- `TEXT` 只在关键字解析循环结束后的首个位置被识别；`HEIGHT`/`ANGLE` 解析前的
  `TEXT`（如 `35 200 TEXT HEIGHT 5`）使循环立即在 `TEXT` 处停止，随后 `TEXT` 被消耗，
  余下 `HEIGHT 5` 成为字面文本（`TEXT` 后不再解析 `HEIGHT`/`ANGLE`）。
- 文本内部（非首个 token）的 `TEXT` 不特殊：`35 200 TEXT NOTE TEXT HEIGHT 5` → 文本
  `NOTE TEXT HEIGHT 5`；`NOTE HEIGHT 5` 无 `TEXT` 仍为旧文本。
- `TEXT` 后无文本（`35 200 TEXT`、`35 200 HEIGHT 5 TEXT`、`35 200 ANGLE 30 TEXT`、
  `BORDER 35 200 LEADER 80 220 TEXT`）→ `drawing.note_empty`（沿用原空文本检查）。
- 不写 `TEXT` 时旧解析、`HEIGHT`/`ANGLE` 开头文本进入关键字形式的歧义（`35 200 HEIGHT 5`
  仍按 height 解析后文本空 → `drawing.note_empty`）、错误码与错误消息逐字不变；
  `drawing.note_argument` 语法错误串保持旧样（不含 `[TEXT]`），仅在文档注释中说明。
- 无新命令 ID / 参数 / payload 字段 / schema / `.ymodel` minor / 持久化 / 插件 / 依赖 /
  新 i18n 键（总数保持 **11106**）。
- 前端 helper `drawNoteCommand`：文本首词（`text.trim()` 后）匹配
  `/^(?:height|angle|text)(?:\s|$)/i` 时在文本前加 `TEXT ` 字面量前缀；其余文本输出逐字保持旧样。
  - `('HEIGHT 5')` → `DRAWNOTE 35 200 TEXT HEIGHT 5`
  - `('ANGLE 30')` → `DRAWNOTE 35 200 TEXT ANGLE 30`
  - `('TEXT HELLO')` → `DRAWNOTE 35 200 TEXT TEXT HELLO`（宿主解析为文本 `TEXT HELLO`）
  - 带 `HEIGHT 5`/`ANGLE 30` 选项与文本 `HEIGHT 5` → `DRAWNOTE 35 200 HEIGHT 5 ANGLE 30 TEXT HEIGHT 5`
  - 普通 `'SEE DETAIL'`、`'NOTE'` 等旧输出逐字不变；空文本 / >256 / 控制字符仍 `null`；
    首词 `HEIGHT`/`ANGLE`/`TEXT` 大小写均可触发前缀，`HEIGHT5` 不触发。
- 前端准入 `isDrawNoteArgument`（`argument-bom-grammar.ts`）：关键字循环后若余下首个 token
  为 `TEXT`（`toUpperCase`），消耗它并要求其后仍有 token（否则 `false`）；否则按旧规则要求
  非空文本。`TEXT` 后文本可含任意词（含 `HEIGHT`/`ANGLE`/`TEXT`）；旧矩阵保持。

## 2. 实现位置

- `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs`（967→**984**）：
  `drawnote_argument` 与 `parse_drawnote_argument` 文档注释更新（语法含 `[TEXT]`、字面量
  语义与旧歧义保持）；关键字循环结束后新增 `note_words` 首词 `TEXT`（忽略大小写）消耗逻辑
  （`&note_words[1..]`，否则原 slice）；空文本检查、错误串、`DrawNoteInput` 构造原样。
- `apps/desktop-ui/src/domains/drawing/note.ts`（54→**61**）：头部注释补 `TEXT` 说明；
  新增 `const literal = /^(?:height|angle|text)(?:\s|$)/i.test(note) ? 'TEXT ' : '';`；
  无 leader 与有 leader 两条返回模板在 `${heightPart}${anglePart} ` 与 `${note}` 之间插入 `${literal}`。
- `apps/desktop-ui/src/commands/argument-bom-grammar.ts`（609→**614**）：`isDrawNoteArgument`
  文档注释更新；关键字循环后新增 `if (rest[noteStart]?.toUpperCase() === 'TEXT') noteStart += 1;`。
- i18n（两文件仅更新既有 `drawing.note_panel.hint`，键数保持 **11106**）：
  - zh：补“以 `HEIGHT`、`ANGLE` 或 `TEXT` 开头的文本会自动加 `TEXT ` 字面量前缀，命令行写
    `TEXT <text>` 后余下全部内容按字面文本解析”；
  - en：补“a note beginning with `HEIGHT`, `ANGLE` or `TEXT` gets an automatic `TEXT `
    literal prefix, and `TEXT <text>` makes the rest literal”。
  - `drawing.note_panel.invalid` 未改；未触发旧词扫描（无 `only ... LINE/CIRCLE`、无
    `仅/只 ... 直线|圆`、无 `镜像/偏移 ... 不支持` 形状）。
- `AGENTS.md`（582 行，仅替换既有 DRAWNOTE 句中片段）：语法句加 `[TEXT]`；歧义句替换为
  `TEXT` 字面量前缀规则（`TEXT` 后空 → `drawing.note_empty`、`TEXT TEXT foo` → `TEXT foo`、
  `TEXT` 仅可在关键字之后/文本之前、无 `TEXT` 旧行为逐字不变、Note 面板 helper 自动前缀）。

## 3. 改动文件（行数）

| 文件 | 行数 | 改动 |
|---|---|---|
| `crates/cad-app/src/app_drawing_note.rs` | 361→363 | 仅 `draw_note` 文档注释：语法加 `[TEXT]`，说明 `TEXT` 已在解析期消耗、`input.text` 即字面文本；行为不变。
| `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs` | 967→984 | `parse_drawnote_argument` 消耗可选 `TEXT` 首词，余下为字面文本；文档注释。
| `crates/cad-ui-core/src/session/tests/tests_commands/note_arguments.rs` | 685→809 | 新增 2 个测试（见 §5）。
| `crates/cad-app/src/tests/drawing/drawnote_angle.rs` | 830→888 | 新增 `text_marker_allows_keyword_leading_notes`（见 §5）。
| `apps/desktop-ui/src/domains/drawing/note.ts` | 54→61 | `TEXT ` 前缀条件与两条返回模板；注释。
| `apps/desktop-ui/src/commands/argument-bom-grammar.ts` | 609→614 | `isDrawNoteArgument` 识别可选 `TEXT` 前缀；注释。
| `apps/desktop-ui/test/drawing-note.test.ts` | 311→349 | 新增 helper 前缀测试（见 §5）。
| `apps/desktop-ui/test/argument-bom.test.ts` | 505→515 | 旧 `drawnote border 10 20 Text` 条目更新；ADMITTED +5；REFUSED +5（见 §4）。
| `crates/cad-ui-core/i18n/zh-CN.json` | — | 仅更新既有 `drawing.note_panel.hint`；键数 11106 不变。
| `crates/cad-ui-core/i18n/en.json` | — | 仅更新既有 `drawing.note_panel.hint`；键数 11106 不变。
| `AGENTS.md` | 582 | DRAWNOTE 语法/语义句更新（行数不变）。
| `docs/validation-mechanical-ui-r264-notetext.md` | 本文件 | 本轮 lane 记录（NOT RUN）。

不触碰 998/999/989/986/968/957/900/859 边缘文件；`drawtitle_argument.rs` 984 ≤ 1000；
`drawnote_angle.rs` 888 ≤ 1000；`note_arguments.rs` 809 ≤ 1000；`note.ts` 61、`argument-bom-grammar.ts` 614。

## 4. 旧测试同步（旧 → 新）

1. `apps/desktop-ui/test/argument-bom.test.ts`：
   - ADMITTED 旧 `['drawnote border 10 20 Text', 'DRAWNOTE border 10 20 Text']` →
     新 `['drawnote border 10 20 Legend', 'DRAWNOTE border 10 20 Legend']`：因 `Text` 是
     首词 `TEXT`（大小写不敏感），新语法中它是字面量前缀且其后无文本，宿主/前端准入现在按
     空文本拒绝；该旧用例本意是验证 `border` 后文本大小写，改用普通文本 `Legend` 保留断言目的。
     （若主控希望保留该输入，应将其移入 REFUSED；本 lane 选择保留“接受任意文本”的旧意图。）
   - ADMITTED 新增 5 条（见 §5）；REFUSED 新增 5 条 `TEXT` 空文本形式。
   - 其余 `DRAWNOTE` 旧条目（普通文本、`BORDER`/`LEADER`/`HEIGHT`/`ANGLE` 组合、文本中
     关键字、非法数值等）逐字保持。
2. 无其它旧测试以 `TEXT` 为注释首词；`crates/cad-ui-core/.../note_arguments.rs`、
   `crates/cad-app/src/tests/drawing/drawnote_angle.rs`、`drawing-note.test.ts`、
   `drawing-domain.test.ts`、`case-preserving-mechanical.test.ts` 的旧断言全部保持
   （不写 `TEXT` 时旧文本/选项/错误逐字不变）。
3. i18n `drawing.note_panel.hint` 文案更新（键数不变）；既有测试只断言含“引线”/“leader”
   等，仍通过；未改动 `drawing.note_panel.invalid` 与 `drawing.note.border` 等被逐字断言的键。

## 5. 新测试矩阵

### 5.1 `crates/cad-ui-core/src/session/tests/tests_commands/note_arguments.rs`（2 项）

1. `drawnote_text_marker_keeps_keyword_leading_notes_literal`：
   - `35 200 TEXT HEIGHT 5` → `DrawNoteInput { text:"HEIGHT 5", height:None, angle:None, border:false, leader:None }`（整对象相等）；
   - `35 200 HEIGHT 5 ANGLE 30 TEXT ANGLE 2 NOTE` → 整对象 `text:"ANGLE 2 NOTE", height:Some(5), angle:Some(30)`；
   - `35 200 text HEIGHT 5`（小写 marker）→ text `HEIGHT 5`、height/angle `None`；
   - `35 200 TEXT TEXT foo` → text `TEXT foo`；
   - `35 200 HEIGHT 5 TEXT TEXT` → text `TEXT`、height `Some(5)`；
   - `35 200 TEXT NOTE TEXT HEIGHT 5` → text `NOTE TEXT HEIGHT 5`、height `None`；
   - `BORDER 35 200 LEADER 80 220 TEXT HEIGHT 5` → 整对象 border true、leader `[80,220]`、text `HEIGHT 5`；
   - 经 `CadSession::drawnote_argument` 对以上 5 个代表形式 `assert_parsed`（不被任何
     `drawing.note_*` 解析码拒绝）。
2. `drawnote_text_marker_without_text_is_empty_and_legacy_forms_stay_unchanged`：
   - `35 200 TEXT`、`35 200 HEIGHT 5 TEXT`、`35 200 ANGLE 30 TEXT`、
     `BORDER 35 200 LEADER 80 220 TEXT`、`35 200 HEIGHT 5 ANGLE 30 TEXT` →
     `drawing.note_empty`；
   - 无 `TEXT` 旧歧义保持：`35 200 HEIGHT 5`、`35 200 ANGLE 30` → `drawing.note_empty`；
     `35 200 NOTE HEIGHT 5` → text `NOTE HEIGHT 5`、height/angle `None`。

### 5.2 `crates/cad-app/src/tests/drawing/drawnote_angle.rs`（1 项）

`text_marker_allows_keyword_leading_notes`（用 `note()` 直接执行解析后的 `DrawNoteInput`：
`TEXT HEIGHT 5` → 文本 `HEIGHT 5`、默认 height 3.5、rotation 0.0；`HEIGHT 5 ANGLE 30` +
文本 `ANGLE 2` → 文本 `ANGLE 2`、height 5.0、rotation 30°；`TEXT TEXT foo` 解析后的
`TEXT foo` → 文本 `TEXT foo`、height 3.5、rotation 0.0；每例恰 1 个对象且 TEXT geometry
文本/高度/旋转精确、`text_rotation` 一致；`BORDER`+`LEADER [80,220]` + `HEIGHT 5` +
`ANGLE 30` + 文本 `HEIGHT 5` → 8 个对象、draw_order `[800,790,791,792,795,795,795,795]`、
文本 `HEIGHT 5`）。

### 5.3 `apps/desktop-ui/test/drawing-note.test.ts`（1 项）

`drawNoteCommand prefixes literal TEXT when the note starts with HEIGHT, ANGLE or TEXT`：
`'HEIGHT 5'`、`'ANGLE 30'`、`'TEXT HELLO'`、`'text hello'`、`'HEIGHT'`、`'TEXT'` 前缀输出；
`drawNoteCommand(35, 200, 'HEIGHT 5', 80, 220, true, '5', '30')` →
`DRAWNOTE BORDER 35 200 LEADER 80 220 HEIGHT 5 ANGLE 30 TEXT HEIGHT 5`；
`'NOTE HEIGHT 5'` 与 `'HEIGHT5'` 保持无前缀旧输出。

### 5.4 `apps/desktop-ui/test/argument-bom.test.ts`

ADMITTED +5：`DRAWNOTE 10 20 TEXT HEIGHT 5`、
`DRAWNOTE 10 20 HEIGHT 5 ANGLE 30 TEXT ANGLE 2`、
`DRAWNOTE 10 20 TEXT TEXT foo`、`DRAWNOTE 10 20 text HEIGHT 5`、
`DRAWNOTE BORDER 10 20 LEADER 1 2 TEXT HEIGHT 5`。
REFUSED +5：`DRAWNOTE 10 20 TEXT`、`DRAWNOTE 10 20 HEIGHT 5 TEXT`、
`DRAWNOTE 10 20 ANGLE 30 TEXT`、`DRAWNOTE BORDER 10 20 LEADER 1 2 TEXT`、
`DRAWNOTE 10 20 TEXT `（尾随空白归一化后等效）。

## 6. 主控验证命令（NOT RUN，由主控执行）

```bash
cargo test -p cad-app --lib drawnote
cargo test -p cad-ui-core --lib note
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-command-docs.py
python3 scripts/check-tauri-capabilities.py
python3 scripts/check-fixture-manifest.py
python3 scripts/check-file-naming.py && python3 scripts/test-check-file-naming.py
```

（10-crate clippy 的实际 crate 列表以主控本轮脚本为准；本轮 lane 未运行任何命令。）

## 7. 风险点

- 本轮未运行任何编译/测试/tsc/格式化；Rust 新测试的 `DrawNoteInput` 整对象相等、持久化
  TEXT 的精确文本与前端正则需主控实跑确认。
- 旧 `argument-bom.test.ts` 的 `drawnote border 10 20 Text` 现在按新语法为空文本（拒绝），
  已改为 `Legend`；若主控希望该旧输入明确落在 REFUSED 而不是替换，可再调整。
- `drawNoteCommand` 对首词 `TEXT` 自动加 `TEXT ` 会把旧输出 `DRAWNOTE 35 200 TEXT HELLO`
  改为 `DRAWNOTE 35 200 TEXT TEXT HELLO`（旧宿主把首词 TEXT 当普通文本，新宿主当字面量
  前缀；新输出语义为文本 `TEXT HELLO`，与旧语义一致）；无旧断言覆盖该输出。
- i18n 仅改既有 hint 文案，若其它 lane 对该文案逐字断言需同步；键数保持 11106。
- `drawtitle_argument.rs` 984 行，距 1000 上限 16 行；本轮 doc 注释已占较多行，后续改动
  应优先移到新文件或削减注释。
- 未触及 `docs/compatibility.md` / `docs/mechanical-command-target.md`（主控更新）。

## 主控验证修正（2026-12-29）

- `TEXT` 标记改为**大小写敏感（仅大写 `TEXT`）**：避免旧文本 `text`/`Text`（如 `DRAWNOTE 0 0 leader 1 2 text`）被误当标记而拒绝，旧无标记行为保持；`drawtitle_argument.rs` 用 `*word == "TEXT"`、`argument-bom-grammar.ts` 用 `=== 'TEXT'`；更新 `note_arguments.rs` 小写用例为旧文本语义（`text HEIGHT 5` → 文本 `"text HEIGHT 5"`）；Note 面板 helper 仍对首词 HEIGHT/ANGLE/TEXT（大小写不敏感）自动加 `TEXT ` 前缀（语义保持）；修复新 `drawnote_angle.rs` 期望角度类型标注 `f64`。
- `cargo fmt --all` 格式化 `argument-bom-grammar.ts`/`drawnote_angle.rs`/`drawtitle_argument.rs`/`note_arguments.rs`。
- 主控验证：`cad-app --lib drawnote` 24 passed、`cad-ui-core --lib note` 15、`cad-app --lib` 5516 / 3 ignored、`cad-ui-core --lib` 1622 / 1 ignored、10-crate clippy、fmt、`npm test` 6773 / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11106、file-size 7513、architecture 42）通过。
