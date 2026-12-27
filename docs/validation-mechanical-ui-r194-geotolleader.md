# 验证记录：机械设计域第 194 轮 — `GEOMTOL` 可选 `LEADER`（lane `geotolleader`）

分支：`solidworks/r194-geotolleader`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r194-geotolleader`，基于 main `6bf8480af`，
含第 193 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：只编辑了文件（仅用同版 `rustfmt`
对改动 Rust 文件做了格式化，并用 `python3 json.load` 确认两个 i18n 文件可解析、各 11032 键），
所有验证由主控统一运行。运行事实全部 **NOT VERIFIED**。

无 schema/minor、无新命令 ID、无新诊断码（复用既有 `drawing.geomtol_argument` /
`drawing.symbol_position` / `drawing.geomtol_text` / `drawing.geomtol_created`）、
无插件/依赖。i18n 仅新增前端 2 键（11030 → **11032**）。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-ui-core/src/session/drawing_arguments/symbols_argument.rs` | `geomtol_argument` 接受 `GEOMTOL <x> <y> [LEADER <tx> <ty>] <text>`；3+ token 旧形式逐字保持；新引线形式判定：文本首 token（即 `tokens[3]`）大小写不敏感等于 `LEADER`、随后 `tokens[4]`/`tokens[5]` 均为有限 f64、且 `tokens[6..]` 非空 → `leader: Some([tx, ty])`、`text = tokens[6..].join(" ")`；否则整段回退旧规则（x/y 后全部内容为 text、`leader: None`、保留原内部空格）；缺 x/y → `drawing.geomtol_argument: GEOMTOL takes <x> <y> [LEADER <tx> <ty>] <text>; got {text}`；缺文本 → `drawing.geomtol_text`；x/y 非有限 → `drawing.symbol_position`；模块/方法文档同步 |
| `crates/cad-app/src/command_payload/symbols.rs` | `GeomTolInput` 新增 `pub leader: Option<[f64; 2]>` 与文档；模块文档同步 |
| `crates/cad-app/src/command_payload.rs`（999 行，不变） | `CommandPayload::GeomTol` 变体文档改为新语法（单行替换） |
| `crates/cad-app/src/command_id/ids.rs`（1000 → 999 行） | `CommandId::GeomTol` 注释同行压缩为新语法注释（不增行） |
| `crates/cad-app/src/app_drawing_symbols.rs`（891 → 968 行） | 新增常量 `GEOMTOL_LEADER_ORDER = 831`、`GEOMTOL_ARROW_ORDER = 832`；读并校验 `input.leader`；轴对齐框边求交点；复用共享 `push_leader`；诊断分支（无 leader 旧文案逐字保持）；模块/方法文档同步 |
| `crates/cad-app/src/tests/drawing/symbols.rs` | 既有 `geomtol(x, y, text)` helper 补 `leader: None`（旧断言不放宽） |
| `crates/cad-app/src/tests/drawing/geomtol_leader.rs`（新增 391 行，5 个 `#[test]`） | 见 §3 |
| `crates/cad-app/src/tests/drawing/mod.rs`（+1 行） | 注册 `mod geomtol_leader;` |
| `crates/cad-ui-core/src/session/tests/tests_commands/drawing_symbol_arguments.rs` | geomtol 语法矩阵：旧文本、带 LEADER 数值（大小写/小数/负数）、LEADER 开头非数字/NaN/缺尾文本按旧文本接受；缺 x/y、缺文本、非有限 x/y 拒绝；断言 `geomtol_argument` 文案含新语法 |
| `apps/desktop-ui/src/domains/drawing/symbols.ts` | `geomTolCommand(x, y, text, leaderX = '', leaderY = '')`：两者空/纯空白 → 旧输出 `GEOMTOL x y text`；两者都有且有限 → `GEOMTOL x y LEADER tx ty text`（LEADER 在坐标与文本之间，文本仍最后）；仅一个/非法/非有限 → `null`；旧三参调用兼容 |
| `apps/desktop-ui/src/domains/drawing/SymbolsPanel.tsx` | 新增 `geoTolGuideX`/`geoTolGuideY` state（默认空；命名避免 `mleader` 源扫描）与两个可选 number 输入（键 `drawing.symbols.geomtol_leader_x`/`_y`）；调用 `geomTolCommand(x, y, text, geoTolGuideX, geoTolGuideY)`；本地非法复用 `drawing.symbols.invalid`；单 `invoke`/role=alert 保持 |
| `apps/desktop-ui/src/commands/argument-extras-grammar.ts` | `isGeomTolArgument` 接受可选 `LEADER <tx> <ty>` 前缀文本；规则同宿主：`LEADER` + 两个有限十进制 + 仍有文本 → 引线；否则整段旧文本（含 `LEADER foo`、`LEADER 80 220`）；拒绝 x/y 非有限、缺 y、空文本 |
| `apps/desktop-ui/src/commands/argument-commands.ts`（注释） | `GEOMTOL` 注释补 `[LEADER <tx> <ty>]` |
| `crates/cad-ui-core/i18n/{zh-CN,en}.json` | 新增 2 键：`drawing.symbols.geomtol_leader_x`（“公差框引线目标 X（可选）” / “Tolerance frame leader target X (optional)”）、`drawing.symbols.geomtol_leader_y`（“公差框引线目标 Y（可选）” / “Tolerance frame leader target Y (optional)”）；总数 11030 → **11032** |
| `apps/desktop-ui/test/pending-copy.test.ts` | `TOTAL_KEYS` 11030 → **11032**，测试名同步 |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts` | 全目录键数断言 11030 → **11032** |
| `apps/desktop-ui/test/detail-scale.test.ts` | 全目录键数断言 11030 → **11032** |
| `apps/desktop-ui/test/drawing-symbols-panel.test.ts` | 新增 geomtol + leader helper 成功/空/空白/部分/非法/非有限/文本以 LEADER 开头用例；面板源扫描新 state/输入/键/5 参调用；副本键列表与精确 `drawing.symbols.*` 键集补 2 新键 |
| `apps/desktop-ui/test/drawing-domain.test.ts` | `GEOMTOL` 语法补可选 LEADER 接受/大小写/小数负数与 LEADER 前缀旧文本/非有限拒绝 |
| `AGENTS.md` | 未改：`grep -n GEOMTOL AGENTS.md` 无匹配 |
| `docs/validation-mechanical-ui-r194-geotolleader.md`（新增） | 本记录 |

所有改动文件均 ≤1000 行。新增 TS/TSX 无硬编码中文、只用可剥离语法；无 `enum`/`namespace`/参数属性；
无 `part<数字>` 命名。

## 2. 语法 / 解析歧义 / payload / 宿主几何 / 错误码

### 2.1 语法（`cad-ui-core`）与歧义规则

- 旧形式：`10 20 0.05`、`10 20 flatness 0.05`、`0 0 TWO  SPACES` → 与旧行为相同，
  `leader: None`，文本仍保留原内部分隔（`TWO  SPACES`）。
- 新引线形式（必须同时满足）：`tokens[3]` 大小写不敏感等于 `LEADER`；`tokens[4]`、`tokens[5]`
  都能解析为有限 f64（`NaN`/`inf` 不算）；`tokens[6..]` 至少一个 token → `leader: Some([tx, ty])`，
  `text = tokens[6..].join(" ")`。例：`10 20 LEADER 80 220 flatness 0.05`、
  `10 20 leader 80 220 Flatness`、`10 20 Leader 80.5 -220 profile 0.1`。
- **歧义回退**：任一条件不满足都走旧规则，x/y 后全部内容为自由文本、`leader: None`。因此
  `10 20 LEADER foo`（`LEADER foo` 文本）、`10 20 LEADER NaN 220`、`10 20 LEADER 80 220`
  （仅 3 个文本 token，没有剩余文本 → 整段是旧文本 `LEADER 80 220`，不产生引线）、
  `10 20 TRAILER 80 220` 都被接受为旧文本；这与旧版“文本可任意内容”保持兼容。
  引线形式下文本由 `join(" ")` 归一化空白；旧形式下保持原内部空格。
- 拒绝：缺 x 或 y → `drawing.geomtol_argument: GEOMTOL takes <x> <y> [LEADER <tx> <ty>] <text>; got {text}`；
  x/y 非有限 → `drawing.symbol_position: GEOMTOL needs two finite paper coordinates`；
  缺文本/空白文本 → `drawing.geomtol_text: GEOMTOL needs non-empty feature-control text`。
  文本上界 128 字节与控制字符由宿主校验（沿用 `drawing.geomtol_text`）。

### 2.2 Host（`app_drawing_symbols.rs`）

- 新增常量：`GEOMTOL_LEADER_ORDER = 831`、`GEOMTOL_ARROW_ORDER = 832`（两段 V 箭头 832/833）。
  既有 order 占用：`790..=792` DRAWNOTE leader、`800` notes、`810` 符号、`811..=813` BALLOON leader、
  `821..=823` DATUMFEATURE leader、`890..=892` WELD 符号 leader、`900/910/920/930/940` 纸张表格、
  `>= 1000` BOM；831..=833 未占用。
- 帧几何沿用旧实现：`width = max(字符数 × 2.4, 4.0)`，`half_w = width / 2`，
  `half_h = GEOMTOL_HEIGHT / 2 = 2.5`；框为轴对齐矩形（旧行为无变化）。
- 共享 `push_leader(candidate, layout, entities, rim, target, leader_order, arrow_order)`：
  写 leader LINE（`rim → target`）与两段 V 箭头（起于 target、方向 `anchor=(rim−target)/|rim−target|`
  绕 ±15°、腿长 3.0、order `arrow_order`/`arrow_order+1`）。BALLOON/DATUMFEATURE 调用未改。
- leader 前置校验（在实体分配/`commit_symbol_entities` 之前，失败零写入）：
  - tx/ty 非有限（NaN/±inf）→ `drawing.symbol_position: GEOMTOL leader coordinates must be finite`；
  - `hypot(target−center) <= 1e-9` → `drawing.symbol_position: GEOMTOL leader target must differ from the geom-tol frame centre`；
  - 目标恰落在矩形框边上（`hypot(rim−target) <= 1e-9`，零长度引线）→
    `drawing.symbol_position: GEOMTOL leader target must differ from the geom-tol frame edge`。
- 框边起点：方向 `unit = (target−center)/distance`；
  `reach_x = if ux == 0 { ∞ } else { half_w/|ux| }`、`reach_y = if uy == 0 { ∞ } else { half_h/|uy| }`；
  `reach = min(reach_x, reach_y)`，`rim = center + reach·unit`（各有分量退化时取另一轴的精确边交点）。
  例：中心 `(60, 200)`、文本 `0.1 A`（宽 12、半宽 6、半高 2.5）、target `(100, 220)` →
  `rim = (65, 202.5)`（上边）。
- 目标在框内（非中心、非边）时仍接受：起点为沿目标方向的**远侧**框边，引线跨过框内到 target
  （例：center `(60,200)`、target `(62,201)`、文本 `0.1 A` → `rim = (65, 202.5)`），
  与 BALLOON/DATUMFEATURE 对内部目标的既有行为一致；文档与测试写明。
- 实体顺序：4 条框线(810)、text(810)、leader LINE(831)、arrow leg(832)、arrow leg(833)；
  有 leader 共 8 实体，一步事务/一步 undo；无 leader 仍 5 实体。
- 无 leader 回归：实体顺序/几何（宽高由文本决定）/order 810/诊断文案
  （`GEOMTOL: wrote a {width} x 5 mm feature-control frame at (x , y); datum references, compound frames and a symbol library are NOT IMPLEMENTED`）
  与旧代码逐字一致；测试断言完整旧文案、revision+1、undo 清空。
- 有 leader 诊断：`drawing.geomtol_created`，文案
  `GEOMTOL: wrote a {width} x 5 mm feature-control frame at (x , y) with a leader line and V arrow to (tx , ty); datum references, compound frames and a symbol library are NOT IMPLEMENTED`
  （测试断言含 `with a leader line and V arrow to (tx , ty)` 且不含旧 `at (x , y); datum`）。
- payload 错文案：`GEOMTOL takes a GeomTol { x, y, text, leader } payload`。

### 2.3 前端

- `symbols.ts`：`geomTolCommand` 4/5 参可选，行为见 §1；无引线输出与旧 3 token 形式逐字兼容；
  引线输出在 `<x> <y>` 与 `<text>` 之间插入 ` LEADER <tx> <ty>`（文本始终最后）。
- `argument-extras-grammar.ts`：与 Rust 同规则回退；不新增诊断码/错误类型。
- `SymbolsPanel.tsx`：两个可选输入留空 = 无引线；只填一个或任一非法（含非有限）→ 本地
  `drawing.symbols.invalid`，不发起 IPC；合法则单次 `cad_command`。沿用既有 `role=alert` 与单 `invoke`。
  变量命名 `geoTolGuideX/Y` 不含连续 `mleader` 子串，避免 `mleader-tool.test.ts` 源扫描误撞。
- i18n 两目录成对新增 2 键，总数 11032；`pending-copy.test.ts` 与两处既有全目录键数断言同步。

## 3. 新测试（`geomtol_leader.rs`，5 项）与语法测试

| 测试 | 断言 |
|---|---|
| `geomtol_without_leader_keeps_the_old_frame_text_and_diagnostic` | 5 实体（4 AcDbLine + AcDbText），均 layer 0 / paper LayoutId(1) / order 810；框范围 x∈[54,66]、y∈[197.5,202.5]；text “0.1 A” 位置 (60,200)、高 3.0；诊断 code 与完整旧文案逐字相等；revision+1；undo 后 5 实体均消失、810–833 band 空 |
| `geomtol_leader_adds_frame_edge_line_and_v_arrowhead_in_one_undo_step` | 8 实体；type 顺序 Line×4/Text/Line×3；order 810×5、831/832/833；leader 起点=(65,202.5)（上边交点）、终点=(100,220)；两箭头腿起于 target、终点为 target+3·(±15° 旋转 anchor)；诊断含 `with a leader line and V arrow to (100 , 220)` 且不含旧 `at (60 , 200); datum`；revision+1；一步 undo 移除全部 8 个对象 |
| `geomtol_leader_accepts_an_interior_target_and_starts_from_the_far_edge` | center (60,200)、文本 `0.1 A`、target (62,201)：8 实体；leader 起点为远侧框边 (65,202.5)、终点在框内 (62,201)、order 831 |
| `geomtol_leader_refuses_non_finite_coincident_or_frame_edge_targets_without_writing` | NaN/inf/-inf → `drawing.symbol_position` + “finite”；target=center 与 5e-10 偏离 → “centre”；target 在右边中点 (66,200)、上边中点 (60,202.5)、角点 (66,202.5) → “edge”；revision 不变、band 空 |
| `geomtols_with_and_without_leaders_coexist_without_order_conflicts` | 先无 leader 后有 leader：5+8=13 实体；order 810×10、831×1、832×1、833×1；一次 undo 只移除带 leader 的 geomtol（剩 5 行 810），再 undo 清空 |

`cad-ui-core` `drawing_symbol_arguments.rs`：扩展 geomtol 用例覆盖 §2.1 全部接受/拒绝/回退并断言新文案；
其它符号用例未放宽。既有 `symbols.rs` 仅补 `leader: None`。

前端测试：`drawing-symbols-panel.test.ts` 新增 geomtol helper 成功/空/空白/部分/非法/非有限/文本以 LEADER
开头用例，面板源扫描新 state/输入/键/5 参调用，副本键集与精确 `drawing.symbols.*` 键列表补 2 新键；
`drawing-domain.test.ts` 语法用例补 LEADER 接受与回退；`pending-copy.test.ts`、
`detail-ellipse-panel.test.ts`、`detail-scale.test.ts` 目录键数同步为 11032。

## 4. 主控验证命令（本 lane 均 NOT RUN）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r194-geotolleader
cargo test -p cad-app --lib geomtol
cargo test -p cad-app --lib symbol
cargo test -p cad-ui-core --lib geomtol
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

- 本 lane 未跑编译器/测试/clippy；`geomtol_leader.rs`、`symbols_argument.rs` 与 `SymbolsPanel.tsx`
  需主控以 `cargo test -p cad-app --lib geomtol`、`cargo test -p cad-ui-core --lib geomtol`、
  `npm test` 验证（尤其新测试的借用/类型与 TS 语法）。
- 歧义回退规则使 `GEOMTOL 10 20 LEADER 80 220`（没有剩余文本）成为旧自由文本而非“缺文本的引线”；
  `GEOMTOL 10 20 LEADER NaN 220` 同样成为旧文本（含 NaN 字样）。这是为兼容“文本以 LEADER 开头”
  的旧行为而按任务建议采用的确定性规则，已在 `cad-ui-core` 与前端语法测试中钉住；若产品后续希望
  严格拒绝坏引线，需要引入新错误语义（本轮不做）。
- 引线形式下 `text = tokens[6..].join(" ")` 会归一化文本中的连续空格/换行；无引线旧形式保持原内部空格
  并在宿主拒绝控制字符。前端 `geomTolCommand` 引线输出同样把文本放最后，宿主解析后按 token 重新拼接。
- `GEOMTOL` 有 leader 时诊断文案从旧 `at (x , y); datum ...` 改为带 leader 描述；无 leader 时
  文案逐字保持（测试已钉住）。若主控或其它分支有未同步的旧精确断言，需要同步。
- 目标在框内（非中心、非边）被接受并从远侧框边画引线穿过框内；这是沿用 BALLOON/DATUMFEATURE
  既有处理，不是新增拒绝规则。
- 未单独新增 `.ymodel` 保存/重开用例：leader 三行均为普通纸空间 `SemanticGeometry::Line` 行（layer 0），
  走既有通用持久化路径；如需专门覆盖可后续在 `tests/drawing` 的保存/重开夹具中追加。
- 前端两个新输入复用 `drawing.symbols.invalid`（未新增 invalid 键）；提示文案不区分
  balloon/datum/geomtol；`drawing.symbols.hint` 本轮未改（避免改动既有精确文案断言）。
