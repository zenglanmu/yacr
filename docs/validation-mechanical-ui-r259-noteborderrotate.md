# 机械设计域能力复刻第 259 轮：`DRAWNOTE` 的 `BORDER` 边框随 `ANGLE` 与文字一起旋转（lane `noteborderrotate`，2026-12-28）

**验证状态：NOT RUN。** 本 lane 只编辑文件，未运行任何 `cargo test` / `cargo test --lib` / `cargo check` /
`cargo build`、`npm test` / `npm run build` / `tsc` 或截图；下列测试与门禁结果由主控在合并后运行并记录。
唯一的脚本动作是编辑后用 `python3` 校验两份 i18n JSON 可解析、键集一致并做文案旧词正则自检；
`git diff --check` 通过（无空白错误）。

分支：`solidworks/r259-noteborderrotate`；基线：`main` `a90ea4d3e`（含前 258 轮）。

## 1. 改动文件

| 文件 | 变化 |
|---|---|
| `crates/cad-app/src/app_drawing_note.rs` | 345→**364 行**：模块/字段/方法文档更新（TEXT 与 `BORDER` 共用 `rotation`，LEADER 仍不旋转）；`draw_note` 的 BORDER 分支由 4 条固定轴对齐边改为“角点数组 + 条件旋转 + 按顺序四边连线”：`let corners = [(left, bottom), (right, bottom), (right, top), (left, top)];`；`rotation == 0.0` 时角点原样使用（角点与旧代码逐字相同，不引入 `-0.0` / `sin_cos` 误差）；否则 `let (sin, cos) = rotation.sin_cos();` 并对每个 `(px, py)`：`dx = px - x, dy = py - y; rx = x + dx*cos - dy*sin; ry = y + dx*sin + dy*cos;`；按 `corners[0]→[1]→[2]→[3]→[0]` 四边写 `paper_line`（draw_order 795、layer 0、Paper、同事务、同对象顺序）；`width/left/right/bottom/top`、`height`、LEADER、诊断消息、对象分配顺序、事务/撤销不变 |
| `crates/cad-app/src/tests/drawing/drawnote_angle.rs` | 394→**656 行**：模块注释更新；新增 `line_points`/`rotate_about` 辅助；旧测试 ④ 按新事实更新并改名；新增 3 个契约测试（见 §3/§4）。未改 `tests/drawing/mod.rs`（710 行，`mod drawnote_angle;` 已存在） |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | 仅更新既有 `drawing.note_panel.hint`：旋转角度同时旋转注释文字与边框；引线不旋转。键数不变 **11105**，无新增/删除键；`drawing.note_panel.invalid` 不变 |
| `AGENTS.md` | `DRAWNOTE` 句更新：`BORDER` 边框在 `ANGLE` 非 0 时随文字绕 `(x,y)` 旋转；`ANGLE 0`/未给保持轴对齐旧几何；LEADER LINE/箭头不旋转；边框尺寸仍按未旋转估宽/高；Note 面板句由“只旋转文字”改为“同时旋转文字与边框” |
| `docs/validation-mechanical-ui-r259-noteborderrotate.md` | 本文件（NOT RUN） |

无新命令 ID/参数/schema/minor/插件/依赖；无前端 TS 代码改动（仅 i18n 文案）；`docs/compatibility.md` 与
`docs/mechanical-command-target.md` 由主控更新。

## 2. 几何规则

- 角度：沿用 `let angle = input.angle.unwrap_or(0.0); let rotation = if angle == 0.0 { 0.0 } else { angle.to_radians() };`；TEXT 的 `rotation` 与 `BORDER` 旋转共用同一 `rotation`。
- 边框尺寸仍按未旋转文字框估算：`width = text.chars().count() as f64 * height * 0.7`（`text` 为 `input.text.trim()` 后的文本，原行为不变）；`left = x - 1.0`、`bottom = y - 1.0`、`right = x + width + 1.0`、`top = y + height + 1.0`。
- 未旋转角点顺序：`[(left, bottom), (right, bottom), (right, top), (left, top)]`，对应底边左→右、右边下→上、顶边右→左、左边上→下。
- `rotation == 0.0`：直接使用未旋转角点，4 条 LINE 的起止坐标与旧实现逐字相等（几何/存储坐标不变）。
- `rotation != 0.0`：`(sin, cos) = rotation.sin_cos()`；每个角点相对注释起点 `(x, y)` 旋转：
  `dx = px - x; dy = py - y; rx = x + dx*cos - dy*sin; ry = y + dx*sin + dy*cos`；
  然后按 `corners[0]→corners[1]`、`1→2`、`2→3`、`3→0` 顺序写 4 条 `paper_line`（即旋转后的底/右/顶/左边，顺序不变）。
- 对象顺序/数量：TEXT（draw_order 800）→ 若 `LEADER` 则 LINE 790 + 两段 V 箭头 791/792 → 若 `BORDER` 则 4 条 LINE 795（同 layer 0、Paper、同事务、一步撤销）。TEXT-only 1；`BORDER` 5；`LEADER` 4；`BORDER + LEADER` 8。
- LEADER LINE（`(x,y)`→`(tx,ty)`）与两段 V 箭头几何、角度、draw_order 均不变，不随 `ANGLE` 旋转。
- 诊断消息不因 `ANGLE`/边框旋转改变（仍为 `DRAWNOTE: wrote a {height} mm paper annotation at ...`；有 BORDER/LEADER 时后缀不变）。

## 3. 旧测试同步（逐个旧 → 新）

1. `crates/cad-app/src/tests/drawing/drawnote_angle.rs::drawnote_border_stays_axis_aligned_when_the_text_is_rotated`
   旧：文本 `SEE DETAIL`、`BORDER`、`ANGLE 90`，断言 plain 与 rotated 的 4 条边框 LINE `geometry` 相等（`assert_eq!`）且 rotated 边框仍等于轴对齐旧坐标（`left=34, right=60.5, bottom=199, top=204.5`），并检查 `draw_order 795`、5 对象、TEXT rotation 90°、诊断消息相等；
   新（改名 `drawnote_border_rotates_with_the_text_when_the_text_is_rotated`）：plain 仍断言等于旧轴对齐坐标；rotated 断言 90° 绕 `(35, 200)` 后的新几何（文本 `SEE DETAIL` 10 字符、default height 3.5 → `width = 10×3.5×0.7 = 24.5`；`left=34.0, bottom=199.0, right=60.5, top=204.5`；角点相对 `(35,200)`：`(left,bottom)=(-1,-1)→(1,-1)→世界(36,199)`、`(right,bottom)=(25.5,-1)→(1,25.5)→(36,225.5)`、`(right,top)=(25.5,4.5)→(-4.5,25.5)→(30.5,225.5)`、`(left,top)=(-1,4.5)→(-4.5,-1)→(30.5,199)`；四边依次 `(36,199)→(36,225.5)`、`(36,225.5)→(30.5,225.5)`、`(30.5,225.5)→(30.5,199)`、`(30.5,199)→(36,199)`），每边 `assert_ne!(plain, rotated)`，并保留 5 对象、TEXT rotation 90°、对象顺序/`draw_order 795`、layer 0、Paper、诊断消息相等的断言；坐标断言统一 1e-9 容差（`sin_cos(90°)` 的机器误差）。
2. 其余旧测试不改且语义仍成立：`drawnote_angle_rotates_only_the_text_and_keeps_the_defaults`（border=false，仍 TEXT-only）、`drawnote_without_angle_and_zero_angle_are_identical`（border=false）、`drawnote_height_and_negative_angle_are_both_applied_to_the_text`（border=false）、`drawnote_leader_and_arrowhead_stay_paper_aligned_when_the_text_is_rotated`（border=false，LEADER 仍不旋转）、`drawnote_rejects_non_finite_angles_with_zero_writes`（拒绝先于任何写入）；`drawing/note.rs` 中无 ANGLE 的 BORDER 测试未改（`angle: None`，走 `rotation == 0.0` 原样角点路径，几何逐字不变）。

## 4. 新增测试矩阵

- `border_rotates_with_angle_about_the_note_origin`（`drawnote_angle.rs`）：文本 `BORDER TEXT`（11 字符）、`BORDER`；先跑无 ANGLE，再跑 `ANGLE 45`。断言两次各 5 对象、诊断消息相等、TEXT rotation 0 与 45°、plain 边框逐边等于旧轴对齐底/右/顶/左顺序、rotated 每条边起止点等于相应 plain 角点绕 `(35,200)` 旋转 45°（`rotate_about`，1e-9）、`draw_order 795`/layer 0/Paper、每边 `assert_ne!`。
- `angle_zero_border_keeps_the_axis_aligned_legacy_geometry`（`drawnote_angle.rs`）：文本 `NOTE`、`BORDER`，`ANGLE 0` 与未给 ANGLE；断言各 5 对象、诊断 code/message/长度相等、逐对象的 type_key/layer/space/draw_order/geometry 全等、TEXT rotation 均为 0，并逐边断言两边框都等于旧轴对齐坐标（底→右→顶→左，1e-9）。
- `border_and_leader_rotate_only_the_border`（`drawnote_angle.rs`）：`BORDER + LEADER ([80,220])`，无 ANGLE 对比 `ANGLE 30`；断言各 8 对象（TEXT + leader + 2 箭头 + 4 边框）、draw_order 序列均为 `[800, 790, 791, 792, 795, 795, 795, 795]`、诊断消息相等、TEXT rotation 0 与 30°；索引 1..4（leader LINE 与两段 V 箭头）geometry/draw_order/layer/space 逐字相等且 leader LINE 仍从 `(35,200)` 到 `(80,220)`；索引 4..8（4 条边框）随 30° 旋转（每边起止点 = plain 对应点绕 `(35,200)` 旋转 30°，1e-9）且 `assert_ne!` plain、`draw_order 795`/layer 0/Paper。
- 角点顺序与对象顺序由上述 90° 旧测试（逐边底→右→顶→左）与 45°/30° 新测试共同覆盖；未另建单独的顺序测试文件。`drawing/mod.rs` 无需改动。

## 5. 文案与守卫自检（主控运行）

- `drawing.note_panel.hint` zh：`用图纸毫米坐标放置一条自由文本注释；可选的引线目标会从注释点画一条到目标的引线并加箭头；可选的旋转角度同时旋转注释文字与边框（命令行在文本之前用 \`ANGLE <deg>\`，位于 HEIGHT 之后）；引线不旋转。`
- en：`Place a free-text annotation at paper millimetre coordinates; an optional leader target draws a leader line from the note to that point with an arrowhead; an optional rotation angle rotates both the note text and its border (the command line uses \`ANGLE <deg>\` before the text, after HEIGHT); the leader stays unrotated.`
- 已检查 `apps/desktop-ui/test/drawing-note.test.ts`：hint 仍满足 `/引线/`、`/leader/i`；`id-join-layiso-catalog.test.ts` 的旧词扫描（en `only … LINE|CIRCLE` 形态、zh `仅|只 … 直线|圆` 形态）对新 hint 不匹配。
- 无新增 i18n 键，`zh-CN.json`/`en.json` 键数 11105、键集一致（python 校验）。

## 6. 主控验证命令

```bash
cargo test -p cad-app --lib drawnote
cargo test -p cad-app --lib note
cargo check -p cad-app --all-targets --locked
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

## 7. 风险点

1. **未编译/未 fmt/clippy**：本 lane 未运行任何 cargo/npm 命令；测试只在纸面推演（含 `assert_ne!` 与索引切片类型推断），需主控首次编译确认；`drawnote_angle.rs` 与 `app_drawing_note.rs` 的手工排版可能与 `cargo fmt --check` 有差异。
2. **高角度/浮点**：`rotation == 0.0` 才走精确旧角点路径；`ANGLE 360` 或极大有限角度仍按 `to_radians().sin_cos()` 旋转（与 TEXT 消费同一 `rotation`，TEXT 原本即如此），存在浮点误差；不在本轮归一化角度。90° 测试按 1e-9 容差而非位相等。
3. **历史文档引用**：r255 验证文档仍引用旧测试名 `drawnote_border_stays_axis_aligned_when_the_text_is_rotated`；本轮只更新现行测试名，未改历史验证文档。
4. **未检查其它依赖旧轴对齐边框断言的测试**：全仓 grep 确认只有 `drawnote_angle.rs` 旧测试 ④ 与 `note.rs`（无 ANGLE）涉及 BORDER 几何；`cad-ui-core` 解析测试仅断言 `DrawNoteInput` 字段/参数，不受影响；仍需主控全量/10-crate 验证确认无遗漏。
5. 无持久化格式/诊断/schema 改动；边框旋转完全由写入时几何表达，`.ymodel` 仅存 TEXT 的 `rotation` 与 4 条 LINE 坐标，不兼容性风险低。

## 主控验证（2026-12-29）

- `cargo fmt --all` 格式化 `app_drawing_note.rs`/`drawnote_angle.rs`；`cargo fmt --all -- --check` 通过。
- 主控验证：`cad-app --lib drawnote` 22 passed、`cad-app --lib note` 26、`cad-app --lib` 5482 / 3 ignored、`cad-ui-core --lib` 1614 / 1 ignored、10-crate clippy、fmt、`npm test` 6763 / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11105、file-size 7500、architecture 42）通过。
