# 机械设计域能力复刻第 223 轮：`DRAWNOTE [BORDER]` 可选矩形边框（lane `noteborder`，2026-12-28）

`DRAWNOTE` 增加可选的首词 `BORDER`：在注释文字外写 4 条纸面 `LINE` 组成矩形边框，
与文字/引线在同一事务、同一 `DrawingUndoRecord`、一个 revision/一步撤销；无 `BORDER`
时行为与诊断文案逐字不变。无新命令 ID/schema/minor/诊断码；payload
`DrawNoteInput` 新增 `border: bool`。

分支 `solidworks/r223-noteborder`，基于 main `6e36127a6`（含前 222 轮全部工作）。

**本 lane 未运行任何 cargo test/build/check、npm test/build/tsc 或截图**；只编辑文件，
并对改动 Rust 文件运行了 `rustfmt --edition 2021 --check`（纯格式检查，通过）。主控验证
命令见 §7。

## 1. 语法与 payload

- 语法（`crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs`，
  `parse_drawnote_argument`；`drawnote_argument` 调它并派发）：
  `DRAWNOTE [BORDER] x y [LEADER <tx> <ty>] <text>`。
- 首 token（`split_whitespace` 后第一个）`eq_ignore_ascii_case("BORDER")` 时消耗它并置
  `border = true`，余下继续原解析；其它情况 `border = false` 走原路径。`BORDER` 不在首
  位置时（如 `DRAWNOTE 10 20 BORDER`）仍是文本 `"BORDER"`、`border = false`（测试钉住）。
- `LEADER` 规则不变：两坐标后的首个余量 token 大小写不敏感等于 `LEADER` 即进入引线形式，
  必须后接两个有限数字且至少还剩一个文本 token；缺参/非数字/非有限仍按原
  `drawing.note_argument` / `drawing.note_leader` 拒绝，**没有**回退成纯文本（既有
  `note_arguments.rs` 旧测试 `"35 200 LEADER x 220 SEE"`/`"35 200 LEADER 80 NaN SEE"` 已钉住
  此行为，本轮保持）。
- 坐标、文本、leader 校验与错误码保持不变；唯一文案变化是语法串：
  `DRAWNOTE takes <x> <y> [LEADER <tx> <ty>] <text>` →
  `DRAWNOTE takes [BORDER] <x> <y> [LEADER <tx> <ty>] <text>`。
- `DrawNoteInput`（`crates/cad-app/src/app_drawing_note.rs`）新增 `pub border: bool`；仍
  `#[derive(Debug, Clone, PartialEq)]`。payload 不匹配文案：
  `DRAWNOTE takes a DrawNote { x, y, leader, text, border } payload`（旧为 `{ x, y, leader, text }`）。
- 新增纯解析函数 `parse_drawnote_argument(argument, text) -> Result<DrawNoteInput, String>`，
  由 `drawing_arguments.rs` 以 `pub(crate) use` 导出（供 `note_arguments.rs` 精确断言
  payload）；会话方法 `drawnote_argument` 的拒绝/派发路径不变（错误仍经 `refuse_argument`）。

## 2. 宿主边框几何、顺序与常量

`crates/cad-app/src/app_drawing_note.rs`：

- `NOTE_BORDER_ORDER = 795`（4 条边框 LINE 共用；落在引线带 `790..=792` 之后、注释 TEXT
  `800` 与符号带 `810` 之前；全仓 grep `app_drawing*`/`app_weldment*` 无其它 795 占用）。
- `NOTE_BORDER_PADDING = 1.0` mm；`NOTE_BORDER_WIDTH_FACTOR = 0.7`；
  `NOTE_HEIGHT = 3.5` mm（既有）。
- 估宽（确定性声明公式，无字体度量）：
  `width = trimmed_text.chars().count() as f64 * NOTE_HEIGHT * NOTE_BORDER_WIDTH_FACTOR`
  （即每个字符 0.7 × 3.5 mm；ASCII 与非 ASCII 同权；不做 clamp）。
- 矩形（纸面 mm）：
  `left = x - 1.0`，`bottom = y - 1.0`，
  `right = x + width + 1.0`，`top = y + 3.5 + 1.0`。
- 4 条纸面 LINE（layer 0、`SpaceId::Paper(layout)`、z = 0、`draw_order = 795`，复用
  `paper_line`），写入顺序/朝向固定：
  1. 底边 `(left, bottom) -> (right, bottom)`
  2. 右边 `(right, bottom) -> (right, top)`
  3. 顶边 `(right, top) -> (left, top)`
  4. 左边 `(left, top) -> (left, bottom)`
- 追加顺序 / `objects`：TEXT（800）→ 可选 leader LINE（790）→ 两条 V 箭头腿（791/792）→
  可选 4 条边框 LINE（795）。实体数：纯注释 1；有 leader 4；有 border 5；leader + border 8。
- 同一事务（label `drawnote`）、同一 `DrawingUndoRecord::entity_only` 的 patches、一个
  revision + 1；undo 一步移除全部实体，redo 全部恢复（cad-app 测试覆盖）。
- 校验顺序不变：payload → 活动空间为纸面（`drawing.no_sheet`）→ x/y 有限
  （`drawing.note_position`）→ leader 有限/不同于注释点（`drawing.note_leader`）→ 文本
  trim 非空（`drawing.note_empty`）/ ≤256 字节（`drawing.note_too_long`）/ 无控制字符
  （`drawing.note_text`）→ layout 存在（`drawing.no_sheet`）→ layer 0 存在
  （`drawing.missing_layer`）。边框不额外校验 on-sheet（与注释/leader 一致）。
- 诊断码保持 `drawing.note_created`。无 border 文案逐字不变：
  `DRAWNOTE: wrote a 3.5 mm paper annotation at ({x} , {y}){leader_detail}; background masks, symbols and associative attachment are NOT IMPLEMENTED`
  （`leader_detail` 为空或有引线时为 ` with a leader line and arrow to ({tx} , {ty})`）。
  `border = true` 时在 `leader_detail` 后追加 ` with a rectangular border (4 paper lines)`。

## 3. 前端

- `apps/desktop-ui/src/commands/argument-bom-grammar.ts::isDrawNoteArgument`：首 token
  大小写不敏感等于 `BORDER` 时跳过它，其余规则与旧一致（两有限坐标、`LEADER` 形式规则、
  非空文本尾部）；`DRAWNOTE BORDER 10 20` 因无文本被本地拒绝（对应 Rust `drawing.note_empty`）。
  无新选择子、`ARGUMENT_COMMANDS` 键数保持 326。
- `apps/desktop-ui/src/domains/drawing/note.ts`：
  `drawNoteCommand(x, y, text, leaderX = '', leaderY = '', border = false)`（可选参数加在
  末尾、默认 false，旧调用兼容）；`border = true` 输出
  `DRAWNOTE BORDER <x> <y> [LEADER <tx> <ty>] <note>`；坐标/文本/leader 校验不变。
- `apps/desktop-ui/src/domains/drawing/NotePanel.tsx`：新增 `border` state（默认 false）与
  `type="checkbox"` 的“边框”复选框（`t('drawing.note.border')`），提交时把 `border` 传给
  `drawNoteCommand(...)`；仍是唯一 `cad_command` invoke、`role="alert"` 本地错误文案。
- i18n：仅新增 1 键 `drawing.note.border`（zh-CN `边框` / en `Border`），两目录各 +1，
  总数 **11081 → 11082**。`draw.kind.*` 非 hint 标签 932 与 `HINT_COUNT` 752 不变，
  `ui-copy-clean-batch10` 的 LABEL_COUNT/digest 不变。

## 4. 既有测试同步（旧 → 新）

- `crates/cad-ui-core/src/session/tests/tests_commands/note_arguments.rs`
  - 语法文案断言 `error.contains("DRAWNOTE takes <x> <y> [LEADER <tx> <ty>] <text>")` →
    `error.contains("DRAWNOTE takes [BORDER] <x> <y> [LEADER <tx> <ty>] <text>")`。
  - 文件头注释 `DRAWNOTE x y [LEADER ...]` → `DRAWNOTE [BORDER] x y [LEADER ...]`。
- `crates/cad-app/src/tests/drawing/note.rs`：`note`、`note_with_leader` 两个
  `DrawNoteInput` 构造加 `border: false`；纯注释测试新增**精确诊断文案**断言（旧行为逐字
  保留，无旧断言放宽）。
- `crates/cad-app/tests/drawing_note.rs`：`note`、`note_with_leader` 两个构造加 `border: false`。
- `crates/cad-app/tests/drawing_multisheet.rs`：1 个 `DrawNoteInput` 构造加 `border: false`。
- `apps/desktop-ui/test/drawing-note.test.ts`：面板调用扫描正则
  `drawNoteCommand\(x, y, text, leaderX, leaderY\)` →
  `drawNoteCommand\(x, y, text, leaderX, leaderY, border\)`；键列表增 `drawing.note.border`。
- `apps/desktop-ui/test/pending-copy.test.ts`：`TOTAL_KEYS` 11081→11082，测试名
  `11081-key`→`11082-key`。
- `apps/desktop-ui/test/detail-ellipse-panel.test.ts`：测试名与 2 处计数 11081→11082。
- `apps/desktop-ui/test/detail-scale.test.ts`：测试名与 2 处计数 11081→11082。
- `apps/desktop-ui/test/table-list-exports.test.ts`：2 处计数 11081→11082。
- `argument-bom.test.ts`、`case-preserving-mechanical.test.ts`：DRAWNOTE 旧断言不改
  （无 BORDER 时语法/输出逐字不变），只追加 BORDER 用例。
- 未改：`mechanical-catalog.test.ts`、`catalog-mechanical.ts`、`command-domains.ts`、
  `ARGUMENT_COMMANDS` 精确键表（DRAWNOTE 已存在）、`command-text.ts`（`DRAWNOTE` 已在
  `CASE_PRESERVING_ARGUMENTS`）、`ui-copy-clean-batch5/10`。

## 5. 新测试矩阵

Rust `crates/cad-ui-core/src/session/tests/tests_commands/note_arguments.rs`：
- `drawnote_parses_a_leading_border_into_the_payload_flag`：`parse_drawnote_argument`
  精确比较 payload——纯形式 `border=false`；`BORDER 35 200 NOTE` → `border=true`；
  小写 `border` + 小数/负坐标/内部多空格 → `border=true` 且文本保留；`BORDER ... LEADER 80 220 SEE DETAIL`
  → `leader=Some`、`border=true`；`35 200 BORDER` → 文本 `"BORDER"`、`border=false`。
- `drawnote_border_form_keeps_the_plain_grammar_after_the_keyword`：`BORDER`/`border`/`Border`
  形式（含 LEADER、`35 200 BORDER`）通过会话解析（空白 session 下到 host 报 `drawing.no_sheet`，
  不属语法码）；拒绝矩阵 `BORDER`（`note_argument`）、`BORDER 35`（`note_argument`）、
  `BORDER x 200 NOTE`（`note_position`）、`BORDER 35 200`（`note_empty`）、
  `BORDER 35 200 LEADER` / `... LEADER 80` / `... LEADER x 220 SEE`（`note_argument`）；
  `BORDER 35` 的错误含新语法串 `[BORDER]`。
- 既有 `normalize_command`/`typed_command_argument`/`ARGUMENT_SELECTORS` 断言未受影响（DRAWNOTE 已是选择子）。

Rust `crates/cad-app/src/tests/drawing/note.rs`：
- `drawnote_border_wraps_the_text_box_in_four_paper_lines`：`border=true` 无 leader，
  `objects.len()==5`；TEXT（800、文本/位置）；4 条 LINE（`AcDbLine`、layer 0、
  `Paper(LayoutId(1))`、`draw_order 795`、`z=0`、按底/右/顶/左精确端点）；诊断含
  `rectangular border`；revision + 1；undo 一步移除 5 个 id；redo 全部恢复。
- `drawnote_border_with_leader_keeps_text_leader_then_border_order`：`objects.len()==8`，
  顺序 TEXT(800)/leader(790)/arrow(791,792)/border×4(795)，leader 端点与矩形精确；
  revision + 1；undo/redo 全部 8 个 id。
- `drawnote_border_refusals_write_nothing`：无图纸（`drawing.no_sheet`）、空文本
  （`drawing.note_empty`）、NaN x（`drawing.note_position`）、NaN leader 与重合 leader
  （`drawing.note_leader`）；revision 不变。
- `drawnote_payload_mismatch_names_the_border_field`：`CommandPayload::None` →
  `drawing.note_payload`，消息含 `DrawNote { x, y, leader, text, border }`，revision 不变。
- 旧 `drawnote_writes_one_paper_text_and_undoes_in_one_step` 增补精确文案断言（无 BORDER）。

Rust `crates/cad-app/tests/drawing_note.rs`：
- `border_note_lines_survive_save_and_reinstall`：MakeDrawing 后 `border_note` 使纸面 LINE
  数 +4；`snapshot_document` → `install_snapshot` 后计数不变，TEXT `FRAME NOTE` 仍存在。

前端：
- `apps/desktop-ui/test/drawing-note.test.ts`：新增
  `drawNoteCommand emits DRAWNOTE BORDER with and without a leader`（无/有 leader、小写/空白
  归一、`border=false` 与旧一致、半填 leader/空文本/非法坐标/超长/控制字符仍 null）；
  面板源扫描加 `border` state、`drawNoteCommand(..., border)`、`drawing.note.border`、
  `type="checkbox"`、`checked={border}`、`setBorder(event.currentTarget.checked)`；目录键
  检查含 `drawing.note.border` 且 zh=`边框`/en=`Border`。
- `apps/desktop-ui/test/drawing-domain.test.ts`：追加
  `drawNoteCommand(35, 200, 'NOTE', '', '', true) === 'DRAWNOTE BORDER 35 200 NOTE'`。
- `apps/desktop-ui/test/argument-bom.test.ts`：DRAWNOTE `CASES` 加 accepted
  `BORDER 10 20 Note`、`border 10 20 Note`、`BORDER 10 20 leader 1 2 Note`、
  `border 10 20 LEADER 1 2 A B`、`10 20 BORDER`；refused 加 `BORDER`、`BORDER 10`、
  `BORDER 10 20`、`BORDER x 20 Note`、`BORDER 10 20 LEADER`、`... LEADER 1`、
  `... LEADER 1 2`、`... LEADER x 2 Note`；`ADMITTED` 加 4 行（大写首 BORDER、BORDER+LEADER、
  `10 20 BORDER`、`drawnote border 10 20 Text` → `DRAWNOTE border 10 20 Text`，selector 大写 +
  tail 原样）；`REFUSED` 加 `DRAWNOTE BORDER 10 20`、`DRAWNOTE BORDER 10 20 LEADER 1 2`。
- `apps/desktop-ui/test/case-preserving-mechanical.test.ts`：追加
  `sent('drawnote border 10 20 Hello') === 'DRAWNOTE border 10 20 Hello'`、
  `sent('drawnote BORDER 10 20 Hello') === 'DRAWNOTE BORDER 10 20 Hello'`、
  `sent('drawnote BORDER 10 20 leader 30 40 See Detail A')` 原样 tail；准入列表加 2 行。

## 6. 改动文件与行数

| 文件 | 行数 | 内容 |
|---|---|---|
| `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs` | 839 | 新语法、`parse_drawnote_argument`、payload `border` |
| `crates/cad-ui-core/src/session/drawing_arguments.rs` | 63 | 导出 `parse_drawnote_argument` |
| `crates/cad-app/src/app_drawing_note.rs` | 311 | `DrawNoteInput.border`、边框常量/几何/顺序、文案 |
| `crates/cad-ui-core/src/session/tests/tests_commands/note_arguments.rs` | 244 | 语法断言同步 + 2 个新测试 |
| `crates/cad-app/src/tests/drawing/note.rs` | 561 | 构造加 `border: false` + 4 个新测试 + 精确文案 |
| `crates/cad-app/tests/drawing_note.rs` | 273 | 构造加 `border: false` + 1 个持久化测试 |
| `crates/cad-app/tests/drawing_multisheet.rs` | 232 | 构造加 `border: false` |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | 11084 / 11084 | 各 +1 键 `drawing.note.border`（11081→11082） |
| `apps/desktop-ui/src/commands/argument-bom-grammar.ts` | 551 | `isDrawNoteArgument` 可选首 `BORDER` |
| `apps/desktop-ui/src/domains/drawing/note.ts` | 32 | `drawNoteCommand(..., border = false)` |
| `apps/desktop-ui/src/domains/drawing/NotePanel.tsx` | 85 | 边框复选框 + 传参 |
| `apps/desktop-ui/test/drawing-note.test.ts` | 181 | border 输出/面板/文案断言 |
| `apps/desktop-ui/test/argument-bom.test.ts` | 430 | BORDER 准入/拒绝矩阵 |
| `apps/desktop-ui/test/case-preserving-mechanical.test.ts` | 178 | BORDER tail 大小写保留 |
| `apps/desktop-ui/test/drawing-domain.test.ts` | 347 | +1 border 断言 |
| `apps/desktop-ui/test/pending-copy.test.ts` 等 4 个计数测试 | — | 11081→11082 |
| `AGENTS.md` | 511 | DRAWNOTE 句更新（语法/边框/估宽/padding/order） |
| `docs/validation-mechanical-ui-r223-noteborder.md` | 本文件 | 验证 NOT RUN |

未改：命令 ID/schema/minor、诊断码、插件、依赖、`docs/compatibility.md`、
`docs/mechanical-command-target.md`（主控负责）。

## 7. 主控验证命令（本 lane 均 NOT RUN）

```bash
cargo test -p cad-ui-core --lib note --locked
cargo test -p cad-app --lib note --locked
cargo test -p cad-app --test drawing_note --locked
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo fmt --all -- --check
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
(cd apps/desktop-ui && npm test && npm run build)
```

（前端单测可先跑 `node --test test/drawing-note.test.ts test/argument-bom.test.ts
test/case-preserving-mechanical.test.ts test/drawing-domain.test.ts test/pending-copy.test.ts
test/detail-ellipse-panel.test.ts test/detail-scale.test.ts test/table-list-exports.test.ts`。）

## 8. 风险点

- 边框宽度是声明估宽（每字符 0.7 × 3.5 mm，ASCII/CJK 同权、无字体度量、无 clamp），不是
  真实字形宽度；宽字形可能超出边框。文档与常量注释已明示“估计值”。
- `DRAWNOTE 10 20 BORDER` 把 `BORDER` 当普通文本（无边框）；只有首 token 是 `BORDER`
  才启用边框。首词 `BORDER` 文本无法用该语法表达（需改写文本或未来引号转义）。
- `LEADER` 后接非数字/缺参仍按旧行为拒绝而不是回退成纯文本（既有语义，未改）。
- 未做 on-sheet 边界检查（与注释/leader 一致），边框可能超出图纸范围。
- `NOTE_BORDER_ORDER = 795` 被 4 条边框 LINE 共用；当前全仓无冲突，若后续占用该值需
  重新分配。
- 前端 `NotePanel` 的 hint/invalid 文案未提“边框”（本轮按要求只新增 1 键标签）；旧文案
  对校验仍成立。
- `drawnote_argument` 重构成调用 `parse_drawnote_argument`，错误仍走 `refuse_argument`，
  派发行为不变；`parse_drawnote_argument` 新增为 `pub(crate)`。
- 本 lane 全部测试/构建 NOT RUN，以 §7 主控结果为准。
