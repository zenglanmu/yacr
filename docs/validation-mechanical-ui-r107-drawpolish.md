# R107 `drawpolish` 验证记录（机械设计域工程图标注）

分支：`solidworks/r107-drawpolish`（工作树 `r107-drawpolish`）
范围：两项 Rust 改动，**无 schema / minor 变更，无新增 CommandId / payload，无前端生产代码/命令表变更**；仅按新 i18n 文案同步一条既有前端测试断言。
本轮只编辑源码、测试与本文档；**所有命令均为 NOT RUN，由主控执行验证**。

## A. `REVISIONTABLE` 4 列列宽随内容自适应

### 公式（源码 `crates/cad-app/src/app_drawing_paper_tables.rs`）

- 固定列：`REV = 20.0 mm`，`DESCRIPTION = 120.0 mm`（短值/长值都不变）。
- 详情列（仅在任一行 `date`/`approved` 非空时出现）：`DATE`、`APPROVED` 分别计算。
- 单字符估算宽（项目没有纸面表格专用字形度量，使用文档化估算，不是字体实测）：
  - ASCII：`TEXT_H × 0.6 = 3.5 × 0.6 = 2.1 mm`；
  - 非 ASCII（CJK 等）：`TEXT_H × 1.0 = 3.5 mm`。
- 列宽：
  `width(column) = clamp(max(24.0, header_width, longest_non_empty_value_width + 2.0), 24.0, 64.0)`
  - `header_width`：该列标题文本宽（`DATE` = 8.4 mm，`APPROVED` = 16.8 mm）；
  - `longest_non_empty_value_width`：该列所有非空 `date`/`approved` 值的最大估算宽度；
  - padding 取 **2.0 mm**（常量 `REVISION_COLUMN_PADDING`）；
  - 下限 24.0 mm，上限 64.0 mm（`REVISION_DETAIL_MIN_WIDTH` / `REVISION_DETAIL_MAX_WIDTH`）。

### 短值行为（与旧实现逐值一致）

- 10 字符日期如 `2026-12-26`：`10 × 2.1 + 2.0 = 23.0 mm` → 下限钳制为 24.0 mm；
- 10 字符批准人如 `A.Reviewer`：同样 24.0 mm；
- 因此短值 4 列宽仍为 `[20.0, 120.0, 24.0, 24.0]`，总宽 188.0 mm；既有测试全部保持。
- 2 列模式（无 date/approved）仍为 `[20.0, 120.0]`，总宽 140.0 mm。

### 长值与阈值

- 24 字符 ASCII 详情：`24 × 2.1 + 2.0 = 52.4 mm`（> 24，且 < 64）。
- 29 字符 ASCII 详情：`29 × 2.1 + 2.0 = 62.9 mm`（仍未到上限）。
- 30 字符 ASCII 详情：`30 × 2.1 + 2.0 = 65.0 mm` → clamp 到 64.0 mm。
- 32 字符 ASCII 详情（`REVISION_DETAIL_MAX_BYTES = 32` 的上限）：`32 × 2.1 + 2.0 = 69.2 mm` → clamp 64.0 mm。
- 极长值边界：**不截断文本**；列宽只 clamp 到 64.0 mm，因此 30–32 字节的 ASCII 详情单元格文本估算宽最多超过列内可用宽度约 5.2–7.2 mm，可能越过该列右边线显示；这是声明的溢出边界，不是静默丢字。
- 非 ASCII 详情（UTF-8 ≤ 32 字节，例如 10 个 3 字节汉字）按 1.0×字高估算，同样 clamp ≤ 64 mm。

### 表格位置与总宽

- 表格锚点仍是输入 `(x, y)`（左下角）；列从左向右排，列宽增长只使表格**右边界向右延伸**，不移动锚点或已有列起点。
- 总宽 = `20 + 120 + date_width + approved_width`：
  - 短值 = 188.0 mm（不变）；
  - 最大 = `20 + 120 + 64 + 64 = 268.0 mm`，仍低于共享表宽预算 `MAX_WIDTH = 400.0 mm`，因此不会触发 `drawing.tables.width`。
- 单元格/表头文本仍写在列左边界 `+ 1.2 mm`（`PAD`）；`DATE` 列宽增长时，`APPROVED` 表头与单元格的 x 起点随之前移（实际向右移动），测试已钉住。

### 测试（`crates/cad-app/tests/drawing_revisions.rs`）

- `revision_table_writes_rows_replaces_its_own_band_and_undo_keeps_the_rows`：增补 2 列宽 `[20, 120]` 与竖直网格 x `[10, 30, 150]` 断言；其余重跑/撤销断言不变。
- `revision_table_with_details_writes_four_columns_and_empty_cells`：保持（短详情、空单元格、重跑、撤销）。
- `revision_table_short_details_keep_the_fixed_column_widths`：短值 4 列为 `[20, 120, 24, 24]`；表头/单元格 x 位置。
- `revision_table_a_long_date_widens_only_the_date_column`：24 字符日期 → `[20, 120, 52.4, 24]`；`APPROVED` 列 x 起点 = `origin + 20 + 120 + date_width`；文本 x 断言。
- `revision_table_a_long_approver_widens_only_the_approved_column`：24 字符批准人 → `[20, 120, 24, 52.4]`。
- `revision_table_long_date_and_approver_widen_both_columns_and_rerun_and_undo_keep_them`：两列都长；重跑替换不重复；撤销恢复首张表（宽不变、原点回 10）。
- `revision_table_clamps_long_detail_columns_at_64_mm`：29 字符 62.9 mm；30 字符 clamp 64；32 字符两列 clamp 64；单元格原文不截断；总右边界 `10 + 268`。

## B. `DRAWSMARTDIM` 支持选中的可见模型 `CIRCLE` → 直径标注

### 选择与视图前置条件（沿用旧规则）

- 活动空间必须是 `SpaceId::Paper(layout)`（否则 `drawing.no_sheet`）；布局必须有受支持的投影视图（否则 `drawing.no_view`）。
- 选择恰好 1 条（`drawsmartdim.selection_required` / `drawsmartdim.one_entity`），属于当前文档（`drawsmartdim.foreign_document`），无 `instance`/`sub_element`（`drawsmartdim.not_addressable`），行存在（`drawsmartdim.missing`），位于模型空间（`drawsmartdim.not_model`）。
- 图层必须可见且不在该视图的冻结覆盖里（否则 `drawsmartdim.not_in_view`）。
- 几何只接受 `SemanticGeometry::Line` 或 `SemanticGeometry::Circle`；其它（包括 `ARC`）仍按 `drawsmartdim.not_line` 拒绝，消息更新为：
  `DRAWSMARTDIM dimensions a LINE or CIRCLE; arcs and other geometry are not implemented`。
  旧测试中用 `CIRCLE` 断言 `not_line` 的用例已改为用 `ARC` 断言。

### 圆平面校验

- 当前受支持视图的 `model_to_paper` 由 `cad-representation::layout::viewport_transform` 保证是轴对齐、均匀缩放、无旋转/无倾斜的平面映射（视图平面即模型 XY 平面），因此圆必须位于（或平行于）模型 XY 平面：
  - 设 `n = |normal|`，要求 `n` 有限且 `> 1e-12`，且 `|normal.x / n| <= 1e-9`、`|normal.y / n| <= 1e-9`（法向平行于 ±Z）；
  - 否则拒绝 `drawsmartdim.not_in_view`，消息 `the selected CIRCLE does not face the active view`。
- 该拒绝码与“图层隐藏/冻结”共用 `drawsmartdim.not_in_view`（通过消息区分）。

### 退化与投影

- 圆心坐标须有限；`radius` 须有限且 `> 1e-9`；`diameter = 2 × radius` 须有限且 `> 0`；否则 `drawsmartdim.degenerate`（消息分别说明非有限圆心 / 零或非有限半径 / 非有限直径）。
- `paper_center = viewport.model_to_paper(center)`；若 `paper_center` 不在 `viewport.paper_bounds()` 内（容差 1e-9）→ `drawsmartdim.outside_view`，消息 `the selected CIRCLE centre does not project inside the active view`。
  - **只要求圆心在视图内**；投影圆可以局部超出视图边界（与圆无法逐点检查一致，已在代码与测试中固定该语义）。
- `paper_radius` 由 `viewport.model_to_paper(center + (radius, 0, 0))` 与 `paper_center` 的纸面距离得到（不直接读取缩放系数）；若投影半径非有限或 `<= 1e-9` → `drawsmartdim.degenerate`。

### 纸面输出（与线性尺寸同一注释带）

- 直径文本：`format!("Ø{diameter:.2}", diameter = 2 × radius)`（U+00D8），数值为模型直径，例如半径 20 → `Ø40.00`。
- 文本沿用 `drawing_title::paper_text`：字高 3.5 mm、样式 0、layer 0、`TextAlignH::Left` / `TextAlignV::Bottom`、`draw_order = 100 + entities.len()`（引线后为 101）。
- 引线：一条纸面 `LINE`（`line_entity`，layer 0，`draw_order` 100），从投影圆周右上 45° 点
  `rim = center_paper + (paper_radius × √½, paper_radius × √½)`
  到文本锚点
  `anchor = rim + (4.0, 4.0)`（即 `center + (paper_radius × √½ + 4, paper_radius × √½ + 4)`）。
- 文本插入点为引线终点 `anchor`；`outcome.objects` 含 2 个新对象（引线 LINE + TEXT），引线与文本同一事务、一步撤销（撤销同时移除两者）。
- 诊断沿用既有 code `drawing.smart_dimension`（未新增/改稳定 code）；圆分支消息含 `measured diameter {diameter:.2} model units`，并声明 `arc and angular smart dimensions are NOT IMPLEMENTED`。LINE 分支消息同步改为 `arc and angular ... NOT IMPLEMENTED`（不再声称圆直径未实现）。

### 测试（`crates/cad-app/src/tests/drawing/smart_dim.rs`）

- `smart_dim_writes_a_linear_dimension_for_the_selected_line_and_undoes`：既有 LINE 用例保持不变。
- `smart_dim_writes_a_diameter_dimension_for_the_selected_circle_and_undoes`：XY 平面圆 center(60,35) r=20 → TEXT `Ø40.00`、位置 = 引线终点、引线端点（圆周 45° 点 → 锚点）、字高 3.5、layer 0、draw_order 100/101、`outcome.objects.len() == 2`、诊断含 `diameter 40.00`、一步撤销后实体数恢复且文本消失。
- `smart_dim_refuses_a_circle_off_the_view_plane`：normal X → `drawsmartdim.not_in_view`。
- `smart_dim_refuses_a_degenerate_circle`：radius 0 / NaN / Infinity → `drawsmartdim.degenerate`。
- `smart_dim_refuses_a_circle_on_a_hidden_or_frozen_layer`：全局隐藏图层 + `LAYVPI` 冻结当前视口图层 → `drawsmartdim.not_in_view`。
- `smart_dim_refuses_a_circle_whose_centre_is_outside_the_view`：手工 layout 视口（clip 0..100，`model_to_paper=identity`），圆心 (200,200) 投影出界 → `drawsmartdim.outside_view`。
- `smart_dim_keeps_the_selection_addressability_refusals`：多选 → `one_entity`；`sub_element` / 非空 `instance` → `not_addressable`；外文档 → `foreign_document`。
- `smart_dim_refuses_without_a_selection_and_for_other_geometry`：无选择 → `selection_required`；`ARC` → `not_line`（替换旧的 CIRCLE 拒绝断言）。

### i18n

- `crates/cad-ui-core/i18n/en.json` 与 `zh-CN.json` 的 `drawing.item.smart_dimension.hint` 成对更新：说明可选模型 LINE 或 CIRCLE，直线 → 线性尺寸、视图 XY 平面圆 → 直径尺寸（引线 + Ø 文本），圆弧/角度仍不可用。两文件键集未增减。
- `apps/desktop-ui/test/ui-copy-clean-batch4.test.ts` 中钉住该 hint 旧文案（“只支持 LINE”“Only LINE is supported”“半径/radius”）的断言已同步为新事实：LINE/CIRCLE、直径尺寸/diameter dimension、引线与 Ø 值文本、圆弧与角度仍不可用（不放宽断言）。

## 未修改 / 未覆盖

- 未新增/修改 `CommandId`、`CommandPayload`、任何 `.ymodel` schema/minor 或生产 TS/TSX 代码；仅同步 `apps/desktop-ui/test/ui-copy-clean-batch4.test.ts` 的既有 i18n 文案断言（见上）；未改依赖/patch。
- 未修改 `docs/compatibility.md` / `AGENTS.md`：其中仍有旧描述（修订表 `20/120/24/24`、`DRAWSMARTDIM` 仅 LINE）；本轮按约束只写本验证文档，是否同步由主控决定。
- `docs/compatibility.md` 等文档中旧句不是本分支行为的事实来源；以源码与上述测试为准。

## 主控验证命令（全部 NOT RUN）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r107-drawpolish

# A. 修订表列宽测试
cargo test -p cad-app --test drawing_revisions --locked

# B. DRAWSMARTDIM 用例（模块内测试）
cargo test -p cad-app --lib smart_dim --locked

# 格式 / 静态检查
cargo fmt --all -- --check
cargo clippy -p cad-app --all-targets --locked -- -D warnings

# 文件大小与 i18n 契约
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py

# 前端 i18n 文案断言（不涉及构建，仅 node test）
(cd apps/desktop-ui && node --test test/ui-copy-clean-batch4.test.ts)
```

以上命令在本轮均 **NOT RUN**；本轮只运行过 `rustfmt --edition 2021`（语法解析与格式化，未编译/未运行测试）以及对两份 i18n JSON 的 `json.load` 可解析性检查。

## 风险点

1. `docs/compatibility.md` 仍有旧修订表列宽与 `DRAWSMARTDIM` 仅 LINE 的描述（本 lane 未改文档索引，见上）。
2. 圆平面校验依赖当前布局渲染器只支持轴对齐均匀缩放视图（`viewport_transform` 已拒绝旋转/扭转/非均匀）；若未来支持旋转视图，本校验与直径文本锚点约定需要重新评估。
3. 表格列宽 clamp 64 mm 时不截断文本：30–32 字节 ASCII 详情或对应宽度非 ASCII 详情可能越过列右边线（已文档化，测试固定 32 字节原文保留）。
4. 纸面文本宽是声明估算（ASCII 0.6×字高，非 ASCII 1.0×字高），不是字体度量；真实字体渲染可能仍有差异。
5. 诊断 code 沿用既有 `drawing.smart_dimension`（未改为 `drawsmartdim.applied`）；若主控要求新 code，需要同步调整测试与消息断言。
