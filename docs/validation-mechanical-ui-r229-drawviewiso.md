# 机械设计域能力复刻第 229 轮：`DRAWVIEW ISO` 等轴测投影视图（lane `drawviewiso`）

`DRAWVIEW` 方向词新增 `ISO`（等轴测投影，视线沿模型 `(1,1,1)`），与
`FRONT`/`RIGHT`/`LEFT`/`BACK`/`BOTTOM` 同机制：写 `VIEW_TOP` 顶视层与 `VIEW_ISO` 等轴测
投影副本层、加第二个 paper viewport；前端 View Palette 与 Drawing 视图组新增等轴测入口
（复用既有 i18n 键 `view.standard.isometric` 与 `viewIsometric` 图标）。无新命令 ID /
payload schema / `.ymodel` minor / i18n 键 / 诊断码；仍只接受 `ISO`，不接受 `ISOMETRIC`
别名。

分支 `solidworks/r229-drawviewiso`，基于 main `fdbceaa4e`（含前 228 轮全部工作）。

**本 lane 未运行任何 cargo test/build/check、npm test/build/tsc 或截图**；只编辑文件，并在
改动 Rust 文件上运行了 `rustfmt --edition 2021`（纯格式化）与 `--check`（通过）。主控验证
命令见 §5。

## 1. ISO 旋转矩阵与投影值

`crates/cad-app/src/app_drawing_view.rs::projection_rotation("ISO")` 返回
`Transform3 { matrix: m }`（`apply_point` 为列向量约定 `paper_row · model`），前 3 行
（paper x / paper y / 丢弃的 depth）：

| row | col0 | col1 | col2 | 含义 |
|---|---|---|---|---|
| 0 | `1/√2` | `-1/√2` | `0` | `paper x = (x - y)/√2` |
| 1 | `1/√6` | `1/√6` | `-2/√6` | `paper y = (x + y - 2z)/√6` |
| 2 | `1/√3` | `1/√3` | `1/√3` | `depth = (x + y + z)/√3`（压平丢弃） |

- 行向量正交单位（`R Rᵀ = I`）、行列式 `+1`，与既有 6 个方向相同是纯旋转：不缩放、
  保持真投影长度和圆弧 sweep 方向（`project_conic` 的 `mirrored = det(a2,b2) < 0` 恒为假）。
- 模型 X/Y/Z 单位轴投影（测试钉住）：
  - X → `(1/√2, 1/√6)`；
  - Y → `(-1/√2, 1/√6)`；
  - Z → `(0, -2/√6) = (0, -√(2/3))`；
  - 三者投影长度均为 `√(2/3) ≈ 0.81649658`，等轴测下三方向都不退化成点/线段。
- `VIEW_ISO` 层实体保持模型空间投影坐标；`SCALE <factor>` 只乘到 `viewports[1]` 的
  `model_to_paper`（`fit_transform_scaled`，`SCALE 2` 时存储矩阵对角项 ×0.5），不改变
  投影副本几何；`viewports[0]` 仍按默认比例适配 `VIEW_TOP`。

## 2. 几何投影

- `LINE`/`POLYLINE`/`POINT`: 经同一旋转压平到 z=0；零长度线段仍按既有规则跳过
  （顶视图的 Z 向线退化跳过）。
- XY 平面半径 5 圆（中心 `(10,20,0)`、法向 `+Z`）：ISO 下精确投影为 `AcDbEllipse`：
  - 中心：`(-10/√2, 30/√6) = (-5√2, 5√6)`；
  - 半轴：`5` 与 `5/√3`，`ratio = 1/√3`；
  - 输出 `major_axis = (-5, 0, 0)`（`principal_axes` 对 `b < 0` 取主轴方向），
    `normal = (0,0,1)`，`start = 0`、`sweep = 2π`；
  - 顶视图副本仍为原 `AcDbCircle`（中心/半径/法向不变）。
- 圆弧（XY 平面半径 1，`start=0`、`sweep=π/2`）：输出椭圆弧 `major_axis=(-1,0,0)`、
  `ratio=1/√3`、`start=-3π/4`、`sweep=π/2`（`theta=atan2(1/√2,-1/√2)=3π/4`，det=+1
  不镜像/不反向）。
- 源 `ELLIPSE`/`SPLINE` 沿用通用 `project_geometry`（精确 conic / NURBS 控制点仿射旋转
  压平），无需 ISO 特例。
- 源精确 `Body3d` 先按既有 `app_drawing_view_body` 展开去重边（box 40×30×20 → 12 条
  `Line`），再走同一投影：`VIEW_TOP` 8 条（4 条 z 边退化跳过）、`VIEW_ISO` 12 条，均
  不退化；`Unavailable` 体与 `Unsupported` 边沿用既有诊断规则。
- `draw_standard_views` 仍只用 TOP/FRONT/RIGHT，不受 ISO 影响。

## 3. 语法 / 文案 / 前端入口

- Rust 语法（`cad-ui-core` `drawtitle_argument.rs`）：方向集合加 `ISO`；
  `DRAWVIEW ISO`、`DRAWVIEW iso`、`DRAWVIEW ISO SCALE 2`、`DRAWVIEW iso scale 0.5`
  接受；`DRAWVIEW ISO SCALE 0` 仍为 `drawing.view_scale`，`DRAWVIEW ISO X` 仍为
  `drawing.view_argument`；`TOP`/`ISOMETRIC` 仍为 `drawing.view_unsupported`。
- 未知方向文案更新（错误码 `drawing.view_unsupported` 不变、`drawing.view_argument`/
  `drawing.view_scale` 不变）：
  `drawing.view_unsupported: DRAWVIEW supports FRONT, RIGHT, LEFT, BACK, BOTTOM, ISO and STANDARD; got {text}`
  （host `app_drawing_view.rs` 同样文案 `got {direction}`）。
- `drawing.view_created` 诊断模板不变：`DRAWVIEW: added top/front views on layers
  VIEW_TOP/VIEW_ISO (<n> copied rows); ...`，方向名体现在层名 `VIEW_ISO`。
- 前端语法门 `argument-bom-grammar.ts::isDrawViewArgument` 方向集合加 `ISO`（7 个方向），
  不加 `ISOMETRIC` 别名。
- View Palette（`view-palette.ts`）：`VIEW_PALETTE_ITEMS` 在 `BOTTOM` 后、`STANDARD`
  前新增
  `{ id: 'view.iso', labelKey: 'view.standard.isometric', icon: 'viewIsometric', direction: 'ISO', command: 'DRAWVIEW ISO' }`；
  点击经既有 `viewPaletteCommand` 组合为 `DRAWVIEW ISO` 或 `DRAWVIEW ISO SCALE <k>`。
  i18n 键复用既有 `view.standard.isometric`，总键数保持 11083。
- Drawing 视图组（`domains/mechanical/ribbon.ts`）在 `projected_bottom` 后、`standard_3_view`
  前新增 `mechanical.projected_iso`（`labelKey: 'view.standard.isometric'`、
  `icon: 'viewIsometric'`、`command: 'DRAWVIEW ISO'`）。

## 4. 测试矩阵与旧测试同步

### 4.1 Rust `cad-ui-core`（`command_normalization_covers_every_variant.rs`）

- 方向循环 `["FRONT","RIGHT","LEFT","BACK","BOTTOM","ISO"]` 均通过语法并到达图纸门；
- SCALE 接受矩阵加 `ISO SCALE 2`、`iso`、`iso scale 0.5`；拒绝矩阵加
  `ISO SCALE 0`、`ISO X`；
- 未知方向矩阵加 `TOP`、`ISOMETRIC`、`ISOMETRIC SCALE 2`，并断言文案含
  `BOTTOM, ISO and STANDARD`。

旧测试同步（旧 → 新）：
- 方向循环 `[... BOTTOM]` → `[... BOTTOM, ISO]`；
- 未知方向注释“wording is unchanged” → 指明新文案含 ISO 且 TOP/ISOMETRIC 仍拒绝；
- 其余旧断言（错误码、SCALE 范围、`drawing.view_argument`）不变。

### 4.2 Rust `cad-app` 新 `tests/drawing/view_iso.rs`（388 行，6 项，`mod view_iso` 注册）

1. `drawview_iso_projects_the_three_unit_axes_to_equal_true_lengths`：3 条单位轴
   → `objects=5`、`diagnostics=[drawing.view_created]` 含
   `VIEW_TOP/VIEW_ISO (5 copied rows)`、层 `VIEW_TOP`(2 条)/`VIEW_ISO`(3 条)、
   精确端点与 `√(2/3)` 等长、`viewports.len()==2`、A4 左右带 clip。
2. `drawview_iso_lowercase_direction_and_scale_two_keep_the_copies`：小写 `iso` 接受；
   `SCALE 1` 与 `SCALE 2` 的 `VIEW_ISO` 几何逐位相同；`viewports[0]` 不变；
   `viewports[1]` 对角 ×0.5、仍以模型中心居中、右带 clip 不变。
3. `drawview_iso_projects_an_xy_circle_to_an_exact_ellipse`：顶视 `AcDbCircle` 不变；
   ISO 为 `AcDbEllipse`（中心/`major_axis=(-5,0)`/ratio `1/√3`/`start 0`/`sweep 2π`），
   并用采样点验证整圆投影到椭圆。
4. `drawview_iso_projects_a_partial_arc_to_an_elliptical_arc_with_sweep_kept`：椭圆弧
   `start=-3π/4`、`sweep=π/2`，采样参数映射与真投影一致。
5. `drawview_iso_projects_the_exact_box_brep_into_twelve_lines`：box 精确体
   `objects=20`、消息含 `VIEW_TOP/VIEW_ISO (20 copied rows)`、顶视 8/ISO 12 条
   `AcDbLine`、12 条 ISO 边逐条匹配矩阵投影且非退化。
6. `drawview_iso_refuses_unknown_directions_with_the_updated_direction_list`：直接
   payload `ISOMETRIC`/`TOP` 返回 `Unsupported`，文案含新方向列表与 `got {direction}`。

`view_curves_helpers.rs::projected` 测试 helper 增加 `"ISO"` 分支（仅测试辅助，复用现有
`assert_circle_set_matches_projection`/`assert_arc_matches_projection`）。

### 4.3 前端

- `test/view-palette.test.ts`：命令列表 6 → 7（`BOTTOM` 后插入 `DRAWVIEW ISO`）；
  tile 列表插入 `['view.iso','view.standard.isometric','viewIsometric']`；
  `viewPaletteCommand('ISO','2')` / `(' iso ','0.5')` 断言；标题 six → seven。
- `test/drawing-view-palette.test.ts`：标题 six → seven（结构断言不变）。
- `test/argument-bom.test.ts`：`DRAWVIEW` case accepted 加 `ISO`/`iso`/`ISO SCALE 2`/
  `iso scale 0.5`，refused 加 `ISOMETRIC`/`ISO SCALE 0`/`ISO SCALE x`/`ISO EXTRA 2`；
  ADMITTED 加 `DRAWVIEW ISO`、`DRAWVIEW ISO SCALE 2`；REFUSED 加
  `DRAWVIEW ISOMETRIC`、`DRAWVIEW ISO SCALE 0`。
- 新增 ribbon 按钮使机械 Help Center 唯一命令行 +1（`DRAWVIEW ISO` 的 hint 候选
  `view.standard.isometric.hint` 不在目录，保持隐藏）：
  - `mechanical-help-center.test.ts`：entries 165 → 166（3 处）、candidates 130 → 131、
    hidden 121 → 122；explicit 35 / backed 9 / visible 44 不变。
  - `mechanical-help-simplified.test.ts`：rows/entries 165 → 166、candidates 130 → 131、
    hidden 121 → 122。
  - `mechanical-simplified-commandmanager.test.ts`：entries 165 → 166。

### 4.4 回归

- `DRAWVIEW FRONT/RIGHT/STANDARD` 既有测试与矩阵未改；`VIEW_TOP/VIEW_FRONT` 等层名、
  `viewports` 数量、消息中的 `VIEW_TOP/VIEW_<dir>` 模板不变（`app_drawing_view.rs`）。
- 无新命令 ID / schema / minor / i18n 键 / 诊断码；`command-domains.ts`、catalog、
  `command-text.ts` 未改。

## 5. 主控验证命令（本 lane 未运行，均为 NOT RUN）

```text
cargo test -p cad-ui-core --lib draw
cargo test -p cad-app --lib view
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py && python3 scripts/test-check-file-naming.py
python3 scripts/check-command-docs.py && python3 scripts/test-check-command-docs.py
python3 scripts/check-i18n.py
python3 scripts/check-architecture.py
python3 scripts/check-fixture-manifest.py
```

## 6. 文件行数与风险

| 文件 | 行数 |
|---|---|
| `crates/cad-app/src/app_drawing_view.rs` | 921 |
| `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs` | 839 |
| `crates/cad-app/src/tests/drawing/view_iso.rs`（新） | 388 |
| `crates/cad-app/src/tests/drawing/view_curves_helpers.rs` | 390 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 667 |
| `crates/cad-ui-core/src/session/tests/tests_commands/command_vocabulary/command_normalization_covers_every_variant.rs` | 577 |
| `apps/desktop-ui/src/commands/argument-bom-grammar.ts` | 552 |
| `apps/desktop-ui/src/domains/drawing/view-palette.ts` | 86 |
| `apps/desktop-ui/src/domains/mechanical/ribbon.ts` | 519 |
| `apps/desktop-ui/test/argument-bom.test.ts` | 434 |
| `apps/desktop-ui/test/view-palette.test.ts` | 137 |
| `apps/desktop-ui/test/mechanical-help-center.test.ts` | 989 |
| `apps/desktop-ui/test/mechanical-help-simplified.test.ts` | 308 |
| `apps/desktop-ui/test/mechanical-simplified-commandmanager.test.ts` | 857 |

- 风险点：`DRAWVIEW ISO` 仍是静态投影副本（无关联更新/无隐藏线消除），与其它方向一致；
  `ISOMETRIC` 别名刻意不接受；`VIEW_ISO` 层/第二视口与既有单侧视图限制一致（每张图纸
  第二个 viewport，已有额外视图时按 `drawing.view_limit` 拒绝）；测试全部 NOT RUN，
  数值断言按源码公式推导，主控需以 `cargo test -p cad-app --lib view_iso` 复核。
- `mechanical-help-center.test.ts` 989 行接近 1000 上限，未新增行；后续轮次如需改动该
  文件应先拆分。
