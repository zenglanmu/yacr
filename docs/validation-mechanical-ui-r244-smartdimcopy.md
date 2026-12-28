# 机械设计域能力复刻第 244 轮 lane 记录（`smartdimcopy`，2026-12-28）

分支 `solidworks/r244-smartdimcopy`（基于 main `7b3916d24`，含前 243 轮全部工作）。
本文件是子智能体 lane 的实现与测试设计记录；**本轮 lane 未运行任何 cargo / npm / 门禁 / 截图命令，
所有验证均为 NOT RUN**，由主控在工作树运行后回填结果。

## 1. 目标与现状（读源码确认）

`DRAWSMARTDIM` 此前（r241 起）只接受 `SpaceId::Model` 上位于非复制模型层的 LINE/CIRCLE/ARC/ELLIPSE，
通过图纸第一个受支持 viewport 投影；`DRAWVIEW`/`SECTIONVIEW`/`DETAILVIEW` 写出的副本位于
`SpaceId::Model` 的 `VIEW_*`/`SECTION_*`/`DETAIL_*` 层，`is_model_source_layer` 返回 false，因此在
`layer_visible` 检查处被 `drawsmartdim.not_in_view` 拒绝（r241 加的规则）。本轮增加“副本选择”分支：
选中副本层整实体后，改用显示该副本层的 viewport 投影，并按副本几何的显示/投影后尺寸写尺寸。

### 读取到的事实

- `DRAWVIEW`（`app_drawing_view.rs`）：`VIEW_TOP` + `VIEW_<dir>`（或 STANDARD 的
  `VIEW_TOP`/`VIEW_FRONT`/`VIEW_RIGHT`），副本写 `SpaceId::Model`；每个 viewport 的
  `layer_overrides` 冻结除自己副本层外的所有已有层（其它视图副本显式冻结）。方向旋转
  `projection_rotation` 后压平深度，副本坐标即投影后二维坐标；viewport `model_to_paper` 基于
  副本包围盒 fit 到对应纸面带。
- `SECTIONVIEW`（`app_drawing_section.rs`）：`SECTION_<id>` 层写剖面矩形+剖面线（`SpaceId::Model`，
  模型坐标）；`viewports[1]` 的 `layer_overrides` 冻结所有已有层与 `CUTMARK_<id>`，未冻结的复制几何层
  只有 `SECTION_<id>`；父 viewport 冻结 `SECTION_<id>`。同层还含剖面线，均是该剖视显示的几何。
- `DETAILVIEW`（`app_drawing_detail.rs`）：`DETAIL_<id>` 层写裁剪副本 + 边界（`SpaceId::Model`，模型
  坐标）+ 纸面标签（layer 0/Paper）；新 detail viewport 冻结所有已有层与 `DETAILMARK_<id>`，未冻结的
  复制几何层只有 `DETAIL_<id>`；已有其它 viewport 冻结 `DETAIL_<id>`。
- `MAKEDRAWING`/`NEWSHEET` 默认 viewport 冻结所有既有 `VIEW_`/`SECTION_`/`DETAIL_`/`CUTMARK_`/
  `DETAILMARK_` 层。
- `app_drawing_detail_curves.rs`：`VIEW_COPY_LAYER_PREFIXES = ["VIEW_", "SECTION_", "DETAIL_",
  "DETAILMARK_", "CUTMARK_"]`（ASCII 大小写不敏感）；`is_model_source_layer` 对复制层返回 false。
- `normal_faces_view`：`DRAWVIEW` 副本 conic 的 normal 由 `project_conic` 规范化为 +Z，`SECTION_` 层
  只有 LINE；`DETAIL_` 层精确副本/边界的 CURVE normal 为 ±Z，均通过该检查。

## 2. 实现

### `crates/cad-app/src/app_drawing_items.rs`（841 行）

- 新增 `DIMENSION_COPY_LAYER_PREFIXES = ["VIEW_", "SECTION_", "DETAIL_"]` 与
  `is_dimension_copy_layer(name)`（ASCII 大小写不敏感前缀）。标记层 `DETAILMARK_`/`CUTMARK_` 不是副本
  几何层，不参与匹配。
- 新增 `copy_layer_viewport(drawing, layout_row, selected) -> Option<SupportedView>`：
  遍历 `layout_row.viewports`，仅 `ViewportState::Supported(transform)`；要求所选层在该 viewport 的
  `layer_overrides` 未冻结（缺省/false 视为未冻结，与 `first_supported_view` 的文档语义一致）；且该
  viewport 中**唯一**未冻结的复制几何层（`VIEW_*`/`SECTION_*`/`DETAIL_*`）恰为所选层；返回该 viewport
  的 transform 与 overrides。多未冻结复制层（歧义）或无匹配 → `None`。
- `draw_smart_dim` 单实体路径改为：
  1. 取 entity（`drawsmartdim.missing` 不变）。
  2. 若 entity 图层存在、名称匹配三个副本前缀且 `!is_model_source_layer`，尝试
     `copy_layer_viewport`；命中则使用其 viewport 并标记 `from_copy = true`；否则沿用
     `first_supported_view`（`drawing.no_view` 不变）。
  3. `!from_copy && entity.space != Model` → `drawsmartdim.not_model`（Paper 副本未命中保持原拒绝）。
  4. 几何类型检查不变（LINE/CIRCLE/ARC/ELLIPSE，否则 `drawsmartdim.not_line`）。
  5. 层可见性仍必须为 true；`from_copy` 时跳过模型源层校验，否则保持 `!is_model_source_layer` →
     `drawsmartdim.not_in_view`（r241 行为：Model 复制层未命中 not_in_view、Paper 非模型源 not_model）。
  6. `PlannedDim` 各分支不变：LINE 的 `distance` 取副本两端点距离（即副本长度/投影长度）、CIRCLE
     `diameter = 2*radius` 且 `paper_radius` 由副本圆经 viewport 映射、ARC 取副本 `radius` 与副本中点、
     ELLIPSE 走既有 `plan_ellipse_major_dimension` 取副本长轴直径；`inside` 用命中 viewport 的
     `paper_bounds`；写纸面尺寸、诊断消息、对象数、事务/撤销逻辑均未改。
  7. 两线角度路径 `draw_smart_angle_dim` 完全未改（仍要求两条模型 LINE；两条副本 LINE 落在既有
     `drawsmartdim.not_in_view`）。
- 模块/函数文档同步补副本选择规则。

> 值语义：模型实体选择仍是真实模型尺寸（第一视图 identity 投影，行为逐字不变）；副本选择取副本几何的
> 显示/投影后尺寸（LINE = 副本直线长度，CIRCLE = 2×副本半径，ARC = 副本半径，ELLIPSE = 2×副本长轴
> 半轴长）。副本坐标已经过 `DRAWVIEW` 投影旋转（或剖视/详视的视图坐标系），直接经所属 viewport
> `model_to_paper` 映射到纸面，因此不额外做方向旋转。

## 3. 文案与文档

- `crates/cad-ui-core/i18n/{zh-CN,en}.json` 的 `drawing.item.smart_dimension.hint` 末尾追加副本选择
  说明（可在活动图纸视图/剖视/详图中选中 `VIEW_`/`SECTION_`/`DETAIL_` 层的副本 LINE/CIRCLE/ARC/
  ELLIPSE，按显示该副本层的视口直接标注，数值取显示/投影后尺寸；两线夹角仍须两条模型 LINE）。
  原有子句逐字保留（`ui-copy-clean-batch4.test.ts` 的正则断言继续匹配），键数保持 11097。
- `AGENTS.md` DRAWSMARTDIM 句补充类型列举与副本选择规则/值语义/拒绝规则。
- 本文件（NOT RUN）。`docs/compatibility.md`/`docs/mechanical-command-target.md` 由主控写。
- 无新命令 ID/schema/minor/i18n 键/插件/依赖；无前端改动。

## 4. 测试（新增 `crates/cad-app/src/tests/drawing/smart_dim_copy.rs`，720 行，已注册 `tests/drawing/mod.rs`）

fixture：3D 模型 LINE `X(-50,-30,10)->(50,-30,10)`（100）、`Y(-50,-30,0)->(-50,30,0)`（60）、
`Z(0,0,0)->(0,0,20)`（20）；`MAKEDRAWING` 后 `DRAWVIEW FRONT`/`STANDARD`/`ISO`。辅助
`assert_success` 逐项断言对象数、revision +1、entity_count 增量、诊断 `drawing.smart_dimension` 与
`measured ...` 文本、所有写出实体落在指定 viewport 的 `paper_bounds` 内、副本行未改动、Undo 后
entity_count 恢复。

| 测试 | 覆盖 |
|---|---|
| `front_copy_line_is_measured_by_the_front_view_copy_length` | `VIEW_FRONT` 副本 X 线（100）→ 4 objects、文本 `100.00`、`measured 100.00`、右带 viewport[1]、事务/撤销 |
| `front_copy_z_line_uses_the_front_viewport` | `VIEW_FRONT` 副本 Z 线 → `20.00`、viewport[1] |
| `top_copy_line_uses_the_first_viewport` | `VIEW_TOP` 副本 X 线 → `100.00`、viewport[0] 左带 |
| `standard_right_copy_line_uses_the_third_viewport` | `STANDARD` 的 `VIEW_RIGHT` 副本 Y 线 → `60.00`、viewport[2] |
| `front_copy_circle_and_arc_report_the_copy_geometry` | FRONT 下 XZ 圆（normal +Y）副本 `VIEW_FRONT` CIRCLE r10 → `Ø20.00`、2 objects、`diameter 20.00`；XZ 圆弧 → `R5.00`、`radius 5.00`；均 viewport[1] |
| `iso_copy_ellipse_uses_its_major_axis_and_line_its_projected_length` | ISO 下 XY 圆副本为 `VIEW_ISO` ELLIPSE，先断言副本长半轴 10，再标注 `Ø20.00`、`major diameter 20.00`；ISO 下 X 线副本长度 `100*sqrt(2/3)` → 文本 `81.65`（显示值而非模型真值 100） |
| `hidden_or_unmapped_copy_layers_keep_the_existing_refusals` | `-LAYER OFF VIEW_FRONT`（`DashLayerOps::Off`）后选副本 → `drawsmartdim.not_in_view` 零写入；手工 `VIEW_CUSTOM` 层（Model，无匹配 viewport）→ `drawsmartdim.not_in_view` 零写入 |
| `paper_rows_and_two_copy_lines_keep_the_existing_refusals` | 普通 Paper 行 → `drawsmartdim.not_model` 零写入；两条 `VIEW_FRONT` 副本 LINE 走既有角度路径 → `drawsmartdim.not_in_view` 零写入 |
| `section_copy_line_uses_the_section_viewport` | `SECTIONVIEW` 后选 `SECTION_<id>` 轮廓水平线（长 100）→ `100.00`、4 objects、viewport[1] |
| `detail_copy_line_uses_the_detail_viewport` | `DETAILVIEW` 后选 `DETAIL_<id>` 副本线 `(70,35)-(80,35)`（长 10）→ `10.00`、4 objects、viewport[1] |

旧测试未改：`smart_dim.rs`（模型单实体）、`smart_dim_angle.rs`（两线模型角度/并行、paper row 拒绝）、
`smart_dim_ellipse.rs`、`smart_dim_parallel.rs`、`model_items*.rs`、`view_*.rs` 均保持原断言；
i18n 的精确 hint 断言是正则且原句保留，未修改任何旧断言。

## 5. 主控验证命令（NOT RUN，待主控运行）

```bash
cargo test -p cad-app --lib smart_dim --locked
cargo test -p cad-app --lib model_items --locked
cargo test -p cad-app --lib drawing --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-architecture.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

## 6. 风险点 / 证据边界

- 本轮 lane **NOT RUN**：全部断言、坐标、文本与对象数均按源码公式手工推导，需主控实际运行确认。
- 支持范围：副本几何层前缀 `VIEW_`/`SECTION_`/`DETAIL_`（大小写不敏感）；`DETAILMARK_`/`CUTMARK_`
  等标记层不参与匹配。`SECTION_<id>` 层同时含剖面线、`DETAIL_<id>` 层同时含边界/裁剪副本：选中其中任何
  LINE/CIRCLE/ARC/ELLIPSE 都按该视图 viewport 映射并测量其自身显示尺寸（实现上它们都是该视图显示的
  几何；若产品希望只允许“模型投影副本”而非边界/剖面线，需要后续按实体来源再区分）。
- viewport 匹配是“该层是唯一未冻结复制几何层”。若用户在 `DRAWVIEW` 之后新建手工 `VIEW_*` 层（新层
  不在已有 viewport 的 `layer_overrides` 中，因此未冻结），该 viewport 出现两个未冻结复制层 → 歧义，
  选该视图副本会被拒绝（保守，按需求规则）。默认 `MAKEDRAWING` 冻结既有复制层，手工 `VIEW_CUSTOM`
  实体仍 `not_in_view`。
- 副本层隐藏（`layer.visible == false`）即使 viewport 匹配也拒绝 `drawsmartdim.not_in_view`；副本层
  viewport 冻结但图层表可见（未命中）同样按既有规则的 `not_in_view`（Model）/`not_model`（Paper）。
- 两线角度路径未扩展：两条副本 LINE 仍 `not_in_view`；两线模型路径不变。
- 值语义差异：副本 LINE 取显示投影长度（ISO 下为投影缩短值，如 `81.65`），副本圆/弧/椭圆取副本
  几何的半径/长轴；模型实体仍取真实尺寸。
- 行数：`app_drawing_items.rs` 841、`smart_dim_copy.rs` 720（均 ≤1000）；`app_drawing_items_model.rs`
  685 行仅更新模块注释；未触碰 998/999/989/992/954/859 边缘文件；无渲染/像素/真实 GPU 证据。

## 主控验证修正（2026-12-29）

- `app_drawing_items.rs`：副本视图选择 `SupportedView` tuple 未解构 → 两个分支均 `(transform, _)` 取 `Box<ViewportTransform>`；`cargo fmt --all`。
- 新测试 `smart_dim_copy.rs` `select_many()` `.collect()` 类型推断 → `.collect::<Vec<_>>()`。
- 旧 r241 测试 `model_items_after_view.rs::..._keep_hidden_and_copy_layers_excluded` 最后一段原断言 `VIEW_TOP` 副本 LINE 被 `DRAWSMARTDIM` 拒绝（`drawsmartdim.not_in_view`）→ 按本轮新能力改为成功（4 objects，诊断 `measured 100.00`）；该测试的 `DRAWMODELITEMS` 隐藏层/复制层排除与隐藏层 `DRAWSMARTDIM` 拒绝断言保留。
- 主控验证：`cad-app --lib smart_dim` 52 passed、`--lib model_items` 36、`--lib drawing` 2767、`cad-app --lib` 5433 / 3 ignored、`cad-ui-core --lib` 1612 / 1 ignored、10-crate clippy、fmt、`npm test` 6761、门禁（i18n 11097、file-size 7492、architecture 42）通过。
