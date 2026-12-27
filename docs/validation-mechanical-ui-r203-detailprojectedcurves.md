# 验证记录：机械设计域第 203 轮 — `DETAILVIEW` 非 XY 平面体边圆/弧按模型 XY 投影近似（lane `detailprojectedcurves`）

分支：`solidworks/r203-detailprojectedcurves`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r203-detailprojectedcurves`，基于 main `34f3f9243`，
含第 202 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：只编辑了文件，所有验证由主控统一运行。
运行事实全部 **NOT VERIFIED**。

无 schema/minor、无新命令 ID、无插件/依赖，无 i18n/前端变化。无新诊断码（复用
`drawing.detail_approx` 既有码与文案 `DETAILVIEW: copied {n} CIRCLE/ARC/ELLIPSE/SPLINE curve(s)
as clipped line-segment approximations`，非 XY 体圆/弧每条款计 1）。新 Rust 诊断英文。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/app_drawing_detail_body.rs`（75 → 212 行） | 非 XY 平面体边 CIRCLE/ARC 不再跳过：新增 `projected_body_curve`/`projected_curve_frame`/`sample_projected_points` 与常量 `MIN_NORMAL_LENGTH=1e-12`、`FULL_TURN_MARGIN=1e-9`；`add_model_sources` 对 `body_edge_geometry(...) == None`（仅非 XY 体圆/弧）走投影采样并调用 `Copies::add_sampled_curve`；XY 路径仍走原 `Copies::add` |
| `crates/cad-app/src/app_drawing_detail_curves.rs`（944 → 962 行） | 新增 `Copies::add_sampled_curve(points, boundary)`：相邻点经既有 `add_segment` 裁剪（含 `<= 1e-9` 退化守卫），至少一段存活时 `curves += 1`；不产生 `exact`/`points`；`ARC_SEGMENT_CAP` 改 `pub(crate)` 以复用同一 256 上限；模块文档更新体边投影说明 |
| `crates/cad-app/src/tests/drawing/detail_body_edges.rs`（637 → 666 行） | 同步第 4 项（非 XY 体圆/弧）旧“跳过 + `detail_empty` 零写入”→ 新“投影近似 + `detail_approx` 成功写入”；模块文档、新增 `TWO_APPROX` 常量；其余 8 项未改 |
| `crates/cad-app/src/tests/drawing/detail_projected_curves.rs`（新增 504 行） | 8 项新测试（edge-on 圆 64 段、倾斜圆 64 段、半圆弧 32 段、穿边界裁剪 44 段、全在外 `detail_empty`、XY 精确 + 非 XY 近似 + LINE 混合、XY ±Z 精确路径回归、非有限法向跳过） |
| `crates/cad-app/src/tests/drawing/mod.rs` | 注册 `mod detail_projected_curves;`（按字母序，`detail_poly` 与 `detail_rect` 之间） |
| `AGENTS.md`（DETAILVIEW 句） | 更新为：体边 CIRCLE/ARC 在模型 XY 平面（法向 ±Z，−Z 弧换到 +Z 帧）照旧精确/采样；其它平面的体边 CIRCLE/ARC 按模型 XY 投影采样为折线段裁剪并计入 `drawing.detail_approx`（每条曲线计 1） |
| `docs/validation-mechanical-ui-r203-detailprojectedcurves.md`（新增） | 本记录 |

未改 `app_drawing_detail.rs`（995 行，保持不动）、`app_drawing_view_body.rs`、r199/r200 既有夹具
helper、`detail_empty`/`detail_approx` 诊断文案。所有改动文件 ≤1000 行（最大
`app_drawing_detail.rs` 995 行、`app_drawing_detail_curves.rs` 962 行）。无 `enum`/`namespace`/
参数属性（Rust 既有 enum 除外）；无 `part<数字>` 命名。

## 2. 实现（采样公式与行为）

`add_model_sources`（`app_drawing_detail_body.rs`）：

```rust
let body = matches!(entity.geometry, SemanticGeometry::Body3d(_));
for expanded in expand_source(entity) {
    let geometry = &expanded.geometry;
    if let Some(xy_geometry) = body_edge_geometry(geometry, body) {
        copies.add(&xy_geometry, boundary);
    } else if let Some(points) = projected_body_curve(geometry) {
        copies.add_sampled_curve(&points, boundary);
    }
}
```

- `body_edge_geometry` 保持不变：非体源原样克隆；体 Circle/Arc 法向满足
  `|n.x|,|n.y| <= 1e-9 && ||n.z|−1| <= 1e-9`（`XY_TOLERANCE`） → 原样返回（−Z 弧按既有
  `normal=(0,0,1)`、`start'=π−start`、`sweep'=−sweep` 换到 +Z 帧）；**非 XY（不满足 `xy`）→ `None`**；
  其它（Line 等）原样克隆。
- `None` 只可能来自非 XY 体 Circle/Arc，调用点交给 `projected_body_curve`。
- **帧**：`let (u, v, _) = cad_geometry::arbitrary_axis(normal);`（该函数内部归一化 normal，极短法向
  回退 +Z；调用前先校验 normal 全部分量有限且 `length(normal) >= 1e-12`，否则跳过；center 有限、
  radius 有限且 `> 0`）。
- **圆（非 XY）**：`n = CIRCLE_SEGMENTS = 64`；`i = 0..=64`，`θ = 2π * i / 64`；
  世界点 `center + radius * (cos θ * u + sin θ * v)`，取 `(x, y)`；65 点闭合折线，**末点显式置为
  首点**（避免 `sin 2π` 浮点残差产生极短末段）。随后 `add_sampled_curve` 对 64 个相邻点对裁剪闭合。
- **弧（非 XY）**：`start` 是 `SemanticGeometry::Arc` 的 f64 角，已处于
  `arbitrary_axis(normal)` 的 `(u, v)` 帧（由 r199 `app_drawing_view_body::convert_edge` 写入），
  无需再用 `atan2` 重算。校验 `start`/`sweep` 有限且 `|sweep| > 1e-9`，否则跳过。
  - 全转（`|sweep| >= 2π − 1e-9`，与 XY `arc_segments` 同阈值）：64 段闭合（65 点，末点=首点），
    `θ = start + 2π * i / 64`；
  - 否则 `segments = ceil(|sweep| / 2π * 64).clamp(2, 256)`（与 XY `arc_segments` 同公式，
    复用 `pub(crate) ARC_SEGMENT_CAP = 256`）；`i = 0..=segments`，
    `θ = start + sweep * i / segments`，`segments + 1` 点开放折线。
- **采样点非有限** → 整条曲线跳过（不产生任何副本/计数）。非法 center/radius/normal（非有限、
  非正半径、退化法向）→ 跳过。
- **投影退化不特殊处理**：edge-on 圆/弧（如 normal `(0,1,0)` 的圆、normal `(1,0,0)` 的半圆弧）
  投影成 x 或 y 方向线段，仍逐弦裁剪并计入 1；相邻投影点重合 ≤1e-9 的弦由 `add_segment` 既有
  退化守卫丢弃，不写零长度 LINE。
- **`Copies::add_sampled_curve`**：`points.windows(2)` 逐段调用 `add_segment`（`boundary.clip_segment`
  + `hi−lo > 1e-9` 写入 `segments`）；写前写后比较 `segments.len()`，新增 ≥1 段则 `self.curves += 1`；
  全部在边界外（无新增段）不计数；不写入 `exact`/`points`。`is_empty()`（segments/points/exact）
  决定 `drawing.detail_empty`：全在外且无其它源 → `detail_empty` 零写入。
- XY 平面体圆/弧（±Z）保持 r200 全部既有路径：精确复制 / 穿边界 64 弦采样 / −Z 弧换帧；
  体 LINE 仍按 XY 投影裁剪。非体 2D 源行为完全不变。

## 3. 测试（未运行）

### 3.1 旧测试同步（`detail_body_edges.rs`）

- 仅第 4 项变化：原 `non_xy_body_circles_and_arcs_are_skipped_without_writing`（normal `(0,1,0)`
  圆 + normal `(1,0,0)` 弧，`(20,15) r30` 边界内）由“`drawing.detail_empty` 拒绝、revision/实体数/
  viewport 不变”改为：
  `non_xy_body_circles_and_arcs_are_projected_and_approximated` —— 成功写入、revision+1；
  diagnostics 恰 2（`detail_created` + `detail_approx`，approx 文案 = `TWO_APPROX`，2 条款曲线）；
  `detail_created` 消息含 `detail view (82 rows)`（80 投影弦 + 边界圆 + DETAIL A 标签）；`objects.len() == 84`
  （80 弦 + 边界圆 + DETAIL A 标签 + 标记圆 + 标记 A 标签）；DETAIL 层 80 条 LINE（非 XY 圆
  normal `(0,1,0)` 投影为 y=15、x∈[15,25] 的 64 条水平弦；非 XY 弧 normal `(1,0,0)`、sweep π/2
  投影为 x=20、y∈[15,20] 的 16 条竖直弦）；DETAIL 层 Arc 行数 0；`detail_circles` 仅边界圆
  `[(20,15,1,30)]`；viewports==2。旧断言中的其它 8 项（XY 盒/圆柱/XY 穿边界/Unavailable 与全
  Unsupported/混合/保存重开/−Z 弧）未改。
- 模块文档改为“非 XY 体圆/弧投影采样并计 `detail_approx`”。

### 3.2 新测试 `detail_projected_curves.rs`（8 项，复用 r199/r200 夹具）

夹具：`view_body_edges_helpers`（`exact_body_entity`/`single_face_brep`/`line_curve`）、
`view_curves_helpers`（`sheet_app`/`make_sheet`/`drawing`/`close`/`point3`/`sorted_segment`/
`assert_segment`）；局部 helper `detail_circle`/`detail_layer`/`layer_rows`/`detail_lines`/
`detail_circles`/`approx_message`/`xy_circle`/`total_line_length`。

1. `edge_on_non_xy_body_circle_projects_to_sixty_four_horizontal_chords`：
   body 圆 center `(20,15,0)`、normal `(0,1,0)`、r5（`arbitrary_axis` 帧 u=(−1,0,0)、v=(0,0,1)）
   → 投影 y=15、x∈[15,25]；边界 `(20,15) r30`。断言 diagnostics `[detail_created, detail_approx]`、
   approx 逐字 `ONE_APPROX`、`detail view (66 rows)`、objects 68；DETAIL 层 64 条 LINE 全 y=15、
   min x=15 / max x=25、总弦长=20（15→25→15）；仅边界 CIRCLE；层行数 65。
2. `tilted_non_xy_body_circle_projects_to_sixty_four_elliptical_chords`：
   normal `(0, 1/√2, 1/√2)`、r5 → 投影椭圆 x∈[15,25]、y∈[15−5/√2, 15+5/√2]；断言 64 条 LINE、
   四向极值（`close` 1e-9）、`detail_approx` 1 条 `ONE_APPROX`、仅边界 CIRCLE。
3. `non_xy_half_arc_projects_to_thirty_two_chords`：
   body 弧 center `(20,15,0)`、normal `(1,0,0)`、r5、start `(20,20,0)` → end `(20,10,0)`
   （sweep π）；投影 x=20、y 20→10；断言 32 条 LINE（`ceil(0.5*64)`）、y 极值 10/20、总弦长=10、
   `detail view (34 rows)`、objects 36、DETAIL 层无 Arc、approx `ONE_APPROX`。
4. `non_xy_circle_crossing_the_boundary_is_clipped_to_forty_four_chords`：
   body 圆 center `(30,15,0)`、normal `(0,1,0)`、r10（投影 x∈[20,40] y=15）；边界 `(20,15) r15`
   （界内 x∈[5,35]）。断言 44 条 LINE（64 弦中 x>35 的 20 条全丢弃，2 条跨界裁剪、42 条全在界内）、
   全部端点距 (20,15) ≤15+1e-6、min x=20 / max x=35、总弦长=30、`detail view (46 rows)`、
   仅边界 CIRCLE、层行数 45。
5. `projected_body_curve_wholly_outside_the_boundary_is_empty`：
   body 圆 center `(100,15,0)`、normal `(0,1,0)`、r5（投影远离边界 `(20,15) r30`）→
   `drawing.detail_empty` 拒绝；revision、实体数不变、无 `DETAIL_` 层、viewports 仍 1；
   全在外不计数（无大概）。
6. `mixed_xy_exact_and_projected_body_curves_keep_counts_and_order`：
   单 body 边顺序 `[XY 圆 (10,10) r2 exact, 非 XY 圆 (20,15) normal (0,1,0) r5, LINE (0,0)→(5,0)]`；
   边界 `(20,15) r30`。断言 diagnostics `[detail_created, detail_approx]`（approx `ONE_APPROX`）、
   `detail view (69 rows)`、objects 71；65 条 LINE（64 投影弦 + 1 体 LINE，最后一条为
   `(0,0)→(5,0)`）；`detail_circles` 排序 `[(10,10,1,2), (20,15,1,30)]`。
7. `xy_body_circle_and_negative_z_arc_keep_existing_exact_copies`：
   body `[XY 圆 +Z (20,15) r3, −Z 弧 (15,15)→(20,20) r5]` → diagnostics 仅 `detail_created`；
   无 LINE；`detail_circles` `[(20,15,1,3), (20,15,1,30)]`；恰 1 条 `AcDbArc`，normal `(0,0,1)`、
   start π、sweep −π/2（r200 换帧保持）。
8. `non_finite_projected_body_curve_is_skipped`：
   body 圆 center `(f64::MAX,15,0)`、normal `(0,1,0)`、radius `f64::MAX`（输入有限但 XY 投影采样
   在 θ=π 处溢出为 +∞）→ 采样非有限检查跳过整条曲线 → `drawing.detail_empty`；revision 不变、
   无 `DETAIL_` 层。

## 4. 旧测试与文档同步（未运行）

- 仅 `detail_body_edges.rs` 第 4 项按新事实修改（见 3.1）；其它 detail 测试（`detail_curves`/
  `detail_arc_inside`/`detail_ellipse*`/`detail_spline_source`/`detail_source_filter` 等）夹具为
  2D 源或无 `Body3d`/`Unavailable` 体，行为不变。
- `detail_empty`/`detail_approx`/`detail_created` 文案逐字未改；`app_drawing_detail.rs` 未改。
- `AGENTS.md` DETAILVIEW 句按上文更新；`docs/mechanical-command-target.md` 的 r200 历史行未改
  （历史记录保留，由主控在 r203 台账行补记）。

## 5. 主控验证命令（未运行，NOT RUN）

```bash
cargo test -p cad-app --lib detail_projected_curves
cargo test -p cad-app --lib detail_body_edges
cargo test -p cad-app --lib detail
cargo test -p cad-app --test drawing_detail_view
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

（若主控需要统一格式，运行 `cargo fmt --all`；本 lane 未运行。）

## 6. 风险点

- **投影语义是 XY 正投影，不是真正的视图投影**：非 XY 体圆/弧按模型 XY 正投影（忽略 z）采样；
  倾斜圆/弧得到椭圆/折线投影，edge-on 得到线段。与既有 DETAILVIEW 的 XY 平面语义一致，
  但不等同于带方向视图的三维投影；无隐藏线消除/无关联更新（既有边界）。
- **`arbitrary_axis` 帧约定**：非 XY 弧的 `start`/`sweep` 以 `arbitrary_axis(normal)` 帧存储；
  投影采样依赖同一函数与 r199 `convert_edge` 约定。若未来改动 `arbitrary_axis` 或 Arc 约定，
  需同步本模块。圆不依赖帧（整圈点集与帧无关）。
- **采样密度固定**：整圆 64 段、弧 `ceil(|sweep|/2π*64)` clamp 2..=256（与 XY 阈值一致）；
  大半径小弧可能弦误差明显（与既有 XY 采样同一已知近似边界）。
- **ε 门限**：`|sweep| <= 1e-9` 的弧、退化法向 `length < 1e-12`、非有限参数/样本被跳过；
  `|sweep| >= 2π−1e-9` 的 Arc 按全转闭合 64 段（r199 转换永不产生，防御性分支）。
- **每条款计 1**：非 XY 圆/弧无论产生多少裁剪弦只使 `curves += 1`（既有 `add_curve` 语义）；
  全在外不计数，若整个 detail 无其它源则为 `drawing.detail_empty`（零写入）。
- **未运行验证**：以上断言/预期均为代码阅读与手工推导结论，主控运行前一律 NOT VERIFIED；
  新测试文件尚未经 `cargo fmt`/编译检查。
