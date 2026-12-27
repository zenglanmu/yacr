# 验证记录：机械设计域第 191 轮 — `BALLOON` 可选 `LEADER`（lane `balloonleader`）

分支：`solidworks/r191-balloonleader`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r191-balloonleader`，基于 main `72f8bfcec`，
含第 190 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：只编辑了文件（仅用 `rustfmt`
对改动 Rust 文件做了同版格式化，并用 `python3 json.load` 确认两个 i18n 文件可解析、各 11028 键），
所有验证由主控统一运行。运行事实全部 **NOT VERIFIED**。

无 schema/minor、无新命令 ID、无新诊断码（复用既有 `drawing.balloon_argument` /
`drawing.balloon_item` / `drawing.symbol_position` / `drawing.balloon_created`）、无插件/依赖。
i18n 仅新增前端 2 键（11026 → **11028**）。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-ui-core/src/session/drawing_arguments/symbols_argument.rs`（199 → 217 行） | `balloon_argument` 接受 `BALLOON <item> <x> <y> [LEADER <tx> <ty>]`；3 token 旧形式逐字保持；6 token 且 `parts[3]` 大小写不敏感等于 `LEADER`、tx/ty 有限 f64 → `leader: Some([tx, ty])`；其余（4/5/7+ token、非 LEADER 关键字、缺值、多值、非数字、NaN/inf）→ `drawing.balloon_argument: BALLOON takes <item> <x> <y> [LEADER <tx> <ty>]; got {text}`；item/x/y 旧错误码保持；模块/方法文档同步 |
| `crates/cad-app/src/command_payload/symbols.rs`（68 → 72 行） | `BalloonInput` 新增 `pub leader: Option<[f64; 2]>` 与文档；模块文档同步（BALLOON 可有静态纸张引线） |
| `crates/cad-app/src/command_payload.rs`（999 行，不变） | `CommandPayload::Balloon` 的同名变体文档改为新语法（单行替换，不增行） |
| `crates/cad-app/src/command_id/ids.rs`（1000 行，不变） | `CommandId::Balloon` 注释同行改为 `BALLOON <item> <x> <y> [LEADER <tx> <ty>]`（不增行） |
| `crates/cad-app/src/app_drawing_symbols.rs`（699 → 800 行） | 读 `input.leader`；leader 两坐标有限校验；计算 `rim = center + 5·unit(target−center)`；同事务写纸张 LINE（rim→target）与两段 V 箭头（同 DRAWNOTE 3 mm / ±15° / tip 在目标）；诊断分支（无 leader 旧文案逐字保持）；模块文档同步 |
| `crates/cad-app/src/tests/drawing/symbols.rs`（463 → 468 行） | 既有 `balloon(item, x, y)` helper 补 `leader: None`（旧断言不放宽） |
| `crates/cad-app/src/tests/drawing/balloon_leader.rs`（新增 310 行，4 个 `#[test]`） | 见 §3 |
| `crates/cad-app/src/tests/drawing/mod.rs`（+1 行） | 注册 `mod balloon_leader;` |
| `crates/cad-ui-core/src/session/tests/tests_commands/drawing_symbol_arguments.rs`（177 → 214 行） | 语法测试补 3/6 token 接受、大小写 LEADER、小数/负数；拒绝 4/5/7/9 token、非 LEADER、缺值、非数字、NaN/inf；断言 `balloon_argument` 文案含新语法 |
| `apps/desktop-ui/src/domains/drawing/symbols.ts`（160 → 175 行） | `balloonCommand(item, x, y, leaderX = '', leaderY = '')`：两者空/纯空白 → 旧 3 token 输出；两者都有且有限 → 末尾 ` LEADER <tx> <ty>`；仅一个/非法/非有限 → `null` |
| `apps/desktop-ui/src/domains/drawing/SymbolsPanel.tsx`（257 行） | 新增 `balloonLeaderX`/`balloonLeaderY` state（默认空）与两个可选 number 输入（键 `drawing.symbols.balloon_leader_x`/`_y`）；调用 `balloonCommand(item, x, y, balloonLeaderX, balloonLeaderY)`；本地非法复用 `drawing.symbols.invalid`；单 `invoke`/role=alert 保持 |
| `apps/desktop-ui/src/commands/argument-extras-grammar.ts`（443 行） | `isBalloonArgument` 接受 3/6 token，第 4 token 大小写不敏感 `LEADER`，后两 token 有限十进制；拒绝 4/5/7+、非 LEADER、缺值/坏值/非有限 |
| `apps/desktop-ui/src/commands/argument-commands.ts`（注释） | `BALLOON` 注释补 `[LEADER <tx> <ty>]` |
| `crates/cad-ui-core/i18n/{zh-CN,en}.json` | 新增 2 键：`drawing.symbols.balloon_leader_x`（“序号引线目标 X（可选）” / “Balloon leader target X (optional)”）、`drawing.symbols.balloon_leader_y`（“序号引线目标 Y（可选）” / “Balloon leader target Y (optional)”）；总数 11026 → **11028** |
| `apps/desktop-ui/test/pending-copy.test.ts`（89 行） | `TOTAL_KEYS` 11026 → **11028**，测试名同步 |
| `apps/desktop-ui/test/drawing-symbols-panel.test.ts`（412 → 456 行） | 新增 balloon + leader helper 成功/部分/非法/非有限用例；面板源扫描新 state/输入/键/5 参调用；副本键列表与精确 `drawing.symbols.*` 键集补 2 新键 |
| `apps/desktop-ui/test/drawing-domain.test.ts`（311 行） | `BALLOON` 语法补可选 LEADER 接受/大小写/小数负数与 4/5/7/非 LEADER/缺值/坏值拒绝 |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts`（275 行） | 目录总数断言 11026 → 11028（既有全目录键数测试同步，防回归） |
| `apps/desktop-ui/test/detail-scale.test.ts`（181 行） | 目录总数断言 11026 → 11028（同上） |
| `AGENTS.md` | 未改：`grep -in balloon AGENTS.md` 无匹配（无 BALLOON 句可补） |
| `docs/validation-mechanical-ui-r191-balloonleader.md`（新增） | 本记录 |

所有改动文件均 ≤1000 行（`ids.rs` 仍 1000 行、`command_payload.rs` 仍 999 行）。
新增 TS/TSX 无硬编码中文、只用可剥离语法；无 `enum`/`namespace`/参数属性；无 `part<数字>` 命名。

## 2. 语法 / payload / 宿主几何 / 错误码

### 2.1 语法（`cad-ui-core`）

- 3 token 旧形式：`3 35 200`、`1 -10 2.5`、`12 0 0` → 与第 190 轮相同，`leader: None`。
- 6 token：`3 35 200 LEADER 80 220`、`3 35 200 leader 80 220`、`3 35 200 Leader 80.5 -220`、
  `1 -10 2.5 LEADER -5 3.25` → `leader: Some([tx, ty])`。
- 拒绝（统一 `drawing.balloon_argument`，文案
  `BALLOON takes <item> <x> <y> [LEADER <tx> <ty>]; got {text}`）：
  4/5/7+ token、`parts[3]` 非 `LEADER`（大小写不敏感比较）、tx/ty 缺值、非数字、`NaN`、`inf`、`-inf`。
- item 非正整数仍为 `drawing.balloon_item`；x/y 非有限仍为 `drawing.symbol_position`。

### 2.2 Host（`app_drawing_symbols.rs`）

- 新增常量：`BALLOON_LEADER_ORDER = 811`、`BALLOON_ARROW_ORDER = 812`（两段 V 箭头 812/813）、
  `BALLOON_ARROW_LENGTH = 3.0`、`BALLOON_ARROW_HALF_ANGLE = PI/12`、`BALLOON_LEADER_MIN_DISTANCE = 1e-9`。
- leader 前置校验（全部在 `commit_symbol_entities` 之前，零写入）：
  - tx/ty 非有限（NaN/±inf）→ `drawing.symbol_position: BALLOON leader coordinates must be finite`；
  - `hypot(target−center) <= 1e-9` → `drawing.symbol_position: BALLOON leader target must differ from the balloon centre`；
  - 目标落在圆周上（`hypot(rim−target) <= 1e-9`，零长度引线/箭头方向无定义）→
    `drawing.symbol_position: BALLOON leader target must differ from the balloon rim`（额外防御规则，文档化）。
- 几何：`unit = (target−center)/distance`、`rim = center + 5·unit`；引线 LINE `rim → target`
  （layer 0、`SpaceId::Paper(layout)`、order 811）；两段 V 箭头从 target 出发，方向为
  `anchor = (rim−target)/hypot(rim−target)` 绕 ±15°，腿长 3.0，order 812/813（tip 落在 target，V 朝 rim 张开，
  与 DRAWNOTE 同一规则；常量在本文件复制并注明先例，未改 `app_drawing_note.rs`）。
- 实体顺序：circle(810)、text(810)、leader LINE(811)、arrow leg(812)、arrow leg(813)；有 leader 共 5 实体，
  一步事务/一步 undo；无 leader 仍 2 实体（circle+text）。
- 无 leader 回归：实体顺序/几何/order 810/诊断文案（
  `BALLOON: wrote item N as a 5 mm paper circle at (x , y); leaders, associative BOM links and a symbol library are NOT IMPLEMENTED`）
  与旧代码逐字一致；新测试断言该完整文案、revision+1、undo 清空。
- 有 leader 诊断：`drawing.balloon_created`，文案
  `BALLOON: wrote item N as a 5 mm paper circle at (x , y) with a leader line and V arrow to (tx , ty); associative BOM links and a symbol library are NOT IMPLEMENTED`
  （不再声称 leaders NOT IMPLEMENTED；测试断言含新片段且不含旧 `leaders, associative`）。
- `HOLECALLOUT` 等其它符号不接 leader。

### 2.3 前端

- `symbols.ts`：`balloonCommand` 4/5 参可选，行为见 §1；输出与旧 3 token 形式逐字兼容。
- `argument-extras-grammar.ts`：前端参数语法接受 3/6 token，其余同宿主形状；不新增诊断码/错误类型。
- `SymbolsPanel.tsx`：两个可选输入留空 = 无引线；只填一个或任一非法（含非有限，number input 的浏览器语义
  由 helper 兜底）→ 本地 `drawing.symbols.invalid`，不发起 IPC；合法则单次 `cad_command`。
- i18n 两目录成对新增 2 键，总数 11028；`pending-copy.test.ts` 与两处既有全目录键数断言同步。

## 3. 新测试（`balloon_leader.rs`，4 项）与语法测试

| 测试 | 断言 |
|---|---|
| `balloon_without_leader_keeps_the_old_circle_text_and_diagnostic` | 2 实体（AcDbCircle 半径 5 + AcDbText “7”，高 3.0），均 layer 0 / paper LayoutId(1) / order 810；诊断 code 与完整旧文案逐字相等；revision+1；undo 后两实体均消失、810–813 band 空 |
| `balloon_leader_adds_rim_line_and_v_arrowhead_in_one_undo_step` | 5 实体；order 810/810/811/812/813；leader 起点=rim（center+5·unit）、终点=target；两箭头腿起于 target、终点了 target+3·(±15° 旋转 anchor)；诊断含 `with a leader line and V arrow to (80 , 220)` 且不含旧 `leaders, associative`；revision+1；一步 undo 移除全部 5 个对象 |
| `balloon_leader_refuses_non_finite_coincident_or_rim_targets_without_writing` | NaN/inf/-inf → `drawing.symbol_position` + “finite”；target=center 与 5e-10 偏离 → “centre”；target=(40,200) 在半径 5 圆周上 → “rim”；revision 不变、band 空 |
| `balloons_with_and_without_leaders_coexist_without_order_conflicts` | 先无 leader 后有 leader：2+5=7 实体；order 810×4、811×1、812×1、813×1；一次 undo 只移除带 leader 的 balloon（剩 2 行 810），再 undo 清空 |

`cad-ui-core` `drawing_symbol_arguments.rs`：扩展 balloon 用例覆盖 §2.1 全部接受/拒绝并断言新文案；
其它符号用例未放宽。既有 `symbols.rs` 仅补 `leader: None`。

前端测试：`drawing-symbols-panel.test.ts` 新增 helper 成功/空/空白/部分/非法/非有限用例，面板源扫描新键与
5 参调用，副本键集与精确 `drawing.symbols.*` 键列表补 2 新键；`drawing-domain.test.ts` 语法用例补 LEADER；
`pending-copy.test.ts`、`detail-ellipse-panel.test.ts`、`detail-scale.test.ts` 目录键数同步为 11028。

## 4. 主控验证命令（本 lane 均 NOT RUN）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r191-balloonleader
cargo test -p cad-app --lib balloon
cargo test -p cad-app --lib symbol
cargo test -p cad-ui-core --lib balloon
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

- 本 lane 未跑编译器/测试/clippy；`balloon_leader.rs` 与 `SymbolsPanel.tsx` 需主控以
  `cargo test -p cad-app --lib balloon`、`npm test` 验证（尤其新测试的借用/类型与 TS 语法）。
- `BALLOON` 有 leader 时诊断文案从旧 “leaders ... NOT IMPLEMENTED” 改为带 leader 描述；无 leader 时
  文案逐字保持（测试已钉住）。若主控有其它未在仓库内的旧精确断言，需要同步。
- 额外规则“target 在圆周上（零长度引线）拒绝 `drawing.symbol_position`”是 lane 按“零长度引线无意义”
  补充的防御；文档与测试已写明，未新增诊断码。
- 未单独新增 `.ymodel` 保存/重开用例：leader 三行均为普通纸空间 `SemanticGeometry::Line` 行（layer 0），
  走既有通用持久化路径；如需专门覆盖可后续在 `tests/drawing` 的保存/重开夹具中追加。
- 前端两个新输入复用 `drawing.symbols.invalid`（未新增 invalid 键），非法时错误提示文案不区分
  balloon/其它符号；如后续需要更精确的本地提示，可再扩展（会增 i18n 键数）。
