# 机械设计域能力复刻第 303 轮（lane `balloonstack`，NOT RUN）

本轮 lane `balloonstack`（worktree `r303-balloonstack`，分支 `solidworks/r303-balloonstack`，基于 main `d331f4bb6`）：
新增 `BALLOONSTACK` 成组/堆叠零件序号命令（SolidWorks Stacked Balloons 的命令行等价），命令行可用；
SymbolsPanel 的 Stacked Balloons UI 下一轮实现。**本 lane 未运行任何 cargo test/build/check、npm test/build/tsc
或截图（全部 NOT RUN）**；只编辑源码/测试/文档并提交，验证由主控执行。

## 1. 命令 ID、语法与语义

- 新 `CommandId::BalloonStack`（`crates/cad-app/src/command_id/ids.rs` 999→**1000** 行；合并 BALLOON 旧 doc 两行、加一行
  BalloonStack doc，文件仍 ≤1000）；新命令 ID 计数 36→**37/100**；无新 schema/minor/归档字段、无新依赖。
- `CommandId::BalloonStack` 在 `capabilities.rs` 沿用 Work-only（与 `Balloon` 同组）；编辑派发
  `application_edit_dispatch.rs` 加入该 ID；`drawing_command.rs` 分发到新方法
  `Application::draw_balloon_stack`（新模块 `crates/cad-app/src/app_drawing_symbols_stack.rs` **199 行**，
  `lib.rs` 注册）；`commit_symbol_entities`、`BALLOON_LEADER_ORDER`、`BALLOON_ARROW_ORDER` 仅扩为 `pub(crate)`，
  旧 `BALLOON` 代码路径/几何/错误/诊断逐字未改。
- 语法：`BALLOONSTACK <x> <y> <item> [<item> ...] [DIRECTION UP|DOWN|LEFT|RIGHT] [SPACING <mm>] [SHAPE ...] [SIZE TIGHT|<mm>] [LEADER <tx> <ty> ...]`。
  - `<x> <y>` 有限纸张坐标；items 1..=64 个正整数（允许重复）；关键字大小写不敏感、任意顺序、各至多一次。
  - `DIRECTION` 缺省 `UP`；单位向量 `UP=(0,1)`、`DOWN=(0,-1)`、`LEFT=(-1,0)`、`RIGHT=(1,0)`。
  - `SPACING` 气球边缘间隙 mm，缺省 **2.0**，有限且 `0 <= spacing <= 1000`。
  - `SHAPE` 缺省 Circle，复用 `BalloonShape::from_token` 的 14 种
    `CIRCLE|SQUARE|TRIANGLE|HEXAGON|DIAMOND|FLAG|PENTAGON|FLAG_TRIANGLE|CIRCULAR_SPLIT_LINE|BOX|SQUARE_SPLIT_LINE|NONE|UNDERLINE|SQUARE_CIRCLE_INSPECTION`。
  - `SIZE` 同 `BALLOON`：`TIGHT` 或有限 `0 < mm <= 1000`；缺省 5 mm 半径。
  - `LEADER` 可选，后随恰 `2*items.len()` 个有限目标坐标（按 item 顺序每项一对）。
- 载荷：`CommandPayload::BalloonStack(BalloonStackInput)`；`BalloonStackInput { x, y, items, direction, spacing,
  shape, size, leaders }`（`leaders: Option<Vec<[f64;2]>>`）；`BalloonStackDirection { Up, Down, Left, Right }`
  （`Default=Up`、`as_token`、`from_token`、`unit_vector`）；常量 `BALLOON_STACK_DEFAULT_SPACING=2.0`、
  `BALLOON_STACK_MAX_SPACING=1000.0`、`BALLOON_STACK_MAX_ITEMS=64`；`symbols.rs` 231→**321** 行，
  `command_payload.rs` 导出、`command_payload_types.rs` 645→**650**、`lib.rs` 628→**630**。
- 几何：`radius_i = balloon_radius(size, item_i)`（同旧 SIZE；`None`/`Underline` 几何仍用旧文本盒/下划线，
  但 stack 间距使用该半径）；`center_0=(x,y)`，`center_i = center_{i-1} + dir * (radius_{i-1} + radius_i + spacing)`；
  所有中心/最终坐标有限，溢出/非有限 → `drawing.symbol_position` 零写入。
- 实体：按 items 顺序每项先 `write_balloon_shape`（layer 0/Paper(layout)/z=0/`draw_order 810`，形状/文本与旧
  `BALLOON` 一致），有 `LEADER` 时再 `balloon_leader_rim(shape,cx,cy,item,tx,ty,radius_i)` + `push_leader`
  （LINE 811、两段 V 箭头 812/813）；全部实体同一次 `commit_symbol_entities(..., "balloonstack", &entities)`
  （一个事务/Revisions+1/一步 undo/redo，`outcome.objects` 含全部实体）。
- 诊断：新码 `drawing.balloon_stack_created`，消息固定为
  `BALLOONSTACK: wrote <n> stacked balloon[s] for items <a>, <b>, ... from (<x> , <y>) going <DIRECTION> with <spacing> mm gaps; associative BOM links and a symbol library are NOT IMPLEMENTED`
  （n=1 用单数 `balloon`，n≥2 用 `balloons`；数字按 Rust `f64` Display，如 `2`、`3.5`）。
- 错误码（解析与主机同码、零写入/无 revision）：
  - `drawing.balloonstack_payload`：payload 不是 `BalloonStack`；
  - `drawing.no_sheet`：非活动纸面或布局不存在；
  - `drawing.symbol_position`：x/y 非有限、堆叠最终坐标非有限、leader 目标与中心/rim 最近距离 ≤1e-9（复用旧
    `balloon_leader_rim` 文案，含旧 `BALLOON` 字样）；
  - `drawing.balloonstack_argument`：items 空/超 64、direction 非法/缺值/重复、LEADER 数量/非有限/重复、未知/缺值/重复关键字；
  - `drawing.balloon_item`：item 0 或非正整数（与旧 `BALLOON` 同码）；
  - `drawing.balloonstack_spacing`：spacing 非有限/负/>1000；
  - `drawing.balloon_size`：SIZE 非法（沿用旧文案）；
  - `drawing.missing_layer`：无 layer 0。
- 解析：`crates/cad-ui-core/src/session/drawing_arguments/symbols_argument.rs` 335→**507** 行，新
  `parse_balloonstack_argument` 与 `CadSession::balloonstack_argument`；`argument_table.rs` 加入 `"BALLOONSTACK"`；
  `point_style/argument_command.rs` 加分支；`command_table/base.rs` 加 `("BALLOONSTACK", CommandId::BalloonStack)`；
  `drawing_arguments.rs` 导出解析函数。旧 `BALLOON` 解析未改。
- 前端：`argument-extras-grammar.ts` 520→**590** 行新 `isBalloonStackArgument`（镜像同语法；BALLOON_SHAPES 复用）；
  `argument-commands.ts` 538→**543** 行注册 `ARGUMENT_COMMANDS.BALLOONSTACK`（紧随 BALLOON）；
  `catalog-draw-annotate.ts` 加 `{ id:'BALLOONSTACK', labelKey:'draw.kind.balloonstack', icon:'circle', group:'annotate' }`；
  `command-domains.ts` mechanical 专属集合加 `BALLOONSTACK`；`helpers-host-names-a.ts` 镜像加 `BALLOONSTACK`。

## 2. i18n / 命令目录 / Help

- `crates/cad-ui-core/i18n/{en,zh-CN}.json` 各 +1 键：`draw.kind.balloonstack` = `Stacked Balloons` / `成组序号`；
  键数 **11127→11128**（未加 `draw.kind.balloonstack.hint`）。
- Help Center 条目由真实 ribbon/Simplified/menu 行派生（`mechanical-help.ts`）。本轮 **没有新增 ribbon/menu 行**
  （SymbolsPanel 的 Stacked Balloons 行/action 下一轮实现），因此 Help 计数测试**保持不变**：
  entries **180**、explicit **38**、candidates **142**、visible **48**、hidden **132**（无旧→新变化）；
  新命令只进入 `COMMAND_CATALOG`（命令目录/命令行），不进入 Help 目录。
- 命令文档门禁：`check-command-docs.py` 只校验 `docs/shortcuts.md` §2/§2b 与测量选择子表；新命令未写别名/未改
  `COMMAND_ALIASES`，`ARGUMENT_SELECTORS` 中字符串字面量行不计入该脚本的 `_SELECTOR` 计数，本轮不改
  `docs/shortcuts.md` / `docs/autocad-2026-command-coverage.md`。
- 插件 `plugins/ai-agent` 是外部 git submodule；本轮未改子模块（命令所有权镜像未在本 lane 同步，需主控决定）。

## 3. 旧测试同步（旧→新）

1. i18n 键数断言 `11127 → 11128`，共 **17 文件 43 处**（`detail-ellipse-panel` 3 处、`detail-scale` 3、
   `mechanical-balloon-size` 2、`mechanical-drawing-annotate-buttons` 2、`mechanical-drawing-views-buttons` 2、
   `mechanical-hole-bspt-thread` 2、`mechanical-hole-npt-thread` 2、`mechanical-hole-thread-groups` 3、
   `mechanical-interference-ignore-hidden` 2、`mechanical-note-border-style` 2、`mechanical-note-justify` 4、
   `mechanical-note-padding` 4、`mechanical-section-pattern` 3、`mechanical-symbol-tool` 3、`pending-copy` 2、
   `revision-table-export` 2、`table-list-exports` 2）；同时保留测试名中的当前总数文案。
   另清理 2 处历史注释：`mechanical-balloon-size.test.ts` 删除“from 11122 to …”历史算术句，
   `mechanical-note-border-style.test.ts` 删除被截断的“taking the catalogs from …”句（只改注释，不改断言）。
2. `ui-copy-clean-batch5.test.ts`：`zhKeys.length` **933→934**。
3. `ui-copy-clean-batch10.test.ts`：`LABEL_COUNT` **933→934**；`draw.kind` 标签 SHA-256（sorted `[key,value]` 对，
   `JSON.stringify` 同格式）`zh-CN 4bc090e8…→905b9383d2d4cf0a3a3a16fec9a151da225ed653f20101a8f1a2afe66b97a388`、
   `en fe926efe…→a7ad24ad2eaf3fefda279d6f7ee0cc43e06bfcaf2051fd19b20cd52fc9f52894`；`HINT_COUNT` 保持 752。
4. `ARGUMENT_COMMANDS` 快照：`point-display-sysvar.test.ts`、`zoom-window-previous.test.ts`、`zoom-argument.test.ts`
   在 `"BALLOON"` 后插入 `"BALLOONSTACK"`（顺序与 `argument-commands.ts` 对象字面量一致）；
   `design-table-import-command.test.ts`、`revision-table-export.test.ts`、`table-list-exports.test.ts`
   的 `Object.keys(ARGUMENT_COMMANDS).length` **328→329**（`.at(-1)` 仍 `INTERFERENCECHECK`）。
5. Rust：`command_vocabulary.rs` 加 `BalloonStack => "BALLOONSTACK"`；
   `command_normalization_covers_every_variant.rs` 基命令数 **369→370**；
   `tests_commands/snap_grid/the_snapunit_grammar_is_the_documented_one_and_r.rs` 的 `ARGUMENT_SELECTORS`
   黄金列表在 `"BALLOON"` 后加 `"BALLOONSTACK"`。
6. 旧 `BALLOON` 的 host/前端测试断言未修改（旧几何/错误/诊断逐字），仅上述计数/快照需同步。

## 4. 新测试矩阵（全部 NOT RUN）

- `crates/cad-app/src/tests/drawing/balloon_stack.rs`（新 **791 行**，`tests/drawing/mod.rs` 注册）9 项：
  1. 默认 UP/2mm/Circle/半径 5、3 项中心 (35,200)/(35,212)/(35,224)、圆+文本顺序/坐标/类型/层 0/Paper(1)/z0/
     order 810、诊断精确文案、revision+1、一步 undo/redo；
  2. `SIZE TIGHT` items [1,12,123] 半径 2.5/3.1/4.15，中心逐项 `半径和+spacing` 精确；
  3. UP/DOWN/LEFT/RIGHT 四方向第二气球中心精确 (35,212)/(35,188)/(23,200)/(47,200)；
  4. 3 项各带 leader：每项 5 实体顺序（圆→文本→811 LINE→812/813 箭头），rim 起点 (40,y) 到 (50,y)，箭头 tip 在目标；
  5. Box TIGHT item 12 rim 起点 (38.1,200)；None item 1 文本盒 rim (37.05,200)；
  6. 全部 14 种 shape + `SIZE TIGHT` 两项 [1,12]：去掉 id 后与两个独立 `BALLOON`（同中心/同 shape/同 size）逐实体全等；
  7. 单 item [7] 成功（2 实体、单数诊断、一步 undo）；
  8. 错误矩阵：无 payload、items 空/0/65 项、spacing -0.1/1000.1/NaN/∞、SIZE Fixed 0/1000.1/NaN、
     leaders 数量不符/非有限、x NaN/y ∞、leader 目标=中心、目标距 rim≤1e-9、第二项 leader 太近（前项已分配但零写入）、
     错误码 + revision 不变 + band 0；
  9. 无活动纸面 `drawing.no_sheet`、缺 layer 0 `drawing.missing_layer` 零写入（含无 layout/模型空间）。
- `crates/cad-ui-core/src/session/tests/tests_commands/balloon_stack_arguments.rs`（新 **238 行**，注册）6 项：
  默认值；关键字任意顺序/大小写/DIRECTION 四值；14 种 SHAPE + TIGHT/SPACING 0|1000/单 item leader；
  畸形 items/坐标/64 项上限；非法 direction/spacing/shape/size 与重复/缺值；LEADER 数量不足/多余/非有限/重复；
  合法参数穿过解析到达 host sheet gate（`drawing.no_sheet`/`drawing.missing_layer`）。
- `apps/desktop-ui/test/mechanical-balloon-stack.test.ts`（新 **125 行**）4 项：accepted 矩阵（默认/关键字任意顺序/
  14 形状/TIGHT/Fixed/leader 计数/64 项）；refused 矩阵（items/坐标/65 项/未知/重复/缺值/非法大小与 leader 数量）；
  catalog/mechanical 专属/host 名称镜像；双 catalog 键集一致、11128 键、双语精确值、无 `.hint` 键。

## 5. 主控验证命令（本 lane 全部 NOT RUN）

```bash
cargo test -p cad-app --lib balloon_stack
cargo test -p cad-app --lib balloon
cargo test -p cad-ui-core --lib balloon
cargo check -p cad-app --all-targets --locked
cargo clippy -p <改动 crate> --all-targets --locked -- -D warnings   # 10-crate clippy
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
```

## 6. 风险点

- 全部 Rust/TS 测试、类型检查、构建与门禁 NOT RUN；断言与计数按源码推导，需主控实测。
- `ids.rs` 正好 **1000 行**（门禁上限），后续若再加一行需拆分/压缩；`app_drawing_symbols.rs` 仍 976 行未动。
- 旧 `BALLOON` 的 `SIZE` 实现/形状 helper 未改；`BALLOONSTACK` 的 `None`/`Underline` 仍按旧文本盒 rim，但 stack
  间距按 `balloon_radius`（与 lead 约定一致），测试固定该组合。
- 解析器 `u32::parse` 可能接受前导 `+`（如 `+1`），前端 `/^[0-9]+$/` 拒绝；与旧 `BALLOON` 的既有差异一致，未扩大。
- LEADER 目标与中心/rim 太近时复用旧 `balloon_leader_rim` 错误，错误文案前缀仍是旧 `BALLOON`（稳定码
  `drawing.symbol_position`），测试按码断言。
- Help Center 未新增条目（无 ribbon/menu 行）；若主控要求本轮 Help entries 180→181，需要先加 SymbolsPanel/ribbon
  行（与“UI 下一轮”约定冲突），本 lane 未擅自加一个会派发无参命令的按钮。
- `plugins/ai-agent` 命令所有权镜像是外部 submodule，未改。

## 主控验证（2026-12-29）

- 主控修复：`BALLOONSTACK` 解析在 item 列表开始后遇非关键字/非数字尾部 token 按 `drawing.balloonstack_argument` 拒绝（首 item 仍 `drawing.balloon_item`）；`app_drawing_symbols_stack.rs` clippy `contains(&0)`；`plugins/ai-agent` 命令所有权镜像补 `BALLOONSTACK`（本地子模块 commit `f501bed`）；`cargo fmt --all`。
- 主控验证：`cad-app --lib balloon_stack` 9 passed、`--lib balloon` 60、`cad-ui-core --lib balloon` 13、`cad-app --lib` 5758 / 3 ignored、`cad-ui-core --lib` 1674 / 1 ignored、10-crate clippy、fmt、`npm test` 6857 / 0 failed、`npm run build` OK、门禁（i18n 11128、file-size 7615、architecture 42、file-naming、command-docs 0 mismatches）全部通过；本轮无截图。
