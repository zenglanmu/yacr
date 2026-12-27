# 机械设计域 UI / 能力复刻第 233 轮（lane `noteheight`）验证记录（NOT RUN）

本 lane 只编辑文件，**未运行** cargo test/build/check、npm test/build/tsc、任何截图或门禁；全部验证由主控执行。

## 1. 范围

`DRAWNOTE [BORDER] x y [LEADER <tx> <ty>] [HEIGHT <mm>] <text>` 支持可选文字高度。
缺省 3.5 mm 保持既有行为、几何、诊断与测试逐字不变。无新命令 ID / schema / `.ymodel` minor /
插件 / 依赖。

- `crates/cad-app/src/app_drawing_note.rs`（326 行）：
  - `DrawNoteInput` 新增 `pub height: Option<f64>`（`None` = 默认 3.5 mm；字段文档注明
    有限且 `0 < height <= 1000`）；新增 `NOTE_MAX_HEIGHT = 1000.0`；`NOTE_HEIGHT = 3.5`
    保留为默认值。
  - `draw_note` 在文本（空/长度/控制字符）校验之后、文档实体写入之前取
    `let height = input.height.unwrap_or(NOTE_HEIGHT);`，校验
    `height.is_finite() && height > 0.0 && height <= 1000.0`，否则
    `drawing.note_height: DRAWNOTE HEIGHT must be finite, greater than 0 and at most 1000; got {height}`，
    零写入/零修订。
  - TEXT 实体 `height` 用该值（`wrap_width`、`width_factor`、draw_order 800 不变）。
  - 边框（`border = true`）：`width = chars × height × 0.7`、`top = y + height + 1.0`，
    `left = x - 1`、`bottom = y - 1`、`right = x + width + 1` 与 padding 1.0 不变；
    draw_order 795、顺序底/右/顶/左、对象数不变。
  - 引线/箭头几何不变：起点仍注释插入点，长度 3.0 mm、±15°，不随高度缩放。
  - 诊断消息 `DRAWNOTE: wrote a {height} mm paper annotation ...`；默认 3.5 渲染仍为
    `3.5 mm` 逐字保持；自定义 5.0 渲染为 `5 mm`。
  - payload 不匹配文案更新为
    `DRAWNOTE takes a DrawNote { x, y, leader, text, border, height } payload`。

- `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs`（880 行）：
  - `parse_drawnote_argument` 在可选 `LEADER <tx> <ty>` 之后、文本之前解析可选
    `HEIGHT <mm>`：剩余首词大小写不敏感等于 `HEIGHT` 时进入高度形式；下一词缺失、非
    f64、非有限、`<= 0` 或 `> 1000` 均报
    `drawing.note_height: DRAWNOTE HEIGHT must be finite, greater than 0 and at most 1000; got {text}`。
  - 成功 `height = Some(value)`；文本为其余词以单空格 join（沿用既有折叠规则）。
    `HEIGHT 5` 后无文本报 `drawing.note_empty`。
  - `HEIGHT` 仅在坐标/可选 `LEADER` 之后、文本之前作为关键字；首词为 `HEIGHT` 时一律按
    关键字尝试解析，后续不是合法数值即拒绝（文本以 `HEIGHT` 开头无法直接表达）；
    `HEIGHT` 在文本之后仍是文本。
  - 两处缺参错误文案更新为
    `drawing.note_argument: DRAWNOTE takes [BORDER] <x> <y> [LEADER <tx> <ty>] [HEIGHT <mm>] <text>; got {text}`。
  - 构造 `DrawNoteInput { x, y, leader, text, border, height }`。

## 2. 前端

- `apps/desktop-ui/src/domains/drawing/note.ts`（42 行）：`drawNoteCommand` 新增第 7 参
  `height: string | number = ''`。空串/空白/未给视为默认（不输出 `HEIGHT`）；非空时转
  `Number` 并要求有限、`> 0`、`<= 1000`，否则返回 `null`。canonical 文本：
  `DRAWNOTE [BORDER] x y [LEADER tx ty] [HEIGHT h] text`（`HEIGHT` 在 `LEADER` 后、文本前；
  数字用 JS 默认字符串）；既有 6 参调用输出与旧逐字一致。
- `apps/desktop-ui/src/domains/drawing/NotePanel.tsx`（90 行）：新增 `height` state（默认
  `''`）与文字高度数字输入（`drawing.note_panel.height`，`step="any"`，可留空），调用
  `drawNoteCommand(x, y, text, leaderX, leaderY, border, height)`；保持单一
  `cad_command` invoke 与 `role="alert"`。
- `apps/desktop-ui/src/commands/argument-bom-grammar.ts`（`isDrawNoteArgument`）：镜像
  Rust 解析（`LEADER` 后可选 `HEIGHT` 后一个 `isFiniteDecimal` 且 `0 < h <= 1000`，
  再要求非空文本尾；`HEIGHT` 仅在关键字位置生效）。
- `apps/desktop-ui/src/commands/command-text.ts`：DRAWNOTE 文本保留注释补充 `HEIGHT`
  关键字/数值为大小写不敏感/数字，保留尾部大小写的既有行为不变。
- i18n 两目录各 +1 键 `drawing.note_panel.height`（zh `文字高度（毫米，可选）` /
  en `Text height (mm, optional)`）；`drawing.note_panel.invalid` 更新为含高度规则
  （zh：`注释需要有限坐标、1–256 字节文字（无换行）；文字高度需大于 0 且不超过 1000 毫米；引线目标必须成对、有限且不同于注释位置。`；
  en：`A note needs finite coordinates and 1–256 bytes of text (no line breaks); the text height must be greater than 0 and at most 1000 mm; leader targets must be a paired, finite point distinct from the note position.`）。
  总数 11090 → **11091**；`drawing.note_panel.hint` 未改；`draw.kind` 计数/digest 不变。

## 3. 文档

- `AGENTS.md`：DRAWNOTE 句补 `[HEIGHT <mm>]`、默认 3.5 mm、`0 < h <= 1000`、TEXT height、
  边框宽/顶边公式、leader/箭头长度 3.0 不随高度缩放、诊断按实际高度渲染、`HEIGHT` 关键字
  歧义边界与 `drawing.note_height`。
- `docs/compatibility.md` / `docs/mechanical-command-target.md` 由主控写，本 lane 未改。
- 已写验证文档 `docs/validation-mechanical-ui-r233-noteheight.md`（本文件，NOT RUN）。

## 4. 测试

### Rust

- `crates/cad-ui-core/src/session/tests/tests_commands/note_arguments.rs`（383 行）：
  - 旧测试同步：`assert_parsed` 拒绝码列表补 `drawing.note_height`；
    `DRAWNOTE takes [BORDER] <x> <y> [LEADER <tx> <ty>] <text>` →
    `...[LEADER <tx> <ty>] [HEIGHT <mm>] <text>`（2 处循环 + border 1 处）；
    5 处 `DrawNoteInput` 字面量补 `height: None`。
  - 新增 `drawnote_height_form_reads_one_positive_height_before_the_text`：`HEIGHT 5`、
    小写 `height 5.5`、`LEADER ... HEIGHT 5`、`BORDER ... LEADER ... HEIGHT 5`、
    `NOTE HEIGHT 5`（文本内 HEIGHT 不被消费，height None）。
  - 新增 `drawnote_height_refusals_keep_the_height_code_and_do_not_fall_back_to_text`：
    缺值/非数/0/-1/1000.1/NaN/inf 及带 `LEADER`/`BORDER` 变体均 `drawing.note_height`；
    `HEIGHT 5` 后无文本（含 LEADER/BORDER 变体）均 `drawing.note_empty`；
    合法高度矩阵通过语法。
- `crates/cad-app/src/tests/drawing/note.rs`（805 行）：
  - 旧测试同步：3 个 helper 字面量补 `height: None`；payload 不匹配文案断言
    `DrawNote { x, y, leader, text, border }` → `... border, height }`。
  - 新增 `drawnote_height_scales_the_text_and_border_but_not_the_leader`：`Some(5.0)` +
    border + leader：8 对象、TEXT height 5、draw_order 800/790/791/792/795、引线端点与
    3.0 mm 箭头（±15°）、边框宽 `chars×5.0×0.7` 与 top `y+5.0+1.0`、诊断含
    `wrote a 5 mm paper annotation ... with a leader line and arrow to (80 , 220) with a rectangular border (4 paper lines)`、
    单事务 revision +1、一步 undo 全移除。
  - 新增 `drawnote_height_without_border_scales_only_the_text`：`Some(2.5)` 无 border/leader：
    1 个 TEXT、height 2.5、draw_order 800、诊断 `wrote a 2.5 mm ...`（无 leader/border 后缀）。
  - 新增 `drawnote_default_and_explicit_default_height_are_identical`：`None` 与
    `Some(3.5)` 的诊断消息/对象数/每个实体 geometry+draw_order 一致，默认消息 `3.5 mm`。
  - 新增 `drawnote_refuses_invalid_heights_with_zero_writes_and_no_revision`：
    `0`/`-1`/`1000.1`/`NaN`/`INFINITY`/`NEG_INFINITY` → `drawing.note_height` 且 revision
    与实体数不变。
- `crates/cad-app/tests/drawing_note.rs`：3 处 `DrawNoteInput` 字面量补 `height: None`。
- `crates/cad-app/tests/drawing_multisheet.rs`：1 处 `DrawNoteInput` 字面量补 `height: None`。

### 前端

- `apps/desktop-ui/test/drawing-note.test.ts`（236 行）：
  - 旧测试同步：panel 调用扫描正则
    `drawNoteCommand(x, y, text, leaderX, leaderY, border)` →
    `drawNoteCommand(x, y, text, leaderX, leaderY, border, height)`；键列表补
    `drawing.note_panel.height`。
  - 新增 HEIGHT 输出矩阵（无/有 leader、border、`1000`、空串/空白忽略、旧 6 参无
    HEIGHT）；拒绝矩阵（`0`/`-1`/`1000.1`/`NaN`/`Infinity`/`x` 及数值形式、leader+border）。
  - 新增 source 断言：`height` state、`drawing.note_panel.height`、高度 number 输入。
  - 新增双语文案断言：高度键含“高度/height”；invalid 含“高度/height”。
- `apps/desktop-ui/test/drawing-domain.test.ts`：note 用例新增 HEIGHT 输出与拒绝断言。
- `apps/desktop-ui/test/argument-bom.test.ts`：
  - DRAWNOTE 语法矩阵 accepted +6（HEIGHT、leader+HEIGHT、BORDER+HEIGHT、
    `HEIGHT 1000`、文本后 HEIGHT）、refused +10（缺值/无文本/非数/0/-1/1000.1/NaN 及
    `LEADER`/`BORDER` 变体）。
  - `ADMITTED` +3（`DRAWNOTE 10 20 HEIGHT 5 Note`、
    `DRAWNOTE 10 20 LEADER 1 2 HEIGHT 5 Note`、
    `DRAWNOTE BORDER 10 20 LEADER 1 2 HEIGHT 5 Note`）。
  - `REFUSED` +2（`DRAWNOTE 10 20 HEIGHT 5`、`DRAWNOTE 10 20 HEIGHT 0 Note`）。
- `apps/desktop-ui/test/case-preserving-mechanical.test.ts`：DRAWNOTE 段落新增 2 个
  `sent` 断言（`height 5`、`leader ... HEIGHT 5`）保留键入大小写。
- i18n 总数同步 11090 → 11091：`pending-copy.test.ts`（`TOTAL_KEYS` + 测试名）、
  `detail-ellipse-panel.test.ts`（3 处 + 测试名）、`detail-scale.test.ts`（3 处 + 测试名）、
  `revision-table-export.test.ts`（2 处）、`table-list-exports.test.ts`（2 处）。
  `ui-copy-clean-batch*` / `draw.kind` 计数与 digest 未改。

## 5. 文件行数

| 文件 | 行数 |
|---|---|
| `crates/cad-app/src/app_drawing_note.rs` | 326 |
| `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs` | 880 |
| `crates/cad-ui-core/src/session/tests/tests_commands/note_arguments.rs` | 383 |
| `crates/cad-app/src/tests/drawing/note.rs` | 805 |
| `apps/desktop-ui/src/domains/drawing/note.ts` | 42 |
| `apps/desktop-ui/src/domains/drawing/NotePanel.tsx` | 90 |
| `apps/desktop-ui/test/drawing-note.test.ts` | 236 |
| `apps/desktop-ui/test/argument-bom.test.ts` | 457 |

均 ≤ 1000；未碰 `app_drawing_detail.rs`（998）、`argument-commands.ts`（999）、
`mechanical-help-center.test.ts`（989）、`mechanical-hole.test.ts`（992）。

## 6. 主控验证命令

```bash
cargo test -p cad-ui-core --lib note
cargo test -p cad-app --lib note
cargo check -p cad-app -p cad-ui-core --all-targets --locked
# clippy 10 crate
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-architecture.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py && python3 scripts/test-check-file-naming.py
python3 scripts/check-command-docs.py && python3 scripts/test-check-command-docs.py
python3 scripts/check-i18n.py
```

## 7. 风险点 / 边界

- `HEIGHT` 仅坐标/可选 `LEADER` 之后、文本之前作关键字；文本以 `HEIGHT` 开头无法直接表达
  （与既有 `LEADER`/`BORDER` 歧义边界一致），已由测试钉住。
- 边框估宽仍是声明值（每字符 `0.7 × height`，ASCII/CJK 同权，无字体度量）。
- 无 on-sheet 边界检查；高度 1000 mm 本身不校验是否越出图纸。
- 诊断消息用 f64 `{}` 渲染：`5.0` → `5`、`3.5` → `3.5`；测试钉住 `3.5 mm` 与 `5 mm`。
- 本 lane 未运行任何测试/构建/截图；全部结论待主控执行验证。
