# 机械设计域能力复刻第 104 轮 lane `weldleader` 验证（2026-12-26）

> 状态：**NOT RUN**（lane 只编辑源码、测试、文档；所有编译/测试/格式/门禁/截图由主控执行）。
> 工作树：`/home/zenglanmu/sources/rust/yacr-worktrees/r104-weldleader`，分支
> `solidworks/r104-weldleader`（基于 main `5065b5b1d`）。无依赖或 Cargo patch 变更，
> **无 schema/持久化变更**（不新增表、不抬高 minor；`tables/weldment-symbols.json` 行仍是
> `{member,kind,length,angle}`，minor 53），不新增 `CommandId` 或 payload 变体；无 ribbon/帮助计数变化。

## 1. 语法与负载

`WELDSYMBOL <kind> <length> <angle> [LEADER <x> <y>]`

- `crates/cad-ui-core/src/session/drawing_arguments/rollback_argument.rs` 的
  `weldsymbol_argument`（约 286 行起）：
  - token 数只接受 **3 或 6**；其它数量（缺值/多余）→ `weldment.payload`，消息为
    `weldment.payload: WELDSYMBOL takes <kind> <length> <angle> [LEADER <x> <y>]; got {text}`。
  - 前 3 个 token 规则逐字保留：kind 规范化为大写；length/angle 非数字仍分别是
    `weldment.symbol_length` / `weldment.symbol_angle`。
  - 6 token 形式：第 4 个 token 必须大小写不敏感等于 `LEADER`，否则
    `weldment.payload`（消息含新语法）；第 5/6 个 token 必须能解析为有限 `f64`，非数字或
    `NaN`/`inf`/`-inf` 一律 `weldment.payload`（消息列出新的 `[LEADER <x> <y>]` 形式）。
  - 旧 3-token 形式逐字保留（无引线）。
  - 负载 `WeldSymbolInput { kind, length, angle, leader }`，`leader: Option<[f64; 2]>`。
- `crates/cad-app/src/command_payload/payload_extra/arch.rs`：
  `WeldSymbolInput` 新增 `pub leader: Option<[f64; 2]>`。全部构造点已更新：
  `rollback_argument.rs`（解析结果）、`crates/cad-app/src/app_weldment/end_trim.rs`
  的 `CommandPayload::None` 分支（交互式工具参数通道**没有**引线，固定 `None`）、
  `crates/cad-app/src/tests/drawing/weldment/structuralmember_welds_axis_aligned_x_and_y_line.rs`
  的测试 helper（`symbol_with_leader` 传入，旧 `symbol` 固定 `None`）。
- `WeldSymbol`（`weldment_member.rs`）**不加** leader 字段；`to_json`/`from_json`/校验/文本逐字不变。
  引线只驱动本次写入的纸张几何，不写入 `session.weld_symbols` 行，也不进入
  `tables/weldment-symbols.json`：**重开文档不会重建引线/箭头**（与静态纸张 TEXT 相同，
  只有 TEXT 与符号行会随 `.ymodel` 重新安装）。

## 2. 宿主几何、拒绝码与持久化边界

- `crates/cad-app/src/app_weldment/end_trim.rs` `weld_symbol`：
  - 校验顺序：payload → 恰好一条选中焊道（`weldment.symbol_selection`）→ 选中项是焊道
    （`weldment.weld_member`）→ `WeldSymbol::validate`（`weldment.symbol_kind` /
    `weldment.symbol_length` / `weldment.symbol_angle`，既有拒绝先于引线校验）→
    该焊道已有符号（`weldment.symbol_exists`）→ 引线存在时：`lx`/`ly` 有限
    （`weldment.symbol_leader: WELDSYMBOL leader coordinates must be finite`）→ 目标点与
    注记锚点 `(35.0, anchor)` 的距离 **≤ 0.5 纸质毫米**（`WELD_SYMBOL_LEADER_MIN_DISTANCE =
    0.5`）→ `weldment.symbol_leader: the leader target must differ from the symbol position`
    → 既有首张图纸存在（`drawing.sheet_missing`）。全部拒绝都发生在任何写入之前。
  - `anchor = 170.0 − 8.0 · min(session.weld_symbols.len(), 10)`（与既有 TEXT 位置一致，
    未见新公式变化）。
  - 无引线：只写既有纸张 TEXT（`AcDbText`、`SpaceId::Paper(layout)`、layer 0、位置
    `(35.0, anchor)`、height 4、`draw_order = 900`）。`objects` 仍为 1 个。
  - 有 `leader = Some([lx, ly])` 时在同一事务、同一次
    `apply_drawing_changes_with_blocks_display_layers_and_layouts` 追加 3 个纸张 LINE
    （layer 0、z = 0、`SpaceId::Paper(layout)`）：
    - 引线：从符号锚点 `(35.0, anchor)` 到目标 `(lx, ly)`，`draw_order = 890`；local helper
      `symbol_paper_line`；
    - 箭头：复用 DRAWNOTE 的公式——两条腿均从目标点 `(lx, ly)` 出发，每条长 3.0 mm，相对
      anchor 方向（目标点指向符号锚点，单位向量 `normalize((35.0-lx, anchor-ly))`）旋转
      ±15°（`PI/12`），V 形开口朝向符号、尖端落在目标点；`draw_order = 891`、`892`；
      常量 `WELD_SYMBOL_ARROW_LENGTH = 3.0`、`WELD_SYMBOL_ARROW_HALF_ANGLE = PI/12`。
      本地复制而非修改 DRAWNOTE（`NOTE_*` 常量与行为不变）。
  - `CommandOutcome.objects`：无引线 `[text]`（1 个）；有引线 `[text, leader, leg1, leg2]`
    （4 个，TEXT 在前）。
  - undo record 的 `patches` 覆盖本次全部实体（TEXT + 引线 + 两腿），一步撤销全部移除；
    revision 仅 +1。
  - 诊断码仍为 `weldment.symbol_created`（object 仍为 TEXT id）。消息改为
    `WELDSYMBOL: attached a … symbol to weld … and printed "…" on the sheet{ leader detail};
    an interactive arrow-placement editor is NOT IMPLEMENTED`；有引线时 detail 为
    ` with a leader line and V arrow to (lx , ly)`，无引线为空。原
    `leaders, arrow placement and symbol libraries are NOT IMPLEMENTED` 一句已替换（不再声称
    引线未实现；“符号库”层面第 103 轮已有六种真实焊类型，**没有**通用符号库的边界由面板
    文案保留；本轮未新增通用符号库）。
- `draw_order` 带：引线 890、箭头 891/892，低于符号 TEXT（900）与表格带
  （900/910/920/930/940），高于注记（800）与纸张符号带（810）；不与既有值冲突（已 grep）。
- 持久化边界：`crates/cad-app/tests/weldment_symbols.rs` 的既有保存/重装测试新增断言——
  `tables/weldment-symbols.json` 行仍是 4 个字段 `{member,kind,length,angle}`、不含
  `leader`；快照 minor/表集不变。引线实体是普通 `AcDbLine`，会随 `.ymodel` 作为
  “此次写入产生的静态纸张实体”保存，但**重装不会从符号行重建**，也不存在引线↔符号的关联关系
  （文档中已写明）。

## 3. 测试

- Rust 语法（`crates/cad-ui-core/src/session/tests/tests_commands/weldsymbol_leader_arguments.rs`，
  新，113 行；在 `tests_commands.rs` 注册 `mod weldsymbol_leader_arguments;`）：
  - 命令名/大小写/`ARGUMENT_SELECTORS`/`typed_command_argument`（3 与 6 token）；
  - 旧 3-token 形式通过解析（含大小写、前导零、`.5`）；
  - 6-token 形式（`LEADER`/`leader`/`Leader`、小数、负数）通过解析；
  - 拒绝表：空/缺 token/4、5、7 token、错误关键字、非数字/非有限 x/y →
    `weldment.payload`；length/angle 非数字仍用既有稳定码；消息含新语法
    `WELDSYMBOL takes <kind> <length> <angle> [LEADER <x> <y>]`。
  - 空白 session 无选中焊道时，宿主以 `weldment.symbol_selection` 拒绝，不视为解析失败。
- Rust 宿主（`crates/cad-app/src/tests/drawing/weldment/structuralmember_welds_axis_aligned_x_and_y_line.rs`，665 行）：
  - 旧用例 `symbol()` helper 填 `leader: None`；既有 `objects.len()==1`、文本
    `FILLET L40.00 A45` 等断言保持。
  - 新 `weldsymbol_leader_adds_a_paper_line_and_v_arrowhead_in_one_undo_step`：
    `objects.len()==4`、TEXT 文本/位置/高度/`draw_order=900`/layer 0/`SpaceId::Paper(layout)`；
    3 条 `AcDbLine` 的 `draw_order=890/891/892`、引线起点 `(35,170)` 到目标 `(80,190)`、
    两腿从目标出发 3 mm/±15° 的终点公式、revision 仅 +1、`session.weld_symbols[0].to_json()`
    恰 4 个键且无 `leader`、一步 Undo 移除全部 4 个对象。
  - 新 `weldsymbol_leader_refuses_non_finite_and_coincident_targets_before_writing`：
    `NaN`/`inf`/`-inf` → `weldment.symbol_leader` + `finite`；目标 `(35,170)` 及距锚点
    <0.5 mm 的点 → `weldment.symbol_leader` + `must differ`；先触发
    `WeldSymbol::validate`（坏 kind + NaN 引线 → `weldment.symbol_kind`）；全部拒绝不改变
    revision 且 `weld_symbols` 为空；刚超出 0.5 mm 的目标成功（4 objects）。
  - `crates/cad-app/tests/weldment_symbols.rs`（125 行）：保存/重装既有测试新增
    `weldment-symbols` 行恰 4 字段、不含 `leader` 的断言。
  - 未改命令 ID/名称；`crates/cad-ui-core` 既有 `tests_tools_routing.rs` 的 3-token
    `WELDSYMBOL FILLET 40 45` 测试应继续通过。

## 4. 前端面板

- `apps/desktop-ui/src/domains/drawing/symbols.ts`（160 行）：
  `weldSymbolCommand(kind, lengthText, angleText, leaderX = '', leaderY = '')`：
  - 两侧都空（字符串 trim 后为空）→ 旧 3-token 形式；
  - 只填一侧 / 任一侧非数字 / 非有限 → `null`；
  - 都有值且有限 → 追加 ` LEADER <x> <y>`；数字用既有 `decimal` helper 规范化（拒绝
    `1e2`/`0x10`，数字原样，字符串 trim）；kind/length/angle 校验不变。
  - `apps/desktop-ui/src/domains/mechanical/weldment.ts` 的 re-export 未改，仍指同一函数。
- `apps/desktop-ui/src/domains/drawing/SymbolsPanel.tsx`（255 行）焊缝区：
  - 新增两个默认 `''` 的受控 `type="number" step="any"` 输入（`weldLeaderX`/`weldLeaderY`），
    键 `drawing.symbols.weld_leader_x` / `.weld_leader_y`；
  - 按钮调用 `weldSymbolCommand(weldKind, weldLength, weldAngle, weldLeaderX, weldLeaderY)`，
    仍以 `'drawing.symbols.weld_invalid'` 报告本地非法且不派发；仍只有一处
    `invoke('cad_command', { command })`；无文档/纸张状态、`disabled={!canInsert}` 与
    `role="alert"` 行为不变。
- i18n（`crates/cad-ui-core/i18n/{zh-CN,en}.json`，两目录键集一致）：
  - 新增成对键 `drawing.symbols.weld_leader_x` / `weld_leader_y`；
  - `drawing.symbols.hint` 与 `drawing.symbols.weld_hint` 更新为提及**可选** paper 引线目标
    X/Y、引线与 V 形箭头，以及引线不随符号行持久化；
  - `drawing.symbols.weld_invalid` 更新为提及引线目标需成对、为有限数值。
- 测试 `apps/desktop-ui/test/drawing-symbols-panel.test.ts`（412 行）：
  - helper 旧形式（含空 leader 参数）、新 `LEADER x y` 形式/规范化、只填一侧与非法/非有限
    拒绝；
  - 面板源码断言：`weldLeaderX`/`weldLeaderY` 状态、两个新 i18n 键、新调用参数、单一
    `invoke('cad_command')`、`role="alert"`、`weld_invalid` 键；
  - i18n 双目录键集包含新键且新增提示断言；
  - `SymbolsPanel.tsx`/`symbols.ts` ≤1000 行断言。
  - `apps/desktop-ui/test/mechanical-domain.test.ts` 的旧 3 参数 `weldSymbolCommand`
    断言保持兼容（默认参数为空）。
- 不修改命令名（复用 `WELDSYMBOL`）、命令域表、ribbon/tray 槽位、IPC 通道、命令 ID。

## 5. 主控验证命令（**全部 NOT RUN**）

```text
cargo test -p cad-app --lib tests::drawing::weldment --locked
cargo test -p cad-app --test weldment_symbols --locked
cargo test -p cad-ui-core tests_commands::weldsymbol_leader_arguments --locked
cargo test -p cad-ui-core tests_tools_routing --locked
cargo test -p cad-ui-core --locked
(cd apps/desktop-ui && node --test test/drawing-symbols-panel.test.ts test/mechanical-domain.test.ts)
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

- 引线几何只存在于本次写入的纸张实体中，不写入 `WeldSymbol` 行：保存/重开后只有符号 TEXT
  与 `session.weld_symbols` 行恢复，**引线/箭头不会重建**，也不存在关联更新；这是明示边界。
- 引线起点是 TEXT 锚点 `(35, anchor)`，未按文字实际宽度裁切（与旧 TEXT 位置一致）；
  文字较长时引线可能穿过文字，未实现引线布局编辑器（诊断消息明示）。
- 前端本地只校验成对/有限/十进制；引线与锚点重合由宿主以 `weldment.symbol_leader`
  拒绝并原样显示宿主错误，面板不会显示 `weld_invalid`。
- 两个空字符串以外，前端不接受 `1e2`/`0x10` 这类字面量（`decimal` helper 的既有规则）；
  宿主 `f64::from_str` 本身接受指数形式，直接键入命令行的用户可能遇到“前端拒绝、宿主接受”
  的差异（既有 length/angle 同样）。
- 多条符号的引线/箭头共享 `draw_order` 890/891/892，未做逐条唯一序号。
- 所有结论只来自源码与测试编辑；未运行编译/测试/门禁/截图，真实宿主 IPC、渲染与持久化
  运行时证据 **NOT VERIFIED**。
