# 机械设计域能力复刻第 102 轮 lane `noteleader` 验证（2026-12-26）

> 状态：**NOT RUN**（lane 只编辑源码、测试、文档；所有编译/测试/格式/截图由主控执行）。
> 工作树：`/home/zenglanmu/sources/rust/yacr-worktrees/r102-noteleader`，分支
> `solidworks/r102-noteleader`（基于 main `ac2c79de5`）。无依赖或 Cargo patch 变更，
> 无 `.ymodel` 格式/持久化变更（不新增表、不抬高 minor），不新增 `CommandId` 或 payload 变体。

## 1. 语法

`DRAWNOTE x y [LEADER <tx> <ty>] <text>`

- `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs` 的
  `drawnote_argument`（约 477 行起）：
  - 读两个有限纸质坐标 `x` `y`；解析失败或非有限 → `drawing.note_position`
    （消息不变）。
  - 读剩余 token 列表。若首 token 大小写不敏感等于 `LEADER`，进入引线形式：
    再读两个 token `tx` `ty`；缺失、非数字或非有限 → `drawing.note_argument`
    （缺参消息为 `DRAWNOTE takes <x> <y> [LEADER <tx> <ty>] <text>`；值非法消息为
    `DRAWNOTE LEADER takes finite <tx> <ty>`，均含新语法/LEADER 字样）；余下 token
    以单空格 join 为 text。
  - 首 token 不是 `LEADER`（含 `LEADERED` 等前缀词）→ 全部剩余 token join 为 text，
    与旧行为一致（词间多空格仍被归一化为单空格）。
  - 两种形式下 text trim 后为空 → `drawing.note_empty`。
  - 构造 `DrawNoteInput { x, y, leader, text }`，`leader` 为 `Option<[f64; 2]>`。
- 歧义边界（已用测试钉住）：
  - 旧形式 `DRAWNOTE x y <text>` 在 text 首 token 不是 `LEADER` 时逐项保持旧行为。
  - text 首 token 为 `LEADER`（任意大小写）即进入引线形式。后跟两个有限数字时被解析为
    引线（即使作者本意是文字）；未跟两个有限数字时按上述规则以 `drawing.note_argument`
    拒绝，而不是回退成纯文本。
  - 引线形式需要两个数字后再有非空 text，否则 `drawing.note_empty`。
  - 命令文本参数没有引号/转义机制，用户需改写文字（例如调整词序或换词）来规避该歧义。
- 负载：`crates/cad-app/src/app_drawing_note.rs` 的
  `DrawNoteInput` 新增 `pub leader: Option<[f64; 2]>`；`Debug, Clone, PartialEq` 保持。
  已同步全部构造点：`drawtitle_argument.rs`、`crates/cad-app/src/tests/drawing/note.rs`、
  `crates/cad-app/tests/drawing_note.rs`、`crates/cad-app/tests/drawing_multisheet.rs`
  （后三者旧用例填 `leader: None`）。
- 前端本地参数语法表 `apps/desktop-ui/src/commands/argument-commands.ts` /
  `argument-extras-grammar.ts` 没有 `DRAWNOTE` 的 parse 条目（已 grep 确认），故未新增。

## 2. 宿主几何与拒绝码

- `crates/cad-app/src/app_drawing_note.rs` `draw_note`：
  - 校验顺序：活动 paper 图纸（`drawing.no_sheet`）→ `x`/`y` 有限
    （`drawing.note_position`）→ 引线存在时：`tx`/`ty` 有限（`drawing.note_leader:
    DRAWNOTE leader coordinates must be finite`）→ 引线与注记点距离 > `1e-6` 纸质毫米
    （`drawing.note_leader: the leader target must differ from the note position`）→
    既有 text trim 非空（`drawing.note_empty`）、≤256 字节（`drawing.note_too_long`）、
    无控制字符/换行（`drawing.note_text`）→ 既有图纸存在/layer 0 检查。
  - TEXT 实体逐项不变：`AcDbText`、`SpaceId::Paper(layout)`、layer 0、位置 `(x, y)`、
    height 3.5、`draw_order` 800。
  - 有 `leader = Some([tx, ty])` 时在同一事务追加 3 个纸张 LINE 实体（layer 0、z = 0）：
    - 引线：从注记插入点 `(x, y)` 到目标点 `(tx, ty)`，`draw_order` 790；
    - 箭头：两条腿均从目标点 `(tx, ty)` 出发，每条长 3.0 mm，相对
      anchor 方向（目标点指向注记点，单位向量 `normalize((x-tx, y-ty))`）旋转 ±15°
      （`PI/12`），即 V 形开口朝向注记点、尖端落在目标点，`draw_order` 791/792；
      常量 `NOTE_ARROW_LENGTH = 3.0`、`NOTE_ARROW_HALF_ANGLE = PI/12`、
      `NOTE_LEADER_MIN_DISTANCE = 1e-6`。
  - 所有实体一次
    `apply_drawing_changes_with_blocks_display_layers_and_layouts` 提交，一个 revision；
    undo 记录的 `patches` 覆盖 TEXT、引线、两条箭头腿，一步撤销全部移除。
  - `CommandOutcome.objects`：无引线为 `[text]`（1 个）；有引线为
    `[text, leader, leg1, leg2]`（4 个）。诊断码仍为 `drawing.note_created`，消息说明
    引线已写入且背景遮罩/符号/关联附着仍未实现。
- `draw_order` 带：引线 790/791/792 低于 TEXT（800）与符号带（810），高于图纸框/标题栏
  （0..标题栏行）与尺寸带（100+），不进 BOM 的 `>= 1000` 表带。
- 持久化：实体为普通 `AcDbLine`/`AcDbText`，随 `.ymodel` 保存/安装；不新增表或 minor。

## 3. 测试

- `crates/cad-app/src/tests/drawing/note.rs`（297 行）：
  - 旧纯文本用例新增断言：`objects.len() == 1`、layer 0、`draw_order` 800；
  - 新 `drawnote_leader_adds_a_paper_line_and_v_arrowhead_in_one_undo_step`：
    `objects.len() == 4`、TEXT 内容、space/layer、`draw_order` 800/790/791/792、引线起止
    坐标、两条箭头腿起点与 3 mm/±15° 终点、revision 只 +1、一步 Undo 移除全部 4 个对象；
  - 新 `drawnote_refuses_non_finite_or_coincident_leader_targets`：
    `tx=NaN`、`ty=inf`、`tx=-inf` → `drawing.note_leader`/`finite`；与注记点重合及
    1e-9 近重合 → `drawing.note_leader`/`must differ`；带合法引线但空 text →
    `drawing.note_empty`；拒绝不改变 revision。
- `crates/cad-app/tests/drawing_note.rs`：
  - `paper_notes_survive_save_and_reinstall` 新增一条带引线注释，安装快照后断言
    TEXT 仍在且 `draw_order` 790..=792 的 LINE 恰为 3 条（引线 + 两条箭头腿持久化）。
- `crates/cad-ui-core/src/session/tests/tests_commands/note_arguments.rs`（新，138 行，
  在 `tests_commands.rs` 注册 `mod note_arguments;`）：
  - 命令名/大小写/`requires_work_mode`/`ARGUMENT_SELECTORS`/`typed_command_argument`；
  - 纯文本旧形式（含 `LEADERED`/`LEADERSHIP` 前缀词）通过解析；
  - 引线形式（`LEADER`/`leader`/`Leader`、小数、负数、词间多空格）通过解析；
  - 拒绝码表：缺 x/y、非数字/非有限 x/y、空 text、缺 tx/ty、非数字/非有限 tx/ty、
    引线形式缺 text；消息包含新语法/`DRAWNOTE LEADER takes finite <tx> <ty>`；
  - 歧义钉住：text 首 token `LEADER` 后跟非数字 → `drawing.note_argument`；
    后跟两个数字无 text → `drawing.note_empty`；后跟两个数字 + 文字 → 被解析为引线形式。
  - 说明：空白 session 无活动 paper，宿主拒绝（如 `drawing.no_sheet`）不视为解析失败；
    引线几何与拒绝码由 `cad-app` 测试覆盖。
- 前端 `apps/desktop-ui/test/drawing-note.test.ts`（新，145 行）：
  - `drawNoteCommand` 旧形式、空 leader 参数、词间多空格保留、空/超长/换行/非法坐标拒绝；
  - leader 形式（数字/字符串/小数/指数规范化/`0` 与 `-0`）；
  - 只填一侧、空白一侧、非数字、`NaN`/`Infinity` 拒绝；带引线时 text 与坐标仍校验；
  - 面板源码断言：`leaderX`/`leaderY` 状态、调用
    `drawNoteCommand(x, y, text, leaderX, leaderY)`、两个 `drawing.note_panel.leader_*`
    键、`role="alert"`、`invoke('cad_command'` 恰出现 1 次、本地校验在派发前；
  - i18n 双目录键集一致、新键存在且 hint/invalid 提及引线；
  - `NotePanel.tsx`/`note.ts`/测试文件自身均 ≤1000 行。
  - 既有 `apps/desktop-ui/test/drawing-domain.test.ts` 的纯文本旧断言保持不变并应继续通过。

## 4. 前端面板

- `apps/desktop-ui/src/domains/drawing/note.ts`：`drawNoteCommand(x, y, text, leaderX = '',
  leaderY = '')`；两侧 leader 均为空（字符串 trim 后为空）→ 旧文本
  `DRAWNOTE x y text`；一侧为空 → `null`；两侧均非空 → 数字规范化（数字原样，字符串
  `Number(value.trim())`，`1e2` → `100`）后要求有限，否则 `null`；输出
  `DRAWNOTE x y LEADER tx ty text`。text 规则沿用原实现（trim、≤256、拒绝
  `[\u0000-\u001f]`）。
- `apps/desktop-ui/src/domains/drawing/NotePanel.tsx`：新增两个默认 `''` 的受控
  `type="number" step="any"` 输入（`drawing.note_panel.leader_x` / `.leader_y`）；
  `apply` 把两者传给 `drawNoteCommand`；记录为 `null` 时设置
  `drawing.note_panel.invalid` 并 return、不调用 `invoke('cad_command')`；仍只有一处
  `invoke('cad_command', { command })`，错误仍用 `role="alert"` 显示。
- i18n（`crates/cad-ui-core/i18n/{zh-CN,en}.json`，键集一致、相邻成对新增）：
  `drawing.note_panel.leader_x`、`drawing.note_panel.leader_y`；
  `drawing.note_panel.hint` 更新为提及可选引线目标；
  `drawing.note_panel.invalid` 更新为提及引线目标需成对、有限且不同于注释位置。
- 不修改命令名（复用 `DRAWNOTE`）、命令域表、ribbon/tray 槽位、IPC 通道。

## 5. 主控验证命令（**全部 NOT RUN**）

```text
cargo test -p cad-app --lib tests::drawing::note --locked
cargo test -p cad-app --test drawing_note --locked
cargo test -p cad-app --test drawing_multisheet --locked
cargo test -p cad-ui-core tests_commands::note_arguments --locked
cargo test -p cad-ui-core --locked
(cd apps/desktop-ui && node --test test/drawing-note.test.ts test/drawing-domain.test.ts)
(cd apps/desktop-ui && npm test)
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
git diff --check
```

## 6. 风险点

- 语法歧义：以 `LEADER` 开头的纯文本注释会被当作引线形式；后跟两个数字时静默变成引线，
  后跟非数字/缺少数字时被 `drawing.note_argument` 拒绝而非回退纯文本（没有引用/转义机制；
  已在 `drawnote_argument` 注释、测试与本文档写明）。
- 前端 `drawNoteCommand` 只做本地形状校验，不本地检查引线与注记点重合；重合由宿主以
  `drawing.note_leader` 拒绝，面板会显示宿主错误而不是 `drawing.note_panel.invalid`。
- 前端 text 长度按 `.length`（UTF-16 码元）≤256，而宿主按 UTF-8 字节 ≤256（既有行为，
  本轮未改）；非 ASCII 文本可能在面板通过、宿主以 `drawing.note_too_long` 拒绝。
- 引线从 TEXT 插入点 `(x, y)` 起画，可能穿过文字本身；未实现文字边界裁切、背景遮罩、
  自动布局或关联附着（诊断消息明示仍未实现）。
- 多条注释的引线共享 `draw_order` 790/791/792；渲染次序相同，未做逐条唯一序号。
- 所有结论只来自源码与测试编辑；未运行编译/测试/门禁/截图，真实宿主 IPC、渲染与持久化
  运行时证据 **NOT VERIFIED**。
