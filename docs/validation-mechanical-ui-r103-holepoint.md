# 第 103 轮机械设计域：`HOLE` 支持选中草图点作为孔心（`HOLE POINT`）

分支：`solidworks/r103-holepoint`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r103-holepoint`，基于 main `197da22bc`，
含第 102 轮全部工作）。

**本 lane 的测试/编译/构建/tsc/截图/门禁脚本全部 NOT RUN**：只编辑了源码、测试与
文档，所有验证由主控统一运行。仅对编辑过的 Rust 文件执行过
`rustfmt --edition 2021`（与 r101/r102 同做法），未运行 `cargo fmt --all -- --check`。

## 范围与证据边界

- `HOLE` 新增 **选中草图点** 形式：`HOLE POINT <diameter> <depth|THROUGH>
  [CBORE <diameter> <depth> | CSINK <diameter> <angle>]`，孔心取选中
  `SemanticGeometry::Point` 的 `(x, y)`（`z` 忽略）。仍是简单竖直孔，不做
  Hole Wizard 的面法向、螺纹孔规格、标准紧固件表。
- 无 schema / `.ymodel` minor / 命令 ID / 命令名称 / 持久化 / 目录行变更；不新增
  `CommandId` 或 `CommandPayload` 变体，只给 `HoleInput` 增加字段
  `center_from_point: bool`。`HOLE` 仍 Work-only，Viewer 由既有
  `requires_work_mode` 拒绝。
- Rust 契约测试继续使用 fake `FakeHoleModeler`（`hole.rs` 与新增
  `hole_point.rs` 共用）；它不是真实 solidkernel 结果。真实内核上的点位、显示
  包围盒顶部与精确顶面差异、真实模型选择交互体验、性能均 **NOT VERIFIED**。
- 前端测试为 Node 源码/纯函数契约测试，没有浏览器渲染、截图、GPU 或像素证据；
  面板“勾选后 X/Y 禁用”只有源码断言，没有真实 WebView/浏览器交互证据。

## 语法

```
HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> | CSINK <diameter> <angle>]
HOLE POINT <diameter> <depth|THROUGH> [CBORE <diameter> <depth> | CSINK <diameter> <angle>]
```

- 旧形式（4 token，或 7 token 且第 5 token 为大小写不敏感的 `CBORE`/`CSINK`）
  **逐字不变**。
- `POINT` 形式：首 token 大小写不敏感为 `POINT` 时进入点形式；
  - 基础形式为 3 token：`POINT <diameter> <depth|THROUGH>`；
  - 扩展形式为 6 token：`POINT <diameter> <depth|THROUGH> <CBORE|CSINK>
    <first> <second>`（关键字在 `parts[3]`，大小写不敏感）。
  - `x`/`y` 不在点形式语法中；`HoleInput.x/y` 设为 `0.0` 占位，
    `center_from_point = true`。
- `crates/cad-ui-core/src/session/commands/hole_grammar.rs`（`parse_hole_argument`）
  的稳定码：
  - `hole.invalid_payload`：点形式 token 数不是 3 或 6、关键字位置不是
    `CBORE`/`CSINK`、主孔直径或深度 token 非数字；消息含
    `HOLE POINT needs <diameter> <depth|THROUGH> [CBORE ... | CSINK ...]`。
  - `hole.diameter`：点形式数值但非有限正数。
  - `hole.depth`：点形式数值但非有限、非正或超过 `HOLE_MAX_DEPTH`。
  - `hole.counterbore_diameter` / `hole.counterbore_depth` /
    `hole.countersink_diameter` / `hole.countersink_angle`：与旧形式相同分工
    （语法层有限正数；跨值和 `(0, 180)` 角度范围归宿主）。
- 前端 `ARGUMENT_COMMANDS.HOLE.parse`
  （`apps/desktop-ui/src/commands/argument-commands.ts`）同步：
  - `POINT` 首 token（大小写不敏感）→ 3 或 6 token，关键字在第 4 位，
    主孔直径/深度（`THROUGH` 或正十进制）与尾对均为正十进制；
  - 旧 4/7 token 分支逐字不变；
  - 与 Rust 语法层一致：`POINT 8 6 CSINK 14 200` 在两侧语法层都接受，由宿主
    按 `(0, 180)` 拒绝。
- 前端 `holeCommand(...)`（`domains/mechanical/hole.ts`）新增第 8 个可选参数
  `useSelectedPoint = false`：
  - `false`/省略 → 与旧实现逐字符相同，仍要求有限 `x`/`y`；
  - `true` → 输出 `HOLE POINT <diameter> <depth|THROUGH>` 加可选
    `CBORE`/`CSINK`；**完全不解析/不使用 `x`/`y`**（非法或 `NaN` 的 X/Y 不得
    阻止点形式命令）；
  - 仍校验直径、盲深、`CBORE` 值、`CSINK` 值与角度范围，以及 CBORE/CSINK 互斥。

## 宿主选择规则（`crates/cad-app/src/app_hole.rs`）

点形式（`input.center_from_point == true`）：

1. 跳过 `input.x`/`input.y` 的有限性校验（它们是占位值）。
2. 先完成既有 diameter / depth / CBORE / CSINK / 互斥 / 角度 / 派生锥深校验。
3. 读取 `session.selection.refs()`，要求**恰好两个** ref（`SelectionSet::from_refs`
   已去重），且两个 ref 都满足：
   - `reference.document == command.document`（当前文档）；
   - `reference.instance.0.is_empty()`（无块实例路径）；
   - `reference.sub_element.is_none()`（无子元素）；
   - 实体存在且 `space == SpaceId::Model`（顶层模型空间）；
   - 几何为 `SemanticGeometry::Point(position)` 或
     `SemanticGeometry::Body3d(_)`，且**一个 Point、一个 Body3d**（顺序无关）。
4. 对 Body3d ref 调用既有 `crate::app_chamfer_edge::hole_target`：必须是它接受的
   精确闭合实体（`SOLID_TYPE_KEY`、`BodyKind::Solid`、`BodyExact::Exact`）；不满足
   则同样归入 `hole.point_selection`（点形式要求精确体）。
5. 点坐标取 `position.x`/`position.y`（`z` 忽略），覆盖占位 `x`/`y` 后进入原有
   `hole_target` + `body_display_bounds` + `outside_body` 检查（点必须在目标体
   XY 显示包围盒内，否则 `hole.outside_body`；点坐标非有限则 `hole.coordinate`）。
6. 其余距离/深度/CBORE/CSINK 校验、`top_z`/`min.z`/`max.z`、切割顺序、图元写入、
   实体行原地替换、一事务一步撤销与成功诊断全部复用原有代码路径；`input.x/y`
   此时已经是点坐标，因此相机、`hole.applied` 文本与切割调用使用同一坐标。

失败码与拒绝行为：

| 码 | 条件 | 写入/内核 |
|---|---|---|
| `hole.point_selection` | 选中数不是 2；仅体/仅点；两点；两体；点+非体；体+非点；子元素；块实例成员；整组件（INSERT）；纸张空间实体；其它文档 ref；`hole_target` 不接受的体 | 零 kernel、零 revision、零 undo |
| `hole.coordinate` | 选中点 `x`/`y` 非有限（或旧形式显式坐标非有限） | 零 kernel、零 revision、零 undo |
| `hole.outside_body` | 选中点或显式中心不在目标体 XY 显示包围盒内 | 零 kernel、零 revision、零 undo |
| 其余 `hole.*` | diameter / depth / CBORE / CSINK / 互斥 / 距离 / 选择 / 模型器 / 忙碌 | 与旧实现相同，均在选择或内核之前拒绝 |
| `PermissionDenied` | Viewer 模式执行 `HOLE`（旧/点形式一致） | 零 kernel、零写入 |

旧形式（`center_from_point == false`）行为逐字不变：坐标校验顺序、
`hole_target` 选择规则（单个体、拒绝子元素等）、既有测试全部保持。

## 测试

- `crates/cad-app/src/tests/drawing/hole.rs`：既有 `HoleInput` 字面量补
  `center_from_point: false`；把 fake/工具（`HoleCall`、`hole_fixture`、
  `hole_fixture_with`、`select`、`run_hole`、`stored_shell_id`、`BODY`）改为
  `pub(crate)` 供同目录新测试复用；为保持 1000 行上限，仅移除了若干测试函数前
  的空行（未改断言）。既有旧形式测试（含 CBORE/CSINK、拒绝、Viewer、busy）保持不变。
- 新增 `crates/cad-app/src/tests/drawing/hole_point.rs`（在
  `crates/cad-app/src/tests/drawing/mod.rs` 注册 `mod hole_point;`）：
  - 点形式等价于旧形式 `HOLE <point x> <point y> <d> <depth>` 的切割调用：
    比较 `FakeHoleModeler` 记录的 `Extrude`/`Subtract` 序列完全相等；验证圆心
    来自点、点 `z` 不参与（`top_z` 仍为体顶）、占位 `x/y = NaN` 不参与、一次
    revision、实体数不变、`hole.applied`、一次 Undo 恢复 shell id 0。
  - 点形式 + `CSINK`（`HOLE POINT 8 THROUGH CSINK 14 90` 语义：锥台与主孔圆心
    都是点坐标）与点形式 + `CBORE`（沉头与主孔圆心都是点坐标）。
  - 点在体包围盒外 → `hole.outside_body`，零 kernel/零 revision/零 undo。
  - 12 种非法选择（空、仅体、仅点、两点、两体、点+非体、体+线、点+整组件、
    子元素、块实例成员、纸张空间点、外文档 ref）→ `hole.point_selection`，
    零 kernel/零 revision/零 undo。
  - Viewer 模式点形式 → `PermissionDenied`，零 kernel/零写入。
- `crates/cad-ui-core/src/session/tests/tests_commands/hole_arguments.rs`：
  - 既有期望值补 `center_from_point: false`；
  - 新增点形式解析成功：`POINT 8 6`、`point 8 through`、`PoInT 8 6 CBORE 14 2`、
    `POINT 8 THROUGH CSINK 14 90`（字段 `center_from_point: true`、`x/y = 0.0`），
    以及语法层接受 `CSINK ... 200`（宿主拒绝角度范围）；
  - 新增点形式拒绝：缺参/多参、非数字主直径/深度、非正直径/深度、超上限深度、
    CBORE/CSINK 缺参/多参/数值非法、互斥组合，且缺参消息含 `HOLE POINT`。
- `apps/desktop-ui/test/mechanical-hole.test.ts`：
  - `holeCommand` 点形式构造（无附加、CBORE、CSINK、THROUGH、非法 X/Y 不阻断、
    仍拒绝非法直径/深度/沉头值、CBORE+CSINK 互斥）；
  - `ARGUMENT_COMMANDS.HOLE.parse` 准入/拒绝点形式；
  - 面板源码断言（`useSelectedPoint` 默认 false、复选项与提示键、X/Y 禁用表达式、
    命令构造带上第 8 参数）；
  - i18n 键清单新增 `hole.use_point`、`hole.point_hint`。

## 前端面板（`HolePanel.tsx`）与 i18n

- 新增 state `useSelectedPoint`，默认 `false`；新增复选框
  `t('hole.use_point')`（“使用选中的草图点” / “Use the selected sketch point”）。
- 勾选后：X/Y 输入 `disabled`（值不发送，`holeCommand` 在点形式不解析 X/Y），
  命令变为 `HOLE POINT <diameter> <depth|THROUGH> [CBORE ...|CSINK ...]`；
  显示 `t('hole.point_hint')` 说明需要恰好选中一个精确实体与一条模型空间草图点。
- 未勾选：命令文本与旧版逐字相同（`HOLE <x> <y> ...`），X/Y 保持可编辑。
- 本地校验：`baseCommand`/`command` 都传入 `useSelectedPoint`；基础值非法用既有
  `hole.invalid`（文案更新为“圆心（或选中的草图点）”），CBORE/CSINK 仍用
  `hole.invalid.cbore` / `hole.invalid.csink`；`command === null` 时不派发 IPC。
- 宿主拒绝仍原文显示在 `role="alert"`；仍只有唯一一次
  `invoke('cad_command', { command })`；`blank || busy` 禁用提交；无新增
  CSS/存储/IPC/持久化。
- i18n（`crates/cad-ui-core/i18n/{zh-CN,en}.json` 成对新增，键集一致）：
  新增 `hole.use_point`、`hole.point_hint`；更新 `hole.hint`（提及 `HOLE POINT`
  点形式与需选中一个体+一条草图点）与 `hole.invalid`（提及选中的草图点）。

## 改动文件

Rust：

- `crates/cad-app/src/command_payload/payload_extra/hole.rs` — `HoleInput` 新增
  `pub center_from_point: bool`；文档说明 `POINT` 形式与 `x/y` 占位。
- `crates/cad-app/src/app_hole.rs` — 新增 `hole_point_selection`（两 ref 解析、
  精确体+点识别、`hole.point_selection` 稳定拒绝）；点形式覆盖坐标后复用既有
  校验/切割/提交路径；模块与命令文档更新。
- `crates/cad-ui-core/src/session/commands/hole_grammar.rs` — 抽取
  `parse_extra`/`parse_values`；新增 `POINT` 3/6 token 解析；旧形式消息逐字保留。
- `crates/cad-ui-core/src/session/tests/tests_commands/hole_arguments.rs` — 既有
  字面量补字段；新增点形式成功/拒绝测试。
- `crates/cad-app/src/tests/drawing/hole.rs` — 既有字面量补字段；共享 fake/工具
  改 `pub(crate)`；若干空行移除以保持 ≤1000 行。
- `crates/cad-app/src/tests/drawing/hole_point.rs`（新） — 点形式 fake-modeler
  契约测试。
- `crates/cad-app/src/tests/drawing/mod.rs` — 注册 `mod hole_point;`。

前端：

- `apps/desktop-ui/src/domains/mechanical/hole.ts` — `holeCommand` 第 8 参数
  `useSelectedPoint` 与点形式构造。
- `apps/desktop-ui/src/domains/mechanical/HolePanel.tsx` — 点形式复选框、
  X/Y 禁用、点提示、命令构造接线。
- `apps/desktop-ui/src/commands/argument-commands.ts` — `HOLE.parse` 同步
  `POINT` 3/6 token 形式（文件 983 行，<1000）。
- `apps/desktop-ui/test/mechanical-hole.test.ts` — 点形式/面板/i18n 断言。
- `crates/cad-ui-core/i18n/zh-CN.json`、`crates/cad-ui-core/i18n/en.json` —
  成对新增 `hole.use_point`、`hole.point_hint`；更新 `hole.hint`、`hole.invalid`。

文档：

- `docs/validation-mechanical-ui-r103-holepoint.md`（本文件）。

未修改命令 ID/名称/目录行/托盘/功能区/帮助中心计数/fixtures；未新增依赖或 patch。

## 主控验证命令（全部 NOT RUN）

```bash
set -o pipefail
cd /home/zenglanmu/sources/rust/yacr-worktrees/r103-holepoint
cargo test -p cad-ui-core hole_arguments --locked
cargo test -p cad-ui-core hole --locked
cargo test -p cad-app hole --locked
cargo test -p cad-app hole_point --locked
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
(cd apps/desktop-ui && node --test \
  test/mechanical-hole.test.ts \
  test/mechanical-entrypoints.test.ts \
  test/mechanical-domain.test.ts \
  test/mechanical-help-center.test.ts \
  test/mechanical-help-simplified.test.ts \
  test/mechanical-simplified-commandmanager.test.ts \
  test/command-domains.test.ts \
  test/zoom-argument.test.ts \
  test/point-display-sysvar.test.ts \
  test/zoom-window-previous.test.ts)
(cd apps/desktop-ui && npm test && npm run build)
```

说明：`cargo test -p cad-app hole --locked` 会同时匹配
`tests::drawing::hole` 与 `tests::drawing::hole_point`（若测试过滤按子串）；
`hole_point` 单独命令用于显式点名。两条都可运行，按主控环境过滤行为为准。

## 风险点

1. **未编译/未测试**：Rust 与 TS 改动均未在本 lane 编译或运行；重点风险包括
   `HoleInput` 新字段的所有构造点、`hole_point.rs` 对 `super::hole::*` 的可见性、
   `hole_point_selection` 的借用/闭包推断、`HoleCall` 与 `Option` 类型推导、
   `holeCommand` 第 8 参数与 `HolePanel` TS 类型、以及 `argument-commands.ts`
   点形式分支的 `parts[0]?.toUpperCase()` 类型窄化。
2. **选择判定**：点形式把所有 `hole_target` 拒绝（非精确实体、非实体 type key、
   `BodyKind` 非 Solid、非模型空间等）统一映射为 `hole.point_selection`，而没有
   保留旧细腻码（`hole.not_exact` / `hole.not_a_solid` 等）。这是按“点形式要求
   恰好一个体+一条点”的语义选定；若主控期望保留细分码，需要调整测试与实现。
3. **块/实例识别**：通过 `instance` 路径、`sub_element` 与 `space` 过滤；若未来
   选择模型允许顶层 `Block` 空间实体直接进入 selection 或块成员以 Model 空间
   存储，需要重新核对本判定。当前测试覆盖了 instance 路径、纸张空间点与 INSERT
   整组件。
4. **点 z 语义**：点 `z` 被忽略，`top_z` 仍取目标体显示包围盒 `max.z`；若用户
   期望孔从点所在高度或面法向出发，属于后续 Hole Wizard 语义，不在本轮。
5. **显示包围盒 vs 精确体**：`outside_body` 仍用 `body_display_bounds`（顶点显示
   包围盒），点落在包围盒内但不在实体材料内（例如 L 形缺口）不会被几何拒绝；
   与旧形式一致。真实实体顶面/空腔、锥台与圆柱共面布尔、性能均 **NOT VERIFIED**。
6. **fake modeler**：`hole_point.rs` 只证明命令层把点坐标送入与显式形式相同的
   fake 调用序列；真实等价性依赖 `hole.rs` 已验证的 fake 契约和内核接口未变。
7. **测试文件行数**：`crates/cad-app/src/tests/drawing/hole.rs` 当前正好 **1000 行**
   （上限 1000）；后续再加内容必须先拆分。`argument-commands.ts` 当前 983 行，
   也接近上限。
8. **前端测试范围**：点形式面板行为只有源码/纯函数断言，没有 DOM 点击、真实
   WebView、桌面/Rust IPC 或截图证据；文档中的点形式提示与禁用逻辑需真实界面
   交互复核（本轮 **NOT VERIFIED**）。
9. **精确文案/计数**：`hole.hint`/`hole.invalid` 文案更新；未发现其他测试对这两条
   文案做逐字断言，若帮助中心或精确清单测试引用旧文案需同步。
10. **默认不勾选**：面板默认仍为显式 X/Y 形式，点形式必须用户勾选并先在视口
    选中“一个精确体 + 一条草图点”；不勾选时行为与旧版逐字一致。
