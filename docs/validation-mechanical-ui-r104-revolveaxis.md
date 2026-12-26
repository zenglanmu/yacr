# 第 104 轮机械设计域：`REVOLVE` 支持选中的构造线（中心线）作旋转轴

**全部验证 NOT RUN**（本 lane 只编辑源码、测试与文档，所有构建/测试/门禁由主控统一运行）。
仅对编辑过的 Rust 文件执行过 `rustfmt --edition 2021`
（`app_revolve.rs`、`tests/drawing/revolve.rs`、`tests/drawing/mod.rs`），
未运行 `cargo fmt --all -- --check`、`cargo check`、`cargo test`、`cargo clippy`、
`npm test`、`npx tsc`、任何截图或门禁脚本。

分支：`solidworks/r104-revolveaxis`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r104-revolveaxis`，基于 main `5065b5b1d`，
含第 103 轮全部工作）。

## 范围与证据边界

- `REVOLVE` 仍由宿主预选工具以 `CommandPayload::ProfileRefs(refs)` 启动，无语法、
  命令名、命令 ID、payload 变体、schema 或 `.ymodel` minor 变更。
- 轴来源二选一：
  1. `refs` 中**恰好一条**有效的顶层模型空间构造 `LINE`（`render_attributes.construction
     == true`）：`origin = line.start`，`axis = normalize(line.end − line.start)`；
     此时 `RevolveAxis` 工具参数被**忽略且不校验**；
  2. 没有有效构造 `LINE`：维持旧语义，使用 `RevolveAxis` 工具参数 0/1/2 的世界
     X/Y/Z 轴，`origin = (0,0,0)`；校验顺序与旧代码一致（先于 `profile_from_refs`）。
- 轮廓仍由 `Application::profile_from_refs` 产出（其继续跳过构造实体），因此构造轴
  LINE 不进入 `profile.curves`，轮廓行与构造轴行在成功后保持原样。
- 本轮只做命令层契约；`cad-app` 不链接真实内核，测试使用 `FakeRevolveModeler`
  记录 `SolidOperation::RevolveProfile` 的 `profile/origin/axis/angle`。
  **真实内核是否接受任意原点的轴位置未验证**：`crates/cad-kernel-solidcore/tests/revolve_profile.rs`
  现有用例只使用 `origin=(0,0,0)`、`axis=(1,0,0)`；kernel seam 确实把任意
  `origin/axis` 转发给 `solidcore_ops::revolve`，但本轮没有新增真实内核测试。
  若内核拒绝，命令按其既有 `Unsupported` 映射返回，不伪造成功体。
- **轴穿过轮廓内部不校验**：命令层只检查轴两端点与轮廓平面共面，是否与轮廓相交/
  自交由内核回答；真实行为 NOT VERIFIED。
- 无依赖、无 Cargo patch、无前端逻辑改动；i18n 仅更新 `draw.kind.revolve.hint`
  英文与中文两条文案（键集不变）。

## 轴识别规则（`crates/cad-app/src/app_revolve.rs`）

`Application::revolve_axis_candidates(document, refs)` 扫描 `ProfileRefs`：

对每个 ref 依次要求：

1. `reference.document == command.document`（其它文档 ref 跳过，交由
   `profile_from_refs` 的 `extrude.selection_changed` 拒绝）；
2. `reference.instance.0.is_empty()` 且 `reference.sub_element.is_none()`
   （块实例路径/子元素 ref 跳过，交由 `profile_from_refs` 的
   `extrude.not_addressable` 拒绝）；
3. 同一 `EntityId` 只计一次；
4. 实体存在、`entity.space == SpaceId::Model`；
5. `drawing.entity_render_attributes(entity.id).construction == true`；
6. `entity.geometry` 为 `SemanticGeometry::Line { start, end }`。

构造实体但不是 `LINE`（例如构造 `CIRCLE`）不算轴候选，仍由
`profile_from_refs` 跳过。非构造 `LINE` 不算轴候选，仍是轮廓边，按旧规则参与
闭环校验。

候选数量：

- `0`：旧行为。调用 `revolve_axis(ToolParameter::RevolveAxis)`，非法码（如 3）
  返回 `revolve.axis_invalid`；该调用先于 `profile_from_refs`，顺序与旧代码相同。
- `1`：调用 `construction_axis`：
  - 端点任一坐标非有限，或 `length = |end − start|` 非有限/`<= 0`（含零长）→
    `revolve.axis_invalid`；
  - 否则 `origin = start`，`direction = (end − start) / length`（单位向量）；
  - **不读取** `ToolParameter::RevolveAxis`（即使存储值为非法码 3 也不拒绝），
    也不对工具参数做校验；
  - 在 `profile_from_refs` 成功后检查轴两个端点的 `z` 与轮廓平面 `z`
    （`profile_plane_z(&profile)`，LINE 取首边 `start.z`，CIRCLE 取 `center.z`）
    之差的绝对值均 `<= 1e-9`（`AXIS_PLANE_TOLERANCE`），否则
    `revolve.axis_plane: the revolve axis must lie in the profile plane`。
- `> 1`：在读取/校验轮廓与工具参数之前即拒绝
  `revolve.axis_ambiguous: select at most one construction line as the revolve axis`。

拒绝与顺序汇总：

| 条件 | 稳定码/文案 | 写入/内核 |
|---|---|---|
| 选中 ≥2 条有效构造 LINE | `revolve.axis_ambiguous: select at most one construction line as the revolve axis` | 零 kernel、零 revision、零 undo |
| 构造轴端点非有限或零长 | `revolve.axis_invalid: the selected construction line must have finite, distinct endpoints to serve as the revolve axis` | 零 kernel、零 revision、零 undo |
| 构造轴任一端点 `|z − 轮廓平面 z| > 1e-9` | `revolve.axis_plane: the revolve axis must lie in the profile plane` | 零 kernel、零 revision、零 undo |
| 无构造轴且 `RevolveAxis` 码非 0/1/2（仅在绕过 typed channel 校验后可达） | `revolve.axis_invalid: the revolve axis code must be 0 (X), 1 (Y) or 2 (Z), got …`（旧文案不变） | 零 kernel、零 revision、零 undo |
| 非构造 LINE 混入 | 旧 `extrude.profile_not_closed` / 既有轮廓码 | 零 kernel、零 revision、零 undo |
| Viewer 模式 | `CadError::PermissionDenied`（既有 Work-only 检查） | 零 kernel、零写入 |

语义边界/顺序说明：

- 构造轴存在时 `axis_invalid` 先于 `profile_from_refs` 被判定；因此“零长构造轴 +
  不闭合轮廓”返回 `revolve.axis_invalid`。
- 构造轴的平面检查发生在 `profile_from_refs` 之后（需要轮廓平面 z），因此
  “不共面构造轴 + 不闭合轮廓”返回 `extrude.*` 轮廓错误。
- 平面检查用绝对容差 `1e-9`；`profile_from_refs` 自身允许同一轮廓内边 z 相差
  `<= 1e-7`，因此极端情况下首边 z 与其它边 z 差在 `(1e-9, 1e-7]` 的轮廓仍会被
  `profile_from_refs` 接受，但轴按首边 z 以 `1e-9` 判定。这是选定语义。
- 成功诊断：构造轴时 `revolve.applied` 文案为
  `REVOLVE: revolved the selected {n}-segment profile by {angle} degrees about the
  selected construction line`；世界轴时保持逐字 `about the world axis`。
  不得据此文案做前端解析。
- `feature_history`：`inputs` 仍为 `refs` 中全部 `entity`（含构造轴线），
  operation=`Revolve`，value=角度（度）；成功后 body 为新建 `AcDb3dSolid`，
  一事务/一步撤销，撤销只移除新 body，轮廓与构造轴行保持。

## 内核请求参数

`SolidOperation::RevolveProfile { profile: &profile.curves, origin, axis, angle }`：

- 构造轴：`origin = line.start`、`axis = normalize(end − start)`、`angle = degrees
  .to_radians().min(TAU)`；
- 世界轴：`origin = (0,0,0)`、`axis = X/Y/Z`、`angle` 同旧实现；
- `profile.curves` 不包含构造轴线（构造实体被 `profile_from_refs` 跳过）。

## 前端/预选核查（未改前端逻辑）

- `apps/desktop-ui/src/commands/gating-selection.ts:195`：
  `REVOLVE: { count: 1, reasonKey: 'draw.kind.revolve.hint' }`。`count` 是**最小值**
  （`SelectionRequirement.count` 注释与同表其它行一致），不含类型过滤、无上限；
  “矩形 4 条 LINE + 1 条构造 LINE”共 5 项选择不会被禁用。
- `crates/cad-ui-core/src/session/commands/routing.rs:176-177`：`REVOLVE` 启动
  `BeginDraw(DrawToolKind::Revolve)`。
- `crates/cad-app/src/session_state/new.rs:413-425`：`begin_draw` 将
  `self.selection.refs().to_vec()` 原样快照进 `DrawCapture.selection`，不按类型过滤、
  不剔除构造实体；`crates/cad-app/src/session_state/begin_pan.rs:325-329`
  `draw_selection_snapshot` 直接返回该快照。
- `crates/cad-app/src/host/with_demo_document.rs:231,255`：`confirm_draw` /
  `confirm_draw_traced` 取该快照；`crates/cad-app/src/host/draw_intent_create.rs:322-325`：
  `DrawIntent::Revolve => ProfileRefs(selection.to_vec())`，原样传递全部 refs。
- `ProfileRefs` 在 `cad-ui-core`/前端没有其它生产者；前端不构造该负载。
  `closed_profile_selection` 仅用于 Press/Pull（`crates/cad-host/src/input/solid_face.rs:72`），
  不参与 `REVOLVE` 的准入。
- 结论：**无需修改 gating 或 selection 快照**；构造线可随轮廓一起进入 `ProfileRefs`。
  `EXTRUDE`/`LOFT` 的 `ProfileRefs` 也仍按既有规则跳过构造实体，本轮不涉及。

## i18n 文案

- `crates/cad-ui-core/i18n/en.json`、`crates/cad-ui-core/i18n/zh-CN.json` 成对更新
  `draw.kind.revolve.hint`：说明可选用一条构造线（中心线）作旋转轴，轮廓与构造轴
  须在同一与 XY 平行的平面；未选构造线时使用 `revolveAxis`（0=X/1=Y/2=Z）世界轴，
  选中一条构造线时忽略该参数；角度 `revolveAngle`（0–360 度）。
- 英文文案仍保留 `revolveAxis` 字样，`apps/desktop-ui/test/extended-wave14.test.ts:86`
  的 `/revolveAxis/i` 断言保持成立；`SELECTION_REQUIREMENTS.REVOLVE` 仍为
  `{ count: 1, reasonKey: 'draw.kind.revolve.hint' }`。
- 未改 `status.tool_parameter.revolve_axis.hint`（仍描述世界轴 0/1/2；构造线选中时
  该参数被命令忽略）；未改命令名/ID/目录行/帮助中心计数。

## 测试新增（`crates/cad-app/src/tests/drawing/revolve.rs`，在 `mod.rs` 注册 `mod revolve;`）

`FakeRevolveModeler`：`impl SolidModeler`，`capabilities().revolve_profile = true`，
`execute` 仅接受 `SolidOperation::RevolveProfile`，把
`profile/origin/axis/angle` 记入 `Arc<Mutex<Vec<RevolveCall>>>`，并以 `unit_box()`
（与其它 fake 相同的 dummy 成功体）回答 `Success(Body)`。`testing` 辅助：
`app_with`（builder + `set_entity_render_attributes` 标记构造）、`rectangle`
（x∈[x0,x0+2]、y∈[0,10]、给定 z 的四条 LINE）、`with_modeler`、`set_angle`、
`set_axis`、`force_axis`（仅测试用、绕过 typed channel 范围校验的
`force_tool_parameter`）、`revolve`（直接派发 REVOLVE 命令）。

用例（10 个）：

1. `a_selected_construction_line_is_the_revolve_axis`：矩形 x∈[2,4]、y∈[0,10]、z=0
   + 构造轴 (0,0,0)→(0,10,0)；强设非法 `RevolveAxis=3`、`RevolveAngle=360`；
   断言 fake 记录 `origin=(0,0,0)`、`axis=(0,1,0)`、`angle=TAU`、
   `profile.len()==4` 且仅矩形边（无构造线）；新 `AcDb3dSolid`、revision+1、
   undo depth 1、profile+轴行保留且构造标记保留、feature history 一条 inputs=5、
   `revolve.applied` 含 `360` 与 `construction line`；一次 Undo 移除新 body，
   轮廓与轴行仍在、无更多可撤销。
2. `a_diagonal_construction_line_sets_the_normalized_axis`：矩形 x∈[6,8] +
   构造轴 (0,0,0)→(5,5,0)，90°；断言 `origin=(0,0,0)`、
   `axis=(1/√2,1/√2,0)`、`angle=π/2`。
3. `a_translated_construction_line_keeps_its_start_as_the_origin`：矩形 x∈[2,4] +
   构造轴 (1,2,0)→(1,12,0)；断言 `origin=(1,2,0)`、`axis=(0,1,0)`、180°。
4. `without_a_construction_line_the_world_axis_parameter_still_decides`：无构造线，
   `RevolveAxis=0/1/2` 各建独立 app，90°；断言 `origin=(0,0,0)`、轴为 X/Y/Z、
   `angle=π/2`（旧行为）。
5. `without_a_construction_line_an_invalid_axis_code_is_still_refused`：无构造线，
   `force_axis(3)`；断言 `revolve.axis_invalid`、零 kernel/零 revision/零 undo。
6. `two_construction_lines_are_refused_as_ambiguous`：矩形 + 两条构造 LINE
   （x=0 与 x=5 竖线）；断言精确文案
   `revolve.axis_ambiguous: select at most one construction line as the revolve axis`、
   零 kernel/零 revision/零 undo/实体数不变。
7. `a_construction_line_off_the_profile_plane_is_refused`：两种不共面轴
   （两端点 z=1；一端点 z=0.5）分别断言精确文案
   `revolve.axis_plane: the revolve axis must lie in the profile plane`、零 kernel/
   零 revision/零 undo。
8. `a_zero_length_construction_line_is_an_invalid_axis`：构造轴 (1,1,0)→(1,1,0)；
   断言 `revolve.axis_invalid`、零 kernel/零 revision/零 undo。
9. `a_non_construction_line_is_profile_geometry_not_an_axis`：同一竖线但不标构造，
   混入轮廓选择；断言旧轮廓码 `extrude.profile_not_closed`（不当作轴）、
   零 kernel/零 revision/零 undo。
10. `viewer_mode_refuses_revolve_before_any_write`：Viewer 会话 + 构造轴+轮廓；
    断言 `CadError::PermissionDenied`、零 kernel/零 revision/零 undo/实体数不变。

## 改动文件

- `crates/cad-app/src/app_revolve.rs` — 新增 `RevolveAxisCandidate`、
  `RevolveAxisChoice`、`construction_axis`、`Application::revolve_axis_candidates`；
  在 `revolve_selected_profile` 中实现构造轴识别/歧义拒绝/零长拒绝/平面检查/
  工具参数忽略语义，`SolidOperation::RevolveProfile` 使用选中轴的 origin/axis；
  成功诊断区分 `the selected construction line` 与旧 `the world axis`。
- `crates/cad-app/src/tests/drawing/revolve.rs`（新） — `REVOLVE` fake-modeler 契约测试。
- `crates/cad-app/src/tests/drawing/mod.rs` — 注册 `mod revolve;`。
- `crates/cad-ui-core/i18n/en.json`、`crates/cad-ui-core/i18n/zh-CN.json` —
  成对更新 `draw.kind.revolve.hint`。
- `docs/validation-mechanical-ui-r104-revolveaxis.md`（本文件）。

未修改：命令 ID/名称/目录行/托盘/功能区/帮助中心计数、schema、`.ymodel`、依赖、
Cargo patch、前端 gating/selection 代码、既有构造命令与 `profile_from_refs`。

## 主控验证命令（全部 NOT RUN）

```bash
set -o pipefail
cd /home/zenglanmu/sources/rust/yacr-worktrees/r104-revolveaxis
cargo test -p cad-app revolve --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-app --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
(cd apps/desktop-ui && node --test test/extended-wave14.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-tree-feature-tone.test.ts)
(cd apps/desktop-ui && npm test && npm run build)
# 可选（若主控希望验证真实内核出现有轴位置的边界，需要新增内核用例；本轮未改内核测试）
cargo test -p cad-kernel-solidcore revolve_profile --locked
```

说明：`cargo test -p cad-app revolve --locked` 按子串匹配
`tests::drawing::revolve::*`；不会匹配到其它既有 `revolve` 报告测试（若存在，
以主控实际过滤结果为准）。`check-i18n.py` 应确认中英键集一致；文档中的命令
全部 **NOT RUN**，本 lane 未执行。

## 风险点

1. **未编译/未运行**：全部 Rust/TS/i18n 改动只有编辑与 rustfmt；重点风险为
   `crates/cad-app/src/tests/drawing/revolve.rs` 的导入路径
   （`super::extrude_profile::line`、`super::solids::{p, unit_box}`、
   `Registration` 经 `use super::*` 可达性）、`force_tool_parameter` 的
   `#[cfg(test)]` 可用性、`SessionState::new(..., AppMode::Viewer)` 的公开性、
   borrow/guard 作用域与 `SolidOperation` 模式匹配。
2. **真实内核任意轴未验证**：`cad-kernel-solidcore` 现有 revolve 测试只覆盖
   `origin=(0,0,0), axis=(1,0,0)`；构造线的任意 `origin`/斜轴是否被 solidcore
   接受（以及穿过轮廓内部时的拒绝/自交行为）**NOT VERIFIED**。命令层把内核
   `Unsupported`/`Failed` 按既有映射原样返回，不产生近似体、也不伪装成功。
3. **平面容差不对称**：轴平面检查用 `1e-9` 绝对容差，而 `profile_from_refs`
   接受边间 z 差 `<= 1e-7`；极端的非严格共面轮廓可能接受轮廓却拒绝轴
   （见“语义边界”）。若主控期望统一为 `1e-7`，需同步调整常量与文档/测试。
4. **轴与轮廓相交不预检**：命令层不检查轴是否穿过轮廓内部/与轮廓共线，交由内核；
   fake modeler 无法暴露该问题。
5. **工具参数忽略语义**：构造轴存在时不读 `RevolveAxis`；typed channel 本身已把
   0/1/2 之外的码在校验层拒绝，因此“忽略非法码”仅在绕过 validation 的
   `force_tool_parameter` 测试路径可达，正常 UI/IPC 无法存入 3。未新增把
   `RevolveAxis` 改为可选/禁用的 UI。
6. **既有轮廓错误码仍叫 `extrude.*`**：构造轴场景下轮廓校验复用
   `profile_from_refs`，错误码/文案前缀保持 `extrude.`（未改名），测试对此明确断言。
7. **i18n 文案**：更新了 `draw.kind.revolve.hint` 中英两条；未改
   `status.tool_parameter.revolve_axis.hint` 与 `tool.prompt.revolve.profile`。
   若主控希望提示区也说明“构造线覆盖工具参数”，需要再改并检查是否有精确文案断言。
8. **测试体量**：`revolve.rs` 517 行；`app_revolve.rs` 337 行；均 <1000 行。
   若主控后续扩展更多 fake 模型器用例，注意 `drawing/mod.rs` 当前 527 行仍有空间。
