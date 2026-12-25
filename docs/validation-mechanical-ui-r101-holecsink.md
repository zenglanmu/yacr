# 第 101 轮机械设计域：`HOLE` 锥形沉头（CSINK）选项

分支：`solidworks/r101-holecsink`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r101-holecsink`，基于 main `b5d282354`，
含第 100 轮全部工作）。

**本 lane 的全部验证（测试/构建/tsc/截图/门禁脚本）均为 NOT RUN**：只编辑了源码、
测试与文档，所有编译、测试与门禁由主控统一运行。格式化方面仅对本轮编辑的 Rust
文件执行过 `rustfmt --edition 2021`（与仓库工具链 1.99.1 的 `rustfmt 1.10.0` 相同），
未运行 `cargo fmt --all -- --check`。

## 范围与证据边界

- 本轮把 `HOLE` 扩展为可选的锥形沉头（countersink）：仍是真实布尔切除，不做
  Hole Wizard 的草图点、面法向、螺纹规格或标准紧固件表。
- 无 schema / `.ymodel` minor / 命令 ID / 命令名称 / 持久化 / 文档目录行变更；
  `HOLE` 仍是 Work-only，Viewer 由既有 `requires_work_mode` 拒绝。
- Rust 契约测试继续使用 **fake** `FakeHoleModeler`（本轮扩展为记录
  `SolidOperation::Primitive { spec: PrimitiveSpec::Cone }`）；它不是真实
  solidkernel 结果。真实内核上锥台与主孔/顶面的共面布尔、显示包围盒顶部与精确
  顶面的差异、性能均 **NOT VERIFIED**。
- 前端测试为 Node 源码/纯函数契约测试，没有浏览器渲染、截图、GPU 或像素证据。

## 语法

```
HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> | CSINK <diameter> <angle>]
```

- 基本四 token 形式完全不变；七 token 形式的第 5 token 为 `CBORE` 或 `CSINK`
  （大小写不敏感），二者互斥且一次只能出现一个（只有 7 token 一种扩展形式）。
- `cad-ui-core` 语法解析（`crates/cad-ui-core/src/session/commands/hole_grammar.rs`）
  只做 token 级检查与单值域检查，返回稳定码：
  - `hole.invalid_payload`：token 数量不是 4 或 7，或第 5 个 token 不是
    `CBORE`/`CSINK`；消息更新为
    `HOLE needs <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> | CSINK <diameter> <angle>]`。
  - `hole.coordinate` / `hole.diameter` / `hole.depth`：与第 100 轮不变。
  - `hole.counterbore_diameter` / `hole.counterbore_depth`：与第 100 轮不变。
  - `hole.countersink_diameter`：锥口直径（顶面孔口直径）非数字、非有限或非正。
  - `hole.countersink_angle`：锥角非数字、非有限或非正。
- 语法层**不**检查锥口直径 > 主孔直径，也**不**检查 `0 < angle < 180`；跨值/范围
  语义由宿主 `cad-app` 拒绝（`hole.countersink_diameter`、
  `hole.countersink_angle`，见下节）。因此 `HOLE 1 2 10 5 CSINK 16 200` 在语法层
  被接受、由宿主拒绝；该分工由 `hole_arguments.rs` 与前端解析测试钉住。
- 前端 `ARGUMENT_COMMANDS.HOLE.parse` 同步 4 或 7 token，第 5 token 接受
  `CBORE` 或 `CSINK`（大小写不敏感），第 6/7 token 为正十进制；同样不检查
  跨值/角度范围。

## 宿主校验（`crates/cad-app/src/app_hole.rs`）

顺序：既有 payload / 坐标 / 主孔直径 / 主孔盲深校验**原样保留且顺序不变**；随后
检查 CBORE 与 CSINK 是否同时存在，再校验 `counterbore`（原样），最后校验
`countersink`。所有校验发生在选择解析、kernel 调用或事务之前。

| 码 | 条件 | 消息要点 |
|---|---|---|
| `hole.counterbore_csink` | `counterbore` 与 `countersink` 同时为 `Some`（仅 payload 直构可达） | `CBORE and CSINK are mutually exclusive; give at most one` |
| `hole.countersink_diameter` | 锥口直径非有限，或不大于主孔直径 | `the countersink diameter must be finite and larger than the hole diameter <main>, got <value>` |
| `hole.countersink_angle` | 锥角非有限、`<= 0` 或 `>= 180` | `the countersink angle must be finite and strictly between 0 and 180 degrees, got <value>` |
| `hole.countersink_depth` | 派生锥深 `h` 非有限、`<= 0` 或 `> MAX_EXTRUDE_DISTANCE`（典型：角度过小） | `the countersink depth <h> must be finite, positive and at most 1000000 (check the angle <angle>)` |
| `hole.countersink_depth` | 主孔为盲孔（`depth: Some`）且 `h >= 主孔 depth` | `the countersink must be shallower than the blind hole` |

- 稳定互斥码选定为 **`hole.counterbore_csink`**（文档与测试钉住）。
- 主孔为 `THROUGH`（`depth: None`）时，`h` 不受 body 显示包围盒高度限制，只要求
  有限、正且不超过 `MAX_EXTRUDE_DISTANCE`；即锥台可穿过材料后再切主通孔。
- 其余既有拒绝保持：`hole.invalid_payload`、`hole.coordinate`、`hole.diameter`、
  `hole.depth`、`hole.counterbore_*`、`hole.outside_body`、`hole.target_empty`、
  `hole.selection_required` / `hole.not_a_solid` / `hole.selection_multiple` /
  `hole.not_addressable` / `hole.not_exact` / `hole.not_model_space` /
  `hole.selection_changed`、`hole.distance_invalid`、`hole.kernel_busy`、
  `unsupported-runtime: solid-modeler`、Viewer 的 `PermissionDenied`。
- 任一 CSINK 校验失败都发生在 kernel 之前：零 kernel 调用、零 revision、零写入、
  零撤销。

## 锥台几何公式与切割顺序

设 `r_hole = input.diameter / 2`、`R_csink = countersink.diameter / 2`、
`h = (R_csink - r_hole) / tan((countersink.angle / 2).to_radians())`。

- 用 `SolidOperation::Primitive { spec: PrimitiveSpec::Cone { origin, radius_bottom, radius_top, height } }`
  构造锥台刀具，锥轴 +Z：
  - `origin = (x, y, top_z - h)`；
  - `radius_bottom = r_hole`（在 `z = top_z - h` 的小圆）；
  - `radius_top = R_csink`（在 `z = top_z` 的大圆，即顶面孔口）；
  - `height = h`。
- 因为 `R_csink > r_hole` 且 `0 < angle < 180`，`tan(angle/2) > 0`、`h > 0`；由校验
  保证 `h` 有限且在 `(0, MAX_EXTRUDE_DISTANCE]` 内。

调用顺序：

1. **无 CBORE/CSINK**：与第 100 轮实现完全一致，只记录 1 次 `ExtrudeProfile`
   + 1 次 `Boolean Subtract`（共 2 次 `execute_solid`）。
2. **CBORE**：`ExtrudeProfile`（沉头圆柱）→ `Subtract` → `ExtrudeProfile`（主孔）
   → `Subtract`（2 Extrude + 2 Subtract，共 4 次，无 `Primitive`）。
3. **CSINK**：
   1. `Primitive(Cone)`：上述锥台刀具；
   2. `Boolean Subtract { left: target.brep, right: cone_cutter }` →
      intermediate B-rep；
   3. `ExtrudeProfile`：圆心 `(x, y, top_z)`、半径 `r_hole`、方向 -Z、距离主孔深度
      （盲深或通孔距离 `height + max(height * 0.25, 1.0)`）；
   4. `Boolean Subtract { left: intermediate, right: main_cutter }` → 最终 B-rep。
   共 4 次 `execute_solid`（1 Primitive + 1 Extrude + 2 Subtract）。

- 只有最终 B-rep 经既有尾部逻辑 `solid_body` + `begin_drawing_transaction("hole")`
  + `publish_candidate` 一次 patch 替换目标实体行（同 id/layer/space/draw order/
  type key），一事务一步撤销；两个中间结果不落库、不产生额外撤销步。
- kernel 失败/不支持/意外 Mass 的包装沿用既有 `SolidOutcome` 分支，重复解包抽成
  局部 helper `body_answer` / `subtract_body`；`subtract_cylinder` 与新增
  `subtract_cone` 均复用它们。`hole.unexpected_mass` 文本对 extrusion 保持
  `the modeler answered an extrusion with mass properties`，对 subtract 保持
  `the modeler answered the subtract with mass properties`。
- 成功诊断仍为 `hole.applied`；无 CBORE/CSINK 文本原样，CBORE 仍追加
  ` with a counterbore of diameter <d> and depth <depth>`，CSINK 追加
  ` with a countersink of diameter <d> and angle <angle>`。

## 前端（`HolePanel`）

- `apps/desktop-ui/src/domains/mechanical/hole.ts` 的 `holeCommand` 扩展为
  `holeCommand(x, y, diameter, depth, through, counterbore?, countersink?)`：
  - 旧调用（不传或传 `null`/`undefined` 两个可选参数）输出与旧实现逐字符相同；
  - `counterbore` 非空 → ` CBORE <diameter> <depth>`（行为不变）；
  - `countersink` 非空 → ` CSINK <diameter> <angle>`，要求锥口直径有限正数、
    锥角为有限且满足 `0 < angle < 180`；否则返回 `null`（本地不派发）；
  - 两者**同时**非空 → 返回 `null`（互斥，本地不派发）；
  - 数字格式化沿用既有 `finite` / 模板字符串方式。
- `HolePanel.tsx`：
  - 保留“沉头孔（CBORE）”复选框与“沉头直径/深度”输入，新增“锥形沉头（CSINK）”
    复选框与“锥口直径”“锥角（度）”输入；三个复选框组中 CBORE 与 CSINK 互斥：
    勾选任一即清除另一个；
  - 新增四个 state 默认 `false`/`''`/`''`，**不伪造**锥口直径/锥角默认值；未勾选
    CSINK 时向 `holeCommand` 传 `null`（不发送 CSINK），且锥口直径/锥角输入
    `disabled={!countersink}`；
  - 命令构造：`holeCommand(x, y, diameter, depth, through, counterbore ? {...} : null, countersink ? {...} : null)`；
  - 本地非法提示：基础值非法用既有 `hole.invalid`；CBORE 选中且值非法用
    `hole.invalid.cbore`；CSINK 选中且值非法用新键 `hole.invalid.csink`；
    `command === null` 时不派发 IPC；
  - 宿主拒绝仍原文显示在 `role="alert"`；仍只有唯一一次
    `invoke('cad_command', { command })`；`blank || busy` 禁用提交；无新增
    CSS/存储/IPC/持久化。
- i18n（两个目录成对新增；键集一致；`check-i18n.py` 键集相等）：
  新增 `hole.countersink`、`hole.countersink_diameter`、`hole.countersink_angle`、
  `hole.invalid.csink`；`hole.hint` 更新为提及 `CSINK` 锥台与互斥约束。

## 改动文件

Rust：

- `crates/cad-app/src/command_payload/payload_extra/hole.rs` — 新增
  `HoleCountersink { diameter, angle }`（`Debug, Clone, Copy, PartialEq`）；
  `HoleInput` 新增 `pub countersink: Option<HoleCountersink>`，仍为 Copy；文档更新。
- `crates/cad-app/src/lib.rs` — 根导出新增 `HoleCountersink`。
- `crates/cad-app/src/app_hole.rs` — CSINK 校验（互斥、直径、角度、派生锥深、
  盲孔深度）、`subtract_cone`、`body_answer`/`subtract_body` 局部 helper、
  CSINK 切割顺序、诊断追加；模块文档更新。
- `crates/cad-app/src/tests/drawing/hole.rs` — `FakeHoleModeler` 接受并记录
  `SolidOperation::Primitive`（`HoleCall::Primitive { spec }`）；既有 `HoleInput`
  字面量补 `countersink: None`；新增 CSINK 成功（Cone 参数、1 Primitive +
  1 Extrude + 2 Subtract 顺序、中间体、一次撤销）、THROUGH 不受 body 高度限制、
  全量拒绝（零 kernel/零写入/零撤销，含互斥 `hole.counterbore_csink`）测试。
- `crates/cad-ui-core/src/session/commands/hole_grammar.rs` — 解析 4 或 7 token，
  第 5 token 接受 `CBORE`/`CSINK`；新增 `hole.countersink_diameter` /
  `hole.countersink_angle` 语法级拒绝；token 数错误消息含 CSINK。
- `crates/cad-ui-core/src/session/drawing_arguments/hole_argument.rs` — 文档注释
  更新（行为不变）。
- `crates/cad-ui-core/src/session/tests/tests_commands/hole_arguments.rs` — 既有
  `HoleInput` 期望值补 `countersink: None`；原 `CSINK` 拒绝行改为成功；新增
  CSINK 成功（含大小写、THROUGH）与拒绝（token、互斥、数值）用例；钉住语法层
  接受正角度 `200` 而由宿主拒绝范围。
- `crates/cad-ui-core/i18n/{zh-CN,en}.json` — 成对新增四个 `hole.*` 键并更新
  `hole.hint`。

前端：

- `apps/desktop-ui/src/domains/mechanical/hole.ts` — 可选 csink 参数、本地校验
  与 CBORE/CSINK 互斥。
- `apps/desktop-ui/src/domains/mechanical/HolePanel.tsx` — CSINK 复选框、
  锥口直径/锥角输入、互斥切换、禁用逻辑、新无效提示键、命令构造。
- `apps/desktop-ui/src/commands/argument-commands.ts` — `HOLE.parse` 接受 4 或
  7 token（第 5 token 为 `CBORE` 或 `CSINK`）。
- `apps/desktop-ui/test/mechanical-hole.test.ts` — 精确命令构造、CSINK 分支与
  拒绝、互斥、语法准入、面板源码断言、i18n 键清单更新。

文档：

- `docs/validation-mechanical-ui-r101-holecsink.md`（本文件）。

未修改命令 ID/名称/目录行/托盘/功能区/帮助中心计数/fixtures；未新增依赖或 patch。

## 验证

**全部 NOT RUN**（本 lane 未运行任何 `cargo test`/`cargo build`/`cargo check`/
`cargo fmt --all -- --check`/`cargo clippy`/`npm test`/`npm run build`/`npx tsc`/
截图命令，也未运行 python 门禁脚本；以下均由主控运行）：

```bash
set -o pipefail
cd /home/zenglanmu/sources/rust/yacr-worktrees/r101-holecsink
cargo test -p cad-ui-core hole_arguments --locked
cargo test -p cad-ui-core hole --locked
cargo test -p cad-app hole --locked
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
  test/zoom-argument.test.ts)
(cd apps/desktop-ui && npm test && npm run build)
```

## 风险点

1. **未编译/未测试**：Rust 与 TS 改动均未在本 lane 编译或运行测试；重点风险是
   `PrimitiveSpec` 根导出路径（`cad_kernel_adapter::PrimitiveSpec`）、
   `SolidOperation::Primitive` 的匹配、`body_answer`/`subtract_body` 的生命周期
   推断、`HoleCountersink` 的根导出，以及前端 TypeScript 对 `counterbore`/
   `countersink` 的窄化；由主控 `cargo check`/clippy/`npm test` 确认。
2. **真实内核行为**：fake modeler 只验证调用序列与参数；锥台（顶部大圆在
   `top_z`、底部小圆在 `top_z - h`）先减、再减主圆柱在真实内核上会产生同轴共面
   布尔（锥台底面与主孔圆柱相交、锥台顶面与体顶面共面），其拓扑与数值稳定性
   **NOT VERIFIED**。`radius_bottom = r_hole` 使锥台底部与主孔同半径，交集处可能
   退化为零厚度边；若真实内核需要余量或顺序调整，属于语义变更需另行决定。
3. **角度/深度语义**：角度范围 `(0, 180)` 在宿主拒绝；语法层与前端语法解析只要求
   有限正数。派生 `h` 要求有限、正且 `<= MAX_EXTRUDE_DISTANCE`，否则
   `hole.countersink_depth`；盲孔要求严格 `h < depth`（等于也拒绝）。这些语义
   由 `hole.rs` 测试钉住。
4. **互斥码**：选定 `hole.counterbore_csink`（payload 直构同时给两者时）；正常
   `HOLE` 命令行只有 7 token 形式，语法上无法产生两者同时存在。若主控/下游期望
   另一码需同步调整测试与文档。
5. **UI 默认值**：勾选 CSINK 后锥口直径/锥角默认为空、必须用户填写，不自动推算；
   面板源码断言依赖变量命名，后续重构需同步测试。
6. **测试文件接近上限**：`crates/cad-app/src/tests/drawing/hole.rs` 当前 **996 行**
   （上限 1000），后续再往该文件加测试前需先拆分或压缩；`app_hole.rs` 约 517 行。
7. **帮助中心/精确清单**：未新增面板/功能区/帮助中心行，`draw.kind.hole.hint`
   与 `ARGUMENT_COMMANDS` 键序未变，因此未更新精确计数测试；若主控发现其他精确
   计数引用 `HOLE` 语法/文案，需要按新事实更新。
8. **诊断消息**：无 CBORE/CSINK 的 `hole.applied` 文本保持原样；CSINK 追加说明。
   若下游有精确文本快照（当前未发现），需同步。
