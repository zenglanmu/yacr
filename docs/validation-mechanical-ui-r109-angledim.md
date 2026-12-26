# R109 `angledim` 验证记录（机械设计域工程图：`DRAWSMARTDIM` 两条模型直线 → 角度标注）

分支：`solidworks/r109-angledim`（工作树 `r109-angledim`，基于 main `78897c341`）
范围：`DRAWSMARTDIM` 选中两条可见模型 `SemanticGeometry::Line` → 纸面夹角标注（ARC + 角度 TEXT）。
**无 schema / minor 变更，无新增 CommandId / payload / 命令名 / 前端生产逻辑**；只更新既有 i18n 文案
`drawing.item.smart_dimension.hint` 并同步其精确断言测试。本轮只编辑源码、测试与本文档；除末尾
声明的 `rustfmt --check` 与 JSON 解析检查外，**所有构建/测试/门禁命令均为 NOT RUN，由主控执行验证**。

## 1. 分派与选择数（`crates/cad-app/src/app_drawing_items.rs::draw_smart_dim`）

- 活动空间必须是 `SpaceId::Paper(layout)`，否则 `drawing.no_sheet`（不变；单 ref 与两 ref 共用前置）。
- 选择 0 条 → `drawsmartdim.selection_required`（不变）。
- 选择 **> 2 条** → `drawsmartdim.one_entity`，消息更新为：
  `DRAWSMARTDIM dimensions one entity, or two model LINEs for an angle, at a time`。
- 选择 **恰 2 条** → 新 `draw_smart_angle_dim`（角度路径），不属于本函数的单 ref 流程。
- 选择 **恰 1 条** → 既有 LINE 线性 / CIRCLE Ø 直径 / ARC R 半径路径**逐字不变**（实体、文本、位置、
  draw_order、诊断 code 与消息均未改）。注意：单 ref 诊断消息中历史性的
  “angular smart dimensions are NOT IMPLEMENTED” 子句按“单 ref 逐字不变”要求保留（见风险点）。

## 2. 两条 ref 的通用校验（按 `refs` 顺序逐条）

对每条 ref 依次做与单 ref 相同的检查（任一失败即返回，零写入/零撤销）：

1. `reference.document != command.document` → `drawsmartdim.foreign_document`
   （`the selected row belongs to another document`）。
2. `!reference.instance.0.is_empty() || reference.sub_element.is_some()` →
   `drawsmartdim.not_addressable`（消息：`DRAWSMARTDIM reads whole model LINEs, never a block member
   or sub-element`）。
3. 实体不存在 → `drawsmartdim.missing`（消息含 `entity {id} does not exist any more`）。
4. `entity.space != SpaceId::Model` → `drawsmartdim.not_model`。
5. 几何不是 `SemanticGeometry::Line`（CIRCLE/ARC/ELLIPSE/…）→
   `drawsmartdim.angle_lines`：`DRAWSMARTDIM needs two model LINEs for an angle dimension`。
6. 图层不可见，或该图层在活动视图的冻结覆盖里 → `drawsmartdim.not_in_view`
   （消息：`the selected geometry is not visible in the active view`）。
7. 两端点投影 `a = viewport.model_to_paper(start)`、`b = viewport.model_to_paper(end)`；任一点不在
   `viewport.paper_bounds()` 内（容差 `1e-9`）→ `drawsmartdim.outside_view`。
8. 纸面长度 `(|b - a|)` 非有限或 `<= 1e-9` → `drawsmartdim.degenerate`。

四条端点投影全部在视图内且两条纸面长度均有效后，才求解角度。

## 3. 角度与纸面几何

- `d1 = b1 - a1`、`d2 = b2 - a2`；`l1=|d1|`、`l2=|d2|`；`u1=d1/l1`、`u2=d2/l2`。
- `dot = clamp(u1·u2, -1, 1)`；`theta = acos(clamp(|dot|, 0, 1))`，弧度，范围 `(0, π/2]`。
- `theta < 1e-6` rad（平行或共线，含反向共线 `|dot|=1`）→
  `drawsmartdim.parallel`：`the two lines are parallel; there is no angle to dimension`。
  该判定同时兜住非有限角度（`!theta.is_finite()`）。
- 显示值：`degrees = theta.to_degrees()`；文本 `format!("{degrees:.2}\u{00B0}")`，即
  `30.00°`、`90.00°`（U+00B0 度符号，与 `Ø`/`R` 同风格）。始终输出**锐角**（不输出钝角/优角）。
- 交点 `P`：解线性方程 `A1 + t*d1 = A2 + s*d2`，`t = cross(A2 - A1, d2) / cross(d1, d2)`，
  `P = A1 + t*d1`。近平行已在上面按 `theta < 1e-6` 拒绝，因此 `cross(d1,d2)` 非零。
- 射线方向：`r1 = u1`；`dot(u1,u2) >= 0` 时 `r2 = u2`，否则 `r2 = -u2`（翻转第二方向，使两条射线
  夹出锐角扇区）。
- `start = atan2(r1.y, r1.x)`；
  `sweep = atan2(cross(r1, r2), dot(r1, r2))`，`|sweep| = theta`，符号由两条纸面线的相互朝向决定
  （可能为负，表示顺时针弧）。
- 弧中点角 `mid = start + sweep / 2`。
- 纸面 ARC：`SemanticGeometry::Arc { center: P, normal: (0,0,1), radius: ANGLE_ARC_RADIUS = 12.0,
  start, sweep }`（单位 mm；`type_key = "AcDbArc"`，layer 0，`SpaceId::Paper(layout)`，
  `draw_order = 100`）。
- 纸面 TEXT：位置 `P + (12.0 + 3.0) * (cos(mid), sin(mid), 0)`（弧外 3 mm），文本
  `{degrees:.2}°`，字高 `3.5`，经既有 `crate::drawing_title::paper_text` 写入（layer 0、
  `SpaceId::Paper(layout)`、`StyleId(0)`、左/下对齐、默认宽度因子等与线性/直径/半径尺寸一致），
  `draw_order = 101`。
- 纸面实体构建在 `app_drawing_items.rs` 的新 helper `angle_dimension_entities`，**未编辑**
  `app_drawing_sheet/sheet_w.rs` 与 `app_drawing_sheet.rs`（同轮 `sheetformat` lane 避冲突）。
- 提交沿用既有尾部模式：候选 `candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts`
  + `DrawingUndoRecord { label: "drawsmartdim" }`，一事务/一步撤销；失败发生在构建候选与提交之前，
  零写入、零撤销记录。
- `CommandOutcome.objects = [arc id, text id]`（`angle_dimension_entities` 创建顺序与返回顺序一致）。
- 诊断：code `drawing.smart_dimension`，消息
  `DRAWSMARTDIM: measured angle {degrees:.2} degrees on layout {layout} and wrote a paper-space
  angular annotation (arc and text)`（含 `angle {:.2} degrees`）。

## 4. i18n 与前端测试

- `crates/cad-ui-core/i18n/zh-CN.json`、`en.json` 的 `drawing.item.smart_dimension.hint` 成对更新，
  新增“两条模型 LINE → 两条直线夹角（锐角）尺寸（圆弧与角度数值文本）”/
  “Two selected model LINEs are written as two lines angle dimension (acute angle, arc and angle
  value text)”。
- `apps/desktop-ui/test/ui-copy-clean-batch4.test.ts`：把旧的
  `/角度智能尺寸仍不可用/`、`/Angular smart dimensions are not available/` 断言替换为
  `/两条直线夹角（锐角）/`、`/圆弧与角度数值文本/`、`/two lines angle/`、`/acute angle/`，其余不变。

## 5. 测试

新增 `crates/cad-app/src/tests/drawing/smart_dim_angle.rs`（已在 `tests/drawing/mod.rs` 注册
`mod smart_dim_angle;`），复用 `MAKEDRAWING` 自动视图夹具（`rectangle` 模型 `(0..100)×(0..60)`，
均匀缩放、无旋转，纸面期望由 `viewport.model_to_paper` 推导）以及 `identity` 剪裁 `0..100` 的
手工视口。覆盖：

- `smart_dim_angle_writes_a_right_angle_arc_and_text_and_undoes`：矩形相邻两边（LINE 10 水平 +X，
  LINE 11 垂直 +Y，共享端点 `(100,0)`）→ `90.00°`；断言 ARC 中心=纸面交点、半径 12、法向 +Z、
  `start=0`、`sweep=π/2`、draw_order 100、layer 0、Paper(layout)；TEXT 位置
  `P + 15*(cos π/4, sin π/4)`、字高 3.5、draw_order 101；`objects.len()==2` 且顺序 `[arc,text]`；
  修订 +1；诊断含 `angle 90.00 degrees`；撤销后实体数回到操作前且 `90.00°` 文本消失。
- `smart_dim_angle_writes_thirty_degrees_for_crossing_lines`：水平线 `(10,10)–(70,10)` 与过
  `(40,10)` 方向 30° 的线相交（交点在两条线段内部，验证线方程求解）→ `30.00°`；
  `start=0`、`sweep=π/6`；撤销。
- `smart_dim_angle_takes_the_acute_sector_when_the_line_directions_are_obtuse`：第二条线方向 150°
  （`dot<0` 分支）→ 仍输出锐角 `30.00°`；`start=0`、`sweep=-π/6`，文本位于 `-15°` 方向弧外
  15 mm；撤销。
- `smart_dim_angle_refuses_parallel_and_collinear_lines`：同向偏移平行线与反向共线线均
  `drawsmartdim.parallel`；断言拒绝后修订与实体数不变。
- `smart_dim_angle_refuses_a_zero_length_or_out_of_view_line`：零长模型线投影在视图内但纸面长度 0
  → `drawsmartdim.degenerate`；identity 视口（clip `0..100`）中端点 `x=150` → `outside_view`。
- `smart_dim_angle_refuses_lines_on_hidden_or_frozen_layers`：全局隐藏图层与 `LAYVPI` 冻结视口图层
  → `drawsmartdim.not_in_view`。
- `smart_dim_angle_needs_two_model_lines`：LINE+CIRCLE、LINE+ARC、CIRCLE+CIRCLE、ARC+CIRCLE 均
  `drawsmartdim.angle_lines`；拒绝后修订与实体数不变。
- `smart_dim_angle_keeps_selection_and_space_refusals`：第二条 ref 外文档 → `foreign_document`；
  sub_element / instance → `not_addressable`；不存在实体 id → `missing`；纸面实体 → `not_model`。
- `smart_dim_angle_refuses_without_a_sheet_and_more_than_two_selections`：无图纸（默认模型空间）→
  `drawing.no_sheet`；3 个选择 → `drawsmartdim.one_entity` 且消息含
  `two model LINEs for an angle`；断言未写入。
- 更新 `smart_dim.rs::smart_dim_keeps_the_selection_addressability_refusals`：原本选
  LINE+CIRCLE 两行并断言 `drawsmartdim.one_entity`，现同步为新事实 `drawsmartdim.angle_lines`
  （不放宽断言，3 选仍由新文件钉住 `one_entity`）。
- 既有 14 项单 ref（LINE/CIRCLE/ARC）回归测试未改动，由主控运行。

## 6. 边界与已知限制

- 只校验四条端点投影在 `viewport.paper_bounds()` 内；**两条直线的交点 `P`、ARC 与 TEXT 位置不校验
  视图/图纸边界**（交点可在视图外，弧与文本也可能落在纸面范围外）。纸面 ARC 半径固定 12 mm，
  TEXT 固定弧外 3 mm，不随线长/比例调整。
- 角度始终为锐角 `(0, 90°]`；`theta < 1e-6 rad` 的近平行按 `drawsmartdim.parallel` 拒绝；
  非有限角度一并拒绝。
- 共线（同向或反向）没有唯一交点，按 `parallel` 拒绝。
- 角度标注不关联模型，重开/模型修改不更新（与其它 `DRAWSMARTDIM` 相同）。
- 不检查一条线完全落在另一条线上以外的“线段是否实际相交”：用两无限直线的交点；两线段不一定
  在视图内相交，但输入来自可见端点。
- 单 ref 分支未改；两 ref 分支新增 `drawsmartdim.angle_lines` 与 `drawsmartdim.parallel` 两个稳定
  拒绝码；`one_entity` 消息更新。

## 7. 主控验证命令（全部 NOT RUN）

```bash
cargo test -p cad-app smart_dim_angle --locked
cargo test -p cad-app smart_dim --locked
cargo test -p cad-app --locked
(cd apps/desktop-ui && node --test test/ui-copy-clean-batch4.test.ts)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
cargo fmt --all -- --check
cargo clippy -p cad-app --all-targets --locked -- -D warnings
```

状态：

- 以上命令**全部 NOT RUN**（本 lane 禁止运行 `cargo test`/`cargo build`/`cargo check`/`npm test`/
  `npm run build`/`npx tsc`）。
- 本 lane 仅运行过：`rustfmt --edition 2021 --check`（编辑的 4 个 Rust 文件通过）与 `python3 -c
  json.load(...)`（两个 i18n JSON 可解析）。二者不构成编译/测试/契约证据。

## 8. 风险点（供主控注意）

- `app_drawing_items.rs` 现为 963 行（≤1000），新增测试文件 750 行，`smart_dim.rs` 817 行。
- 单 ref 诊断消息保留历史性 “angular smart dimensions are NOT IMPLEMENTED” 子句（按“逐字不变”
  约束）；若主控认为需删除该过时子句，是 3 处字符串小改，并同步 r108 相关文档。
- 角度分支中，如果两条线共线/同向 `theta` 为 0 走 `parallel`；若几何非有限但端点有限，`theta`
  判定已覆盖 `!is_finite()`。
- 交点 `P` 由纸面端点（含视口比例）求解，而角度/文本均按纸面单位；与 `DRAWSMARTDIM` 其它分支
  的纸面约定一致。
