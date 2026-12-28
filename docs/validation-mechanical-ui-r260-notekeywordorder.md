# 机械设计域能力复刻第 260 轮：`DRAWNOTE` 的 `HEIGHT` 与 `ANGLE` 关键字任意顺序、各至多一次（lane `notekeywordorder`，2026-12-28）

**验证状态：NOT RUN。** 本 lane 只编辑文件，未运行任何 `cargo test` / `cargo test --lib` / `cargo check` /
`cargo build`、`npm test` / `npm run build` / `tsc` 或截图；下列测试与门禁结果由主控在合并后运行并记录。
唯一的脚本动作是编辑后用 `python3` 校验两份 i18n JSON 可解析、键集一致并做文案旧词正则自检；
`git diff --check` 通过（无空白错误）。

分支：`solidworks/r260-notekeywordorder`；基线：`main` `6ffccd8d4`（含前 259 轮）。

## 1. 改动文件

| 文件 | 变化 |
|---|---|
| `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs` | 957→**970 行**：`parse_drawnote_argument` 的固定 `HEIGHT` 块 + 固定 `ANGLE` 块改为循环解析（见 §2）；doc 注释改为“任意顺序、各至多一次”；`DRAWNOTE takes ...` 语法串保持原样不变（旧语法断言不动） |
| `apps/desktop-ui/src/commands/argument-bom-grammar.ts` | 596→**609 行**：`isDrawNoteArgument` 由固定 `HEIGHT` 后 `ANGLE` 改为循环识别两个关键字（大小写不敏感、每个至多一次、见 §3）；doc 注释同步 |
| `apps/desktop-ui/src/domains/drawing/note.ts` | 52→**54 行**：仅注释更新（helper 仍输出 canonical `HEIGHT` 后 `ANGLE`；运行时代码/输出字符串不变） |
| `crates/cad-ui-core/src/session/tests/tests_commands/note_arguments.rs` | 531→**685 行**：新增 2 个测试（见 §4）；旧测试全部保持、未改动 |
| `crates/cad-app/src/tests/drawing/drawnote_angle.rs` | 654→**816 行**：新增 `height_and_angle_work_in_either_order`（见 §5）；旧测试全部保持、未改动 |
| `apps/desktop-ui/test/argument-bom.test.ts` | 486→**505 行**：`ADMITTED` +7 条、`REFUSED` +12 条（见 §6）；旧用例未改动 |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | 仅更新既有 `drawing.note_panel.hint`：命令行 `HEIGHT <mm>` 与 `ANGLE <deg>` 在文本前任意顺序、各至多一次；键数不变 **11105**、键集一致、无新增/删除键 |
| `AGENTS.md` | `DRAWNOTE` 句更新：`HEIGHT`/`ANGLE` 任意顺序、各至多一次；首个非关键字词开始文本；缺值/非法值保持 `drawing.note_height`/`drawing.note_angle`；重复按 `drawing.note_argument` 拒绝；文本以 `HEIGHT` 或 `ANGLE` 开头仍无法直接表达（旧歧义一致） |
| `docs/validation-mechanical-ui-r260-notekeywordorder.md` | 本文件（NOT RUN） |

无新命令 ID/参数/schema/minor/插件/依赖/i18n 键；`docs/compatibility.md` 与
`docs/mechanical-command-target.md` 由主控更新。

## 2. 解析循环规则（`parse_drawnote_argument`）

`BORDER`（仅最前，任意大小写）→ `x y`（两个有限数）→ 可选 `LEADER <tx> <ty>`（在关键字前、两个有限数）→
循环：

```
let mut height = None;
let mut angle = None;
let mut note_words = tail;
loop {
    let Some(first) = note_words.first() else { break; };
    if first.eq_ignore_ascii_case("HEIGHT") {
        if height.is_some() { return Err(重复错误); }
        // 原 HEIGHT 校验：缺值/非数/非有限/<=0/>1000 → drawing.note_height
        height = Some(value); note_words = &note_words[2..]; continue;
    }
    if first.eq_ignore_ascii_case("ANGLE") {
        if angle.is_some() { return Err(重复错误); }
        // 原 ANGLE 校验：缺值/非数/非有限 → drawing.note_angle
        angle = Some(value); note_words = &note_words[2..]; continue;
    }
    break;
}
let note = note_words.join(" ");
if note.trim().is_empty() { return Err("drawing.note_empty: DRAWNOTE needs annotation text".into()); }
```

- 关键字判断大小写不敏感（`eq_ignore_ascii_case`）；`HEIGHT`/`ANGLE` 各至多一次，任意顺序：
  `HEIGHT 5 ANGLE 30 TEXT` 与 `ANGLE 30 HEIGHT 5 TEXT` 都构造同一个 `DrawNoteInput`
  （`height: Some(5.0), angle: Some(30.0), text: "TEXT"`）。
- **重复检测时机**：`height.is_some()` / `angle.is_some()` 在读取第二个值之前检查，因此
  `HEIGHT 5 HEIGHT 6 text`、`ANGLE 30 ANGLE 40 text`、`HEIGHT 5 ANGLE 30 HEIGHT 7 text`、
  `ANGLE 30 HEIGHT 5 ANGLE 40 text` 都在第二次关键字处立即拒绝，错误为
  `drawing.note_argument: DRAWNOTE accepts HEIGHT and ANGLE at most once each; got {text}`
  （`{text}` 为原始整行，如 `DRAWNOTE 35 200 HEIGHT 5 HEIGHT 6 NOTE`）。
  重复检测不加新错误码，仍用既有 `drawing.note_argument` 前缀。
- **缺值/非法值优先**：关键字尚未出现过时先报告它自己的值错误（`height.is_some()`/`angle.is_some()`
  为 false，重复检查不触发）：`HEIGHT HEIGHT text` → 第一次 `HEIGHT` 的下一词 `HEIGHT` 不是数值 →
  `drawing.note_height`；`ANGLE ANGLE text` → `drawing.note_angle`；`ANGLE 30 HEIGHT` →
  `drawing.note_height`（缺值）；`HEIGHT 5 ANGLE` → `drawing.note_angle`（缺值）；
  `ANGLE 30 HEIGHT 0 text` → `drawing.note_height`；`HEIGHT 5 ANGLE abc text` → `drawing.note_angle`。
- **空文本**：消耗完关键字后无剩余词（`ANGLE 30 HEIGHT 5`、`BORDER 35 200 LEADER 80 220 ANGLE 30 HEIGHT 5`）
  → 循环结束 → `drawing.note_empty: DRAWNOTE needs annotation text`。
- **文本**：关键字之后的第一个非关键字词开始文本，其余词（包括后续出现的 `HEIGHT`/`ANGLE`）全部是文本：
  `35 200 NOTE HEIGHT 5 ANGLE 30` → `text == "NOTE HEIGHT 5 ANGLE 30"`、`height: None, angle: None`；
  `35 200 ANGLE 30 NOTE HEIGHT 5` → `text == "NOTE HEIGHT 5"`、`angle: Some(30.0)`、`height: None`。
- **歧义边界与旧行为一致**：`HEIGHT` 或 `ANGLE` 作为文本首词（坐标/`LEADER` 之后）仍无法直接表达，
  其后必须是合法数值/有限数，否则按 `drawing.note_height`/`drawing.note_angle` 拒绝；`BORDER` 只在最前
  生效，其它位置的 `BORDER` 仍是文本；`LEADER` 规则不变。
- 错误消息里的语法串**保持**旧串
  `DRAWNOTE takes [BORDER] <x> <y> [LEADER <tx> <ty>] [HEIGHT <mm>] [ANGLE <deg>] <text>; got {text}`
  不变，所以旧语法断言（`note_arguments.rs` 两处）不需要修改；可接受顺序由 doc 注释与测试钉住。

## 3. 前端语法（`isDrawNoteArgument`）

先解析可选 `BORDER`、两个有限坐标、可选 `LEADER` + 两个有限坐标（与旧逻辑相同），然后：

```
let seenHeight = false;
let seenAngle = false;
for (;;) {
  const keyword = rest[noteStart]?.toUpperCase();
  if (keyword === 'HEIGHT') {
    if (seenHeight) return false;
    seenHeight = true;
    if (rest.length < noteStart + 2) return false;
    if (!isFiniteDecimal(rest[noteStart + 1])) return false;
    if (Number(rest[noteStart + 1]) <= 0 || > 1000) return false;
    noteStart += 2; continue;
  }
  if (keyword === 'ANGLE') {
    if (seenAngle) return false;
    seenAngle = true;
    if (rest.length < noteStart + 2) return false;
    if (!isFiniteDecimal(rest[noteStart + 1])) return false;
    noteStart += 2; continue;
  }
  break;
}
return rest.slice(noteStart).join(' ').trim().length > 0;
```

- 返回 boolean，与旧函数同契约；`isFiniteDecimal` 仍是唯一数值形状判定（拒绝 `NaN`/`inf`/`1e999` 等非有限
  十进制），没有新增数值串解析差异；重复关键字、缺值、非法值、空文本都返回 `false`（前端 `command.unsupported`），
  具体错误码与文案仍由宿主给出。
- `HEIGHT` 必须有限且 `0 < h <= 1000`；`ANGLE` 必须有限；出现顺序任意、每个至多一次；首个非关键字词开始文本，
  文本中的 `HEIGHT`/`ANGLE` 不影响判定（例如 `DRAWNOTE 10 20 ANGLE 30 Note HEIGHT 5` 被接受）。
- 关键字大小写不敏感（`toUpperCase()`）。

## 4. 新增测试矩阵（`note_arguments.rs`）

1. `drawnote_height_and_angle_keywords_work_in_either_order`：
   - `HEIGHT 5 ANGLE 30 SEE DETAIL` 与 `ANGLE 30 HEIGHT 5 SEE DETAIL` 解析为完全相等的 `DrawNoteInput`
     （`height: Some(5.0), angle: Some(30.0), text: "SEE DETAIL"`）；
   - `ANGLE -45 HEIGHT 7.5 NOTE` → `angle: Some(-45.0), height: Some(7.5), text: "NOTE"`；
   - `BORDER 35 200 LEADER 80 220 ANGLE 1e2 HEIGHT 5 NOTE` → `border: true, leader: Some([80.0, 220.0]),
     height: Some(5.0), angle: Some(100.0), text: "NOTE"`；
   - `ANGLE 30 NOTE`（无 `HEIGHT`）→ `height: None, angle: Some(30.0)`；
   - 小写/混合大小写 `angle 30 height 5`、`Height 5 Angle 30` 与对应大写形式解析结果相等；
   - `NOTE HEIGHT 5 ANGLE 30` → 整段为文本、两关键字都不生效；
   - `ANGLE 30 NOTE HEIGHT 5` → `angle: Some(30.0)`、`height: None`、`text: "NOTE HEIGHT 5"`。
2. `drawnote_repeated_height_or_angle_keywords_are_refused`：
   - 重复：`HEIGHT 5 HEIGHT 6 NOTE`、`ANGLE 30 ANGLE 40 NOTE`、`ANGLE 30 HEIGHT 5 ANGLE 40 NOTE`、
     `HEIGHT 5 ANGLE 30 HEIGHT 7 NOTE`、`height 5 HEIGHT 6 NOTE`、
     `BORDER 35 200 LEADER 80 220 ANGLE 0 ANGLE 1 NOTE` → 错误含 `drawing.note_argument`、
     `DRAWNOTE accepts HEIGHT and ANGLE at most once each` 与原始整行文本；
   - 缺值/非法值保持原码：`HEIGHT HEIGHT NOTE` → `drawing.note_height`、`ANGLE ANGLE NOTE` →
     `drawing.note_angle`、`ANGLE 30 HEIGHT` → `drawing.note_height`、`HEIGHT 5 ANGLE` →
     `drawing.note_angle`、`ANGLE 30 HEIGHT 0 NOTE` → `drawing.note_height`、
     `HEIGHT 5 ANGLE abc NOTE` → `drawing.note_angle`、`ANGLE 30 HEIGHT 1000.1 NOTE` →
     `drawing.note_height`；
   - 消耗关键字后空文本：`ANGLE 30 HEIGHT 5`、`BORDER 35 200 LEADER 80 220 ANGLE 30 HEIGHT 5` →
     `drawing.note_empty`；
   - 合法形式 `assert_parsed`：`ANGLE 30 HEIGHT 5 SEE DETAIL`、`ANGLE 30 HEIGHT 5 NOTE`、
     `ANGLE 30 HEIGHT 5 NOTE HEIGHT 6`（文本中的 `HEIGHT 6` 仍是文本）、
     `Height 5 Angle 30 SEE DETAIL`。

## 5. 新增测试矩阵（`drawnote_angle.rs`）

- `height_and_angle_work_in_either_order`：
  - 两次 `DRAWNOTE` 写（`(35,200)`, 文本 `SEE DETAIL`, `height=5`, `angle=30`, 无边框/引线）对应命令行
    `DRAWNOTE 35 200 HEIGHT 5 ANGLE 30 SEE DETAIL` 与 `DRAWNOTE 35 200 ANGLE 30 HEIGHT 5 SEE DETAIL`
    解析出的同一 `DrawNoteInput`（解析等价由 `note_arguments.rs` 钉住）；断言两次各 1 个对象、诊断 code
    `drawing.note_created`、诊断消息逐字相等且为 `DRAWNOTE: wrote a 5 mm paper annotation at (35 , 200); ...`、
    revision 各 +1、逐对象 `type_key`/`layer`/`space`/`draw_order`/`geometry` 相等、TEXT 的
    `height == 5.0`、`rotation == 30°.to_radians()`；
  - `BORDER + LEADER`（目标 `[80,220]`、`height=5`、`angle=30`）两种顺序写各产生 8 个对象，对象顺序
    `draw_order == [800, 790, 791, 792, 795, 795, 795, 795]`，逐对象 `type_key`/`layer`/`space`/
    `draw_order`/`geometry` 相等、消息相等；revision 合计 `before + 4`；4 次 `Undo` 后实体数回到初始值、
    四次写入的 `objects` 全部不存在（两种顺序的写入都被撤销；撤销自身会开启新 revision，故不断言撤销后
    revision 等于 `before`）。

## 6. 前端测试（`argument-bom.test.ts`）

- `ADMITTED` 新增（命令名大写、参数原样保留）：
  - `DRAWNOTE 10 20 ANGLE 30 HEIGHT 5 Note`
  - `DRAWNOTE 10 20 HEIGHT 5 ANGLE -45 Note`
  - `DRAWNOTE 10 20 angle 30 height 5 Note`
  - `DRAWNOTE 10 20 Height 5 Angle -45 Note`
  - `DRAWNOTE BORDER 10 20 LEADER 1 2 ANGLE 30 HEIGHT 5 Note`
  - `DRAWNOTE 10 20 ANGLE 30 HEIGHT 1000 Note`
  - `DRAWNOTE 10 20 ANGLE 30 Note HEIGHT 5`（文本中的 `HEIGHT 5` 不影响准入）
- `REFUSED` 新增：
  - 重复：`HEIGHT 5 HEIGHT 6 Note`、`ANGLE 30 ANGLE 40 Note`、
    `ANGLE 30 HEIGHT 5 ANGLE 40 Note`、`HEIGHT 5 ANGLE 30 HEIGHT 7 Note`；
  - 缺值/非法值/空文本：`ANGLE 30 HEIGHT Note`、`HEIGHT 5 ANGLE Note`、
    `ANGLE 30 HEIGHT 0 Note`、`ANGLE 30 HEIGHT 1000.1 Note`、`ANGLE inf HEIGHT 5 Note`、
    `ANGLE 30 HEIGHT 5`、`HEIGHT HEIGHT Note`、`ANGLE ANGLE Note`。
- 旧固定顺序 `ADMITTED`/`REFUSED` 条目全部保持未改。

## 7. 旧测试同步（逐个旧 → 新）

**无旧测试改动。** 逐项说明：

1. `note_arguments.rs` 所有旧测试（plain、LEADER、BORDER、HEIGHT、ANGLE 矩阵及语法串断言）未改：固定顺序
   `HEIGHT` 后 `ANGLE` 仍被接受；`DRAWNOTE takes ...` 语法串保持原样；旧错误码/文案（`drawing.note_height`、
   `drawing.note_angle`、`drawing.note_empty`、`drawing.note_position`）未变。旧断言里的
   `35 200 NOTE HEIGHT 5` / `35 200 NOTE ANGLE 30` 文本行为不变。
2. `drawnote_angle.rs` 旧测试全部未改：现有 ANGLE/BORDER/LEADER 用例都是单一顺序的 payload 直写，几何/诊断/撤销
   不变；新增顺序等价测试独立追加。
3. `argument-bom.test.ts` 旧 `ADMITTED`/`REFUSED` 条目未改。
4. `drawing-note.test.ts` 未改：`drawNoteCommand` helper 输出仍是 canonical `HEIGHT` 后 `ANGLE`；hint 文案正则
   `/引线/`、`/leader/i` 仍匹配新文案；`zh['drawing.note_panel.angle']` 精确值不变。

## 8. 文案与守卫自检（主控运行）

- `drawing.note_panel.hint` zh：`用图纸毫米坐标放置一条自由文本注释；可选的引线目标会从注释点画一条到目标的引线并加箭头；可选的旋转角度同时旋转注释文字与边框（命令行在文本之前用 \`HEIGHT <mm>\` 与 \`ANGLE <deg>\`，两者任意顺序、各至多一次）；引线不旋转。`
- en：`Place a free-text annotation at paper millimetre coordinates; an optional leader target draws a leader line from the note to that point with an arrowhead; an optional rotation angle rotates both the note text and its border (the command line uses \`HEIGHT <mm>\` and \`ANGLE <deg>\` before the text, in either order and at most once each); the leader stays unrotated.`
- `python3` 已校验两份 JSON 可解析、键数均 **11105**、键集一致；新 hint 不匹配
  `id-join-layiso-catalog.test.ts` 的 zh 旧词正则 `/(?:仅|只)\s*(?:支持)?\s*(?:直线|圆)/`
  与 en 旧词正则 `/\bonly\b[^.]{0,60}\b(?:LINE|CIRCLE)\b/i`、`/\b(?:LINE|CIRCLE)\b[^.]{0,40}\bonly\b/i`。

## 9. 主控验证命令

```bash
cargo test -p cad-app --lib drawnote
cargo test -p cad-ui-core --lib note
cargo check -p cad-app -p cad-ui-core --all-targets --locked
# 10-crate clippy（按主控既定 crate 列表）
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-architecture.py
python3 scripts/check-tauri-capabilities.py
python3 scripts/check-fixture-manifest.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py && python3 scripts/test-check-file-naming.py
python3 scripts/check-command-docs.py && python3 scripts/test-check-command-docs.py
python3 scripts/check-i18n.py
cargo check --workspace --all-targets --locked
cargo check --workspace --lib --target wasm32-unknown-unknown --locked
```

## 10. 风险点

1. **未编译/未 fmt/clippy**：本 lane 未运行任何 cargo/npm 命令；Rust 循环里的借用重赋值
   （`note_words = &note_words[2..]` 与 `first` 借用）按 NLL 推断可编译，测试类型（`&String` 与 `&str`
   `assert_eq!`、模式绑定 `&f64` 运算）沿用文件内既有写法，仍需主控首次编译确认；手工排版可能与
   `cargo fmt --check` 有差异。
2. **重复错误文案**：新文案为 `drawing.note_argument: DRAWNOTE accepts HEIGHT and ANGLE at most once
   each; got {text}`，`{text}` 是完整原始行；前端在 `HEIGHT HEIGHT` 这类输入上返回 `false`
   （`command.unsupported`），宿主则先报 `drawing.note_height`，两者行为不同但都属于拒绝。
3. **首词歧义不变**：文本以 `HEIGHT` 或 `ANGLE` 开头仍进入关键字形式，无法直接表达；本轮文档已明确说明，
   未新增转义语法。
4. **文本中关键字**：`NOTE HEIGHT 5` / `NOTE ANGLE 30` 仍为完整文本；若文本先出现关键字再出现另一个关键字，
   只有文本首词之前的连续关键字会被消耗（例如 `ANGLE 30 NOTE HEIGHT 5` 的 `HEIGHT 5` 仍在文本中）。

## 主控验证修正（2026-12-29）

- clippy `while_let_loop`：将 `loop { let Some(first)=... else break; }` 改为 `while let Some(first) = note_words.first() {...}`；首次改写时漏掉非关键字分支的 `break` 导致 `DRAWNOTE` 纯文本解析无限循环（测试挂起，已终止进程），补回 `break` 后测试通过。`cargo fmt --all`。
- 主控验证：`cad-app --lib drawnote` 23 passed、`cad-ui-core --lib note` 13、`cad-app --lib` 5483 / 3 ignored、`cad-ui-core --lib` 1616 / 1 ignored、10-crate clippy、fmt、`npm test` 6763 / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11105、file-size 7500、architecture 42）通过。
