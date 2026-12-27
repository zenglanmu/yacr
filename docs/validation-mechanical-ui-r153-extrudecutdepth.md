# 验证记录：机械 UI 第 153 轮 — `EXTRUDECUT <depth>` 盲切（宿主）

分支：`solidworks/r153-extrudecutdepth`（基于 main `1cea0b80b`，含第 152 轮全部工作）
范围：Rust 宿主的 `EXTRUDECUT` 可选深度语法、载荷与命令层测试；**不改前端文件、i18n、
`plugins/ai-agent`、其他命令、依赖/补丁、assembly/hole/drawing/loft**。

## 1. 语法与几何语义

- 裸 `EXTRUDECUT`（`CommandPayload::None`）：保持现行**全部贯通**切除。距离/方向仍由目标
  显示包围盒与轮廓平面计算；`extrudeSymmetric = 1` 的中面行为与既有代码逐字一致。
- `EXTRUDECUT <depth>`（`CommandPayload::ExtrudeCutDepth(depth)`）：**盲切**。
  - `depth` 必须是有限正数，且 `depth <= MAX_EXTRUDE_DISTANCE`（`1e6`，与内核接缝一致）。
  - 切除体 = 选中闭合轮廓沿轮廓平面法向从**轮廓平面**起延伸 `depth` 的棱柱；轮廓曲线不做
    `-total/2` 或其他平移，切除范围是 `[0, sign*depth]`（沿法向），区间外目标体保留。
  - 方向取朝向目标体的一侧：沿用全部贯通的**目标体显示包围盒**，质心取 `center_z =
    (min.z + max.z) / 2`；轮廓平面锚点取既有 `profile_plane_z(&profile)`（本构建仅支持
    XY 平行轮廓，平面法向为 `+Z`）。`dot = center_z - profile_z`：
    - `dot >= -1e-12`（含 `dot == 0`，即质心在平面上/相差 ≤1e-12）→ `+Z`；
    - 否则 → `-Z`。
    该判定对跨平面目标体按质心所在侧选择；质心恰在平面上的结果为确定性 `+Z`。
  - 盲切**忽略**会话的 `extrudeSymmetric` 工具参数（只作用于裸全部贯通）；因此盲切总是单侧。
  - 仅切选中的目标体、同一轮廓/内核切除管线（先 `ExtrudeProfile` 得到 cutter，再
    `Boolean Subtract`）、替换目标行但保留 id/layer/space/draw order、一次事务/一步撤销，
    均与全部贯通共用。空切除/无可见结果不新增特殊拒绝，仍走既有全部贯通管线（提交一次
    几何可能不变的结果）；选择/目标/轮廓等既有错误码与前置步骤不变。
- 特征历史：仍写既有 `FeatureOperation::BooleanSubtract` 行，`value = Some(depth)`、
  `symmetric = false`，输入为轮廓实体；不新增字段、不升 schema/minor、不新增命令 ID。
  裸全部贯通仍按原逻辑写 `value = Some(computed_distance)`（对称时为总距离）。
- 轮廓平面目前仍是 XY 平行平面（或既有支撑的圆/圆弧轮廓所在平面）的 `+Z` 法向，与
  `EXTRUDECUT` 现有轮廓支持集一致；通用倾斜平面法向不在本轮范围。

## 2. 命令解析 / 载荷改动点

- `crates/cad-ui-core/src/session/commands.rs`：注册 `extrude_cut_grammar` 并重导出。
- `crates/cad-ui-core/src/session/commands/extrude_cut_grammar.rs`（新文件）：
  `EXTRUDECUT_SELECTOR = "EXTRUDECUT"`、`EXTRUDECUT_MAX_DEPTH = 1_000_000.0`、
  `parse_extrudecut_depth_argument(argument) -> Result<f64, String>`。只接受一个普通十进制
  记号（不接受指数写法、多个空格分隔值、非数字、`NaN`/`inf`/负/0/超界）；拒绝码
  `extrudecut.depth_invalid`。附内联单元测试（选择器在 `ARGUMENT_SELECTORS` 中、5/2.5/+0.5/
  1e6 接受，0/-1/NaN/inf/abc/多值/1e6+0.1/1e3/空拒绝）。
- `crates/cad-ui-core/src/session/commands/argument_table.rs`：`ARGUMENT_SELECTORS` 增加
  `EXTRUDECUT_SELECTOR`（使 `EXTRUDECUT 5` 能被 `typed_command_argument` 与 `cad_command`
  的参数准入按基选择器接收，而不是未知命令）。
- `crates/cad-ui-core/src/session/drawing_arguments.rs` 与新
  `crates/cad-ui-core/src/session/drawing_arguments/extrude_cut_argument.rs`：解析深度并
  派发既有 `CommandId::Extended(ExtendedCommandId::ExtrudeCut)` 和
  `CommandPayload::ExtrudeCutDepth(depth)`；非法参数在 IPC 前 `refuse_argument` 零写入。
- `crates/cad-ui-core/src/session/point_style/argument_command.rs`：增加 `EXTRUDECUT_SELECTOR`
  分支到 `extrudecut_argument`。
- `crates/cad-app/src/command_payload.rs`：新增 `CommandPayload::ExtrudeCutDepth(f64)`
  （与既有 `ProfileRefs` 相邻；使用单行属性保持文件 1000 行上限）。
- `crates/cad-app/src/app_extrude/extrude_cut_selected.rs`：
  - 不再调用 `require_none_payload`；匹配 `None`（全部贯通）与 `ExtrudeCutDepth(f64)`
    （盲切），其他载荷仍按 `extrudecut.payload` 拒绝。
  - 新增 `validate_extrude_cut_depth(value)`：非有限/非正/超过 `MAX_EXTRUDE_DISTANCE` →
    `extrudecut.depth_invalid`；在选中轮廓/目标校验之后、内核和事务之前完成。
  - `up/sign` 判定按第 1 节；盲切分支直接使用 `depth` 为挤出距离且不平移轮廓；消息增加
    `blind depth {depth}` 文案；补助/历史写入分支按 `symmetric`（盲切恒 false）。
- 未改 `crates/cad-app/src/app_extrude.rs` 的模块注册结构、未新增命令 ID、未改
  `command_id`/`command_table`/i18n/前端/插件。

### 关于改动范围的说明

`EXTRUDECUT <depth>` 的**命令字符串语法解析**位于 `crates/cad-ui-core/src/session`（不是
`cad-app`）：`typed_command_argument` 与 `argument_command` 由会话拥有。若不做这 2 个最小
接线点与一个纯解析器，`EXTRUDECUT 5` 无法通过 `cad_command`/`cad_command` 的准入和派发；
因此本 lane 在 `cad-ui-core` 做了上述最小解析接线（未改任何其他选择器/命令语义）。

## 3. 错误 / 拒绝

| 输入/状态 | 行为 |
|---|---|
| `EXTRUDECUT`（无参） | 全部贯通，既有行为不变 |
| `EXTRUDECUT 5`、`2.5`、`+0.5`、`1000000` | 解析成功；宿主再次校验后盲切 |
| `EXTRUDECUT 0` / 负数 / `NaN` / `inf` / `-inf` / `abc` / `5 6` / `1e3` / `>1e6` | 拒绝 `extrudecut.depth_invalid`（会话层非数字/多参/边界，宿主层非有限/非正/超界）；零写入 |
| 直接构造非法 `ExtrudeCutDepth(f64)`（0/-1/NaN/∞/超界） | 宿主 `extrudecut.depth_invalid`，内核/事务前拒绝，零写入 |
| `EXTRUDECUT` 带非 `None`/非 `ExtrudeCutDepth` 的载荷 | `extrudecut.payload`（保留旧码，消息说明可选盲切深度）；零写入 |
| 无轮廓/无目标/多目标/子元素/非精确体/非模型空间/空显示 | 既有 `extrudecut.profile_required` / `extrudecut.target_required` / `extrudecut.target_multiple` / `extrudecut.selection_changed` / `extrudecut.not_*` 等；盲切复用 |
| 既有 `EXTRUDECUT` 轮廓/目标/内核错误 | 码与前置步骤不变 |

## 4. 测试

新增 `crates/cad-app/tests/extrude_cut_depth.rs`（集成测试，自包含 fake `SolidModeler` 与
10 厚目标箱实体）：

1. `bare_extrudecut_keeps_the_through_all_cut`：裸命令仍算 12.5 贯通距离（目标 z=0..10，
   reach=10、margin=2.5）、方向 +Z、轮廓不移动、一次实体替换、一次撤销、历史行
   `BooleanSubtract` + `value=Some(12.5)` + `symmetric=false`。
2. `blind_depth_extends_only_the_requested_distance_toward_the_target`：盲切 5/2.5/10/20
   各自以原深度作为挤出距离（不夹到通贯距离）、方向 +Z、轮廓从 z=0 未平移、两次内核调用
   （挤出+减）/一次撤销/历史 `value=Some(depth)`、`symmetric=false`、诊断含 `blind depth`；
   并对比同一 10 厚目标下通贯距离 12.5 > 10 > 5。
3. `a_profile_on_the_top_face_cuts_downward_by_the_blind_depth`：轮廓在顶面 z=10、目标在
   −Z 侧 → 方向 −Z、距离 2.5、轮廓留在顶面。
4. `a_straddling_target_follows_its_centroid_and_an_on_plane_centroid_picks_plus_z`：
   跨平面目标按质心侧选方向；质心在平面（±1e-12 内）确定性 +Z；超出 1e-12 的负侧按 −Z。
5. `a_blind_depth_ignores_the_midplane_tool_flag`：`extrudeSymmetric=1` 时盲切仍单侧、
   不居中轮廓、历史 `symmetric=false`。
6. `invalid_blind_depths_and_wrong_payloads_are_refused_before_writing`：非法宿主值/错误
   载荷均拒绝、零 revision、零 undo、零历史、零内核调用。
7. `blind_cut_keeps_selection_refusals_and_one_undo_restores_the_target`：无目标/无轮廓
   保持既有码；成功后一次撤销精确恢复目标实体。
8. `a_blind_cut_and_its_history_round_trip_through_a_snapshot`：盲切后快照保存/重开，
   历史行 `value=Some(2.0)`、`symmetric=false`、目标实体仍是 `Body3d`（几何由既有 body
   payload 持久化，无新字段）。

另在 `crates/cad-ui-core/src/session/commands/extrude_cut_grammar.rs` 的内联 `#[cfg(test)]`
中覆盖深度解析与 `ARGUMENT_SELECTORS` 成员关系。

既有 `EXTRUDECUT` 测试（`src/tests/drawing/extrude_profile/exact_target.rs`、`midplane.rs`、
`rebuild_chain.rs`、`cad-cli-tools/tests/solid_extrude_cut.rs`）无需修改：仓库中未发现断言
`EXTRUDECUT <depth>` 被 `extrudecut.payload` 拒绝的旧测试（第 152 轮文档是历史记录，不是
测试）；其裸命令路径保持 `CommandPayload::None` 不变。

### 测试证据边界

`crates/cad-app/tests/extrude_cut_depth.rs` 使用 fake modeler（返回固定平面箱 BRep），
只钉住命令层请求的轮廓高度/方向/距离、调用序列、事务/撤销、历史与快照往返；**没有**真实
内核下的盲切体积/面数/相交几何断言。真实内核贯通测试在 `cad-cli-tools/tests/solid_extrude_cut.rs`
（本轮未修改、未运行）；盲切实体内核几何（如盲切 5 对 10 厚箱剩余 5 厚、盲切 ≥10 与贯通
结果一致）需主控用 `cad-cli-tools` 或新内核用例验证。

## 5. 主控验证命令（全部 NOT RUN）

以下命令本轮**均未运行**（本 lane 只编辑源码/测试/文档；不运行 cargo build/test/check、npm、
tsc 或截图）：

- `cargo test -p cad-app --test extrude_cut_depth`
- `cargo test -p cad-app --lib extrude`
- `cargo test -p cad-ui-core --lib extrude_cut_grammar`
- `cargo check -p cad-app --all-targets --locked`
- `cargo check -p cad-ui-core --all-targets --locked`
- `cargo clippy -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings`
- `cargo fmt --all -- --check`
- `python3 scripts/check-file-size.py`
- `python3 scripts/check-file-naming.py`
- `python3 scripts/check-command-docs.py`
- `python3 scripts/check-i18n.py`

## 6. 边界与风险

- **前端未改**：`ExtrudeCutPanel` 仍只发裸 `EXTRUDECUT`（全部贯通）；前端
  `ARGUMENT_COMMANDS` 也未加入 `EXTRUDECUT`，因此从 React 命令行键入 `EXTRUDECUT 5` 可能
  在前端准入层被拒（宿主/IPC 已接受）；深度输入控件、前端语法与提示文案留给下一轮。
- **无 schema/minor/新命令 ID/i18n**：盲切复用既有 `EXTRUDECUT` 命令 ID 与
  `tables/feature-history.json` 既有 `value` 字段；`symmetric=false` 不触发 minor 85 的
  可选键。
- **下游特征重建限制**：既有 `feature_rebuild::rebuild_feature_chain` 对 `BooleanSubtract`
  下游行在基础 `EXTRUDE` 被 `FEATUREEDIT` 后按当前体重新计算通贯距离，历史行的 `value`
  只在编辑该行时被采用；盲切行在“编辑基础拉伸后重建”场景下不会保留盲切深度（此为既有
  BooleanSubtract 重建模型限制，本轮不新增可区分盲切/贯通的持久化标志，以免升 minor）。
  如需保留盲切参数化，需要后续 schema/ADR 设计。
- **盲切默认方向**是目标体显示包围盒中心相对轮廓平面的侧别（现有全部贯通同一来源），不是
  精确质量质心；轮廓仅支持 XY 平行平面（现有轮廓校验限制）。
- **空切/深度小于间隙**：不新增拒绝，按既有管线提交可能不变的实体（一次 revision/undo）；
  如需“空切即拒绝/无变化”语义需单独定义。
- **解析器改动在 `cad-ui-core`**：这是让 `EXTRUDECUT <depth>` 通过命令字符串入口所必需的
  最小跨 crate 接线；若主控的 lane 范围要求严格只动 `cad-app`，需要另行决定保留宿主
  `CommandPayload::ExtrudeCutDepth` 直接调用还是回退命令字符串语法。
