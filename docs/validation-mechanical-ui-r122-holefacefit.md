# 第 122 轮机械设计域：`HOLE FACE` 孔圆适配改用精确点到曲线距离（Line/Circle/Arc）

分支：`solidworks/r122-holefacefit`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r122-holefacefit`，基于 main `f0cbb9aac`，含第 121 轮
全部工作）。

**本 lane 的测试、编译、check、clippy、fmt 校验、前端测试/构建/tsc、截图与其余门禁脚本全部
NOT RUN**：只编辑了源码、测试与文档，所有验证由主控统一运行。运行事实全部 NOT VERIFIED。

## 范围与证据边界

- 只精确化 `HOLE FACE` 孔圆适配（`ensure_radius_fits`）中“孔心到边界的距离”这一半：
  一个环若只由 `Line` / `Circle` / `Arc` 边组成，则距离按**真实曲线**计算；否则该环回退到既有
  采样多边形边距离。环拓扑（简单性、外环严格包含分类、内环交叉/嵌套）与“孔心是否属于材料”
  （外环内、所有内环外的奇偶判定）**仍用采样多边形**，未改。
- 只改：
  - `crates/cad-app/src/app_hole/face_distance.rs`（新，精确点-曲线距离 helper、采样回退与
    `FaceFrame` 帧结构）；
  - `crates/cad-app/src/app_hole/face_region.rs`（声明 `face_distance` 子模块；`FaceRegion`
    保存每个环的 clearance；`ensure_radius_fits` 改用 clearance；模块/函数文档同步）；
  - `crates/cad-app/src/app_hole/face_area.rs`（仅把既有 `curve_direction_sign` 的可见性从私有
    提升为 `pub(super)` 供 `face_distance` 复用；**行为未改**）；
  - `crates/cad-app/src/tests/drawing/hole_face_fit.rs`（新）+ `tests/drawing/mod.rs`（注册一行）；
  - `crates/cad-app/src/tests/drawing/hole_face_exact.rs`（仅文件头注释：说明孔圆适配已改为精确
    曲线距离并指向 `hole_face_fit.rs`；**未改任何断言**）；
  - 本验证文档。
- 未改：`app_hole.rs`、`thread.rs`、hole 语法/payload、`HoleInput`、`CommandPayload`、schema、
  `.ymodel` minor、i18n、前端、参数表、约束/assembly、形心/面积（r121 精确积分）、孔心/几何/
  诊断文案/事务与 undo。`ensure_radius_fits` 失败码与文案仍为
  `hole.face_bounds: the hole (radius {r:.2}) does not fit inside the face boundary`。
- 契约测试仍是合成平面面夹具 + fake modeler（不链接真实内核）；无真实 GPU / 渲染 / 真机 /
  GUI 交互证据。

## 精确距离公式（`face_distance.rs`）

2D 面帧与 `face_region` / `face_area` 共用：先施加 `BrepPlacement`（`world = scale·(p·M) + t`），
减去 `origin`（第一个环的第一个采样点），再投影到 `frame_from(outward, +X)` 的正交标架
`(u, v)`、`u × v = outward`。`FaceFrame { placement, origin, u, v, normal }` 封装这组参数。

- **Line** `start → end`：投影后的两端点为 `a, b`，点到线段距离（与既有 `point_to_segment`
  完全相同；对直线边精确距离 = 采样边距离）。
- **Circle** `{ center, normal, radius, .. }`：2D 圆心 `c = map(center)`，2D 半径
  `r = radius × placement.scale`（要求有限且 > 0）；要求映射法向与面法向对齐
  （`curve_direction_sign` 返回 `Some`，即曲线确实在面平面内；否则回退）。距离为
  `| |p − c| − r |`。`p = c` 时自然得 `r`。
- **Arc** `{ center, normal, u_dir, radius, start, end }`：
  - 半径与平面检查同 Circle；圆弧扫角复用唯一来源 `face_region::arc_angles`
    （`(u_c, v_c) = frame_from(normal, u_dir)` 下 `start`/`end` 的角度，
    `sweep ∈ (0, 2π)` 绕曲线法向逆时针），2D 遍历符号复用
    `face_area::curve_direction_sign = sign(det M) × sign(mapped_normal · face_normal)`。
  - `theta0` 为映射后 `start − c` 的 2D 角，`theta` 为 `p − c` 的 2D 角，`delta = sign × sweep`。
    `progress = (theta − theta0) mod 2π`（`delta ≥ 0`）或 `(theta0 − theta) mod 2π`
    （`delta < 0`）；`progress ≤ sweep` 表示落在弧扫角范围内 → 距离 `| |p − c| − r |`；
    否则 → `min(|p − start₂d|, |p − end₂d|)`（到两弧端点的 2D 距离取小）。
  - `p` 在圆心（`rho == 0`）→ `r`（弧上任一点距圆心都是 `r`）。
  - 反向弧（`normal = −n` 或反向端点）按同一 `arc_angles` + `curve_direction_sign` 规则得到
    对应 2D 扫角；采样、精确面积/形心、精确距离三者使用同一角度约定。

## 回退规则

- `exact_distance_to_loop` 对环逐边计算；只要任一边无法精确测量（`Unsupported`、圆/弧映射法向
  不与面法向对齐即投影非圆、非法/非有限半径、退化 placement/`frame_from`、`arc_angles` 失败、
  非有限结果、空环）**整个环**返回 `None`。
- `loop_clearance(loop_, frame, point, sampled)`：`exact_distance_to_loop(...).unwrap_or_else(||
  sampled_distance_to_loop(point, sampled))`；回退使用既有采样多边形边距离（即 r121 及更早的
  `point_to_segment` 逐边取小）。混合 `Line`+`Circle`/`Arc` 的环仍逐边精确；混合 `Unsupported`
  的环整体回退，不因此拒绝（与 r121 面积/形心回退一致）。
- 端到端路径上 `sample_loop` 仍先对**混合** `Unsupported` 环报
  `hole.face_bounds: ... unsupported boundary curve`（零写入），全 `Unsupported` 环跳过；
  圆/弧环映射法向与面不平行等采样能通过但距离无法精确的情形会在适配阶段回退到采样距离。

## 精确化范围：仍用采样多边形的一半

- **仍用采样多边形（未改）**：逐环简单性/自交/折返（r120）、外环严格包含分类与内环交叉/嵌套
  （r119）、`ensure_radius_fits` 中孔心在材料内的奇偶判定（在采样外环内、所有采样内环外）。
- **本轮精确**：`ensure_radius_fits` 的距离部分：对每个环取 `loop_clearance`（精确或回退采样），
  要求每个 clearance 有限且 `clearance ≥ radius − 1e-9`（既有 `DISTANCE_EPSILON`）。
  `FaceRegion::from_face` 在精确面积/形心（r121）得到 2D 孔心后即计算各环 clearance 并保存。
- 采样 64 段圆 / `ceil(64·sweep/2π)` 段弧仍用于拓扑、点内测与回退距离。
- 行为变化：位于边界附近的孔现在按真实曲线距离判定。此前内接弦多边形会**低估**圆/弧边的
  距离（例如半径 5 圆的 64 边形内切半宽 = `5·cos(π/64) ≈ 4.993977281`，真实距离 5），使
  `r ∈ (4.993977…, 5]` 的孔被误拒；反之，对**内圆环**，孔心在圆外时采样多边形的顶点/弦离
  孔心更远，会**高估**真实距离，使 `d_exact < r ≤ d_sampled` 的孔被误放行。本轮两类边界都
  按新事实处理。

## 数值示例

- 单环整圆 `r = 5`、圆心 `(30,20)`：孔心 = 圆心；精确距离 5。64 弦采样多边形中心到边的
  距离（apothem）= `5·cos(π/64) = 4.993977281025862`。孔直径 `9.99`（半径 `4.995`）：
  `4.993977 < 4.995 < 5`，旧采样判定会拒绝，本轮精确接受（测试 1）。
- 外方 40×40 + 内圆 `r = 10`、圆心 `c = (20,20) − 9·(cos(π/64), sin(π/64))`
  `≈ (11.010840894, 19.558390931)`：
  - 精确材料形心 `C = (A_out·C_out − A_in·C_in)/(A_out − A_in) ≈ (22.196249928, 20.107894840)`
    （`A_out = 1600`，`A_in = 100π ≈ 314.159265359`）；
  - 孔心到内圆精确距离 `d_exact = |C − c| − 10 ≈ 1.198898598`；
  - 到 64 弦采样多边形边的距离 `d_sampled ≈ 1.210944036`（`c→C` 方向取在两采样顶点正中，
    即 `π/64` 半角处，差 `≈ 0.012045438`）；
  - 取 `r_hole = (d_exact + d_sampled)/2 ≈ 1.204921317`（直径 `≈ 2.409842633`）：旧采样规则
    会接受（`d_sampled > r_hole`），本轮精确规则以 `hole.face_bounds` 拒绝、零写入（测试 2）。

## 测试（`crates/cad-app/src/tests/drawing/hole_face_fit.rs`，已注册）

纯 helper（`crate::app_hole::face_region::face_distance::{exact_distance_to_loop,
sampled_distance_to_loop, loop_clearance, FaceFrame}`，单位顶面帧）：

1. 精确接受 / 采样会拒绝（端到端）：单环整圆 `r = 5` 圆心 `(30,20)`；断言
   `5·cos(π/64) < 4.995`；`HOLE FACE 9.99` 成功，孔心 `(30,20,1)`（3 次内核调用、一次 revision、
   undo 恢复）；再以直径 `10.01`（半径 `5.005`）断言 `hole.face_bounds`、半径文本 `5.00`、
   零写入/无 undo/无内核调用。
2. 精确拒绝 / 采样会接受（端到端）：上述外方 + 内圆；用 `loop_area_centroid` 独立算精确材料
   形心，断言 `d_exact = rho − 10`、`d_sampled > d_exact + 1e-4`；取中值半径，断言
   `d_exact < r_hole < d_sampled`，命令返回 `hole.face_bounds`（半径文本 `1.20`）、零写入。
3. 上半圆（线 `(0,0)-(10,0)` + 上半圆弧 `center (5,0) r=5`）：`(5,3)` → 2（弧内径向）；
   `(12,−4)` 弧单独/整环 → `sqrt(20)`（弧外 → 端点 `(10,0)`；径向公式为 `sqrt(65)−5`，测试
   断言其不同）；弧端点 `(10,0)`、弧顶 `(5,5)`、`(0,0)` 距离 0；圆心 `(5,0)` 对弧/整圆 → 5。
4. 下半圆（`normal = −Z`）与反向弧：`(5,−3)` → 2；下半圆弧单独对 `(5,3)` → `sqrt(34)`（端点）；
   反向半圆（线反向 + `normal = −Z`，同为上半点集）对 `(5,3)` → 2（扫角方向一致）。
5. 双半圆弧拼整圆：`arc_loop`（两段半圆 `Arc`）对圆内/圆外/圆心/圆周点与整圆 `Circle` 的
   `| |p−c| − r |` 一致（1e-12），包括圆心 → 5、圆周 → 0。
6. 直线方环：`exact_distance_to_loop` 与 `sampled_distance_to_loop` 对 4 个点一致（1e-12）。
7. 回退：纯 `Unsupported` 与 `Line + Unsupported` 环的 `exact_distance_to_loop` 为 `None`；
   `loop_clearance` 回退到采样多边形 `[0,0][4,0][4,2][0,2]` 对 `(2,1)` 的距离 1；直线方环用精确
   距离（同为 1）；法向不与面平行的倾斜圆环（`normal = +X`）也返回 `None`（触发回退）。

既有 `hole_face_region.rs` / `hole_face_loops.rs` / `hole_face_selfintersect.rs` /
`hole_face_exact.rs` / `hole_face.rs` / `hole_face_features.rs` 未改断言：直线/方环的距离不变；
圆弧夹具（整圆 `r=0.4` 孔半径 0.1；半圆/跑道/整圆面半径 1；内圆环 r=8 孔半径 1，孔心到内圆
精确距离 ≈ 3.437）余量充足，精确距离只会让判定更符合真实几何且仍成功。`hole_face_exact.rs`
仅更新头注释。

## 边界（事实）

- 精确距离仅覆盖 `Line` / `Circle` / `Arc`；`Unsupported`、投影非圆、退化曲线/placement 回退
  采样多边形边距离；混合 `Unsupported` 环端到端仍先被 `sample_loop` 拒绝。
- 点在区域内（材料归属）与环拓扑仍用采样多边形（保守/近似），本轮只精确化“到边界距离”这一半。
- 未做真实内核/GPU/渲染/GUI 验证；无 schema、`FORMAT_MINOR`、payload、i18n 变化。

## 主控验证命令（本 lane 全部 NOT RUN）

```bash
cargo test -p cad-app hole_face_fit --locked
cargo test -p cad-app hole_face --locked
cargo check -p cad-app --all-targets --locked
cargo fmt --all -- --check
cargo clippy -p cad-app --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/test-check-file-naming.py
```

以上命令在本 lane **全部 NOT RUN**；任何编译/测试/fmt/clippy 结果以主控运行结果为准。
