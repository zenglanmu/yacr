# 第 116 轮 lane `detailrect`：`DETAILVIEW RECT x1 y1 x2 y2` 验证记录

分支：`solidworks/r116-detailrect`（基于 main `1c811a859`）。
本 lane 只编辑源码、测试与文档；**未运行**任何 `cargo test`/`cargo build`/`cargo check`、
`npm test`/`npm run build`/`npx tsc` 或截图命令。所有编译与测试验证由主控完成，状态 **NOT RUN**。

## 1. 交付内容

`DETAILVIEW RECT x1 y1 x2 y2` 新增轴对齐矩形边界局部视图；`DETAILVIEW cx cy r` 圆形行为、
校验码/文案、实体数量与坐标逐字不变。

### 1.1 语法解析（`crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs`）

- 新增纯解析函数 `parse_detailview_argument(argument, text) -> Result<DetailViewInput, String>`
  （经 `session/drawing_arguments.rs` 重导出），`CadSession::detailview_argument` 调用它后
  `dispatch_typed_argument("DETAILVIEW", CommandId::DetailView, CommandPayload::DetailView(input))`。
- 语法：
  - 圆形：`DETAILVIEW cx cy r`，与既有实现逐字相同（`split_whitespace` + `filter_map(parse::<f64>)`，
    `numbers.len() == 3` 且全部有限）；错误文案保持
    `drawing.detail_argument: DETAILVIEW takes three finite model values (cx cy r); got {text}`。
  - 矩形：`DETAILVIEW RECT x1 y1 x2 y2`，`RECT` 大小写不敏感（`eq_ignore_ascii_case`），必须恰好
    5 个 token（`RECT` + 4 个有限数）；缺参、多参、非数、`NaN`/`inf` 一律拒绝，错误文案
    `drawing.detail_argument: DETAILVIEW RECT takes four finite model values (x1 y1 x2 y2); got {text}`。
  - `DETAILVIEW <5 个数>`（非 RECT 开头）仍走圆形分支并因 `numbers.len() != 3` 拒绝。
  - 顺序校验（`x1 < x2`、`y1 < y2`）不在 parser 做，和圆形的半径校验一样放在命令层（`cad-app`）。

### 1.2 payload 结构（`crates/cad-app/src/app_drawing_detail.rs` + `crates/cad-app/src/command_payload.rs`）

- `CommandPayload::DetailView` 变体名、`crates/cad-app/src/command_payload.rs`（1000 行，**未改**）不变。
- `DetailViewInput` 由结构体改为枚举（同步所有构造点）：
  ```rust
  pub enum DetailViewInput {
      Circle { center: [f64; 2], radius: f64 },
      Rect { min: [f64; 2], max: [f64; 2] },
  }
  ```
  `min = [x1, y1]`，`max = [x2, y2]`。`Circle` 字段与旧结构体一致；旧测试/外部测试
  （`tests/drawing/detail.rs`、`multisheet.rs`、`sheet_view_region.rs`、
  `crates/cad-app/tests/drawing_detail_view.rs`）改为 `DetailViewInput::Circle { .. }`，断言未放宽。
- 错误 payload 文案改为 `drawing.detail_payload: DETAILVIEW takes a DetailViewInput circle or rect payload`
  （仅错 payload 路径，圆形正常路径不受影响）。

### 1.3 命令层校验（`crates/cad-app/src/app_drawing_detail.rs`）

校验顺序沿用圆形：payload → 活动 paper sheet → 形状参数 → 图纸存在 → 至少一个视口 → 视口数 < 3
→ 裁剪非空 → 模型 bounds。新增/沿用码：

| 条件 | 码 | 备注 |
|---|---|---|
| 无活动 paper layout | `drawing.no_sheet` | 与圆形一致（原文案） |
| layout 不存在 | `drawing.no_sheet` | 与圆形一致 |
| 无已有视图（`viewports.is_empty()`） | `drawing.no_view` | 与圆形一致 |
| 已有 3 个视口 | `drawing.detail_limit` | 与圆形一致 |
| 圆形中心非有限 | `drawing.detail_center` | 不变 |
| 圆形半径非正/非有限/>10000 | `drawing.detail_radius` | 不变 |
| 矩形坐标非有限，或 `x2 - x1 <= 1e-9`，或 `y2 - y1 <= 1e-9`（含 `x1 >= x2`、`y1 >= y2`、退化），或宽/高非有限 | **`drawing.detail_rect`** | 新码；消息 `DETAILVIEW RECT needs finite model coordinates with x1 < x2 and y1 < y2`；校验在任何写入之前，revision/实体/图层/视口不变 |
| 裁剪结果为空 | `drawing.detail_empty` | 圆形文案逐字不变；矩形文案 `the detail rectangle contains no model LINE/POLYLINE geometry` |
| 模型无 bounds | `drawing.empty_model` | 与圆形一致 |

矩形**不要求**落在当前视图/模型 bounds 内（与圆形允许圆心/圆周超出模型 bounds 同一哲学）：只要
裁剪结果非空即可；矩形整体落在模型外 → `drawing.detail_empty`。校验全部发生在
`next_transaction_id`/分配 id 之前，失败零写入。

### 1.4 裁剪策略

- 与圆形完全同一哲学：只处理模型空间（`SpaceId::Model`）的 `LINE` 与 `POLYLINE`；`POLYLINE` 按
  相邻顶点逐段裁剪、每段独立成 `LINE` 副本（不重新连接/不合并相邻段）；`POINT`、`CIRCLE`、`ARC`
  等不复制（与既有圆形实现一致——圆形模块文档虽写 LINE/POLYLINE/POINT，实际只处理 LINE/POLYLINE；
  本 lane 不改圆形行为）。
- 矩形裁剪：Liang–Barsky（`clip_to_rect`，参数区间 `t0/t1 ∈ [0,1]`）：
  - 完全在矩形内 → `(0,1)`，原段坐标原样保留；
  - 部分相交 → 裁剪到边界，端点由 `point_at` 计算；
  - 完全在外 → `None`，丢弃；
  - 退化线段（`a == b`）：在矩形内 → `(0,1)`（与圆形对退化段的处理一致），在外 → `None`；
  - 阈值 `t1 - t0 <= 1e-9` 丢弃（与圆形一致）。
- 裁剪后线段的 `lo/hi` 均满足 `hi - lo > 1e-9`。
- 圆形 `clip_to_disc` 算法与常量未改。

### 1.5 写出实体

一事务（`apply_drawing_changes_with_blocks_display_layers_and_layouts("detailview", ..)`）、一步撤销。

- `DETAIL_<id>` 图层（`candidate.next_layer_id()`，与圆形同名规则）：
  - 裁剪后的模型 `LINE` 副本（`SpaceId::Model`、该层、`draw_order = 8000 + index`，创建顺序在前）；
  - **矩形边界 4 条 `LINE`**：`(x1,y1)-(x2,y1)`、`(x2,y1)-(x2,y2)`、`(x2,y2)-(x1,y2)`、
    `(x1,y2)-(x1,y1)`，闭合；`SpaceId::Model`、layer `DETAIL_<id>`、`draw_order` 紧接着副本按
    `8000 + index` 递增（与圆形边界 `CIRCLE` 的惯例完全一致：圆形边界也用该 `circle()` helper 的
    Model 空间/该层，draw_order 由同一 enumerate 赋值）；
  - `DETAIL A` 标签：`SpaceId::Paper(layout_id)`、`LayerId(0)`、高 4.0、`draw_order = 8000 + index`，
    位置沿用圆形固定锚点 `(left_max + 14.0, min_y - 8.0)`（A4 = `(164, 52)`），不随矩形位置变化。
- `DETAILMARK_<n>` 图层（`LayerId(detail_layer.0 + 1)`，与圆形同一分配规则）：
  - 矩形父视图标记：4 条 `LINE` 组成同一矩形，`SpaceId::Model`、该层、`draw_order = 9600 + 0..3`；
  - 父视图 `A` 标签：`SpaceId::Paper(layout_id)`、该层、`draw_order = 9610`，位置 = 父视口
    model→paper 变换把矩形右上角 `(x2, y2)` 投影后的纸面点再沿 45° 外移 `2 mm`（与圆形 45° 圆周点
    外移同一规则/常量 `DETAILMARK_LABEL_OFFSET`）。
  - 圆形标记保持原样：`CIRCLE` draw_order 9600、`A` 标签 9610、45° 圆周点外移 2 mm。
- `outcome.objects` 列出所有新实体 id（副本、边界、`DETAIL A`、标记边界、标记 `A` 标签）。
- 诊断：圆形仍为 `drawing.detail_created` + 原文案
  （`DETAILVIEW: added a ... projected into the circle ... non-circular boundaries, side-view details
  and associative updates are NOT IMPLEMENTED`）；矩形为同码 + `DETAILVIEW RECT: added a ...
  projected into the rectangle ... rotated or rounded boundaries, side-view details and associative
  updates are NOT IMPLEMENTED`。
- 视口：
  - 父视口（`viewports[0]`）clip 收到左侧带、变换按模型 bounds 重算，冻结 `DETAIL_<id>`；其他既有
    视口冻结 `DETAIL_<id>` 与 `DETAILMARK_<n>`；新局部视口冻结全部既有图层 + 显式冻结 `mark_layer`；
  - 只有 1 个视图：局部视口占右侧整带 `((right_min, min_y), (max_x, max_y))`（A4 `(160,60)-(277,190)`）；
  - 已有第 2 个视图：复用 `detail_band_split`，第 2 视图保留右上带（A4 `(160,128)-(277,190)`），
    局部视口占右下带（A4 `(160,60)-(277,120)`）；第 2 视图按其自有图层实体 bounds 重算变换；
  - 局部视口 `model_to_paper = fit_transform(矩形两角, detail_min, detail_max)`（圆形仍用圆心±半径）。
  - 跨图纸：`freeze_layers_in_other_layouts` 冻结 `DETAIL_<id>` 与 `DETAILMARK_<n>`（与圆形同路径）。

### 1.6 前端 / i18n / 名称镜像

- `apps/desktop-ui/src/commands/argument-commands.ts` 与相关 grammar **无 DETAILVIEW 本地语法**（grep 确认
  `DETAILVIEW` 只出现在 `command-domains.ts` 准入集合、`domains/drawing/detail.ts` 的圆命令构造器和
  `DetailPanel.tsx`），因此前端语法/catalog/精确计数快照均未改；`draw.kind.detailview` 行未动。
- 托盘面板仍只构造圆形（`detailViewCommand` 未改），矩形通过命令行输入。
- i18n `drawing.detail_panel.hint`（zh-CN/en 成对）补充命令行矩形语法：
  - zh：`…；命令行也支持 DETAILVIEW RECT x1 y1 x2 y2 的矩形边界。`
  - en：`… The command line also accepts DETAILVIEW RECT x1 y1 x2 y2 for a rectangular boundary.`
  - 其它 `drawing.detail_panel.*` 文案未改；`check-i18n` 键集保持成对。

### 1.7 边界（未实现，保持显式）

- 只支持轴对齐矩形；旋转矩形、圆角、样条/多边形边界、草图边界均未实现。
- 不从侧视图/剖视图取局部；不做父视图局部边界圆/矩形的关联更新；不自动选父视图（仍取顶部模型空间
  的模型实体，与圆形一致）。
- 矩形边界不检查是否落在当前视图 bounds 内（同圆形哲学）。
- 不复制模型 `POINT`/`CIRCLE`/`ARC`（同既有圆形实现）。

## 2. 测试（已写，**NOT RUN**）

- 新增 `crates/cad-app/src/tests/drawing/detail_rect.rs`（注册于 `tests/drawing/mod.rs`）：
  1. `rect_detail_clips_the_top_geometry_to_the_axis_aligned_boundary`：横穿线裁剪到 `(20,25)-(60,25)`；
     竖穿线裁剪到 `(40,10)-(40,40)`；完全在内段 `(30,15)-(50,20)` 原样保留；完全在外段丢弃；
     斜线 `(10,5)-(70,45)` 裁剪为 `(20,35/3)-(60,115/3)`；折线逐段裁剪为
     `(20,12)-(30,12)`、`(30,12)-(30,35)`、`(30,35)-(60,35)`；内部 `POINT` 不复制；4 条边界 LINE 的
     坐标/Model 空间/draw_order（8007..8010）；`DETAIL A` 标签位置 `(164,52)`/Layer0/Paper/draw_order；
     视口带 `(160,60)-(277,190)` 与 layer override；`outcome.objects` 17 项；revision +1；诊断含
     `DETAILVIEW RECT`；一步 undo 删除全部实体/图层并回到单视口。
  2. `rect_detail_marks_the_parent_view_with_a_rectangle_and_an_a_label`：`DETAILMARK_<n>` 上 4 条
     LINE（draw_order 9600..9603）+ `A`（draw_order 9610），标签位置 `(102.2142135623731,
     137.2142135623731)`；父视口不冻结标记层，局部视口冻结；undo 移除标记层。
  3. `rect_detail_after_a_side_view_takes_the_right_bottom_band`：`DRAWVIEW FRONT` 后矩形局部视图为
     第 3 视口，第 2 视口 clip `y >= 128`，局部视口 clip `y <= 120`；layer override 断言同圆形测试。
  4. `rect_detail_refuses_degenerate_rectangles_and_empty_areas_without_writing`：`x1>x2`、`y1>y2`、
     `x1==x2`、`y1==y2`、退化、`NaN`、`inf` → `drawing.detail_rect` 且 revision/实体/图层/视口零变化；
     矩形在模型外 → `drawing.detail_empty` 且零写入。
  5. `rect_detail_requires_an_active_paper_sheet`：无图纸 → `drawing.no_sheet`。
  6. `rect_and_circle_details_coexist_and_the_circle_message_is_unchanged`：圆形诊断消息逐字等于旧格式
     （含 rows 计数）；圆形 + 矩形可共存为第 2、3 视口；第 4 个视图 → `drawing.detail_limit`。
- 新增 `crates/cad-ui-core/src/session/tests/tests_commands/detail_arguments.rs`（注册于
  `tests_commands.rs`）：
  - `DETAILVIEW RECT 10 10 60 40`（及小写 `rect`）解析为 `DetailViewInput::Rect { min: [10,10],
    max: [60,40] }`；`DETAILVIEW 10 10 20` 解析为 `DetailViewInput::Circle { center: [10,10],
    radius: 20 }`；
  - `RECT` 缺参/多参/非数/`NaN`/`inf` → `drawing.detail_argument` + RECT 文案；
  - 五数圆形形式与缺参圆形仍按既有圆文案拒绝；
  - session 层 `detailview_argument` 在空会话下解析成功后落到 `drawing.no_sheet`/`drawing.no_view`
    门（不出现 `drawing.detail_argument`）。
- 既有圆形测试未改断言，仅构造点改为 `DetailViewInput::Circle { .. }`；既有
  `crates/cad-app/tests/drawing_detail_view.rs` 持久化/恢复测试同步构造点。

## 3. 主控验证命令（**全部 NOT RUN**）

```text
cargo test -p cad-app --lib detail --locked
cargo test -p cad-app --lib detail_rect --locked
cargo test -p cad-app --test drawing_detail_view --locked
cargo test -p cad-ui-core --lib detail_arguments --locked
cargo test -p cad-ui-core --lib command_normalization_covers_every_variant --locked
cargo test -p cad-ui-core --lib detailview --locked
cargo check -p cad-app -p cad-ui-core -p cad-host --all-targets --locked
cargo clippy -p cad-app -p cad-ui-core -p cad-host --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
```

未运行：全部命令（本 lane 禁止运行构建/测试/截图）；前端未改语法，未运行 `npm test`/`npm run build`。

## 4. 文件清单

- `crates/cad-app/src/app_drawing_detail.rs`
- `crates/cad-app/src/tests/drawing/detail.rs`
- `crates/cad-app/src/tests/drawing/detail_rect.rs`（新）
- `crates/cad-app/src/tests/drawing/mod.rs`
- `crates/cad-app/src/tests/drawing/multisheet.rs`
- `crates/cad-app/src/tests/drawing/sheet_view_region.rs`
- `crates/cad-app/tests/drawing_detail_view.rs`
- `crates/cad-ui-core/src/session/drawing_arguments.rs`
- `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs`
- `crates/cad-ui-core/src/session/tests/tests_commands.rs`
- `crates/cad-ui-core/src/session/tests/tests_commands/detail_arguments.rs`（新）
- `crates/cad-ui-core/i18n/zh-CN.json`
- `crates/cad-ui-core/i18n/en.json`
- `docs/validation-mechanical-ui-r116-detailrect.md`（新）

未改：`crates/cad-app/src/command_payload.rs`（保持 1000 行）、`app_drawing_sheet/frame.rs`、
`application_edit_dispatch.rs`、`drawing_command.rs`、`cad-host`、前端 TS/TSX、catalog。
