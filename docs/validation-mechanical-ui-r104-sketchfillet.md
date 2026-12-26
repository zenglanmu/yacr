# 第 104 轮机械设计域：草图圆角（`SKETCHFILLET <radius>`）与“草图圆角”面板

分支：`solidworks/r104-sketchfillet`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r104-sketchfillet`，基于 main
`5065b5b1d`，含第 103 轮全部工作）。

**本 lane 的测试/编译/构建/tsc/截图/门禁脚本全部 NOT RUN**：只编辑了源码、测试与
文档，所有验证由主控统一运行。仅用 python3 校验过 i18n JSON 可解析、双目录键集
一致并按测试算法重算过 `draw.kind.*` 标签摘要，未运行任何测试/构建命令。

## 范围与证据边界

- 新增 2D 草图圆角命令 `SKETCHFILLET <radius>`：对当前选中的**两条相连的顶层
  模型空间直线**倒圆，把两条 LINE 各自裁剪到切点，并在同一图层新建一段
  `AcDbArc`。一次事务/一步撤销；所有拒绝在首次写入前完成。
- 无 schema / `.ymodel` minor / 持久化变更；不加 feature history 行；不改
  `uses` 等其它表。新增一个 `CommandId::SketchFillet` 变体（Work-only）与
  `CommandPayload::SketchFillet(f64)` 负载。
- Rust 契约测试是合成的 `DrawingDatabaseBuilder` 夹具（无真实 GPU / 渲染 /
  真机 / WebView 交互证据）；前端新增测试是 Node 源码/纯函数契约测试，无浏览器
  渲染、截图或像素证据。以上运行事实全部 NOT VERIFIED，等待主控运行。

## 几何定义与示例断言

选择恰好两条不同的顶层模型空间 `SemanticGeometry::Line`（无 `instance` 路径、
无 `sub_element`、同一文档、同一图层）。

设角点 `P` 为两条线共享的端点（四组端点对中距离 `≤ 1e-9` 的匹配；共享多个
端点时走共线拒绝），`A`/`B` 分别为两条线的另一端：

- `dirA = normalize(A − P)`、`dirB = normalize(B − P)`（忽略 z，平面已校验）；
- `dot = clamp(dirA·dirB, -1, 1)`，`θ = acos(dot)`；`θ ≤ 1e-9` 或
  `θ ≥ π − 1e-9` → `sketchfillet.collinear`；
- `t = r / tan(θ/2)`；`t ≥ min(|A−P|, |B−P|)`（含等号，带小容差）→
  `sketchfillet.too_large`；
- `T_A = P + dirA·t`，`T_B = P + dirB·t`；
- `O = P + normalize(dirA+dirB)·(r / sin(θ/2))`；
- ARC：`center = O`、`normal = (0,0,1)`、`radius = r`、
  `start = atan2(T_A − O)`、`sweep = wrap_pi(atan2(T_B − O) − start)`
  （wrap 到 `(−π, π]`，即 `±(π − θ)`，从 `T_A` 到 `T_B` 的较短有向角）。

直角例（测试）：

- 初始：线 1 `(0,0,0)→(10,0,0)`，线 2 `(10,0,0)→(10,10,0)`，`r = 2`；
- 结果：线 1 `(0,0,0)→(8,0,0)`，线 2 `(10,2,0)→(10,10,0)`；
  ARC `center=(8,2,0)`、`radius=2`、`start=-π/2`、`sweep=+π/2`。

斜角例（测试）：

- 60°：`P=(0,0)`、`A=(10,0)`、`B=(10cos60°,10sin60°)`、`r=2` →
  `T_A=(2√3,0)`、`T_B=(√3,3)`、`O=(2√3,2)`、`start=-π/2`、`sweep=-2π/3`；
- 120°：`P=(0,0)`、`A=(10,0)`、`B=(10cos120°,10sin120°)`、`r=2` →
  `T_A=(2/√3,0)`、`T_B=(-1/√3,1)`、`O=(2/√3,2)`、`start=-π/2`、
  `sweep=-π/3`。

## 宿主实现（`crates/cad-app/src/app_drawing/sketch_fillet.rs`）

- 每一步先校验再写入；失败返回 `CadError::InvalidInput`，revision、undo 深度、
  实体数均不变（测试逐项断言）。
- 两条线更新为保持原顺序的裁剪结果（共享端点为 start 则改 start，否则改 end），
  `layer`/`space`/`draw_order`/其它字段保留。
- 新 ARC：`allocate_entity_id()` 取下一个 ID（夹具中为 3）、
  `layer = 第一条线的 layer`、`SpaceId::Model`、
  `draw_order = max(现有模型空间 draw_order) + 1`（夹具 5/7 → 8）、
  `type_key = "AcDbArc"`。
- 一个 `begin_drawing_transaction("sketch fillet", …)` 内两次
  `update_entity` + 一次 `insert_entity`；`DrawingUndoRecord` 带两线 before/after
  与 ARC 插入 patch，`publish_candidate` 提交；一步 UNDO 恢复两线并删除 ARC。
- `CommandOutcome.objects = [第一条线 id, 第二条线 id, 新 ARC id]`（沿用
  CHAMFER/FILLET 的对象列表约定）；`changes` 含 3 条变更；诊断码
  `drawing.sketch_fillet`。

### 拒绝码

| 码 | 条件 | 写入/撤销 |
|---|---|---|
| `sketchfillet.payload` | 负载不是 `SketchFillet(radius)`（含裸命令） | 零写入/零撤销 |
| `sketchfillet.radius` | 负载半径非有限或 `≤ 0`（直接负载路径） | 零写入/零撤销 |
| `sketchfillet.selection` | 选中数不是 2；非 LINE（CIRCLE/ARC/点/多段线/INSERT 等）；同一实体重复（含 `SelectionSet` 去重后只剩 1 个）；子元素；块实例路径；纸空间/顶层之外的实体；实体不存在；不同文档；端点非有限 | 零写入/零撤销 |
| `sketchfillet.layer` | 两条线图层不同（选择**拒绝**混合图层，不猜归属） | 零写入/零撤销 |
| `sketchfillet.plane` | 四个端点 z 不完全相同（容差 `1e-9`） | 零写入/零撤销 |
| `sketchfillet.not_connected` | 两线没有共享端点 | 零写入/零撤销 |
| `sketchfillet.collinear` | 两臂共线同向（θ≈0）、反向（θ≥π−1e-9）或端点与角点重合导致无角度 | 零写入/零撤销 |
| `sketchfillet.too_large` | `t ≥ min(|A−P|, |B−P|)`（切点越过或恰在另一端） | 零写入/零撤销 |
| `PermissionDenied` | Viewer 模式执行（`CommandId::SketchFillet` 在 `requires_work_mode` 的 Work-only 集合内） | 零写入/零撤销 |

关于“同一实体两次”：`SelectionSet::from_refs` 会去重，故会话选择路径通常以
“选中数不是 2”落入同一稳定码 `sketchfillet.selection`；命令本身仍保留显式的
重复实体检查作为防御。不同文档的 ref 也统一使用 `sketchfillet.selection`（测试
断言该码）。

## 语法与命令词表

- Rust 语法层（`crates/cad-ui-core/src/session/commands/draw3_grammar.rs`）：
  `parse_sketch_fillet_argument` 要求**恰好一个** `parse_positive_decimal`
  （`digits[.digits]`，无符号/指数，与前端 `isPositiveDecimal` 一致）；空参、
  多余 token、非数字、非有限、0/负数、带符号/指数都返回 `None`，由
  `invalid_sketch_fillet_argument_reason` 给出稳定码 `sketchfillet.argument`
  （与 SLOT 的“宽度在语法层要求 > 0”分工一致）。
  直接构造负载绕过语法层时，宿主仍以 `sketchfillet.radius` 拒绝非正/非有限值。
- `draw3_arguments.rs` 的 `SKETCHFILLET_SELECTOR` 分派到
  `CommandId::SketchFillet` + `CommandPayload::SketchFillet(radius)`；
  `point_style/argument_command.rs` 接纳该 selector；`argument_table.rs` 的
  `ARGUMENT_SELECTORS` 与 `command_table/base.rs` 的 `COMMAND_TABLE` 各加一行。
- `COMMAND_TABLE` 增 1 行 → `EXPECTED_COMMAND_COUNT` 365 → **366**；
  `command_vocabulary.rs` 的 `canonical_selector` 增加
  `SketchFillet => "SKETCHFILLET"`。
- 行数门禁：`command_id/ids.rs` 保持 1000 行（新增变体与注释的同时，把
  `VIEWRANGE`/`VPOINT` 两处两行 doc 注释合并为单行，未改语义）；
  `command_payload.rs` 由 998 → 1000 行；`mechanical-help-center.test.ts`
  保持 986 行（只改数字）。
- 前端 `ARGUMENT_COMMANDS.SKETCHFILLET.parse` 同步：一个
  `isPositiveDecimal` token（普通正十进制，大小写无关、无符号、无指数）；完整
  `Object.keys(ARGUMENT_COMMANDS)` 快照（`zoom-argument.test.ts`、
  `point-display-sysvar.test.ts`、`zoom-window-previous.test.ts`）末尾追加
  `SKETCHFILLET`。
- `args`：`crates/cad-ui-core/src/session/tests/tests_commands/draw3_arguments.rs`
  新增解析成功/拒绝用例，以及 `session.command("SKETCHFILLET 2")` 到达宿主
  `sketchfillet.selection`、`SKETCHFILLET 2 3` 与 `SKETCHFILLET -1` 由语法层
  `sketchfillet.argument` 拒绝的用例外。

## 前端面板与接线

- 纯 helper `apps/desktop-ui/src/domains/mechanical/sketch-fillet.ts`：
  `sketchFilletCommand(radiusText)` 用 `Number` 规范化有限正数（空/非法/`≤ 0` →
  `null`），输出 `SKETCHFILLET <radius>`。
- 面板 `SketchFilletPanel.tsx`：说明、半径输入（`useState('')`，默认空）、应用
  按钮；本地校验错误 `sketchfillet.invalid`，宿主拒绝原文 `role="alert"`；无文档
  时显示 `sketchfillet.no_document` 并禁用输入/按钮；唯一
  `invoke('cad_command', { command })` 漏斗；无 localStorage/sessionStorage。
- 接线：
  - `ribbon/actions.ts`：`SHELL_ACTIONS.sketchFillet = 'sketchFillet'`；
  - `chrome/panel-actions.ts`：`sketchFillet: () => focusTrayPanel('sketch.fillet')`；
  - `domains/mechanical/tray.ts` 末尾追加
    `{ id: 'sketch.fillet', titleKey: 'sketchfillet.panel.title', kind: 'sketchFillet' }`；
  - `domains/ui/slots.ts` 的 `TrayPanelKind` 加 `'sketchFillet'`；
    `tray-body.tsx` 加 import 与 `case 'sketchFillet'`；
    `registry.ts` 的 `kinds` 数组加 `'sketchFillet'`（置于 `pending` 前，避免
    移动既有的 `'sketchSlot', 'hole', 'transform3d'` 片段）；
  - `domains/mechanical/ribbon.ts` 的 `SKETCH_MODIFY` 面板末尾加
    `{ id: 'mechanical.sketch_fillet', labelKey: 'draw.kind.sketchfillet',
    icon: 'fillet', action: SHELL_ACTIONS.sketchFillet }`（无 hintKey）；
  - `commands/catalog.ts` 末尾加 `SKETCHFILLET`（labelKey
    `draw.kind.sketchfillet`、icon `fillet`、group `modify`）；
    `commands/command-domains.ts` 的 mechanical 集合加 `'SKETCHFILLET'`；
    `test/helpers-host-names-a.ts` 加 `'SKETCHFILLET'`；
    `test/fixtures/mechanical-2024.json` 的 `tray` 末尾加 `sketch.fillet`。
- 既有精确断言同步：
  - `mechanical-insert-component.test.ts`：tray 末尾位置 `length - 2` →
    `length - 3`（weldment 与 sketch.fillet 之后）；
  - `mechanical-weldment-panel.test.ts`：weldment 位置 `length - 1` →
    `length - 2`；
  - 帮助中心计数：`mechanical-help-center.test.ts` 160→161（3 处）、
    126→127、117→118；`mechanical-help-simplified.test.ts` 160→161（2 处）、
    126→127、117→118。explicit 34 / backed 9 / visible 43 不变。
  - `draw.kind.*` 标签数 881→**882**（无新 `.hint`，`HINT_COUNT` 752 不变）；
    摘要按测试算法（key 排序、`JSON.stringify` 无空格、UTF-8）重算：
    - `zh-CN`: `50c96d49e3295c1cf3215d36e159e7b06cd19591b8265bf58a2c4daa27d7a290`
    - `en`: `75baa7693d0b03ae2792f20dce9286d1d5ad84ffb2b6cef5c2a8697f300a999d`

### i18n 新增键（`crates/cad-ui-core/i18n/{zh-CN,en}.json`，两目录一致）

| 键 | zh-CN | en |
|---|---|---|
| `draw.kind.sketchfillet` | 草图圆角 | Sketch Fillet |
| `sketchfillet.panel.title` | 草图圆角 | Sketch Fillet |
| `sketchfillet.hint` | 选中两条相连的直线，输入圆角半径后应用。 | Select two connected lines, enter a fillet radius, then apply. |
| `sketchfillet.radius` | 半径 | Radius |
| `sketchfillet.apply` | 圆角 | Fillet |
| `sketchfillet.invalid` | 请输入一个大于 0 的半径。 | Enter a radius greater than 0. |
| `sketchfillet.no_document` | 请先打开或新建文档。 | Open or create a document first. |

两目录各新增 7 个键，总键数 10893 → **10898**，键集一致。

## 新增/修改测试

- `crates/cad-app/src/tests/drawing/sketch_fillet.rs`（在
  `tests/drawing/mod.rs` 注册 `mod sketch_fillet;`）：
  - 直角（结果、layer/space/draw_order/type_key、outcome.objects 顺序、revision
    一次、一步 UNDO 恢复两线并删除 ARC）；
  - 60° 与 120° 斜角几何；
  - 选择拒绝（空、1 个、3 个、重复、不同文档）；
  - 非 LINE（CIRCLE/ARC/Point/Polyline/Insert）；
  - 块实例路径与子元素引用；
  - 不连通、共线同向、共线反向、不同 z、混合图层、半径 0/负/NaN/±inf、
    `t ≥` 短边；
  - Viewer 模式 `PermissionDenied`。
- `crates/cad-ui-core/src/session/tests/tests_commands/draw3_arguments.rs`：
  selector 接纳、正半径解析、拒绝形状、typed line 到达宿主 gate。
- `apps/desktop-ui/test/mechanical-sketch-fillet.test.ts`：
  `sketchFilletCommand` 构造/拒绝、面板源码断言（单 invoke、默认空、本地校验
  先返回、no_document、role=alert、无 storage）、托盘/action/registry/slots/
  tray-body/ribbon 行接线、help action 条目、域归属与 catalog 行、ARGUMENT
  语法、i18n 双目录键、新源文件 ≤1000 行。

## 主控验证命令（本 lane 全部 NOT RUN）

```bash
# Rust 契约测试
cargo test -p cad-app sketch_fillet --locked
cargo test -p cad-ui-core draw3_arguments --locked
cargo test -p cad-ui-core command_normalization_covers_every_variant --locked

# 前端契约测试（Node）
(cd apps/desktop-ui && node --test test/mechanical-sketch-fillet.test.ts \
  test/mechanical-help-center.test.ts test/mechanical-help-simplified.test.ts \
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

以上命令全部 NOT RUN；运行结果与证据边界由主控补充。
