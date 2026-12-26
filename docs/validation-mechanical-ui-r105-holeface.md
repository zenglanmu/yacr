# 第 105 轮机械设计域：`HOLE FACE <diameter> <depth|THROUGH>`（沿选中平面面法向打孔）

分支：`solidworks/r105-holeface`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r105-holeface`，基于 main `aa2130555`，
含第 104 轮全部工作）。本文件只记录事实与边界。

**本 lane 的测试/编译/构建/tsc/截图/门禁脚本全部 NOT RUN**：只编辑了源码、测试与
文档，所有验证由主控统一运行。仅对编辑过的 Rust 文件执行过
`rustfmt --edition 2021`（与 r103 同做法），未运行 `cargo fmt --all -- --check`。

## 范围与证据边界

- `HOLE` 新增 **选中平面面法向** 形式：`HOLE FACE <diameter> <depth|THROUGH>`，
  孔心取选中 `brep:face:<shell>/<face>` 平面面的边界采样平均点（形心，世界坐标），
  切割方向沿该面的**向内法向**（外法向取反）。
- 这是 Hole Wizard 面选择的第一片：**只支持 `BrepSurface::Plane` 平面面**，**不接受
  CBORE/CSINK**（语法 6-token 形式与宿主直接负载都拒绝），不做螺纹孔规格/标准紧固件
  表，也不做面边界内判定或体内判定。
- 无 schema / `.ymodel` minor / 命令 ID / 命令名称 / 持久化 / 目录行 / 托盘 / 另
  修改；不新增 `CommandId` 或 `CommandPayload` 变体，只给 `HoleInput` 增加字段
  `center_from_face: bool`。`HOLE` 仍 Work-only，Viewer 由既有
  `requires_work_mode` 拒绝。
- Rust 契约测试使用本 lane 自有的 fake modeler（`hole_face.rs`）记录
  `ExtrudeProfile`/`Transform`/`Boolean Subtract` 调用；它不是真实 solidkernel
  结果。**真实内核上 `Transform` + `Subtract` 的朝向/精度/布尔行为、真实面选择交互、
  性能均 NOT VERIFIED。**
- 前端测试为 Node 源码/纯函数契约测试，没有浏览器渲染、截图、GPU 或像素证据；
  面板互斥勾选、禁用与提示只有源码断言，没有真实 WebView/浏览器交互证据。

## 语法（`hole_grammar.rs` / 前端 `ARGUMENT_COMMANDS.HOLE.parse`）

```
HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> | CSINK <diameter> <angle>]
HOLE POINT <diameter> <depth|THROUGH> [CBORE <diameter> <depth> | CSINK <diameter> <angle>]
HOLE FACE <diameter> <depth|THROUGH>
```

- 旧 4/7 token 形式与 `POINT` 3/6 token 形式**逐字不变**。
- `FACE` 形式：首 token 大小写不敏感为 `FACE` 时进入面形式；`parts[1..]` 必须恰好
  是 `[diameter, depth]`（3 token）。`x`/`y` 不在面形式语法中，
  `HoleInput.x/y = 0.0` 占位，`center_from_face = true`，`counterbore`/
  `countersink` 必为 `None`。
- 稳定码（语法层）：
  - `hole.invalid_payload`：缺参/多参（含 6-token 带 `CBORE`/`CSINK` 的 FACE 形式）、
    主孔直径或深度 token 非数字；消息含
    `HOLE FACE only accepts <diameter> <depth|THROUGH>; it does not take CBORE or CSINK`
    （前端 `parse` 同步拒绝带 CBORE/CSINK 的 FACE 形式）。
  - `hole.diameter`：数值但非有限正数。
  - `hole.depth`：数值但非有限、非正或超过 `HOLE_MAX_DEPTH`（`1_000_000`）。
- `POINT`/`FACE` 首 token 互斥：`HOLE POINT ... FACE ...` 不存在（均按非法形状
  `hole.invalid_payload` 拒绝）。
- 前端 `holeCommand(...)` 新增第 9 个可选参数 `useSelectedFace = false`：
  - `false`/省略 → 旧输出逐字符相同；
  - `useSelectedFace = true` 且 `useSelectedPoint = false` → 输出
    `HOLE FACE <diameter> <depth|THROUGH>`，不解析/不使用 `x`/`y`，不校验也不追加
    `CBORE`/`CSINK`（本地校验忽略它们）；
  - 两个标志同时为 `true` 时点形式优先（面板保证互斥）；
  - 仍校验直径与盲深/THROUGH。

## 宿主选择与几何（`crates/cad-app/src/app_hole.rs`）

面形式（`input.center_from_face == true`）：

1. 负载校验：`center_from_point && center_from_face` → `hole.invalid_payload`；
   `counterbore.is_some() || countersink.is_some()` → 稳定
   `hole.face_feature: the face form of HOLE does not take CBORE or CSINK`；
   面形式不校验 `x`/`y` 占位值；随后仍走既有 diameter/depth（及无 counterbore/
   countersink 时的）校验。
2. 选择解析（`hole_face_selection`）：
   - `session.selection.refs()` 必须**恰好一个** ref；
   - `reference.document == command.document`（当前文档）；
   - `reference.instance.0.is_empty()`（无块实例路径）；
   - 实体存在、`space == SpaceId::Model`、几何为 `SemanticGeometry::Body3d`、
     `body.kind == BodyKind::Solid` 且 `body.exact_brep()` 有精确 B-rep；
   - `sub_element.source_key` 必须是 `brep:face:<shell>/<face>`（`<shell>`/
     `<face>` 解析为 `u32`），并按 `resolve_mate_ref` 同样方式在 `brep.shells` /
     `shell.faces` 中按 id 查找；
   - 以上任一不满足或找不到 shell/face → `hole.face_selection`（英文说明需要恰好
     一个精确体的平面面）；
   - 面表面必须是 `BrepSurface::Plane { origin, normal, .. }`，否则
     `hole.face_plane: the HOLE FACE selection must be a planar face`。
   - `placement = brep.placement.unwrap_or_else(BrepPlacement::identity)`。
3. 外法向/向内：外法向 = `placement.apply_direction(normal)`，若 `face.reversed`
   先把 `normal` 取反，再 `normalized`（与 `resolve_mate_ref` 的 Face 规则一致）；
   归一化失败（零向量）→ `hole.face_selection`。向内方向 = 外法向取反。
4. 形心（局部 helper `face_centroid(face, placement)`）：遍历 `face.loops` 的每个
   `BrepCurve`，`Line` 取 `start`/`end`、`Circle` 取 `center`（全为 Circle 时平均
   即圆心）、`Arc` 取 `start`/`end`，可取样点应用 `placement` 到世界坐标后取平均；
   无任何取样点 → `hole.face_empty: the selected face has no boundary points to place
   the hole on`；平均后坐标非有限也按 `hole.face_empty` 拒绝。当前 `cad-domain`
   的 `BrepCurve` 只有 `Line`/`Circle`/`Arc`/`Unsupported`（`Unsupported` 不贡献
   取样点）；本树不存在 Ellipse/Bezier/Nurbs 曲线变体。
5. 孔深：
   - 盲孔：`distance = input.depth`（沿用既有 `hole.depth` / `hole.distance_invalid`
     校验，`depth` 有限正且 `<= MAX_EXTRUDE_DISTANCE`）。
   - `THROUGH`：`max = max_i dot(v_i − centroid, inward)`，`v_i` 取
     `body.display.mesh.vertices`（模型空间/世界坐标；与 `resolve_mate_ref` 对
     mesh edge 直接读取顶点坐标一致，`transform_geometry` 原位变换顶点保序）；
     `max` 必须有限且 `> 0`，否则 `hole.distance_invalid`（**选定**；无顶点也归
     `hole.distance_invalid`）；`margin = (max * 0.25).max(1.0)`；
     `distance = max + margin`；须有限、正且 `<= MAX_EXTRUDE_DISTANCE`，否则
     `hole.distance_invalid`。
6. 切割几何（3 次 `execute_solid`，全部校验在 kernel 之前）：
   1. 本地圆 profile：`center (0,0,0)`、`normal (0,0,1)`、`u_dir (1,0,0)`、
      `radius = diameter / 2`；`SolidOperation::ExtrudeProfile { profile, direction:
      (0,0,-1), distance }` → `cutter_local`；
   2. `R = rotation_between((0,0,-1), inward)`（`crate::assembly::rotation_between`），
      `T = Transform3::translation(centroid).matrix_mul(&R)`（本地原点 → 形心，本地
      `-Z` → 向内）；`SolidOperation::Transform { brep: &cutter_local, transform: &T }`
      → `cutter_world`。矩阵乘法为列向量约定：`T.apply_point(p) =
      R·p + centroid`、`T.apply_vector((0,0,-1)) = inward`。rotation 失败（不应发生，
      因向内已归一化）按 `hole.face_selection` 拒绝；
   3. `SolidOperation::Boolean { op: Subtract, left: &target.brep, right:
      &cutter_world }` → 最终 B-rep。
7. 提交：抽出的 `commit_hole_body` 与显式/POINT 路径共用：精确 `SolidOperation`
   结果的 `solid_body` 网格化、原地替换目标行（同 id/layer/space/draw_order）、
   一事务一步撤销、`hole.applied` 诊断（面形式消息含 `face-normal` 与 `face
   centroid`/`inward` 坐标）；显式/POINT 路径的诊断文本逐字保持不变。
8. 零写入拒绝：所有拒绝均发生在 `publish_candidate`/事务之前；无 modeler
   （`unsupported-runtime: solid-modeler`）、kernel busy（`hole.kernel_busy:`）
   与 kernel `Failed`（`solid.kernel_failed:`）沿用既有映射。

## 拒绝码汇总

| 码 | 条件 | 写入/内核 |
|---|---|---|
| `hole.invalid_payload` | `center_from_point && center_from_face`；前端/语法层 FACE 缺参、多参、非数字 | 零 kernel、零 revision、零 undo |
| `hole.face_selection` | 选择数≠1；无子元素；非 `brep:face:` 键（边/网格键）；键格式/shell/face 不存在；非体；非模型空间；实例路径；外文档；无精确 B-rep；非 Solid；法向归一化失败；rotation 失败（不变式） | 零 kernel（除 rotation 不变式仅可能在本地 Extrude 后）、零写入 |
| `hole.face_plane` | 选中面不是 `BrepSurface::Plane` | 零 kernel、零写入 |
| `hole.face_empty` | 平面面无任何可取样的边界曲线（空 loops/只有 Unsupported），或形心非有限 | 零 kernel、零写入 |
| `hole.face_feature` | 面形式负载带 `counterbore` 或 `countersink`（稳定消息 `hole.face_feature: the face form of HOLE does not take CBORE or CSINK`） | 零 kernel、零写入 |
| `hole.diameter` / `hole.depth` | 沿用既有直径/盲深校验（数值非正、非有限、超上限） | 零 kernel、零写入 |
| `hole.distance_invalid` | THROUGH 投影无非有限/非正（含无显示顶点），或计算出的 `distance` 超出 `(0, MAX_EXTRUDE_DISTANCE]` | 零 kernel、零写入 |
| `hole.kernel_busy:` | 已有 solid boolean 运行 | 不排队、零写入 |
| `unsupported-runtime: solid-modeler` | 无注入 modeler | 零写入 |
| `solid.kernel_failed:` | kernel/transform 返回 `Failed` | 零写入 |
| `PermissionDenied` | Viewer 模式执行 `HOLE` | 零写入 |

## 边界（明确未做/未验证）

- **只支持平面面**：`BrepSurface::Cylinder/Cone/Sphere/Torus/Nurbs/Unsupported` 均
  `hole.face_plane`。
- **无 CBORE/CSINK**：FACE 形式语法与宿主负载都拒绝；`hole.face_feature` 是宿主
  稳定码。
- **形心不一定在面内**：形心是边界取样点的平均（凸组合），对凹面/带孔面可能落在
  面外；**不做点-在-面内判定**（也不做点-在-体内判定）。显式/POINT 形式原有的
  `hole.outside_body` XY 显示包围盒检查**不适用于**面形式。
- **只取平面面法向**：不拟合曲面法向、不做切向/螺纹/标准孔规格。
- **显示网格顶点语义**：THROUGH 投影使用 `body.display.mesh.vertices`，假定其为
  当前模型空间/世界坐标（核对了 `resolve_mate_ref` 对 `mesh:edge-vertices:` 直接
  读取与 `transform_geometry` 原位变换注释）；若未来显示缓存存储非世界坐标，此处
  需重新核对。
- **真实 kernel**：本地 Extrude → Transform → Subtract 的精确结果、变换朝向约定、
  圆柱与目标面布尔未在真实 solidkernel 上验证（**NOT VERIFIED**）；测试只用 fake
  modeler 断言调用参数与矩阵映射。
- **选择来源**：单元测试直接构造 `SelectionRef` 与 body/display，没有真实视口点选
  面、拾取键生成或 UI 选择-命令端到端证据。

## 测试

- 新增 `crates/cad-app/src/tests/drawing/hole_face.rs`（在
  `crates/cad-app/src/tests/drawing/mod.rs` 注册 `mod hole_face;`；**未修改 1000 行
  的 `hole.rs`**，只按新字段补齐其 9 处 `HoleInput` 字面量、压缩 9 行注释以保持
  1000 行）：
  - 自有 `FakeFaceHoleModeler` 捕获 `Extrude`（本地圆半径/方向/距离）、
    `Transform`（矩阵）、`Subtract`（left/right）调用顺序，返回 dummy 成功体
    （Transform 返回 shell id 5，Subtract 返回 shell id 7）。
  - 顶面 box（`brep:face:0/1`，outward `+Z` → inward `-Z`）与显式 `HOLE 0.5 0.5`
    等价：本地 Extrude 圆心 `(0,0,0)`、半径 0.2、方向 `(0,0,-1)`、距离 0.5；
    `Transform.apply_point(0,0,0)` = 显式圆心 `(0.5,0.5,1.0)`、
    `apply_vector(0,0,-1)` = 显式方向 `(0,0,-1)`；一次 revision、实体数不变、
    `hole.applied`（含 `face-normal`/`face centroid`）、一次 Undo 恢复 shell id 0。
  - 竖直侧面（`brep:face:0/3`，outward `+X` → inward `-X`）：盲深 0.75 原样作为
    距离；Transform 把原点映到 `(1,0.5,0.5)`、把 `-Z` 映到 `(-1,0,0)`；占位
    `x=NaN`/`y=Inf` 不参与。
  - 45° 斜面（把顶面替换为平面 `x+z=1`，outward `(1,0,1)/√2`，
    inward `(-1,0,-1)/√2`，形心 `(0.5,0.5,0.5)`）：THROUGH 投影
    `max = 1/√2`，`distance = 1 + 1/√2`；Transform 把 `-Z` 映到 inward。
  - placement：`BrepPlacement` 平移 `(10,2,0)` 后 top face 形心映到
    `(10.5,2.5,1.0)`、法向仍 `-Z`；`face.reversed = true` 时 inward 变为 `+Z`。
  - THROUGH 拒绝：显示顶点远低于面（`z = -900000`）使距离超 MAX → 
    `hole.distance_invalid`；顶点全在面上方（负投影）→ `hole.distance_invalid`；
    顶点清空 → `hole.distance_invalid`。
  - 非法选择（均断言 `hole.*` 稳定码、revision 不变、无 undo、零 kernel）：
    无选择、仅整 body ref、边键、两个面 ref、块实例路径、外文档、face id 不存在、
    shell id 不存在、畸形 key、非体实体、Cylinder 面（`hole.face_plane`）、无 loops
    平面面（`hole.face_empty`）、纸张空间体（`hole.face_selection`）。
  - 负载组合：`center_from_point && center_from_face` → `hole.invalid_payload`；
    CBORE/CSINK → `hole.face_feature`（断言完整消息）；直径/深度非法 →
    `hole.diameter`/`hole.depth`。
  - Viewer（`PermissionDenied`）、无 modeler、kernel busy（阻塞 boolean）、
    transform `Failed` → `solid.kernel_failed:` 且不提交。
- `crates/cad-ui-core/src/session/tests/tests_commands/hole_arguments.rs`：既有
  字面量补 `center_from_face: false`；新增 FACE 3-token 成功（大小写、THROUGH、
  字段 `x/y = 0.0`/`center_from_face: true`/无 CBORE/CSINK）；拒绝缺参/多参、
  CBORE/CSINK、非数字、非正直径/深度、超限深度、POINT+FACE 混合，并断言缺参/带
  CBORE 消息含 `HOLE FACE only accepts ... does not take CBORE or CSINK`。
- `apps/desktop-ui/test/mechanical-hole.test.ts`：新增 FACE 构造（无/带 CBORE 或
  CSINK 均不发送、非法 X/Y 不阻断、仍校验直径/深度、点形式优先）；旧断言按新命令
  构造实参同步；`ARGUMENT_COMMANDS.HOLE.parse` 准入 FACE 3-token、拒绝带
  CBORE/CSINK/多参/非数字；面板源码断言（第二个复选框、互斥清除、X/Y 禁用、
  CBORE/CSINK 复选框 `disabled={useSelectedFace}` 共 2 处、`hole.face_hint`、
  单 invoke、`role=alert`）；i18n 键清单新增 `hole.use_face`、`hole.face_hint`。

## 前端面板（`HolePanel.tsx`）与 i18n

- 新增 state `useSelectedFace`（默认 `false`）与复选框 `t('hole.use_face')`
  （“使用选中的面法向” / “Use the selected face normal”）。
- 与“使用选中的草图点”互斥：勾选点形式清除面形式；勾选面形式清除点形式并同时清除
  CBORE/CSINK 勾选。
- 勾选任一后 X/Y 输入禁用（`useSelectedPoint || useSelectedFace`）；勾选面形式时
  CBORE/CSINK 复选框 `disabled={useSelectedFace}`，且 `holeCommand` 调用显式传
  `null` 替代其值；本地校验在面形式忽略 CBORE/CSINK。
- 勾选面形式时显示 `t('hole.face_hint')`（需要恰好选中一个精确体的平面面；命令
  形式 `HOLE FACE <diameter> <depth|THROUGH>`，无 CBORE/CSINK）。
- 未勾选时旧命令文本逐字不变；宿主拒绝仍原文显示在 `role="alert"`；仍只有唯一
  一次 `invoke('cad_command', { command })`；`blank || busy` 禁用提交；无新增
  CSS/存储/IPC/持久化。
- i18n（`crates/cad-ui-core/i18n/{zh-CN,en}.json` 成对新增，键集一致）：
  新增 `hole.use_face`、`hole.face_hint`；更新 `hole.hint`（提及面法向形式、
  仅平面面且无 CBORE/CSINK）与 `hole.invalid`（提及面法向选择）。

## 改动文件

Rust：

- `crates/cad-app/src/command_payload/payload_extra/hole.rs` — `HoleInput` 新增
  `pub center_from_face: bool` 与文档。
- `crates/cad-app/src/app_hole.rs` — 新增 `FaceHoleGeometry`、
  `face_selection_refusal`、`face_centroid`、`hole_face_selection`、
  `face_through_distance`、`subtract_face_cutter`、`commit_hole_body`；面形式
  分支与负载互斥/`hole.face_feature` 校验；显式/POINT 切割与提交行为保持；
  模块/命令文档更新。
- `crates/cad-ui-core/src/session/commands/hole_grammar.rs` — `HoleForm` 枚举、
  `FACE_FORM` 消息、FACE 3-token 解析；旧形式/POINT 消息逐字保留。
- `crates/cad-ui-core/src/session/drawing_arguments/hole_argument.rs` — 文档更新
  提及 FACE 形式。
- `crates/cad-ui-core/src/session/tests/tests_commands/hole_arguments.rs` — 既有
  字面量补字段；新增 FACE 成功/拒绝测试。
- `crates/cad-app/src/tests/drawing/hole.rs` — 既有字面量补
  `center_from_face: false`（9 处）；压缩顶部注释/一处行内注释以保持 1000 行，
  未改断言。
- `crates/cad-app/src/tests/drawing/hole_point.rs` — 既有字面量补
  `center_from_face: false`（4 处）。
- `crates/cad-app/src/tests/drawing/hole_face.rs`（新） — 面形式 fake-modeler 契约
  测试。
- `crates/cad-app/src/tests/drawing/mod.rs` — 注册 `mod hole_face;`。

前端：

- `apps/desktop-ui/src/domains/mechanical/hole.ts` — `holeCommand` 第 9 参数
  `useSelectedFace` 与 FACE 形式构造（不读 X/Y、忽略 CBORE/CSINK）。
- `apps/desktop-ui/src/domains/mechanical/HolePanel.tsx` — 面法向复选框、与点
  互斥、X/Y 与 CBORE/CSINK 复选框禁用、面提示、命令接线。
- `apps/desktop-ui/src/commands/argument-commands.ts` — `HOLE.parse` 同步 FACE
  3-token 并拒绝 FACE+CBORE/CSINK。
- `apps/desktop-ui/test/mechanical-hole.test.ts` — FACE 构造/解析/面板/i18n 断言。
- `crates/cad-ui-core/i18n/zh-CN.json`、`crates/cad-ui-core/i18n/en.json` — 成对
  新增 `hole.use_face`、`hole.face_hint`；更新 `hole.hint`、`hole.invalid`。

文档：

- `docs/validation-mechanical-ui-r105-holeface.md`（本文件）。

未修改命令 ID/名称/目录行/托盘/功能区/帮助中心计数/fixtures；未新增依赖或 patch。

## 主控验证命令（全部 NOT RUN）

```bash
set -o pipefail
cd /home/zenglanmu/sources/rust/yacr-worktrees/r105-holeface
cargo test -p cad-ui-core hole_arguments --locked
cargo test -p cad-ui-core hole --locked
cargo test -p cad-app hole_face --locked
cargo test -p cad-app hole_point --locked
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
  test/command-domains.test.ts)
(cd apps/desktop-ui && npm test && npm run build)
```

## 风险点

1. **未编译/未测试**：Rust 与 TS 改动均未在本 lane 编译或运行；重点风险：
   `HoleInput` 新字段所有构造点（grep 覆盖 app_hole.rs、hole_grammar.rs、tests）、
   `hole_face.rs` 对 `super::hole::*`/`extrude_profile::*`/`chamfer_edge::*` 的
   可见性与闭包借用、`BrepPlacement`/`BodyExact` 变异 helper、`BlockingBooleanModeler`
   测试构造、`Transform3::translation().matrix_mul()` 类型；前端 `holeCommand` 第
   9 参数与 `HolePanel` TS 类型/正则断言。
2. **Transform 旋转约定**：`rotation_between((0,0,-1), inward)` 与
   `T = translation(centroid).matrix_mul(&R)` 的组合按 `cad-domain` 列向量约定
   （`apply_point = R·p + t`）书写；若真实 kernel 的 Transform 语义使用相反乘法
   顺序，需在真实内核验证时核对（fake 测试只断言 `T` 的映射结果）。
3. **真实内核布尔**：本地圆柱经 Transform 后与目标体 Subtract 的真实结果、精度、
   朝向、与 `BrepPlacement` 映射后的面一致性均 **NOT VERIFIED**。
4. **形心边界**：凹面/带孔面的边界采样平均可能落在面外；按要求不做点-在-面内判定，
   也不做体内判定；真实模型上可能切到非预期位置。
5. **只平面面**：只接受 `BrepSurface::Plane`；当前 neutral `BrepCurve` 仅
   `Line`/`Circle`/`Arc`/`Unsupported`，若上游未来增加 Ellipse/Bezier/Nurbs 变体，
   需扩展 `face_centroid` 的取样规则并同步文档/测试。
6. **THROUGH 顶点语义**：`body.display.mesh.vertices` 按世界/模型坐标读取（与
   `resolve_mate_ref` 同前提）；若显示缓存坐标约定变化，投影距离会偏差。
7. **点形式优先级/面板互斥**：`holeCommand` 在同时传 `useSelectedPoint` 与
   `useSelectedFace` 时点形式优先；面板保证互斥。若其它调用方直接调用 `holeCommand`
   传两个 `true`，会得到 `HOLE POINT`。
8. **测试文件行数**：`crates/cad-app/src/tests/drawing/hole.rs` 仍正好 1000 行
   （通过压缩注释抵消新增 9 行）；`hole_face.rs` 约 813 行；后续再加内容先拆分。
9. **文档/清单**：未更新 `docs/compatibility.md`/`docs/mechanical-command-target.md`
   等（本任务只允许写本验证文档）；若主控校验对应条目需另行同步。
10. **前端证据**：面板复选框/禁用/提示仅有源码与纯函数断言，无 DOM/WebView/截图
    证据（NOT VERIFIED）。
