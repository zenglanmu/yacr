# 第 106 轮机械设计域：`HOLE FACE` 支持 CBORE / CSINK（面法向孔 + 沉头/锥形沉头）

分支：`solidworks/r106-holefacefeat`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r106-holefacefeat`，基于 main `c5f83053d`，
含第 105 轮全部工作）。本文件只记录事实与边界。

**本 lane 的测试/编译/构建/tsc/截图与门禁脚本均 NOT RUN**：只编辑了源码、测试与
文档，所有验证由主控统一运行。仅对编辑过的 Rust 文件执行过
`rustfmt --edition 2021`（与 r103/r105 同做法），并用 `rustfmt --edition 2021 --check`
确认编辑文件格式干净；另运行了静态的 `python3 scripts/check-file-naming.py` 与
`python3 scripts/check-file-size.py`（通过）。未运行 `cargo fmt --all -- --check`，
也未运行任何测试/编译/构建/tsc/截图命令。

## 范围与证据边界

- 第 105 轮的 `HOLE FACE <diameter> <depth|THROUGH>`（平面面法向，仅直径/深度）补齐
  可选 `CBORE <diameter> <depth>` / `CSINK <diameter> <angle>`。
- 语法：`HOLE FACE <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
  CSINK <diameter> <angle>]`，即 FACE 形式为 3 token 或 6 token，与 POINT 形式同形。
- 不再存在 `hole.face_feature`；FACE+CBORE/CSINK 合法，同时给出两个选项只能来自直接
  构造的负载，宿主用既有互斥码 `hole.counterbore_csink` 拒绝。FACE 形式的 6 token
  语法只能带一个选项（token 形状无法同时出现两个选项）。
- 只支持 `BrepSurface::Plane` 平面面；不做螺纹孔规格/标准紧固件表，也不做面边界内
  判定或体内判定。
- 不新增 `CommandId` / `CommandPayload` 变体，不改 schema / `.ymodel` minor / 命令
  名称 / 持久化 / 目录行 / 托盘；`HoleInput` 字段不变。`HOLE` 仍 Work-only，Viewer
  由既有 `requires_work_mode` 拒绝。
- Rust 契约测试使用 fake modeler（`hole_face.rs`/`hole_face_features.rs`）记录
  `ExtrudeProfile`/`Primitive(Cone)`/`Transform`/`Boolean Subtract` 调用；它不是真实
  solidkernel 结果。**真实内核上 `Transform` + `Subtract` 的朝向/精度/布尔行为、真实
  面选择交互、性能均 NOT VERIFIED。**
- 前端测试为 Node 源码/纯函数契约测试，没有浏览器渲染、截图、GPU 或像素证据；
  面板勾选/禁用与提示只有源码断言，没有真实 WebView/浏览器交互证据。
- **主控待运行（NOT RUN）**：
  - `cargo test -p cad-ui-core hole_arguments --locked`
  - `cargo test -p cad-app hole_face --locked`
  - `cargo test -p cad-app hole --locked`
  - `cargo check -p cad-app --all-targets --locked`
  - `cargo check -p cad-ui-core --all-targets --locked`
  - `(cd apps/desktop-ui && node --test test/mechanical-hole.test.ts)`
  - `(cd apps/desktop-ui && npx tsc --noEmit)`
  - `python3 scripts/check-i18n.py`
  - `cargo fmt --all -- --check`、`cargo clippy ... -- -D warnings`（按仓库门禁）

## 语法（`hole_grammar.rs` / 前端 `ARGUMENT_COMMANDS.HOLE.parse`）

```
HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> | CSINK <diameter> <angle>]
HOLE POINT <diameter> <depth|THROUGH> [CBORE ... | CSINK ...]
HOLE FACE <diameter> <depth|THROUGH> [CBORE ... | CSINK ...]
```

- 旧显式 4/7 token 形式与 `POINT` 3/6 token 形式逐字不变。
- `FACE` 形式：首 token 大小写不敏感为 `FACE`；`parts[1..]` 为
  `[diameter, depth]` 或 `[diameter, depth, CBORE|CSINK, first, second]`。
  `x`/`y` 不在面形式语法中，`HoleInput.x/y = 0.0` 占位，`center_from_face = true`；
  可选项解析与 POINT 形式共用同一 `parse_extra`。
- 稳定码（语法层）：
  - `hole.invalid_payload`：缺参/多参/非法 token 形状（含 FACE 8 token 同时带两个
    选项）；消息形如
    `HOLE FACE needs <diameter> <depth|THROUGH> [CBORE <diameter> <depth> | CSINK <diameter> <angle>]`。
  - `hole.diameter`：主孔数值非有限正数。
  - `hole.depth`：主孔数值非有限、非正或超过 `HOLE_MAX_DEPTH`（`1_000_000`）。
  - `hole.counterbore_diameter` / `hole.counterbore_depth` /
    `hole.countersink_diameter` / `hole.countersink_angle`：可选项数值形状错误。
  - CSINK 角度的 `(0, 180)` 范围与跨值规则（沉头大于主孔、浅于盲孔）由宿主检查。
- 首 token `POINT`/`FACE` 互斥：混合形式按 `hole.invalid_payload` 拒绝。
- 前端 `holeCommand(...)` 签名（参数位置）不变；`useSelectedFace = true` 且
  `useSelectedPoint = false` 时输出 `HOLE FACE <diameter> <depth|THROUGH>`，并把
  非空 `counterbore`/`countersink` 校验后追加 ` CBORE <diameter> <depth>` /
  ` CSINK <diameter> <angle>`；两者同时非空返回 `null`；局部校验规则与点形式相同。
  `useSelectedPoint` 仍优先于点/面标志；`x`/`y` 在面形式下被忽略。

## 宿主校验与几何（`crates/cad-app/src/app_hole.rs`、`app_hole/face_cutters.rs`）

- 三个形式（显式、`POINT`、`FACE`）共用
  `face_cutters::validate_features(input)`，在解析选择与任何 kernel 工作之前执行：
  - `counterbore.is_some() && countersink.is_some()` →
    `hole.counterbore_csink: CBORE and CSINK are mutually exclusive; give at most one`；
  - CBORE：`diameter` 有限且 `> 主孔直径` → 否则 `hole.counterbore_diameter`；
    `depth` 有限、`> 0`、`<= MAX_EXTRUDE_DISTANCE` → 否则 `hole.counterbore_depth`；
    盲孔（`depth.is_some()`）要求 `counterbore.depth < 主孔 depth` → 否则
    `hole.counterbore_depth: the counterbore must be shallower than the blind hole`；
  - CSINK：`diameter` 有限且 `> 主孔直径` → 否则 `hole.countersink_diameter`；
    `angle` 有限且严格在 `(0, 180)` → 否则 `hole.countersink_angle`；
    `h = (diameter/2 - 主孔半径) / tan(angle/2)` 有限、`> 0`、`<= MAX_EXTRUDE_DISTANCE`
    → 否则 `hole.countersink_depth`；盲孔要求 `h < 主孔 depth` → 否则
    `hole.countersink_depth: the countersink must be shallower than the blind hole`。
  - 上述拒绝码/消息文本与第 105 轮显式/POINT 形式逐字一致；显式/POINT 的调用次数、
    顺序、诊断文本不变。
  - `FACE` 的 `THROUGH` 主孔距离是既有投影计算：`max = max_i dot(v_i - centroid,
    inward)`（显示网格顶点），`margin = max(max * 0.25, 1.0)`，
    `distance = max + margin`；`max` 非有限/非正或距离不在
    `(0, MAX_EXTRUDE_DISTANCE]` 为 `hole.distance_invalid`。
  - **THROUGH 语义**：与既有显式中心 THROUGH 相同，主孔为 THROUGH 时 CBORE/CSINK
    的深度/高度没有相对体高（或主孔距离）的上界，只受 `MAX_EXTRUDE_DISTANCE` 约束；
    盲孔才要求沉头/锥沉头浅于主孔 depth。FACE THROUGH 的「主孔距离」只是穿透投影
    长度，不额外约束 CBORE/CSINK 深度。
- FACE 选择与法向解析（`hole_face_selection`）与第 105 轮相同：
  `brep:face:<shell>/<face>` 平面面；外法向取 placement 映射后的表面法向
  （`face.reversed` 时取反）；内法向 `inward = -outward`；孔心取面边界采样平均
  （世界坐标）。不搞点在面内/体内判定；无边界采样 `hole.face_empty`。
- FACE 切割：本地帧 `+Z` 朝外、`-Z` 朝内；所有刀具件经同一变换
  `T = translation(centroid) * rotation_between((0, 0, -1), inward)`（`SolidOperation::Transform`）
  映射后逐个 `Boolean Subtract`。
  - 无附加（旧行为，3 次 `execute_solid`，顺序不变）：
    `ExtrudeProfile(main)` → `Transform` → `Boolean Subtract`。
  - CBORE（6 次）：
    1. `ExtrudeProfile(circle radius=cbore.diameter/2, direction=(0,0,-1), distance=cbore.depth)`（本地）
    2. `Transform`（T）
    3. `Boolean Subtract`（target − 映射后的 cbore）
    4. `ExtrudeProfile(circle radius=main.diameter/2, direction=(0,0,-1), distance=main distance)`（本地）
    5. `Transform`（T）
    6. `Boolean Subtract`（intermediate − 映射后的 main）
  - CSINK（6 次）：
    1. `Primitive(Cone { origin=(0,0,-h), radius_bottom=main.diameter/2, radius_top=csink.diameter/2, height=h })`（本地）
    2. `Transform`（T）
    3. `Boolean Subtract`（target − 映射后的 cone）
    4. `ExtrudeProfile(main)`（本地）
    5. `Transform`（T）
    6. `Boolean Subtract`（intermediate − 映射后的 main）
  - 与显式中心形式一样：沉头/锥沉头先切，主孔圆柱后切。
- 所有校验（含尺寸/深度/可选项/距离/选择解析）、modeler 存在检查与
  `solid_boolean_running()` 忙检查都在首次 `execute_solid` 之前；任一步失败都不写
  任何东西（零 revision、零 undo、零 patch）。全部成功后只经既有
  `commit_hole_body` 尾部一次性提交：最终 B-rep 原地替换 target 行（同 id/layer/
  space/draw order），一事务 / 一步撤销。
- `hole.applied` 诊断：显式/POINT 文本逐字不变；FACE 文本在既有
  `... (depth {distance})` 尾部追加与显式同形的 ` with a counterbore of diameter
  <d> and depth <z>` 或 ` with a countersink of diameter <d> and angle <a>`（无附加时
  为空串，既有文本不变）。`hole.applied` 的 `object` 仍是 target 实体 id。

## 测试改动

- `crates/cad-ui-core/src/session/tests/tests_commands/hole_arguments.rs`：
  - FACE 3 token 原断言保留；
  - 新增 FACE+CBORE / FACE+CSINK / 大小写混合 6 token 成功解析断言；
  - 原「FACE 拒绝 CBORE/CSINK」断言改为成功，并改为拒绝缺/多 token、混合双选项、
    可选项非法数值（对应 `hole.counterbore_*`/`hole.countersink_*`）；
  - FACE 形状错误消息断言改为 `HOLE FACE needs ... [CBORE ... | CSINK ...]`。
- `crates/cad-app/src/tests/drawing/hole_face.rs`：
  - fake modeler 增加 `Primitive { spec }` 捕获（Cone 刀具）；
  - 旧 `hole.face_feature` 拒绝断言移除；
  - 原 3-call 断言（顶面/侧面/斜面/placement/reversed/THROUGH/拒绝/Viewer）保留。
- `crates/cad-app/src/tests/drawing/hole_face_features.rs`（新，注册于
  `tests/drawing/mod.rs`）：
  - 顶面、+X 侧面、45° 斜面上的 FACE+CBORE：断言两次圆柱的半径/距离分别为
    `cbore.diameter/2`+`cbore.depth` 与 `main.diameter/2`+`main depth`，两次
    `Transform` 都把本地原点映到形心、本地 `-Z` 映到 inward，调用顺序为
    extrude/transform/subtract/extrude/transform/subtract，最终 shell 替换与一步撤销；
  - FACE+CSINK：本地 Cone `origin=(0,0,-h)`、`radius_bottom=主孔半径`、
    `radius_top=锥口半径`、`height=h`，同一 T，顺序为
    primitive/transform/subtract/extrude/transform/subtract，最终替换与撤销；
  - FACE THROUGH 无附加仍为 3 次调用（extrude/transform/subtract），距离 2.0；
  - FACE THROUGH+CBORE（深度 1.5 > 体高）与 THROUGH+CSINK（h > 1）成功，钉住
    THROUGH 不按体高限制沉头；
  - FACE+CBORE 拒绝（直径 ≤ 主孔、NaN/Inf、depth 0/负/NaN/Inf/超 MAX、盲孔
    depth 等于或超过主孔 depth）与 FACE+CSINK 拒绝（直径/角度/深度/盲孔过深）；
    全部零 kernel 调用、零 revision、零 undo；
  - FACE 同时 CBORE+CSINK 直接负载 → `hole.counterbore_csink`，零写入；坏可选项在
    选择解析前即拒绝（空选择 + 坏 cbore 仍报 `hole.counterbore_diameter`）；
  - CBORE 刀具 Transform 失败 → `solid.kernel_failed`，只记录 cbore extrude + 失败
    transform，不提交；Viewer 下 FACE+CSINK 仍 `PermissionDenied` 且零调用。
- `apps/desktop-ui/test/mechanical-hole.test.ts`：
  - 面模式 builder 现在断言 `HOLE FACE ... CBORE ...` / `CSINK ...` 追加、双选项
    → `null`、可选项非法值 → `null`、THROUGH+CSINK 正常构造；
  - `ARGUMENT_COMMANDS.HOLE.parse` 把 FACE+CBORE/CSINK 6 token 移入允许列表，并新增
    缺/多 token、双选项、非法数值的拒绝用例；
  - 面板源码断言改为「面模式不再禁用/丢弃 CBORE/CSINK」，`disabled={useSelectedFace}`
    计数为 0，仍校验值经 `holeCommand` 送入唯一 `cad_command` IPC；
  - i18n 键集相等断言保留，并断言中英 `hole.face_hint` 都提到 CBORE/CSINK。
- i18n（`crates/cad-ui-core/i18n/{zh-CN,en}.json`）：`hole.hint` 与 `hole.face_hint`
  去掉「面法向不支持 CBORE/CSINK」，改为说明各形式均支持沉头/锥形沉头（两种语言成对
  修改，键集不变）。

## 风险点 / 未验证

- 真实内核上面对面法向 `Transform` + 多次 `Subtract` 的数值精度、相切/共面退化、
  布尔顺序稳定性未在真实 solidkernel 上验证（fake modeler 只钉住调用序列/参数）。
- FACE 孔心仍是边界采样平均（非几何面形心，非面内点）；非凸/带孔面可能落在面外，
  不做面内/体内判定；沉头/锥形沉头在同一形心/法向上切，不要求沉头口完全落在面内。
- 真实 UI 面板的面模式勾选、发送、提示文本仅源码级断言，无浏览器/WebView 渲染与
  点击证据。
- 前端未运行 `tsc`/Node 测试；Rust 未运行 `cargo check`/测试；上述验证清单全部
  NOT RUN，由主控统一执行。
