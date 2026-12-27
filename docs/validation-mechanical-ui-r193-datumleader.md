# 验证记录：机械设计域第 193 轮 — `DATUMFEATURE` 可选 `LEADER`（lane `datumleader`）

分支：`solidworks/r193-datumleader`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r193-datumleader`，基于 main `beef17081`，
含第 192 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：只编辑了文件（仅用同版 `rustfmt`
对改动 Rust 文件做了格式化，并用 `python3 json.load` 确认两个 i18n 文件可解析、各 11030 键），
所有验证由主控统一运行。运行事实全部 **NOT VERIFIED**。

无 schema/minor、无新命令 ID、无新诊断码（复用既有 `drawing.datumfeature_argument` /
`drawing.datum_letter` / `drawing.symbol_position` / `drawing.datumfeature_created`）、
无插件/依赖。i18n 仅新增前端 2 键（11028 → **11030**）。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-ui-core/src/session/drawing_arguments/symbols_argument.rs` | `datumfeature_argument` 接受 `DATUMFEATURE <letter> <x> <y> [LEADER <tx> <ty>]`；3 token 旧形式逐字保持；6 token 且 `parts[3]` 大小写不敏感等于 `LEADER`、tx/ty 有限 f64 → `leader: Some([tx, ty])`；其余（4/5/7+ token、非 LEADER 关键字、缺值、多值、非数字、NaN/inf）→ `drawing.datumfeature_argument: DATUMFEATURE takes <letter> <x> <y> [LEADER <tx> <ty>]; got {text}`；letter/x/y 旧校验与旧错误码（`drawing.datum_letter` / `drawing.symbol_position`）保持；模块/方法文档同步 |
| `crates/cad-app/src/command_payload/symbols.rs` | `DatumFeatureInput` 新增 `pub leader: Option<[f64; 2]>` 与文档；模块文档同步（DATUMFEATURE 可有静态纸张引线） |
| `crates/cad-app/src/command_payload.rs`（999 行，不变） | `CommandPayload::DatumFeature` 的变体文档改为新语法（单行替换，不增行） |
| `crates/cad-app/src/command_id/ids.rs`（1000 行，不变） | `CommandId::DatumFeature` 注释同行改为 `DATUMFEATURE <letter> <x> <y> [LEADER <tx> <ty>]`（不增行） |
| `crates/cad-app/src/app_drawing_symbols.rs`（800 → 891 行） | 抽共享 `push_leader` helper（leader LINE + 两段 V 箭头，参数化 order；BALLOON 行为/实体顺序/orders 不变）；新增常量 `DATUM_LEADER_ORDER = 821`、`DATUM_ARROW_ORDER = 822`；通用箭头常量改名 `SYMBOL_ARROW_LENGTH` / `SYMBOL_ARROW_HALF_ANGLE` / `SYMBOL_LEADER_MIN_DISTANCE`（值不变）；读 `input.leader` 并校验；几何起点为正方形框边交点；诊断分支（无 leader 旧文案逐字保持）；模块文档同步 |
| `crates/cad-app/src/tests/drawing/symbols.rs` | 既有 `datum(letter, x, y)` helper 补 `leader: None`（旧断言不放宽） |
| `crates/cad-app/src/tests/drawing/datum_leader.rs`（新增 345 行，4 个 `#[test]`） | 见 §3 |
| `crates/cad-app/src/tests/drawing/mod.rs`（+1 行） | 注册 `mod datum_leader;` |
| `crates/cad-ui-core/src/session/tests/tests_commands/drawing_symbol_arguments.rs` | datum 语法测试补 3/6 token 接受、大小写 LEADER、小数/负数；拒绝 4/5/6(非 LEADER)/7/9 token、非 LEADER、缺值、非数字、NaN/inf；断言 `datumfeature_argument` 文案含新语法 |
| `apps/desktop-ui/src/domains/drawing/symbols.ts` | `datumFeatureCommand(letter, x, y, leaderX = '', leaderY = '')`：两者空/纯空白 → 旧 3 token 输出；两者都有且有限 → 末尾 ` LEADER <tx> <ty>`；仅一个/非法/非有限 → `null`；旧 3 参调用兼容 |
| `apps/desktop-ui/src/domains/drawing/SymbolsPanel.tsx` | 新增 `datumLeaderX`/`datumLeaderY` state（默认空）与两个可选 number 输入（键 `drawing.symbols.datum_leader_x`/`_y`）；调用 `datumFeatureCommand(letter, x, y, datumLeaderX, datumLeaderY)`；本地非法复用 `drawing.symbols.invalid`；单 `invoke`/role=alert 保持 |
| `apps/desktop-ui/src/commands/argument-extras-grammar.ts` | `isDatumFeatureArgument` 接受 3/6 token，第 4 token 大小写不敏感 `LEADER`，后两 token 有限十进制；拒绝 4/5/7+、非 LEADER、缺值/坏值/非有限 |
| `apps/desktop-ui/src/commands/argument-commands.ts`（注释） | `DATUMFEATURE` 注释补 `[LEADER <tx> <ty>]` |
| `crates/cad-ui-core/i18n/{zh-CN,en}.json` | 新增 2 键：`drawing.symbols.datum_leader_x`（“基准引线目标 X（可选）” / “Datum leader target X (optional)”）、`drawing.symbols.datum_leader_y`（“基准引线目标 Y（可选）” / “Datum leader target Y (optional)”）；总数 11028 → **11030** |
| `apps/desktop-ui/test/pending-copy.test.ts` | `TOTAL_KEYS` 11028 → **11030**，测试名同步 |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts` | 全目录键数断言 11028 → **11030** |
| `apps/desktop-ui/test/detail-scale.test.ts` | 全目录键数断言 11028 → **11030** |
| `apps/desktop-ui/test/drawing-symbols-panel.test.ts` | 新增 datum + leader helper 成功/空/空白/部分/非法/非有限用例；面板源扫描新 state/输入/键/5 参调用；副本键列表与精确 `drawing.symbols.*` 键集补 2 新键 |
| `apps/desktop-ui/test/drawing-domain.test.ts` | `DATUMFEATURE` 语法补可选 LEADER 接受/大小写/小数负数与 4/5/7/非 LEADER/缺值/坏值拒绝 |
| `AGENTS.md` | 未改：`grep -n DATUMFEATURE AGENTS.md` 无匹配（无 DATUMFEATURE 句可补） |
| `docs/validation-mechanical-ui-r193-datumleader.md`（新增） | 本记录 |

所有改动文件均 ≤1000 行（`ids.rs` 仍 1000 行、`command_payload.rs` 仍 999 行）。
新增 TS/TSX 无硬编码中文、只用可剥离语法；无 `enum`/`namespace`/参数属性；无 `part<数字>` 命名。

## 2. 语法 / payload / 宿主几何 / 错误码

### 2.1 语法（`cad-ui-core`）

- 3 token 旧形式：`A 10 20`、`12 0 0`、`Z -5 3.5` → 与旧行为相同，`leader: None`。
- 6 token：`A 10 20 LEADER 80 220`、`A 10 20 leader 80 220`、`A 10 20 Leader 80.5 -220`、
  `12 0 0 LEADER -5 3.25` → `leader: Some([tx, ty])`。
- 拒绝（统一 `drawing.datumfeature_argument`，文案
  `DATUMFEATURE takes <letter> <x> <y> [LEADER <tx> <ty>]; got {text}`）：
  4/5/7/9 token、6 token 但 `parts[3]` 非 `LEADER`（如 `TRAILER`、纯数字）、tx/ty 缺值、非数字、`NaN`、`inf`、`-inf`。
- letter 非 1..=2 ASCII 大写字母/数字仍为 `drawing.datum_letter`；x/y 非有限仍为 `drawing.symbol_position`。

### 2.2 Host（`app_drawing_symbols.rs`）

- 新增常量：`DATUM_LEADER_ORDER = 821`、`DATUM_ARROW_ORDER = 822`（两段 V 箭头 822/823）。
  既有 order 占用：`790..=792` DRAWNOTE leader、`800` notes、`810` 符号、`811..=813` BALLOON leader、
  `890..=892` WELD 符号 leader、`900/910/920/930/940` 纸张表格、`>= 1000` BOM；821..=823 未占用。
- 共享 helper `push_leader(candidate, layout, entities, rim, target, leader_order, arrow_order)`：
  写 leader LINE（`rim → target`）与两段 V 箭头（起于 target、方向 `anchor=(rim−target)/|rim−target|`
  绕 ±15°、腿长 3.0、order `arrow_order`/`arrow_order+1`）。BALLOON 改调该 helper（same geometry / entity
  顺序 / 811-813 orders）——无 leader 行为逐字不变。
- leader 前置校验（全部在实体分配/`commit_symbol_entities` 之前，失败零写入）：
  - tx/ty 非有限（NaN/±inf）→ `drawing.symbol_position: DATUMFEATURE leader coordinates must be finite`；
  - `hypot(target−center) <= 1e-9` → `drawing.symbol_position: DATUMFEATURE leader target must differ from the datum feature centre`；
  - 目标恰落在正方形框边界（`hypot(rim−target) <= 1e-9`，零长度引线/箭头方向无定义）→
    `drawing.symbol_position: DATUMFEATURE leader target must differ from the datum frame edge`（额外防御规则，文档化）。
- 几何：datum 框为 6 mm 正方形（半边长 3.0），中心 `(x, y)`。方向 `unit=(target−center)/distance`；
  射线与正方形框边交点的参数 `reach = 3 / max(|ux|, |uy|)`，起点 `rim = center + reach·unit`
  （即右/左/上/下某条边的精确交点；例：center (60,200)、target (100,220) → rim = (63, 201.5)）。
  引线 LINE `rim → target`（layer 0、`SpaceId::Paper(layout)`、order 821）；两段 V 箭头 tip 在 target，
  朝 rim 张开（与 BALLOON/DRAWNOTE 同一规则）。
- 实体顺序：4 条框线(810)、letter TEXT(810)、leader LINE(821)、arrow leg(822)、arrow leg(823)；
  有 leader 共 8 实体，一步事务/一步 undo；无 leader 仍 5 实体（4 框线 + letter）。
- 无 leader 回归：实体顺序/几何/框 6 mm/order 810/诊断文案
  （`DATUMFEATURE: wrote a 6 mm square frame for "A" at (60 , 200); associative datum targets and a symbol library are NOT IMPLEMENTED`）
  与旧代码逐字一致；新测试断言该完整文案、revision+1、undo 清空。
- 有 leader 诊断：`drawing.datumfeature_created`，文案
  `DATUMFEATURE: wrote a 6 mm square frame for "A" at (60 , 200) with a leader line and V arrow to (100 , 220); associative datum targets and a symbol library are NOT IMPLEMENTED`
  （测试断言含 `with a leader line and V arrow to (tx , ty)` 且不含旧 `at (x , y); associative`）。
- payload 错文案：`DATUMFEATURE takes a DatumFeature { letter, x, y, leader } payload`。

### 2.3 前端

- `symbols.ts`：`datumFeatureCommand` 4/5 参可选，行为见 §1；输出与旧 3 token 形式逐字兼容。
- `argument-extras-grammar.ts`：前端参数语法接受 3/6 token，其余同宿主形状；不新增诊断码/错误类型。
- `SymbolsPanel.tsx`：两个可选输入留空 = 无引线；只填一个或任一非法（含非有限）→ 本地
  `drawing.symbols.invalid`，不发起 IPC；合法则单次 `cad_command`。沿用既有 `role=alert` 与单 `invoke`。
- i18n 两目录成对新增 2 键，总数 11030；`pending-copy.test.ts` 与两处既有全目录键数断言同步。

## 3. 新测试（`datum_leader.rs`，4 项）与语法测试

| 测试 | 断言 |
|---|---|
| `datum_without_leader_keeps_the_old_frame_letter_and_diagnostic` | 5 实体（4 AcDbLine + AcDbText），均 layer 0 / paper LayoutId(1) / order 810；框范围 x∈[57,63]、y∈[197,203]；letter “A” 位置 (60,200)、高 3.0；诊断 code 与完整旧文案逐字相等；revision+1；undo 后 5 实体均消失、810–823 band 空 |
| `datum_leader_adds_frame_edge_line_and_v_arrowhead_in_one_undo_step` | 8 实体；type 顺序 Line×4/Text/Line×3；order 810×5、821/822/823；leader 起点=(63,201.5)（框右边方向交点）、终点=(100,220)；两箭头腿起于 target、终点了 target+3·(±15° 旋转 anchor)；诊断含 `with a leader line and V arrow to (100 , 220)` 且不含旧 `at (60 , 200); associative`；revision+1；一步 undo 移除全部 8 个对象 |
| `datum_leader_refuses_non_finite_coincident_or_frame_edge_targets_without_writing` | NaN/inf/-inf → `drawing.symbol_position` + “finite”；target=center 与 5e-10 偏离 → “centre”；target 在右边中点 (63,200)、上边中点 (60,203)、角点 (63,203) → “edge”；revision 不变、band 空 |
| `datums_with_and_without_leaders_coexist_without_order_conflicts` | 先无 leader 后有 leader：5+8=13 实体；order 810×10、821×1、822×1、823×1；一次 undo 只移除带 leader 的 datum（剩 5 行 810），再 undo 清空 |

`cad-ui-core` `drawing_symbol_arguments.rs`：扩展 datum 用例覆盖 §2.1 全部接受/拒绝并断言新文案；
其它符号用例未放宽。既有 `symbols.rs` 仅补 `leader: None`。

前端测试：`drawing-symbols-panel.test.ts` 新增 datum helper 成功/空/空白/部分/非法/非有限用例，面板源扫描
新 state/输入/键/5 参调用，副本键集与精确 `drawing.symbols.*` 键列表补 2 新键；`drawing-domain.test.ts`
语法用例补 LEADER；`pending-copy.test.ts`、`detail-ellipse-panel.test.ts`、`detail-scale.test.ts`
目录键数同步为 11030。

## 4. 主控验证命令（本 lane 均 NOT RUN）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r193-datumleader
cargo test -p cad-app --lib datum
cargo test -p cad-app --lib symbol
cargo test -p cad-ui-core --lib datum
cargo test -p cad-ui-core --lib symbol
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-fixture-manifest.py
```

## 5. 风险点

- 本 lane 未跑编译器/测试/clippy；`datum_leader.rs` 与 `SymbolsPanel.tsx` 需主控以
  `cargo test -p cad-app --lib datum`、`cargo test -p cad-ui-core --lib datum`、`npm test` 验证
  （尤其新测试的借用/类型与 TS 语法）。
- `DATUMFEATURE` 有 leader 时诊断文案从旧 `at (x , y); associative ...` 改为带 leader 描述；无 leader 时
  文案逐字保持（测试已钉住）。若主控或其它分支有未同步的旧精确断言，需要同步。
- 额外规则“target 在框边上（零长度引线）拒绝 `drawing.symbol_position`”按 r191 BALLOON 同模式补充；
  未新增诊断码。target 在框内（非中心、非边界）时射线与框边交点在 target 外侧，引线从远侧框边穿过框内
  到 target——与 BALLOON 对框内目标的既有处理一致（未额外拒绝，按简洁实现记录）。
- `push_leader` 重构了 BALLOON 的实体写入循环，理论上实体 id 分配顺序/几何/orders 不变
  （原顺序：先 leader LINE，再 +15° 腿，再 -15° 腿）；由既有 `balloon_leader.rs` 4 项回归钉住。
- 未单独新增 `.ymodel` 保存/重开用例：leader 三行均为普通纸空间 `SemanticGeometry::Line` 行（layer 0），
  走既有通用持久化路径；如需专门覆盖可后续在 `tests/drawing` 的保存/重开夹具中追加。
- 前端两个新输入复用 `drawing.symbols.invalid`（未新增 invalid 键），非法时错误提示文案不区分
  balloon/datum/其它符号；如后续需要更精确的本地提示，可再扩展（会增 i18n 键数）。
