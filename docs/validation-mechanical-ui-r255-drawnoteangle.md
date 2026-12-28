# 机械设计域能力复刻第 255 轮：`DRAWNOTE` 可选 `ANGLE <deg>` 文本旋转（lane `drawnoteangle`，2026-12-28）

**验证状态：NOT RUN。** 本 lane 只编辑文件，未运行任何 `cargo test` / `cargo build` / `cargo check`、
`npm test` / `npm run build` / `tsc` 或截图；下列测试与门禁结果均由主控在合并后运行并记录。

分支：`solidworks/r255-drawnoteangle`；基线：`main` `933daede9`（含前 254 轮）。

## 1. 改动文件

| 文件 | 变化 |
|---|---|
| `crates/cad-app/src/app_drawing_note.rs` | 345 行（原 326）：`DrawNoteInput` 加 `angle: Option<f64>`；校验 finite（`drawing.note_angle`）；TEXT `rotation` 取 `angle.to_radians()`（0 保持 0.0）；边框注释说明轴对齐未旋转盒；payload 不匹配文案列出 `angle` |
| `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs` | 957 行（原 924）：`parse_drawnote_argument` 在 HEIGHT 之后、文本之前解析可选 `ANGLE <deg>`；文法错误串加 `[ANGLE <deg>]`；文档注释更新 |
| `crates/cad-ui-core/src/session/tests/tests_commands/note_arguments.rs` | 531 行（原 383）：全部 `DrawNoteInput` 字面量补 `angle: None`；`assert_parsed` 忽略列表加 `drawing.note_angle`；两处语法串断言旧→新；新增 2 个 ANGLE 测试 |
| `crates/cad-app/src/tests/drawing/note.rs` | 4 个字面量补 `angle: None`；payload 文案断言旧→新（见 §4） |
| `crates/cad-app/src/tests/drawing/drawnote_angle.rs` | **新** 394 行：6 个 ANGLE 契约测试 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 710 行（原 709）：注册 `mod drawnote_angle;` |
| `crates/cad-app/tests/drawing_note.rs` | 3 个字面量补 `angle: None` |
| `crates/cad-app/tests/drawing_multisheet.rs` | 1 个字面量补 `angle: None` |
| `apps/desktop-ui/src/commands/argument-bom-grammar.ts` | 596 行（原 589）：`isDrawNoteArgument` 在 HEIGHT 之后解析可选 `ANGLE`（有限十进制）；注释更新 |
| `apps/desktop-ui/test/argument-bom.test.ts` | 486 行（原 457）：DRAWNOTE grammar 矩阵与准入/拒绝表新增 ANGLE 用例 |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | 仅更新既有 `drawing.note_panel.hint` 文案（补 `ANGLE <deg>` 命令行说明）；键数不变 |
| `AGENTS.md` | DRAWNOTE 句补 `[ANGLE <deg>]`、旋转语义、歧义与错误码 |
| `docs/validation-mechanical-ui-r255-drawnoteangle.md` | 本文件（NOT RUN） |

无新命令 ID、无新参数语法命令名、无 schema/minor、无插件/依赖；无新 i18n 键（总数不变），仅更新既有 `drawing.note_panel.hint` 文案。

## 2. 语法与解析

`DRAWNOTE [BORDER] x y [LEADER <tx> <ty>] [HEIGHT <mm>] [ANGLE <deg>] <text>`

- 固定顺序：`BORDER`（首词）→ x y → 可选 `LEADER tx ty` → 可选 `HEIGHT mm` → 可选 `ANGLE deg` → 文本。
- `ANGLE` 关键字大小写不敏感；仅在 HEIGHT 之后、文本之前的位置识别。
- `<deg>` 为任意有限 `f64`（负 / 0 / 大数均接受；`1e2` 接受；`0` 等同未给）。
- `ANGLE` 缺值、非数（如 `abc`）、`NaN`、`inf`、`-inf`、`1e999`（解析为 inf）→
  `drawing.note_angle: DRAWNOTE ANGLE must be a finite number of degrees; got {text}`。
- `ANGLE` 作为文本首词（无 HEIGHT）进入 ANGLE 形式：`DRAWNOTE 35 200 ANGLE NOTE` → `drawing.note_angle`；
  `DRAWNOTE 35 200 NOTE ANGLE 30` 中 `ANGLE` 仍在文本里（`text = "NOTE ANGLE 30"`，`angle = None`）。
- 消耗 ANGLE 后无文本 → `drawing.note_empty`（如 `35 200 ANGLE 30`、`HEIGHT 5 ANGLE 30`）。
- `ANGLE` 在文本段内再次出现仍为文本（不发明重复拒绝）。
- `drawing.note_argument` 语法串：`DRAWNOTE takes [BORDER] <x> <y> [LEADER <tx> <ty>] [HEIGHT <mm>] [ANGLE <deg>] <text>; got {text}`。

## 3. Host 行为与旋转公式

- `DrawNoteInput.angle: Option<f64>`（度）；`let angle = input.angle.unwrap_or(0.0);`
- 非有限 → `invalid("drawing.note_angle", "DRAWNOTE ANGLE must be a finite number of degrees; got {angle}")`，
  校验顺序在 HEIGHT 之后、文档/层校验之前，零写入、revision 不变。
- `rotation = if angle == 0.0 { 0.0 } else { angle.to_radians() }`（不做归一化；负角保留负弧度；
  `-0.0` 等同 0.0 → `0.0`）。
- 仅 `SemanticGeometry::Text.rotation` 取该值；BORDER 矩形仍按未旋转的文本高度与估宽
  (`chars * height * 0.7`, top `y + height + 1`, padding 1) 轴对齐写入；LEADER LINE 与两段 V 箭头
  仍用原纸面坐标与 3.0 mm 箭头，不旋转。
- 诊断消息逐字不变：`DRAWNOTE: wrote a {height} mm paper annotation at ({x} , {y})...`（默认 3.5 mm），
  不含角度描述。
- 对象数/顺序/`draw_order`（LEADER 790/791/792、BORDER 795、TEXT 800）/layer 0 / Paper 不变；
  一步事务/一步撤销。
- payload 不匹配错误文案：`DRAWNOTE takes a DrawNote { x, y, leader, text, border, height, angle } payload`。

## 4. 旧测试同步（逐个旧 → 新）

| 文件 / 测试 | 旧 | 新 |
|---|---|---|
| `crates/cad-ui-core/.../note_arguments.rs::drawnote_parse_refusals_keep_their_stable_codes_and_show_the_new_syntax` | 断言语法串 `... [HEIGHT <mm>] <text>` | `... [HEIGHT <mm>] [ANGLE <deg>] <text>` |
| `crates/cad-ui-core/.../note_arguments.rs::drawnote_border_form_keeps_the_plain_grammar_after_the_keyword` | 同上旧串 | 同上新串 |
| `crates/cad-ui-core/.../note_arguments.rs::assert_parsed` | 忽略码不含 `drawing.note_angle` | 加入 `drawing.note_angle` |
| `crates/cad-app/src/tests/drawing/note.rs::drawnote_payload_mismatch_names_the_border_field` | `text.contains("DrawNote { x, y, leader, text, border, height }")` | `text.contains("DrawNote { x, y, leader, text, border, height, angle }")` |
| `note_arguments.rs` 10 个字面量、`note.rs` 4 个、`tests/drawing_note.rs` 3 个、`tests/drawing_multisheet.rs` 1 个 | 缺 `angle` | 补 `angle: None` |

其余旧 DRAWNOTE 断言（默认消息、默认高度 3.5、BORDER/LEADER 几何、HEIGHT 测试）未改。

## 5. 新测试矩阵

### Rust `cad-ui-core`（`note_arguments.rs`）

- `drawnote_angle_form_reads_one_finite_angle_before_the_text`：
  - `35 200 ANGLE 30 ROTATED` → `DrawNoteInput { x:35, y:200, leader:None, text:"ROTATED", border:false, height:None, angle:Some(30.0) }`
  - `35 200 HEIGHT 5 angle -45 ROTATED` → `height:Some(5.0), angle:Some(-45.0)`，大小写不敏感
  - `35 200 LEADER 80 220 ANGLE 1e2 NOTE` → `leader:Some([80,220]), angle:Some(100.0), text:"NOTE"`
  - `BORDER 35 200 HEIGHT 5 ANGLE 0 ROTATED` → `border:true, height:Some(5.0), angle:Some(0.0)`
  - `35 200 NOTE ANGLE 30` → `angle:None, text:"NOTE ANGLE 30"`
- `drawnote_angle_forms_reach_the_host_and_bad_angles_keep_the_angle_code`：
  - 接受：`ANGLE 30 ROTATED`、`angle 30 ROTATED`、`HEIGHT 5 ANGLE -45 ROTATED`、`HEIGHT 5 angle 0 ROTATED`、
    `HEIGHT 5 ANGLE 1e2 ROTATED`、`ANGLE 0 ROTATED`、`BORDER 35 200 ANGLE 90 ROTATED`、
    `LEADER 80 220 ANGLE 30 NOTE`、`BORDER 35 200 LEADER 80 220 HEIGHT 5 ANGLE 30 NOTE`
  - 空文本 → `drawing.note_empty`：`HEIGHT 5 ANGLE 30`、`ANGLE 30`、`BORDER 35 200 ANGLE 30`、
    `LEADER 80 220 ANGLE 30`
  - 拒绝 → `drawing.note_angle`：`ANGLE` 缺值、`ANGLE abc`、`ANGLE NaN`、`ANGLE inf`、`ANGLE -inf`、
    `ANGLE 1e999`、`ANGLE NOTE`、`HEIGHT 5 ANGLE`、`HEIGHT 5 ANGLE abc`、`BORDER 35 200 ANGLE`、
    `LEADER 80 220 ANGLE`；并断言文案含 `DRAWNOTE ANGLE must be a finite number of degrees`

### Rust `cad-app`（新 `drawnote_angle.rs`）

1. `drawnote_angle_rotates_only_the_text_and_keeps_the_defaults`：
   `DRAWNOTE 35 200 ANGLE 30 NOTE` 经 payload → 1 个 `AcDbText`、Paper(LayoutId(1))、layer 0、draw_order 800、
   position (35,200,0)、height 3.5、text `NOTE`、`rotation == 30_f64.to_radians()`（1e-12）、
   诊断消息逐字等于无 ANGLE 默认消息、revision +1、Undo 移除。
2. `drawnote_without_angle_and_zero_angle_are_identical`：
   无 ANGLE 与 `angle: Some(0.0)` 各写 1 个 TEXT；rotation 均 `0.0`，geometry 完全相等，
   layer/space/draw_order 相等，诊断消息相等。
3. `drawnote_height_and_negative_angle_are_both_applied_to_the_text`：
   `height: Some(5.0), angle: Some(-45.0)` → rotation `(-45_f64).to_radians()`、height 5.0、text `ROTATED`、
   消息 `DRAWNOTE: wrote a 5 mm paper annotation ...`。
4. `drawnote_border_stays_axis_aligned_when_the_text_is_rotated`：
   带 BORDER 的 `angle: Some(90.0)` 与无 ANGLE 各 5 个体（TEXT + 4 LINE）；TEXT rotation 0 与 90°；
   4 条 795 边框 LINE 的 geometry 逐字相等且等于未旋转盒坐标（估宽 `len*3.5*0.7`、padding 1）。
5. `drawnote_leader_and_arrowhead_stay_paper_aligned_when_the_text_is_rotated`：
   带 LEADER 的 `angle: Some(30.0)` 与无 ANGLE 各 4 个体；TEXT rotation 0 与 30°；
   790/791/792 的 leader LINE 与两条箭头 geometry 逐字相等；诊断消息相等。
6. `drawnote_rejects_non_finite_angles_with_zero_writes`：
   直接 payload `angle: Some(NaN / +inf / -inf)` → 错误含 `drawing.note_angle` 与
   `DRAWNOTE ANGLE must be a finite number of degrees`；revision 与 entity count 不变。

### 前端（`argument-bom.test.ts`）

- `CASES['DRAWNOTE']` accepted 新增：`10 20 ANGLE 30 Note`、`10 20 angle -45 Note`、`10 20 ANGLE 0 Note`、
  `10 20 ANGLE 1e2 Note`、`10 20 HEIGHT 5 ANGLE -45 Note`、`BORDER 10 20 ANGLE 90 Note`、
  `10 20 LEADER 1 2 ANGLE 30 Note`、`BORDER 10 20 LEADER 1 2 HEIGHT 5 ANGLE 30 Note`、
  `10 20 NOTE ANGLE 30`、`10 20 HEIGHT 5 NOTE ANGLE 30`
- refused 新增：`10 20 ANGLE`、`10 20 ANGLE x Note`、`10 20 ANGLE NaN Note`、`10 20 ANGLE Infinity Note`、
  `10 20 ANGLE 1e999 Note`、`10 20 ANGLE 30`、`10 20 HEIGHT 5 ANGLE 30`、`10 20 HEIGHT 5 ANGLE`、
  `10 20 HEIGHT 5 ANGLE x Note`、`BORDER 10 20 ANGLE`、`10 20 LEADER 1 2 ANGLE`、`10 20 LEADER 1 2 ANGLE x Note`
- 准入/拒绝总表：`ADMITTED` 新增 `DRAWNOTE 10 20 ANGLE 30 Note` 与
  `DRAWNOTE BORDER 10 20 HEIGHT 5 ANGLE -45 Note`；`REFUSED` 新增 `DRAWNOTE 10 20 ANGLE 30` 与
  `DRAWNOTE 10 20 ANGLE NaN Note`。

前端 Note 面板（`NotePanel.tsx` / `note.ts`）**未新增角度输入**：本轮 ANGLE 仅命令行可用；
面板继续生成无 ANGLE 的既有命令（默认行为逐字不变）。i18n 仅更新既有 `drawing.note_panel.hint`
文案（补命令行 `ANGLE <deg>` 说明），无新增键（键总数不变）；既有 hint 测试只匹配“引线”/“leader”，仍成立。

## 6. 主控验证命令（NOT RUN）

```text
cargo test -p cad-app --lib drawnote_angle --locked
cargo test -p cad-app --lib note --locked
cargo test -p cad-ui-core --lib note --locked
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-architecture.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

## 7. 风险点 / 边界

- `ANGLE` 只在 HEIGHT 之后、文本之前生效；文本以 `ANGLE` 开头无法直接表达（与 `HEIGHT` 同歧义规则）。
- `ANGLE` 在 HEIGHT 之前（如 `DRAWNOTE 35 200 ANGLE 30 HEIGHT 5 NOTE`）时不会解析 HEIGHT：
  ANGLE 被读取，剩余 `HEIGHT 5 NOTE` 成为文本，`height=None`（固定顺序语义）。
- 边框仍是未旋转文本盒（估宽为声明式 `chars*height*0.7`，无字体度量），旋转后文字可能超出边框——
  这是本轮明确保留的轴对齐边框语义。
- 诊断消息不报告角度；无新诊断码。
- `app_drawing_note.rs` 345 行、`drawtitle_argument.rs` 957 行（<1000）、新测试文件 394 行、
  `note_arguments.rs` 531 行、`tests/drawing/mod.rs` 710 行；未触碰 998/999/989/992/975/968/957 边缘文件
  （`app_drawing_detail.rs` 等）。
- 无渲染/像素/真实宿主验证；保存/重开持久化由既有 TEXT `rotation` 字段路径覆盖（未新增持久化测试）。
- 本 lane 未运行任何命令验证，以上均为静态编辑结果。

## 主控验证修正（2026-12-29）

- `drawnote_angle.rs` BORDER 测试循环 zip 嵌套解构改为 `for ((plain_entity, rotated_entity), (start, end))`；`cargo fmt --all`。
- 主控验证：`cad-app --lib drawnote_angle` 6 passed、`cad-app --lib note` 23、`cad-ui-core --lib note` 11、`cad-app --lib` 5477 / 3 ignored、`cad-ui-core --lib` 1614 / 1 ignored、10-crate clippy、fmt、`npm test` 6761、`npm run build` OK、门禁（i18n 11104、file-size 7499、architecture 42）通过。
