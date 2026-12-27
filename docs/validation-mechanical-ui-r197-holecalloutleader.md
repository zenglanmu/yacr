# 验证记录：机械设计域第 197 轮 — `HOLECALLOUT` 可选 `LEADER`（lane `holecalloutleader`）

分支：`solidworks/r197-holecalloutleader`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r197-holecalloutleader`，基于 main `2ffd29066`，
含第 196 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：只编辑了文件（仅用 `python3 json.load`
确认两个 i18n 文件可解析、各 11036 键），所有验证由主控统一运行。运行事实全部 **NOT VERIFIED**。

无 schema/minor、无新命令 ID、无新诊断码（复用既有 `drawing.holecallout_argument` /
`drawing.symbol_position` / `drawing.holecallout_text` / `drawing.holecallout_created`）、
无插件/依赖。i18n 仅新增前端 2 键（11034 → **11036**）。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-ui-core/src/session/drawing_arguments/symbols_argument.rs`（266 → 279 行） | `holecallout_argument` 接受 `HOLECALLOUT <x> <y> [LEADER <tx> <ty>] <text>`；回退规则同 GEOMTOL/SURFACEFINISH：x/y 后的 body tokens `len >= 4 && tokens[0]` 大小写不敏感 `LEADER` && `tokens[1]`/`tokens[2]` 均为有限 f64 → `leader: Some([tx, ty])`、`text = tokens[3..].join(" ")`；否则整段旧自由文本（保留内部空格）且 `leader: None`；缺 x/y → `drawing.holecallout_argument: HOLECALLOUT takes <x> <y> [LEADER <tx> <ty>] <text>; got {text}`；缺文本 → `drawing.holecallout_text`；x/y 非有限 → `drawing.symbol_position`；模块/方法文档同步 |
| `crates/cad-app/src/command_payload/symbols.rs` | `HoleCalloutInput` 新增 `pub leader: Option<[f64; 2]>` 与文档；`HOLECALLOUT` 有 leader 时从文本原点到目标画 LINE + V 箭头，无 leader 仍是固定短引线；模块文档同步 |
| `crates/cad-app/src/command_payload.rs`（999 行，不变） | `CommandPayload::HoleCallout` 变体文档改为新语法（单行替换） |
| `crates/cad-app/src/command_id/ids.rs`（998 行，不变） | `CommandId::HoleCallout` 注释同步新语法（同行数替换） |
| `crates/cad-app/src/app_drawing_symbols.rs`（997 → **966 行**） | 新增常量 `HOLECALLOUT_LEADER_ORDER = 851`、`HOLECALLOUT_ARROW_ORDER = 852`；抽出共享 leader 常量/`paper_line_at`/`push_leader` 到新模块并导入；`draw_hole_callout` 读 `input.leader`：非有限 → `drawing.symbol_position: HOLECALLOUT leader coordinates must be finite`；target 与文本原点 `(x, y)` 距离 `<= 1e-9` → `...: HOLECALLOUT leader target must differ from the hole-callout text origin`（全部前置、零写入）；有 leader 写 `text_at(x,y,text,3.5)`（810）+ LINE `(x,y)→(tx,ty)`（851）+ 两段 V 箭头（tip=target、±15°、腿长 3.0、852/853）共 4 实体；无 leader 写 text（810）+ 固定 LINE `(x,y)→(x+12,y+8)`（810）共 2 实体（旧行为逐字保持）；同事务/一步 undo；payload 错文案 `HOLECALLOUT takes a HoleCallout { x, y, text, leader } payload`；无 leader 旧诊断逐字保持；有 leader 新诊断 `drawing.holecallout_created` 文案 `HOLECALLOUT: wrote a 3.5 mm hole-callout text and a leader line with V arrow to (tx , ty) at (x , y); associative hole links and symbol-library frames are NOT IMPLEMENTED`；模块/方法文档同步 |
| `crates/cad-app/src/app_drawing_symbols_leader.rs`（新增 97 行） | 共享 `SYMBOL_ARROW_LENGTH = 3.0`、`SYMBOL_ARROW_HALF_ANGLE = PI/12`、`SYMBOL_LEADER_MIN_DISTANCE = 1e-9`、`paper_line_at`（layer 0 / paper / 指定 order）与 `push_leader`（LINE rim→target + 两段 ±15° 腿、order `leader_order`/`arrow_order`+0/+1）；BALLOON/DATUMFEATURE/GEOMTOL/SURFACEFINISH 的实体/order/几何/诊断未改 |
| `crates/cad-app/src/lib.rs` | 注册 `mod app_drawing_symbols_leader;` |
| `crates/cad-app/src/tests/drawing/symbols.rs` | 既有 `hole(x, y, text)` helper 补 `leader: None`（旧断言不放宽） |
| `crates/cad-app/src/tests/drawing/holecallout_leader.rs`（新增 351 行，4 个 `#[test]`） | 见 §3 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 注册 `mod holecallout_leader;` |
| `crates/cad-ui-core/src/session/tests/tests_commands/drawing_symbol_arguments.rs` | holecallout 语法矩阵：旧文本、带 LEADER 数值（大小写/小数/负数）、LEADER 非数字/NaN/缺尾文本按旧文本接受；缺 x/y、缺文本、非有限 x/y 拒绝；断言 `holecallout_argument` 文案含新语法 |
| `apps/desktop-ui/src/domains/drawing/symbols.ts` | `holeCalloutCommand(x, y, text, leaderX = '', leaderY = '')`：两者空/纯空白 → 旧输出 `HOLECALLOUT x y text`；两者都有且有限 → `HOLECALLOUT x y LEADER tx ty text`（文本仍最后）；仅一个/非法/非有限 → `null`；旧三参调用兼容 |
| `apps/desktop-ui/src/domains/drawing/SymbolsPanel.tsx` | 新增 `holeGuideX`/`holeGuideY` state（默认空；命名避开 `mleader` 源扫描）与两个可选 number 输入（键 `drawing.symbols.holecallout_leader_x`/`_y`）；调用 `holeCalloutCommand(x, y, holeText, holeGuideX, holeGuideY)`；本地非法复用 `drawing.symbols.invalid`；单 `invoke`/role=alert 保持；模块注释同步 |
| `apps/desktop-ui/src/commands/argument-extras-grammar.ts` | `isHoleCalloutArgument` 接受可选 `LEADER <tx> <ty>` 前缀文本；规则同宿主：`LEADER` + 两个有限十进制 + 仍有文本 → 引线；否则整段旧文本（含 `LEADER foo`、`LEADER 80 220`）；拒绝 x/y 非有限、缺 y、空文本 |
| `apps/desktop-ui/src/commands/argument-commands.ts`（注释） | `HOLECALLOUT` 注释补 `[LEADER <tx> <ty>]` |
| `apps/desktop-ui/src/commands/catalog-draw-annotate.ts`（注释） | HOLECALLOUT 行注释同步“短引线或显式引线目标” |
| `crates/cad-ui-core/i18n/{zh-CN,en}.json` | 新增 2 键：`drawing.symbols.holecallout_leader_x`（“孔标注引线目标 X（可选）” / “Hole callout leader target X (optional)”）、`drawing.symbols.holecallout_leader_y`（“孔标注引线目标 Y（可选）” / “Hole callout leader target Y (optional)”）；`drawing.symbols.hint` 补“五个符号均可选填引线目标 X/Y”（保留既有断言子串）；总数 11034 → **11036** |
| `apps/desktop-ui/test/pending-copy.test.ts` | `TOTAL_KEYS` 11034 → **11036**，测试名同步 |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts` | 全目录键数断言 11034 → **11036** |
| `apps/desktop-ui/test/detail-scale.test.ts` | 全目录键数断言 11034 → **11036** |
| `apps/desktop-ui/test/drawing-symbols-panel.test.ts` | 新增 holecallout + leader helper 成功/空/空白/部分/非法/非有限/文本以 LEADER 开头用例；面板源扫描新 state/输入/键/5 参调用；副本键列表与精确 `drawing.symbols.*` 键集补 2 新键；共享语法补 HOLECALLOUT LEADER 接受与回退 |
| `apps/desktop-ui/test/drawing-domain.test.ts` | `HOLECALLOUT` 语法补可选 LEADER 接受/大小写/小数负数与 LEADER 前缀旧文本 |
| `AGENTS.md` | 未改：`grep -n HOLECALLOUT AGENTS.md` 无匹配（无孔标注句；DRAWNOTE 句已覆盖引线语义） |
| `docs/validation-mechanical-ui-r197-holecalloutleader.md`（新增） | 本记录 |

所有改动文件均 ≤1000 行（`app_drawing_symbols.rs` 966、`ids.rs` 998、`command_payload.rs` 999）。
新增 TS/TSX 无硬编码中文、只用可剥离语法；无 `enum`/`namespace`/参数属性；无 `part<数字>` 命名。

## 2. 语法 / 解析歧义 / payload / 宿主几何 / 错误码

### 2.1 语法（`cad-ui-core`）与歧义规则

- 旧形式：`10 20 2X 10 THRU`、`10 20 TWO  SPACES`、`0 0 M8x1.25` → 与旧行为相同，
  `leader: None`，文本保留原内部分隔。
- 新引线形式（必须同时满足）：`tokens[3]` 大小写不敏感等于 `LEADER`；`tokens[4]`、`tokens[5]`
  都能解析为有限 f64；`tokens[6..]` 至少一个 token → `leader: Some([tx, ty])`，
  `text = tokens[6..].join(" ")`。例：`10 20 LEADER 80 220 2X 10 THRU`、
  `10 20 leader 80 220 M6`、`10 20 Leader 80.5 -220 4x Ø8`。
- **歧义回退**：任一条件不满足都走旧规则，x/y 后全部内容为自由文本、`leader: None`。因此
  `10 20 LEADER foo`、`10 20 LEADER NaN 220`、`10 20 LEADER 80 220`（仅 3 个文本 token，
  无剩余文本）都被接受为旧文本；与旧版“文本可任意内容”保持兼容。引线形式下文本由
  `join(" ")` 归一化空白；旧形式下保持原内部空格。
- 拒绝：缺 x 或 y → `drawing.holecallout_argument: HOLECALLOUT takes <x> <y> [LEADER <tx> <ty>] <text>; got {text}`；
  x/y 非有限 → `drawing.symbol_position: HOLECALLOUT needs two finite paper coordinates`；
  缺文本/空白文本 → `drawing.holecallout_text: HOLECALLOUT needs non-empty hole-callout text`。
  文本上界 128 字节与控制字符由宿主校验（沿用 `drawing.holecallout_text`）。

### 2.2 Host（`app_drawing_symbols.rs` + 共享 leader 模块）

- 新增常量：`HOLECALLOUT_LEADER_ORDER = 851`、`HOLECALLOUT_ARROW_ORDER = 852`（两段 V 箭头 852/853）。
  既有 order 占用：`790..=792` DRAWNOTE leader、`800` notes、`810` 符号、`811..=813` BALLOON、
  `821..=823` DATUMFEATURE、`831..=833` GEOMTOL、`841..=843` SURFACEFINISH、`890..=892` WELD leader、
  `900/910/920/930/940` 纸张表格、`>= 1000` BOM；851..=853 未占用。
- 共享抽取：`SYMBOL_ARROW_LENGTH`、`SYMBOL_ARROW_HALF_ANGLE`、`SYMBOL_LEADER_MIN_DISTANCE`、
  `paper_line_at`、`push_leader` 移入 `app_drawing_symbols_leader.rs`；BALLOON/DATUMFEATURE/
  GEOMTOL/SURFACEFINISH 的调用、rim/anchor 计算、order、实体顺序、诊断文案均逐字未变。
- 无 leader 旧行为：2 实体（text 810 + 固定 LINE `(x,y)→(x+12,y+8)` 810）、layer 0 / paper、
  revision+1、一步 undo、旧诊断
  `HOLECALLOUT: wrote a 3.5 mm hole-callout text and a 12 x 8 mm leader at (x , y); arrowheads, associative hole links and symbol-library frames are NOT IMPLEMENTED`
  逐字保持。
- 有 leader：先 `annotation_text`（同一 128 字节/控制字符校验）→ `paper_symbol_target`
  （active paper / x,y 有限 / layout / layer 0）→ leader 校验；任何拒绝发生在实体分配/提交之前（零写入）：
  - tx/ty 非有限（NaN/±inf）→ `drawing.symbol_position: HOLECALLOUT leader coordinates must be finite`；
  - `hypot(target−(x,y)) <= 1e-9` → `drawing.symbol_position: HOLECALLOUT leader target must differ from the hole-callout text origin`。
- 实体顺序：text(810)、leader LINE `(x,y)→(tx,ty)`(851)、arrow leg(852)、arrow leg(853)；
  共 4 实体，同事务/一步 undo；引线起点 = 文本原点 `(x,y)`（与 DRAWNOTE 相同规则）；目标在文本原点
  重合/≤1e-9 拒绝。
- 有 leader 诊断：`drawing.holecallout_created`，
  文案 `HOLECALLOUT: wrote a 3.5 mm hole-callout text and a leader line with V arrow to (tx , ty) at (x , y); associative hole links and symbol-library frames are NOT IMPLEMENTED`。
- payload 错文案：`HOLECALLOUT takes a HoleCallout { x, y, text, leader } payload`。

### 2.3 前端

- `symbols.ts`：`holeCalloutCommand` 3/4/5 参可选，行为见 §1；无引线输出与旧 3 token 形式逐字兼容；
  引线输出在 `<x> <y>` 与 `<text>` 之间插入 ` LEADER <tx> <ty>`（文本始终最后）。
- `argument-extras-grammar.ts`：与 Rust 同规则回退；不新增诊断码/错误类型。
- `SymbolsPanel.tsx`：两个可选输入留空 = 无引线；只填一个或任一非法（含非有限）→ 本地
  `drawing.symbols.invalid`，不发起 IPC；合法则单次 `cad_command`。沿用既有 `role=alert` 与单 `invoke`。
  变量命名 `holeGuideX/Y` 不含连续 `mleader` 子串，避免 `mleader-tool.test.ts` 源扫描误撞。
- i18n 两目录成对新增 2 键，总数 11036；`pending-copy.test.ts` 与两处既有全目录键数断言同步。

## 3. 新测试（`holecallout_leader.rs`，4 项）与语法测试

| 测试 | 断言 |
|---|---|
| `holecallout_without_leader_keeps_the_old_text_leader_and_diagnostic` | 2 实体（AcDbText + AcDbLine），均 layer 0 / paper LayoutId(1) / order 810；text “2X 10 THRU” 位置 (40,200)、高 3.5；line `(40,200)→(52,208)`；诊断 code 与完整旧文案逐字相等；revision+1；undo 后 2 实体均消失、810–853 band 空 |
| `holecallout_leader_adds_an_explicit_line_and_v_arrowhead_in_one_undo_step` | 4 实体；type Text/Line×3；order 810、851、852、853；leader 起点=(40,200) 文本原点、终点=(100,220)；两箭头腿起于 target、终点为 target+3·(±15° 旋转 `(origin−target)` 方向)；诊断完整新文案逐字相等；revision+1；一步 undo 移除全部 4 个对象 |
| `holecallout_leader_refuses_non_finite_or_coincident_targets_without_writing` | NaN/inf/-inf → `drawing.symbol_position` + `HOLECALLOUT leader coordinates must be finite`；target=(40,200) 及偏移 5e-10（x 或 y）→ `HOLECALLOUT leader target must differ from the hole-callout text origin`；revision 不变、实体总数不变、band 空 |
| `holecallouts_with_and_without_leaders_coexist_without_order_conflicts` | 先无 leader 后有 leader：2+4=6 实体；order 810×3、851×1、852×1、853×1；一次 undo 只移除带 leader 的 hole callout（剩 2 行 810），再 undo 清空 |

`cad-ui-core` `drawing_symbol_arguments.rs`：扩展 holecallout 用例覆盖 §2.1 全部接受/拒绝/回退并断言新文案；
其它符号用例未放宽。既有 `symbols.rs` 仅补 `leader: None`。

前端测试：`drawing-symbols-panel.test.ts` 新增 holecallout helper 成功/空/空白/部分/非法/非有限/文本以 LEADER
开头用例，面板源扫描新 state/输入/键/5 参调用，副本键集与精确 `drawing.symbols.*` 键列表补 2 新键，共享语法
补 HOLECALLOUT LEADER 接受与回退；`drawing-domain.test.ts` 语法用例补 LEADER 接受与回退；
`pending-copy.test.ts`、`detail-ellipse-panel.test.ts`、`detail-scale.test.ts` 目录键数同步为 11036。

## 4. 主控验证命令（本 lane 均 NOT RUN）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r197-holecalloutleader
cargo test -p cad-app --lib holecallout
cargo test -p cad-app --lib symbol
cargo test -p cad-ui-core --lib holecallout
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

- 本 lane 未跑编译器/测试/clippy；`holecallout_leader.rs`、`app_drawing_symbols_leader.rs`、
  `symbols_argument.rs` 与 `SymbolsPanel.tsx` 需主控以 `cargo test -p cad-app --lib holecallout`、
  `cargo test -p cad-ui-core --lib holecallout`、`npm test` 验证（尤其新测试的借用/类型与 TS 语法）。
- 共享 `push_leader`/`paper_line_at`/常量从 `app_drawing_symbols.rs` 抽到新模块 `app_drawing_symbols_leader.rs`，
  原四个符号调用点仅改导入路径与可见性，未改任何几何/order/文案；但抽取是跨模块改动，主控的
  `cargo test -p cad-app --lib symbol` 必须确认 BALLOON/DATUMFEATURE/GEOMTOL/SURFACEFINISH 回归全绿。
- 歧义回退规则使 `HOLECALLOUT 10 20 LEADER 80 220`（没有剩余文本）成为旧自由文本而非“缺文本的引线”；
  `HOLECALLOUT 10 20 LEADER NaN 220` 同样成为旧文本（含 NaN 字样）。这是按任务规则采用的确定性规则，
  已在 `cad-ui-core` 与前端语法测试中钉住；若产品后续希望严格拒绝坏引线，需要引入新错误语义（本轮不做）。
- 引线形式下 `text = tokens[3..].join(" ")` 归一化文本连续空格/换行；无引线旧形式保持原内部空格
  并在宿主拒绝控制字符。
- 有 leader 时诊断文案从旧 `at (x , y); arrowheads ...` 改为带 leader 描述；无 leader 时文案逐字保持
  （测试已钉住）。若其它分支有未同步的旧精确断言，需要同步。
- 未单独新增 `.ymodel` 保存/重开用例（任务标为可选）：leader 三行均为普通纸空间 `SemanticGeometry::Line`
  行（layer 0），走既有通用持久化路径。
- 前端两个新输入复用 `drawing.symbols.invalid`（未新增 invalid 键）；`drawing.symbols.hint` 已补
  “五个符号均可选填引线目标 X/Y”并保留既有精确断言子串（`HOLECALLOUT adds one short 12 x 8 mm leader` /
  `HOLECALLOUT 带一条 12 x 8 mm 短引线`）。
- `apps/desktop-ui/test/drawing-symbols-panel.test.ts` 的精确 `drawing.symbols.*` 排序键集已加
  `holecallout_leader_x/y`（位于 `hole_text` 之后、`invalid` 之前，遵循 ASCII 排序）。
