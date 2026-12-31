# Round 60 · SLICE 切割平面选项（lane `slice-options`）验证记录

> 工作树 `/home/zenglanmu/sources/rust/yacr-worktrees/r60-slice-options`，分支 `r60/slice-options`，基线 `main 2ac9a40e1`。
> **本轮只允许静态门禁与 rustfmt**：`cargo test` / `cargo check` / `cargo clippy` / `npm test` / `npm run build` **全部 NOT RUN**（由主控合并后统一运行）。下文列出的测试已写好，但未执行。

## 1. 交互与语法

`SLICE` 本身不变；默认（不输入任何选项关键字）仍是 R58 三点捕获，`DrawTool` 产出 `DrawIntent::Slice { first, second, third }`、宿主产出 `CommandPayload::Points([p1, p2, p3])`、命令/诊断/事务/undo 全部原样。

在 **第一个平面点之前**（选中实体阶段或选完实体之后均可），通过既有 `cad_tool_option` 键入通道（命令行输入关键字）选择切割平面方式：

| 键入（大小写不敏感，可用官方单字母别名） | 选项 | 捕获点数 | 平面构造 |
|---|---|---|---|
| `3` / `3P` / `3POINTS` | `3points`（默认，可切回） | 3 | 原三点平面（不共线） |
| `XY` | `xy` | 1 | 过所拾取一点、法向 `+Z` 的世界轴平行平面；该点 `z` 坐标即 offset |
| `YZ` | `yz` | 1 | 过所拾取一点、法向 `+X`；该点 `x` 坐标即 offset |
| `ZX` | `zx` | 1 | 过所拾取一点、法向 `+Y`；该点 `y` 坐标即 offset |
| `Z` / `ZAXIS` | `zaxis` | 2 | 第一点=平面基点，第二点=轴（法向）上一点；法向 = normalize(第二点−第一点)（方向保留） |
| `V` / `VIEW` | `view` | 1 | 过所拾取一点、平行于当前视口的视平面；法向 = 当前视口相机前向（`target − eye`，确认时解析） |
| `O` / `OBJECT` | `object` | — | **识别但未实现**：`slice.option_unsupported` |
| `S` / `SURFACE` | `surface` | — | **识别但未实现**：`slice.option_unsupported` |

点仍可用既有拾取或键入坐标：`XY`/`YZ`/`ZX`/`View` 只拾取/键入一点（例如 `0,0,5`），`Zaxis` 键入两点（第二点默认相对基点，`#x,y,z` 为绝对坐标——沿用既有 typed tool point 语义）。选项不是会话参数：不进入 `ToolParameter`（72 项不变），不持久化，取消/确认随捕获丢弃；`cad_tool_option` 不发事务/不改文档/不记 undo。

## 2. 实现路径（不新增命令/载荷变体）

1. `crates/cad-app/src/draw_tool/kind/slice_plane.rs`（新增 290 行）
   - `SlicePlane`：`ThreePoints/Xy/Yz/Zx/ZAxis/View/Object/Surface`，`key()`/`from_key()`（含别名）/`point_count()`/`is_default()`/`is_supported_capture()`。
   - `slice_plane_points(plane, points, view_forward) -> CadResult<[Point3; 3]>`：把受支持选项规范化为 R58 命令消费的三个平面点；第一点恒为捕获的平面点（命令用它作法向原点算大盒半径）；构造基底使三点法向恰为选项法向（`XY→+Z`、`YZ→+X`、`ZX→+Y`、`Zaxis→差向量`、`View→视向前向`）。
2. `DrawTool`（`draw_tool/draw_tool.rs`、`capture.rs`、`intent.rs`、`intent_points.rs`）
   - 新增捕获态字段 `slice_plane: SlicePlane`（默认 `ThreePoints`）、`set_slice_plane`、`slice_plane()`。
   - `capture_arity`：SLICE 使用 `slice_plane.point_count()`（3/1/2/1），忽略 `point_target`，因此会话参数变化不会把选项覆盖回 3 点。
   - `set_slice_plane` 拒绝：非 SLICE 捕获、已捕获首点之后 → `slice.option`；`Object`/`Surface` → `slice.option_unsupported`；拒绝不改任何状态。
   - `intent_points.rs`：默认模式仍产出 `DrawIntent::Slice { first, second, third }`；非默认产出新变体 `DrawIntent::SlicePlane { plane, points }`。
3. 宿主 `host/create_intent.rs`：`DrawIntent::SlicePlane` → `slice_plane_points(...)` → `CommandId::Extended(ExtendedCommandId::Slice)` + `CommandPayload::Points([p1, p2, p3])`；`View` 由 `HostController` 读取 `application.workspace.viewports[self.viewport_id].camera.view_basis().forward`（确认时当前视口）。`host/draw_intent_map.rs` 把 `SlicePlane{..}` 归入 `IntentGroup::Create`。**`interference_slice.rs`（命令层）与 `CommandPayload` 未改**：半空间大盒 + 精确 `Intersect`、`slice.plane_no_intersection` 等拒绝、属性沿用、一条事务/一步撤销/redo 逐字复用。
4. `SessionState::apply_slice_plane_option`（`session_state/draw_slice_plane.rs`，新增 61 行）：仅 `draw.slice` 捕获接受；成功后 bump tool generation 使预览/状态立刻反映新步数；`draw_slice_plane()` 只返回非默认受支持选项。
5. 通道/状态（`cad-ui-core`）：
   - `wire_types::ToolInputRequest::SlicePlane(cad_app::SlicePlane)`；`wire::tool_option` 增解析（`close`/`undo` 保持，未知选项仍 `tool.option_unknown`，错误文案列出新关键字）；`CadSession::apply_slice_plane_option`。
   - `CadTool` 新增 additive `#[serde(skip_serializing_if = "Option::is_none")] slice_plane: Option<String>`；`status::tool` 仅对 `draw.slice` 投影非默认选项，默认/全部其它工具序列化字节不变。测量分支为 `None`。4 处 `CadTool` 字面量（2 生产 + 2 测试）同步补 `slice_plane: None`。
   - 宿主 tick：`apps/app-linux/src/host/tick/commands.rs` 与 `apps/app-web/src/direct/sink.rs` 的 `ToolInputRequest` match 增加 `SlicePlane(plane)` 臂。Windows/macOS/Android/iOS 的 tick 目前本就不 drain `cad_tool_inputs`（本 lane 未改），因此这些载体上的 typed tool-input 通道仍是既有边界 → 其选项中键入/消费 **NOT VERIFIED**。
6. 前端（`apps/desktop-ui`）：
   - `commands/tool-input.ts`：`ToolInputOption` 联合新增 8 个选项；`toolInputFor` 在 `draw.slice` 活动时把关键字映射到选项通道（不按点数截断，首点之后再键入交给宿主按 `slice.option` 拒绝；坐标仍走 point 通道）。
   - `cad/cad-status-types.ts`：`CadTool.slicePlane?: CadSlicePlane`。
   - `cad/tool-prompt-shape.ts`：`captureShapeSteps` 对 `draw.slice` 按 `slicePlane` 返回复用既有键的步骤清单——`xy`/`yz`/`zx`/`view`：`[first_point]`（1 点后 ready）；`zaxis`：`[first_point, second_point]`（2 点后 ready）；默认/其它：`null` → 原三点清单不变。**未新增 i18n 键**（键数保持 11544），只更新 `draw.kind.slice.hint` 值列出选项与提示。

## 3. 诊断/拒绝码

| 码 | 触发 | 零写入 |
|---|---|---|
| `slice.option` | 非 SLICE 捕获上选选项；首点已捕获后再选选项；无捕获 | 是（捕获不变） |
| `slice.option_unsupported` | `Object`/`Surface`（在选项设置与平面规范化两处都拒绝） | 是 |
| `slice.plane` | 规范化时点数与选项不符（内部/直接调用路径） | 是（宿主确认前拒绝） |
| `slice.plane_degenerate` | `Zaxis` 基点=轴点；平面点非有限；三点共线（默认路径仍由命令报同一码） | 是 |
| `slice.view_unavailable` | `View`：无视口/相机 `view_basis` 失败/视向退化 | 是（无命令产生） |
| `slice.plane_no_intersection` / `slice.kernel_*` / `slice.not_body` 等 | 复用 R58 命令拒绝（选项路径进入同一命令） | 是 |

## 4. 测试（已写，**均 NOT RUN**）

`cad-app`（lib tests）：
- `draw_tool::tests::slice_plane`（新文件 `crates/cad-app/src/draw_tool/tests/slice_plane.rs`，6 项）：
  `slice_three_point_capture_and_intent_are_unchanged`、`slice_plane_options_set_the_capture_arity_and_intent`、`slice_plane_option_refusals_are_named_and_leave_the_capture_untouched`、`slice_plane_points_build_the_axis_aligned_zaxis_and_view_planes`、`slice_plane_points_refuse_degenerate_planes_and_unsupported_options`、`slice_plane_keys_round_trip_and_spell_the_official_option_names`。
- `tests::drawing::interfere_slice`（追加 4 项；合成 `SliceModeler`）：`slice_plane_options_split_the_box_with_two_halves_attributes_and_undo_redo`（XY/YZ/ZX/Zaxis/View 对层 3 的盒各切两块、新 id/层沿用、2×`slice.applied`、一步 undo 还原源/redo 再切）、`slice_xy_option_matches_the_legacy_three_point_split`（同平面 XY 规范化点与旧三点 payload 的 objects/诊断/末态逐项相等）、`slice_option_plane_that_does_not_split_reads_the_same_refusal`（XY 在盒外 → `slice.plane_no_intersection`、revision/undo/实体不变）、`slice_option_degenerate_planes_and_non_bodies_refuse_by_name`（Zaxis 重合/NaN → `slice.plane_degenerate`、View 无视向 → `slice.view_unavailable`、选项平面 + LINE 选择 → `slice.not_body`）。
- `host::tests::slice_plane`（新文件，3 项）：`slice_option_intents_canonicalise_to_the_existing_three_point_payload`（XY/YZ/ZX/Zaxis → 命令 id 与 3 点 payload、首点为捕获点、法向；旧 `DrawIntent::Slice` → 原始三点）、`slice_view_option_uses_the_current_viewport_view_plane`（改视口相机 eye/target 后 View 法向 = 前向）、`slice_option_degenerate_planes_refuse_before_a_command_exists`（Zaxis 重合；eye==target → `slice.view_unavailable`）。

`cad-ui-core`（lib tests）：
- `tests_slice_options`（新文件，2 项）：`slice_plane_option_changes_the_live_arity_and_projects_on_the_status`（默认无字段；XY 一点后第二点 `already has its 1 points`；Zaxis 两点后第三点 `already has its 2 points`；XY/YZ/ZX/Zaxis/View 投影键；切回 `3points` 后字段消失）、`slice_plane_option_refusals_are_named_and_leave_the_tool_untouched`（无捕获/LINE/首点后 → `slice.option`；Object/Surface → `slice.option_unsupported` 且模式/点数不变）。
- `tests_wire::queues::cad_tool_option_slice_keywords_queue_a_slice_plane_request`（`queues.rs` 追加）：`xy`/`YZ`/`Z`/`View`/`3points`/`Object`/`surface` 各入队一个 `SlicePlane`；未知关键字精确旧/新错误文案；`close`/`undo` 仍 Close/Undo。

前端（`node --test`，**NOT RUN**）：
- `test/tool-input.test.ts` 新测试 `SLICE plane options ride the existing option lane with the official keywords`（别名/大小写映射；首点后仍送选项；坐标仍走 point lane；其它工具不接）。
- `test/slice-interfere-ui.test.ts` 新测试 `SLICE plane options name their own capture steps by reusing the existing prompts`（XY/YZ/ZX/View 1 点→ready；Zaxis 0/1/2；默认三点不变；未知字段回退旧清单；选择相仍优先；`TOOL_STEP_PROMPTS['draw.slice']` 不变）。

未新增/未修改的既有断言：R58 交互/命令测试、`draw_tool/tests.rs` 的 `required_points`（Slice=3 静态 arity 不变）、`hatch_pick.rs` 索引断言、`i18n` 计数（仍 11544）、`ToolParameter` 计数（仍 72）、`ARGUMENT_COMMANDS`、command table、refusal 表。

## 5. 已运行的静态门禁（本工作树）

- `python3 scripts/check-file-size.py` → OK（9347 个代码文件，上限 1000 行；改动文件最大 `tests/drawing/interfere_slice.rs` 804、`draw_tool/tests/slice_plane.rs` 317、`kind/slice_plane.rs` 290）。
- `python3 scripts/check-file-naming.py` → OK。
- `python3 scripts/check-i18n.py` → OK：**11544 keys**、2 个 catalog、键/占位符一致、Rust+React 静态键引用可解析、无硬编码 CJK 违规。
- `python3 scripts/check-architecture.py` → OK：42 packages、acyclic、core 边界不变。
- `python3 scripts/check-command-docs.py` → OK：0 mismatches（未改命令表）。
- `rustfmt --edition 2021 --config skip_children=true` 对全部改动的 `.rs` 运行通过（语法解析通过）。

**未运行**：`cargo test`/`cargo check`/`cargo clippy`/`cargo fmt --all -- --check`、`npm test`/`npm run build`。因此上述 Rust/TS 测试均为**已编写未执行**，编译错误/测试失败风险由主控合并后验证。

## 6. 边界与未验证（诚实清单）

- **View 语义**：取当前视口相机 `view_basis().forward`（`target − eye`），在“确认捕获 → intent 转命令”时读取；相机无效或视口缺失按 `slice.view_unavailable` 拒绝，不猜默认方向。`View` 与 `XY`/`YZ`/`ZX` 的法向符号是确定的（前向/正轴），两半创建顺序（positive 半在前）因此确定；穿过实体的平面切成两半的几何/体积集合不受影响（仅对象顺序/哪半叫 positive 依法向）。未做与真实 AutoCAD `View` 在透视/非正交相机下行为差异的核验（仍以相机前向为平面法向）。
- **World 轴选项的 UCS**：`XY`/`YZ`/`ZX` 按官方是**世界轴平行**平面，即使活动 UCS 旋转也按 WCS 轴（点的坐标仍由既有 typed point/UCS 通道映射到世界坐标）；本轮未增加“相对当前 UCS 的平面”行为。
- **Object/Surface**：按预算拒绝并显式建模（`slice.option_unsupported`），未实现选平面对象/面。
- **选项生命周期**：选项属于单次捕获（不持久化、不进 `ToolParameter`）；捕获取消/确认后随捕获丢弃，`MULTIPLE` 重复下一次 SLICE 会回到默认 `3points`（本轮未加跨重复保留）。`3` 单字符别名只在此次捕获尚无点时被前端当选项；已有首点后键入裸 `3` 仍是既有数值输入语义，`3p`/`3points` 仍送宿主并由宿主按 `slice.option` 拒绝。
- **载体**：新选项键入走既有 `cad_tool_option`/typed tool-input lane；当前只有 Linux 宿主 tick 与 Web direct sink 消费 `cad_tool_inputs`（Windows/macOS/Android/iOS 的 tick 本轮未接），这些载体上的选项键入运行时 **NOT VERIFIED**（与既有 typed Close/Undo/坐标同级边界）。Web 只读查看器不提供编辑路径。
- **UI 提示**：为了不新增 i18n 键，`XY`/`YZ`/`ZX`/`View` 复用 `tool.prompt.slice.first_point`，`Zaxis` 复用它和 `second_point`（未显示“Z 轴（法向）”专用文案；选项含义写在 `draw.kind.slice.hint` 和文档中）。若后续要官方专用提示文案，需新增 2 个 i18n 键并同步全部 `11544` 计数断言（与本轮“尽量少加”取舍）。
- **无新 ARGUMENT_COMMANDS / ToolParameter / 命令 ID / CommandPayload 变体 / schema / minor**；未触碰其它 lane 内容。
- 未跑真实 GPU/内核：本轮命令级测试用合成 `SliceModeler`（与 R58 `cad-app` 契约一致）；真实 `solidcore` 体积/切分证据仍以既有 `cad-cli-tools/tests/solid_interfere_slice.rs` 为准（本轮未重跑）。

## 7. 主控合并注意点

- **计数**：i18n 仍 **11544**（本 lane 未增键，只改 `draw.kind.slice.hint` 值）；`ToolParameter` 仍 **72**；`ARGUMENT_COMMANDS`/command table/refusal 表未动。另一 lane `hpgaptol` 的 +1 由主控统一累加。
- **`CadTool` 字段**：新增 additive `slicePlane: Option<String>`，serde `skip_serializing_if none`；两处测试字面量（`cad-ui-core` events 测试、`app-linux` start_maximized 测试）已补 `slice_plane: None`。若其它并行 lane 也改 `CadTool`，合并时保留双方字段并补齐字面量。
- **文件冲突面**：改动集中在 `crates/cad-app`（draw_tool/host/session_state/lib.rs）、`crates/cad-ui-core`（status/tool.rs、status/cad_camera.rs、tool_input.rs、wire/*、tests）、`apps/app-linux`（tick/commands.rs + 1 测试字面量）、`apps/app-web/src/direct/sink.rs`、`apps/desktop-ui`（tool-input.ts、cad-status-types.ts、tool-prompt-shape.ts、2 测试）、docs。未改 `interference_slice.rs`（命令层）、`ARGUMENT_COMMANDS`、ToolParameter 词表/计数文件。
- **待主控验证**：合并后运行 `cargo test -p cad-app --lib slice_plane`、`cargo test -p cad-app --lib interfere_slice`、`cargo test -p cad-ui-core --lib slice_options`、`cargo test -p cad-ui-core --lib cad_tool_option`、`node --test test/tool-input.test.ts test/slice-interfere-ui.test.ts`、`cargo fmt --all -- --check`、`cargo clippy ... -D warnings`、`npm test`、`npm run build`。特别留意：`DrawIntent::SlicePlane` 新增后是否有我未发现的穷尽 `match DrawIntent`（已核对 `host/create_intent.rs`、`host/draw_intent_map.rs`、`session_state/typed_dimensions.rs`）；`CadTool` 字面量是否还有其它 lane 新增处。
