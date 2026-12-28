# 机械设计域能力复刻第 274 轮 lane 记录（`notepad`，2026-12-28）

分支 `solidworks/r274-notepad`（基于 main `26c212242`）。
本文件是子智能体 lane 记录；**本轮 lane 未运行任何 cargo test / cargo build / cargo check /
clippy / npm test / npm run build / tsc / 截图 / 门禁命令，所有验证均为 NOT RUN**，
由主控在工作树运行后回填结果。（实现编辑时仅用 `rustfmt --edition 2021` 格式化改动的
Rust 文件，并以 `rustfmt --check` 确认一致。）

## 1. 目标与实现

`DRAWNOTE` 新增可选 `PADDING <mm>` 边框内边距关键字（缺省 1.0 mm 保持旧行为；`PADDING 0`
边框贴住估算文本框）。Host 用该值计算 BORDER 四边；Note 面板/前端 helper/命令行语法门同步，
i18n 新增 1 键（总数 11120 → **11121**）。无新命令 ID / schema / `.ymodel` minor / 插件 / 依赖。
`docs/compatibility.md` 与 `docs/mechanical-command-target.md` 由主控写。

### 1.1 语法与错误码

- 语法：`DRAWNOTE [BORDER] x y [LEADER <tx> <ty>] [HEIGHT <mm>] [ANGLE <deg>] [JUSTIFY LEFT|CENTER|RIGHT] [PADDING <mm>] [TEXT] <text>`。
- `PADDING` 关键字大小写不敏感，值与 `HEIGHT`/`ANGLE`/`JUSTIFY` 任意顺序、各至多一次；
  值为有限数且 `0.0 <= padding <= 1000.0`（`0` 合法，`-0` 解析为 `0.0`）。
- 非数 / 有限外（`x`、`NaN`、`inf`、`1e999`、负值、`1000.1`）→ `drawing.note_padding`
  （`DRAWNOTE PADDING must be finite, at least 0 and at most 1000; got {text}`）。
- 缺值（`PADDING` 后无 token）→ `drawing.note_argument`
  （`DRAWNOTE PADDING takes a number of millimetres; got {text}`）；
  重复 `PADDING` → `drawing.note_argument`（`DRAWNOTE accepts PADDING at most once; got {text}`）。
- `TEXT` 标记仍为大小写敏感的上文标记；`PADDING` 后在关键字位置继续解析后续关键字/`TEXT`；
  `TEXT PADDING 2 foo` → 字面文本 `PADDING 2 foo`；文本内部 `PADDING` 不特殊
  （`NOTE PADDING 2` 仍是文本）；`PADDING 2` 后无文本 → `drawing.note_empty`。
- 不写 `PADDING` 的旧语法/歧义/错误文案（含旧 `DRAWNOTE takes [BORDER] <x> <y> ...` 串）逐字不变；
  `PADDING` 出现在文本之后保持文本。

### 1.2 Host 写入与几何

- `DrawNoteInput` 新增 `padding: Option<f64>`（`None` 与 `Some(1.0)` 同旧）。
- `app_drawing_note.rs`：`let padding = input.padding.unwrap_or(NOTE_BORDER_PADDING);`
  并校验 `finite && 0.0 <= padding <= 1000.0`，否则 `drawing.note_padding` 零写入；
  `NOTE_MAX_PADDING = 1000.0`；`NOTE_BORDER_PADDING = 1.0` 仍为默认值。
- TEXT 实体 `h_align`、文字插入点、`height`/`rotation`/`style`、对象数/顺序、诊断
  `DRAWNOTE: wrote a {height} mm paper annotation ...` 均不变。
- BORDER 边框：`width = 字符数 × height × 0.7` 不变；
  `bottom = y - padding`、`top = y + height + padding`；
  LEFT `left = x - padding, right = x + width + padding`；
  CENTER `left = x - width/2 - padding, right = x + width/2 + padding`；
  RIGHT `left = x - width - padding, right = x + padding`。
  四角点顺序与 ANGLE 绕 `(x, y)` 旋转公式不变；LEADER LINE/两段 V 箭头几何不变。
- `padding` 只影响 BORDER 几何；无 `BORDER` 时接受并校验但无写入效果。
- 缺省 / `PADDING 1` 的几何与诊断逐字同旧。

### 1.3 行数与文件

| 文件 | 行数 | 说明 |
|---|---|---|
| `crates/cad-ui-core/src/session/drawing_arguments/drawnote_argument.rs` | 226 → **266** | `DrawNoteInput` 新增字段、`PADDING` 关键字分支/错误/文档 |
| `crates/cad-app/src/app_drawing_note.rs` | 389 → **409** | `padding` 校验、四边/上下公式、文档 |
| `crates/cad-ui-core/src/session/tests/tests_commands/drawnote_padding_arguments.rs`（新） | **268** | 解析测试矩阵 |
| `crates/cad-ui-core/src/session/tests/tests_commands.rs` | 130 → **131** | 注册 `mod drawnote_padding_arguments;` |
| `crates/cad-ui-core/src/session/tests/tests_commands/drawnote_justify_arguments.rs` | 266 → **270** | 3 处 `padding: None` + 语法拒绝码列表补 `drawing.note_padding` |
| `crates/cad-ui-core/src/session/tests/tests_commands/note_arguments.rs` | 824 → **842** | 18 处 `padding: None` |
| `crates/cad-app/src/tests/drawing/drawnote_padding.rs`（新） | **510** | Host 测试矩阵 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 747 → **748** | 注册 `mod drawnote_padding;` |
| `crates/cad-app/src/tests/drawing/drawnote_justify.rs` | 434 → **435** | 1 处 `padding: None` |
| `crates/cad-app/src/tests/drawing/drawnote_angle.rs` | 902 → **903** | 1 处 `padding: None` |
| `crates/cad-app/src/tests/drawing/note.rs` | 813 → **817** | 4 处 `padding: None` |
| `crates/cad-app/tests/drawing_note.rs` | +3 | 3 处 `padding: None` |
| `crates/cad-app/tests/drawing_multisheet.rs` | +1 | 1 处 `padding: None` |
| `apps/desktop-ui/src/domains/drawing/note.ts` | 69 → **79** | 第 10 可选参 `padding`、校验、canonical 顺序、TEXT 前缀 |
| `apps/desktop-ui/src/domains/drawing/NotePanel.tsx` | 105 → **110** | `padding` state + 输入框 + 10 参派发 |
| `apps/desktop-ui/src/commands/argument-bom-grammar.ts` | 628 → **640** | `isDrawNoteArgument` 接受 `PADDING` 值与范围 |
| `apps/desktop-ui/test/drawing-note.test.ts` | 437 → **503** | 新增 PADDING helper/TEXT 前缀测试；面板调用断言改 10 参 |
| `apps/desktop-ui/test/argument-bom.test.ts` | 525 → **541** | DRAWNOTE CASE accepted +7 / refused +9 |
| `apps/desktop-ui/test/mechanical-note-padding.test.ts`（新） | **133** | helper/predicate/面板/目录/行数无中文 |
| `apps/desktop-ui/test/mechanical-note-justify.test.ts` | 133 | 面板调用断言改 10 参；11120 → 11121（3 处含测试名） |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | 11120 → **11121** 键 | 新增 `drawing.note_panel.padding`；`hint` 补 `PADDING` |
| `AGENTS.md` | DRAWNOTE 句 | 补 `PADDING` 语法/解析/几何/面板/helper/键 |
| `docs/validation-mechanical-ui-r274-notepad.md`（新） | — | 本文件（NOT RUN） |

所有文件 ≤1000 行。

### 1.4 前端 helper 与面板

- `drawNoteCommand(x, y, text, leaderX, leaderY, border, height, angle, justify = '', padding = '')`：
  第 10 可选参保持旧 8/9 参调用兼容；空/空白不输出；非空（字符串 trim 或 number）必须为有限数
  且 `0 <= padding <= 1000`，输出 canonical `PADDING <number>`（`Number` 规范化，如 `2.50`→`2.5`、
  `-0`→`0`、`0`/`1000` 边界），否则返回 `null`；
  canonical 位置在 `JUSTIFY` 之后、`TEXT` 字面量前缀之前（有/无 leader 两分支一致）；
  旧普通/关键字输出逐字不变。
- 文本首词为 `HEIGHT`/`ANGLE`/`JUSTIFY`/`PADDING`/`TEXT`（大小写不敏感）时自动加 `TEXT ` 前缀。
- `NotePanel.tsx`：新增 `const [padding, setPadding] = useState('');` 与
  “边框内边距（mm，可选）”数字输入（默认空），派发
  `drawNoteCommand(x, y, text, leaderX, leaderY, border, height, angle, justify, padding)`；
  非法（非数字/负/超 1000）经 helper 返回 `null` 走既有 `drawing.note_panel.invalid` 且不派发；
  保持单一 `cad_command` 漏斗与 `role="alert"`。
- `argument-bom-grammar.ts::isDrawNoteArgument`：`PADDING` 关键字大小写不敏感，
  值为有限十进制且 `0 <= p <= 1000`；缺值/非法值/重复返回 false；`TEXT` 标记/旧语法不变。

### 1.5 i18n 新键（11120 → 11121）

| 键 | zh-CN | en |
|---|---|---|
| `drawing.note_panel.padding` | 边框内边距（mm，可选） | Border padding (mm, optional) |

`drawing.note_panel.hint` 同步补充 `PADDING <mm>` 与 `PADDING` 开头的 `TEXT ` 自动前缀
（键数不变）。

### 1.6 测试矩阵

Host `crates/cad-app/src/tests/drawing/drawnote_padding.rs`（8 项）：

| 测试 | 覆盖 |
|---|---|
| `padding_two_uses_the_padding_for_every_justify` | `PADDING 2` + BORDER 在 None/LEFT/CENTER/RIGHT：5 对象、TEXT `h_align`、四边精确（LEFT left=33/right=35+width+2、CENTER、RIGHT left=35-width-2/right=37，bottom=198/top=205.5）、draw_order 795/layer 0/Paper、诊断逐字 |
| `padding_zero_puts_the_border_tight_on_the_text` | `PADDING 0`：left=35、right=35+width、bottom=200、top=203.5，四边精确 |
| `padding_one_hundred_maximum_is_kept_verbatim` | `PADDING 1000`：四边按 1000 计算 |
| `padding_one_matches_the_omitted_padding_verbatim` | None vs `Some(1.0)` 五组（纯 TEXT、BORDER、BORDER+HEIGHT 5+ANGLE 30+CENTER、BORDER+LEADER+HEIGHT 5+ANGLE 30+RIGHT、LEADER）：对象数/类型/layer/space/draw_order/geometry/诊断全等 |
| `padding_two_rotates_the_border_with_height_and_angle` | BORDER PADDING 2 HEIGHT 5 ANGLE 90：width=35、未旋转 [33,72]×[198,207]，旋转 90° 四边 `(37,198)→(37,237)→(28,237)→(28,198)→(37,198)`；5 对象、draw_order 序、5 mm 诊断逐字 |
| `padding_does_not_change_the_leader_or_arrow` | PADDING 1 vs 2 + BORDER + LEADER [80,220]：8 对象、draw_order `[800,790,791,792,795×4]`；TEXT/leader/两段箭头 geometry 逐对象相等；边框随 padding 改变 |
| `padding_without_a_border_has_no_effect` | 无 BORDER 时 padding None vs 999：1 对象 TEXT、诊断/几何全等 |
| `padding_invalid_values_are_refused_without_writing` | `-1`/`-0.001`/`1000.1`/NaN/±inf：`drawing.note_padding` 文案、revision 与实体数不变（零写入） |

解析 `crates/cad-ui-core/src/session/tests/tests_commands/drawnote_padding_arguments.rs`（4 项）：

| 测试 | 覆盖 |
|---|---|
| `drawnote_padding_reads_zero_middle_and_upper_bound` | 0/2/2.5/1000/1e3 全 payload 相等；关键字大小写；未写 `None`；文本中 PADDING 保持文本；`TEXT PADDING 2 foo` 字面文本且 `padding=None` |
| `drawnote_padding_works_with_height_angle_justify_and_text_in_any_order` | 5 种关键字顺序等价（BORDER+HEIGHT 5+ANGLE 30+JUSTIFY CENTER+PADDING 2）；BORDER+LEADER+PADDING 2+TEXT HEIGHT 5；`PADDING 2 TEXT TEXT foo` → text `TEXT foo` |
| `drawnote_padding_refusals_use_the_padding_and_note_argument_codes` | 9 非法值→`drawing.note_padding` 文案；5 缺值/重复→`drawing.note_argument` 文案含原文；5 空文本→`drawing.note_empty`；非法值/缺值先于空文本检查 |
| `drawnote_padding_reaches_the_host_and_old_forms_stay_unchanged` | 5 组合法经 session 解析不被语法拒绝；旧无 PADDING payload `padding=None`；文本中 PADDING；旧语法错误串逐字不变 |

前端：

- `drawing-note.test.ts` 新增 2 测试：`drawNoteCommand emits PADDING after JUSTIFY and before the text`
  （7 组输出/大小写/数值/规范化/leader+BORDER+HEIGHT+ANGLE+JUSTIFY 组合/空省略/11 非法值 null）、
  `drawNoteCommand prefixes literal TEXT for notes starting with PADDING`（5 组）。
- `mechanical-note-padding.test.ts`（新，5 测试）：helper 顺序/边界/空/非法；`isDrawNoteArgument`
  11 接受/14 拒绝；面板 padding state/10 参调用/输入框/键/单 `cad_command` 漏斗；
  双目录 11121 键 + 精确键值 + hint 含 `PADDING`；三份 TS 源码 ≤1000 行且无硬编码中文。
- `argument-bom.test.ts`：DRAWNOTE CASE accepted +7、refused +9。

### 1.7 旧测试同步（逐个旧 → 新）

| 文件/位置 | 旧 | 新 |
|---|---|---|
| `crates/cad-ui-core/src/session/tests/tests_commands/note_arguments.rs` 18 处 `DrawNoteInput` 字面量 | 无 `padding` 字段 | `padding: None,`（无断言改动） |
| `crates/cad-ui-core/src/session/tests/tests_commands/drawnote_justify_arguments.rs` 3 处 `DrawNoteInput` 字面量 | 无 `padding` 字段 | `padding: None,`（无断言改动） |
| 同文件 `assert_parsed` 语法拒绝码列表 | 6 个 code（无 `drawing.note_padding`） | 7 个 code（补 `drawing.note_padding`） |
| `crates/cad-app/src/tests/drawing/drawnote_justify.rs` helper 字面量 | 无 `padding` 字段 | `padding: None,` |
| `crates/cad-app/src/tests/drawing/drawnote_angle.rs` helper 字面量 | 无 `padding` 字段 | `padding: None,` |
| `crates/cad-app/src/tests/drawing/note.rs` 4 处字面量 | 无 `padding` 字段 | `padding: None,` |
| `crates/cad-app/tests/drawing_note.rs` 3 处字面量 | 无 `padding` 字段 | `padding: None,` |
| `crates/cad-app/tests/drawing_multisheet.rs` 1 处字面量 | 无 `padding` 字段 | `padding: None,` |
| `apps/desktop-ui/test/drawing-note.test.ts` 面板源正则 | `drawNoteCommand(x, y, text, leaderX, leaderY, border, height, angle, justify)` | `drawNoteCommand(x, y, text, leaderX, leaderY, border, height, angle, justify, padding)` |
| `apps/desktop-ui/test/mechanical-note-justify.test.ts` 面板源正则 | 同上 9 参 | 同上 10 参 |
| `apps/desktop-ui/test/mechanical-note-justify.test.ts` 注释/测试名/两处计数 | `11120` | `11121` |
| `apps/desktop-ui/test/table-list-exports.test.ts` 两处计数 | `11120` | `11121` |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts` 测试名 + 两处计数 | `11120` | `11121` |
| `apps/desktop-ui/test/pending-copy.test.ts` `TOTAL_KEYS` + 测试名 | `11120` | `11121` |
| `apps/desktop-ui/test/detail-scale.test.ts` 测试名 + 两处计数 | `11120` | `11121` |
| `apps/desktop-ui/test/mechanical-hole-npt-thread.test.ts` 两处计数（含消息） | `11120` | `11121` |
| `apps/desktop-ui/test/mechanical-hole-bspt-thread.test.ts` 两处计数（含消息） | `11120` | `11121` |
| `apps/desktop-ui/test/revision-table-export.test.ts` 两处计数 | `11120` | `11121` |
| `apps/desktop-ui/test/mechanical-hole-thread-groups.test.ts` 测试名 + 两处计数 | `11120` | `11121` |

未放宽/删除任何旧断言；不写 PADDING 的旧输出/几何/错误文案逐字保持。

### 1.8 静态核对

- `parse_drawnote_argument` 的 PADDING 分支与 JUSTIFY 同款 `while let Some(first)` 循环；
  重复检查在该关键字值校验前（重复报 `note_argument`，非数/超范围报 `note_padding`，
  缺值报 `note_argument`）。
- Host 校验覆盖直接构造 `DrawNoteInput` 的非法 `padding`（防止绕过解析器零写入）。
- 新模块与测试文件命名不含 `part<数字>`；所有 TS 为可剥离语法、相对导入显式 `.ts`。
- 修改的 Rust 文件已通过 `rustfmt --edition 2021 --check`（仅格式检查，非 cargo）。
- 全仓 i18n 总计断言只存在 9 个测试文件，已全部统一 11121；JSON 两目录 11121 键且 key 集相同。

## 2. 验证状态（NOT RUN）

本轮 lane **未运行**以下任何命令（主控验证）：

```text
cargo test -p cad-app --lib drawnote
cargo test -p cad-ui-core --lib note
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py && python3 scripts/test-check-file-naming.py
python3 scripts/check-architecture.py
python3 scripts/check-command-docs.py && python3 scripts/test-check-command-docs.py
```

以上全部 **NOT RUN**（仅运行过 `rustfmt --edition 2021` 与 `rustfmt --check`、以及编辑期间的
只读 grep/python 静态核对）。

## 3. 风险点

- 未运行 rustc/clippy：`DrawNoteInput` 新字段已补齐所有测试字面量（33 处 `DrawNoteInput {` 中
  1 处结构定义 + 1 处解析构造 + 31 处测试/helper），新增测试的导入/类型（`SemanticGeometry`、
  `TextAlignH`、`CadResult`）按既有 `drawnote_justify.rs` 模式编写，仍由主控 `cargo check` 确认。
- 行为变更边界：`DRAWNOTE 35 200 PADDING ...` 以前把 `PADDING` 当文本，现在进入关键字形式；
  前端 helper 已对以 `PADDING` 开头的文本自动加 `TEXT ` 前缀，但直接手写命令行的旧文本
  需要在前面加 `TEXT`（与 `HEIGHT`/`ANGLE`/`JUSTIFY` 既有歧义边界一致，已写入文档）。
- 错误码约定：`PADDING` 缺值/重复为 `drawing.note_argument`，非数/超范围为 `drawing.note_padding`
  （按 lane 要求实现）；若主控希望缺值也归 `drawing.note_padding`，需同步解析器与 4 个解析测试。
- 前端 `drawNoteCommand` 第 10 参为位置参数（保留旧 8/9 参兼容）；若主控更希望 options 对象，
  需同步 `drawing-note.test.ts`/`mechanical-note-padding.test.ts` 与 `NotePanel.tsx` 的面板源断言。
- `argument-bom-grammar.ts` 的 `isDrawNoteArgument` 对 `PADDING` 与 Rust 解析器同规则：
  `PADDING 2` 无后续文本为 false；`TEXT PADDING 2` 为 true。
- i18n JSON 中插入位置在 `justify_right` 之后；若并行 lane 修改同一 JSON 行需合并处理。
- `docs/compatibility.md` / `docs/mechanical-command-target.md` 由主控同步；历史轮次文档不追改。
- 前端测试未运行（未执行 npm test / tsc）；新增测试的 `readCatalog`/`readModule` 路径与
  正则转义按既有 `drawing-note.test.ts` 模式手工核对，仍由主控 npm test 确认。

## 主控验证修正（2026-12-29）

- 主控修复新测试编译：`drawnote_justify.rs` helper 的 `padding: None` → `padding: Option<f64>`、`DrawNoteInput` 补 `padding` 字段、7 个 `justify_note` 调用补第 11 个参数 `None`；`note.rs` payload 不匹配文案断言补 `justify, padding`；clippy `manual_range_contains`（`app_drawing_note.rs` 与 `drawnote_argument.rs` 的 padding 范围检查改 `(0.0..=1000.0).contains(&value)`）；`cargo fmt --all`。
- 主控验证：`cad-app --lib drawnote` 37 passed、`cad-app --lib detail` 117、`cad-ui-core --lib note` 23、`cad-app --lib` 5564 / 3 ignored、`cad-ui-core --lib` 1645 / 1 ignored、10-crate clippy、fmt、`npm test` 6815 / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11121、file-size 7546、architecture 42）通过。
