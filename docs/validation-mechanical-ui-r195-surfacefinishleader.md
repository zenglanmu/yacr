# 验证记录：机械设计域第 195 轮 — `SURFACEFINISH` 可选 `LEADER`（lane `surfacefinishleader`）

分支：`solidworks/r195-surfacefinishleader`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r195-surfacefinishleader`，基于 main `3f3c6f16e`，
含第 194 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：只编辑了文件（仅用 `python3 json.load`
确认两个 i18n 文件可解析、各 11034 键），所有验证由主控统一运行。运行事实全部 **NOT VERIFIED**。

无 schema/minor、无新命令 ID、无新诊断码（复用既有 `drawing.surfacefinish_argument` /
`drawing.symbol_position` / `drawing.surfacefinish_text` / `drawing.surfacefinish_created`）、
无插件/依赖。i18n 仅新增前端 2 键（11032 → **11034**）。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-ui-core/src/session/drawing_arguments/symbols_argument.rs` | `surfacefinish_argument` 接受 `SURFACEFINISH <x> <y> [LEADER <tx> <ty>] <text>`；3+ token 旧形式逐字保持；新引线形式判定同 GEOMTOL：文本首 token（即 `tokens[3]`）大小写不敏感等于 `LEADER`、随后 `tokens[4]`/`tokens[5]` 均为有限 f64、且 `tokens[6..]` 非空 → `leader: Some([tx, ty])`、`text = tokens[6..].join(" ")`；否则整段回退旧规则（x/y 后全部内容为 text、`leader: None`、保留原内部空格）；缺 x/y → `drawing.surfacefinish_argument: SURFACEFINISH takes <x> <y> [LEADER <tx> <ty>] <text>; got {text}`；缺文本 → `drawing.surfacefinish_text`；x/y 非有限 → `drawing.symbol_position`；模块/方法文档同步 |
| `crates/cad-app/src/command_payload/symbols.rs` | `SurfaceFinishInput` 新增 `pub leader: Option<[f64; 2]>` 与文档；模块文档同步 |
| `crates/cad-app/src/command_payload.rs`（999 行，不变） | `CommandPayload::SurfaceFinish` 变体文档改为新语法（单行替换） |
| `crates/cad-app/src/command_id/ids.rs`（999 → 998 行） | `CommandId::SurfaceFinish` 注释同行压缩为新语法注释（不增行） |
| `crates/cad-app/src/app_drawing_symbols.rs`（968 → 997 行） | 新增常量 `SURFACE_LEADER_ORDER = 841`、`SURFACE_ARROW_ORDER = 842`；读并校验 `input.leader`；引线起点 = underline tick 左端 anchor `(x, y - 1.2)`；复用共享 `push_leader`；诊断分支（无 leader 旧文案逐字保持）；模块/方法文档压缩同步 |
| `crates/cad-app/src/tests/drawing/symbols.rs` | 既有 `surface(x, y, text)` helper 补 `leader: None`（旧断言不放宽） |
| `crates/cad-app/src/tests/drawing/surfacefinish_leader.rs`（新增 364 行，5 个 `#[test]`） | 见 §3 |
| `crates/cad-app/src/tests/drawing/mod.rs`（+1 行） | 注册 `mod surfacefinish_leader;` |
| `crates/cad-ui-core/src/session/tests/tests_commands/drawing_symbol_arguments.rs` | surfacefinish 语法矩阵：旧文本、带 LEADER 数值（大小写/小数/负数）、LEADER 开头非数字/NaN/缺尾文本按旧文本接受；缺 x/y、缺文本、非有限 x/y 拒绝；断言 `surfacefinish_argument` 文案含新语法 |
| `apps/desktop-ui/src/domains/drawing/symbols.ts` | `surfaceFinishCommand(x, y, text, leaderX = '', leaderY = '')`：两者空/纯空白 → 旧输出 `SURFACEFINISH x y text`；两者都有且有限 → `SURFACEFINISH x y LEADER tx ty text`（LEADER 在坐标与文本之间，文本仍最后）；仅一个/非法/非有限 → `null`；旧三参调用兼容 |
| `apps/desktop-ui/src/domains/drawing/SymbolsPanel.tsx` | 新增 `surfaceGuideX`/`surfaceGuideY` state（默认空；命名避免 `mleader` 源扫描）与两个可选 number 输入（键 `drawing.symbols.surfacefinish_leader_x`/`_y`）；调用 `surfaceFinishCommand(x, y, finishText, surfaceGuideX, surfaceGuideY)`；本地非法复用 `drawing.symbols.invalid`；单 `invoke`/role=alert 保持 |
| `apps/desktop-ui/src/commands/argument-extras-grammar.ts` | `isSurfaceFinishArgument` 接受可选 `LEADER <tx> <ty>` 前缀文本；规则同宿主：`LEADER` + 两个有限十进制 + 仍有文本 → 引线；否则整段旧文本（含 `LEADER foo`、`LEADER 80 220`）；拒绝 x/y 非有限、缺 y、空文本 |
| `apps/desktop-ui/src/commands/argument-commands.ts`（注释） | `SURFACEFINISH` 注释补 `[LEADER <tx> <ty>]` |
| `crates/cad-ui-core/i18n/{zh-CN,en}.json` | 新增 2 键：`drawing.symbols.surfacefinish_leader_x`（“表面粗糙度引线目标 X（可选）” / “Surface finish leader target X (optional)”）、`drawing.symbols.surfacefinish_leader_y`（“表面粗糙度引线目标 Y（可选）” / “Surface finish leader target Y (optional)”）；总数 11032 → **11034** |
| `apps/desktop-ui/test/pending-copy.test.ts` | `TOTAL_KEYS` 11032 → **11034**，测试名同步 |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts` | 全目录键数断言 11032 → **11034** |
| `apps/desktop-ui/test/detail-scale.test.ts` | 全目录键数断言 11032 → **11034** |
| `apps/desktop-ui/test/drawing-symbols-panel.test.ts` | 新增 surfacefinish + leader helper 成功/空/空白/部分/非法/非有限/文本以 LEADER 开头用例；面板源扫描新 state/输入/键/5 参调用；副本键列表与精确 `drawing.symbols.*` 键集补 2 新键；共享语法补 surfacefinish LEADER 接受与回退 |
| `apps/desktop-ui/test/drawing-domain.test.ts` | `SURFACEFINISH` 语法补可选 LEADER 接受/大小写/小数负数与 LEADER 前缀旧文本/非有限拒绝 |
| `AGENTS.md` | 未改：`grep -n SURFACEFINISH AGENTS.md` 无匹配 |
| `docs/validation-mechanical-ui-r195-surfacefinishleader.md`（新增） | 本记录 |

所有改动文件均 ≤1000 行。新增 TS/TSX 无硬编码中文、只用可剥离语法；无 `enum`/`namespace`/参数属性；
无 `part<数字>` 命名。

## 2. 语法 / 解析歧义 / payload / 宿主几何 / 错误码

### 2.1 语法（`cad-ui-core`）与歧义规则

- 旧形式：`10 20 Ra 3.2`、`10 20 TWO  SPACES`、`0 0 N7` → 与旧行为相同，
  `leader: None`，文本仍保留原内部分隔（`TWO  SPACES`）。
- 新引线形式（必须同时满足）：`tokens[3]` 大小写不敏感等于 `LEADER`；`tokens[4]`、`tokens[5]`
  都能解析为有限 f64（`NaN`/`inf` 不算）；`tokens[6..]` 至少一个 token → `leader: Some([tx, ty])`，
  `text = tokens[6..].join(" ")`。例：`10 20 LEADER 80 220 Ra 3.2`、
  `10 20 leader 80 220 Ra`、`10 20 Leader 80.5 -220 Ra 0.1`。
- **歧义回退**：任一条件不满足都走旧规则，x/y 后全部内容为自由文本、`leader: None`。因此
  `10 20 LEADER foo`（`LEADER foo` 文本）、`10 20 LEADER NaN 220`、`10 20 LEADER 80 220`
  （仅 3 个文本 token，没有剩余文本 → 整段是旧文本 `LEADER 80 220`，不产生引线）、
  `10 20 TRAILER 80 220` 都被接受为旧文本；这与旧版“文本可任意内容”保持兼容。
  引线形式下文本由 `join(" ")` 归一化空白；旧形式下保持原内部空格。
- 拒绝：缺 x 或 y → `drawing.surfacefinish_argument: SURFACEFINISH takes <x> <y> [LEADER <tx> <ty>] <text>; got {text}`；
  x/y 非有限 → `drawing.symbol_position: SURFACEFINISH needs two finite paper coordinates`；
  缺文本/空白文本 → `drawing.surfacefinish_text: SURFACEFINISH needs non-empty surface-finish text`。
  文本上界 64 字节与控制字符由宿主校验（沿用 `drawing.surfacefinish_text`）。

### 2.2 Host（`app_drawing_symbols.rs`）

- 新增常量：`SURFACE_LEADER_ORDER = 841`、`SURFACE_ARROW_ORDER = 842`（两段 V 箭头 842/843）。
  既有 order 占用：`790..=792` DRAWNOTE leader、`800` notes、`810` 符号、`811..=813` BALLOON leader、
  `821..=823` DATUMFEATURE leader、`831..=833` GEOMTOL leader、`890..=892` WELD 符号 leader、
  `900/910/920/930/940` 纸张表格、`>= 1000` BOM；841..=843 未占用。
- 既有几何（无 leader 逐字不变）：`3.5 mm` paper TEXT，位置 `(x, y)`（h/v 居中），
  underline tick LINE 从 `(x, y - 1.2)` 到 `(x + 8, y - 1.2)`，两者 layer 0 / paper / order 810。
- **引线起点（anchor）**：定义并实现为 underline tick 的左端 `(x, y - SURFACEFINISH_UNDERLINE_DROP)`
  = `(x, y - 1.2)`，不是文本原点 `(x, y)`（文本原点在 anchor 上方 1.2 mm）。
- 共享 `push_leader(candidate, layout, entities, rim, target, leader_order, arrow_order)`：
  写 leader LINE（`anchor → target`）与两段 V 箭头（起于 target、方向 `anchor=(anchor−target)/|anchor−target|`
  绕 ±15°、腿长 3.0、order `arrow_order`/`arrow_order+1`）。BALLOON/DATUMFEATURE/GEOMTOL 调用未改。
- leader 前置校验（在实体分配/`commit_symbol_entities` 之前，失败零写入）：
  - tx/ty 非有限（NaN/±inf）→ `drawing.symbol_position: SURFACEFINISH leader coordinates must be finite`；
  - `hypot(target−anchor) <= 1e-9` → `drawing.symbol_position: SURFACEFINISH leader target must differ from the surface-finish anchor`。
- 目标恰在文本原点 `(x, y)` 时 **接受**（与 anchor 相距 1.2 mm，不重合），引线从 underline 左端画到文本原点。
- 实体顺序：text(810)、underline(810)、leader LINE(841)、arrow leg(842)、arrow leg(843)；
  有 leader 共 5 实体，一步事务/一步 undo；无 leader 仍 2 实体。
- 无 leader 回归：实体顺序/几何/order 810/诊断文案
  （`SURFACEFINISH: wrote a 3.5 mm surface-finish text and its 8 mm underline at (x , y); associative surfaces, symbol-library variants and compound frames are NOT IMPLEMENTED`）
  与旧代码逐字一致；测试断言完整旧文案、revision+1、undo 清空。
- 有 leader 诊断：`drawing.surfacefinish_created`，文案
  `SURFACEFINISH: wrote a 3.5 mm surface-finish text and its 8 mm underline at (x , y) with a leader line and V arrow to (tx , ty); associative surfaces, symbol-library variants and compound frames are NOT IMPLEMENTED`
  （测试断言含 `with a leader line and V arrow to (tx , ty)` 且不含旧 `at (x , y); associative`）。
- payload 错文案：`SURFACEFINISH takes a SurfaceFinish { x, y, text, leader } payload`。

### 2.3 前端

- `symbols.ts`：`surfaceFinishCommand` 3/4/5 参可选，行为见 §1；无引线输出与旧 3 token 形式逐字兼容；
  引线输出在 `<x> <y>` 与 `<text>` 之间插入 ` LEADER <tx> <ty>`（文本始终最后）。
- `argument-extras-grammar.ts`：与 Rust 同规则回退；不新增诊断码/错误类型。
- `SymbolsPanel.tsx`：两个可选输入留空 = 无引线；只填一个或任一非法（含非有限）→ 本地
  `drawing.symbols.invalid`，不发起 IPC；合法则单次 `cad_command`。沿用既有 `role=alert` 与单 `invoke`。
  变量命名 `surfaceGuideX/Y` 不含连续 `mleader` 子串，避免 `mleader-tool.test.ts` 源扫描误撞。
- i18n 两目录成对新增 2 键，总数 11034；`pending-copy.test.ts` 与两处既有全目录键数断言同步。

## 3. 新测试（`surfacefinish_leader.rs`，5 项）与语法测试

| 测试 | 断言 |
|---|---|
| `surfacefinish_without_leader_keeps_the_old_text_underline_and_diagnostic` | 2 实体（AcDbText + AcDbLine），均 layer 0 / paper LayoutId(1) / order 810；text “Ra 3.2”（trim 后）位置 (60,200)、高 3.5；underline `(60,198.8)→(68,198.8)`；诊断 code 与完整旧文案逐字相等；revision+1；undo 后 2 实体均消失、810–843 band 空 |
| `surfacefinish_leader_adds_underline_anchor_line_and_v_arrowhead_in_one_undo_step` | 5 实体；type 顺序 Text/Line/Line×3；order 810×2、841/842/843；leader 起点=(60,198.8)（underline 左端 anchor）、终点=(100,220)；两箭头腿起于 target、终点为 target+3·(±15° 旋转 anchor 方向)；诊断含 `with a leader line and V arrow to (100 , 220)` 且不含旧 `at (60 , 200); associative`；revision+1；一步 undo 移除全部 5 个对象 |
| `surfacefinish_leader_anchor_is_the_underline_left_end_not_the_text_origin` | target 取文本原点 (60,200) 被接受；leader 起点=(60,198.8) anchor、终点=(60,200)、order 841（证明 anchor 定义） |
| `surfacefinish_leader_refuses_non_finite_or_coincident_targets_without_writing` | NaN/inf/-inf → `drawing.symbol_position` + “finite”；target=anchor (60,198.8)、偏移 5e-10（x 或 y）→ “surface-finish anchor”；revision 不变、band 空 |
| `surfacefinishes_with_and_without_leaders_coexist_without_order_conflicts` | 先无 leader 后有 leader：2+5=7 实体；order 810×4、841×1、842×1、843×1；一次 undo 只移除带 leader 的 surface-finish（剩 2 行 810），再 undo 清空 |

`cad-ui-core` `drawing_symbol_arguments.rs`：扩展 surfacefinish 用例覆盖 §2.1 全部接受/拒绝/回退并断言新文案；
其它符号用例未放宽。既有 `symbols.rs` 仅补 `leader: None`。

前端测试：`drawing-symbols-panel.test.ts` 新增 surfacefinish helper 成功/空/空白/部分/非法/非有限/文本以 LEADER
开头用例，面板源扫描新 state/输入/键/5 参调用，副本键集与精确 `drawing.symbols.*` 键列表补 2 新键，共享语法
补 surfacefinish LEADER 接受与回退；`drawing-domain.test.ts` 语法用例补 LEADER 接受与回退；
`pending-copy.test.ts`、`detail-ellipse-panel.test.ts`、`detail-scale.test.ts` 目录键数同步为 11034。

## 4. 主控验证命令（本 lane 均 NOT RUN）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r195-surfacefinishleader
cargo test -p cad-app --lib surfacefinish
cargo test -p cad-app --lib symbol
cargo test -p cad-ui-core --lib surfacefinish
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

- 本 lane 未跑编译器/测试/clippy；`surfacefinish_leader.rs`、`symbols_argument.rs` 与 `SymbolsPanel.tsx`
  需主控以 `cargo test -p cad-app --lib surfacefinish`、`cargo test -p cad-ui-core --lib surfacefinish`、
  `npm test` 验证（尤其新测试的借用/类型与 TS 语法）。
- 歧义回退规则使 `SURFACEFINISH 10 20 LEADER 80 220`（没有剩余文本）成为旧自由文本而非“缺文本的引线”；
  `SURFACEFINISH 10 20 LEADER NaN 220` 同样成为旧文本（含 NaN 字样）。这是为兼容“文本以 LEADER 开头”
  的旧行为而按任务规则采用的确定性规则，已在 `cad-ui-core` 与前端语法测试中钉住；若产品后续希望
  严格拒绝坏引线，需要引入新错误语义（本轮不做）。
- 引线形式下 `text = tokens[6..].join(" ")` 会归一化文本中的连续空格/换行；无引线旧形式保持原内部空格
  并在宿主拒绝控制字符。前端 `surfaceFinishCommand` 引线输出同样把文本放最后，宿主解析后按 token 重新拼接。
- `SURFACEFINISH` 有 leader 时诊断文案从旧 `at (x , y); associative ...` 改为带 leader 描述；无 leader 时
  文案逐字保持（测试已钉住）。若主控或其它分支有未同步的旧精确断言，需要同步。
- 引线起点定义为 underline tick 左端 `(x, y - 1.2)`（不是文本原点）；target 恰在文本原点仍被接受。
  目标与 anchor 重合/极近（≤1e-9）拒绝；与 underline 另一端点 `(x+8, y-1.2)` 重合不会拒绝（仍画出
  从 anchor 到该点的引线，与 tick 重叠），符合任务仅以 anchor 为防御点的要求。
- 未单独新增 `.ymodel` 保存/重开用例：leader 三行均为普通纸空间 `SemanticGeometry::Line` 行（layer 0）
  且原 text/tick 也未变，走既有通用持久化路径；如需专门覆盖可后续在 `tests/drawing` 的保存/重开夹具中追加。
- 前端两个新输入复用 `drawing.symbols.invalid`（未新增 invalid 键）；`drawing.symbols.hint` 本轮未改
  （避免改动既有精确文案断言）。
