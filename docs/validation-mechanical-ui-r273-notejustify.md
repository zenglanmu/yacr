# 机械设计域能力复刻第 273 轮 lane 记录（`notejustify`，2026-12-28）

分支 `solidworks/r273-notejustify`（基于 main `c6d7176c7`）。
本文件是子智能体 lane 记录；**本轮 lane 未运行任何 cargo test / cargo build / cargo check /
clippy / npm test / npm run build / tsc / 截图 / 门禁命令，所有验证均为 NOT RUN**，
由主控在工作树运行后回填结果。（实现编辑时仅用 `rustfmt --edition 2021` 格式化改动的
Rust 文件，并以 `rustfmt --check` 确认一致。）

## 1. 目标与实现

`DRAWNOTE` 新增可选 `JUSTIFY LEFT|CENTER|RIGHT` 文本对齐关键字（首页默认 `LEFT` 保持旧行为）；
Host 写入 TEXT `h_align` 并据此锚定 BORDER 边框估算；Note 面板/前端 helper/命令行语法门同步，
i18n 新增 5 键（总数 11115 → **11120**）。无新命令 ID / schema / `.ymodel` minor / 插件 / 依赖。
`docs/compatibility.md` 与 `docs/mechanical-command-target.md` 由主控写。

### 1.1 语法与错误码

- 语法：`DRAWNOTE [BORDER] x y [LEADER <tx> <ty>] [HEIGHT <mm>] [ANGLE <deg>] [JUSTIFY LEFT|CENTER|RIGHT] [TEXT] <text>`。
- 关键字大小写不敏感，值大小写不敏感；`JUSTIFY` 与 `HEIGHT`/`ANGLE` 任意顺序、各至多一次；
  `JUSTIFY` 之后在关键字位置继续解析后续关键字/`TEXT`；首个非关键字词开始文本。
- 非法对齐值（MIDDLE/x/1/LEFTS/CENTERX/TEXT/BOTH 等）→ `drawing.note_justify`
  （`DRAWNOTE JUSTIFY must be LEFT, CENTER or RIGHT; got {text}`）；缺值（`JUSTIFY` 后无 token）→
  `drawing.note_argument`（`DRAWNOTE JUSTIFY takes LEFT, CENTER or RIGHT; got {text}`）；
  重复 `JUSTIFY` → `drawing.note_argument`（`DRAWNOTE accepts JUSTIFY at most once; got {text}`）。
- `TEXT` 标记仍为大小写敏感的上文标记；`TEXT JUSTIFY LEFT foo` → 字面文本 `JUSTIFY LEFT foo`；
  文本内部 `JUSTIFY` 不特殊（`NOTE JUSTIFY CENTER` 仍是文本）；`JUSTIFY CENTER` 后无文本 →
  `drawing.note_empty`。
- 不写 `JUSTIFY` 的旧语法/歧义/错误文案（含旧 `DRAWNOTE takes [BORDER] <x> <y> ...` 串）逐字不变；
  `JUSTIFY` 出现在文本之后保持文本。

### 1.2 Host 写入与几何

- `DrawNoteInput` 新增 `justify: Option<TextAlignH>`（`None` 与 `Some(Left)` 同旧；`TextAlignH`
  来自 `cad_domain`）。
- `app_drawing_note.rs`：`let justify = input.justify.unwrap_or(TextAlignH::Left);`
  TEXT 实体 `h_align: justify`，文字插入点 `(x, y)`、`height`/`rotation`/`style` 等不变；
  诊断 `DRAWNOTE: wrote a {height} mm paper annotation ...` 与对象数/顺序不变。
- BORDER 边框估宽 `width = 字符数 × height × 0.7`、`bottom = y - 1.0`、`top = y + height + 1.0`
  不变；左右随对齐：
  - `LEFT`（缺省或 `JUSTIFY LEFT`）：`left = x - 1.0`，`right = x + width + 1.0`（旧值逐字）；
  - `CENTER`：`left = x - width/2 - 1.0`，`right = x + width/2 + 1.0`；
  - `RIGHT`：`left = x - width - 1.0`，`right = x + 1.0`。
  四角点顺序 `[(left,bottom),(right,bottom),(right,top),(left,top)]` 与 ANGLE 绕 `(x, y)` 旋转公式不变；
  LEADER LINE/两段 V 箭头起点仍为 `(x, y)`、轴对齐、纸面坐标不变（不随对齐移动）。

### 1.3 解析模块拆分与行数

`drawtitle_argument.rs` 981 行接近上限，DRAWNOTE 的 session 方法 + `parse_drawnote_argument`
整体拆到新模块 `drawnote_argument.rs`（`pub(crate) fn`，`drawing_arguments.rs` 改为
`mod drawnote_argument;` + `pub(crate) use drawnote_argument::parse_drawnote_argument;`）；
旧公开 API/诊断码/旧行为不变；新文件 226 行。

| 文件 | 行数 | 说明 |
|---|---|---|
| `crates/cad-ui-core/src/session/drawing_arguments/drawnote_argument.rs`（新） | **226** | `CadSession::drawnote_argument` + `parse_drawnote_argument`（含 JUSTIFY） |
| `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs` | 981 → **800** | 移除 DRAWNOTE 块（181 行） |
| `crates/cad-ui-core/src/session/drawing_arguments.rs` | 61 → **64** | `mod drawnote_argument;` + re-export 改指向 |
| `crates/cad-app/src/app_drawing_note.rs` | 363 → **389** | `justify` 字段、`h_align`、左右边框公式、文档 |
| `crates/cad-app/src/tests/drawing/drawnote_justify.rs`（新） | **434** | Host 测试矩阵（见 §1.6） |
| `crates/cad-app/src/tests/drawing/mod.rs` | 744 → **745** | 注册 `mod drawnote_justify;` |
| `crates/cad-ui-core/src/session/tests/tests_commands/drawnote_justify_arguments.rs`（新） | **266** | 解析测试矩阵（见 §1.6） |
| `crates/cad-ui-core/src/session/tests/tests_commands.rs` | 129 → **130** | 注册 `mod drawnote_justify_arguments;` |
| `crates/cad-ui-core/src/session/tests/tests_commands/note_arguments.rs` | 806 → **824** | 18 处 `DrawNoteInput` 字面量补 `justify: None`（断言未放宽） |
| `apps/desktop-ui/src/domains/drawing/note.ts` | 61 → **69** | `drawNoteCommand` 第 9 可选参 `justify`（canonical 顺序、校验、TEXT 前缀） |
| `apps/desktop-ui/src/domains/drawing/NotePanel.tsx` | 95 → **105** | `justify` state + 文本对齐下拉（4 option） |
| `apps/desktop-ui/src/commands/argument-bom-grammar.ts` | 614 → **628** | `isDrawNoteArgument` 接受 JUSTIFY（不重复、合法值、TEXT 标记保持） |
| `apps/desktop-ui/test/drawing-note.test.ts` | 349 → **437** | 新增 JUSTIFY 输出/校验/面板/键断言，同步 panel 调用断言 |
| `apps/desktop-ui/test/argument-bom.test.ts` | 515 → **525** | DRAWNOTE CASE 增 JUSTIFY 接受 +7 / 拒绝 +9 |
| `apps/desktop-ui/test/mechanical-note-justify.test.ts`（新） | **133** | helper/predicate/面板/目录/行数无中文断言 |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | 11115 → **11120** 键 | 新增 5 键；`drawing.note_panel.hint` 补 JUSTIFY 与 TEXT 前缀说明 |
| `AGENTS.md` | 589 | DRAWNOTE 句补 JUSTIFY 规则/对齐几何/Note 面板 5 键/helper；Note 面板句更新 |
| `docs/validation-mechanical-ui-r273-notejustify.md`（新） | — | 本文件（NOT RUN） |
| `crates/cad-app/tests/drawing_note.rs` | +3 | 3 处字面量补 `justify: None` |
| `crates/cad-app/tests/drawing_multisheet.rs` | +1 | 1 处字面量补 `justify: None` |
| `crates/cad-app/src/tests/drawing/drawnote_angle.rs` | 901 → **902** | helper 字面量补 `justify: None` |
| `crates/cad-app/src/tests/drawing/note.rs` | 809 → **813** | 4 处字面量补 `justify: None` |

所有文件 ≤1000 行；`drawtitle_argument.rs` 保持 ≤1000；未碰边缘文件
`max_entry_bytes.rs`/`balloon_shape.rs`/`paper_center_copy.rs`。

### 1.4 前端 helper 与面板

- `drawNoteCommand(x, y, text, leaderX, leaderY, border, height, angle, justify = '')`：
  第 9 可选参保持旧 8 参调用兼容；空/空白不输出；非空 trim 后必须为 `left|center|right`
  （大小写不敏感，输出大写 `JUSTIFY LEFT|CENTER|RIGHT`），否则返回 `null`；
  canonical 位置在 `ANGLE` 之后、`TEXT` 字面量前缀之前（有/无 leader 两分支一致）；
  旧普通/关键字文本输出逐字不变；空/控制字符/超长（>256）/非有限坐标/非法 height/angle/半填 leader 仍 `null`。
- 文本首词为 `HEIGHT`/`ANGLE`/`JUSTIFY`/`TEXT`（大小写不敏感）时自动加 `TEXT ` 前缀（旧输出不变）。
- `NotePanel.tsx`：新增 `const [justify, setJustify] = useState('');` 与“文本对齐”下拉
  （`drawing.note_panel.justify` + 4 个 option：默认空/左/中/右），派发
  `drawNoteCommand(x, y, text, leaderX, leaderY, border, height, angle, justify)`；
  非法/不选不派发（helper 返回 null 走既有 `drawing.note_panel.invalid`），保持单一 `cad_command` 漏斗与 `role="alert"`。
- `argument-bom-grammar.ts::isDrawNoteArgument`：JUSTIFY 关键字大小写不敏感，值仅 LEFT/CENTER/RIGHT
  大小写不敏感；缺值/非法值/重复返回 false；`TEXT` 标记/旧语法不变；未知名仍拒绝。

### 1.5 i18n 新键（11115 → 11120）

| 键 | zh-CN | en |
|---|---|---|
| `drawing.note_panel.justify` | 文本对齐 | Text alignment |
| `drawing.note_panel.justify_default` | 默认 | Default |
| `drawing.note_panel.justify_left` | 左 | Left |
| `drawing.note_panel.justify_center` | 居中 | Center |
| `drawing.note_panel.justify_right` | 右 | Right |

`drawing.note_panel.hint` 同步补充 `JUSTIFY LEFT|CENTER|RIGHT` 与 JUSTIFY 开头的 `TEXT ` 自动前缀
（键数不变）。

### 1.6 测试矩阵

Host `crates/cad-app/src/tests/drawing/drawnote_justify.rs`（5 项）：

| 测试 | 覆盖 |
|---|---|
| `justify_center_aligns_the_text_and_centers_the_border` | CENTER + BORDER：4 边框四角（left=21.75/right=48.25/bottom=199/top=204.5）、TEXT `h_align=Center`/position/height、5 对象、draw_order 800/795/layer 0/Paper、诊断逐字、revision+1、undo 移除 |
| `justify_right_aligns_the_text_and_ends_the_border_at_the_origin` | RIGHT：TEXT `h_align=Right`，边框 left=9.5/right=36/bottom=199/top=204.5、四边精确、诊断逐字 |
| `justify_left_matches_the_omitted_justify_geometry_verbatim` | None vs Some(Left) 三组（纯 TEXT、BORDER、BORDER+LEADER+HEIGHT 5+ANGLE 30）：对象数/type_key/layer/space/draw_order/geometry/诊断全等，`h_align=Left` |
| `justify_center_combines_with_border_height_and_angle` | CENTER+BORDER+HEIGHT 5+ANGLE 90：width=35、未旋转 [16.5,53.5]×[199,206]，旋转 90° 四边 `(36,181.5)→(36,218.5)→(29,218.5)→(29,181.5)→(36,181.5)`；`h_align=Center`、rotation 90°、5 对象、draw_order 序、5 mm 诊断逐字 |
| `justify_right_keeps_the_legacy_leader_and_arrow_geometry` | RIGHT vs LEFT + BORDER + LEADER [80,220]：8 对象、draw_order `[800,790,791,792,795×4]`、leader/两段箭头 geometry 逐对象相等且 leader 仍 `(35,200)→(80,220)`；RIGHT 边框仍以 x=35 结束 |

解析 `crates/cad-ui-core/src/session/tests/tests_commands/drawnote_justify_arguments.rs`（4 项）：

| 测试 | 覆盖 |
|---|---|
| `drawnote_justify_reads_left_center_and_right_case_insensitively` | 9 组大小写值解析为 `Some(Left/Center/Right)` 全 payload 相等；关键字大小写；未写 `None`；文本中 JUSTIFY 保持文本；`TEXT JUSTIFY LEFT foo` 字面文本且 `justify=None` |
| `drawnote_justify_works_with_height_angle_and_text_in_any_order` | 四种关键字顺序等价（height=5/angle=30/justify=Center）；BORDER+LEADER+JUSTIFY RIGHT+TEXT HEIGHT 5；`HEIGHT 5 JUSTIFY LEFT TEXT TEXT foo` → text `TEXT foo` + justify Left |
| `drawnote_justify_refusals_use_the_justify_and_note_argument_codes` | 7 非法值→`drawing.note_justify` 文案；5 缺值/重复→`drawing.note_argument` 文案含原文；5 空文本→`drawing.note_empty`；非法值先于空文本检查 |
| `drawnote_justify_reaches_the_host_and_old_forms_stay_unchanged` | 5 组合法经 session 解析不被语法拒绝；旧无 JUSTIFY payload `justify=None`；旧语法错误串逐字不变 |

前端：

- `drawing-note.test.ts` +2 测试：`drawNoteCommand emits JUSTIFY after ANGLE and before the text`
  （9 组输出/大小写/trim/leader+BORDER+HEIGHT+ANGLE 组合/空省略/6 非法值 null）、
  `drawNoteCommand prefixes literal TEXT for notes starting with JUSTIFY`（5 组）；
  面板源断言新增 `justify` state、9 参调用、5 键、`<select>` 与 4 `<option>`；目录键断言语义补齐 5 键精确值。
- `mechanical-note-justify.test.ts`（新，5 测试）：helper 顺序/空/非法；`isDrawNoteArgument` 8 接受/10 拒绝；
  面板 select/5 键/单 `cad_command` 漏斗；双目录 11120 键 + 5 键精确值 + hint 含 `JUSTIFY`；
  三份 TS 源码 ≤1000 行且无硬编码中文。
- `argument-bom.test.ts`：DRAWNOTE CASE accepted +7、refused +9。

### 1.7 旧测试同步（逐个旧 → 新）

| 文件/位置 | 旧 | 新 |
|---|---|---|
| `crates/cad-app/src/tests/drawing/drawnote_angle.rs` helper `DrawNoteInput` 字面量 | 无 `justify` 字段 | `justify: None,`（仅字段补齐，断言不变） |
| `crates/cad-app/src/tests/drawing/note.rs` 4 处 `DrawNoteInput` 字面量 | 无 `justify` 字段 | `justify: None,`（含 `note_with_height`；断言未改） |
| `crates/cad-app/tests/drawing_note.rs` 3 处 `DrawNoteInput` 字面量 | 无 `justify` 字段 | `justify: None,` |
| `crates/cad-app/tests/drawing_multisheet.rs` 1 处 `DrawNoteInput` 字面量 | 无 `justify` 字段 | `justify: None,` |
| `crates/cad-ui-core/src/session/tests/tests_commands/note_arguments.rs` 18 处 `DrawNoteInput` 字面量 | 无 `justify` 字段 | `justify: None,`（无断言改动） |
| `apps/desktop-ui/test/drawing-note.test.ts` 面板源正则 | `drawNoteCommand(x, y, text, leaderX, leaderY, border, height, angle)` | `drawNoteCommand(x, y, text, leaderX, leaderY, border, height, angle, justify)` |
| `apps/desktop-ui/test/drawing-note.test.ts` 目录键列表 | 9 键（无 justify） | 14 键（+5 justify 键，并断言精确值） |
| `apps/desktop-ui/test/table-list-exports.test.ts` | 两处 `11115` | 两处 `11120` |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts` | 测试名 `11115-key set` + 两处 `11115` | `11120-key set` + 两处 `11120` |
| `apps/desktop-ui/test/pending-copy.test.ts` | `TOTAL_KEYS = 11115` + 测试名 `11115-key set` | `TOTAL_KEYS = 11120` + `11120-key set` |
| `apps/desktop-ui/test/detail-scale.test.ts` | 测试名 `11115-key set` + 两处 `11115` | `11120-key set` + 两处 `11120` |
| `apps/desktop-ui/test/mechanical-hole-npt-thread.test.ts` | 两处 `11115`（含消息 `'the key count is 11115'`） | 两处 `11120`（消息 `'the key count is 11120'`） |
| `apps/desktop-ui/test/mechanical-hole-bspt-thread.test.ts` | 两处 `11115`（含消息） | 两处 `11120`（含消息） |
| `apps/desktop-ui/test/revision-table-export.test.ts` | 两处 `11115` | 两处 `11120` |
| `apps/desktop-ui/test/mechanical-hole-thread-groups.test.ts` | 测试名 `11115-key set` + 两处 `11115` | `11120-key set` + 两处 `11120` |

未放宽/删除任何旧断言；不写 JUSTIFY 的旧输出/几何/错误文案逐字保持。

### 1.8 静态核对

- `parse_drawnote_argument` 的 JUSTIFY 分支与 HEIGHT/ANGLE 同款 `while let Some(first)` 循环；
  重复检查在该关键字首次值校验前（重复报 `note_argument`，非法值报 `note_justify`）。
- `TextAlignH` 是 `Copy + PartialEq`；`DrawNoteInput` 派生 `PartialEq` 仍成立；
  `justify: Option<TextAlignH>` 不改变 payload/持久化 schema。
- 新模块与测试文件命名不含 `part<数字>`；所有 TS 为可剥离语法、相对导入显式 `.ts`。
- 修改的 Rust 文件已通过 `rustfmt --edition 2021 --check`（仅格式检查，非 cargo）。
- 全仓 i18n 总计断言只存在 8 个测试文件，已全部统一 11120；JSON 两目录 11120 键且 key 集相同。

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
  1 处结构定义 + 1 处解析构造 + 31 处测试/helper），但 `drawnote_argument.rs` 新模块的
  `use super::*` 可见性、`cad_domain::TextAlignH` 路径与 `drawnote_justify.rs` 的
  `use cad_domain::TextAlignH;` 仍需主控 `cargo check` 确认。
- 行为变更边界：`DRAWNOTE 35 200 JUSTIFY ...` 以前把 `JUSTIFY` 当文本，现在进入关键字形式；
  前端 helper 已对以 `JUSTIFY` 开头的文本自动加 `TEXT ` 前缀，但直接手写命令行的旧文本
  需要在前面加 `TEXT`（与 `HEIGHT`/`ANGLE` 既有歧义边界一致，已写入文档）。
- 错误码约定：`JUSTIFY` 缺值/重复为 `drawing.note_argument`，非法值为 `drawing.note_justify`
  （按 lane 要求实现）；若主控希望缺值也归 `drawing.note_justify`，需同步解析器与 4 个解析测试。
- 前端 `drawNoteCommand` 第 9 参为位置参数（保留了旧 8 参兼容）；若主控更希望 options 对象
  或 `drawNoteCommandWithOptions`，需同步 `drawing-note.test.ts` 与 `NotePanel.tsx` 的面板源断言。
- `argument-bom-grammar.ts` 的 `isDrawNoteArgument` 对 `JUSTIFY` 与 Rust 解析器同规则：
  `JUSTIFY CENTER` 无后续文本为 false；`TEXT JUSTIFY CENTER` 为 true。
- `drawing.note_panel.hint` 文案已更新（键数不变）；若并行 lane 修改同一 JSON 行需合并处理。
- `docs/compatibility.md` / `docs/mechanical-command-target.md` 由主控同步；历史轮次文档不追改。
- 前端测试未运行（未执行 npm test / tsc）；新增测试的 `readCatalog`/`readModule` 路径与
  正则转义按既有 `drawing-note.test.ts` 模式手工核对，仍由主控 npm test 确认。

## 主控验证修正（2026-12-29）

- 主控修复新测试编译错误：`drawnote_justify.rs` `let right: f64 = 35.0 + 1.0;` 显式类型；`section_letters.rs` `current_drawing` 返回 `(*app.workspace.documents[&DocumentId(1)].drawing).clone()`（`Arc<DrawingDatabase>` 解引用克隆）；`cargo fmt --all` 格式化。
- 主控验证：`cad-app --lib drawnote` 29 passed、`cad-app --lib section` 114、`cad-ui-core --lib note` 19、`cad-app --lib` 5556 / 3 ignored、`cad-ui-core --lib` 1641 / 1 ignored、10-crate clippy、fmt、`npm test` 6808 / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11120、file-size 7543、architecture 42）通过。
