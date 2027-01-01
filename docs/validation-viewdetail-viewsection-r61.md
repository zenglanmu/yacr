# Round 61 lane：VIEWDETAIL / VIEWSECTION（模型文档详图/剖视图，minor 129）

> 证据级别：**仅静态检查 + 契约测试代码（编写/审查）**。本轮 lane 禁止运行
> `cargo test/build/check/clippy` 与 `npm`，因此下列测试均为 **NOT RUN**；
> 只运行了 `rustfmt`（语法可解析）与静态门禁（文件行数/命名/i18n/命令文档/架构）。
> 没有真实 GPU/真机/可视化/像素/性能结论。

## 1. 语法

| 命令 | 语法 | 说明 |
| --- | --- | --- |
| `VIEWDETAIL` | `VIEWDETAIL <x> <y> <radius> [SCALE <factor>] [HIDDEN]` | `x`/`y`/`radius` 为父视图**投影平面**（父副本层坐标系）的圆盘中心/半径：有限，`0 < radius <= 10000`；`SCALE` 有限且 `(0,1000]`（默认 1.0，乘在 viewport 自动适配比例上）；`HIDDEN` 独立 token；`SCALE`/`HIDDEN` 任意顺序、各至多一次。**父视图** = 选中的记录基础/投影视图层实体（`VIEW_BASE_*`/`VIEW_PROJ_*` 层的可见或隐藏副本），或未选择时活动图纸**唯一**的基础/投影记录。 |
| `VIEWSECTION` | `VIEWSECTION <x1> <y1> <x2> <y2> [ANGLE <deg>] [SCALE <factor>] [HIDDEN]` | `(x1,y1)->(x2,y2)` 为父视图投影平面内的剖线（有限且两端点不同）；`ANGLE` 有限（默认 0，归一化 `[0,360)`）；`SCALE` 同 `VIEWDETAIL`；`HIDDEN` 同；`ANGLE`/`SCALE`/`HIDDEN` 任意顺序、各至多一次。父视图规则同上。 |

解析器（`cad-ui-core`）负责 token 形状并给出 `viewdetail.argument`/`viewdetail.scale`
与 `viewsection.argument`/`viewsection.angle`/`viewsection.scale`；host
（`cad-app::app_drawing_viewbase::derived`）负责半径/剖线长度/父视图/空/预算的具名拒绝。
`VIEWDETAIL`/`VIEWSECTION` 裸命令是有效词表 selector，到达 host 后按 `*.payload` 拒绝。

## 2. 几何规则（真实从父记录源实体计算，不伪造）

父视图记录保存了 `sources`（顶层模型源实体 id）与 `direction`。两个命令都先用父记录
**重新投影**（不复制父的 2D 行）：非 `HIDDEN` 走 `geometry::derive_view_rows(hidden=false)`
（`DRAWVIEW` 精确投影：`Body3d` 精确实体边 + LINE/POLYLINE/CIRCLE/ARC/ELLIPSE/SPLINE；
圆/弧/椭圆保持精确）；`HIDDEN` 走 `derive_view_rows(hidden=true)`（`MAKE2D` 有界 HLR，
仅父记录所选源，可见/隐藏均为 LINE runs）。

### 2.1 `VIEWDETAIL`

- 输入行来自父记录源实体按父方向投影后的二维行（`z=0` 视图平面坐标）。
- 用既有 `DETAILVIEW` 的 `Boundary::Circle{center, radius}` + `Copies` 裁剪：
  完全落在圆盘内（含 `1e-6` 边距）的 CIRCLE/ARC/ELLIPSE/SPLINE 保留为精确副本
  （`AcDbCircle`/`AcDbArc`/`AcDbEllipse`/`AcDbSpline`）；其余曲线采样成弦并裁剪；
  LINE/POLYLINE 逐段裁剪为 LINE；圆盘内/上的 POINT 保留为 `AcDbPoint`。
- `HIDDEN` 时隐藏 runs 逐段用 `clip_to_disc` 裁到圆盘，写隐藏层（LINE）。
- 可见行 = 裁剪后的源行（segments 顺序 → points → exact curves）+ **圆边界行**
  （`AcDbCircle`，圆盘中心/半径，`z=0`，法向 +Z）。边界圆属于视图派生行：`VIEWUPDATE`
  会像其它派生行一样重建它（先删后建，仍恰好一个）。
- 边界圆/裁剪是二维圆盘边界（跨界曲线为采样近似，与 `DETAILVIEW` 一致）。
- 视图层：`VIEW_DETAIL_<n>`（`n` = 现有 `VIEW_BASE_*`/`VIEW_PROJ_*`/`VIEW_DETAIL_*`
  后缀最大值 + 1，跳过与既有用户层重名的编号）；`HIDDEN` 另建
  `VIEW_DETAIL_HIDDEN_<n>`（`DASHED` 线型行：已有则复用、无则同事务创建，与
  `VIEWBASE ... HIDDEN` 同一 helper）。
- paper viewport：拟合整个圆盘（行包围盒含边界圆），`SCALE` 经
  `fit_transform_scaled` 乘在自动适配比例上（与 `VIEWBASE` 的 `SCALE` 语义一致）。
- 纸面标签 `DETAIL <L>`（层 0，位置 = 该视图 band 左下 + (2,2) mm，
  draw_order = 7100 + 视图编号）。
- 父视图标记：新建静态层 `VIEW_DETAILMARK_<n>`（仅父 viewport 不冻结，其余所有
  viewport 与其它图纸 viewport 冻结），写圆盘边界 CIRCLE（`draw_order 9600`）+ 纸面
  字母 `<L>`（位置：圆盘 45° 点经父 viewport `model_to_paper` 逆变换到纸面 + 2 mm
  对角偏移，`draw_order 9610`）。标记是普通几何，不随模型移动。
- 字母规则（自定、确定性，写清）：每张图纸上活动 **`Detail` 记录**数 → `A`,`B`,…；
  超过 26 个按 `viewdetail.letter` 拒绝。`DETAILVIEW` 与 `VIEWDETAIL` 布局互斥
  （`viewbase.layout` 拒绝混用布局；`DETAILVIEW` 字母本就按图纸计数）。

### 2.2 `VIEWSECTION`

- 剖线 `A=(x1,y1) -> B=(x2,y2)`：单位方向 `t=(B-A)/|B-A|`，左法向
  `n=(-t.y, t.x)`。父投影行先做**刚体旋转**（行列式 +1，不反射，精确圆/弧保持精确）：
  `p' = Rot(ANGLE) * ((p-A)·n, -(p-A)·t)`（`ANGLE` 为绕 `A` 的逆时针平面旋转，弧度由
  度归一化 `[0,360)` 而来）。`ANGLE=0` 时剖线成为剖视图的竖直轴（`x'=0`）、
  保留侧为 `x' >= 0`（`A -> B` 的**左侧**半平面）。
- 裁剪：用 `Copies` + 矩形边界 `(0, min_y-1)-(max_x+1, max_y+1)`（`min_y/max_y/max_x`
  为旋转后行的保守包围范围：圆/弧用外接正方形、椭圆用精确轴对齐支撑、样条用控制点
  凸包）把几何裁到 `x' >= 0`；完全在保留侧的曲线保留精确副本，跨界曲线采样近似。
  隐藏 runs 逐段用 `x' >= 0` 半平面裁剪为 LINE。
- 视图层：`SECTION_<layer id>`（可见层 id 作为后缀，复用既有 `SECTIONVIEW` 的
  viewport 归属/字母规则：可见、命名 `SECTION_<layer id>`、仅在该剖视 viewport
  （非 index 0）未冻结、该 viewport 冻结配对 `CUTMARK_<layer id+1>` 层）。
  `HIDDEN` 另建 `SECTION_HIDDEN_<layer id>`（先分配 id+2，给 marker 留 id+1）；
  `HIDDEN` 的 `DASHED` 线型同 `VIEWBASE`。
- 字母规则（复用既有，写清）：文档级统计所有图纸上被 section viewport 拥有的
  `SECTION_<id>` 复制层（`app_drawing_view_letter_scope::is_section_view_copy`），
  `A`,`B`,…（跨图纸不重置；`SECTIONVIEW` 的字幕规则相同）；>26 按 `viewsection.letter`
  拒绝。纸面标签 `SECTION <L>-<L>`（层 0，位置 = band 左下 + (2,2) mm，
  draw_order = 7100 + 视图编号）。
- 父视图标记：静态层 `CUTMARK_<layer id+1>`（仅父 viewport 不冻结）：剖线 `A->B`
  + 两个端点各一个 V 形视向箭头（沿 `+n` 观察，箭头腿向后展开 ±15°，腿长 6 视图
  单位）；两端纸面字母 `<L>` 经父 viewport 变换后沿剖线投影方向外移 2 mm
  （`draw_order 6100..6104` 模型行、`6110..6111` 纸面字母）。
- **没有**剖面线/hatch：`VIEWSECTION` 不接受 `PATTERN`，`ANGLE` 是剖视平面内旋转而
  非剖面线角（与 `SECTIONVIEW` 的 `ANGLE`/`PATTERN` 语义不同，已写进 compatibility/
  coverage）。
- 边界（诚实）：这是父视图**投影平面**内的二维剖切（旋转+半平面裁剪），
  **不是** 3D 实体半空间/深度感知的 B-rep 剖面，也没有切面多边形/hatch/剖面线；
  没有 `RECT`/椭圆/多边形详图边界；没有 stepped/offset/partial 剖视。

### 2.3 预算/拒绝（全部在写入前，零写入）

- 派生行（可见+隐藏）> `MAX_VIEW_ROWS`（5000，沿用 `MAX_HIDDEN_SEGMENTS`）：
  `viewbase.budget` / `viewdetail.budget` / `viewsection.budget`（详图边界圆计入）；
  HLR 输入预算/段预算仍为 `drawing.view_hlr_budget`。
- `viewdetail`：`parent`（无/歧义/非记录层/父是详图或剖视）、`foreign_document`、`source`
  （父源缺失/非顶层模型行/非精确体）、`center`、`radius`、`scale`、`empty`（圆盘内无
  几何）、`letter`、`payload`、`layout`/`view_limit`（布局非 source-view 或该图纸已满 4
  记录视图）。
- `viewsection`：`parent`、`foreign_document`、`source`、`cut`（端点重合/非有限）、
  `argument`（ANGLE 非有限）、`scale`、`geometry`（父行不能旋入剖视平面）、`empty`
  （保留侧无几何）、`letter`、`payload`、`layout`/`view_limit`。
- 记录/父视图层缺失时 `viewdetail.source`/`viewsection.source` 提示先跑 `VIEWUPDATE`。
- 图纸要求：活动空间为 paper 图纸、布局存在、`viewports.len() == 活动记录数 + 1`
  （混合 `DRAWVIEW`/`SECTIONVIEW`/`DETAILVIEW` 布局按 `*.layout` 拒绝，不重排）。

## 3. 记录与持久化（minor 129）

- 记录表仍是 `tables/drawing-view-records.json`。`VIEWBASE`/`VIEWPROJ` 行**保持原 8 键**
  （`layout, layer, hidden_layer, direction, scale, hidden, sources, parent`）：只有这类
  行的文档继续写 **minor 128**。
- `VIEWDETAIL` 行额外带 `"kind":"detail"` + `"detail": {"center":[x,y], "radius":r, "letter":"A"}`；
  `VIEWSECTION` 行额外带 `"kind":"section"` + `"section": {"start":[x1,y1],"end":[x2,y2],"angle":deg,"letter":"A"}`。
  这些行让 `document_minor` 取 **129**（`has_drawing_view_detail_section_records()` 检查
  任一记录行带 `kind`/`detail`/`section` 键）。
- 读门：`cad-store-zip` 新增 `drawing_view_detail_section_gate`（在 128 表门之前）：
  `minor < 129` 且带详图/剖视行 → `unsupported_minor`，消息点名
  `tables/drawing-view-records.json`、129 与 `VIEWDETAIL`/`VIEWSECTION`；`minor 128`
  且仅基础/投影行仍可打开。
- 严格解码（`records.rs`）：允许键为原 8 键 + `kind`/`detail`/`section`；无 `kind` 的旧行
  按 `parent` 判为 `Base`/`Projected`；`kind` 仅接受 `"detail"`/`"section"`；`detail`
  对象只允许 `center`/`radius`/`letter`，`section` 只允许 `start`/`end`/`angle`/`letter`；
  非有限数、半径越界、剖线端点重合、字母非单个大写 A-Z、`parent` 缺失、未知键/重复键/
  重复层 id 全部拒绝（不静默丢记录）。写入侧做对称校验。
- `VIEWUPDATE`：按每条记录 `kind` 重建——`Base`/`Projected` 与原路径一致；
  `Detail` 用记录的 `center`/`radius` + 父方向（记录的 `direction`）与 `sources` 重新
  从源实体投影、圆盘裁剪并重建圆边界；`Section` 用记录的 `start`/`end`/`angle` + 方向/
  源重新旋入+半平面裁剪。替换复制层派生实体（详图可见层含边界圆），**不改** layer id、
  viewport、纸面标签与父标记层；预算超限整命令拒绝零写入；源缺失/不可标注细跳过；
  无可用源或裁剪后无几何 → `viewupdate.empty` 诊断跳过（详图/剖视不因"只有边界圆"而
  伪成功，派生空时返回空集合）。

## 4. 命令接线/计数

- `ARGUMENT_SELECTORS`：在 `DETAILVIEW` 之后**中部**插入 `"VIEWDETAIL","VIEWSECTION"`
  （尾部 `VIEWBASE`/`VIEWPROJ` 等相对末尾偏移不变）。
- 前端 `ARGUMENT_COMMANDS`：`MECHANICAL_DRAWING_ARGUMENT_COMMANDS` 在 `DETAILVIEW`
  之后插入 `VIEWDETAIL`/`VIEWSECTION`（在 `VIEWBASE`/`VIEWPROJ` 之前，顺序
  `DETAILVIEW, VIEWDETAIL, VIEWSECTION, VIEWBASE, VIEWPROJ, DRAWNOTE`）。
- `CommandId`：新增 `ViewDetail`/`ViewSection`（总数 469→471）；`COMMAND_TABLE` 增两行
  （紧邻 `DETAILVIEW`）；`capabilities.rs` 与 `application_edit_dispatch.rs` 的
  Work-only 集合包含两者；`drawing_command_set.rs` 分派到 `view_detail`/`view_section`。
- `RefusalId`/`REFUSAL_TABLE`：移除 `VIEWDETAIL`/`VIEWSECTION`（298→296；
  `VIEWDETAILSTYLE`/`VIEWSECTIONSTYLE` 仍拒绝）；`command_selector_contract!` 增
  `ViewDetail`/`ViewSection`。
- 前端 `ARGUMENT_COMMANDS` 436→438（21 个计数测试同步）；三个完整 key 快照
  （`point-display-sysvar`、`zoom-argument`、`zoom-window-previous`）与 Rust
  `snap_grid/the_snapunit_grammar...` 在 `"DETAILVIEW"` 后插入两个键；
  `helpers-host-names-a.ts` 增两名字；`viewbase-argument.test.ts` 的顺序断言改为
  `DETAILVIEW → VIEWDETAIL → VIEWSECTION → VIEWBASE → VIEWPROJ → DRAWNOTE`。
- i18n：**没有** `draw.kind.viewdetail`/`draw.kind.viewsection`（或 `viewbase`）键；
  与 R60 VIEWBASE 一样，两命令是共享基座命令，未加 catalog/ribbon/`draw.kind.*` 键；
  `check-i18n.py` 通过（无新静态引用）。
- `.ymodel` 顶层 `FORMAT_MINOR` 128→129；29 个 `FORMAT_MINOR == 128` 断言与
  archive 说明串同步为 129；`minor.rs` 顶层档断言归到 129 常量和 128+1 链。

## 5. 新增/修改测试（全部 NOT RUN）

### cad-app（`crates/cad-app/src/tests/drawing/`）
- `viewdetail.rs`：
  - `viewdetail_creates_a_recorded_detail_view_from_a_base_view`
    （圆盘裁剪 LINE `(2,0)-(8,0)` + 边界圆、`VIEW_DETAIL_2`、`DETAIL A` 标签 draw_order
    7102、`VIEW_DETAILMARK_2` 边界圆 + 纸面 `A`、3 viewport 带区/fit/层冻结、记录
    字段、一撤销/重做）。
  - `viewdetail_hidden_reuses_the_hlr_hidden_layer`
    （精确立方体 TOP 基础视图 + `VIEWDETAIL ... HIDDEN`：`VIEW_DETAIL_HIDDEN_2`、
    隐藏行非空、`DASHED` 线型、边界圆仍在、记录 `hidden/hidden_layer`）。
- `viewsection.rs`：
  - `viewsection_cuts_the_parent_projection_and_draws_the_cut_marker`
    （y=6/8 两行、剖线 `(0,5)->(10,5)` → 竖直行 `x'=1`/`3`、`SECTION_<id>` 命名、
    `SECTION A-A` 标签 7102、`CUTMARK_<id+1>` 5 行 + 两个 `A`、viewport/冻结、记录、
    一撤销）。
  - `viewsection_angle_rotates_the_section_rows`（`ANGLE 90` → 行 `(0,1)-(10,1)`/
    `(0,3)-(10,3)`，记录 angle 90）。
- `viewdetail_viewsection.rs`：
  - `viewupdate_rebuilds_detail_and_section_views_from_changed_sources`
    （MOVE 源 51 后 `VIEWUPDATE` 一步：详图裁剪 `(3,7)-(7,7)` + `5±√3`@y=8 + 边界圆
    恰一个；剖视 x'=2/3；layer id/viewport/标签不变）。
  - `viewdetail_and_viewsection_accept_a_projected_parent`（`VIEW_PROC` 视图作父：
    `VIEW_DETAIL_3`、方向 FRONT、父层 `VIEW_PROJ_2`、裁剪 (3,0)-(7,0)）。
  - `viewdetail_and_viewsection_refuse_bad_parents_and_inputs_by_name`
    （无记录/非视图层/详图作父、center/radius/scale/empty、cut/argument/scale/empty、
    零写入/层数不变、第二个详图得 B、剖视共享字母得 A）。
  - `view_detail_section_records_round_trip_and_legacy_rows_stay_readable`
    （`rows_to_json` 3 行：基础行无 `kind`、详图/剖视带键；解码回同参数；无 `kind`
    旧行解为 Base/Projected；未知 kind/缺 detail 对象/详图无 parent 被拒）。
  - `viewdetail_and_viewsection_refuse_over_budget_rows_without_writing`
    （`line_edges_body(80, 4999)` + 一个 CIRCLE 的基础视图恰好 5000 行；详图边界圆/
    剖视跨界圆采样使派生行超 5000 → `viewdetail.budget`/`viewsection.budget`，零写入、
    修订与层数不变、无记录新增）。
- 复用 helper：`viewdetail_viewsection_helpers.rs`（`viewdetail.rs`/`viewsection.rs`/
  `viewdetail_viewsection.rs` 共享；`mod.rs` 注册）；`viewbase_helpers.rs` 新增
  `line_edges_body(id, count)` 预算 fixture（与既有 helper 一致，不改既有用例）。
- 既有 `viewbase*` 测试、`DETAILVIEW`/`SECTIONVIEW` 既有测试不需要改动（不回归假设
  由静态审查得出，**NOT RUN**）。

### cad-ui-core parser
- `session/tests/tests_commands/viewdetail_viewsection_arguments.rs`（新增，mod 注册）：
  - `viewdetail_and_viewsection_are_admitted_typed_argument_selectors`
  - `viewdetail_accepts_coordinates_scale_and_hidden_in_any_order`
  - `viewdetail_refuses_bad_forms_by_name`
  - `viewsection_accepts_cut_line_angle_scale_and_hidden_in_any_order`
  - `viewsection_refuses_bad_forms_by_name`
- 更新计数：`command_vocabulary/command_normalization.rs` 469→471；`xclip.rs`
  RefusalId 298→296；`command_vocabulary.rs` 增 `ViewDetail`/`ViewSection`；
  `snap_grid` 快照增两键。

### cad-store-zip
- `tests/drawing_view_detail_section_minor.rs`（新增）：
  - `a_document_with_detail_and_section_rows_is_minor_one_hundred_twenty_nine`
  - `a_base_only_records_table_keeps_the_minor_one_hundred_twenty_eight_tier`
  - `an_ordinary_document_keeps_the_lower_tier`
  - `a_minor_one_hundred_twenty_eight_archive_with_a_detail_row_is_refused`
  - `a_minor_one_hundred_twenty_eight_archive_with_a_section_row_is_refused`
  - `a_minor_one_hundred_twenty_eight_archive_with_base_rows_still_opens`
  - `an_empty_view_record_table_does_not_raise_the_tier`
- 28 个既有 `*_minor.rs` 的 `FORMAT_MINOR == 128` 断言改 129；
  `archive_two_writes...` 的 128→129 与档位说明串追加。

### 前端（`apps/desktop-ui/test/`）
- `viewdetail-viewsection-argument.test.ts`（新增）：表计数 438、顺序
  `DETAILVIEW → VIEWDETAIL → VIEWSECTION → VIEWBASE → VIEWPROJ → DRAWNOTE`、
  `VIEWDETAIL` 三坐标 + SCALE/HIDDEN 正反例、`VIEWSECTION` 四坐标 + ANGLE/SCALE/HIDDEN
  正反例、`admitCommandText` 准入/本地拒绝/裸命令准入。
- 21 个既有测试的 `Object.keys(ARGUMENT_COMMANDS).length` 436→438；三个 key 快照插键；
  `viewbase-argument.test.ts` 顺序断言更新。

## 6. 静态门禁（已运行，PASS）

```
python3 scripts/check-file-size.py      -> OK (all ≤1000 lines)
python3 scripts/check-file-naming.py    -> OK
python3 scripts/check-i18n.py           -> OK (11545 keys, no new key needed)
python3 scripts/check-command-docs.py   -> OK 0 mismatches
python3 scripts/check-architecture.py   -> OK
rustfmt --edition 2021 --config skip_children=true <changed .rs>  -> parse OK
```

## 7. 未验证 / NOT RUN / 边界

- **NOT RUN**：`cargo test`、`cargo check/build`、`cargo clippy`、`npm test`/`npm run build`、
  `cargo fmt --all -- --check`（只对改动的 .rs 跑了 rustfmt）。
- 因此新增/修改的 Rust 测试**是否编译/通过未验证**；静态审查发现的风险点（合并后
  应优先跑）：
  - `app_drawing_viewbase/commit.rs` 的 marker/层冻结/记录 kind 逻辑；
  - `derived.rs` 的刚体旋转矩阵与 `Copies` 矩形边界裁剪；
  - 新测试里 `VIEW_DETAIL_2`/`VIEW_DETAIL_3`/`VIEW_PROJ_2` 视图编号、`DETAIL A`/
    `SECTION A-A` 标签位置与 draw_order、`CUTMARK_<id+1>` 行数/层冻结断言；
  - `VIEWBASE`/`VIEWPROJ`/`VIEWUPDATE` 既有测试回归（`record_to_json` 需要保持 base/proj
    行与旧 8 键逐字一致；`SourceViewRecord` 新字段未参与旧行为）。
- 三维边界：不实现真正的 3D 实体半空间剖切、深度剖面、切面多边形、剖面线/hatch、
  `PATTERN`；`VIEWSECTION` 的 `ANGLE` 不是剖面线角。`VIEWDETAIL` 无 RECT/椭圆/多边形边界，
  无 3D 深度。跨边界曲线的裁剪为采样近似（与 `DETAILVIEW` 相同边界）。
- 详图/剖视不能作为 `VIEWDETAIL`/`VIEWSECTION` 的父（`VIEWPROJ` 仍可重投影任何记录源）。
- `VIEWDETAIL`/`VIEWSECTION` 不自动关联更新（手动 `VIEWUPDATE`）；记录 map 仍不随
  undo/redo 打补丁（陈旧记录由命令与保存过滤，与 R60 一致）。
- 父标记（`VIEW_DETAILMARK_*`/`CUTMARK_*`）是创建时的静态几何；`VIEWUPDATE` 不重建
  标记（详图/剖视参数不可编辑，故标记坐标不随源变化）。
- 混合布局：`DETAILVIEW`/`SECTIONVIEW` 与 source-view 布局互斥由 `*.layout` 拒绝；
  `SECTIONVIEW` 的 `has_section`/字母计数会看到 `VIEWSECTION` 创建的 `SECTION_<id>`
  （共享 A-Z 序列），未新增冲突测试。
- 文档：`docs/command-conformance/catalog.json`/`catalog-status.json` 中 VIEWDETAIL/
  VIEWSECTION 仍记为具名拒绝（历史生成物，未在本 lane 更新）；`docs/validation-round60-*.md`
  与 `docs/validation-viewbase-r60.md` 的历史"仍具名拒绝"描述保留为历史证据。
- 未新增 i18n/catalog/ribbon 键（与 VIEWBASE 一致）；未修改 `docs/handoff-archive/`、
  `AGENTS.md`。
