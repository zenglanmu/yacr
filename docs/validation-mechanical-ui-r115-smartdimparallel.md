# 第 115 轮机械设计域：`DRAWSMARTDIM` 两条平行可见模型 LINE → 线间距离标注

分支：`solidworks/r115-smartdimparallel`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r115-smartdimparallel`，基于 main
`e1f5693a7`，含第 114 轮全部工作）。

**本 lane 的测试、编译、clippy、fmt、前端测试/构建/tsc、截图与其余门禁脚本全部
NOT RUN**：只编辑了源码、测试、i18n 与文档，所有验证由主控统一运行。

## 范围与证据边界

- `DRAWSMARTDIM` 选中恰 2 个可见模型空间 `LINE` 时：
  - 两线**非平行** → 既有两线锐角角度路径逐字不变；
  - 两线**平行**（含反向平行）且非共线 → 新增：模型垂直距离 `d` 的纸面线性尺寸，
    复用既有 `linear_dimension_entities`（尺寸线 + 两个端标记 + 数值 TEXT）；
  - 两线**共线** → 新语义拒绝 `drawsmartdim.degenerate`，零写入。
- 既有单 ref `LINE`（线性）/ `CIRCLE`（Ø 直径）/ `ARC`（R 半径）/ 完整 `ELLIPSE`
  （长轴直径）与两 LINE 角度（非平行）的行为、文本、`draw_order`、诊断文案、
  `objects` 顺序逐字不变。
- 无 `CommandId` / 命令名 / `CommandPayload` / schema / `.ymodel` minor / 持久化字段 /
  前端逻辑变更；不新增依赖、不改 Cargo patch。
- i18n 只同步 `drawing.item.smart_dimension.hint` 的 zh-CN / en 两个值（补提两平行线
  距离），键集/计数不变；同步前端精确断言。
- 契约测试为合成的 `DrawingDatabaseBuilder` / 手写 `Layout` 夹具；无真实 GPU / 渲染 /
  真机 / GUI 交互证据，运行事实全部 NOT VERIFIED，等待主控运行。

## 语义与公式（`crates/cad-app/src/app_drawing_sheet/parallel_dimension.rs`）

记第 1 条线端点为 `a1`（起点）、`b1`（终点），第 2 条线端点为 `a2`（起点）、`b2`
（终点）；`u1 = unit(b1 − a1)`、`u2 = unit(b2 − a2)`（模型空间三维单位方向）。

- **平行判定**：`|cross(u1, u2)| = length(u1 × u2) = sin θ`；`sin θ ≤ 1e-6`
  视为平行（含反向平行：`u2 = −u1` 时 `u1 × u2 = 0`）。容差与既有角度分支
  `ANGLE_PARALLEL_EPS = 1e-6` 一致。`sin θ > 1e-6` 返回 `Ok(None)`，由调用方
  继续执行既有 `paper_angle` 角度逻辑（不改动）。
- **模型距离**：`d = |cross(u1, b2 − a1)|`（`length(u1 × (b2 − a1))`）。对平行线，
  取任一端点投影结果相同（测试覆盖同向、反向、斜向）。
- **共线**：`d ≤ 1e-9` → `drawsmartdim.degenerate`，消息
  `the two lines are collinear; their distance is zero`；零写入（不生成候选实体、
  不进事务）。两行几何完全相同也按共线拒绝；`SelectionSet` 对同一实体去重，
  同一实体无法以两条 ref 进入两线分支（会走单 entity 路径）。
- **垂足**：从 `a1` 向第 2 条线的无限支撑线作垂线：
  `along = dot(a1 − b2, u2)`，`foot = b2 + u2 · along`。`a1 − foot` 垂直于 `u2`，
  `|a1 − foot| = d`。
- **纸面点**：`a_paper = viewport.model_to_paper(a1)`，
  `b_paper = viewport.model_to_paper(foot)`；`a` 在第 1 条线上、`b` 在第 2 条线上，
  两者是垂足对。两线四端点已在两线共用循环里校验投影在 `viewport.paper_bounds()`
  内；本 helper 再校验 `a_paper` 与 `b_paper` 都在 `paper_bounds()` 内（容差 1e-9），
  否则 `drawsmartdim.outside_view`，消息
  `the perpendicular distance between the two parallel LINEs does not project inside the active view`。
- **退化保护**：任一 LINE 模型长度非有限或 ≤ 1e-9 → `drawsmartdim.degenerate`；
  相对方向非有限 → `drawsmartdim.degenerate`；`d` 非有限 → `drawsmartdim.degenerate`。
- **判定顺序**：`app_drawing_items.rs` 的两线循环先做既有全部校验（选择数量、外文档、
  instance/子元素、实体存在、模型空间、`LINE` 类型（否则 `drawsmartdim.angle_lines`）、
  layer 可见且未冻结（否则 `not_in_view`）、两端点投影在视图内（否则 `outside_view`）、
  纸面长度非退化（否则 `degenerate`）），再调用
  `plan_parallel_line_dimension(first, second, viewport)`：
  平行 → 距离路径；非平行 → 原 `paper_angle` 角度路径。

### 标注实体与文本

复用 `sheet_w.rs` 的
`linear_dimension_entities(candidate, layout, a_paper, b_paper, d)`，与 `DRAWDIM` /
单 `LINE` 智能尺寸同一 helper、同一约定：

- `outcome.objects` 顺序 / 实体顺序（4 个）：
  1. 尺寸线 `LINE a_paper → b_paper`，`draw_order = 100`；
  2. 起点端标记 `LINE`（沿尺寸线纸面法向 ±1 mm，共 2 mm），`draw_order = 101`；
  3. 终点端标记 `LINE`（同上），`draw_order = 102`；
  4. 数值 `TEXT`：位于 `((a_paper + b_paper) / 2) + (0, 3.0)`，字高 3.5，内容
     `format!("{d:.2}")`（模型垂直距离，无前缀，与线性尺寸同格式），
     `draw_order = 103`。
- 全部实体：`layer = LayerId(0)`、`space = SpaceId::Paper(layout)`；线型
  `AcDbLine`、文本走既有 `paper_text`（`AcDbText` 风格）。
- 一条事务 / 一步撤销：`apply_drawing_changes_with_blocks_display_layers_and_layouts`
  标签 `"drawsmartdim"`，`DrawingUndoRecord` patches 覆盖 4 个实体，`scope.header()`；
  `outcome.changes` 为该事务 `ChangeSet`。
- 诊断：`code = "drawing.smart_dimension"`，消息
  `DRAWSMARTDIM: measured distance {d:.2} model units between two parallel lines on layout {layout.0} and wrote a paper-space linear annotation`。

### 拒绝码一览

| 条件 | 码 | 说明 |
|---|---|---|
| 同文档无效 / 外文档 | `drawsmartdim.foreign_document` | 两线共用循环既有 |
| instance 或子元素 | `drawsmartdim.not_addressable` | 既有 |
| 实体不存在 | `drawsmartdim.missing` | 既有 |
| 非模型空间 | `drawsmartdim.not_model` | 既有 |
| 任一 ref 不是 LINE（圆心/弧/椭圆/点等） | `drawsmartdim.angle_lines` | 既有，两 LINE 路径专用 |
| layer 隐藏或视口冻结 | `drawsmartdim.not_in_view` | 既有 |
| 任一端点投影不在视图内 | `drawsmartdim.outside_view` | 既有 |
| 纸面长度退化 | `drawsmartdim.degenerate` | 既有 |
| 两线平行且共线（`d ≤ 1e-9`） | `drawsmartdim.degenerate` | **新语义**；消息含 `collinear` |
| 平行且垂足 `a_paper`/`b_paper` 不在视图内 | `drawsmartdim.outside_view` | 新分支 |
| 非平行 | — | 走既有角度路径（锐角 ARC + 文本） |

- **`drawsmartdim.parallel` 不再由两线智能尺寸产生**：所有 `|cross(u1,u2)| ≤ 1e-6`
  的模型 LINE 对都在调用 `paper_angle` 之前进入距离/共线分支，不会到达
  `paper_angle` 的旧平行拒绝。`paper_angle` 内的旧守卫保留以逐字保持非平行角度
  路径（在支持的统一比例视口下不可达；未改动角度代码）。
- 旧测试 `smart_dim_angle.rs::smart_dim_angle_refuses_parallel_and_collinear_lines`
  改为 `smart_dim_angle_refuses_collinear_lines`：原“同向偏移平行”用例（现在成功，
  见新文件水平/垂直测试）换成两条重叠共线线段，另加反向共线；两例均断言
  `drawsmartdim.degenerate` + 消息含 `collinear` + revision/entity 数不变。
- 其它几何单 ref 仍 `drawsmartdim.not_line`；`smart_dim.rs` 中两行
  （LINE + CIRCLE）用例仍断言 `drawsmartdim.angle_lines`，未改动。

## 代码放置（行数门禁）

- 新文件 `crates/cad-app/src/app_drawing_sheet/parallel_dimension.rs`（233 行）：
  模型/纸面几何校验与规划 `plan_parallel_line_dimension`、实体/诊断
  `parallel_dimension_entities`、方法 `Application::draw_smart_parallel_dim`
  （事务/实体批/撤销/outcome）。
- `crates/cad-app/src/app_drawing_sheet.rs`：新增 `mod parallel_dimension;` 与
  re-export `plan_parallel_line_dimension`、`ParallelLinesPlanned`（只加 2 行）。
- `crates/cad-app/src/app_drawing_items.rs`（997 行 ≤ 1000）只做最小分派：
  `draw_smart_angle_dim` 的两线循环额外收集模型端点 `model_lines`，循环后调用
  `plan_parallel_line_dimension`，`Some` 时 `return self.draw_smart_parallel_dim(...)`；
  `None` 时落到原 `paper_angle` + `angle_dimension_entities` 代码（逐字不变）。
  未改 `sheet_w.rs`、`draw_title.rs`、`create_sheet`/图框/标题栏。
- 新测试 `crates/cad-app/src/tests/drawing/smart_dim_parallel.rs`（650 行），
  `crates/cad-app/src/tests/drawing/mod.rs` 注册 `mod smart_dim_parallel;`。

## 测试（新 `smart_dim_parallel.rs`，9 项）

1. `smart_dim_parallel_writes_a_distance_dimension_for_horizontal_lines_and_undoes`：
   矩形夹具 + 水平线 y=30（10,30）→（60,30）与 y=42（10,42）→（60,42）；
   `d = 12`、`a_paper = model_to_paper(10,30)`、`b_paper = model_to_paper(10,42)`；
   断言 4 entities 顺序/位置/`draw_order` 100..=103/layer 0/paper/文本 `12.00`
   位于中点 +3 mm、诊断含 `distance 12.00`、revision +1、一步撤销恢复
   entity_count 并移除文本。
2. `smart_dim_parallel_writes_a_distance_dimension_for_vertical_lines`：
   x=10 与 x=30（y 10→50）→ `20.00`，`a = model_to_paper(10,10)`、
   `b = model_to_paper(30,10)`。
3. `smart_dim_parallel_measures_the_perpendicular_distance_of_skew_lines`：
   3-4-5 方向 `u=(0.6,0.8)`、`n=(−0.8,0.6)`，line 2 起点
   `a1 + along·u + d·n`（`along=5`），分别 `d = 3` 与 `d = 6`；断言文本 `3.00` /
   `6.00`、`b_paper = model_to_paper(a1 + d·n)`（垂足公式）、诊断含 `distance`。
4. `smart_dim_parallel_measures_reversed_parallel_lines`：
   line 2 反向（(60,30)→(10,30)）→ `20.00`，垂足 `(10,30)`。
5. `smart_dim_parallel_refuses_collinear_lines_with_zero_writes`：
   同向重叠共线、反向共线、两行几何完全相同 → 均
   `drawsmartdim.degenerate`（消息含 `collinear`）、revision/entity 数/纸面文本不变。
6. `smart_dim_parallel_leaves_non_parallel_pairs_on_the_angle_path`：
   水平线 + 45° 相交线 → 2 entities（ARC + TEXT `45.00°`），诊断含
   `angle 45.00 degrees`（非平行不受影响）。
7. `smart_dim_parallel_refuses_a_perpendicular_foot_outside_the_view`：
   单位变换 0..100 视口，两条 45° 平行线端点均在视图内，但 `(10,10)` 在第二条线上
   的垂足为 `(45,−25)` → `drawsmartdim.outside_view`、零写入。
8. `smart_dim_parallel_refuses_lines_on_hidden_or_frozen_layers`：
   隐藏 layer / `LAYVPI` 冻结 → `drawsmartdim.not_in_view`。
9. `smart_dim_parallel_keeps_the_selection_refusals`：
   3 选 → `drawsmartdim.one_entity`；子元素 / 外文档 → `not_addressable` /
   `foreign_document`；revision/entity 数不变。

既有 `smart_dim_angle.rs` 的 90°/30°/150° 角度、零长/出界、隐藏/冻结、非两 LINE、外文档/
子元素/instance/missing/not_model、无图纸、3 选、撤销等用例保持其断言（仅上述
平行/共线拒绝用例按新语义更新）；`smart_dim.rs` 与 `smart_dim_ellipse.rs` 未改。

## i18n 与前端断言

- `crates/cad-ui-core/i18n/zh-CN.json` 的 `drawing.item.smart_dimension.hint` 追加：
  `同时选中两条模型 LINE 时，非平行写成两条直线夹角（锐角）尺寸（圆弧与角度数值文本），平行写成两平行线（距离）的线性尺寸（尺寸线/端标记/数值文本）`。
- `crates/cad-ui-core/i18n/en.json` 同键追加：
  `Two selected model LINEs are written as two lines angle dimension (acute angle, arc and angle value text) when they are not parallel; two parallel lines are written as a distance linear dimension (dimension line, end ticks and value text).`
- `apps/desktop-ui/test/ui-copy-clean-batch4.test.ts` 新增精确断言：
  zh `/两平行线（距离）/`、`/平行写成两平行线/`；en `/two parallel lines/`、
  `/distance linear dimension/`；原有 LINE/CIRCLE/ARC/ELLIPSE/角度断言全部保留。
  未新增 i18n 键；`drawing.pending.smart_dimension` 等其它键不变。

## 主控验证命令（全部 NOT RUN）

```text
cargo test -p cad-app --lib smart_dim_parallel --locked
cargo test -p cad-app --lib smart_dim_angle --locked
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

- `crates/cad-app/src/app_drawing_items.rs`（仅两线分派最小分支 + import）
- `crates/cad-app/src/app_drawing_sheet.rs`（`mod parallel_dimension;` + re-export）
- `crates/cad-app/src/app_drawing_sheet/parallel_dimension.rs`（新增）
- `crates/cad-app/src/tests/drawing/smart_dim_parallel.rs`（新增）
- `crates/cad-app/src/tests/drawing/smart_dim_angle.rs`（旧 parallel/collinear 拒绝用例
  改为共线拒绝，名称同步）
- `crates/cad-app/src/tests/drawing/mod.rs`（注册新测试模块）
- `crates/cad-ui-core/i18n/zh-CN.json`、`en.json`（仅
  `drawing.item.smart_dimension.hint`）
- `apps/desktop-ui/test/ui-copy-clean-batch4.test.ts`（hint 断言同步）
- `docs/validation-mechanical-ui-r115-smartdimparallel.md`（本文件）

## 边界与风险点

1. **只支持同一活动视图中恰两条可见模型 LINE 的线间垂直距离**：不做点到线尺寸、
   两条以上平行线的链式/基线尺寸、不做文本旋转（沿用 `linear_dimension_entities`
   横排文本）、不做关联更新（静态注释）、不写 `tables/*`/schema/minor。
2. **平行判定用模型方向的三维叉积模长**（`sin θ ≤ 1e-6`）；对 z ≠ 0 的非平面 LINE，
   投影后纸面方向平行的非平行 3D 线仍可能到达 `paper_angle` 并保留其既有
   `drawsmartdim.parallel` 守卫（角度路径逐字未改）；在支撑的统一比例视口下
   （`create_sheet`/`DRAWVIEW SCALE` 均为统一比例）模型平行 ⇔ 纸面平行，
   两平行模型 LINE 不会触发旧 `parallel` 码。
3. **垂足取第 2 条线的无限支撑线**：若垂足落在第 2 条线线段之外，只要仍在
   `viewport.paper_bounds()` 内则照常标注（尺寸线只画在 `a1 → 垂足` 之间，不裁剪
   到线 1/线 2 的线段）；垂足出视图按 `outside_view` 拒绝（测试 7）。这与
   “线间距离”语义一致，但不检查垂足是否在所选线段范围内。
4. **文本位置**沿用 `linear_dimension_entities`：中点沿纸面 +Y 偏移 3 mm，
   不随尺寸线旋转；当尺寸线为水平时文本在尺寸线上方；竖直/斜向时仍在纸面 +Y 侧。
   与 `DRAWDIM`/单 LINE 智能尺寸逐字一致。
5. **共线阈值** `d ≤ 1e-9`：两线距离极小（非零但 ≤1e-9）也按共线拒绝
   `drawsmartdim.degenerate`；`drawsmartdim.parallel` 在两线路径的正常视口下不再
   产生（`paper_angle` 内旧守卫保留但不可达）。旧测试已按新语义更新。
6. 测试夹具是合成的 `DrawingDatabaseBuilder`/手写 `Layout`，未运行；`app_drawing_items.rs`
   编辑后 997 行（余量 3 行），`cargo fmt` 后可能变化，需主控确认 ≤ 1000 行。
   3 个新文件未运行编译/clippy；如遇 borrow/类型差异，以主控实际输出为准。
