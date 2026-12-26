# 第 121 轮机械设计域：`HOLE FACE` 纯直线 + 圆/圆弧环的精确面积/形心

分支：`solidworks/r121-holefaceexact`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r121-holefaceexact`，基于 main `5424af276`，含
第 120 轮全部工作）。

**本 lane 的测试、编译、check、clippy、fmt 校验、前端测试/构建/tsc、截图与其余门禁脚本全部
NOT RUN**：只编辑了源码、测试与文档，所有验证由主控统一运行。运行事实全部 NOT VERIFIED。

## 范围与证据边界

- 仅补上此前记录的已知差距：`HOLE FACE` 对 `Line` / `Circle` / `Arc` 环的面积与形心改为
  **闭合式精确积分**（Green 定理）；拓扑校验（环简单性、外环包含分类）与孔圆适配校验
  （`ensure_radius_fits`）仍使用采样多边形。
- 只改：
  - `crates/cad-app/src/app_hole/face_area.rs`（新，精确积分 helper）；
  - `crates/cad-app/src/app_hole/face_region.rs`（复用 `arc_angles` 角度求法、改用精确面积/形心、
    模块文档）；
  - `crates/cad-app/src/app_hole.rs`（仅 `mod face_region` → `pub(crate) mod face_region;` 一行
    与 `FACE` 几何文档；未改线程/语法/校验/其它逻辑）；
  - `crates/cad-app/src/tests/drawing/hole_face_exact.rs`（新）+ `tests/drawing/mod.rs`（注册一行）；
  - 本验证文档。
- 未改命令语法 / `HoleInput` / `CommandPayload` / `command_payload` / schema / `.ymodel` minor /
  i18n / 前端 / 参数表 / assembly / thread / 约束栈；未改 `hole_face_region.rs`、
  `hole_face_loops.rs`、`hole_face_selfintersect.rs` 等既有测试（直线环与对称圆/弧夹具结果不变
  且断言仍用 1e-9 容差）。
- 契约测试仍是合成平面面夹具 + fake modeler（不链接真实内核）；无真实 GPU / 渲染 / 真机 /
  GUI 交互证据。

## Green 定理公式（`face_area.rs`）

每个环在面平面 2D 坐标系中按边序累加：先施加 `BrepPlacement`，减去原点 `origin`（第一个环的
第一个采样点），再投影到 `(u, v)` 正交标架（`frame_from(outward, +X)`，`u × v = outward`）。

```text
A  = ½ ∮ (x dy − y dx)        （带符号面积）
Mx = ½ ∮ x² dy                （∫∫ x dA，Green：P=0, Q=x²/2）
My = −½ ∮ y² dx               （∫∫ y dA，Green：P=−y²/2, Q=0）
Cx = Mx / A,  Cy = My / A
```

最终 `A_abs = |A|`，`C = (Cx, Cy)` 与绕向无关（A 与两矩同时变号）。

- **直线边** `p0=(x0,y0) → p1=(x1,y1)`：
  - `∮(x dy − y dx) += x0·y1 − x1·y0`（× 0.5 即 `0.5(x0 y1 − x1 y0)`）；
  - `∮x² dy += (y1 − y0)(x0² + x0·x1 + x1²)/3`；
  - `∮y² dx += (x1 − x0)(y0² + y0·y1 + y1²)/3`。
  对闭合多边形，这与 shoelace 面积/形心代数等价（逐边项可能相差
  `(y1 x1² − y0 x0²)` 型的望远镜项，闭合求和为 0）；既有直线环断言不变。
- **圆/弧边**（2D 下 `x = cx + r cos θ`、`y = cy + r sin θ`，`θ` 从 `θ0` 到
  `θ1 = θ0 + Δθ`，`Δθ` 带符号；`r = radius × placement.scale`）：

  ```text
  ∮(x dy − y dx) = cx·r(sinθ1 − sinθ0) − cy·r(cosθ1 − cosθ0) + r²Δθ
  ∮x² dy = r[ cx²(sinθ1 − sinθ0)
             + 2·cx·r(Δθ/2 + (sin2θ1 − sin2θ0)/4)
             + r²((sinθ − sin³θ/3)|θ0→θ1) ]
  ∮y² dx = −r[ cy²(cosθ0 − cosθ1)
              + 2·cy·r(Δθ/2 − (sin2θ1 − sin2θ0)/4)
              + r²((−cosθ + cos³θ/3)|θ0→θ1) ]
  ```

  推导核对：`∫cos²θ dθ = θ/2 + sin2θ/4`；`∫sin²θ dθ = θ/2 − sin2θ/4`；
  `∫cos³θ dθ = sinθ − sin³θ/3`；`∫sin³θ dθ = −cosθ + cos³θ/3`；
  `∫x² dy = ∫(cx + r cosθ)² r cosθ dθ`；`∫y² dx = ∫(cy + r sinθ)² (−r sinθ) dθ`。
  全圆 `Δθ = ±2π` 时 `∮y² dx = −2π·cy·r²` → `My = π·cy·r²`，`A = ±πr²`，
  `Cy = cy`；同理 `Cx = cx`。`y² dx` 的负号与 `My = −½∮y²dx` 的负号相互抵消，测试用
  矩形/圆/半圆钉住。

### 角度求法与采样一致（唯一来源）

- `BrepCurve::Arc`：在曲线自身 `(u_c, v_c)` 标架（`frame_from(normal, u_dir)`）下
  `from = atan2(dot(d, v_c), dot(d, u_c))`、`to` 同理，`sweep = Δ>0 ? Δ : Δ+2π`，
  要求 `sweep ∈ (0, 2π)`（错误码/文案与既有 `sample_loop` 逐字一致，由
  `face_region::arc_angles` 提取共用）。精确积分复用同一 `arc_angles`，**没有第二套方向规则**。
- `BrepCurve::Circle`：采样从 `u_dir` 角 0 起、绕 `normal` 逆时针 `2π`；精确积分用映射后
  `center + radius·u_c` 的 2D 角作 `θ0`、`Δθ = σ·2π`。
- 2D 遍历方向 `σ = sign(det(placement.matrix)) × sign(dot(mapped_normal, face_normal))`：
  placement 的反射（det<0）与法向相对面外法向反向（如相邻面反向环、`face.reversed`）都会翻转
  2D 角度方向，与采样点列的转向一致；映射法向不与面法向平行时该环回退采样多边形。

## 精确 vs 采样分工

- **精确（`face_area::loop_area_centroid`）**：每个环的面积 `|A|` 与形心 `C`；退化判定
  `|A| ≤ AREA_EPSILON (1e-9)`；外/内环扣减
  `C = (A_out·C_out − Σ A_in·C_in)/(A_out − Σ A_in)`；外环非零面积与
  `A_in ≥ A_out − 1e-9` / 材料面积 `≤ 1e-9` 守卫；`HOLE FACE` 孔中心随精确形心改变。
- **仍用采样多边形（保守近似，未改）**：
  - 逐环简单性/自交/折返（r120 `validate_ring_simplicity`）；
  - 外环严格包含分类与内环交叉/嵌套（r119 `classify_outer_loop`）；
  - 孔圆适配 `ensure_radius_fits`：形心在采样外环内/内环外（奇偶）且到所有采样边距离
    `≥ radius − 1e-9`。内接弦采样对适配是保守的（弦不超出真实曲线）。
- 采样 64 段圆 / `ceil(64·sweep/2π)` 段弧仍用于上述拓扑/适配与 `Unsupported` 拒绝规则。

## 回退规则

- `face_area::loop_area_centroid` 内：若某环包含 `Unsupported` 边，或圆/弧的 placement/法向/
  半径/角度无法做精确积分，或积分结果非有限，则**整个环**回退到现有
  `polygon_area_centroid(sampled)` 的 shoelace 面积/形心（`|A|`）；混合 `Line`+`Circle`+`Arc`
  的环仍逐边精确累加。
- 端到端 `HOLE FACE` 路径不受回退放宽：`sample_loop` 对**混合** `Unsupported` 曲线仍报
  `hole.face_bounds: ... unsupported boundary curve`，零写入、无内核调用；只有全是
  `Unsupported` 的空采样环仍按既有规则跳过（`hole.face_empty` 若无任何环）。回退只在直接调用
  helper 时可构造（新测试 `loop_area_centroid_falls_back_to_the_sampled_polygon_for_an_unsupported_edge`）。

## 测试（`crates/cad-app/src/tests/drawing/hole_face_exact.rs`）

纯 helper（`crate::app_hole::face_region::face_area::loop_area_centroid`，单位顶面标架）：

1. 直线环：40×40 正方形、4×2 矩形与 shoelace 参考一致（1e-9），面积 1600 / 8、形心 (20,20) / (2,1)。
2. 整圆：r=10 圆 (30,20) → `A = 100π`、`C = (30,20)`；与 64 边形面积
   `3200·sin(π/32) ≈ 313.654849` 相差 `> 1e-3`；反法向（`normal = −Z`）同面积/形心；反射
   placement（`diag(1,−1,1)`，det=−1）下 r=8 圆 (8,20) → `A = 64π`、`C = (8,−20)`。
3. 纯半圆（线 `(0,0)-(10,0)` + 上半圆 Arc，圆心 `(5,0)`、r=5）：`A = 12.5π ≈ 39.269908`、
   `C = (5, 20/(3π)) ≈ (5, 2.122065908)`；32 段采样半多边形
   `A ≈ 39.206856132`（差 0.063052）、`Cy ≈ 2.120361211`（差 1.705e-3），均 `> 1e-3`；反向环
   （线反向 + `normal = −Z`）面积/形心不变；下半圆 `Cy = −20/(3π)`。
4. 线+弧跑道：底/顶线 `(0,0)-(20,0)`、`(20,10)-(0,10)` + 右半圆圆心 `(20,5)` r=5 + 左半圆
   圆心 `(0,5)` r=5 → `A = 200 + 25π ≈ 278.539816`、`C = (10,5)`；采样（66 点）面积
   `≈ 278.413712`（差 0.126104），形心同为 (10,5)。
5. 回退：仅 `Unsupported` 边及 `Line + Unsupported` 混合环在 helper 中回退到给定采样多边形
   `[0,0][4,0][4,2][0,2]` → 面积 8、形心 (2,1)。

端到端（fake modeler 记录的 `Transform` 平移即孔中心；每条成功用例断言 `hole.applied`、
一次 revision、`SHIFTED_SHELL`、3 次内核调用、undo 恢复预切割 body）：

6. 外 40×40 方 + 内圆环 r=8 圆心 (8,20)：精确
   `Cx = (1600·20 − 64π·8)/(1600 − 64π) ≈ 21.724696189`、`Cy = 20`，半径 1 的 `HOLE FACE` 成功；
   64 边形采样的区域形心 `≈ 21.721529735`（差 3.166e-3），断言与采样值相差 `> 1e-3`。
7. 纯半圆面：半径 1 孔成功，孔中心 `(5, 20/(3π), 1)`；与采样形心 y 差 1.705e-3。
8. 全圆单环面 r=10 圆心 (30,20)：半径 1 孔成功，孔中心 `(30,20,1)`。
9. 线+弧跑道面：半径 1 孔成功，孔中心 `(10,5,1)`；helper 面积精确 `200 + 25π`。
10. 混合 `Unsupported` 环端到端仍 `hole.face_bounds`（含 `unsupported boundary curve`）、零
    revision、无 undo、无内核调用。

既有 `hole_face_region.rs` / `hole_face_loops.rs` / `hole_face_selfintersect.rs` / `hole_face.rs`
等测试未改：所有直线环面积/形心与 shoelace 一致；`hole_face_selfintersect.rs` 中 64 弦圆与
双 Arc 采样环成功用例为同心圆，精确积分后形心不变（0.5, 0.5），适配校验仍用采样多边形
（半径 0.2 远小于内接半径 0.3998），仍成功。

## 边界（事实）

- 精确积分仅覆盖 `Line` / `Circle` / `Arc`；`Unsupported` 在端到端采样阶段仍拒绝（混合）或
  产生空环（全 `Unsupported`），helper 回退采样多边形。
- 拓扑（简单性、包含/嵌套）与孔圆适配仍由采样多边形决定（保守近似），精确面积/形心只改变
  孔位与面积守卫数值。
- 未做真实内核/GPU/渲染/GUI 验证；无 schema、`FORMAT_MINOR`、payload、i18n 变化。

## 主控验证命令（本 lane 全部 NOT RUN）

```bash
cargo test -p cad-app hole_face_exact --locked
cargo test -p cad-app hole_face --locked
cargo check -p cad-app --all-targets --locked
cargo fmt --all -- --check
cargo clippy -p cad-app --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/test-check-file-naming.py
```

以上命令在本 lane **全部 NOT RUN**；任何编译/测试/fmt/clippy 结果以主控运行结果为准。
