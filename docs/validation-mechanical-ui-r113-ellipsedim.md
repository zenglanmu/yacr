# 第 113 轮机械设计域：`DRAWSMARTDIM` 支持可见模型 `ELLIPSE`（长轴直径标注）

分支：`solidworks/r113-ellipsedim`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r113-ellipsedim`，基于 main
`c0351595c`，含第 112 轮全部工作）。

**本 lane 的测试、编译、clippy、fmt、前端测试/构建/tsc、截图与其余门禁脚本全部
NOT RUN**：只编辑了源码、测试与文档，所有验证由主控统一运行。

## 范围与证据边界

- `DRAWSMARTDIM` 在既有单 ref `LINE`（线性）/`CIRCLE`（Ø 直径）/`ARC`（R 半径）
  与两 `LINE`（夹角）之外，新增单 ref 完整 `ELLIPSE` → 长轴直径标注：纸面 `Ø<major:.2>`
  TEXT + 一条引线 LINE，一条事务/一步撤销。
- 既有 LINE/CIRCLE/ARC 与两 LINE 角度的行为、文本、`draw_order`、诊断文案逐字不变；
  仅其它几何的 `drawsmartdim.not_line` 消息补提 ELLIPSE 与两 LINE 角度。
- 无 schema / `.ymodel` minor / 持久化字段 / `CommandId` / 命令名 / `CommandPayload` /
  前端逻辑变更；不新增依赖、不改 Cargo patch。
- i18n 只同步 `drawing.item.smart_dimension.hint` 的 zh-CN / en 两个值（补提
  ELLIPSE 长轴直径），键集/计数不变；同步前端精确断言。
- 契约测试是合成的 `DrawingDatabaseBuilder` 夹具；无真实 GPU / 渲染 / 真机 /
  GUI 交互证据，运行事实全部 NOT VERIFIED，等待主控运行。

## 语义（读 `crates/cad-domain/src/semantic.rs` 与既有椭圆消费者）

`SemanticGeometry::Ellipse { center, normal, major_axis, ratio, start, sweep }`：

- `major_axis` 是**半长轴向量**：长度 = 半长轴 `a = |major_axis|`，方向 = 长轴方向；
  长轴两端为 `center ± major_axis`（`grips_ellipse` 与 `MEASURE`/`AREA OBJECT`
  的既有约定一致）。
- `ratio` = 半短轴 / 半长轴（`b = a · ratio`）。显示/面积消费者按存储值逐字使用；
  本命令额外要求 `0 < ratio <= 1`（合法椭圆），`ratio > 1` 按退化拒绝。
- `start`/`sweep` 为参数化起角与扫掠角；完整椭圆存储为 `|sweep| == 2π`，部分椭圆
  （椭圆弧）的 `|sweep|` 小于整圈（与显示 tessellator 和 `AREA OBJECT` 的整圈规则
  `sweep.abs() >= TAU - 1e-9` 一致）。`sweep == 0` 同样按部分椭圆拒绝。
- 椭圆所在平面通过 `center`、法向 `normal`；长轴在平面内。

### 标注公式

记 `a = |major_axis|`，`major = 2a`（长轴直径）。

- 文本：`Ø{major:.2}`，字高 3.5 mm（与圆形直径/半径同格式、同 `radial_dimension_entities`
  写法）。
- `paper_center = viewport.model_to_paper(center)`
- `paper_major = viewport.model_to_paper(center + major_axis)`（长轴**正端**投影）
- 纸面长轴方向 `u = (paper_major - paper_center) / |paper_major - paper_center|`
- 文本锚点 `anchor = paper_major + 4.0 · u`（沿纸面长轴方向向外 4 mm）；若该方向
  退化（长度 ≤ 1e-9 或非有限），回退 `anchor = paper_major + (4, 4)`。
- 实体：先 LINE（`paper_major → anchor`，draw_order 100，layer 0，paper space），
  再 TEXT（位于 `anchor`，draw_order 101，layer 0，paper space）。复用
  `sheet_w.rs` 的 `radial_dimension_entities(candidate, layout, rim, anchor, "Ø", major)`
  （本轮把该函数从私有提升为 `pub(super)`，约定不变）。
- `outcome.objects = [line, text]`（与既有 CIRCLE/ARC 径向标注同序），一次事务 /
  一步撤销（`DrawingUndoRecord` patches 覆盖两实体）。
- 诊断：`code = "drawing.smart_dimension"`，消息
  `DRAWSMARTDIM: measured major diameter {major:.2} model units on layout {layout} and wrote a paper-space major-diameter annotation (angular smart dimensions are NOT IMPLEMENTED)`。

### 校验顺序与拒绝码

单 ref 通用前置与既有 CIRCLE/ARC 完全一致（payload 无参数、活动空间为 paper、
选择非空、至多 2 个、2 个走角度路径；同文档、无 instance/子元素、实体存在、
模型空间、几何在支持集内、layer 可见且未 frozen）。椭圆特有部分在新文件
`crates/cad-app/src/app_drawing_sheet/ellipse_dimension.rs`：

| 顺序 | 条件 | 码 |
|---|---|---|
| 1 | `center` 非有限 | `drawsmartdim.degenerate` |
| 2 | `|major_axis|` 非有限或 ≤ 1e-9 | `drawsmartdim.degenerate` |
| 3 | `major = 2|major_axis|` 非有限 / ≤ 0 | `drawsmartdim.degenerate` |
| 4 | `ratio` 非有限或不在 `(0, 1]`（`0`、负、`>1`、NaN、∞） | `drawsmartdim.degenerate` |
| 5 | `start` 或 `sweep` 非有限 | `drawsmartdim.degenerate` |
| 6 | `|sweep| < 2π - 1e-9`（椭圆弧 / 零扫掠） | `drawsmartdim.ellipse_partial` |
| 7 | `normal` 不面向活动视图（非 ≈ ±Z） | `drawsmartdim.not_in_view` |
| 8 | `center` 投影不在 `paper_bounds()` | `drawsmartdim.outside_view` |
| 9 | `center ± major_axis` 任一端点投影不在 `paper_bounds()` | `drawsmartdim.outside_view` |
| 10 | 前进方向（纸面长轴）退化 | 回退 `(4, 4)`，不拒绝 |

- 朝向检查复用 `app_drawing_items::normal_faces_view`（本轮改为 `pub(crate)`）。
- 其它几何（`POINT`、`SPLINE` 等）仍 `drawsmartdim.not_line`；消息更新为
  `DRAWSMARTDIM dimensions a LINE, CIRCLE, ARC or ELLIPSE, or two model LINEs for an angle; other geometry is not implemented`。
- 既有 `drawsmartdim.selection_required` / `one_entity` / `angle_lines` /
  `not_addressable` / `foreign_document` / `missing` / `not_model` /
  `not_in_view`（图层冻结）/ `degenerate`（LINE/CIRCLE/ARC）/ `outside_view`
  （LINE/CIRCLE/ARC）的文案与条件不变。

### 代码放置（行数门禁）

- `crates/cad-app/src/app_drawing_items.rs` 仅做最小分支：支持集加 ELLIPSE、
  `PlannedDim::Ellipse(Box<EllipseMajorPlanned>)`、调用
  `plan_ellipse_major_dimension` 与 `ellipse_major_dimension_entities`；
  文件 989 行（≤ 1000）。
- 新文件 `crates/cad-app/src/app_drawing_sheet/ellipse_dimension.rs`：校验/纸面规划/
  实体与诊断构建；`app_drawing_sheet.rs` 增加 `mod ellipse_dimension;` 与
  re-export。

## 测试

新增 `crates/cad-app/src/tests/drawing/smart_dim_ellipse.rs`（7 项，已在
`crates/cad-app/src/tests/drawing/mod.rs` 注册）：

1. `smart_dim_writes_a_major_diameter_dimension_for_the_selected_ellipse_and_undoes`：
   XY 平面椭圆 `center (60,35)`、`major_axis (30,0,0)`、`ratio 0.5` → `Ø60.00`；
   校验 leader 起点 = `model_to_paper(90,35,0)`、锚点 = `paper_major + 4·unit(paper_major − paper_center)`、
   `draw_order` 100/101、layer 0、paper、`objects=[line,text]`、诊断
   `drawing.smart_dimension` 含 `major diameter 60.00`、一步撤销后两实体消失且
   entity_count 恢复。
2. `smart_dim_measures_the_rotated_major_axis_of_an_ellipse`：
   `major_axis (0,20,0)` → `Ø40.00`，纸面端点 `model_to_paper(60,55,0)` 与锚点按公式。
3. `smart_dim_refuses_an_ellipse_off_the_view_plane_and_accepts_the_opposite_normal`：
   normal `(1,0,0)` / `(0,1,0)` → `drawsmartdim.not_in_view`；normal `(0,0,-1)`
   成功并写 `Ø60.00`。
4. `smart_dim_refuses_an_ellipse_on_a_hidden_or_frozen_layer`：
   隐藏 layer / `LAYVPI` 冻结 → `drawsmartdim.not_in_view`。
5. `smart_dim_refuses_an_ellipse_whose_centre_or_major_endpoint_is_outside_the_view`：
   单位变换 100×100 视图，中心 (200,200)、正端 (95,50)+10、负端 (5,50)−10 →
   均 `drawsmartdim.outside_view`。
6. `smart_dim_refuses_a_degenerate_ellipse`：
   `major_axis` 零 / NaN / ∞，`ratio` 0 / -0.5 / 1.5 / NaN / ∞，`start`/`sweep`
   NaN / ∞ → 均 `drawsmartdim.degenerate`。
7. `smart_dim_refuses_an_elliptical_arc`：
   `sweep = 0 / π / -π/2` → `drawsmartdim.ellipse_partial` 且消息含 `full ELLIPSE`。

既有测试同步：

- `crates/cad-app/src/tests/drawing/smart_dim.rs`：
  `smart_dim_refuses_without_a_selection_and_for_other_geometry` 中被当作
  “其它几何”的 `SemanticGeometry::Ellipse`（半椭圆）改为
  `SemanticGeometry::Point`，仍断言 `drawsmartdim.not_line`；其余
  LINE/CIRCLE/ARC/两 LINE 角度用例未改动。
- `apps/desktop-ui/test/ui-copy-clean-batch4.test.ts`：hint 正则由
  `LINE、CIRCLE 或 ARC` / `LINE, CIRCLE or ARC` 更新为
  `LINE、CIRCLE、ARC 或 ELLIPSE` / `LINE, CIRCLE, ARC or ELLIPSE`，并新增
  `长轴直径尺寸`/`完整椭圆` 与 `major-axis diameter dimension`/`full ELLIPSE`
  断言。

## 主控验证命令（全部 NOT RUN）

```text
cargo test -p cad-app --lib smart_dim_ellipse --locked
cargo test -p cad-app --lib smart_dim --locked
cargo test -p cad-app --lib drawing::smart_dim --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-app --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && node --test test/ui-copy-clean-batch4.test.ts)
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

以上命令在本 lane 全部 NOT RUN；结果以主控实际输出为准。

## 变更文件

- `crates/cad-app/src/app_drawing_items.rs`（仅 `draw_smart_dim` 最小分支 +
  `normal_faces_view` 可见性）
- `crates/cad-app/src/app_drawing_sheet/ellipse_dimension.rs`（新增）
- `crates/cad-app/src/app_drawing_sheet.rs`（`mod ellipse_dimension` 与 re-export）
- `crates/cad-app/src/app_drawing_sheet/sheet_w.rs`（仅
  `radial_dimension_entities` 改 `pub(super)`，未改约定/其它函数）
- `crates/cad-app/src/tests/drawing/smart_dim.rs`（旧 Ellipse 拒绝夹具改为 Point）
- `crates/cad-app/src/tests/drawing/smart_dim_ellipse.rs`（新增）
- `crates/cad-app/src/tests/drawing/mod.rs`（注册新测试模块）
- `crates/cad-ui-core/i18n/zh-CN.json`、`en.json`（仅
  `drawing.item.smart_dimension.hint`）
- `apps/desktop-ui/test/ui-copy-clean-batch4.test.ts`（hint 断言同步）
- `docs/validation-mechanical-ui-r113-ellipsedim.md`（本文件）

## 边界与风险点

1. **只支持面向活动视图（normal ≈ ±Z）的完整椭圆**：斜视/旋转视图、投影椭圆、
   椭圆弧（部分椭圆）不标注；`Ø` 始终表示长轴直径（`2|major_axis|`），不做短轴
   直径或椭圆选项对话框。
2. **`ratio > 1` 在本命令按退化拒绝**，尽管上游显示/面积消费者对导入的
   `ratio > 1` 逐字接受（不交换轴）；因此某些历史/导入椭圆可能被
   `DRAWSMARTDIM` 以 `drawsmartdim.degenerate` 拒绝，而不是交换长短轴。
3. **完整椭圆判定沿用 `|sweep| >= TAU - 1e-9`**：`sweep = 0` 不被当作整圈；若
   某导入器用 `sweep = 0` 表示完整椭圆，本命令会按 `ellipse_partial` 拒绝（与
   `AREA OBJECT` / tessellator 一致）。
4. **文本锚点沿纸面长轴方向外移 4 mm**，与 CIRCLE/ARC 的 `(4,4)` 45° 锚点不同；
   若长轴纸面投影退化为零（仅在存储的 major_axis 不位于视图平面内的畸形数据下）
   回退 `(4,4)`。
5. **未做共面性（`normal · major_axis == 0`）额外校验**：数据库校验层已拒绝
   法向与长轴平行的椭圆，本命令只要求 normal ≈ ±Z 与纸面端点落在视图内。
6. 契约测试使用合成夹具，NOT RUN；主控运行后以实际输出为准。文件行数是编辑
   后计数，`cargo fmt` 后可能变动（`app_drawing_items.rs` 989 行，余量 11 行）。
