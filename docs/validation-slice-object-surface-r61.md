# Round 61 · SLICE `Object` / `Surface` 切割平面（lane `slice-object-surface`）验证记录

> 工作树 `/home/zenglanmu/sources/rust/yacr-worktrees/r61-slice-object-surface`，分支 `r61/slice-object-surface`，基线 `main fa0df1913`。
> **本轮只允许静态门禁与 rustfmt**：`cargo test` / `cargo check` / `cargo clippy` / `npm test` / `npm run build` **全部 NOT RUN**（由主控合并后统一运行）。下文列出的测试已写好，但未执行。

## 1. 交互与语法

`SLICE` 命令、选择门槛（恰一个精确闭合实体）、R58 三点默认捕获与 R60 的
`3points`/`XY`/`YZ`/`ZX`/`Zaxis`/`View` 路径**逐字不变**。第 61 轮把 R60 仍拒绝的
`Object` 与 `Surface` 两个官方选项接通：

| 键入（大小写不敏感，官方单字母别名） | 选项 | 捕获 | 平面构造 |
|---|---|---|---|
| `O` / `OBJECT` | `object` | 1 个实体拾取 | 拾取一个整实体平面 2D 对象：`CIRCLE`/`ARC`/`ELLIPSE` 取其圆心与法向；`POLYLINE`（开/闭皆可）要求至少 3 个有限顶点、不全共线、**全部顶点共面**，取首顶点与首个非共线三点叉积为法向 |
| `S` / `SURFACE` | `surface` | 1 个实体拾取 | 拾取一个精确 `Body3d` 的平面 B-rep 面子元素（`brep:face:<shell>/<face>`，`BrepSurface::Plane`）；原点与（`face.reversed` 取反后的）外法向经 `BrepPlacement` 映射到世界空间并归一化，与 `WALLBYFACE`/`HOLE FACE`/`resolve_mate_ref` 同一约定 |

选项仍在**第一个平面点/拾取之前**经既有 `cad_tool_option` 键入通道选择；`set_slice_plane`
拒绝非 SLICE 捕获与已捕获点/拾取（`slice.option`），**不再**产生 `slice.option_unsupported`。
`Object`/`Surface` 的捕获计划是 1 个实体拾取（`DrawTool::remaining()` 1 → 0、`is_ready`
需要 `picks.len() >= 1` 与已选实体），拾取由宿主在 `capture_tool_pick` 中用同一
`slice_plane_pick_frame` 预校验（错对象按名拒绝且捕获保持待拾取），确认时
`create_intent` 再对 live 文档解析一次（拾取后实体被删/换也会拒绝）。

## 2. 实现路径（不新增命令/载荷/ToolParameter/DrawToolKind）

1. `crates/cad-app/src/slice_plane_pick.rs`（新增 422 行，`lib.rs` 注册并导出
   `slice_plane_pick_frame`）
   - `slice_plane_pick_frame(drawing, document, plane, pick) -> CadResult<(Point3, Point3)>`：
     公共引用校验（`slice.pick_foreign_document`、`slice.pick_not_addressable`、
     `slice.pick_missing`）后分派 `object_plane` / `surface_plane`，只读几何、零写入。
   - `object_plane`：`Circle`/`Arc`（半径须有限 > 0）/`Ellipse` 取 `(center, normalize(normal))`；
     `Polyline` 取首顶点 + 首个非共线三点叉积，全部顶点到平面距离须
     ≤ `1e-9 * (1 + 最大顶点距)`，否则 `slice.object_not_coplanar`；`Line` →
     `slice.object_no_plane`；顶点 <3 或全共线 → `slice.object_no_plane`；非有限几何/零法向 →
     `slice.object_degenerate`；带子元素 → `slice.object_selection`；其它几何 →
     `slice.object_unsupported`（消息点名几何种类）。
   - `surface_plane`：要求 `sub_element` 存在且键为 `brep:face:<shell>/<face>`（`shell`/`face`
     须可解析为 `u32`）；实体须为 `Body3d` 且有精确 B-Rep；shell/face 必须存在；面必须为
     `BrepSurface::Plane`；`BrepPlacement` 映射 `origin` 与 `reversed` 取反后的 `normal`；
     `brep.placement` 为 `None` 视为恒等。错误码见 §3。
2. `crates/cad-app/src/draw_tool/kind/slice_plane.rs`
   - `SlicePlane` 的 `Object`/`Surface` 从「识别但未支持」改为真实选项；删除
     `is_supported_capture()`，新增 `takes_pick()`；`point_count()` 对两者仍为 0（不取自由点）。
   - `slice_plane_points(plane, points, view_forward)` 保持 R60 的 `3points`/`XY`/`YZ`/`ZX`/
     `Zaxis`/`View` 逐字行为；对 `Object`/`Surface` 改按 `slice.plane` 拒绝（它们没有点输入）。
   - 新增 `slice_plane_pick_points(plane, origin, normal) -> CadResult<[Point3; 3]>`：把拾取面
     解析出的平面规范化为与 R58 命令相同的三点（`origin`、`origin+u`、`origin+w`，`u×w=normal`）；
     拒绝非 `Object`/`Surface`（`slice.plane`）与非有限/零法向（`slice.plane_degenerate`）。
3. `crates/cad-app/src/draw_tool/{draw_tool.rs,capture.rs,intent.rs,intent_points.rs}`
   - `set_slice_plane` 接受全部 8 个官方选项；`points` 或 `picks` 已存在后在选项切换 →
     `slice.option`。
   - `capture_plan`：SLICE 且 `slice_plane.takes_pick()` 时返回「1 点 + 1 拾取、无开放端」；
     拾取前 pending step = `Pick`、拾取后 = `Point`（ready）。`push_point` 的 `captures_picks`
     把该路径计入，因此拾取后再单击按 `draw kind 'slice' is ready; press Enter to confirm` 拒绝，
     不会把自由点当拾取。
   - `intent_points`：`SlicePlane::ThreePoints` 仍产出 `DrawIntent::Slice`；点选项仍产出
     `DrawIntent::SlicePlane { plane, points }`；`Object`/`Surface` 产出新变体
     `DrawIntent::SlicePick { plane, pick }`（`pick` 为捕获时解析的 `SelectionRef`）。
   - `DrawPreview::point_target` 对 `Object`/`Surface` 报 1（捕获步数），`XY`/`YZ`/`ZX`/`View`
     仍报 1、`Zaxis` 仍报 2、默认 `3points` 仍为 `None`。
4. `crates/cad-app/src/host/{create_intent.rs,draw_intent_map.rs,draw_pick.rs}`
   - `draw_intent_map` 把 `SlicePick` 归入 `IntentGroup::Create`。
   - `create_intent_payload`：`SlicePick` → `slice_plane_pick_frame`（对 live 文档）→
     `slice_plane_pick_points` → `ExtendedCommandId::Slice` +
     `CommandPayload::Points([p1, p2, p3])`；没有文档 → `slice.pick_no_document`。
   - `capture_tool_pick`：SLICE 的 `Object`/`Surface` 拾取在消费捕获步之前调用同一解析器；
     非法对象按名拒绝，捕获状态不变。
   - `interference_slice.rs`（命令层）**未改**：半空间大盒 + 精确 `Intersect`、`slice.*` 拒绝、
     属性沿用、一条事务/一步撤销/redo 全部是 R58 原路径。
5. `crates/cad-app/src/session_state/draw_slice_plane.rs`：`draw_slice_plane()` 返回所有非默认
   选项（含 `object`/`surface`），因此拾取前后 `cad_status.tool.slicePlane` 都投影
   `"object"`/`"surface"`；`apply_slice_plane_option` 不再过滤 `Object`/`Surface`。
6. `crates/cad-ui-core`：`status/tool.rs`/`status/cad_camera.rs`/`tool_input.rs`/`wire_types.rs`
   仅文档同步（wire 类型 `ToolInputRequest::SlicePlane(cad_app::SlicePlane)` 本来就能携带两者，
   `wire::tool_option` 的 `Object`/`Surface` 解析在 R60 已有）；`tests_slice_options.rs` 把 R60
   的「识别但拒绝」用例改为接受并投影、且键入自由点被拒。
7. 前端（`apps/desktop-ui`）：
   - `commands/tool-input.ts`：`O`/`Object`/`S`/`Surface` 关键字在 R60 已映射（本轮只改注释）。
   - `cad/cad-status-types.ts`：`CadSlicePlane` 增加 `'object' | 'surface'`。
   - `cad/tool-prompt-shape.ts`：`captureShapeSteps` 为 `object` 返回
     `[tool.prompt.slice.pick_object]`、为 `surface` 返回 `[tool.prompt.slice.pick_surface]`；
     拾取后（`points` 计为 1）走既有 `TOOL_READY_PROMPTS['draw.slice']` = `tool.prompt.slice.ready`；
     `XY`/`YZ`/`ZX`/`View`/`Zaxis` 与默认三点清单逐字不变。
   - i18n：`crates/cad-ui-core/i18n/en.json` 与 `zh-CN.json` 各新增
     `tool.prompt.slice.pick_object`、`tool.prompt.slice.pick_surface`（**11545 → 11547**），并
     只改 `draw.kind.slice.hint` 的值以列出 `Object`/`Surface` 及其规则；
     44 个 `apps/desktop-ui/test/*.ts` 的键数断言同步 `11545 → 11547`（`grep -rl` 确认 44 文件）。

## 3. 诊断/拒绝码

| 码 | 触发 | 零写入 |
|---|---|---|
| `slice.option` | 非 SLICE 捕获；已捕获点/拾取后再选选项 | 是（捕获不变） |
| `slice.pick_foreign_document` | 拾取引用在另一文档 | 是 |
| `slice.pick_not_addressable` | 拾取引用是块成员（`instance` 非空） | 是 |
| `slice.pick_missing` | 拾取实体已不存在 | 是 |
| `slice.object_selection` | `Object` 拾取带子元素（面/边键），须为整实体 | 是 |
| `slice.object_no_plane` | `Line` 单线；`Polyline` 顶点 <3 或全部共线 | 是 |
| `slice.object_not_coplanar` | `Polyline` 有顶点离开首组非共线三点的平面（`1e-9*(1+extent)` 外） | 是 |
| `slice.object_degenerate` | 圆/弧半径非有限或 ≤0；圆心/顶点非有限；零法向 | 是 |
| `slice.object_unsupported` | `SPLINE`/`POINT`/`MESH`/`INSERT`/`TEXT`/`BODY`/`HATCH`/`DIMENSION` 等其它几何 | 是 |
| `slice.surface_no_face` | 拾取解析到整实体、没有面面子元素（无面拾取协议） | 是 |
| `slice.surface_not_face` | 键不是 `brep:face:`（mesh 面键/边键）；实体不是 `Body3d`；shell 或 face 不存在 | 是 |
| `slice.surface_invalid_key` | 键不符合 `brep:face:<u32>/<u32>`（缺斜杠或非数字 id） | 是 |
| `slice.surface_no_exact` | body 无精确 B-Rep（`BodyExact::Unavailable`） | 是 |
| `slice.surface_not_planar` | 目标面不是 `BrepSurface::Plane`（柱面/锥面/球面/环面/NURBS/Unsupported） | 是 |
| `slice.surface_degenerate` | 面法向不可归一化；映射后原点非有限 | 是 |
| `slice.plane` | `slice_plane_points` 收到 `Object`/`Surface`；`slice_plane_pick_points` 收到点选项；`slice_plane_pick_frame` 收到非拾取选项 | 是（宿主确认前拒绝） |
| `slice.plane_degenerate` | 拾取平面规范化时 origin/normal 非有限或零法向 | 是（无命令产生） |
| `slice.plane_no_intersection` / `slice.kernel_*` / `slice.not_body` / `slice.not_closed` / `slice.no_exact` / `slice.selection` 等 | 复用 R58 命令拒绝（拾取平面最终仍走同一命令） | 是 |

`slice.option_unsupported` 的代码本身仍保留在代码库的历史字符串/其它命令中（本轮未删除该词），
但 `Object`/`Surface` 的所有路径不再产生它；`SlicePlane::Object`/`Surface` 从 `slice_plane_points`
得到的是 `slice.plane`。旧 R60 测试中断言 `slice.option_unsupported` 的 `Object`/`Surface`
用例已同步改为接受/新拒绝语义。

## 4. 测试（已写，**均 NOT RUN**）

`cad-app`（lib tests，合成 `SliceModeler`，与 R58 契约同一假模型器）：
- 新模块 `crates/cad-app/src/tests/drawing/slice_object_surface.rs`（6 项；`tests/drawing/mod.rs` 注册）：
  - `slice_surface_top_face_splits_the_box_with_attributes_and_undo_redo`：盒（id 10）的
    `brep:face:0/1`（+Z 顶面）解析为 `(0,0,1)/+Z`，规范三点等于 `XY` 选项；SLICE 后 2 个新
    `AcDb3dSolid`、层沿用、2×`slice.applied`、一步 undo 还原源、redo 再切。
  - `slice_surface_maps_the_face_plane_through_the_body_placement`：`BrepPlacement`
    `translation=(5,0,0)` 把顶面原点映射到 `(5,0,1)`、法向仍 `+Z`。
  - `slice_surface_rejects_non_planar_missing_and_non_face_picks_without_writing`：柱面面
    `slice.surface_not_planar`、无精确 B-Rep `slice.surface_no_exact`、整实体
    `slice.surface_no_face`、`mesh:face:0/0`/缺 face/缺 shell `slice.surface_not_face`、畸形键
    `slice.surface_invalid_key`、缺实体 `slice.pick_missing`；revision/undo/solid 不变。
  - `slice_object_circle_ellipse_and_polylines_split_like_xy_and_zaxis`：圆、椭圆、弧、闭合多段线、
    开放多段线（全部 z=1）各解析为 `(0,0,1)/+Z`，规范三点等于 `XY` 与 `Zaxis` 选项；SLICE
    各切两块、属性沿用、一步 undo/redo。
  - `slice_object_rejects_line_collinear_non_coplanar_and_unsupported_picks_without_writing`：
    LINE/共线多段线/2 顶点多段线 `slice.object_no_plane`，非共面多段线
    `slice.object_not_coplanar`，POINT `slice.object_unsupported`，零法向/零半径圆
    `slice.object_degenerate`，带面键 `slice.object_selection`，缺实体/跨文档/块成员
    `slice.pick_missing`/`slice.pick_foreign_document`/`slice.pick_not_addressable`；零写入。
  - `slice_object_and_surface_canonical_planes_match_three_points_and_zaxis`：同平面（z=1, +Z）的
    旧三点、`XY`、`Zaxis`、`Surface`、`Object` 五次切分的 objects/诊断/末态逐项相等。
- `draw_tool::tests::slice_plane`（追加 2 项、改 3 处旧断言）：
  `slice_pick_options_take_one_entity_pick_and_produce_the_pick_intent`（`remaining` 1→0、
  无拾取 `intent()` 按 `needs 1 resolved entity pick(s)` 拒绝、自由点被拒、1 次 `push_pick`
  后 ready、intent = `DrawIntent::SlicePick { plane, pick }`、再点按 ready 拒绝、拾取后不能换
  选项）、`slice_pick_points_canonicalise_the_resolved_plane_into_three_points`（+Z/-Z/+X/斜
  法向、单位平面基、`+Z` 与 `XY` 规范点全等、点选项被 `slice.plane` 拒绝、非有限/零法向
  `slice.plane_degenerate`）；`slice_plane_option_refusals_are_named_and_leave_the_capture_untouched`
  的 Object/Surface 行改为接受；`slice_plane_points_refuse_degenerate_planes_and_unsupported_options`
  的 Object/Surface 行改为 `slice.plane`；`slice_plane_keys_round_trip...` 的
  `is_supported_capture` 断言改为 `takes_pick`/`point_count`。
- `host::tests::slice_plane`（追加 2 项）：`slice_pick_object_intents_resolve_the_demo_circle_and_polyline_planes`
  （demo 实体 5=圆 `(2000,1500,0)`、6=多段线 `(500,500,0)` 的 `SlicePick` 规范化成
  `Points([origin, ...])`、法向 +Z）、`slice_pick_intents_refuse_bad_picks_by_name_before_a_command_exists`
  （LINE、面键给 Object、整实体给 Surface、非实体 brep:face 键、缺实体、跨文档、块成员、非拾取
  选项 8 个具名拒绝）。

`cad-ui-core`（lib tests）：
- `tests_slice_options`：原 2 项形变——`slice_plane_option_changes_the_live_arity_and_projects_on_the_status`
  的投影键列表仍只列点选项（Object/Surface 在第二项覆盖），
  `slice_plane_option_refusals_are_named_and_leave_the_tool_untouched` 的 Object/Surface 拒绝改为
  「接受、投影 `object`/`surface`、`points` 0、`ready` false、键入自由点被
  `captures entity picks, not free points` 拒绝且状态不变」。
- `tests_wire::queues::cad_tool_option_slice_keywords_queue_a_slice_plane_request`：既有
  `Object`/`Surface` 入队断言保持。

前端（`node --test`，**NOT RUN**）：
- `test/slice-interfere-ui.test.ts`：`SLICE plane options name their own capture steps by reusing
  the existing prompts` 追加 `object`/`surface` 的 pick 提示 → ready；catalog 测试的键列表加两个
  新键并断言双语内容/`draw.kind.slice.hint` 含 `Object or Surface`；`TOOL_STEP_PROMPTS['draw.slice']`
  三点清单不变。
- `test/tool-input.test.ts` 既有 `O`/`Object`/`S`/`Surface` 映射用例保持。
- 44 个 `apps/desktop-ui/test/*.ts` 的目录键数断言由 11545 同步为 11547。

未改的既有断言：R58 交互/命令测试、R60 `XY`/`YZ`/`ZX`/`Zaxis`/`View` 规范点与拒绝测试、
`required_points`（Slice 静态 arity=3）、`i18n` 占位符/键集合契约、`ARGUMENT_COMMANDS`、
command table、refusal 表、ToolParameter/DrawToolKind 计数。

## 5. 已运行的静态门禁（本工作树）

- `rustfmt --edition 2021 --config skip_children=true` 对全部改动的 `.rs` 通过（语法解析通过；未运行 `cargo fmt --all -- --check`）。
- `python3 scripts/check-file-size.py` → OK（9385 个代码文件，上限 1000 行；本轮新/改最大
  `tests/drawing/slice_object_surface.rs` 506 行、`slice_plane_pick.rs` 422 行）。
- `python3 scripts/check-i18n.py` → OK：**11547 keys**、2 个 catalog、键/占位符一致、Rust+React
  静态键引用可解析、无硬编码 CJK 违规。
- `python3 scripts/check-file-naming.py` → OK。
- `python3 scripts/check-architecture.py` → OK（42 packages、acyclic、core 边界不变）。
- `python3 scripts/check-command-docs.py` → OK：0 mismatches（未改命令表）。

**未运行**：`cargo test` / `cargo check` / `cargo clippy` / `cargo fmt --all -- --check` /
`npm test` / `npm run build`。上述 Rust/TS 测试均为**已编写未执行**，类型/行为风险由主控合并后验证。

## 6. 边界与未验证（诚实清单）

- **Object 支持子集**：只支持 `CIRCLE`、`ARC`、`ELLIPSE` 与开/闭 `POLYLINE`。官方还列出的
  `SPLINE`/椭圆弧等**未实现**，按 `slice.object_unsupported` 具名拒绝；`LINE` 单线无唯一平面，
  按 `slice.object_no_plane` 拒绝。多段线的 `bulges`/`width` 不参与平面判定（只读顶点），
  因此有凸度的平面多段线按其顶点平面切成平面，弧段凸出部分不影响切割平面方向。
- **Surface 支持子集**：只支持 `Body3d` 精确 B-Rep 的 `BrepSurface::Plane` 面。曲面
  （柱/锥/球/环/NURBS/Unsupported）按 `slice.surface_not_planar` 拒绝；`mesh:face:` 键、无精确
  B-Rep 的 body、非 `brep:face:` 键按 `slice.surface_*` 拒绝；不近似曲面切线平面。
  面的平面原点取 `BrepSurface::Plane.origin`（B-rep 记录的面参考点，不保证在修剪边界内，
  但在该平面上）；放置按 `BrepPlacement` 映射，`reversed` 取反，方向符号只影响哪半叫
  positive，不影响两半的几何并集。
- **拾取协议**：`Surface` 依赖既有拾取路径返回 `brep:face:<shell>/<face>` 子元素（
  精确 B-Rep 的显示缓存 `face_sources`）；若某 body 的显示缓存没有面映射，拾取只给出整实体
  → `slice.surface_no_face`（不猜测面）。`Object` 依赖整实体拾取；块成员（`instance` 非空）
  一律拒绝（`slice.pick_not_addressable`），不解析块内对象。
- **未选/无拾取**：没有 `DrawIntent::SlicePick` 对应的拾取时 `DrawTool::intent()` 按
  `needs 1 resolved entity pick(s)` 拒绝，不产出命令；命令层仍需恰一个选中实体（R58
  `slice.selection`）；`Object`/`Surface` 不改变选择集（拾取只进捕获态，不是选择）。
- **拾取时机**：选项须在首点/首拾取前键入；拾取后再键入选项 → `slice.option`（捕获保留）。
  选项随捕获取消/确认丢弃，不持久化、不进 `ToolParameter`、`MULTIPLE` 下一次回到默认
  `3points`（未加跨重复保留）。
- **载体**：新选项键入走既有 `cad_tool_option`/typed tool-input lane；当前只有 Linux 宿主 tick
  与 Web direct sink 消费 `cad_tool_inputs`，Windows/macOS/Android/iOS 的 typed tool input
  仍为既有边界 → 这些载体上的 `Object`/`Surface` 键入与拾取运行时 **NOT VERIFIED**；Web 只读
  查看器不提供编辑路径。`Object`/`Surface` 的拾取发生在 canvas 交互层（既有拾取），本 lane
  只改捕获/意图/命令边界与前端提示，未在真实 GPU/指针环境运行。
- **内核证据**：本轮 `cad-app` 契约使用合成 `SliceModeler`（与 R58 同一假模型器），只验证
  平面解析、规范化、命令路由、事务/undo/redo/拒绝/属性沿用；真实 `solidcore` 对“由面平面
  切分”的调用与体积和仍走既有 `interference_slice.rs` 的同一半空间+`Intersect` 路径，但
  本轮**未运行** `cargo test`，真实内核结果 **NOT RUN**。
- **i18n 计数**：本 lane 新增 2 键使目录 11545→11547，并同步 44 个测试文件；若合并时其它
  lane 也改 i18n，主控需以合并后的总数为准重算并复查所有计数断言与 `check-i18n.py`。
- **未改** `ARGUMENT_COMMANDS`、命令表、refusal 表、`ToolParameter`、`DrawToolKind`、`.ymodel`
  minor、`Cargo.toml`/`Cargo.lock`、依赖。

## 7. 主控合并注意点

- **计数**：i18n **11545 → 11547**（+2 键，44 个 UI 计数文件已同步）；`ToolParameter` 不变、
  `DrawToolKind` 不变、`ARGUMENT_COMMANDS`/command table/refusal 表不变。`hpgaptol` lane 本轮
  无冲突（若合并到带其它 +N 的基线，请以总数为准重跑 44 个断言与 `check-i18n.py`）。
- **新公开 API**：`cad_app::slice_plane_pick_frame`、`cad_app::slice_plane_pick_points`、
  `SlicePlane::takes_pick`；删除 `SlicePlane::is_supported_capture`（仓库内调用点已全部更新，
  外部若引用需改）。
- **DrawIntent**：新增 `DrawIntent::SlicePick { plane, pick }`；`intent_group` 已加
  `SlicePick{..}`（Create）；`create_intent_payload` 已加臂；`draw_intent_edit`/
  `draw_intent_annotate` 的 `_ =>` 兜底未改。合并时若其它 lane 也新增 `DrawIntent` 变体，
  检查 `host/draw_intent_map.rs` 的 `intent_group` 穷尽匹配。
- **文件冲突面**：`crates/cad-app/src/draw_tool/{draw_tool.rs,capture.rs,intent.rs,intent_points.rs,kind/slice_plane.rs,kind.rs,mod.rs,kind/definition.rs}`、
  `crates/cad-app/src/host/{create_intent.rs,draw_intent_map.rs,draw_pick.rs,demo_document.rs}`、
  `crates/cad-app/src/session_state/draw_slice_plane.rs`、`crates/cad-app/src/lib.rs`、
  `crates/cad-app/src/slice_plane_pick.rs`（新）、`crates/cad-app/src/tests/drawing/{interfere_slice.rs,slice_object_surface.rs,mod.rs}`、
  `crates/cad-app/src/draw_tool/tests/slice_plane.rs`、`crates/cad-app/src/host/tests/slice_plane.rs`、
  `crates/cad-ui-core/i18n/{en,zh-CN}.json`、`crates/cad-ui-core/src/session/{status/tool.rs,status/cad_camera.rs,tool_input.rs,wire_types.rs,tests/tests_slice_options.rs}`、
  `apps/desktop-ui/src/cad/{tool-prompt-shape.ts,cad-status-types.ts}`、`apps/desktop-ui/src/commands/tool-input.ts`、
  `apps/desktop-ui/test/slice-interfere-ui.test.ts` 与 44 个计数测试文件、docs。
- **待主控验证命令建议**（本轮 NOT RUN）：
  `cargo test -p cad-app --lib slice_plane`、`cargo test -p cad-app --lib slice_object_surface`、
  `cargo test -p cad-app --lib interfere_slice`、`cargo test -p cad-ui-core --lib slice_options`、
  `cargo test -p cad-ui-core --lib cad_tool_option_slice`、
  `node --test apps/desktop-ui/test/slice-interfere-ui.test.ts apps/desktop-ui/test/tool-input.test.ts`、
  `cargo fmt --all -- --check`、`cargo clippy --workspace ... -D warnings`、`npm test`、`npm run build`。
  重点看：`DrawIntent::SlicePick` 的新增是否被遗漏的穷尽 match；`DrawTool::capture_plan` 的
  `Pick`/`Point` 步切换在真实点击路径（`arms.rs` 的 `CapturePoint` 通用分支经 `world_point`
  再投影回去拾取）是否如预期命中面/对象；`cad_status.tool.slicePlane` 在 `object`/`surface`
  拾取前后均为 `Some` 是否与前端步骤清单一致；i18n 计数与 44 个断言。
