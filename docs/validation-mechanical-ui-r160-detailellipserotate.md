# 验证记录：机械设计域第 160 轮 — `DETAILVIEW ELLIPSE cx cy rx ry [angle-deg]` 可选旋转角（`detailellipserotate`）

分支：`solidworks/r160-detailellipserotate`（基于 main `16e94e728`，含第 159 轮全部工作）
范围：`DETAILVIEW ELLIPSE` 椭圆边界的可选旋转角（`crates/cad-ui-core` 语法解析、
`crates/cad-app/src/app_drawing_detail.rs`、`app_drawing_detail_ellipse.rs`、测试、本文档）。
**不改** 依赖/patch/schema/`FORMAT_MINOR`/命令 ID/`command_payload.rs`/前端/i18n/插件/
assembly/hole/loft/EXTRUDECUT/sheet_format。`crates/cad-app/src/lib.rs` 未改（既有
`mod app_drawing_detail_ellipse;` / `pub use app_drawing_detail::DetailViewInput;`）。

所有验证由主控执行；本 lane **未运行** 任何 `cargo test` / `cargo build` / `cargo check` /
`npm test` / `npm run build` / `npx tsc` / 截图命令。下方验证命令全部为 **NOT RUN**。
本 lane 只用 `rustfmt --edition 2021` 对改动的 Rust 文件做了本地格式化（不是
`cargo fmt --all -- --check` 结果；`rustfmt --check` 对改动文件通过）。

## 1. 交付内容

`DETAILVIEW ELLIPSE cx cy rx ry [angle-deg]` 增加可选第 5 个 token：旋转角（度，有限值；
逆时针绕模型 +Z 轴）。省略 = 0（轴对齐椭圆，r159 行为）；省略时的裁剪、包围盒、边界实体、
父标记位置与 r159 逐字/逐位一致。既有 `DETAILVIEW cx cy r`（圆）、`DETAILVIEW RECT`、
`DETAILVIEW POLY` 的语法、校验码/文案、几何、诊断消息均未动。

### 1.1 语法解析（`crates/cad-ui-core/src/session/drawing_arguments/`）

- `detail_ellipse_argument.rs::parse_detail_ellipse_argument`（35 → 40 行）：
  `ELLIPSE` 后 4 或 5 个 token：`cx cy rx ry [angle-deg]`。
  - `cx,cy,rx,ry` 有限，`rx > 0 && ry > 0`（既有）；
  - 第 5 个 token 若存在必须是有限 `f64`（度）；任意有限值都被接受（负值、大于 360°、极大值
    由 parser 原样传入 payload）；非数字/`NaN`/`inf` 拒绝；
  - 少于 4 / 多于 5 个 token 拒绝；
  - 省略 angle 时 payload `angle_deg = 0.0`；显式 `0` 等价于省略。
- 错误文案更新为：
  `drawing.detail_argument: DETAILVIEW ELLIPSE takes four or five finite model values (cx cy rx ry [angle-deg]) with rx > 0 and ry > 0; got {text}`
- `drawtitle_argument.rs` 的 `ELLIPSE` 分支调用点不变（仍把 `words`（含关键字）与 `text` 传给
  helper）；仅更新 `parse_detailview_argument` 的文档注释（`ELLIPSE cx cy rx ry [angle-deg]`、
  ellipse 形式 4 或 5 个数；circle/rect/poly 规则不变）。
- `ELLIPSE` 关键字大小写不敏感；圆/RECT/POLY 的解析与拒绝文案逐字未动。

### 1.2 payload（`crates/cad-app/src/app_drawing_detail.rs`）

```rust
Ellipse { center: [f64; 2], rx: f64, ry: f64, angle_deg: f64 }
```

- `angle_deg` 单位是**度**，逆时针绕模型 +Z 轴；0 = 轴对齐。
- `CommandPayload::DetailView(crate::DetailViewInput)`（`command_payload.rs`）不变；枚举变体名
  不变，只加字段。payload 不持久化，无 schema/`FORMAT_MINOR` 变化；旋转通过边界实体
  `SemanticGeometry::Ellipse.major_axis` 的既有字段持久化（无新字段）。
- 所有构造点同步：`detail_ellipse_arguments.rs`（语法测试）、`detail_ellipse.rs`（host
  helper，`angle_deg: 0.0`）、`detail_ellipse_rotated.rs`（新，带角度）、
  `drawing_detail_view.rs`（既有椭圆用例补 `angle_deg: 0.0`，新增加旋转用例）。
- `DetailShape::Ellipse` 不变；`Boundary::Ellipse` 新增内部 `angle: f64`（弧度，已在 host 归一化
  到 `[0, 2π)`，不进入 payload）。

### 1.3 命令层校验（`app_drawing_detail.rs::detail_view`）

校验顺序与既有椭圆分支一致：payload → active paper sheet → 中心/半轴 → **角度** → layout →
viewports 限制 → 裁剪非空 → 模型 bounds；所有校验在 `next_transaction_id`/分配 id 之前，失败零写入。

| 条件（payload 直达） | 码 | 文案 |
|---|---|---|
| 中心非有限 | `drawing.detail_center` | 既有 `DETAILVIEW needs finite model coordinates` |
| 半轴非有限 / ≤0 / >10000 | `drawing.detail_ellipse` | 既有 `DETAILVIEW ELLIPSE needs positive semi-axes of at most 10000 model units` |
| 角度非有限（NaN/±inf） | **`drawing.detail_ellipse`** | **`DETAILVIEW ELLIPSE needs a finite rotation angle in degrees`**（新英文诊断） |
| 角度任意有限值 | 接受 | host 归一化：`angle_deg.rem_euclid(360.0).to_radians()` |

- 归一化：`angle = angle_deg.rem_euclid(360.0).to_radians()`。因此 `360°` → `0.0` 恰为轴对齐
  （`sin 0 = 0, cos 0 = 1`）；`-30°` 与 `330°` 产生同一弧度值；`1_000_000°` 归一化为 `280°`；
  负值/大于整圈值均按此归一化。会话层保留原值，host 是唯一归一化点。
- 诊断 `drawing.detail_created` 的椭圆消息去掉已不再成立的 “rotated ellipse boundaries,” 子句，
  新消息：
  `DETAILVIEW ELLIPSE: added a {DETAIL_<id>} detail view ({detail_rows} rows) from the top model projected into the ellipse and a {DETAILMARK_<n>} parent detail marker ({mark_rows} rows: boundary ellipse and A label); side-view details and associative updates are NOT IMPLEMENTED`
  圆/矩形/多边形诊断消息逐字不变。

### 1.4 旋转几何（`app_drawing_detail_ellipse.rs`，85 → 127 行）

椭圆是参数曲线 `p(t) = center + R(θ) · (rx cos t, ry sin t)` 的整圈，`R(θ)` 为绕 +Z 逆时针旋转；
隐式区域（`w = (x - cx, y - cy)`，`q = R(-θ) w`）：

```
(q_x / rx)^2 + (q_y / ry)^2 <= 1
q_x =  w_x cos θ + w_y sin θ
q_y = -w_x sin θ + w_y cos θ
```

函数签名（`angle` 为弧度、逆时针绕 +Z）：

- `clip_to_ellipse(a, b, center, rx, ry, angle)`：
  端点先经 `q = R(-θ)(p - center)`，再缩放 `(q_x/rx, q_y/ry)` 到单位圆盘；复用既有
  `clip_to_disc((0, 0), 1.0)`；仿射映射保持线段参数 `t` 不变，交回原线段求 `point_at(a,b,lo/hi)`。
  退化段/切点容差沿用 `clip_to_disc`（`aa <= 1e-18`、`hi - lo > 1e-9`）。
  `θ = 0`：`sin 0 = 0`、`cos 0 = 1`，`dx*1 + dy*0 = dx`、`-dx*0 + dy*1 = dy`，与 r159 的
  `(dx/rx, dy/ry)` 逐位一致。
- `ellipse_bounds(center, rx, ry, angle)`：旋转椭圆 AABB 支撑函数
  `half_x = hypot(rx cos θ, ry sin θ)`、`half_y = hypot(rx sin θ, ry cos θ)`，bbox =
  `(cx - half_x, cy - half_y) - (cx + half_x, cy + half_y)`。
  `θ = 0`：`hypot(rx, 0) = rx`、`hypot(0, ry) = ry`（精确），与 r159 `(cx±rx, cy±ry)` 相同。
- `ellipse(id, layer, center, rx, ry, angle)`：精确 `SemanticGeometry::Ellipse`：
  `center = (cx, cy, 0)`、`normal = (0, 0, 1)`、`major_axis = (rx cos θ, rx sin θ, 0)`、
  `ratio = ry / rx`、`start = 0`、`sweep = TAU`；`type_key = "AcDbEllipse"`、Model 空间、
  `DETAIL_<id>` 层（写入后统一 `draw_order = 8000 + index`，标记层为 9600）。
  由 `semantic.rs` 的约定 minor = `cross(normal, major_axis) = (-rx sin θ, rx cos θ, 0)`，点轨迹
  `center + major_axis cos t + minor * ratio sin t = center + R(θ)(rx cos t, ry sin t)`，对任意
  旋转角精确成立，无近似。
- `ellipse_marker_anchor(center, rx, ry, angle)`：父标记 `A` 的模型锚点取**同一参数点
  `t = 45°`**：`center + R(θ) · (rx/√2, ry/√2)` =
  `(cx + rx/√2 cos θ - ry/√2 sin θ, cy + rx/√2 sin θ + ry/√2 cos θ)`。
  `θ = 0` 时为 r159 的 `(cx + rx/√2, cy + ry/√2)`。
  `app_drawing_detail.rs` 中沿用既有流程：父视口 `model_to_paper.inverse()` 投影该点，再沿 45°
  方向外移 `DETAILMARK_LABEL_OFFSET = 2.0 mm`（`(+2/√2, +2/√2)`）；只替换边界点公式。

### 1.5 绑定到既有写出流程

- 边界实体写入（`DETAIL_<id>`）与父标记实体写入（`DETAILMARK_<n>`）均把 `*angle` 传给
  `ellipse(...)`；两处椭圆中心/半轴/ratio/start/sweep 与 draw_order 规则不变。
- 局部视口 `fit_bounds` 返回旋转 ellipse AABB，仍由 `fit_transform` 均匀映射到右带（或第三视口
  右下带）；父视口 clip/变换、`detail_band_split`、`layer_overrides`、跨图纸冻结、
  outcome.objects、一事务/一步 undo、保存/重开均沿用既有路径。
- `DETAIL A` 标签仍为固定纸面锚点 `(left_max + 14.0, min_y - 8.0)`，不随旋转变化。

## 2. 测试（已写，**NOT RUN**）

### 2.1 新 `crates/cad-app/src/tests/drawing/detail_ellipse_rotated.rs`（579 行，注册于 `tests/drawing/mod.rs`）

夹具（4 条模型 LINE + 1 条 POLYLINE，bounds `(-20,-20)-(20,20)`）：`y=0` 横线
`(-20,0)-(20,0)`、`x=0` 竖线 `(0,-20)-(0,20)`、对角线 `y=x` `(-20,-20)-(20,20)`、内置段
`(0,0)-(1,1)`、折线 `(-20,5)→(20,5)→(20,15)`（第二段在旋转椭圆外）。

1. `ellipse_detail_rotated_ninety_degrees_clips_and_writes_the_rotated_border`
   （`DETAILVIEW ELLIPSE 0 0 10 5 90`）：
   - 5 条裁剪副本：`y=0` → `(-5,0)-(5,0)`；`x=0` → `(0,-10)-(0,10)`；`y=x` →
     `(±2√5, ±2√5)`；内置段保留；`y=5` 折线段 → `(±5·√0.75, 5)`（第二段丢弃）；
   - 每个裁剪端点满足逆旋转方程 `(y/10)² + (-x/5)² <= 1 + 1e-6`；
   - 边界 ELLIPSE：center `(0,0,0)`、normal `(0,0,1)`、`major_axis = (0,10,0)`
     （`|x| < 1e-9`、`y ≈ 10`）、ratio `0.5`、start `0`、sweep `TAU`、`SpaceId::Model`、
     draw_order `8005`（5 副本 `8000..8004` + 边界）；
   - `ellipse_bounds((0,0),10,5, 90°)` = `(-5,-10)-(5,10)`；
   - 局部视口把该 AABB 拟入右带 `(160,60)-(277,190)`：`scale = min(117/10, 130/20)·0.9 = 5.85`，
     中心 `(218.5,125)` → 模型 `(-5,-10)`/`(5,10)` 映射到纸面 `(189.25,66.5)`/`(247.75,183.5)`；
   - `DETAIL A` 标签 `(164,52)`、`LayerId(0)`、`Paper(layout_id)`、draw_order `8006`；
   - 父标记 2 行：ELLIPSE `major_axis ≈ (0,10,0)`、ratio `0.5`、draw_order `9600`；`A` 标签
     draw_order `9610`，位置 = `R(90°)·(10/√2, 5/√2) = (-5/√2, 10/√2)` 经父视口
     `paper = (90,125) + model·2.7` 投影后沿 45° 外移 2 mm（≈ `(81.868272016, 145.506096654)`，
     容差 1e-6）；
   - `outcome.objects.len() == 9`（5 副本 + 边界 + `DETAIL A` + 标记椭圆 + 标记 `A`）；
     revision +1；一步 undo 回到单视口并移除 `DETAIL_`/`DETAILMARK_` 层。
2. `ellipse_detail_rotated_forty_five_degrees_uses_the_full_rotation_formulas`
   （`DETAILVIEW ELLIPSE 0 0 10 5 45`）：
   - 5 条裁剪副本：`y=0` → `(±2√10, 0)`；`x=0` → `(0, ±2√10)`；`y=x`（45° 时为主轴方向）→
     `(±10/√2, ±10/√2) = (±5√2, ±5√2)`；内置段保留；`y=5` → 解
     `(x+5)²/200 + (5-x)²/50 = 1` 得 `x² - 6x - 15 = 0` → `x = 3 ± 2√6`；
   - 所有端点满足逆旋转方程 `((dx cos45 + dy sin45)/10)² + ((-dx sin45 + dy cos45)/5)² <= 1 + 1e-6`；
   - 边界 ELLIPSE `major_axis = (10/√2, 10/√2, 0) = (5√2, 5√2, 0)`、ratio `0.5`、其余字段同 r159；
   - AABB 半宽 `sqrt((10/√2)² + (5/√2)²) = sqrt(62.5)`；局部视口中心 `(218.5,125)`、角点按
     `scale = min(117,130)/(2·√62.5)·0.9` 映射一致；
   - 父标记 ELLIPSE `major_axis = (5√2, 5√2, 0)`、ratio `0.5`、draw_order `9600`；
   - 父标记 `A`：`R(45°)·(10/√2, 5/√2) = ((rx-ry)/2, (rx+ry)/2) = (2.5, 7.5)` 模型点 →
     纸面 `(90,125)+(2.5,7.5)·2.7` + 2 mm 45° 外移 = `(98.164213562, 146.664213562)`（容差 1e-6）。
3. `ellipse_detail_normalises_the_rotation_angle`：
   - `360°` 的边界 `major_axis` 与 `0°` 完全相等（`(10,0,0)`，`assert_eq!` 元组）；
   - `-30°` 与 `330°` 的 `(center, major_axis, ratio)` 完全相等；
   - `30°` → `(10 cos 30, 10 sin 30) = (5√3, 5)`；
   - `1_000_000°` 有限且归一化成功，`hypot(major_axis.x, major_axis.y) ≈ 10`、ratio `0.5`。
4. `ellipse_detail_refuses_non_finite_rotation_angles_without_writing`：
   - angle `NaN`、`+inf`、`-inf` → 错误含 `drawing.detail_ellipse` 与
     `finite rotation angle in degrees`，revision/实体/图层/视口数零变化；
   - `rx = 0` 且 angle=45 → 仍为既有 `drawing.detail_ellipse` `positive semi-axes` 文案。

### 2.2 既有 `crates/cad-app/src/tests/drawing/detail_ellipse.rs`（同步）

- 仅同步两处新事实，断言未放宽：
  - helper 构造 `DetailViewInput::Ellipse` 补 `angle_deg: 0.0`（轴对齐回归，6 个既有测试逻辑不变）；
  - `drawing.detail_created` 精确诊断消息更新为去掉 `rotated ellipse boundaries, ` 的新文案
    （见 1.3）；其余实体/顺序/draw_order/视口/标签位置/undo 断言逐字不变。

### 2.3 `crates/cad-app/tests/drawing_detail_view.rs`（263 → 381 行）

- 既有 `an_ellipse_detail_view_survives_save_and_reinstall` 构造点补 `angle_deg: 0.0`，断言不变。
- 新增 `a_rotated_ellipse_detail_view_survives_save_and_reinstall`：
  `DetailViewInput::Ellipse { center: [50,30], rx: 30, ry: 20, angle_deg: 45 }` →
  `snapshot_document()` → 新 `HostController::install_snapshot`；断言局部视口数 2、`DETAIL_`
  边界 ELLIPSE 持久化 `center (50,30,0)`、normal `(0,0,1)`、`major_axis = (30/√2, 30/√2, 0)`
  （容差 1e-9）、ratio `20/30`、start 0、sweep `TAU`；所有裁剪副本端点满足 45° 逆旋转椭圆方程；
  `DETAIL A` 文本存在；`DETAILMARK_` 2 行且标记 ELLIPSE 同样带旋转 `major_axis`/ratio；
  父视口显示标记层、局部视口冻结标记层的 override 持久化。

### 2.4 `crates/cad-ui-core/src/session/tests/tests_commands/detail_ellipse_arguments.rs`（120 → 205 行）

- 解析：4 token 默认 `angle_deg: 0.0`；`ELLIPSE 50 30 30 20 45` → `angle_deg: 45.0`；
  小写 `ellipse 50 30 30 20 -30` → `-30.0`（原样传入，未归一化）；`... 360` → `360.0`；
  显式 `... 0` 与省略 angle 的解析结果相等；圆/RECT/POLY 回归不变。
- 拒绝（全部 `drawing.detail_argument:` 前缀 + 新文案含
  `DETAILVIEW ELLIPSE takes four or five finite model values (cx cy rx ry [angle-deg]) with rx > 0 and ry > 0`
  + `got {text}`）：
  - 0/1/2/3 个值；6 个值 `ELLIPSE 50 30 30 20 10 20`；多余 token；
  - 非数字/`NaN`/`inf` 半轴；`rx=0/ry=0`/负半轴（含带 angle 的 `... 0 20 45`、`... 30 -2 -30`）；
  - 非数字/`NaN`/`inf` 的第 5 个 angle token。
  （r159 中“5 个值被拒绝”的旧断言 `ELLIPSE 50 30 30 20 10` 因语法扩展改为接受，现替换为 6 个值
  拒绝断言，未放宽任何非法输入。）
- 分派：合法 4-token 与 5-token 椭圆参数都能到达空白会话的 `drawing.no_sheet`/`drawing.no_view`
  门；零半轴、6 个值、NaN angle 仍在 parser 拒绝；`normalize_command("DETAILVIEW") ==
  Some(CommandId::DetailView)` 不变。

### 2.5 旧断言同步清单（grep 核对）

- `DETAILVIEW ELLIPSE` 的 Rust 断言只出现在上述 `detail_ellipse_arguments.rs`、
  `detail_ellipse.rs`、`drawing_detail_view.rs`；均按新事实同步。
- `detail_ellipse.rs` 的 `rotated ellipse boundaries` 诊断断言、`detail_ellipse_arguments.rs` 的
  旧四值文案断言是唯一两处文案变更；圆/RECT/POLY/其它 `detail*` 测试未改。
- `docs/` 旧验证记录不作为新断言来源，未改（仅新增本文档）。

## 3. 边界与未验证声明

- 角度：任意有限度值（`rem_euclid(360.0)` 归一化），支持负值/大于整圈/极大值；非有限拒绝。
  归一化仅在 host；`360°` 精确等价 `0°`（轴对齐），`-30°` 与 `330°` 等价。
- 半轴仍限制 `> 0`、有限、`<= 10000`（圆半径上界一致），与 r159 相同；中心仍要求有限。
- 轴对齐 `angle = 0`（省略或显式 0）回归：裁剪变换/bbox/边界实体/父标记锚点在数学与浮点运算上
  与 r159 相同（`sin 0 = 0`、`cos 0 = 1`、`hypot(rx, 0) = rx`），既有 `detail_ellipse.rs`
  六项测试断言不变（除诊断文案与 helper 新字段）。
- 仍只复制 Model 空间的 `LINE` 与 `POLYLINE`（折线逐段裁剪、独立成 LINE）；`POINT`/`CIRCLE`/
  `ARC` 不复制；矩形/多边形无旋转；不做关联更新；不从侧视/剖视取局部；`DETAIL A` 仍固定纸面锚点。
- 无 schema/`FORMAT_MINOR`/命令 ID/选择器/前端/i18n/插件变更；`command_payload.rs` 与
  `lib.rs` 未改。
- **真实渲染/GPU/截图未验证（NOT RUN）**；边界实体正确性仅代码层与测试层（解析 + 实体字段 +
  持久化）覆盖。保存/重开仅覆盖 snapshot 序列化往返，不涉及 `.ymodel` schema 变化。

## 4. 主控验证命令（**全部 NOT RUN**）

```text
cargo test -p cad-app --lib detail_ellipse_rotated --locked                            NOT RUN
cargo test -p cad-app --lib drawing::detail_ellipse_rotated --locked                   NOT RUN
cargo test -p cad-app --lib drawing --locked                                           NOT RUN
cargo test -p cad-app --lib detail --locked                                            NOT RUN
cargo test -p cad-app --lib detail_ellipse --locked                                    NOT RUN
cargo test -p cad-app --test drawing_detail_view --locked                              NOT RUN
cargo test -p cad-ui-core --lib detail --locked                                        NOT RUN
cargo test -p cad-ui-core --lib detail_ellipse_arguments --locked                      NOT RUN
cargo check -p cad-app -p cad-ui-core --all-targets --locked                           NOT RUN
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings  NOT RUN
cargo fmt --all -- --check                                                             NOT RUN
python3 scripts/check-file-size.py                                                     NOT RUN
python3 scripts/check-file-naming.py                                                   NOT RUN
python3 scripts/check-command-docs.py                                                  NOT RUN
python3 scripts/check-i18n.py                                                          NOT RUN
```

未运行：全部命令（本 lane 禁止运行构建/测试/截图）；未改前端，未运行 `npm test` /
`npm run build` / `npx tsc`；未运行任何截图或 GPU 呈现。
已额外注意事项：只有 `rustfmt --edition 2021` 在本地改动文件上格式化通过（非仓库门禁结论）。

## 5. 文件清单

- `crates/cad-app/src/app_drawing_detail.rs`（`DetailViewInput::Ellipse.angle_deg`、
  `Boundary::Ellipse.angle`、host 有限角校验 + `rem_euclid(360).to_radians()` 归一化、clip/
  fit_bounds/边界实体/标记锚点传 angle、诊断/文档注释；952 行 ≤1000，+40）
- `crates/cad-app/src/app_drawing_detail_ellipse.rs`（`clip_to_ellipse`/`ellipse_bounds`/
  `ellipse` 增加 `angle` 参数并做旋转；新增 `ellipse_marker_anchor`；127 行）
- `crates/cad-app/src/tests/drawing/detail_ellipse.rs`（helper `angle_deg: 0.0`、诊断文案同步）
- `crates/cad-app/src/tests/drawing/detail_ellipse_rotated.rs`（新；4 项测试；579 行）
- `crates/cad-app/src/tests/drawing/mod.rs`（注册 `detail_ellipse_rotated`）
- `crates/cad-app/tests/drawing_detail_view.rs`（既有椭圆 payload 补字段；新增加旋转保存/重开）
- `crates/cad-ui-core/src/session/drawing_arguments/detail_ellipse_argument.rs`（4/5 token、
  `angle_deg`、新文案；40 行）
- `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs`（仅文档注释更新）
- `crates/cad-ui-core/src/session/tests/tests_commands/detail_ellipse_arguments.rs`（同步/新增
  4/5 token、拒绝与分派断言；205 行）
- `docs/validation-mechanical-ui-r160-detailellipserotate.md`（本文档）

未改：`crates/cad-app/src/command_payload.rs`、`crates/cad-app/src/lib.rs`、
`crates/cad-domain/src/semantic.rs`、`crates/cad-ui-core/src/session/commands/*`、
`argument_table.rs`、前端 `apps/desktop-ui`、i18n catalog、`docs/compatibility.md`、
`docs/mechanical-command-target.md`、`plugins/*`、assembly/hole/loft/EXTRUDECUT/
sheet_format/sheet_size、框/框板文件。

## 6. 风险点

- 旋转角在 `semantic.rs` 的 ELLIPSE 显示/裁剪/选择/测量路径中按 `major_axis` 旋转处理：本轮只
  验证了实体构造与持久化字段，未运行渲染/选择/测量契约（NOT RUN）；若下游存在只假设
  `major_axis.y == 0` 的旧代码，需主控全量测试暴露。r159 文档已记录 conic 构建支持任意
  `major_axis` 方向，但本轮未重跑。
- `ellipse_bounds` 用 `hypot` 计算旋转支撑函数：`θ=0` 时与原 `±rx/±ry` 精确相等（`hypot(rx,0)=rx`）；
  90°/45° 用例用 1e-9 容差。
- 诊断文案变化（去掉 `rotated ellipse boundaries, `）与 parser 文案变化已同步上述测试；若其它
  未 grep 到的文档/快照断言出现，需按新事实同步（不放宽）。
- 归一化 `rem_euclid(360.0)` 对极大有限角度精度受 `f64` 余数影响，但所有几何量仍有限且一致；
  测试覆盖 `1_000_000°`。
