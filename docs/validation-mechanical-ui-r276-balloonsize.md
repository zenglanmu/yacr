# 机械设计域能力复刻第 276 轮 lane 记录（`balloonsize`，2026-12-29）

分支 `solidworks/r276-balloonsize`（基于 main `ae6f14c7a`）。
本文件是子智能体 lane 记录；**本轮 lane 未运行任何 cargo test / cargo build / cargo check /
clippy / cargo fmt / npm test / npm run build / tsc / 截图 / 门禁命令，所有验证均为 NOT RUN**，
由主控在工作树运行后回填结果。

## 1. 目标与实现

`BALLOON` 新增可选 `SIZE TIGHT|<mm>` 尺寸尾：
`BALLOON <item> <x> <y> [LEADER <tx> <ty>] [SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON|DIAMOND|FLAG|PENTAGON|FLAG_TRIANGLE|CIRCULAR_SPLIT_LINE|BOX|SQUARE_SPLIT_LINE|NONE|UNDERLINE|SQUARE_CIRCLE_INSPECTION] [SIZE TIGHT|<mm>]`。
缺省仍为 5 mm 半径；不写 `SIZE` 的旧几何、对象顺序、诊断与错误文案逐字不变。
无新命令 ID / schema / `.ymodel` minor / 插件 / 依赖；i18n 11122 → **11123**。
`docs/compatibility.md` 与 `docs/mechanical-command-target.md` 由主控写。

### 1.1 语法与解析（`symbols_argument.rs`）

- `SIZE` 关键字大小写不敏感，与 `LEADER`/`SHAPE` 任意顺序、各至多一次。
- 值为大小写不敏感的 `TIGHT`，或有限数 `0 < size <= 1000`（单位 mm = 气泡外形直径）；
  `NaN`/`inf`/非数/`<=0`/`>1000` 按新稳定错误
  `drawing.balloon_size: BALLOON SIZE must be TIGHT or a finite number greater than 0 and at most 1000; got <token>`
  拒绝（解析失败零写入）。
- `SIZE` 缺值（`... SIZE`）、`SIZE SIZE`、重复 `SIZE`（`SIZE TIGHT SIZE TIGHT`、`SIZE 10 SIZE 20`）
  仍按旧 `drawing.balloon_argument` 拒绝；未知/多余 token 仍按旧错误。
- **旧 `drawing.balloon_argument` 错误文案逐字保留**（语法提示仍为
  `BALLOON takes <item> <x> <y> [LEADER <tx> <ty>] [SHAPE CIRCLE|...|SQUARE_CIRCLE_INSPECTION]`，
  不含 `[SIZE ...]`）；新 `drawing.balloon_size` 文案单独说明 SIZE 规则。
  `SIZE` 后的值若为 `SIZE` 关键字（如 `SIZE SIZE`）按缺值/重复归入旧 `drawing.balloon_argument`；
  其它非数 token（含 `SHAPE`/`LEADER` 被当作值）按 `drawing.balloon_size` 拒绝。
- `BalloonInput` 新增 `size: Option<BalloonSize>`；`BalloonSize`（`Tight` | `Fixed(f64)`）定义于
  `crates/cad-app/src/command_payload/symbols.rs`，由 `cad-app` 的 `command_payload`/`lib.rs` 根导出。

### 1.2 Host 几何与诊断（`app_drawing_symbols.rs` / `app_drawing_symbols_balloon.rs`）

- `balloon_radius(size, item)`：`None` → 5.0；`Fixed(mm)` → `mm / 2.0`；
  `Tight` → `max(2.5, digits × 3.0 × 0.7 / 2 + 1.0)`（`digits = item` 十进制位数，text height 3.0）：
  1 位 = 2.5、2 位 = 3.1、3 位 = 4.15、4 位 = 5.2 mm。
- 所有轮廓形状共用同一 `R`：圆半径 R、方形顶点在半径 R 圆上（半边长 R/√2）、
  三角形/六边形/菱形/旗形/五边形/三角旗形/Box（半宽 R、半高 R/2）按既有顶点公式仅替换 `R`；
  Circular Split Line 圆半径 R + 直径 `(x−R,y)→(x+R,y)`；
  Square Split Line 半边长 R/√2 + 分割线 `(x−R/√2,y)→(x+R/√2,y)`；
  Square Circle Inspection 方形半边长 R/√2 + 内切圆半径 R/√2。
  顶点顺序、对象顺序、layer 0 / Paper / draw_order 810 不变。
- leader rim 使用同一 `R`（圆/分线取 R、Inspection 取 R/√2、多边形按既有公式、Box/旗形/文本外接框逐边求交）。
- `NONE`/`UNDERLINE` 接受并校验 `SIZE`，但几何无效果：仍用既有文本外接框
  `half_w = max(1.0, digits×3.0×0.7/2 + 1.0)`、`half_h = 3.0/2 + 1.0` 与下划线公式，
  文本高度/居中不变。
- 诊断 `drawing.balloon_created`：无 `SIZE`（及 `SIZE 10`）文案逐字不变；有 `SIZE` 时圆形/轮廓文案
  的半径写实际 `R`（如 `6.25 mm paper circle`；显示按 1e-9 取整去掉二进制浮点噪声，
  `TIGHT` 2 位显示 `3.1`），`NONE`/`UNDERLINE` 文案仍只写文本高度 3 mm。
- Host 对直接构造的无效 `Fixed(mm)`（非有限、`<=0`、`>1000`）同样按 `drawing.balloon_size`
  在写入前拒绝；`payload` 说明更新为 `Balloon { item, x, y, leader, shape, size }`。

### 1.3 前端（`apps/desktop-ui`）

- `symbols.ts`：`balloonCommand` 新增第 7 可选参数 `size = ''`。空/空白/`undefined` 不输出 `SIZE`，
  旧输出逐字不变；`TIGHT`（大小写不敏感）→ 在 `LEADER`/`SHAPE` 之后输出 canonical `SIZE TIGHT`；
  有限数（number 或符合十进制/科学计数法语法的字符串，`0 < size <= 1000`）→ `SIZE <Number 规范化值>`；
  其余（非有限、`<=0`、`>1000`、非数、hex）返回 `null`（不派发）。
- `SymbolsPanel.tsx`：新增 `balloonSize` state（默认 `''`）与“气泡大小（TIGHT 或 mm，可选）”文本输入；
  调用 `balloonCommand(item, x, y, balloonLeaderX, balloonLeaderY, balloonShape, balloonSize)`；
  非法沿用 `drawing.symbols.invalid` 本地提示且不派发。
- `argument-extras-grammar.ts`：`isBalloonArgument` 新增 `SIZE` 分支（`TIGHT` 或
  `isFiniteDecimal` 且 `0 < n <= 1000`，与 `LEADER`/`SHAPE` 任意顺序、各至多一次），
  语法文档同步。
- i18n：仅新增 1 键 `drawing.symbols.balloon_size`
  （zh `气泡大小（TIGHT 或 mm，可选）` / en `Balloon size (TIGHT or mm, optional)`），
  总数 11122 → **11123**。

### 1.4 文件与行数（编辑前 → 后）

| 文件 | 行数 | 说明 |
|---|---|---|
| `crates/cad-ui-core/src/session/drawing_arguments/symbols_argument.rs` | 305 → **337** | `SIZE` 解析、`BalloonInput.size` |
| `crates/cad-app/src/command_payload/symbols.rs` | 211 → **231** | `BalloonSize`、`size` 字段/文档 |
| `crates/cad-app/src/command_payload.rs` | 1000 → **1000** | 导出 `BalloonSize`（未增行数，恰在门禁上限） |
| `crates/cad-app/src/lib.rs` | 619 → **620** | 导出 `BalloonSize` |
| `crates/cad-app/src/app_drawing_symbols.rs` | 951 → **976** | 尺寸校验、半径计算与传参、诊断 |
| `crates/cad-app/src/app_drawing_symbols_balloon.rs` | 500 → **532** | `balloon_radius`、几何/rim/message 半径参数化 |
| `crates/cad-app/src/tests/drawing/balloon_size.rs`（新） | **624** | Host SIZE 几何/错误/无边框/旧诊断测试 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 751 → **752** | 注册模块（任务描述写 749→750，实际基线为 751） |
| `crates/cad-app/src/tests/drawing/{symbols,balloon_leader,balloon_shape,balloon_none_underline,balloon_square_circle,balloon_square_split}.rs` | 各 +1 | `BalloonInput` 补 `size: None` |
| `crates/cad-ui-core/src/session/tests/tests_commands/balloon_size_arguments.rs`（新） | **169** | 解析 SIZE 有效/越界/缺值/重复/旧错误测试 |
| `crates/cad-ui-core/src/session/tests/tests_commands.rs` | 133 → **134** | 注册模块（任务描述写 132→133，实际基线为 133） |
| `apps/desktop-ui/src/domains/drawing/symbols.ts` | 253 → **269** | 第 7 参数 `size` 与校验 |
| `apps/desktop-ui/src/domains/drawing/SymbolsPanel.tsx` | 338 → **347** | 大小输入框、state、7 参调用 |
| `apps/desktop-ui/src/commands/argument-extras-grammar.ts` | 508 → **520** | `isBalloonArgument` SIZE 分支 |
| `apps/desktop-ui/test/mechanical-balloon-size.test.ts`（新） | **131** | helper/predicate/面板/目录/行数无中文 |
| `apps/desktop-ui/test/drawing-symbols-panel.test.ts` | 768 → **773** | 7 参调用断言、新键断言/键集/复制键 |
| `apps/desktop-ui/test/drawing-domain.test.ts` | 444 → **466** | BALLOON 谓词 SIZE 接受/拒绝 |
| `apps/desktop-ui/test/*.test.ts`（12 个既有总计测试，32 处） | 11122 → **11123** | 键数总计同步（含测试名/注释） |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | 11122 → **11123** 键 | 新增 `drawing.symbols.balloon_size` |
| `AGENTS.md` | BALLOON 段 +3 行 | 语法/半径公式/无边框规则/诊断/面板/helper/键 |
| `docs/validation-mechanical-ui-r276-balloonsize.md`（新） | — | 本文件（NOT RUN） |

所有文件 ≤1000 行（`command_payload.rs` 恰为 1000）。

### 1.5 旧测试同步（逐个 旧 → 新）

Rust Host：
- `crates/cad-app/src/tests/drawing/symbols.rs`：1 个 `BalloonInput` 构造补 `size: None`。
- `crates/cad-app/src/tests/drawing/balloon_leader.rs`：1 个构造补 `size: None`。
- `crates/cad-app/src/tests/drawing/balloon_shape.rs`：1 个 `run_shape` 构造补 `size: None`（断言不变）。
- `crates/cad-app/src/tests/drawing/balloon_none_underline.rs`：1 个 `run_shape` 构造补 `size: None`。
- `crates/cad-app/src/tests/drawing/balloon_square_circle.rs`：1 个 `run_shape` 构造补 `size: None`。
- `crates/cad-app/src/tests/drawing/balloon_square_split.rs`：1 个 `run_shape` 构造补 `size: None`。
- `crates/cad-app/src/tests/drawing/mod.rs`：`mod balloon_shape;` 后新增 `mod balloon_size;`（751→752）。
- `crates/cad-ui-core/src/session/tests/tests_commands.rs`：`mod drawing_symbol_arguments;` 前新增
  `mod balloon_size_arguments;`（133→134）。

前端：
- `drawing-symbols-panel.test.ts`：
  面板调用断言 `balloonCommand(item, x, y, balloonLeaderX, balloonLeaderY, balloonShape)`
  → `... balloonShape, balloonSize)`；面板源码键列表与复制键列表各新增
  `drawing.symbols.balloon_size`；`drawing.symbols.*` 排序键集在 `balloon_leader_y` 后新增
  `drawing.symbols.balloon_size`；新增 `balloonSize` state、文本 input 断言。
- `drawing-domain.test.ts`：BALLOON 谓词测试新增 SIZE 接受/拒绝断言（旧断言未改）。
- 12 个既有 i18n 总计测试 11122 → **11123**：
  `detail-ellipse-panel.test.ts`、`detail-scale.test.ts`、`mechanical-hole-bspt-thread.test.ts`、
  `mechanical-hole-npt-thread.test.ts`、`mechanical-hole-thread-groups.test.ts`、
  `mechanical-interference-ignore-hidden.test.ts`、`mechanical-note-border-style.test.ts`、
  `mechanical-note-justify.test.ts`、`mechanical-note-padding.test.ts`、`pending-copy.test.ts`、
  `revision-table-export.test.ts`、`table-list-exports.test.ts`（共 32 处数字/测试名/注释）。
- 旧 `BALLOON` 无 `SIZE` 几何/诊断断言未放宽；旧 `drawing.balloon_argument` 文案断言保留
  （解析测试新增断言确认其仍不含 `[SIZE ...]`）。

### 1.6 新测试矩阵

- 解析 `balloon_size_arguments.rs`：`SIZE TIGHT`/大小写/数值边界 `0.5`/`1000`/`1e2` 接受；
  `0`/负/`1000.0001`/`NaN`/`inf`/非数/hex → `drawing.balloon_size`；缺值、`SIZE SIZE`、重复 →
  `drawing.balloon_argument`（并验证旧错误文案不含 `[SIZE`）；与 `LEADER`/`SHAPE` 任意顺序、
  `NONE`/`UNDERLINE` 组合；旧语法与旧错误不变。
- Host `balloon_size.rs`：`SIZE 12.5` → R=6.25；`SIZE 10`/无 `SIZE` 对 7 种形状几何与诊断逐字相等；
  无 `SIZE` 圆消息逐字旧文；`TIGHT` 对 item 1/12/123/1234 的半径 2.5/3.1/4.15/5.2；
  Square/Box/Inspection/Split/Triangle 顶点/圆/分割线与 R 关系；leader rim 随 R；
  `NONE`/`UNDERLINE` 加 SIZE 与不加几何/诊断逐字相等且文本外接框 rim 不变；
  Host 直接构造无效 `Fixed` → `drawing.balloon_size` 零写入；14 形状 + SIZE + leader 均一事务可撤销。
- 前端 `mechanical-balloon-size.test.ts`：helper 输出/省略/拒绝/顺序；`isBalloonArgument` 接受/拒绝；
  面板 state/输入/7 参调用/单 funnel；i18n 精确文案与 11123；源文件 ≤1000 行且无硬编码中文。
- `drawing-domain.test.ts`：BALLOON 谓词 SIZE 接受/拒绝。

## 2. 主控验证命令（本 lane 全部 NOT RUN）

```bash
cargo test -p cad-app --lib balloon
cargo test -p cad-ui-core --lib balloon
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
python3 scripts/check-architecture.py
python3 scripts/check-command-docs.py
```

## 3. 风险点

- 本 lane 未运行编译器/测试：`BalloonSize` 导出、新测试文件、前端断言均需主控实测；
  Rust 结构体字段、`cargo fmt` 可能需微调（已尽量按现有格式手排）。
- 旧 `drawing.balloon_argument` 语法提示为逐字保持不变未列入 `[SIZE ...]`；SIZE 规则由
  `drawing.balloon_size` 文案与前端 helper/predicate 表达。若主控希望参数错误提示列出 SIZE，
  需同步更新旧解析测试的 `BALLOON takes ...` 断言（本 lane 未改以遵守“旧错误逐字不变”）。
- `symbols_argument.rs` 中 `SIZE` 后紧跟 `SIZE` 归类为旧 `drawing.balloon_argument`；
  `SIZE SHAPE` 等非数 token 归类为 `drawing.balloon_size`，与任务“非数→balloon_size、
  缺值/重复→argument”一致但边界用例较细。
- `symbols.ts` 的 size 数值字符串只接受十进制/科学计数法（拒绝 hex），与谓词
  `isFiniteDecimal` 对齐；`SIZE <number>` 输出为 JS `Number` 规范字符串。
- `command_payload.rs` 恰为 1000 行，门禁上限内但已无余量；后续改动该文件需先拆行/拆模块。
- Host 对直接 payload 的 `Fixed` 校验位于坐标校验后、item 校验前；解析路径已先拒绝非法值，
  直接 payload 测试覆盖零写入。

## 主控验证修正（2026-12-29）

- 主控修复：`balloon_size.rs` 测试 fixture 补 4 条模型 LINE（否则 `MAKEDRAWING` 报 `drawing.empty_model`）；删除未使用的 `LEADER_ORDER` 常量（clippy dead_code）；`cargo fmt --all` 格式化 `app_drawing_symbols_balloon.rs`/`lib.rs`/`balloon_size.rs`/`tests_commands.rs`。
- 主控验证：`cad-app --lib balloon` 51 passed、`cad-ui-core --lib balloon` 6、`cad-app --lib` 5590 / 3 ignored、`cad-ui-core --lib` 1657 / 1 ignored、10-crate clippy、fmt、`npm test` 6832 / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11123、file-size 7558、architecture 42）通过。
