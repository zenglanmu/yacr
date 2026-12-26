# 第 124 轮机械设计域：闭合放样 `LOFT CLOSED`

分支：`solidworks/r124-loftclosed`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r124-loftclosed`，基于 main
`a92878c6a`，含第 123 轮全部工作）。本文件只记录事实与边界。

**本 lane 的编译、测试、构建、tsc、截图与门禁脚本全部 NOT RUN**：只编辑了源码、测试与
文档，所有验证由主控统一执行。本地只额外运行过：对两个 i18n JSON 的 Python `json.load`
语法解析（`zh-CN`/`en` 均可解析，不是 `scripts/check-i18n.py`）。

## 1. 命令与接线

`LOFT` 仍是既有命令（`CommandId::Extended(ExtendedCommandId::Loft)`，Work-only），不新增
命令名/ID，不升 schema/minor。裸 `LOFT` 继续走零拾取工具 → `ProfileRefs` 开放放样；
`LOFT CLOSED` 走类型化参数漏斗 → `CommandPayload::Loft(true)` 闭合放样。

| 文件 | 改动 |
|---|---|
| `crates/cad-app/src/app_loft.rs` | `loft_solid(sections, closed)` 新参数；侧带构造抽 `push_side_band`（每条边同原平面四边形/扭转拆两三角逻辑）；closed 时追加最后一节到第一节的侧带并省略两端端盖；`loft_selected_profiles` 接受 `CommandPayload::Loft(closed)`、从 `session.selection.refs()` 读当前选择；新增 `loft.closed_sections` 检查；`loft.applied` 对 closed 追加说明，裸/open 文案逐字不变；文件 891 行 |
| `crates/cad-app/src/command_payload.rs` | 新变体 `CommandPayload::Loft(bool)`（`true` = 闭合）；为守住 1000 行把 `OffsetOptions` 的 7 行 doc 压成 2 行，文件 997 行 |
| `crates/cad-ui-core/src/session/loft_arguments.rs`（新） | `parse_loft_argument`（仅一个大小写不敏感 `CLOSED` token）与 `loft_argument` 分派，`loft.argument` 拒绝文案 |
| `crates/cad-ui-core/src/session/mod.rs` | `mod loft_arguments;` |
| `crates/cad-ui-core/src/session/commands/argument_table.rs` | `ARGUMENT_SELECTORS` 追加 `"LOFT"`（`MATEFLIP` 之后） |
| `crates/cad-ui-core/src/session/point_style/argument_command.rs` | `"LOFT" => self.loft_argument(argument, text)` |
| `crates/cad-ui-core/src/session/tests/tests_commands.rs` | `mod loft_arguments;` |
| `crates/cad-ui-core/src/session/tests/tests_commands/loft_arguments.rs`（新） | 会话解析/分发契约 3 例 |
| `crates/cad-ui-core/src/session/tests/tests_commands/snap_grid/the_snapunit_grammar_is_the_documented_one_and_r.rs` | `ARGUMENT_SELECTORS` golden 追加 `"LOFT"` |
| `crates/cad-ui-core/i18n/{zh-CN,en}.json` | `draw.kind.loft.hint` 成对补 `LOFT CLOSED` / `loft.closed_sections` 说明（键集不变） |
| `apps/desktop-ui/src/commands/argument-loft-grammar.ts`（新） | `isLoftArgument`（仅一个大小写不敏感 `CLOSED` token） |
| `apps/desktop-ui/src/commands/argument-commands.ts` | 追加 `LOFT` 语法行（裸 `LOFT` 仍由既有 name-only 路径准入），文件 991 行 |
| `apps/desktop-ui/test/loft-closed-argument.test.ts`（新） | 前端语法/准入/i18n hint 契约 3 例 |
| `apps/desktop-ui/test/zoom-argument.test.ts`、`point-display-sysvar.test.ts`、`zoom-window-previous.test.ts` | `Object.keys(ARGUMENT_COMMANDS)` 快照追加 `"LOFT"`（r123 HEAD 的 243 项 → 244 项；任务描述中的 67→68 系 r123 文档的 `Object.freeze` 行计数口径，非本快照列表长度） |
| `crates/cad-app/src/tests/drawing/loft_closed.rs`（新） | 闭合放样几何/诊断/拒绝/undo 契约 6 例 |
| `crates/cad-app/src/tests/drawing/mod.rs` | `mod loft_closed;` |

未改：`CommandId`/`ExtendedCommandId`、command table、capabilities、schema/minor、i18n
键集、`docs/compatibility.md`/`AGENTS.md` 等共享台账（留给主控）。

## 2. 语法、载荷与错误码

- 裸 `LOFT`：不经 `typed_command_argument`（`canonical_command_name("LOFT")` 使其返回
  `None`），继续 `routing.rs` → `BeginDraw(Loft)` 零拾取工具，工具产生
  `CommandPayload::ProfileRefs(selection)`；行为/几何/诊断逐字不变。
- `LOFT CLOSED`（`CLOSED` 大小写不敏感，可带前后空白）：`typed_command_argument("LOFT CLOSED")`
  → `Some(("LOFT", "CLOSED"))` → `loft_argument` → `CommandPayload::Loft(true)`。
- 其它任何参数（`LOFT OPEN`、`LOFT CLOSED X`、多 token、未知 token）→
  `loft.argument: LOFT takes CLOSED or no argument; got <text>`，在命令分发前拒绝、零写入。
- payload 语义：`CommandPayload::ProfileRefs` = 开放放样（裸工具）；`CommandPayload::Loft(closed)`
  = 类型化入口，`true` 闭合、`false` 等同开放（语法层不产生 `false`；测试覆盖构造）；
  `Loft` 时实参 refs 取宿主 `session.selection.refs()`（与 `THICKEN <distance>` 同款）。
  其它 payload → 既有 `loft.requires_payload` 不变。
- 前端本地语法：`ARGUMENT_COMMANDS.LOFT.parse` 只接受单个大小写不敏感 `CLOSED`；
  `requiresArgument` 未设置（裸 `LOFT` 保留）。`LOFT` 属共享基座命令（不在三门域专属表），
  选择门槛仍是既有 `SELECTION_REQUIREMENTS.LOFT = { count: 2 }`；闭合放样的 ≥3 节由宿主检查。
- 新错误码：`loft.closed_sections: a closed loft needs at least three sections, got {n}`。
  检查顺序：`loft_selected_profiles` 先读 refs（`loft.requires_payload`/selection）、
  `loft.foreign_document`/`not_addressable`/`missing`/`not_model_space`/轮廓校验
  （`loft.profile_open` 等，`loops_from_refs` 仍按 <2 报 `loft.profile_count`）→ 对
  closed 检查 `loops.len() < 3` 报 `loft.closed_sections` → `section()` 平面/自交校验 →
  `loft_solid` 的 `loft.section_order`/`loft.vertex_count`/`loft.degenerate` → 提交。全部在
  写入之前。

## 3. 闭合几何构建

- 截面准备完全沿用：闭合平面轮廓（直线闭合 LWPOLYLINE、LINE 环、圆/完整椭圆 48 点环、
  LINE/ARC/部分 ELLIPSE 闭合链每弧 16 点）→ `loft_solid` 统一翻转反向法向、按质心沿第一
  截面法向投影排序、同站点拒绝 `loft.section_order`、顶点数一致检查 `loft.vertex_count`、
  `best_offset` 旋转对齐。
- 侧带：对 `band_count = sections.len()`（closed）或 `sections.len() - 1`（open）执行同一
  `push_side_band`：每对应边一对，平面四边形；非平面（扭转）拆两个平面三角形并置
  `split_sides`（`loft.approx_side`）——闭合侧带 `(n-1, 0)` 用同一 helper、同一容差。
- 端盖：open 仍写两个 cap（`plane_face` id 0/1，底面反转）；closed 不写 cap，`face_id` 从 0
  开始，所有面都是侧带面。
- 顶点/网格：`vertices` 仍是各截面环按序拼接（`sections.len() * count`），每截面环由前后两
  侧带共用（几何点值完全一致）；`triangles` 闭合时无 cap 三角，每个侧带边四边形仍拆两三角
  （`lower index, lower next, upper next` 与 `lower index, upper next, upper index`）。
  因此 3 个四边截面：面数 = 3×4 = 12（开放为 2+2×4 = 10），顶点 12、三角 24；3 个 48 点
  圆环：面 144、顶点 144、三角 288；扭转侧面按 splits 增加面数。
- 返回语义不变：`(BrepData, Mesh, split_sides, skewed)`；`Body3d`（Solid、Exact、Complete）、
  一事务/一步撤销、`feature_history::record(FeatureOperation::Loft, ...)` 照旧。
- 诊断：`loft.approx_section`（采样截面）、`loft.skewed_sections`、`loft.approx_side` 沿用；
  `loft.applied` 对 closed 在既有后缀后追加
  `; the last section is joined back to the first with no end caps`，open/裸文案逐字不变。

## 4. 测试（全部 NOT RUN）

`crates/cad-app/src/tests/drawing/loft_closed.rs`：

1. `loft_closed_joins_three_squares_without_end_caps_and_undoes` — z=0/5/10 三个正方形 →
   1 body、revision +1、源轮廓保留、12 面（3×4 侧带、无 cap）、网格 (12 顶点, 24 三角)、
   `loft.applied`；undo 移除实体。
2. `closed_loft_drops_the_two_end_caps_the_open_loft_has` — 同三截面开放 `ProfileRefs` 10 面
   vs closed `Loft(true)` 12 面。
3. `loft_closed_samples_circles_and_labels_the_sections` — 三个圆 → `loft.approx_section`、
   144 面、网格 (144, 288)。
4. `loft_closed_splits_twisted_side_bands_and_labels_them` — 方/菱形/方 → `loft.approx_side`、
   20 面（两条扭转带各 8 三角面 + 4 平面闭合四边形）。
5. `loft_closed_needs_three_sections_and_bare_loft_keeps_the_open_behavior` — 两截面
   `Loft(true)` → `loft.closed_sections` 零写入（revision/实体数不变）；`ProfileRefs` 开放
   回归 6 面 + `loft.applied`；`Loft(false)` 同为开放 6 面。
6. `loft_closed_keeps_the_vertex_count_and_station_refusals` — 3 截面中 3/4 顶点 →
   `loft.vertex_count`；两个截面同站点 → `loft.section_order`；均零写入。

`crates/cad-ui-core/src/session/tests/tests_commands/loft_arguments.rs`：

1. `loft_is_a_work_only_command_with_an_optional_closed_token` — normalize/Work-only/
   `ARGUMENT_SELECTORS`/`typed_command_argument`（裸 None、`LOFT CLOSED`、`loft\tclosed`）、
   `parse_loft_argument` 大小写与拒绝表、payload `Loft(true/false)` 构造。
2. `every_other_loft_argument_is_refused_before_dispatch` — `LOFT OPEN`/`LOFT CLOSED X`/
   `LOFT FOO`/`LOFT closed extra` → `loft.argument: ...; got <text>`。
3. `loft_closed_reaches_the_host_handler` — 无文档时 `LOFT CLOSED`/`LOFT closed` 不落入
   `unsupported CAD command`，到达宿主（document not open 或 `loft.*`）。

`apps/desktop-ui/test/loft-closed-argument.test.ts`：

1. `LOFT accepts only the optional CLOSED token` — `spec.parse` 通过 `CLOSED`/`closed`/
   `Closed`/带空白，拒绝空/`OPEN`/`CLOSED X`/`X`/`CLOSED CLOSED`/`CLOSEDX`；未设
   `requiresArgument`。
2. `LOFT CLOSED is admitted and malformed lines stop before IPC` — 裸 `LOFT` 与
   `LOFT CLOSED`/`loft closed`/带空白准入为 `LOFT CLOSED`；`LOFT OPEN`/`LOFT CLOSED X`/
   `LOFT FOO` → `unsupported` + `command.unsupported`。
3. `the LOFT hint explains the closed form in both catalogs` — 两目录 `draw.kind.loft.hint`
   均含 `LOFT CLOSED` 与 `loft.closed_sections`。

同步快照：3 份 `Object.keys(ARGUMENT_COMMANDS)` 快照追加 `"LOFT"`（243→244）；
`ARGUMENT_SELECTORS` golden 追加 `"LOFT"`。`command_normalization_covers_every_variant`
不受影响（命令名/ID 均未改）。

## 5. 边界

- 闭合放样必须 ≥3 个截面；2 截面 `LOFT CLOSED` 按 `loft.closed_sections` 拒绝。
- 闭合放样仍然要求所有截面顶点数一致（采样规则不变），圆/弧采样近似与扭转侧面拆三角
  仍分别标注 `loft.approx_section`/`loft.approx_side`。
- 闭合侧带 `(n-1, 0)` 只连接首尾环，不要求首尾环形状相同；若扭转则按既有规则拆三角。
- 无端盖：闭合实体完全由侧带构成；不新增 B-rep 验证器/内核调用，仅生成普通 `AcDb3dSolid`
  B-rep + mesh。
- 裸 `LOFT` 的几何、面数、诊断文案、payload 契约与 2 截面行为逐字不变。
- 不新增命令名/ID、不升 `.ymodel` schema/minor、不改历史记录格式；类型化 `LOFT CLOSED`
  仍写 `FeatureOperation::Loft` 历史行。
- 未改 ribbon/托盘按钮（本 lane 只做命令行参数形态）；未改 `docs/compatibility.md` 等台账。

## 6. 主控验证命令（全部 NOT RUN）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r124-loftclosed

# Rust 契约与编译
cargo test -p cad-app loft_closed --locked
cargo test -p cad-app loft --locked
cargo test -p cad-ui-core loft_arguments --locked
cargo test -p cad-ui-core the_snapunit_grammar_is_the_documented_one_and_r --locked
cargo test -p cad-ui-core command_normalization_covers_every_variant --locked
cargo test -p cad-ui-core --locked
cargo test -p cad-app --locked
cargo check -p cad-app -p cad-ui-core --all-targets --locked

# 前端
cd apps/desktop-ui
node --test test/loft-closed-argument.test.ts \
  test/zoom-argument.test.ts test/point-display-sysvar.test.ts \
  test/zoom-window-previous.test.ts
npm test
npm run build
cd ../..

# 门禁
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
cargo fmt --all -- --check
```

## 7. 风险点

- 全部新增/修改代码与测试未编译未运行；若编译暴露问题，优先看
  `crates/cad-ui-core/src/session/tests/tests_commands/loft_arguments.rs` 的
  `CommandId::Extended(ExtendedCommandId::Loft).requires_work_mode()` 与 `CommandPayload::Loft`
  导入，以及 `crates/cad-app/src/tests/drawing/loft_closed.rs` 的
  `body.display.mesh`/`Body3d` 字段路径。
- `LOFT` 加入 `ARGUMENT_SELECTORS` 后，`LOFT` 的未知参数从原先（未登记时的通用未知命令路径）
  变为 `loft.argument`；这是预期行为，主控需确认没有既有测试依赖旧拒绝文案。
- 界面选择门槛仍是 2（`gating-selection.ts` 未改）；选 2 个截面后 `LOFT CLOSED` 会通过前端
  准入，由宿主报 `loft.closed_sections`，不会在前端伪报。
- `Loft(false)` 在宿主按开放放样处理（读当前选择）；语法层不产生该值，仅测试构造。
- 3 截面正方形/圆形/扭转测试的面数断言按 `loft_solid` 实现手工推导
  （12/144/20），主控运行后若有差异需以实际 B-rep 面数为准回改测试与本文档。
