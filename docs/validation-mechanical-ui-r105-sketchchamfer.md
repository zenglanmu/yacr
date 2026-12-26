# 第 105 轮机械设计域：草图倒角（`SKETCHCHAMFER <distance> [<distance2>]`）与“草图倒角”面板

分支：`solidworks/r105-sketchchamfer`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r105-sketchchamfer`，基于 main
`aa2130555`，含第 104 轮全部工作）。

**本 lane 的测试/编译/构建/tsc/截图/门禁脚本全部 NOT RUN**：只编辑了源码、测试与
文档，所有验证由主控统一运行。仅用 python3 校验过 i18n JSON 可解析、双目录键集
一致并按测试算法（key 排序、`JSON.stringify` 无空格、UTF-8）重算过 `draw.kind.*`
标签摘要；另用 `rustfmt --check` 确认所改 Rust 文件格式化通过（未运行任何测试/
构建命令）。

## 范围与证据边界

- 新增 2D 草图倒角命令 `SKETCHCHAMFER <distance> [<distance2>]`：对当前选中的
  **两条相连的顶层模型空间直线**倒角，把两条 LINE 的共享角点端分别沿各自线段
  后退 `d1`/`d2`，并在同一图层新建一条连接两切点的 `AcDbLine`。一次事务/一步
  撤销；所有拒绝在首次写入前完成。
- 无 schema / `.ymodel` minor / 持久化变更；不加 feature history 行；不改其它表。
  新增 `CommandId::SketchChamfer` 变体（Work-only）与
  `CommandPayload::SketchChamfer(SketchChamferInput)` 负载
  （`SketchChamferInput { first: f64, second: f64 }` 定义于
  `crates/cad-app/src/command_payload/payload_extra/draw3.rs`，经 `cad_app` 根
  重新导出）。
- 一个距离是**对称**形式：语法层把单个 token 复制为 `first == second`；直接构造
  负载时可传任意两个正有限距离。
- Rust 契约测试是合成的 `DrawingDatabaseBuilder` 夹具（无真实 GPU / 渲染 /
  真机 / WebView 交互证据）；前端新增测试是 Node 源码/纯函数契约测试，无浏览器
  渲染、截图或像素证据。以上运行事实全部 NOT VERIFIED，等待主控运行。

## 几何定义与示例断言

选择恰好两条不同的顶层模型空间 `SemanticGeometry::Line`（无 `instance` 路径、
无 `sub_element`、同一文档、同一图层）。

设角点 `P` 为两条线共享的端点（四组端点对中距离 `≤ 1e-9` 的匹配；共享多个
端点时走共线拒绝），`A`/`B` 分别为两条线（选择顺序）的另一端：

- 选择顺序 = `session.selection.refs()` 顺序（`SelectionSet` 是保持插入顺序的
  `Vec`）：第一条选中线拥有 `d1`，第二条拥有 `d2`。测试用反转选择顺序钉住。
- `dirA = normalize(A − P)`、`dirB = normalize(B − P)`；
- `dot = clamp(dirA·dirB, -1, 1)`，`θ = acos(dot)`；`θ ≤ 1e-9` 或
  `θ ≥ π − 1e-9` → `sketchchamfer.collinear`；
- `C1 = P + dirA·d1`、`C2 = P + dirB·d2`（z 取角点 z）；
- 距离校验：`d1 ≥ |A−P|` 或 `d2 ≥ |B−P|`（严格小于，带 `1e-12·(1+arm)` 容差）
  → `sketchchamfer.too_large`；
- 第一条 LINE 的共享端点替换为 `C1`、第二条的共享端点替换为 `C2`，另端不变；
- 新 LINE：`C1–C2`、`type_key = "AcDbLine"`、`layer = 第一条线的 layer`、
  `SpaceId::Model`、`draw_order = max(现有模型空间 draw_order) + 1`。

直角例（测试，`P=(10,0)`）：

- 初始：线 1 `(0,0,0)→(10,0,0)`，线 2 `(10,0,0)→(10,10,0)`；
- 对称 `d1=d2=2`：线 1 `(0,0,0)→(8,0,0)`、线 2 `(10,2,0)→(10,10,0)`、
  新线 `(8,0,0)–(10,2,0)`（`draw_order` 5/7 → 8，新 id = 3）；
- 非对称 `d1=1,d2=3`：线 1 截止 `(9,0,0)`、线 2 起点 `(10,3,0)`、新线
  `(9,0,0)–(10,3,0)`；
- 反转选择顺序 `[2,1]` 且 `d1=1,d2=3`：线 2 `(10,1,0)→(10,10,0)`、线 1
  `(0,0,0)→(7,0,0)`、新线 `(10,1,0)–(7,0,0)`（`d1`/`d2` 随选择顺序交换）。

斜角例（测试，`P=(0,0)`、`d1=d2=2`）：

- 60°：`C1=(2,0)`、`C2=(1,√3)`，新线 `(2,0)–(1,√3)`；
- 120°：`C1=(2,0)`、`C2=(-1,√3)`，新线 `(2,0)–(-1,√3)`。

反向端点例：共享端点是线的 start 时只改 start、另端坐标与顺序保持。

## 宿主实现（`crates/cad-app/src/app_drawing/sketch_chamfer.rs`）

- 每一步先校验再写入；失败返回 `CadError::InvalidInput`，revision、undo 深度、
  实体数均不变（测试逐项断言）。
- 两条线更新为保持原顺序的裁剪结果（共享端点为 start 则改 start，否则改 end），
  `layer`/`space`/`draw_order`/其它字段保留。
- 新 LINE：`allocate_entity_id()` 取下一个 ID（夹具中为 3）、
  `layer = 第一条线的 layer`、`SpaceId::Model`、
  `draw_order = max(现有模型空间 draw_order) + 1`（夹具 5/7 → 8）、
  `type_key = "AcDbLine"`。
- 一个 `begin_drawing_transaction("sketch chamfer", …)` 内两次
  `update_entity` + 一次 `insert_entity`；`DrawingUndoRecord` 带两线 before/after
  与倒角线插入 patch，`publish_candidate` 提交；一步 UNDO 恢复两线并删除新线。
- `CommandOutcome.objects = [第一条线 id, 第二条线 id, 新倒角线 id]`（沿用
  SKETCHFILLET 的对象列表约定）；`changes` 含 3 条变更；诊断码
  `sketchchamfer.applied`，消息带 `d1`/`d2`。

### 拒绝码

| 码 | 条件 | 写入/撤销 |
|---|---|---|
| `sketchchamfer.payload` | 负载不是 `SketchChamfer(first, second)`（含裸命令） | 零写入/零撤销 |
| `sketchchamfer.distance` | 任一距离非有限或 `≤ 0`（直接负载路径） | 零写入/零撤销 |
| `sketchchamfer.selection` | 选中数不是 2；非 LINE（CIRCLE/ARC/点/多段线/INSERT 等）；同一实体重复（含 `SelectionSet` 去重后只剩 1 个）；子元素；块实例路径；纸空间/顶层之外的实体；实体不存在；不同文档；端点非有限 | 零写入/零撤销 |
| `sketchchamfer.layer` | 两条线图层不同（选择**拒绝**混合图层，不猜归属） | 零写入/零撤销 |
| `sketchchamfer.plane` | 四个端点 z 不完全相同（容差 `1e-9`） | 零写入/零撤销 |
| `sketchchamfer.not_connected` | 两线没有共享端点 | 零写入/零撤销 |
| `sketchchamfer.collinear` | 两臂共线同向（θ≈0）、反向（θ≥π−1e-9）或端点与角点重合导致无角度 | 零写入/零撤销 |
| `sketchchamfer.too_large` | `d1 ≥ |A−P|` 或 `d2 ≥ |B−P|`（切点越过或恰在另一端） | 零写入/零撤销 |
| `PermissionDenied` | Viewer 模式执行（`CommandId::SketchChamfer` 在 `requires_work_mode` 的 Work-only 集合内） | 零写入/零撤销 |

关于“同一实体两次”：`SelectionSet::from_refs` 会去重，故会话选择路径通常以
“选中数不是 2”落入同一稳定码 `sketchchamfer.selection`；命令本身仍保留显式的
重复实体检查作为防御。不同文档的 ref 也统一使用 `sketchchamfer.selection`。

## 语法与命令词表

- Rust 语法层（`crates/cad-ui-core/src/session/commands/draw3_grammar.rs`）：
  `parse_sketch_chamfer_argument` 接受 **1 或 2 个** `parse_positive_decimal`
  （`digits[.digits]`，无符号/指数，与前端 `isPositiveDecimal` 一致）；单个 token
  令 `second = first`。缺参（空参数文本）、多于 2 个 token、非数字、非有限、
  0/负数、带符号/指数都返回 `None`，由 `invalid_sketch_chamfer_argument_reason`
  给出稳定码 `sketchchamfer.argument`。直接构造负载绕过语法层时，宿主仍以
  `sketchchamfer.distance` 拒绝非正/非有限值。
- `draw3_arguments.rs` 的 `SKETCHCHAMFER_SELECTOR` 分派到
  `CommandId::SketchChamfer` + `CommandPayload::SketchChamfer(input)`；
  `point_style/argument_command.rs` 接纳该 selector；`argument_table.rs` 的
  `ARGUMENT_SELECTORS` 与 `command_table/base.rs` 的 `COMMAND_TABLE` 各加一行；
  golden 列表
  `crates/cad-ui-core/src/session/tests/tests_commands/snap_grid/the_snapunit_grammar_is_the_documented_one_and_r.rs`
  在 `SKETCHFILLET` 后加 `SKETCHCHAMFER`。
- `COMMAND_TABLE` 增 1 行 → `EXPECTED_COMMAND_COUNT` 366 → **367**；
  `command_vocabulary.rs` 的 `canonical_selector` 增加
  `SketchChamfer => "SKETCHCHAMFER"`。
- 行数门禁：`command_id/ids.rs` 保持 1000 行（新增变体与注释的同时，把
  `VIEWSOURCE` 三行 doc 注释合并为单行，未改语义）；`command_payload.rs` 保持
  1000 行（压缩 `Shape`/`MINSERT` 两处 doc 注释各 1 行，未改语义）；
  `argument-commands.ts` 992 行；`mechanical-help-center.test.ts` 986 行（只改
  数字）。
- 前端 `ARGUMENT_COMMANDS.SKETCHCHAMFER.parse` 同步：1 或 2 个
  `isPositiveDecimal` token；完整 `Object.keys(ARGUMENT_COMMANDS)` 快照
  （`zoom-argument.test.ts`、`point-display-sysvar.test.ts`、
  `zoom-window-previous.test.ts`）末尾追加 `SKETCHCHAMFER`。
- 测试：`crates/cad-ui-core/src/session/tests/tests_commands/draw3_arguments.rs`
  新增 1/2 距离解析成功与拒绝用例，以及 `session.command("SKETCHCHAMFER 2")`
  与 `SKETCHCHAMFER 1 3` 到达宿主 `sketchchamfer.selection`、
  `SKETCHCHAMFER 2 3 4`/`-1` 由语法层 `sketchchamfer.argument` 拒绝的用例。
  裸 `SKETCHCHAMFER` 按会话既有规则是“name-only 选择子”，保持宿主的负载拒绝
  `sketchchamfer.payload`（与 `SKETCHFILLET` 同构；“缺参”在语法函数层由
  `parse_sketch_chamfer_argument("") == None` 覆盖）。

## 前端面板与接线

- 纯 helper `apps/desktop-ui/src/domains/mechanical/sketch-chamfer.ts`：
  `sketchChamferCommand(distanceText, distance2Text = '')` 用 `Number` 规范化
  有限正数（空/非法/`≤ 0` → `null`）；第二距离为空/空白输出
  `SKETCHCHAMFER <d1>`（对称），非空且正数输出 `SKETCHCHAMFER <d1> <d2>`，
  非空但非法/非正 → `null`。
- 面板 `SketchChamferPanel.tsx`：说明、第一距离输入（必填，`useState('')`）、
  第二距离输入（可选，`useState('')`，空 = 与第一相同）、应用按钮；本地校验错误
  `sketchchamfer.invalid`，宿主拒绝原文 `role="alert"`；无文档时显示
  `sketchchamfer.no_document` 并禁用输入/按钮；唯一
  `invoke('cad_command', { command })` 漏斗；无 localStorage/sessionStorage。
- 接线（照 `sketch.fillet` 全套）：
  - `ribbon/actions.ts`：`SHELL_ACTIONS.sketchChamfer = 'sketchChamfer'`；
  - `chrome/panel-actions.ts`：`sketchChamfer: () => focusTrayPanel('sketch.chamfer')`；
  - `domains/mechanical/tray.ts` 在 `sketch.fillet` 之后追加
    `{ id: 'sketch.chamfer', titleKey: 'sketchchamfer.panel.title', kind: 'sketchChamfer' }`；
  - `domains/ui/slots.ts` 的 `TrayPanelKind` 加 `'sketchChamfer'`；
    `tray-body.tsx` 加 import 与 `case 'sketchChamfer'`；
    `registry.ts` 的 `kinds` 数组在 `'sketchFillet'` 后加 `'sketchChamfer'`；
  - `domains/mechanical/ribbon.ts` 的 `SKETCH_MODIFY` 面板在
    `mechanical.sketch_fillet` 后加
    `{ id: 'mechanical.sketch_chamfer', labelKey: 'draw.kind.sketchchamfer',
    icon: 'chamfer', action: SHELL_ACTIONS.sketchChamfer }`（无 hintKey）；
  - `commands/catalog.ts` 末尾加 `SKETCHCHAMFER`（labelKey
    `draw.kind.sketchchamfer`、icon `chamfer`、group `modify`）；
    `commands/command-domains.ts` 的 mechanical 集合加 `'SKETCHCHAMFER'`；
    `test/helpers-host-names-a.ts` 加 `'SKETCHCHAMFER'`；
    `test/fixtures/mechanical-2024.json` 的 `tray` 末尾加 `sketch.chamfer`。
- 既有精确断言同步：
  - `mechanical-insert-component.test.ts`：tray 位置 `length - 3` → `length - 4`
    （weldment / sketch.fillet / sketch.chamfer 之后）；
  - `mechanical-weldment-panel.test.ts`：weldment 位置 `length - 2` →
    `length - 3`；
  - `mechanical-sketch-fillet.test.ts`：fillet 位置 `length - 1` →
    `length - 2`；
  - 帮助中心计数：`mechanical-help-center.test.ts` 161→162（3 处）、
    127→128、118→119；`mechanical-help-simplified.test.ts` 161→162（2 处）、
    127→128、118→119；`mechanical-simplified-commandmanager.test.ts` 161→162。
    explicit 34 / backed 9 / visible 43 不变（新行无 `draw.kind.sketchchamfer.hint`，
    仍是隐藏的命名候选）。
  - `draw.kind.*` 标签数 882→**883**（无新 `.hint`，`HINT_COUNT` 752 不变）；
    摘要按测试算法重算：
    - `zh-CN`: `b5e048ee0fbfd6463e2a6d9f2597c9590d20f4abb910c7e593ea89ef90f66a58`
    - `en`: `708e6e6275744088fc7d320f8b83422f2bad646ea83f2b0b9f4a92f93feb9a90`

### i18n 新增键（`crates/cad-ui-core/i18n/{zh-CN,en}.json`，两目录一致）

| 键 | zh-CN | en |
|---|---|---|
| `draw.kind.sketchchamfer` | 草图倒角 | Sketch Chamfer |
| `sketchchamfer.panel.title` | 草图倒角 | Sketch Chamfer |
| `sketchchamfer.hint` | 选中两条相连的直线，输入倒角距离后应用。 | Select two connected lines, enter a chamfer distance, then apply. |
| `sketchchamfer.distance` | 第一距离 | First distance |
| `sketchchamfer.distance2` | 第二距离（可选） | Second distance (optional) |
| `sketchchamfer.apply` | 倒角 | Chamfer |
| `sketchchamfer.invalid` | 请输入大于 0 的距离。 | Enter a distance greater than 0. |
| `sketchchamfer.no_document` | 请先打开或新建文档。 | Open or create a document first. |

两目录各新增 8 个键，总键数 10900 → **10908**，键集一致且 JSON 可解析。

## 新增/修改测试

- `crates/cad-app/src/tests/drawing/sketch_chamfer.rs`（在
  `tests/drawing/mod.rs` 注册 `mod sketch_chamfer;`）：
  - 直角对称（结果、`outcome.objects` 顺序、revision 一次、一步 UNDO 恢复两线
    并删除倒角线、layer/space/draw_order/type_key、诊断码与 d1/d2）；
  - 非对称 `d1=1,d2=3` 及反转选择顺序钉住 `refs()` 顺序；
  - 共享端点为 start 的裁剪与另端不变；
  - 60° 与 120° 斜角几何；
  - 选择拒绝（空、1 个、3 个、重复、不同文档、不存在）；
  - 非 LINE（CIRCLE/ARC/Point/Polyline/Insert）；
  - 块实例路径与子元素引用；
  - 不连通、共线同向、共线反向、不同 z、混合图层、任一距离 0/负/NaN/±inf、
    `d ≥` 对应边长；
  - Viewer 模式 `PermissionDenied`。
- `crates/cad-ui-core/src/session/tests/tests_commands/draw3_arguments.rs`：
  selector 接纳、1/2 距离解析、拒绝形状、typed line 到达宿主 gate。
- `apps/desktop-ui/test/mechanical-sketch-chamfer.test.ts`：
  `sketchChamferCommand` 构造/拒绝（含第二距离空/非法）、面板源码断言（单
  invoke、默认空、本地校验先返回、no_document、role=alert、双输入、无
  storage）、托盘/action/registry/slots/tray-body/ribbon 行接线、help action
  条目、域归属与 catalog 行、ARGUMENT 语法、i18n 双目录键、新源文件 ≤1000 行。

## 主控验证命令（本 lane 全部 NOT RUN）

```bash
# Rust 契约测试
cargo test -p cad-app sketch_chamfer --locked
cargo test -p cad-ui-core draw3_arguments --locked
cargo test -p cad-ui-core command_normalization_covers_every_variant --locked
cargo test -p cad-ui-core the_snapunit_grammar_is_the_documented_one_and_r --locked

# 前端契约测试（Node）
(cd apps/desktop-ui && node --test test/mechanical-sketch-chamfer.test.ts \
  test/mechanical-sketch-fillet.test.ts test/mechanical-help-center.test.ts \
  test/mechanical-help-simplified.test.ts test/mechanical-simplified-commandmanager.test.ts \
  test/mechanical-domain.test.ts test/mechanical-insert-component.test.ts \
  test/mechanical-weldment-panel.test.ts test/ui-copy-clean-batch5.test.ts \
  test/ui-copy-clean-batch10.test.ts test/zoom-argument.test.ts \
  test/point-display-sysvar.test.ts test/zoom-window-previous.test.ts)

# 门禁/全量验证由主控按 CI 运行（本 lane 未运行）：
# cargo fmt --all -- --check
# cargo clippy ...
# python3 scripts/check-architecture.py / check-file-size.py / check-i18n.py
# cargo check --workspace --all-targets --locked
# (cd apps/desktop-ui && npm test)
```

以上命令全部 NOT RUN；运行结果与证据边界由主控补充。插件所有权镜像
（`SKETCHCHAMFER`）按分工留给主控在合并后补，本 lane 未改 plugin。
