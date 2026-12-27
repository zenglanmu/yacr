# 机械设计域能力复刻第 230 轮：`DRAWVIEW DIMETRIC` / `DRAWVIEW TRIMETRIC` 正二测/正三测投影与 ISO 朝向修正（lane `drawviewdimetric`）

`DRAWVIEW` 方向词新增 `DIMETRIC`（正二测）与 `TRIMETRIC`（正三测），并把第 229 轮的
`ISO` 矩阵改为模型 `+Z` 朝上的朝向（旧矩阵把模型 `+Z` 投到纸面向下）。三个轴测方向共用
同一正交旋转构造（视线单位向量 `v` 作 depth 行，`up=(0,0,1)`，
`paper_y = normalize(up - (up·v)v)`、`paper_x = paper_y × v`，矩阵行
`[paper_x; paper_y; v]`；正交单位、det=+1，不缩放）。其余沿用既有 `DRAWVIEW` 管线：
`VIEW_TOP` + `VIEW_DIMETRIC`/`VIEW_TRIMETRIC` 层、第二个右带 paper viewport、圆/圆弧经
`project_conic` 精确投影为椭圆/椭圆弧、精确 `Body3d` 边、静态副本、诊断
`drawing.view_created`；无新命令 ID / payload schema / `.ymodel` minor / 诊断码。
前端 View Palette 新增 `view.dimetric`/`view.trimetric` 两个 tile（新 i18n 键
`view.standard.dimetric` 二轴测/Dimetric、`view.standard.trimetric` 三轴测/Trimetric；
图标复用 `viewIsometric`）；ribbon 不加按钮（保留既有 `mechanical.projected_iso`）。
`ISOMETRIC` 别名仍不接受。

分支 `solidworks/r230-drawviewdimetric`，基于 main `ffa12ebc7`（含前 229 轮全部工作）。

**本 lane 未运行任何 cargo test/build/check、npm test/build/tsc 或截图**；只编辑文件，并在
改动 Rust 文件上运行了 `rustfmt --edition 2021`（纯格式化）与 `--check`（通过）。主控验证
命令见 §6。

## 1. 正交旋转构造与三个轴测矩阵

`crates/cad-app/src/app_drawing_view_rotation.rs`（126 行，新模块，注册于
`crates/cad-app/src/lib.rs`）承载 `projection_rotation(direction)`（从
`app_drawing_view.rs` 抽出，原文件 921 → 856 行）。FRONT/RIGHT/LEFT/BACK/BOTTOM 手写矩阵
原样保留。轴测方向由 `axis_view_rotation(sight)` 生成：

- 输入单位视线 `v`（depth 行，模型→纸面）、`up=(0,0,1)`；
- `paper_y = normalize(up - (up·v)v)`；
- `paper_x = paper_y × v`；
- 矩阵行 `[paper_x; paper_y; v]`；正交单位、det=+1，模型 `+Z` 投影到 paper y 为正（向上）。

`Transform3::apply_point` 的列向量约定为 `paper_row · model`。

### ISO（`v=(1,1,1)/√3`）

| row | col0 | col1 | col2 | 含义 |
|---|---|---|---|---|
| 0 | `-1/√2` | `1/√2` | `0` | `paper x = (-x + y)/√2` |
| 1 | `-1/√6` | `-1/√6` | `2/√6` | `paper y = (-x - y + 2z)/√6` |
| 2 | `1/√3` | `1/√3` | `1/√3` | `depth = (x + y + z)/√3`（压平丢弃） |

- 模型轴投影：X → `(-1/√2, -1/√6)`、Y → `(1/√2, -1/√6)`、Z → `(0, 2/√6)`；
  三者长度均 `√(2/3) ≈ 0.816496580928`，`+Z` 向上（旧 r229 为 X→`(1/√2,1/√6)`、
  Y→`(-1/√2,1/√6)`、Z→`(0,-2/√6)`）。

### DIMETRIC（`v=(1,1,0.5)` 归一为 `(2/3,2/3,1/3)`）

| row | col0 | col1 | col2 | 含义 |
|---|---|---|---|---|
| 0 | `-1/√2` | `1/√2` | `0` | `paper x = (-x + y)/√2` |
| 1 | `-1/(3√2)` | `-1/(3√2)` | `4/(3√2)` | `paper y = (-x - y + 4z)/(3√2)` |
| 2 | `2/3` | `2/3` | `1/3` | `depth = (2x + 2y + z)/3` |

数值：row0 `(-0.707106781187, 0.707106781187, 0)`，row1
`(-0.235702260396, -0.235702260396, 0.942809041582)`，row2
`(0.666666666667, 0.666666666667, 0.333333333333)`。

- 模型轴投影：X → `(-1/√2, -1/(3√2))`、Y → `(1/√2, -1/(3√2))`、Z → `(0, 4/(3√2))`；
  X/Y 长度均 `√5/3 ≈ 0.745355992500`（两轴相等），Z 长度 `2√2/3 ≈ 0.942809041582`
  （不同）→ 正二测；`+Z` 向上。

### TRIMETRIC（`v=(1,0.75,0.5)` 归一为 `(4,3,2)/√29`）

| row | col0 | col1 | col2 | 含义 |
|---|---|---|---|---|
| 0 | `-3/5` | `4/5` | `0` | `paper x = (-3x + 4y)/5` |
| 1 | `-8/(5√29)` | `-6/(5√29)` | `5/√29` | `paper y = (-8x - 6y + 25z)/(5√29)` |
| 2 | `4/√29` | `3/√29` | `2/√29` | `depth = (4x + 3y + 2z)/√29` |

数值：row0 `(-0.6, 0.8, 0)`，row1
`(-0.297112541083, -0.222834405812, 0.928476690885)`，row2
`(0.742781352708, 0.557086014531, 0.371390676354)`。

- 模型轴投影：X → `(-3/5, -8/(5√29))`、Y → `(4/5, -6/(5√29))`、Z → `(0, 5/√29)`；
  长度分别为 `√(13/29) ≈ 0.669534063412`、`√(20/29) ≈ 0.830454798537`、
  `5/√29 ≈ 0.928476690885`，三者互不相等 → 正三测；`+Z` 向上。

## 2. 几何投影测试期望（`project_conic` 语义推导）

源 XY 圆：中心 `(10,20,0)`、法向 `+Z`、半径 5；源圆弧：中心 `(0,0,0)`、半径 1、
`start=0`、`sweep=π/2`。顶视副本保持原 `AcDbCircle`/原几何不变。

| 方向 | 圆 → 椭圆中心 | `major_axis` | `ratio` | `start` | `sweep` |
|---|---|---|---|---|---|
| ISO | `(10/√2, -30/√6) = (5√2, -5√6) ≈ (7.071067811865, -12.247448713916)` | `(5,0,0)` | `1/√3 ≈ 0.577350269190` | `0` | `2π` |
| DIMETRIC | `(5√2, -5√2) ≈ (7.071067811865, -7.071067811865)` | `(5,0,0)` | `1/3 ≈ 0.333333333333` | `0` | `2π` |
| TRIMETRIC | `(10, -40/√29) ≈ (10, -7.427813527082)` | `(5,0,0)` | `2/√29 ≈ 0.371390676354` | `0` | `2π` |

圆弧（半径 1，`start=0`、`sweep=π/2`）→ 椭圆弧（`major_axis` 均为 `(1,0,0)`、
`sweep=π/2`、normal `+Z`）：

| 方向 | `ratio` | `start` |
|---|---|---|
| ISO | `1/√3` | `-3π/4` |
| DIMETRIC | `1/3` | `-3π/4` |
| TRIMETRIC | `2/√29` | `-atan2(4,-3) ≈ -2.214297435588` |

测试同时调用既有 `assert_circle_set_matches_projection`/`assert_arc_matches_projection`
采样验证（`view_curves_helpers.rs::projected` 增加 `DIMETRIC`/`TRIMETRIC` 分支，并更新
`ISO` 分支为新朝向）。

## 3. 语法 / 文案 / 前端入口

- Rust 语法（`cad-ui-core` `drawtitle_argument.rs`，839 → 847 行）：方向集合 7 → 9
  （`FRONT|RIGHT|LEFT|BACK|BOTTOM|ISO|DIMETRIC|TRIMETRIC|STANDARD`）；
  `DRAWVIEW DIMETRIC`/`dimetric`/`DIMETRIC SCALE 2`/`dimetric scale 0.5` 及 TRIMETRIC
  同形接受；`DIMETRIC SCALE 0` 等仍为 `drawing.view_scale`；
  `DIMETRIC X`/`TRIMETRIC SCALE` 仍为 `drawing.view_argument`；`ISOMETRIC`/`TOP` 仍为
  `drawing.view_unsupported`。
- 未知方向文案（码不变）：
  `drawing.view_unsupported: DRAWVIEW supports FRONT, RIGHT, LEFT, BACK, BOTTOM, ISO, DIMETRIC, TRIMETRIC and STANDARD; got {text}`
  （host `app_drawing_view.rs` 同文案 `got {direction}`）。
- `drawing.view_created` 诊断模板不变，方向名体现在层名
  `VIEW_TOP/VIEW_DIMETRIC`、`VIEW_TOP/VIEW_TRIMETRIC`。
- 前端语法门 `argument-bom-grammar.ts::isDrawViewArgument`（552 → 563 行）方向数组
  7 → 9；不加 `ISOMETRIC` 别名。
- View Palette（`view-palette.ts`，86 → 89 行）：`ISO` 后、`STANDARD` 前新增
  `{ id: 'view.dimetric', labelKey: 'view.standard.dimetric', icon: 'viewIsometric', direction: 'DIMETRIC', command: 'DRAWVIEW DIMETRIC' }`、
  `{ id: 'view.trimetric', labelKey: 'view.standard.trimetric', icon: 'viewIsometric', direction: 'TRIMETRIC', command: 'DRAWVIEW TRIMETRIC' }`；
  `ViewPalette.tsx` 未改（按 tile 列表渲染）；ribbon 未改（不加新按钮）。
- i18n：两目录各 +2 键，总键数 11083 → **11085**；`view.standard.dimetric`
  （zh 二轴测 / en Dimetric）、`view.standard.trimetric`（zh 三轴测 / en Trimetric）。
  `draw.kind.*` 计数（933 标签/752 hint 与 digest）不受影响（新键非 `draw.kind.*`）。

## 4. 测试矩阵与旧测试同步

### 4.1 Rust `cad-ui-core`（`command_normalization_covers_every_variant.rs`，577 → 598 行）

- 方向循环 `[... "ISO"]` → 追加 `"DIMETRIC"`、`"TRIMETRIC"`；
- SCALE/方向接受矩阵追加 `DIMETRIC`/`dimetric`/`DIMETRIC SCALE 2`/`dimetric scale 0.5`、
  `TRIMETRIC`/`trimetric`/`TRIMETRIC SCALE 2`/`trimetric scale 0.5`；
- SCALE 拒绝矩阵追加 `DIMETRIC SCALE 0`、`TRIMETRIC SCALE 0`；
- 参数形式拒绝矩阵追加 `DIMETRIC X`、`TRIMETRIC SCALE`；
- 未知方向循环（`SIDE`/`SIDE SCALE 2`/`TOP`/`ISOMETRIC`/`ISOMETRIC SCALE 2`）断言的
  文案由 `BOTTOM, ISO and STANDARD` 改为 `BOTTOM, ISO, DIMETRIC, TRIMETRIC and STANDARD`，
  注释 “seven accepted directions” → “nine accepted directions”。

### 4.2 Rust `cad-app`

- `tests/drawing/view_iso.rs`（388 → 390 行）按新 ISO 朝向更新 6 项：
  1. 三轴端点/长度：X → `(-1/√2,-1/√6)`、Y → `(1/√2,-1/√6)`、Z → `(0,2/√6)`、
     长度 `√(2/3)`、`+Z` 向上；层 `VIEW_TOP`(2)/`VIEW_ISO`(3)、`objects=5`、消息
     `VIEW_TOP/VIEW_ISO (5 copied rows)`、2 viewport/clip 不变；
  2. 小写 `iso` 与 `SCALE 2`：副本逐位相同；`viewports[1]` 对角 ×0.5、模型中心由
     `(0, -s6/2)` 改为 `(0, +s6/2)`（新包围盒 `y∈[-s6, 2s6]`）；`viewports[0]` 与 clip 不变；
  3. XY 圆 → 椭圆：中心 `(5√2,-5√6)`、`major_axis=(-5,0)` → `(5,0)`、`ratio=1/√3`、
     start 0/sweep 2π，采样验证；
  4. 圆弧 → 椭圆弧：`major_axis=(-1,0)` → `(1,0)`、`start` 仍 `-3π/4`、sweep π/2；
  5. box 40×30×20：`objects=20`、消息 `VIEW_TOP/VIEW_ISO (20 copied rows)`、
     顶视 8 / ISO 12、逐边匹配新矩阵；
  6. 未知方向 `ISOMETRIC`/`TOP`：消息含 `BOTTOM, ISO, DIMETRIC, TRIMETRIC and STANDARD`。
- 新增 `tests/drawing/view_dimetric_trimetric.rs`（551 行，7 项，`mod view_dimetric_trimetric` 注册）：
  1. `drawview_dimetric_projects_the_three_unit_axes_with_two_equal_lengths`：
     `objects=5`、消息 `VIEW_TOP/VIEW_DIMETRIC (5 copied rows)`、层名、单位轴图像与
     `√5/3`/`2√2/3` 长度（X=Y≠Z）、`+Z` 向上、2 viewport；
  2. `drawview_trimetric_projects_the_three_unit_axes_with_three_distinct_lengths`：同形，
     长度 `√(13/29)`/`√(20/29)`/`5/√29` 三者互异、`+Z` 向上；
  3. `drawview_dimetric_and_trimetric_accept_lowercase_and_scale_two`：小写/大写均可，
     `SCALE 1` 与 `SCALE 2` 的投影副本逐位相同，仅 `viewports[1]` 对角 ×0.5，clip 不变；
  4. `drawview_dimetric_and_trimetric_project_an_xy_circle_to_an_exact_ellipse`：顶视圆不变，
     轴测层为 `AcDbEllipse`（中心/`major_axis=(5,0)`/ratio `1/3` 与 `2/√29`/start 0/sweep 2π），
     采样验证；
  5. `drawview_dimetric_and_trimetric_keep_arc_sweep_and_elliptical_parameterisation`：
     椭圆弧 `major_axis=(1,0)`、ratio 同上、sweep π/2、`start=-3π/4` 与
     `-atan2(4,-3)`，采样验证；
  6. `drawview_dimetric_and_trimetric_project_the_exact_box_brep_into_twelve_lines`：
     `objects=20`、消息 `VIEW_TOP/VIEW_DIMETRIC|VIEW_TRIMETRIC (20 copied rows)`、
     顶视 8 / 轴测 12 条非退化 LINE、12 边逐条匹配；
  7. `drawview_dimetric_and_trimetric_refuse_unknown_directions_and_bad_scales`：直接 payload
     `ISOMETRIC`/`TOP`/`ISODIMETRIC` 返回 `Unsupported` 新方向列表；`SCALE 0` 返回
     `drawing.view_scale`。
- `tests/drawing/view_curves_helpers.rs`（390 → 401 行）：`projected` 的 `ISO` 分支改为新
  朝向，新增 `DIMETRIC`/`TRIMETRIC` 分支。
- `tests/drawing/mod.rs`（667 → 672 行）：更新 `view_iso` 注释，注册
  `mod view_dimetric_trimetric`。
- `app_drawing_view.rs`（921 → 856 行）仅删除抽出的 `projection_rotation`、更新方向
  文案与 doc，布局/诊断/`draw_standard_views` 未动；`app_drawing_detail.rs`（998 行）未触碰。

### 4.3 前端

- `test/view-palette.test.ts`（137 → 153 行）：标题 seven → nine；命令列表插入
  `DRAWVIEW DIMETRIC`/`DRAWVIEW TRIMETRIC`（ISO 后、STANDARD 前）；tile 列表插入
  `['view.dimetric','view.standard.dimetric','viewIsometric']`、
  `['view.trimetric','view.standard.trimetric','viewIsometric']`；
  `viewPaletteCommand('DIMETRIC','2')`、`(' trimetric ','0.5')` 断言；新增 catalog 标签
  精确断言（二轴测/Dimetric、三轴测/Trimetric）。
- `test/drawing-view-palette.test.ts`：标题 seven → nine（结构断言不变）。
- `test/argument-bom.test.ts`（434 → 443 行）：`DRAWVIEW` case accepted +8、refused +6；
  ADMITTED +4（`DRAWVIEW DIMETRIC`、`DRAWVIEW DIMETRIC SCALE 2`、
  `DRAWVIEW TRIMETRIC`、`DRAWVIEW TRIMETRIC SCALE 2`）；REFUSED +2
  （`DRAWVIEW DIMETRIC SCALE 0`、`DRAWVIEW TRIMETRIC SCALE 0`）。
- i18n 键数 11083 → 11085：`pending-copy.test.ts`（TOTAL_KEYS 与测试名）、
  `detail-ellipse-panel.test.ts`、`detail-scale.test.ts`、`table-list-exports.test.ts`、
  `revision-table-export.test.ts` 全量替换（全仓 `apps/desktop-ui`/`crates`/`scripts`
  已无 `11083`）。
- `ui-copy-clean-batch5/10.test.ts` 未改（仅统计 `draw.kind.*`，新键非该前缀）；
  `mechanical-help-*` 未改（未加 ribbon 命令）。

## 5. 回归

- `DRAWVIEW FRONT/RIGHT/LEFT/BACK/BOTTOM/STANDARD` 既有测试与矩阵未改（`STANDARD`
  仍只用 TOP/FRONT/RIGHT，调用路径改为新模块）。
- `VIEW_TOP`/`VIEW_<dir>` 层名、`viewports` 数量、诊断模板不变。
- 无新命令 ID / schema / minor / 诊断码；`command-domains.ts`、catalog、
  `command-text.ts`、`ribbon.ts` 未改。

## 6. 主控验证命令（本 lane 未运行，均为 NOT RUN）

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

## 7. 文件行数与风险

| 文件 | 行数 |
|---|---|
| `crates/cad-app/src/app_drawing_view.rs` | 856 |
| `crates/cad-app/src/app_drawing_view_rotation.rs`（新） | 126 |
| `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs` | 847 |
| `crates/cad-ui-core/src/session/tests/tests_commands/command_vocabulary/command_normalization_covers_every_variant.rs` | 598 |
| `crates/cad-app/src/tests/drawing/view_iso.rs` | 390 |
| `crates/cad-app/src/tests/drawing/view_dimetric_trimetric.rs`（新） | 551 |
| `crates/cad-app/src/tests/drawing/view_curves_helpers.rs` | 401 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 672 |
| `apps/desktop-ui/src/commands/argument-bom-grammar.ts` | 563 |
| `apps/desktop-ui/src/domains/drawing/view-palette.ts` | 89 |
| `apps/desktop-ui/test/view-palette.test.ts` | 153 |
| `apps/desktop-ui/test/drawing-view-palette.test.ts` | 257 |
| `apps/desktop-ui/test/argument-bom.test.ts` | 443 |
| `apps/desktop-ui/test/pending-copy.test.ts` | 89 |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts` | 275 |
| `apps/desktop-ui/test/detail-scale.test.ts` | 181 |
| `apps/desktop-ui/test/table-list-exports.test.ts` | 149 |
| `apps/desktop-ui/test/revision-table-export.test.ts` | 126 |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | 11087 / 11087 行，11085 键 |

- 风险点：ISO 朝向已翻转（模型 `+Z` 向上），第 229 轮 `view_iso.rs` 中旧矩阵下的期望值
  （圆/弧 `major_axis` 符号、中心、`model_center`）已按新朝向更新；其余方向不受影响。
- 三个轴测视图仍是静态投影副本（无关联更新/无隐藏线消除）；二轴测/三轴测无 ribbon
  按钮，仅 View Palette 入口；`ISOMETRIC` 别名刻意不接受；每张图纸仍只允许一个额外
  投影视图（`drawing.view_limit`）。
- 测试全部 NOT RUN，数值断言按源码公式并用独立 Python 复算核对；主控需以
  `cargo test -p cad-app --lib view` 复核（覆盖 `view_iso` 与
  `view_dimetric_trimetric` 模块）。
