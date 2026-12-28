# 机械设计域能力复刻第 247 轮 lane 记录（`centercopy`，2026-12-28）

分支 `solidworks/r247-centercopy`（基于 main `da3a5efd2`，含前 246 轮全部工作）。
本文件是子智能体 lane 的实现与测试设计记录；**本轮 lane 未运行任何 cargo / npm / 门禁 / 截图命令，
所有验证均为 NOT RUN**，由主控在工作树运行后回填结果。

## 1. 目标与现状（读源码确认）

r242/r244 已让 `DRAWSMARTDIM` 在选中 `VIEW_*`/`SECTION_*`/`DETAIL_*` 副本层整实体时通过
`copy_layer_viewport` 找到显示该副本层的唯一受支持 viewport 并测量副本显示几何；但 `CENTERMARK`/
`CENTERLINE` 的图纸分支（`paper_center.rs`）仍只接受 `SpaceId::Paper(layout)` 上的纸面实体：
`require_paper_selection` 逐实体要求 `entity.space == SpaceId::Paper(layout)`，否则
`centermark.paper_space`/`centerline.paper_space`。副本实体位于 `SpaceId::Model`（`DRAWVIEW`/
`SECTIONVIEW`/`DETAILVIEW` 写出），因此在图纸上选中副本会被 `paper_space` 拒绝。

本轮让当前选择恰为**同一活动图纸、同一可见复制视图层**上的整实体副本（`SpaceId::Model`）且该层是
某受支持 viewport 的唯一未冻结复制几何层时，先用该 viewport 的 `model_to_paper` 映射到纸面，再按既有
纸面规则写标注（layer 0、`SpaceId::Paper(layout)`、`draw_order = 805`、z = 0、一个事务/一步撤销）。
纸面实体选择路径逐字不变；模型空间、普通纸面（与副本混合）、不同副本层、隐藏或未映射/歧义副本层仍按
既有 `centermark.paper_space`/`centerline.paper_space` 拒绝零写入。无新命令 ID/参数/schema/minor/
i18n 键/插件/依赖。

### 读取到的事实

- `paper_center.rs`（原 286 行）：`PAPER_CENTER_ORDER = 805`；`require_paper_selection` 逐实体比对
  `SpaceId::Paper(layout)`；`require_paper_sheet` 要求 layout 与 layer 0 存在；`paper_point` 压平 z=0；
  `paper_center_mark` 的 CIRCLE/ARC → center/radius、degenerate 校验、`arm`（None=0.10×radius、
  `Absolute` 直接、`Factor`×radius）、invalid_arm 校验、两条纸面 LINE；`paper_center_line` 要求恰 2 条
  LINE、`midway_parallel_line`、`extend_centerline`；`commit_paper_center_entities` 通过一次事务写
  layer 0/Paper(layout)/805/z=0 并记录 undo；诊断 `centermark.applied`/`centerline.applied`
  （消息由 `insert_similarity_tolerance.rs` 的共享函数生成）。
- `insert_similarity_tolerance.rs`：仅当 `session.active_space` 为 `SpaceId::Paper(layout)` 时调用
  `paper_center_mark`/`paper_center_line`；模型空间分支不变（`require_model_space=true`）。
- `app_drawing_items.rs`（900 行）：`is_dimension_copy_layer(name)`（`VIEW_`/`SECTION_`/`DETAIL_`
  前缀，ASCII 大小写不敏感）与 `copy_layer_viewport(drawing, layout_row, selected) -> Option<SupportedView>`
  （selected 在 viewport 的 `layer_overrides` 中未冻结；该 viewport 唯一未冻结的复制几何层 = selected；
  仅 `ViewportState::Supported`）均为模块私有，本轮改为 `pub(crate)` 供 paper_center 复用，行为不变。
- `app_drawing_detail_curves.rs`：`is_model_source_layer`（复制层前缀含 `DETAILMARK_`/`CUTMARK_` 时
  返回 false）。
- `DRAWVIEW`/`SECTIONVIEW`/`DETAILVIEW` 副本均写 `SpaceId::Model`；每个 viewport 只保留自己副本层
  未冻结（其余复制层冻结），`MAKEDRAWING` 冻结既有复制层。因此 `copy_layer_viewport` 对真实
  `VIEW_FRONT`/`VIEW_RIGHT`/`SECTION_*`/`DETAIL_*` 副本层返回对应 viewport。
- `ViewportTransform::model_to_paper` 为统一缩放 + 平移（z 不变）；纸面分支已有测试
  `paper_center_mark_line.rs`（600 行）覆盖纸面行为/错误码/撤销，未改任何断言。

## 2. 实现

### `crates/cad-app/src/app_extended_edit4/paper_center.rs`（365 行）

- 新增 `copy_selection_view(drawing, layout, entities) -> Option<SupportedView>`：
  1. `entities` 非空（`resolve_direct` 已拒绝空选）；
  2. 所有实体 `space == SpaceId::Model` 且 `layer` 相同（纸面实体、模型+纸面/副本混合、不同层 → `None`）；
  3. 该层存在且 `layer.visible == true`，名称匹配 `is_dimension_copy_layer`，且
     `!is_model_source_layer(drawing, layer)`；
  4. `layout_row = drawing.layout(layout)?`，调用复用的 `copy_layer_viewport(drawing, layout_row, layer)`。
  `None` 时调用方保留原 `require_paper_selection`（`centermark.paper_space`/`centerline.paper_space`）。
- `paper_center_mark`：先 `copy_selection_view`；命中则跳过 `require_paper_selection`。逐实体仍先匹配
  CIRCLE/ARC（否则 `centermark.unsupported` 同码同文案）、校验模型 radius 有限且 > 0（否则
  `centermark.degenerate` 同文案）。命中副本时：
  - `paper_center = paper_point(viewport.model_to_paper(center))`（z 置 0）；
  - `edge = viewport.model_to_paper(Point3 { x: center.x + radius, y: center.y, z: center.z })`；
  - `paper_radius = hypot(edge.x - paper_center.x, edge.y - paper_center.y)`；非有限/≤0 →
    `centermark.degenerate`；
  - `arm` 规则用 `paper_radius`：`None` → `paper_radius * 0.10`；`Absolute(value)` → value（纸面 mm）；
    `Factor(factor)` → `paper_radius * factor`；非法 → `centermark.invalid_arm`；
  - 生成与纸面分支相同的两条纸面 LINE（`center ± arm` 水平/垂直，z = 0）。多选同层副本圆/弧各写 2 条。
  纸面分支（`copy_view` 为 `None`）的坐标/arm/错误码/消息逐字不变。
- `paper_center_line`：先 `copy_selection_view`；未命中保留原 `require_paper_selection`。随后保持
  “恰 2 个实体（否则 `centerline.selection`）→ 必须都是 LINE（否则 `centerline.unsupported` 同文案）”，
  命中副本时把两条副本 LINE 的四端点先 `viewport.model_to_paper` 再 `paper_point`（z=0）得到纸面线段
  `a`/`b`，再走既有 `midway_parallel_line(a, b)?` 与 `extend_centerline(&mut line, extension, gap)?`
  （`EXTENSION`/`GAP` 按纸面 mm，与纸面分支一致；nonparallel/collinear/no_overlap/degenerate 沿用既有
  `centerline.*` 码）。纸面分支逐字不变。
- 输出仍走既有 `commit_paper_center_entities`：一次事务、layer 0、`SpaceId::Paper(layout)`、
  `draw_order = 805`、z = 0、一步 undo；被选副本仍留在 `SpaceId::Model`，不修改模型/副本/图层/图层可见性。
- 诊断码与消息沿用既有 `centermark.applied`/`centerline.applied`（共享消息函数未改）。

> 选择中间拒绝的优先级（副本与纸面路径一致）：payload/空选/doc/instance/missing 由 `resolve_direct`
> 先报；不是有效的副本整选（模型/混合/不同层/隐藏/未映射/歧义）→ `*.paper_space`；副本层有效但实体数
> /几何类型/半径/arm/选项非法 → 既有 `*.selection`/`*.unsupported`/`*.degenerate`/`*.invalid_arm`/
> `*.invalid_option`（CENTERLINE 的 extension/gap 有限非负校验在 `center_line` 外层，先于分支）。

### `crates/cad-app/src/app_drawing_items.rs`（900 行，仅可见性）

- `fn is_dimension_copy_layer` → `pub(crate) fn`；
- `fn copy_layer_viewport` → `pub(crate) fn`。
  r242/r244/r246 调用与行为不变。

## 3. 文案与文档

- 无 i18n 键/文案变更；既有错误码与消息保持原样（纸面路径逐字保持）。
- `AGENTS.md` 的 `CENTERMARK`/`CENTERLINE` 句补充同一视图复制层（`VIEW_*`/`SECTION_*`/`DETAIL_*`）
  整实体副本选择、viewport 映射、纸面半径比例臂长与纸面 mm 的 `ARM`/`EXTENSION`/`GAP`、副本不动、
  以及拒绝规则。
- 本文件（NOT RUN）。`docs/compatibility.md`/`docs/mechanical-command-target.md` 由主控写。
- 无新命令 ID/参数/payload/schema/minor/i18n 键/插件/依赖；无前端改动。

## 4. 测试（新增 `crates/cad-app/src/tests/drawing/paper_center_copy.rs`，999 行，已注册 `tests/drawing/mod.rs`）

fixture 均基于 `MAKEDRAWING` + `DRAWVIEW FRONT`/`STANDARD` 的真实副本；期望纸面坐标通过
`drawing.layout(active).viewports[index]` 的 `viewport_transform` + `model_to_paper` 推导，与实现同源但
显式验证：纸面半径 = `hypot(model_to_paper(center + (radius,0,0)) - model_to_paper(center))`、臂长 =
纸面半径 × 0.10、中心线 = 纸面重叠中点线、`EXTENSION 5 GAP 2` 每端净增 3 纸面 mm。

| 测试 | 覆盖 |
|---|---|
| `centermark_on_front_copy_circle_writes_two_paper_lines_and_undoes_once` | XZ 平面模型圆 (normal +Y, center (10,20,3), r=10) → `VIEW_FRONT` 副本 CIRCLE；单选 → 2 个 paper LINE（layer 0、Paper(layout)、805、z=0）、端点 = 纸面 centre ± paper_radius×0.10、诊断 `centermark.applied` 默认消息、revision +1、undo_depth 1、entity_count +2、副本行 geometry/layer/space 不变、Undo 恢复；并断言视角缩放 ≠1 以证明臂长取纸面半径 |
| `centermark_on_copy_uses_the_paper_radius_for_arm_options_and_refuses_bad_arms` | 同 fixture：`ARM 5`（绝对纸面 mm，消息 "arm length 5 drawing units"）、`ARM 2x`（纸面半径×2，消息同现状）；`Absolute(0/NaN)`、`Factor(-0.5/inf)` → `centermark.invalid_arm` 且 revision/undo/entity_count 不变 |
| `centermark_on_two_same_layer_copy_circles_writes_four_paper_lines` | 同层两个副本圆（r=10、r=5）一次选择 → 4 条纸面 LINE、每圆 center±arm、revision +1、一步 undo |
| `centermark_copy_refusals_keep_the_existing_codes_and_write_nothing` | 普通模型圆 → `centermark.paper_space`（消息含 "entity 1 is not on sheet 1"）；`VIEW_FRONT` 副本 LINE → `centermark.unsupported`；纸面 CIRCLE + 副本 CIRCLE 混合（两种选择顺序）→ `centermark.paper_space`；`VIEW_FRONT` + `VIEW_TOP` 副本圆不同层 → `centermark.paper_space`；`-LAYER OFF VIEW_FRONT` 隐藏副本层 → `centermark.paper_space`；手工 `VIEW_CUSTOM` 无匹配 viewport → `centermark.paper_space`；全部零写入（revision/undo/entity_count 不变） |
| `centerline_on_front_copy_lines_writes_one_paper_line_and_undoes_once` | 两条平行模型 X 线 z=10/z=30（x 重叠 [20,100]）→ `VIEW_FRONT` 副本；两条同层副本 LINE → 1 个 paper LINE（layer 0/Paper/805/z=0）、端点 = 纸面 midway（默认 extension/gap 0）、诊断 `centerline.applied` 默认消息、revision +1、undo_depth 1、副本行不变、Undo 恢复 |
| `centerline_on_copy_uses_paper_mm_extension_and_gap` | 同 fixture：`EXTENSION 5 GAP 2` → 纸面两端各外扩净 3 mm（`paper_start.x-3` → `paper_end.x+3`）、消息 "extension 5 and gap 2"；非法 `extension/gap` → `centerline.invalid_option` 零写入 |
| `centerline_copy_refusals_keep_the_existing_codes_and_write_nothing` | 单个副本 LINE → `centerline.selection`；`VIEW_FRONT`+`VIEW_TOP` 副本 LINE → `centerline.paper_space`；模型 LINE + 副本 LINE → `centerline.paper_space`；隐藏 `VIEW_FRONT` → `centerline.paper_space`；同层副本 LINE + 副本圆 → `centerline.unsupported`；同层两条垂直副本 LINE → `centerline.not_parallel`；手工 `VIEW_CUSTOM` 两条副本 LINE（无匹配 viewport）→ `centerline.paper_space`；全部零写入 |
| `standard_right_copy_circle_uses_the_right_viewport_for_centermark` | `DRAWVIEW STANDARD` 的 `VIEW_RIGHT` 副本圆（YZ 平面圆 normal +X）用 viewport[2] 映射写 2 条 paper LINE、端点 = viewport[2] 纸面 centre ± 纸面半径×0.10、revision +1 |

旧测试未改：`paper_center_mark_line.rs`（600 行）全部断言保持；`smart_dim_copy.rs`/
`smart_dim_copy_angle.rs` 等未改动。`tests/drawing/mod.rs` 703→704 行（仅加 `mod paper_center_copy;`）。

## 5. 主控验证命令（NOT RUN，待主控运行）

```bash
cargo test -p cad-app --lib paper_center --locked
cargo test -p cad-app --lib smart_dim --locked
cargo test -p cad-app --lib drawing --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-architecture.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

## 6. 风险点 / 证据边界

- 本轮 lane **NOT RUN**：全部断言、坐标与对象数按源码公式手工推导，需主控实际运行确认；未运行
  `cargo fmt`（行宽/换行按 rustfmt 默认风格手工排布，主控需运行 fmt 并核对差异）。
- 分类边界：副本分支要求**所有**选中实体都在 `SpaceId::Model`、同一层、可见、层名匹配
  `VIEW_/SECTION_/DETAIL_` 前缀、非模型源层，且该层是某受支持 viewport 的唯一未冻结复制几何层。
  全部纸面实体永远走原纸面路径（即使其层名是 `VIEW_*`）；模型与纸面/副本混合、不同副本层、隐藏层、
  未映射/歧义层均回退 `require_paper_selection` → `*.paper_space`（零写入），不新增错误码。
- COPYTOLAYER 等命令若把副本行手工改到其它层/空间，分类按实际 `entity.space`/`entity.layer` 判定；
  纸面空间行仍按纸面坐标处理。
- 副本中心线的“投影”取副本几何（`DRAWVIEW`/`SECTIONVIEW`/`DETAILVIEW` 已投影压平）的
  `model_to_paper`，不额外做方向旋转（与 r244 一致）；副本空间（`VIEW_TOP` 为 identity）由 viewport
  选择决定。`SECTION_*`/`DETAIL_*` 层也按同一规则接受（层内含剖面线/边界等 LINE/CIRCLE/ARC）。
- 中心标记臂长在本轮副本分支按**纸面半径**比例计算（与任务要求一致）；原纸面分支仍按其纸面实体的
  半径（同一坐标空间）计算，逐字不变。
- 本次新测试 999 行（≤1000）；`paper_center.rs` 365 行、`app_drawing_items.rs` 900 行（仅可见性
  2 行变化）、`tests/drawing/mod.rs` 704 行；未触碰 998/999/989/992/954/859 边缘文件；无渲染/像素/
  真实 GPU 证据。

## 主控验证修正（2026-12-29）

- `paper_center.rs::copy_selection_view` 条件 `!is_model_source_layer` 反写（复制层被排除）→ 改为 `is_model_source_layer`（复制层判定为真才进入副本分支）；`cargo fmt --all`。
- 新测试 `paper_center_copy.rs`：`layout_of` 借用 `match &session.active_space`；三处 `undo_depth==1` 改为相对基线 `before_depth+1`/撤销后 `before_depth`（前置 MAKEDRAWING/DRAWVIEW 已产生撤销步）；文件 1026 行超限 → 删除空行后 957 行（`cargo fmt` 后），门禁 file-size 通过。
- 主控验证：`cad-app --lib paper_center` 17 passed、`--lib smart_dim` 57、`--lib drawing` 2780、`cad-app --lib` 5446 / 3 ignored、`cad-ui-core --lib` 1612 / 1 ignored、10-crate clippy、fmt、门禁（i18n 11097、file-size 7495、architecture 42）通过。
