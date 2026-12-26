# R108 `arcdim` 验证记录（机械设计域工程图：`DRAWSMARTDIM` 支持模型 ARC）

分支：`solidworks/r108-arcdim`（工作树 `r108-arcdim`）
范围：`DRAWSMARTDIM` 选中可见模型 `SemanticGeometry::Arc` → 半径标注（`R…` 文本 + 引线）。
**无 schema / minor 变更，无新增 CommandId / payload / 命令名 / 前端生产逻辑**；仅按新 i18n 文案同步
既有前端测试断言。本轮只编辑源码、测试与本文档；**除末尾声明的 `rustfmt` 与 JSON 解析检查外，
所有命令均为 NOT RUN，由主控执行验证**。

## 1. 行为（源码 `crates/cad-app/src/app_drawing_items.rs::draw_smart_dim`）

### 前置校验（与 r107 LINE/CIRCLE 同一路径）

- 活动空间必须是 `SpaceId::Paper(layout)`（否则 `drawing.no_sheet`）；布局须有受支持的投影视图
  （否则 `drawing.no_view`）。
- 选择恰好 1 条（`drawsmartdim.selection_required` / `drawsmartdim.one_entity`），属于当前文档
  （`drawsmartdim.foreign_document`），无 `instance`/`sub_element`（`drawsmartdim.not_addressable`），
  行存在（`drawsmartdim.missing`），位于模型空间（`drawsmartdim.not_model`）。
- 接受几何：`SemanticGeometry::Line`、`SemanticGeometry::Circle`、`SemanticGeometry::Arc`。
  其它（`ELLIPSE` / `SPLINE` / `POINT` / `Body3d` 等）仍按 `drawsmartdim.not_line` 拒绝，消息更新为：
  `DRAWSMARTDIM dimensions a LINE, CIRCLE or ARC; other geometry is not implemented`。
- 图层必须可见且不在活动视图的冻结覆盖里（否则 `drawsmartdim.not_in_view`）。
- 选择/可寻址性/隐藏/冻结等拒绝消息中的 “LINE or CIRCLE” 同步改为 “LINE, CIRCLE or ARC”。

### 弧平面与参数化

- 与圆共用 `normal_faces_view(normal)`：`|normal|` 有限、`> 1e-12`，且单位法向的 x/y 分量绝对值
  `<= 1e-9`（法向平行 ±Z，面向活动 XY 视图）；否则 `drawsmartdim.not_in_view`，消息
  `the selected ARC does not face the active view`。
- 中点角度：`mid_angle = start + sweep / 2.0`（`start`/`sweep` 为弧度，逆时针绕 `normal`）。
- 中点模型坐标复用既有 `crate::app_extended_w9_draw::arc_point(center, normal, radius, mid_angle)`
  （与 BLEND/夹点等既有 ARC 参数化同一实现，`start`/`sweep` 逆时针绕 `normal`）：
  - `normal ≈ +Z`：`mid = center + radius * (cos(mid_angle), sin(mid_angle), 0)`；
  - `normal ≈ -Z`：绕 −Z 逆时针时 X 轴镜像，`mid = center + radius * (-cos(mid_angle), sin(mid_angle), 0)`。
- 中点/圆心都须在 `viewport.paper_bounds()` 内（容差 `1e-9`），分别按名拒绝
  `drawsmartdim.outside_view`（消息区分 centre / midpoint）。

### 退化校验（`drawsmartdim.degenerate`）

- `center` 三分量有限；
- `radius` 有限且 `> 1e-9`；
- `start` 有限、`sweep` 有限且 `|sweep| > 1e-12`（`sweep = 0` / NaN 拒绝）；
- `mid_angle` 有限；
- 纸面半径（`|paper_mid - paper_center|`）有限且 `> 1e-9`（投影退化）。

### 纸面输出（与直径尺寸同一注释带，共享写实体 helper）

- `crates/cad-app/src/app_drawing_sheet/sheet_w.rs`：把直径尺寸的写实体部分抽为私有
  `radial_dimension_entities(candidate, layout, rim, anchor, prefix, value)`（一条纸面 LINE +
  一条 `paper_text`，layer 0，`draw_order` 100/101，字高 3.5）。`diameter_dimension_entities`
  保持原签名与实际公式不变（`rim = center + (paper_radius*√½, paper_radius*√½)`，
  `anchor = rim + (4, 4)`，前缀 `Ø`），只是改为调用共享 helper——CIRCLE 文本格式/位置不变。
- 新增 `radius_dimension_entities(candidate, layout, mid, radius)`：
  - 引线：`mid`（弧中点的纸面投影）→ `anchor = mid + (4.0, 4.0)`；
  - 文本：`format!("R{radius:.2}")`（`radius` 为模型半径，与圆的 `Ø{diameter:.2}` 同数值格式），
    插入点 `anchor`；
  - `radius_dimension_entities` 经 `app_drawing_sheet` 导出（与 `diameter_dimension_entities` 同处）。
- 文本锚点选 `paper_mid + (4,4)`：与圆“曲线点 + (4,4)”的 45° 外移一致；引线起点在弧上，
  文本在弧中点右上方 4 mm 处（距弧点约 5.66 mm > 字高 3.5 mm），不与所测弧重叠。该公式由测试钉住。
- 一步事务/一步撤销、`outcome.objects`（2 个新对象：LINE + TEXT）、诊断 code
  `drawing.smart_dimension` 与 r107 相同；ARC 分支消息含
  `measured radius {radius:.2} model units` 与 `angular smart dimensions are NOT IMPLEMENTED`。
  LINE / CIRCLE 分支消息中的 `arc and angular` 同步改为 `angular`（弧已实现）。

## 2. 测试（`crates/cad-app/src/tests/drawing/smart_dim.rs`，新增 6 个用例）

- 既有 LINE / CIRCLE 用例**全部保持不变**（CIRCLE 文本 `Ø40.00`、45° 引线、锚点、draw_order、
  诊断 `diameter 40.00` 均未改）。
- 新增 helper `arc(id, center, normal, radius, start, sweep)`。
- `smart_dim_writes_a_radius_dimension_for_the_selected_arc_and_undoes`：
  rectangle + ARC center(60,35) r=20 normal +Z start=0 sweep=π/2 → 中点角 π/4；
  断言 TEXT `R20.00`、字高 3.5、位置 = `paper_mid + (4,4)`、引线 `paper_mid → anchor`、
  draw_order 101/100、layer 0、纸面空间、`outcome.objects.len() == 2`、revision +1、
  诊断 code 与 `radius 20.00`、撤销后实体数恢复且 `R20.00` 消失。
- `smart_dim_projects_arc_midpoints_for_other_sweeps_and_negative_normals`：
  ① start=π sweep=π（+Z）→ 中点角 3π/2 → (60,15)；
  ② normal −Z start=0 sweep=π/2 → 中点 (60 − 20√½, 35 + 20√½)；
  两者文本/引线端点均按各自模型中点投影钉住（验证 ±Z 参数化）。
- `smart_dim_refuses_an_arc_off_the_view_plane`：normal X → `drawsmartdim.not_in_view`。
- `smart_dim_refuses_a_degenerate_arc`：radius 0 / NaN / ∞、sweep 0 / NaN → `drawsmartdim.degenerate`。
- `smart_dim_refuses_an_arc_on_a_hidden_or_frozen_layer`：全局隐藏图层与 `LAYVPI` 冻结视口图层
  → `drawsmartdim.not_in_view`。
- `smart_dim_refuses_an_arc_whose_midpoint_is_outside_the_view`：手工 layout（clip 0..100、identity），
  圆心 (50,95) 在视图内、半径 10 的半圆中点 (50,105) 出界 → `drawsmartdim.outside_view`。
- 旧“ARC 拒绝”断言改为 `SemanticGeometry::Ellipse`（center(50,30)、major_axis (5,0,0)、ratio 0.5、
  start 0、sweep π）→ 仍 `drawsmartdim.not_line`。
- 多选/子元素/instance/外文档/无选择的既有断言保持不变。

## 3. i18n 与前端断言

- `crates/cad-ui-core/i18n/zh-CN.json` 与 `en.json` 的 `drawing.item.smart_dimension.hint` 成对更新：
  可选模型 LINE / CIRCLE / ARC；直线 → 线性尺寸、XY 平面圆 → 直径尺寸（引线 + Ø 文本）、
  圆弧 → 半径尺寸（引线 + R 文本）；角度智能尺寸仍不可用。两文件键集未增减。
- `apps/desktop-ui/test/ui-copy-clean-batch4.test.ts` 同步精确断言（新增半径文本/角度仍不可用断言，
  不改松旧断言；test 名称也更新为 LINE/CIRCLE/ARC）。
- 未新增 CommandId（仅更新 `crates/cad-app/src/command_id/ids.rs` 中 `DrawSmartDim` 的文档注释）、
  未改 payload/命令表/schema/minor、未改依赖/patch、未改生产 TS/TSX。

## 未修改 / 未覆盖

- 未改 `docs/compatibility.md`、`AGENTS.md`、handoff 台账：按本轮约束只写本验证文档；
  这些文档里 `DRAWSMARTDIM` 的旧描述（如“仅 LINE”）是否同步由主控决定。
- 纸面实体仍不关联模型；模型修改后半径标注不自动更新（沿用 r107 的静态注释语义）。
- 非 XY 平面视图（旋转/倾斜视口）当前布局渲染器不支持；ARC 的 ±Z 校验与中点投影沿用此前提。

## 主控验证命令（全部 NOT RUN）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r108-arcdim

# DRAWSMARTDIM 用例（模块内测试）
cargo test -p cad-app --lib smart_dim --locked

# 相关 crate 静态检查
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-app --all-targets --locked -- -D warnings
cargo fmt --all -- --check

# 文件大小与 i18n 契约
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py

# 前端 i18n 文案断言（不涉及构建，仅 node test）
(cd apps/desktop-ui && node --test test/ui-copy-clean-batch4.test.ts)
```

以上命令在本轮均 **NOT RUN**。本轮实际只运行过：对 5 个编辑后的 Rust 文件执行
`rustfmt --edition 2021`（语法解析/格式化），以及对两份 i18n JSON 的 `json.load` 可解析性检查。

## 风险点

1. ARC 中点复用 `app_extended_w9_draw::arc_point`：−Z 法向时 X 轴镜像（已测试钉住）；若未来统一
   修改 ARC 的参数化实现，本标注中点会随之变化，需同步测试。
2. 文本锚点固定 `paper_mid + (4,4)`，与圆的 45° 外移约定一致，但未按弧的实际切向/径向计算；
   极端视口缩放下纸面距离仍为固定 4 mm（与圆一致），真实字体渲染下文本包围盒可能不同。
3. `docs/compatibility.md` / `AGENTS.md` 未同步（见上），其中旧句不是本分支行为的事实来源。
4. 诊断 code 沿用 `drawing.smart_dimension`，ARC 分支通过消息中 `measured radius` 区分。
