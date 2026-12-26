# 第 117 轮机械设计域：`HOLE ... THREAD <nominal>` 孔口螺纹装饰构造圆

分支：`solidworks/r117-holethread`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r117-holethread`，基于 main
`e7845407c`，含第 116 轮全部工作）。

**本 lane 的测试、编译、check、clippy、fmt 校验、前端测试/构建/tsc、截图与其余门禁脚本全部
NOT RUN**：只编辑了源码、测试与文档，所有验证由主控统一运行。运行事实全部 NOT VERIFIED。
本 lane 仅做过两次非构建自检：为核对 1000 行上限运行过 `python3 scripts/check-file-size.py`
（结果 OK）与用 `json.load` 确认两个 i18n JSON 仍可解析；它们不是编译/测试/行为证据。

## 范围与证据边界

- 新增可选语法 `THREAD <nominal>`（三种 `HOLE` 形式的末尾，位于可选 `CBORE`/`CSINK` 之后）。
  切削几何（全部三种形式 × 盲孔/`THROUGH` × `CBORE`/`CSINK` × `FACE` 法向/形心）逐字不变；
  `THREAD` 只**追加**一条**构造圆**（`SemanticGeometry::Circle` + 既有
  `render_attributes.construction = true`）作为螺纹装饰记号，不是真实螺旋/螺纹几何。
- 无 schema / `.ymodel` minor 变化：构造属性是 `.ymodel` minor 81 已有的
  `render_attributes.construction`，圆是普通 `CIRCLE` 实体；`FORMAT_MINOR = 90` 不变，
  未新增 minor 谓词。`CommandPayload` / `command_payload.rs`（恰好 1000 行）未改。
- 未改 `assembly/*`、`app_assembly.rs`、`app_drawing_sheet/sheet_format.rs`、Drawing tray
  detail 面板、参数/约束文件、ribbon、依赖或 patch。
- 契约测试是合成夹具 + fake modeler（`cad-app` 不链接真实实体内核）；无真实 GPU / 渲染 /
  真机 / GUI 交互 / 视觉证据。

## 语法（`crates/cad-ui-core/src/session/commands/hole_grammar.rs`）

```text
HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> | CSINK <diameter> <angle>] [THREAD <nominal>]
HOLE POINT <diameter> <depth|THROUGH> [CBORE <diameter> <depth> | CSINK <diameter> <angle>] [THREAD <nominal>]
HOLE FACE <diameter> <depth|THROUGH> [CBORE <diameter> <depth> | CSINK <diameter> <angle>] [THREAD <nominal>]
```

- `THREAD` 关键字大小写不敏感（与 `CBORE`/`CSINK`/`THROUGH` 相同）。
- `<nominal>`：`parse_signed_decimal`（有限十进制、无指数）+ 有限且 `> 0` + `<= 1_000_000`
  （`HOLE_MAX_DEPTH`，与长度上限一致）。`THREAD` 必须在 `CBORE`/`CSINK` 之后且为最后一个
  选项；`nominal` 与主孔直径的大小关系不在语法层判断（与 CBORE/CSINK 跨值规则一样由
  `cad-app` 拒绝）。
- 缺值/多余 token/错序 → `hole.invalid_payload: <form>; got ...`（提示文本已更新为包含
  `[THREAD <nominal>]`）。
- 非数 → `hole.thread: not a number: <text>`；非有限/≤0 →
  `hole.thread: the thread nominal diameter must be a finite positive length, got <value>`；
  `> 1_000_000` → `hole.thread: the thread nominal diameter must be at most 1000000, got <value>`。
- 旧命令（无 `THREAD`）解析结果逐字不变，`HoleInput.thread_nominal = None`。
- `CBORE` 与 `CSINK` 互斥不变（同一位置体系仍只可能有一个特征对）。

## 载荷（`crates/cad-app/src/command_payload/payload_extra/hole.rs`）

`HoleInput` 新增 additive 字段（`HoleInput` 是进程内 `Copy` 类型，未派生 serde，无 wire 镜像）：

```rust
pub thread_nominal: Option<f64>
```

全部构造点已补 `None`（`hole_grammar.rs` 三处、`app_hole.rs` 一处、既有测试中的结构体字面量）。

## 宿主校验（`crates/cad-app/src/app_hole/thread.rs`，在切削前、零写入）

顺序：既有 payload 形态/坐标/直径/深度/特征校验之后，选择、模型器、事务之前。

| 条件 | 码 / 消息 |
|---|---|
| `thread_nominal` 非有限或 `<= 0` | `hole.thread: the thread nominal diameter must be finite and positive, got <value>` |
| `thread_nominal > 1_000_000` | `hole.thread: the thread nominal diameter must be at most 1000000, got <value>` |
| `thread_nominal <= 主孔 diameter` | `hole.thread_diameter: the thread nominal diameter must be larger than the hole diameter <diameter>, got <nominal>` |

- 只比较 `thread_nominal` 与**主孔直径** `input.diameter`；`CBORE`/`CSINK` 的口径（大口）不参与
  该判定（`nominal` 可以小于沉孔径、只需大于主孔直径）。已由测试钉住（主孔 0.4、沉孔 0.8、
  `THREAD 0.6` 成功；主孔 0.4、沉孔 0.8、`THREAD 0.3` → `hole.thread_diameter`）。
- 失败路径：任何校验失败或切削/事务失败 → 不创建圆，零写入（revision、实体数、undo、
  kernel 调用均不变）。
- 既有拒绝码（`hole.coordinate`、`hole.diameter`、`hole.depth`、
  `hole.counterbore_*`、`hole.countersink_*`、`hole.counterbore_csink`、
  `hole.point_selection`、`hole.face_selection`、`hole.face_plane`、`hole.face_empty`、
  `hole.face_bounds`、`hole.outside_body`、`hole.distance_invalid`、`hole.target_empty`、
  `hole.invalid_payload`、`hole.selection_*`、`hole.kernel_busy`、模型器缺失等）逐字不变。

## 几何与事务（`crates/cad-app/src/app_hole.rs` + `app_hole/thread.rs`）

- 切削本身：`subtract_cylinder`/`subtract_cone`/`face_cutters` 及调用序列逐字不变。
- 追加一条实体（仅当 `thread_nominal = Some`）：
  - 类型：`SemanticGeometry::Circle`，`object.type_key = "AcDbCircle"`；
  - `center`：显式/`POINT` = `(input.x, input.y, top_z)`，其中 `top_z = max.z`
    为体显示包围盒顶面；`FACE` = 所选平面面的世界面积形心 `face.centroid`
    （即面处孔口点，`z` 为面 anchor z）；
  - `normal = (0, 0, 1)`（世界 XY 平面）；
  - `radius = nominal / 2`；
  - `space = SpaceId::Model`，`layer = LayerId(0)`，`draw_order` 取模型空间现有最大
    `draw_order + 1`（空模型空间为 0），实体 id 由 `DrawingDatabase::allocate_entity_id()`
    分配（单调下一个）；
  - 显示属性：`EntityRenderAttributes { construction: true, ..Default::default() }`，
    经 `stage.update_entity_display` 与实体行同一事务提交（同一 revision）。
    `CONSTRUCTION` 命令/表示层按既有构造契约把它画成构造（虚线）且 `profile_from_refs`
    跳过 `construction` 实体：构造圆**不参与**草图轮廓/拉伸/`SWEEP`/`LOFT`；
  - 层 0 锁定：事务锁定规则照旧（插入构造圆与创建其它实体一样被拒绝）。
- 事务与撤销：与切削同一 `begin_drawing_transaction("hole", ...)`、
  `next_transaction_id`、`DrawingUndoRecord`（`label = "hole"`）：
  - `patches` = 既有目标体原位替换 patch（`before`/`after` 同 id）+ 构造圆创建 patch
    （`before: None`, `after: Some(stored_circle)`, `after_state: Some(display state)`）；
  - 一步 undo 同时恢复切削前的体实体并移除构造圆（redo 通过 `after_state` 恢复
    `construction = true`）；
  - revision 只 +1。
- `CommandOutcome`：
  - `objects` = 既有 `[ObjectId(body_id)]` 加（有 `THREAD` 时）`ObjectId(circle_id)`；
  - `diagnostics`：既有 `hole.applied` 消息逐字不变（未追加文字，避免破坏既有断言）；
    新增独立诊断 `hole.thread`：
    `cosmetic thread Ø<nominal> (construction circle) at the hole top`，
    `object = Some(ObjectId(circle_id))`。
- 失败路径：切削在 `commit_hole_body` 之前完成（模型器错误直接返回），事务/校验失败时
  候选数据库整体丢弃，因此圆不会残留。

## 前端（`apps/desktop-ui`）

- `src/domains/mechanical/hole.ts`：`holeCommand(..., thread?)` 新增可选第 10 个参数；
  `thread` 为空串/空白/`null`/`undefined` → 不写 `THREAD`；非空时必须是有限数、`> 0` 且
  `> 主孔直径`，否则返回 `null`（本地不发命令）；通过则在 `CBORE`/`CSINK` 之后追加
  ` THREAD <nominal>`（三种形式都适用）。本地不依赖 `POINT`/`FACE` 的 x/y。
- `src/domains/mechanical/HolePanel.tsx`：
  - 新状态 `thread`（默认 `''`，空 = 不写 `THREAD`）；在 `CBORE`/`CSINK` 输入后、错误提示前
    增加可选输入（`t('hole.thread_label')`）；
  - `command` 调用把 `thread` 作为第 10 个参数传入；`baseCommand` 不带 `THREAD`；
  - 本地错误键：基础输入无效 → `hole.invalid`；CBORE 优先 `hole.invalid.cbore`；CSINK 优先
    `hole.invalid.csink`；然后 `thread.trim() !== ''` → `hole.thread_invalid`；其余
    `hole.invalid`；`blank = command === null` 控制提交按钮 `disabled={blank || busy}` 与提示。
  - 仍只有 1 处 `invoke('cad_command', { command })`，宿主拒绝文本原样显示（`role="alert"`）。
- `src/commands/argument-hole-grammar.ts`（新增，56 行）：HOLE 的本地 token 语法检查，
  支持上述三种形式及可选 `CBORE`/`CSINK` + 可选 `THREAD <nominal>`，关键字大小写不敏感，
  `THREAD` 必须在最后，`nominal` 用 `isPositiveDecimal`；`nominal > 主孔直径` 由宿主判定。
  `argument-commands.ts` 的 `HOLE` 行改为 `Object.freeze({ parse: isHoleArgument })`（键序不变，
  956 行，满足 ≤1000）；未改 `ARGUMENT_COMMANDS` 键集合/顺序。
- i18n（`crates/cad-ui-core/i18n/zh-CN.json` / `en.json` 成对）：
  - 新增 `hole.thread_label`（zh “螺纹公称直径” / en "Thread nominal diameter"）；
  - 新增 `hole.thread_invalid`（zh “请检查螺纹公称直径：须为有限正数且大于主孔直径（留空则不创建螺纹装饰圆）。”；
    en 对应句）；
  - `hole.hint`、`hole.point_hint`、`hole.face_hint` 在两目录同步补充 `THREAD <nominal>` 说明。
  - TS/TSX 未硬编码中文；未使用 `enum`/`namespace`/参数属性；相对导入带 `.ts`/`.tsx`。

## 构造圆与 profile/持久化边界

- 依赖既有 `render_attributes.construction` 契约：`app_extrude/edge.rs` 的
  `profile_from_refs` 跳过构造实体；`CONSTRUCTION` 测试（`crates/cad-app/src/tests/construction.rs`）
  已钉住该行为。本 lane 新测试额外断言
  `!app.closed_profile_selection(DocumentId(1), &[ref_of(circle_id.0)])`，即仅选中该构造圆
  不能构成拉伸轮廓。
- 构造圆是普通 `CIRCLE` 实体 + 既有构造属性，不抬 `.ymodel` minor：minor 81 起的
  `render_attributes.construction` 已支持；`FORMAT_MINOR = 90` 未改。
- 装饰圆**不是真实螺纹几何**：无螺旋/牙型/螺距，不参与干涉/质量属性（实体本身未增料）；
  只是装饰用的构造圆记号（半径 = 公称直径/2，即大径圆）。

## 测试（全部 NOT RUN）

### Rust 语法解析（`crates/cad-ui-core/src/session/tests/tests_commands/hole_thread_arguments.rs`，新增；注册于 `tests_commands.rs`）

1. `hole_thread_parses_on_the_explicit_point_and_face_forms`：显式 ×（盲孔、THROUGH、CBORE、
   CSINK）× THREAD；`POINT` ×（基础、CBORE、CSINK）× THREAD；`FACE` ×（基础、CBORE 混合大小写、
   CSINK）× THREAD → 断言完整 `HoleInput`（含 `thread_nominal = Some(...)` 与
   `center_from_point`/`center_from_face` 标志）。无 THREAD 的旧形式 → `thread_nominal = None`。
2. `hole_thread_accepts_the_inclusive_length_bound_and_leaves_the_cross_value_check_to_the_host`：
   `THREAD 1000000` 通过；`FACE 8 6 THREAD 5` 在语法层通过（`nominal > diameter` 留给宿主）。
3. `hole_thread_refuses_missing_non_numeric_and_out_of_range_nominals_by_name`：
   缺值/多余 token/错序/双向特征组合 → `hole.invalid_payload`；`x`/`NaN`/`inf`/`0`/`-2`/
   `1000001` → `hole.thread`。
4. 既有 `hole_arguments.rs` 的 19 处结构体字面量补 `thread_nominal: None`（断言未放宽）。

### Rust 应用（`crates/cad-app/src/tests/drawing/hole_thread.rs`，新增；注册于 `tests/drawing/mod.rs`）

1. `hole_thread_appends_one_construction_circle_without_changing_the_cut`：
   同一 `HOLE 0.5 0.5 0.4 0.5` 无/有 `THREAD 0.8` 的 fake modeler 调用序列完全相等；
   shell id 7；revision +1；实体数 +1；构造圆 `center=(0.5,0.5,1.0)`、`normal=(0,0,1)`、
   `radius=0.4`、`layer=LayerId(0)`、`space=Model`、`draw_order > 1301`、
   `render_attributes.construction == true`；`outcome.objects == [BODY, circle]`；
   `hole.applied` 仍在、`hole.thread` 文本/对象正确；构造圆被 `closed_profile_selection`
   跳过；一次 `UNDO` 后 shell id 0、圆移除、实体数恢复、无 undo。
2. `hole_thread_through_form_places_the_circle_at_the_top_plane`：`THROUGH` + `THREAD 0.6`
   成功，圆心 `(0.5,0.5,1.0)`、半径 0.3，outcome 同时含体与圆。
3. `hole_point_thread_takes_the_circle_centre_from_the_selected_point_xy_and_the_body_top`：
   `HOLE POINT` + 点位于 `(0.75,0.25,99.0)` + `x/y = NaN` 占位 → 2 次切削调用，圆心
   `(0.75,0.25,1.0)`（不采用点的 `z=99`）、半径 0.4。
4. `hole_face_thread_places_the_circle_at_the_face_centroid`：顶面（shell 0 / face 1）→
   圆心 `(0.5,0.5,1.0)`、半径 0.4，shell id 7，outcome 含体+圆。
5. `hole_thread_combines_with_counterbore_and_countersink_and_only_compares_the_main_diameter`：
   显式 CBORE 0.8/0.2 + `THREAD 0.6`（主孔 0.4）→ 4 次调用成功、圆半径 0.3；
   显式 CSINK 0.8/90° + `THREAD 0.6` → 4 次调用成功、圆半径 0.3；
   FACE + CBORE + `THREAD 0.6` → 成功、圆半径 0.3。
6. `hole_thread_refuses_bad_nominals_before_the_kernel_or_any_write`：
   `nominal = 0.4/0.2` → `hole.thread_diameter`（消息含 must be larger than the hole diameter）；
   `NaN`/`INFINITY`/`0`/`-1`/`1000001` → `hole.thread`；所有情况 revision/实体数/undo/kernel
   调用均不变；主孔 0.4 + CBORE 0.8 + `THREAD 0.3` 仍 `hole.thread_diameter` 零写入。

### 前端（`apps/desktop-ui/test/mechanical-hole.test.ts`）

- `holeCommand` 新测试：显式/`POINT`/`FACE` 追加 `THREAD`；空/省略不追加；CBORE/CSINK 后追加；
  `nominal <= 主孔直径`、0/负/NaN/Infinity/非数 → `null`。
- `ARGUMENT_COMMANDS.HOLE.parse`：8 条含 `THREAD` 的合法输入通过；13 条缺值/非正/错序/
  双向特征组合等拒绝。
- HolePanel 源码断言同步：`holeCommand` 第 10 参数 `thread`、`useState('')` 默认空、
  `t('hole.thread_label')`、`value={thread}`/`onChange`、`invalidKey` 含
  `hole.thread_invalid` 分支、`invoke(` 仍为 1 次、既有 CBORE/CSINK/选择断言不变。
- i18n 键清单加入 `hole.thread_label`/`hole.thread_invalid`；中英 `hole.hint`/`hole.face_hint`
  含 `THREAD`。

## 主控验证命令（全部 NOT RUN）

```text
cargo test -p cad-ui-core hole_thread_arguments --locked
cargo test -p cad-ui-core hole_arguments --locked
cargo test -p cad-app --lib hole_thread --locked
cargo test -p cad-app --lib hole --locked
cargo test -p cad-app --lib construction --locked
cargo check -p cad-ui-core --all-targets --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-ui-core -p cad-app --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && node --test test/mechanical-hole.test.ts)
(cd apps/desktop-ui && npm test)
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-i18n.py
```

以上命令在本 lane 全部 NOT RUN；结果以主控实际输出为准（本 lane 未运行 cargo test/build/check、
npm、tsc、截图或其它门禁）。

## 变更文件

- `crates/cad-app/src/app_hole.rs`（语法/诊断/commit 扩展；887 行）
- `crates/cad-app/src/app_hole/thread.rs`（新增：校验 + 构造圆实体；119 行）
- `crates/cad-app/src/command_payload/payload_extra/hole.rs`（`HoleInput.thread_nominal`；78 行）
- `crates/cad-app/src/tests/drawing/hole_thread.rs`（新增；注册于 `tests/drawing/mod.rs`）
- `crates/cad-app/src/tests/drawing/hole_fake_modeler.rs`（新增：把 `HoleCall` +
  `FakeHoleModeler` + `SHIFTED_SHELL` 从恰好 1000 行的 `hole.rs` 抽出，使其中的
  `HoleInput` 字面量可逐字段写出 `thread_nominal: None` 而不越过 1000 行上限；`hole.rs`
  `pub(crate) use` 复导出，既有 `hole_point.rs`/`hole_face.rs` 导入路径不变）
- `crates/cad-app/src/tests/drawing/hole.rs`、`hole_face.rs`、`hole_point.rs`（既有
  `HoleInput` 字面量补 `thread_nominal: None`；断言未放宽；`hole.rs` 现 916 行）
- `crates/cad-ui-core/src/session/commands/hole_grammar.rs`（语法扩展；370 行）
- `crates/cad-ui-core/src/session/drawing_arguments/hole_argument.rs`（文档更新）
- `crates/cad-ui-core/src/session/tests/tests_commands/hole_thread_arguments.rs`（新增；注册于
  `tests_commands.rs`）
- `crates/cad-ui-core/src/session/tests/tests_commands/hole_arguments.rs`（字面量补字段）
- `crates/cad-ui-core/i18n/zh-CN.json`、`en.json`（`hole.thread_*` 与 hint 说明）
- `apps/desktop-ui/src/domains/mechanical/hole.ts`（`thread` 参数与本地校验；114 行）
- `apps/desktop-ui/src/domains/mechanical/HolePanel.tsx`（thread 输入与错误键；248 行）
- `apps/desktop-ui/src/commands/argument-hole-grammar.ts`（新增；56 行）
- `apps/desktop-ui/src/commands/argument-commands.ts`（HOLE 行委托新语法模块；956 行）
- `apps/desktop-ui/test/mechanical-hole.test.ts`（THREAD 构建/解析/面板/i18n 断言）
- `docs/validation-mechanical-ui-r117-holethread.md`（本文件）

## 边界与风险点

1. **装饰圆不是真实螺纹**：无螺旋牙型/螺距/小径圆；不增加实体材料、不影响质量属性/干涉；
   只是孔口顶面的大径构造圆（SolidWorks 风格 cosmetic thread 的简化记号）。
2. **FACE 形式圆心/平面**：圆固定在世界 XY 平面（`normal = +Z`），圆心取所选平面面的面积
   形心 `centroid`（含其 `z`）。对侧面/斜面的孔，装饰圆不随面法向旋转，仍是顶面投影意义上的
   XY 圆——这是本切片按“孔口顶面平面”定义的显式边界；测试只钉住顶面情形。
3. **`nominal > 主孔直径` 仅比较主孔**：CBORE/CSINK 大口不参与；因此装饰圆半径可能小于
   沉孔/锥口半径（测试已钉住该行为）。若将来要求大于最大刀具直径，需要新规则。
4. **`THREAD` 位置固定**：必须位于末尾（`CBORE`/`CSINK` 之后）；写在前面拒绝
   `hole.invalid_payload`。大写/小写关键字均接受；`nominal` 不接受指数写法（沿用
   `parse_signed_decimal` 与 TS `isPositiveDecimal` 一致）。
5. **层 0 写入**：构造圆固定写入 `LayerId(0)`；若文档层 0 被锁定，整个事务（含体切削）会被
   事务锁定规则拒绝、零写入（未额外放宽锁定）。与既有 HOLE 目标体层的选择无关，是显式约定。
6. **构造圆 id/draw_order**：id 取自 `allocate_entity_id()`（单调递增）；`draw_order` 为模型
   空间最大 + 1；测试只断言 `> BODY`，未钉死具体数值以免与其它 lane 的实体顺序耦合。
7. **`hole.applied` 文本未改**：为避免破坏既有断言，新增独立 `hole.thread` 诊断；
   `outcome.objects` 在无 `THREAD` 时仍只有体 id，有 `THREAD` 时为 `[体, 圆]`。
8. **未验证运行事实**：所有编译/测试/前端/i18n 门禁均由主控执行；本 lane 不能声称任何
   测试通过或 UI 运行正常。若主控运行失败，优先检查：`HoleInput` 是否有遗漏构造点、
   `hole_grammar.rs` 的切片模式匹配与 `parse_values` 参数数量、`app_hole.rs` 的 commit patch
   形态、以及 `argument-commands.ts` 中 `isHoleArgument` 导入与既有 `ARGUMENT_COMMANDS`
   键序测试（`zoom-argument.test.ts` 的键列表未变）。
