# 机械设计域 UI / 能力复刻第 235 轮（lane `balloonshape2`）验证记录（NOT RUN）

本 lane 只编辑文件，**未运行** cargo test/build/check、npm test/build/tsc、任何截图或门禁；全部验证由主控执行。

## 1. 范围

在 r232 的 `BALLOON` 形状机制上新增两个静态纸张轮廓形状：

`BALLOON <item> <x> <y> [LEADER <tx> <ty>] [SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON|DIAMOND|FLAG]`

可选 `LEADER` 与 `SHAPE` 仍任意顺序、各至多一次；缺省/`SHAPE CIRCLE` 等价。默认 Circle 与既有
Square/Triangle/Hexagon 的几何、rim、消息、对象数逐字不变。无新命令 ID / schema / `.ymodel` minor /
诊断码 / 插件 / 依赖；沿用 `drawing.balloon_argument` 与 `drawing.balloon_created`。

### Rust 文件

- `crates/cad-app/src/command_payload/symbols.rs`（139 → **150 行**）：
  `BalloonShape` 新增 `Diamond`、`Flag` 变体；`as_token()` 增加 `"diamond"` / `"flag"`；
  `from_token()` 增加大小写不敏感的 `DIAMOND` / `FLAG`；`Default` 仍为 `Circle`；
  文档注释语法串更新为 `...|DIAMOND|FLAG`。
- `crates/cad-app/src/app_drawing_symbols_balloon.rs`（196 → **259 行**）：
  `outline_vertices` 增加 Diamond（4 顶点）与 Flag（5 顶点）；`balloon_rim` 保持 Circle 与
  Square/Triangle/Hexagon 既有公式（逐字），Diamond 走同一正多边形公式 `n=4, alpha=0`，
  Flag 走新增通用 `polygon_ray_rim` 逐边射线求交（取最小正参数 `t`，跳过平行边，边参数
  `s ∈ [-1e-12, 1+1e-12]`，`t > 1e-12`）；模块文档与 `balloon_message` 注释同步。
- `crates/cad-app/src/app_drawing_symbols.rs`（**954 行**，仅改 `draw_balloon` 文档注释）：
  形状分派已是 `Circle` / `shape =>` 通用路径，无需结构改动。
- `crates/cad-ui-core/src/session/drawing_arguments/symbols_argument.rs`（303 → **305 行**）：
  文档注释更新；错误文案更新为
  `drawing.balloon_argument: BALLOON takes <item> <x> <y> [LEADER <tx> <ty>] [SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON|DIAMOND|FLAG]; got {text}`；
  `SHAPE` 解析直接调用 `cad_app::BalloonShape::from_token`，自动接受新词。

### 形状几何（纸张 mm，中心 `(x, y)`，`R = 5`）

- Diamond（4 顶点，按序闭合，逆时针）：
  `(x+R, y) → (x, y+R) → (x−R, y) → (x, y−R) → (x+R, y)`。
- Flag（5 顶点，按序闭合，逆时针；右侧燕尾内凹）：
  `(x−R, y−R) → (x+R, y−R) → (x+0.55R, y) → (x+R, y+R) → (x−R, y+R) → (x−R, y−R)`。
  内凹点相对中心为 `(0.55R, 0)`，即测试中心 (35, 200) 下为 `(37.75, 200)`。
  外角在 `(±R, ±R)`（到中心距离 `√2·R`，不与正多边形共用外接圆）；文字仍居中于 `(x, y)`。
- 轮廓 LINE：每条边一条 `AcDbLine`（`SemanticGeometry::Line`），`LayerId(0)`、
  `SpaceId::Paper(layout)`、`draw_order = 810`，按顶点序分配 id 并闭合；随后居中 item `TEXT`
  （高度 3.0、`draw_order = 810`，内容为 item 十进制）不变。
- 对象数（无 / 有 leader）：Diamond 4+1=**5** / +leader LINE(811)+两段 V 箭头(812/813)=**8**；
  Flag 5+1=**6** / **9**。Circle 2/5、Square 5/8、Triangle 4/7、Hexagon 7/10 不变。
- 一步事务/一步 undo 不变（仍经 `commit_symbol_entities`）。

### leader rim 定义

- Circle：`(x + R·ux, y + R·uy)` 不变。
- Square/Triangle/Hexagon：既有正 n 边形公式**逐字保留**（顶点偏移 π/4、π/2、0；
  边法向 `phi_k = alpha + (2k+1)·π/n`；`r = R·cos(π/n)/cos(wrap(θ−phi_k))`）。
- Diamond：同一正多边形公式，`sides = 4`、`vertex_offset = 0`（顶点 0°/90°/180°/270°，
  边法向 45°+k·90°）。
- Flag：`polygon_ray_rim(&outline_vertices(...))` 对 5 条边逐一解
  `(x,y) + t·(ux,uy) = A + s·(B−A)`：
  `t = cross(A−O, E) / cross(U, E)`、`s = cross(A−O, U) / cross(U, E)`，跳过
  `|cross(U,E)| < 1e-12` 的平行边，取满足 `t > 1e-12`、`−1e-12 ≤ s ≤ 1+1e-12` 的最小 `t`，
  返回 `(x + t·ux, y + t·uy)`。方向过顶点时相邻两边给出相同 `t`，结果一致；方向过内凹处时
  两条边均给出 `t = 0.55R = 2.75`，取该凹点。

测试中心 (35, 200) 下的期望 rim：

| 形状 | leader 目标 | 方向 | 期望 rim |
|---|---|---|---|
| Diamond | (80, 200) | (1, 0) | (40, 200)（顶点） |
| Diamond | (35, 260) | (0, 1) | (35, 205)（顶点） |
| Diamond | (80, 220) | (45, 20) | `(35 + 45/13, 200 + 20/13)`（边 `(x+R,y)→(x,y+R)` 上） |
| Flag | (80, 200) | (1, 0) | (37.75, 200)（燕尾内凹点） |
| Flag | (35, 260) | (0, 1) | (35, 205)（上边） |
| Flag | (0, 200) | (−1, 0) | (30, 200)（左边） |
| Flag | (35, 140) | (0, −1) | (35, 195)（下边） |
| Flag | (75, 220) | (40, 20) = 2:1 | `(35 + 110/31, 200 + 55/31)`（右边内凹到上角边） |
| Flag | (55, 240) | (20, 40) = 1:2 | (37.5, 205)（上边内点） |

leader 校验仍沿用既有：目标有限、与中心距离 `> 1e-9`、rim 到目标距离 `> 1e-9`；
拒绝码 `drawing.symbol_position`（中心消息含 `centre`，rim 消息含 `rim`）。

### 诊断消息

- 仍为一条 `drawing.balloon_created`。Circle 两条消息**逐字未变**。
- 非 Circle 模板与 r232 相同，仅 `{shape}` 取 `diamond` / `flag`：
  - 无 leader：`BALLOON: wrote item {item} as a 5 mm paper {shape} outline at ({x} , {y}); leaders, associative BOM links and a symbol library are NOT IMPLEMENTED`
  - 有 leader：`BALLOON: wrote item {item} as a 5 mm paper {shape} outline at ({x} , {y}) with a leader line and V arrow to ({tx} , {ty}); associative BOM links and a symbol library are NOT IMPLEMENTED`
- 语法拒绝：`drawing.balloon_argument: BALLOON takes <item> <x> <y> [LEADER <tx> <ty>] [SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON|DIAMOND|FLAG]; got {text}`。

### 前端

- `apps/desktop-ui/src/commands/argument-extras-grammar.ts`（**493 行**）：
  `BALLOON_SHAPES` 集合加 `DIAMOND`、`FLAG`（6 词）；注释更新。
- `apps/desktop-ui/src/domains/drawing/symbols.ts`（**253 行**）：
  `BALLOON_SHAPES = ['CIRCLE','SQUARE','TRIANGLE','HEXAGON','DIAMOND','FLAG']`；
  `BalloonShape` 字符串联合自动含 `'DIAMOND' | 'FLAG'`；`balloonCommand` 非 CIRCLE 追加
  `SHAPE DIAMOND` / `SHAPE FLAG`（既有按 token 泛化逻辑无需改）。
- `apps/desktop-ui/src/domains/drawing/SymbolsPanel.tsx`（328 → **330 行**）：
  `BALLOON_SHAPE_OPTIONS` 加两项 `{ token:'DIAMOND', labelKey:'drawing.balloon.shape.diamond' }`、
  `{ token:'FLAG', labelKey:'drawing.balloon.shape.flag' }`；下拉自动 6 选项；头部注释更新。
- i18n 两目录各 +2 键（11091 → **11093**）：
  `drawing.balloon.shape.diamond`（zh `菱形` / en `Diamond`）、
  `drawing.balloon.shape.flag`（zh `旗形` / en `Flag`）。`draw.kind` 计数与
  `ui-copy-clean-batch*` 不涉及（新键非 `draw.kind`）。
- `AGENTS.md` `BALLOON` 句：语法串扩为 6 形状，补菱形 4 顶点与旗形 5 顶点（燕尾内凹）说明，
  并注明旗形 rim 逐边求交取最近正交点。

## 2. 旧测试同步（旧 → 新）

| 文件 | 旧 | 新 |
|---|---|---|
| `crates/cad-ui-core/src/session/tests/tests_commands/drawing_symbol_arguments.rs` | 两处语法拒绝断言含 `[SHAPE CIRCLE\|SQUARE\|TRIANGLE\|HEXAGON]` | 两处均扩为 `[SHAPE CIRCLE\|SQUARE\|TRIANGLE\|HEXAGON\|DIAMOND\|FLAG]`（未放宽；旧用例未删） |
| `apps/desktop-ui/test/drawing-symbols-panel.test.ts` | 形状 helper 测试名 `one of four`；面板键列表 5 个形状键；i18n 期望映射 5 键、`zhKeys.length === 5`；非法形状 `['', 'PENTAGON', 'CIRCLE SQUARE', 'SHAPE']` | 测试名 `one of six`；键列表/映射各 +2 新键；`zhKeys.length === 7`；新增 `BALLOON_SHAPES` 6 项顺序断言（import `BALLOON_SHAPES`）；非法形状 +`DIAMONDS`、`FLAGGY`；新增 helper 输出断言（`SHAPE DIAMOND`/`SHAPE FLAG` 及 leader+flag/diamond） |
| `apps/desktop-ui/test/drawing-domain.test.ts` | BALLOON 语法矩阵 4 形状 | 矩阵追加 `DIAMOND`/`FLAG` 大小写接受与 `SHAPE DIAMONDS`/`SHAPE FLAGGY`/重复 `SHAPE DIAMOND SHAPE FLAG` 拒绝（旧用例不变） |
| `apps/desktop-ui/test/pending-copy.test.ts` | `TOTAL_KEYS = 11091`、测试名 `11091-key` | `11093` / `11093-key` |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts` | 测试名与两处 `Object.keys.length === 11091` | `11093` |
| `apps/desktop-ui/test/detail-scale.test.ts` | 测试名与两处 `Object.keys.length === 11091` | `11093` |
| `apps/desktop-ui/test/revision-table-export.test.ts` | 两处 `Object.keys.length === 11091` | `11093` |
| `apps/desktop-ui/test/table-list-exports.test.ts` | 两处 `Object.keys.length === 11091` | `11093` |
| `AGENTS.md` | `BALLOON ... [SHAPE CIRCLE\|SQUARE\|TRIANGLE\|HEXAGON]` 句 | 6 形状语法 + 菱形/旗形几何 + 旗形 rim 说明 |

不动：`crates/cad-app/src/tests/drawing/balloon_shape.rs` 既有 7 项（Square/Triangle/Hexagon/Circle
几何、rim 精确值、消息、对象数、拒绝、门控）；`crates/cad-app/src/tests/drawing/symbols.rs`、
`balloon_leader.rs` 的 Circle 用例；`crates/cad-ui-core` 既有 Circle/旧形状接受用例。
`argument-bom.test.ts` 无 BALLOON 用例（已核对）。

## 3. 新测试矩阵

### Rust cad-ui-core（`drawing_symbol_arguments.rs`，375 → **384 行**）

在既有 `balloon_argument_accepts_one_optional_shape_tail_in_any_order` 中：
- 接受 +6：`SHAPE DIAMOND`、`shape flag`、`Shape DiAmOnD`、`SHAPE FlAg`、
  `LEADER 80 220 SHAPE DIAMOND`、`SHAPE FLAG LEADER 80 220`（均到空 session 的 sheet gate，
  不报语法码）。
- 拒绝 +3：`SHAPE DIAMOND SHAPE FLAG`（重复）、`SHAPE DIAMONDS`、`SHAPE FLAGGY`
  （`drawing.balloon_argument` 且含 6 形状完整语法串）。

### Rust cad-app（`crates/cad-app/src/tests/drawing/balloon_shape.rs`，433 → **582 行**，7 → **10 项**）

新增：
- `diamond_balloon_writes_a_four_edge_outline_with_centered_text`：4 条 LINE 精确顶点
  `(40,200)/(35,205)/(30,200)/(35,195)` 与闭合顺序、`AcDbLine`、layer 0、Paper(1)、
  draw_order 810、居中 TEXT（`"7"`、高度 3.0）、逐字无 leader 诊断 `paper diamond outline`、
  revision+1、undo 移除。
- `flag_balloon_writes_a_five_edge_swallowtail_outline_with_centered_text`：5 条 LINE 精确顶点
  `(30,195)/(40,195)/(37.75,200)/(40,205)/(30,205)` 与闭合顺序、其余同上、逐字诊断
  `paper flag outline`、undo。
- `diamond_and_flag_leaders_start_at_the_exact_outline_rim`：9 组（表见上文），断言对象数
  Diamond 8 / Flag 9、leader LINE 811、箭头 812/813、起点 rim 精确（`1e-9`）、终点为目标、
  消息含 `mm paper <token> outline` 与 leader 句、逐个 undo、最终符号带归零。
- 既有 `polygon_leader_targets_on_the_centre_or_rim_are_refused_without_writing`：
  矩阵 +7（Diamond 中心；Flag 中心；Diamond rim (40,200)/(35,205)；Flag rim
  (30,200)/(37.75,200)/(35,205)），零写入/revision 不变。
- 既有 `circle_shape_keeps_the_default_circle_geometry_and_message`：token 断言 +4
  （`from_token("diamond")`、`from_token("FLAG")`、`Diamond.as_token()`、`Flag.as_token()`）。

既有 7 项中其余断言未放宽、未改期望值；`assert_outline` helper 复用。

### 前端

- `drawing-symbols-panel.test.ts`（722 → **736 行**）：helper 输出 `SHAPE DIAMOND`/`SHAPE FLAG`
  （含 leader+shape 组合）、非法形状拒绝、面板渲染键列表 +2、i18n 精确双语 +2、7 键集合、
  `BALLOON_SHAPES` 6 项顺序。
- `drawing-domain.test.ts`（370 → **379 行**）：BALLOON 语法矩阵 +6 接受 / +3 拒绝。
- 键数测试 5 个文件 11091 → 11093（见上表）。

## 4. 主控验证命令（待运行，全部 NOT RUN）

```bash
cargo test -p cad-ui-core --lib balloon --locked
cargo test -p cad-app --lib balloon --locked
cargo test -p cad-app --lib symbol --locked
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-architecture.py
python3 scripts/check-tauri-capabilities.py
python3 scripts/check-fixture-manifest.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py && python3 scripts/test-check-file-naming.py
python3 scripts/check-command-docs.py && python3 scripts/test-check-command-docs.py
python3 scripts/check-i18n.py
```

## 5. 行数

- `crates/cad-app/src/app_drawing_symbols_balloon.rs`：196 → **259**
- `crates/cad-app/src/command_payload/symbols.rs`：139 → **150**
- `crates/cad-app/src/app_drawing_symbols.rs`：**954**（仅注释）
- `crates/cad-app/src/tests/drawing/balloon_shape.rs`：433 → **582**
- `crates/cad-ui-core/src/session/drawing_arguments/symbols_argument.rs`：303 → **305**
- `crates/cad-ui-core/src/session/tests/tests_commands/drawing_symbol_arguments.rs`：375 → **384**
- `apps/desktop-ui/src/commands/argument-extras-grammar.ts`：**493**
- `apps/desktop-ui/src/domains/drawing/symbols.ts`：**253**
- `apps/desktop-ui/src/domains/drawing/SymbolsPanel.tsx`：328 → **330**
- `apps/desktop-ui/test/drawing-symbols-panel.test.ts`：722 → **736**
- `apps/desktop-ui/test/drawing-domain.test.ts`：370 → **379**
- i18n：两目录各 **11093** 键（11091 → 11093）
- 未触碰：`app_drawing_detail.rs`（998）、`argument-commands.ts`（999）、
  `mechanical-help-center.test.ts`（989）、`mechanical-hole.test.ts`（992）。

## 6. 证据边界 / 风险点

- 本 lane 所有测试/构建/门禁均 **NOT RUN**；以上期望值由几何解析、源码读取与既有测试推得，
  不是已运行结果。主控运行上述命令后以实际结果为准。
- 历史文档 `docs/validation-mechanical-ui-r232-balloonshape.md`、
  `docs/validation-mechanical-ui-r232-2026-12-28.md` 及 `docs/compatibility.md`、
  `docs/mechanical-command-target.md` 中的旧 4 形状语法串保留为历史记录；
  `compatibility.md`/`mechanical-command-target.md` 本轮新增记录由主控写。
- Flag 外角 `(±R, ±R)` 距中心 `√2·R`，不落在半径 5 mm 圆上；AGENTS 句已避免把旗形说成内接圆。
- `polygon_ray_rim` 用绝对容差 `1e-12` 判平行/边参数；方向恰过顶点时两条相邻边取相同最小 `t`，
  测试方向均避开顶点（(1,0) 对旗形落在内凹点，由两条边同时命中且值相同）。
- Diamond 复用正多边形三角公式；顶点方向处 `round` 的并列法向在浮点误差内给出同一 rim，
  测试容差 `1e-9`。
- `BalloonShape` 的穷尽 match 已核对：`command_payload/symbols.rs`（`as_token`/`from_token`）、
  `app_drawing_symbols_balloon.rs`（`outline_vertices`/`balloon_rim`/`balloon_message`）、
  `app_drawing_symbols.rs`（`Circle` + 通用 `shape =>`，无需新增分支）；其余使用经
  `grep BalloonShape::` 全仓确认无遗漏。
- `cargo fmt` 未运行（本 lane 禁止执行构建/格式命令），主控需在验证前运行 fmt 并复核行数；
  新增 Rust/TS 代码按 rustfmt/现有风格手写，新增测试文件远低于 1000 行。
- 无新命令 ID / schema / minor / 诊断码 / 插件 / 依赖；i18n 键数 11091 → 11093。
