# R60 — `DIMJOGLINE` / `DIMBREAK` 有界真实实现（`.ymodel` minor 127）

日期：2027-01-01。范围：cad-domain / cad-db / cad-store-zip / cad-app /
cad-connector-acadrust / docs。工作树 `r60-dim-jog-break`，基于
`main` `2ac9a40e1`。**本 lane 按指令未运行任何 `cargo test`/`cargo check`/
`cargo clippy`/`npm`**：下列测试名是新增/修改的契约，全部为 **NOT RUN**；
仅执行了 `rustfmt`（改动文件）与 `python3 scripts/*` 静态门禁。

## 行为

### DIMJOGLINE（Work-only；`ADD <x> <y>` / `REMOVE`）

- 选择恰一个线性/对齐标注（沿用 `resolve_selected_dimensions`：重复/外文档/
  块成员/子元素/缺失/非标注分别按 `dimjogline.duplicate`/`not_addressable`/
  `target_missing`/`not_dimension` 拒绝）。其它标注类型按
  `dimjogline.unsupported_kind` 拒绝；导入的 picture 显示按
  `dimjogline.picture` 拒绝；两者均零写入。
- `ADD <x> <y>`：点投影到尺寸线（`Linear{rotation}` 或 aligned 的
  first→second 方向），投影参数落在两尺寸界线垂足之间才接受，否则
  `dimjogline.outside`；非有限坐标 `dimjogline.bad_position`。jog 记录
  `DimensionJog { position: 投影点, height }`，**高度 = 实体样式快照的
  `arrow_size`（`DIMASZ`），非有限或非正时声明回退 `1.0`**。
- 合成：尺寸线在 `[center - d*r, center + d*r]`（`r = min(height/2, span/4)`）
  处切开，并加入 3 段抬高折弯（两端竖斜段 + 顶部水平段，抬升 `height`）；
  尺寸线被抑制（DIMSD1/DIMSD2 全抑制）或过短无法放置时按
  `dimjogline.degenerate` 拒绝。**测量值与文字子图不变**（同一
  definition/style 走共享 `synthesize`，文字在装饰之后追加）。
- 单个 jog 记录：不同位置/高度的重复 `ADD` **覆盖**；完全相同 `ADD` 或
  `REMOVE` 时没有 jog → 具名 `dimjogline.unchanged`（无事务/不升修订）；
  `REMOVE` 清除记录。成功一条事务/一步撤销（`dimjogline.applied`）。
- 持久化：`cad:Dimension.jog` 稀疏键（无 jog 省略），`.ymodel` minor 127；
  严格解码 `{"position": {x,y,z}, "height": f64}`（缺键/多键/非正高度/
  非有限点拒绝），仅线性/对齐允许。
- 变换/重建：`MOVE`/`ROTATE`/`SCALE` 经 `DimensionGeometry::transformed`
  连位置与高度一起变换；`with_style` 保留；`rebuild_dimension`
  （DIMTEDIT/DIMEDIT/DIMOVERRIDE/DIMREASSOCIATE）、GRIP 拖定义点（不适用时
  按 `dimension_inconsistent` 拒绝整次拖拽）、MIRROR（反射记录）保留；
  STRETCH 定义点时**声明清空**装饰记录（拉伸后的定义为权威；MOVE/ROTATE/SCALE/MIRROR/GRIP 保留）。
- 导出：DXF/DWG 无 jog 记录，输出
  `export.dimension.jog_dropped` note 并在 conversion 行注明；生成的
  `*D` content block 仍写入已带折弯段的显示子图（视觉几何保留、语义记录
  重导入后丢失）。

### DIMBREAK（payload-free，Work-only）

- 选择：恰一个线性/对齐标注 + 0/多个交叉对象。0 个交叉对象＝官方移除形式：
  清除全部 break 记录（`dimbreak.removed`；原本无记录为
  `dimbreak.unchanged` 无事务）。选到 0/2+ 个标注 → `dimbreak.selection`；
  重复引用 `dimbreak.duplicate`；块成员/子元素/外文档
  `dimbreak.not_addressable`；缺失 `dimbreak.target_missing`。非线/对齐 →
  `dimbreak.unsupported_kind`；picture 显示 → `dimbreak.picture`。
- 交叉对象仅接受同文档、同空间（`dimbreak.space`）的 `LINE`/`POLYLINE`
  （含 bulge 圆弧段）/`ARC`/`CIRCLE`；其它类型（POINT/TEXT/另一标注等）→
  `dimbreak.unsupported_object`。不修改任何交叉对象。
- 目标线＝与共享合成一致的**已绘制**尺寸线（DIMSD1/2 的半段规则）与两条
  尺寸界线（DIMSE1/2 抑制、`ext_offset`/`ext_beyond` 起止）。在其 XY 投影
  （z 取目标线端点线性插值）上与交叉对象求交；交点参数限制在该绘制段内。
- 断口规则：**固定宽 `DIMBREAK_GAP_WIDTH = 1.0` 图纸单位**，以交点为中心
  沿目标线截取并钳制在绘制段内（退化/端点裁剪后长度 ≤1e-9 不记录）；已有
  同目标重叠断口被新断口**替换**，不相交旧断口保留；新断口区间先合并。
  一个断口记录 `DimensionBreak { target, start, end }`（世界端点，target =
  `dimension_line`/`extension_line_1`/`extension_line_2`）。
- 合成：显示子图中的每个 `Line` 若与断口线共线，减去开区间 `[start,end]`，
  尺寸线/尺寸界线真实断开；**测量值与文字子图不变**。
- 无任何交点 → `dimbreak.no_intersection` 零写入；合并结果与现有完全一致 →
  `dimbreak.unchanged` 无事务；成功一条事务/一步撤销
  （`dimbreak.applied` + 计数文案）。
- 持久化：`cad:Dimension.breaks` 稀疏键（空省略），`.ymodel` minor 127；
  严格数组解码（target token、start/end 点对象、缺键/多键/零长/未知 token
  拒绝；同目标重叠由模型校验拒绝）。
- 边界：**静态**——移动交叉对象不会自动重算断口（重跑 DIMBREAK 刷新）；
  移动/旋转/缩放标注本身会随 `transformed` 变换断口；文本/样式/覆盖/
  DIMREASSOCIATE/GRIP/MIRROR 保留，STRETCH 不适用时声明清空。
- 导出：DXF/DWG 无 break 记录，输出 `export.dimension.break_dropped` note
  并在 conversion 行注明；content block 保留已断开线段。

## 改动文件

- 域模型/合成：
  - `crates/cad-domain/src/dimension/dimension_decorations.rs`（新）：
    `DimensionJog`、`DimensionBreak`、`DimensionBreakTarget`、
    `DIMBREAK_GAP_WIDTH = 1.0`、校验（仅线性/对齐、有限、正高/正长、同目标
    断口不重叠）与显示装饰（jog 折弯、break 断口切分）。
  - `crates/cad-domain/src/dimension.rs` 导出与模块登记；
    `crates/cad-domain/src/lib.rs` 公共导出。
  - `crates/cad-domain/src/dimension/dimension_geometry.rs`：字段 `jog`/
    `breaks`、`jog()`/`breaks()`/`is_synthesized_display()`/
    `with_jog`/`with_breaks`/`with_line_decorations`、
    `synthesized_with_decorations`、`with_style`/`transformed` 保留并变换。
  - `crates/cad-domain/src/dimension/persist.rs`：`from_persisted` 末尾新增
    `jog, breaks` 两参数。
- 持久化：
  - `crates/cad-domain/src/ymodel/payload/dimension.rs`：顶层稀疏键 `jog`/
    `breaks` 编解码（无装饰不写键；present 严格校验）。
  - `crates/cad-domain/src/ymodel/descriptor/{schema_id.rs,classes.rs}`、
    `descriptor.rs`：`FieldKind::DimensionJog`/`DimensionBreaks` 及
    `cad:Dimension` 字段登记与穷举测试。
  - `crates/cad-domain/src/ymodel/format_minor.rs`：`FORMAT_MINOR = 127` 与
    文档段。
  - `crates/cad-db/src/snapshot/dimension_jog_break_tier.rs`（新）+
    `snapshot/mod.rs`：`has_dimension_line_decorations()`（payload 出现
    `jog` 或 `breaks` 键即计入，含 null/空数组）。
  - `crates/cad-store-zip/src/minor/format_minor_plain.rs`：
    `FORMAT_MINOR_DIMENSION_JOG_BREAK = 127`、链式断言、`document_minor`
    置顶判断；`minor.rs` 档位表/顶层测试/导出。
  - `crates/cad-store-zip/src/read/dimension_jog_break_gate.rs`（新）、
    `read.rs` 模块登记、`read/max_entry_bytes_gate.rs` 在 126 门前调用
    `reject_dimension_jog_break_below_minor`。
  - `crates/cad-store-zip/src/schema.rs`：新 `FieldKind` 拼写。
  - `crates/cad-store-zip/tests/dimension_jog_break_minor.rs`（新）；27 个
    既有 `*_minor.rs` 的 `FORMAT_MINOR` 断言 `126 → 127`（共 28 处）。
- 命令执行：
  - `crates/cad-app/src/app_drawing/dimension_edit/dim_jog_break.rs`（新，
    759 行）：`dim_jogline`/`dim_break` 实现、交叉求交（线段/圆/弧/bulge
    多段线）、断口合并与目标线推导、全部具名拒绝。
  - `crates/cad-app/src/app_drawing/dimension_edit/dim_text_edit.rs`：删除旧
    两个拒绝函数；`dimension_edit.rs` 登记新子模块并导出。
  - `crates/cad-app/src/app_drawing/drawing_create/drawing_command_set.rs`：
    派发传入 `session`。
  - `crates/cad-app/src/command_id/capabilities.rs`：`DimJogLine`/`DimBreak`
    加入 `requires_work_mode`（Viewer 拒绝）。
  - `crates/cad-app/src/app_drawing/dimension_edit/min_dimension_edit_extent.rs`
    `rebuild_dimension`、`grips/dimension.rs`、`app_drawing/mirror_curves.rs`、
    `app_drawing/stretch_vertices.rs`：装饰保留/反射/声明清空。
  - `crates/cad-app/src/command_id/dimension_edit.rs`、`dimension_edit.rs`：
    契约文档更新。
- 导出：`crates/cad-connector-acadrust/src/export/dimension.rs` 新增
  `export.dimension.jog_dropped`/`export.dimension.break_dropped` note 与
  conversion 行；`export/tests/dimension/fixture_bytes.rs` 追加断言测试。
- 文档：`docs/autocad-2026-command-coverage.md`（DIMJOGLINE/DIMBREAK 索引、
  编号行、汇总行）、`docs/compatibility.md`（标注批次说明与两行）、
  `docs/batch-dim-2026-11-07.md`（历史拒绝段加 R60 更新）、本文档。

## 新增/修改测试（全部 NOT RUN）

cad-domain：
- `crates/cad-domain/src/dimension_tests/jog_break.rs`：
  `a_jog_splits_the_dimension_line_and_keeps_measurement_and_text`、
  `a_break_gap_splits_the_line_and_overlaps_are_refused`、
  `non_linear_and_picture_dimensions_refuse_decorations`、
  `decorations_survive_a_style_rebuild_and_scale_with_the_transform`。
- `crates/cad-domain/src/ymodel/payload/tests/dimension_jog_break.rs`：
  `jog_and_breaks_round_trip_and_are_sparse_keys`、
  `absent_or_null_decoration_keys_decode_to_no_decorations`、
  `malformed_jog_and_break_records_are_refused`。

cad-store-zip：
- `crates/cad-store-zip/tests/dimension_jog_break_minor.rs`：
  `a_dimension_with_jog_or_breaks_is_minor_one_hundred_twenty_seven`、
  `a_dimension_without_decorations_keeps_the_lower_tier`、
  `a_lower_minor_archive_with_a_decoration_record_is_refused`、
  `a_lower_minor_archive_without_decorations_still_opens`。
- 既有 `dimension_text_format_minor.rs` / `dimension_assoc_minor.rs` 等 27 个
  文件的顶层 `FORMAT_MINOR` 断言改为 127。

cad-app：
- `crates/cad-app/src/tests/drawing/dimension_jog_break.rs`：
  `dimjogline_add_records_a_jog_and_keeps_measurement_and_text`、
  `dimjogline_add_overwrites_and_remove_clears_with_named_noops`、
  `dimjogline_refuses_non_linear_outside_positions_and_bad_inputs_by_name`、
  `dimjogline_works_on_an_aligned_dimension_and_the_jog_survives_a_move`、
  `dimbreak_records_a_gap_at_a_line_crossing_and_splits_the_dimension_line`、
  `dimbreak_covers_multiple_target_lines_and_multiple_crossing_types`、
  `dimbreak_with_only_the_dimension_removes_all_breaks_and_rejects_bad_inputs_by_name`、
  `dimbreak_replaces_an_overlapping_gap_and_keeps_disjoint_existing_gaps`、
  `dimjogline_and_dimbreak_are_work_only`、
  `the_jog_and_break_records_survive_a_snapshot_reopen_round_trip`。
- `dimension_edit_override.rs` 旧测试
  `dimjogline_and_dimbreak_name_the_missing_domain_field` 替换为
  `dimjogline_and_dimbreak_are_real_writes_with_named_refusals`。

connector：
- `crates/cad-connector-acadrust/src/export/tests/dimension/fixture_bytes.rs`：
  `jog_and_break_dimension_export_names_the_dropped_records`。

## 边界（全部为声明边界）

- 仅线性/对齐标注支持 jog/break；角度/半径/直径/坐标/弧长/折弯大半径按名拒绝。
- jog 符号是抬高的矩形折弯近似（3 段），非 AutoCAD 专有 jog 图形；无专属
  `DIMJOG`/`DIMBREAK` 样式字段，宽度固定 1.0、高度取 `DIMASZ`。
- break 是静态记录：交叉对象移动不自动更新；仅 MOVE/ROTATE/SCALE 标注会
  变换断口；STRETCH 清空装饰记录（声明规则）；GRIP 不适用时拒绝拖拽。
- 交点按 XY 平面计算（忽略标注法向的任意轴投影；z 取目标线端点插值）；
  平行/共线交叉线无唯一交点不记断口；尺寸线端点处断口被钳制。
- 不对标注实体或交叉对象做删除/裁剪；DXF/DWG 无 jog/break 语义记录，仅
  content block 保留绘制段并输出具名丢弃 note。
- 无交互提示/拾取；`DIMJOGLINE` 语法沿用既有 `ADD <x> <y>`（必须有坐标，
  不提供默认中点表单）；未改 command table / `ARGUMENT_COMMANDS` / 前端 grammar。
- 其它载体（Windows/macOS/Android/Web）运行时 **NOT VERIFIED**。

## 主控合并注意

1. **minor 127 冲突**：viewbase lane 也可能使用 127；本 lane 常量名
   `FORMAT_MINOR_DIMENSION_JOG_BREAK`。合并时以主控统一为准，需要同步：
   `cad-domain::ymodel::FORMAT_MINOR`、`cad-store-zip::minor` 顶层测试与
   const 链、`document_minor` 置顶顺序、27 个 `*_minor.rs` 的 127、以及
   `docs/compatibility.md` 档位描述。
2. **签名**：`DimensionGeometry::from_persisted` 末尾新增 `jog, breaks`；
   本 tree 已更新 6 个调用点（payload、3 个测试/sample、assoc 测试）。
3. **描述符**：新增 `FieldKind::DimensionJog`/`DimensionBreaks`；任何新增
   `FieldKind` 的 lane 需同时更新 `descriptor.rs` 的穷举 match/探针列表、
   `schema.rs` 拼写与 `texture_key.rs` 的缺省键例外（本 lane 已加 `jog`/
   `breaks` 例外）。
4. **Work-only**：`capabilities.rs` 的 `DimJogLine`/`DimBreak` 已加入
   `requires_work_mode`；任何断言这两个命令 Viewer-legal 的旧测试需同步。
5. **旧测试**：`dimjogline_and_dimbreak_name_the_missing_domain_field` 已
   替换；若其它 lane 持有同名旧断言需删除/改写。
6. **connector 报告**：新增 note code 为
   `export.dimension.jog_dropped`/`export.dimension.break_dropped`；
   `dimension_export_report_declares_its_shape` 若对 conversion 行计数敏感需
   检查（本 lane 未改该旧测试断言；正常无装饰标注仍写两条固定说明行
   `no jog line record`/`no break records`，conversion 行数较旧实现 +2）。
7. 未运行任何 Rust 编译/测试；合并后需实际跑下列命令验证：
   `cargo test -p cad-domain jog_break --locked`、
   `cargo test -p cad-store-zip dimension_jog_break_minor --locked`、
   `cargo test -p cad-app dimension_jog_break --locked`、
   `cargo test -p cad-app dimension_edit_override --locked`、
   `cargo test -p cad-connector-acadrust jog_and_break --locked`，
   以及 `cargo clippy`/`cargo fmt --check`/门禁脚本。
