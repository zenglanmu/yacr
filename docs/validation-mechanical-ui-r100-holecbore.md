# 第 100 轮机械设计域：`HOLE` 沉头孔（CBORE）选项

分支：`solidworks/r100-holecbore`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r100-holecbore`，基于
`be62a7439`）。

**本 lane 的全部验证（测试/构建/tsc/截图/门禁脚本）均为 NOT RUN**：只编辑了源码、
测试与文档，所有编译、测试与门禁由主控统一运行。

## 范围与证据边界

- 本轮把 `HOLE` 扩展为可选的沉头孔（counterbore）：仍是真实布尔切除，不做
  Hole Wizard 的草图点、面法向、锪锥孔（countersink）、螺纹规格或标准紧固件表。
- 无 schema / `.ymodel` minor / 命令 ID / 命令名称 / 持久化变更；`HOLE` 仍是
  Work-only 的 `CadId::Extended(Hole)`，Viewer 由既有 `requires_work_mode` 拒绝。
- Rust 契约测试继续使用 **fake** `FakeHoleModeler`（记录 `ExtrudeProfile` /
  `Boolean Subtract` 调用并返回手写 B-rep）；它不是真实 solidkernel 结果。真实
  内核上沉头阶梯肩部/共面顶盖的布尔行为、显示包围盒顶部与精确顶面的差异、
  性能均 **NOT VERIFIED**。
- 前端测试为 Node 源码/纯函数契约测试，没有浏览器渲染、截图、GPU 或像素证据。

## 语法

```
HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth>]
```

- 基本四 token 形式完全不变（旧命令与旧测试保持通过）。
- 可选尾随 `CBORE <diameter> <depth>`：`CBORE` 关键字大小写不敏感（如 `cbore`、
  `CbOrE`），位于第 5 个 token；`CBORE` 后必须恰好两个数值 token，缺值或多余
  token 均按语法拒绝。
- `cad-ui-core` 语法解析（`crates/cad-ui-core/src/session/commands/hole_grammar.rs`）
  只做 token 级检查，返回既有稳定码：
  - `hole.invalid_payload`：token 数量不是 4 或 7，或第 5 个 token 不是 `CBORE`；
    消息含新语法 `HOLE needs <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth>]`。
  - `hole.coordinate`：`x`/`y` 非有限数字（不变）。
  - `hole.diameter`：主孔直径非有限或非正（不变）。
  - `hole.depth`：主孔深度不是 `THROUGH` 且非有限/非正/超过 `HOLE_MAX_DEPTH`
    （不变）。
  - `hole.counterbore_diameter`：沉头直径非数字、非有限或非正。
  - `hole.counterbore_depth`：沉头深度非数字、非有限、非正或超过
    `HOLE_MAX_DEPTH`（1_000_000）。
- 跨值约束（沉头直径必须大于主孔直径、盲孔沉头必须比主孔浅）由宿主
  `cad-app` 判定（见下节），这与既有分工一致：语法层只管 token 形状与单值域，
  宿主负责选择、包围盒等语义以及跨值规则。前端 `ARGUMENT_COMMANDS.HOLE.parse`
  只做与语法层同级的形状准入（4 或 7 token、第 5 token 为 `CBORE`、各数值有限
  正数），跨值规则仍由宿主拒绝并原文显示。

## 宿主校验（`crates/cad-app/src/app_hole.rs`）

顺序：既有 payload / 坐标 / 主孔直径 / 主孔盲深校验**原样保留且顺序不变**，之后
才校验 `counterbore`（在任何选择解析、kernel 调用或事务之前），因此既有拒绝码
与诊断文本不变。`counterbore` 存在时：

| 码 | 条件 | 消息要点 |
|---|---|---|
| `hole.counterbore_diameter` | 沉头直径非有限，或不大于主孔直径 | `the counterbore diameter must be finite and larger than the hole diameter <main>, got <value>` |
| `hole.counterbore_depth` | 沉头深度非有限、`<= 0` 或 `> MAX_EXTRUDE_DISTANCE` | `the counterbore depth must be finite, positive and at most 1000000, got <value>` |
| `hole.counterbore_depth` | 主孔为盲孔（`depth: Some`）且 `cbore.depth >= 主孔 depth` | `the counterbore must be shallower than the blind hole` |

- 主孔为 `THROUGH`（`depth: None`）时，沉头深度只要求有限、正且不超过
  `MAX_EXTRUDE_DISTANCE`，可以大于 body 显示包围盒高度。
- 其余既有拒绝保持：`hole.invalid_payload`、`hole.coordinate`、`hole.diameter`、
  `hole.depth`、`hole.outside_body`、`hole.target_empty`、
  `hole.selection_required` / `hole.not_a_solid` / `hole.selection_multiple` /
  `hole.not_addressable` / `hole.not_exact` / `hole.not_model_space` /
  `hole.selection_changed`、`hole.distance_invalid`、`hole.kernel_busy`、
  `unsupported-runtime: solid-modeler`、Viewer 的 `PermissionDenied`。
- cbore 任一校验失败都发生在 kernel 之前：零 kernel 调用、零 revision、零写入、
  零撤销。

## 切割顺序与事务

- 无 `counterbore`：与原实现完全一致，只记录 1 次 `ExtrudeProfile`（圆心
  `(x, y, top_z)`、半径 `diameter/2`、方向 -Z、距离为盲深或通孔距离）和 1 次
  `Boolean Subtract { left: target.brep, right: cutter }`，共 2 次
  `execute_solid`。重复的“挤圆柱 + 减去”抽成文件内局部 helper
  `subtract_cylinder`，调用顺序、参数与诊断内容保持不变。
- 带 `counterbore`：
  1. `ExtrudeProfile`：圆心 `(x, y, top_z)`、半径 `counterbore.diameter/2`、方向
     -Z、距离 `counterbore.depth`；
  2. `Boolean Subtract { left: target.brep, right: cbore_cutter }` →
     intermediate B-rep；
  3. `ExtrudeProfile`：同一圆心/顶面、半径 `diameter/2`、方向 -Z、距离主孔深度
     （盲深或通孔距离 `height + max(height * 0.25, 1.0)`）；
  4. `Boolean Subtract { left: intermediate, right: main_cutter }` → 最终 B-rep。
  共 4 次 `execute_solid`（2 次 Extrude + 2 次 Subtract），顺序固定为
  Extrude(cbore) → Subtract(cbore, target) → Extrude(main) →
  Subtract(main, intermediate)。
- 只有最终 B-rep 经现有尾部逻辑 `solid_body` + `begin_drawing_transaction("hole")`
  + `publish_candidate` 一次 patch 替换目标实体行（同 id/layer/space/draw order/
  type key），一事务一步撤销；intermediate 不落库、不产生额外撤销步。
- kernel 失败/不支持/意外 Mass 的包装沿用既有 `SolidOutcome` 分支
  （`solid.kernel_failed`、`<reason.code>: <reason.detail>`、
  `hole.unexpected_mass`）；任一阶段失败时不会进入 candidate/事务，因此不写任何
  东西。无 modeler 与 kernel busy 检查仍在首次 kernel 调用之前。
- 成功诊断仍为 `hole.applied`；无 cbore 时消息文本保持原样，有 cbore 时在末尾追加
  ` with a counterbore of diameter <d> and depth <depth>`。

## 前端（`HolePanel`）

- `apps/desktop-ui/src/domains/mechanical/hole.ts` 的 `holeCommand` 增加可选第 6
  参数 `counterbore?: { diameter, depth } | null`：
  - `null`/`undefined` → 输出与旧实现逐字符相同；
  - 非空 → 在旧行后追加 ` CBORE <diameter> <depth>`（数字规范化沿用既有
    `finite` / 模板字符串做法，不引入新格式器）；
  - 沉头直径/深度任一非有限或 `<= 0` → 返回 `null`（本地不派发）。
- `HolePanel.tsx`：
  - 新增“沉头孔”复选框（默认不勾选）与“沉头直径”“沉头深度”两个 number 输入；
    两个输入在复选框未勾选时 `disabled`；初始值为空字符串，**不自动伪造/推算**
    沉头数值（用户勾选后必须自行填写）。
  - 命令构造：未勾选时向 `holeCommand` 传 `null`，输出旧命令文本；勾选时传
    `{ diameter: counterboreDiameter, depth: counterboreDepth }`。
  - 本地非法提示：基础值非法（勾选与否）用既有 `hole.invalid`；基础值合法但勾选
    后沉头值非法用新键 `hole.invalid.cbore`。`command === null` 时不派发 IPC。
  - 宿主拒绝仍原文显示在 `role="alert"`；仍只有唯一一次
    `invoke('cad_command', { command })`；`blank || busy` 禁用提交；无新增
    CSS/存储/IPC。
- i18n（两个目录成对新增；键集一致）：
  `hole.counterbore`、`hole.counterbore_diameter`、`hole.counterbore_depth`、
  `hole.invalid.cbore`；`hole.hint` 文案更新为提及可选 `CBORE` 沉头圆柱。

## 改动文件

Rust：

- `crates/cad-app/src/command_payload/payload_extra/hole.rs` — 新增
  `HoleCounterbore { diameter, depth }`（`Debug, Clone, Copy, PartialEq`）；
  `HoleInput` 新增 `pub counterbore: Option<HoleCounterbore>`，仍为 Copy。
- `crates/cad-app/src/lib.rs` — 根导出新增 `HoleCounterbore`。
- `crates/cad-app/src/app_hole.rs` — cbore 校验、`subtract_cylinder` 局部 helper、
  cbore 先切后主孔的双布尔流程、诊断追加；模块文档更新。
- `crates/cad-app/src/tests/drawing/hole.rs` — 既有 `HoleInput` 字面量补
  `counterbore: None`；新增 cbore 双切除顺序/参数/中间体/一次撤销测试、THROUGH +
  cbore 任意正深度测试、cbore 全量拒绝测试（零 kernel/零写入/零撤销）。
- `crates/cad-ui-core/src/session/commands/hole_grammar.rs` — 解析可选尾随
  `CBORE`，新增 `hole.counterbore_diameter` / `hole.counterbore_depth` 语法级
  拒绝，token 数错误消息含新语法。
- `crates/cad-ui-core/src/session/drawing_arguments/hole_argument.rs` — 文档注释
  更新（行为不变）。
- `crates/cad-ui-core/src/session/tests/tests_commands/hole_arguments.rs` — 既有
  `HoleInput` 期望值补 `counterbore: None`；新增 CBORE 成功（含大小写）与拒绝
  用例。
- `crates/cad-ui-core/i18n/{zh-CN,en}.json` — 成对新增四个 `hole.*` 键并更新
  `hole.hint`。

前端：

- `apps/desktop-ui/src/domains/mechanical/hole.ts` — 可选 cbore 参数与本地校验。
- `apps/desktop-ui/src/domains/mechanical/HolePanel.tsx` — 复选框、两输入、禁用
  逻辑、新无效提示键、命令构造。
- `apps/desktop-ui/src/commands/argument-commands.ts` — `HOLE.parse` 接受 4 或
  7 token（第 5 token 为 `CBORE`，后两个为正数）。
- `apps/desktop-ui/test/mechanical-hole.test.ts` — 精确命令构造、cbore 分支与
  拒绝、语法准入、面板源码断言、i18n 键清单更新。

文档：

- `docs/validation-mechanical-ui-r100-holecbore.md`（本文件）。

未修改命令 ID/名称/目录行/托盘/功能区/帮助中心计数/fixtures；未新增依赖或 patch。

## 验证

**全部 NOT RUN**（本 lane 未运行任何 `cargo test`/`cargo build`/`cargo check`/
`cargo fmt --all -- --check`/`cargo clippy`/`npm test`/`npm run build`/`npx tsc`/
截图命令，也未运行 python 门禁脚本；以下均由主控运行）：

已运行的非编译/非测试操作仅有一项：对本次编辑的 Rust 文件执行
`rustfmt --edition 2021`（`app_hole.rs`、`payload_extra/hole.rs`、`lib.rs`、
`tests/drawing/hole.rs`、`hole_grammar.rs`、`hole_argument.rs`、
`hole_arguments.rs`；只做格式化，未编译、未运行测试）。

```bash
set -o pipefail
cd /home/zenglanmu/sources/rust/yacr-worktrees/r100-holecbore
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

1. **未编译/未测试**：Rust 与 TS 改动均未在本 lane 编译或运行测试；语法风险点
   主要是 `HoleCounterbore` 的根导出路径、`hole_grammar.rs` 的切片模式匹配与
   `app_hole.rs` 的 `&dyn SolidModeler` helper 签名，由主控 `cargo check`/clippy
   确认。已对编辑的 Rust 文件运行 rustfmt，但 `cargo fmt --all -- --check` 未运行。
2. **真实内核行为**：fake modeler 只验证调用序列与参数；先切沉头再切主孔在真实
   内核上会产生共面/同轴布尔（沉头底面与主孔圆柱相交），其拓扑与数值稳定性
   未验证。若真实内核需要余量或顺序调整，属于语义变更需另行决定。
3. **盲孔沉头严格小于主孔深度**：等于或大于均按
   `hole.counterbore_depth` 拒绝；`THROUGH` 主孔不限制沉头相对体高的大小（只受
   `MAX_EXTRUDE_DISTANCE` 约束）。这是本轮确定的语义并已由测试钉住。
4. **语法与宿主职责分工**：`hole_grammar.rs` 与前端 `ARGUMENT_COMMANDS.HOLE`
   只做 token 级形状/正数校验，不检查“沉头直径 > 主孔直径”或“盲孔沉头更浅”；
   这两条由宿主拒绝（前端会真正派发并由宿主返回稳定拒绝码并原文显示）。若希望
   在派发前本地拦截，需要另加前端校验与提示键。
5. **UI 默认值**：勾选沉头后默认两输入为空，必须用户填写；不自动推算数值。面板
   断言依赖 `mechanical-hole.test.ts` 的源码正则，若后续重构面板变量命名需同步。
6. **帮助中心/精确清单**：未新增面板/功能区/帮助中心行，`draw.kind.hole.hint`
   与 `ARGUMENT_COMMANDS` 键序未变，因此未更新 `ui-copy-clean-batch*` 计数与
   三个 `ARGUMENT_COMMANDS` 精确键序测试。若主控实际发现其他精确计数引用
   `HOLE` 语法/文案，需要按新事实更新。
7. **诊断消息**：无 cbore 的 `hole.applied` 文本保持原样；带 cbore 追加说明。
   若下游有精确文本快照（当前未发现），需同步。
