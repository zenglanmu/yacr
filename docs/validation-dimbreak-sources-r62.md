# R62 — `DIMBREAK` 断口跟随交叉源（`.ymodel` minor 131）

日期：2027-01-01。范围：cad-domain / cad-db / cad-app / cad-store-zip / docs
（connector 仅导出说明文案，未改代码）。工作树 `r62-dimbreak-sources`，分支
`r62/dimbreak-sources`，基于 `main` `ccd0e0a53`。**本 lane 按并行轨道指令未运行
任何 `cargo test`/`cargo build`/`cargo check`/`cargo clippy`/`npm`**：下列测试名
是新增/修改的契约，全部为 **NOT RUN**；仅执行了 `rustfmt`（改动文件）与
`python3 scripts/check-file-size.py`、`check-file-naming.py`、
`check-architecture.py`（均通过）。

## 建模（cad-domain）

- `DimensionBreakSourceKind`：`line` / `polyline` / `circle` / `arc`（`token`/
  `from_token`/`of_geometry`）。
- `DimensionBreakSource { entity: EntityId, kind }`：`new` 拒绝零实体 id；
  `entity()`/`kind()`。
- `DimensionBreak` 新增可选 `sources: Vec<DimensionBreakSource>`（空＝静态断口）：
  - `DimensionBreak::new(target, start, end)` 不变，构造**静态**断口（旧 API 兼容）；
  - `with_sources(sources)` 严格校验：每断口 ≤
    `MAX_DIMENSION_BREAK_SOURCES = 16`、实体非零、同一断口不重复同一实体 id；
    存储时按实体 id 升序规范化；`sources()` / `is_static()`；
  - `transformed` 保留 `sources`（实体 id 是身份，不随几何变换）；
  - `with_breaks`/`with_style`/`with_line_decorations`/`synthesized` 原样保留
    `sources`；`synthesized`/`from_picture`/`transformed` 一致。
- `validate_line_decorations` 同时校验每个断口的来源列表（旧断口空来源照旧通过）。
- 纯几何下沉到 `cad-domain/src/dimension/dimension_break_geometry.rs`：
  - `break_gaps_for_crossings(dimension, &[(EntityId, &SemanticGeometry)])`：与
    R60 `DIMBREAK` **同一规则**（已绘制尺寸线/界线、XY 交点、固定宽 1.0 居中、
    钳制到绘制段、重叠区间合并、每目标线一个断口），合并后的断口记录全部贡献
    交叉实体（按实体 id 升序；同一源多目标各带该源；同一源多次交点合并后只列一次）；
  - `merge_breaks(existing, new)` / `compare_breaks` / `breaks_overlap`：R60 命令
    规则原样迁入（新断口覆盖同目标重叠旧断口、不相交旧断口保留、重复新断口折叠）；
  - `rebuild_dimension_breaks(dimension, post_sources: &BTreeMap<EntityId,
    Option<SemanticGeometry>>) -> BreakRebuild { breaks, changed }`：
    - 只处理带 `sources` 的断口；静态断口原样保留；全静态维度 `changed=false`；
    - 来源在批次后为 `None`（ERASE）或非 `LINE`/`POLYLINE`/`CIRCLE`/`ARC` 几何
      （不支持类型）或改写后不相交：该源不贡献断口（其旧断口移除）；
    - 其余来源按当前几何与当前已绘制线重算；计算断口按 `merge_breaks` 规则覆盖
      同目标重叠的静态断口；绘制线退化时保留旧断口（`changed=false`）。
- `cad-app` 的 `DIMBREAK` 改为调用 `break_gaps_for_crossings`，每个断口写入选中
  交叉对象 id 与几何种类；`dimbreak.no_intersection` 语义不变（无断口即拒绝）；
  仅选维度仍清空全部断口（含 sources）；`DIMJOGLINE` 未改。

## 自动重算（cad-db）

`crates/cad-db/src/drawing/dimension_rebind.rs::append_dimension_updates` 在既有
关联标注重建循环之后调用 `append_break_updates`（同一 `changes` 批次）：

- 触发：本批次中几何变化/插入/删除的实体 id（`touched`）命中某维度断口记录的
  来源实体；或维度本身被本批次改写（如维度与源一起 MOVE、DIMBREAK/DIMJOGLINE
  编辑）且带关联断口；
- 维度为**批次后**实体（源解析 `resolve` 批次内行优先）；源几何取批次后状态；
  基线维度按关联标注重建之后的批次视图；
- 用 `rebuild_dimension_breaks` 的结果调用 `with_breaks` 重新合成显示（jog 保留）；
  `changed=false` 或结果与当前实体相同时不写行、不升修订；
- 非批次维度追加 `(id, Some(amended))`（按 id 排序）；批次内维度在原条目上替换
  `Some(after)`，不产生重复 id；
- 维度自身层 `locked`/`frozen` → 跳过（与关联标注同规则；源所在层状态不影响）；
- 关联标注重建只作用于径向/直径/弧长/大半径族，断口只作用于线性/对齐族，两者
  不重叠；批次内 DIMBREAK/DIMJOGLINE 的重算与命令结果幂等（DIMBREAK 的选择
  交叉/移除全部均不产生额外改写）。

## 诊断（cad-app）

`app_drawing/dimension_rebind.rs::extend_outcome_diagnostics` 在断口列表变化时：

| 代码 | 触发 |
| --- | --- |
| `dimbreak.rebuilt` | 断口列表实际变化、非手动 `DIMBREAK`（outcome 无 `dimbreak.applied`/`dimbreak.removed`）；消息含重建后关联断口数（全部移除时为 0） |
| `dimbreak.source_lost` | 旧断口记录的来源实体在命令后被删除（如 ERASE） |
| `dimbreak.source_unsupported` | 该来源实体被改为 `LINE`/`POLYLINE`/`CIRCLE`/`ARC` 之外的几何 |
| `dimbreak.source_no_intersection` | 该来源实体被改写/移动后不再与已绘制线相交 |

来源丢失类诊断仅当该来源实体本身在本命令中被改变/删除；手动 `DIMBREAK` 移除
断口（`dimbreak.removed`）或维度移动导致不与**未变**源相交时不发 per-source
诊断（后者由 `dimbreak.rebuilt` 体现）。撤销/重做由既有 `append_undo_patches`
把维度补丁与源补丁并为一步（`RestoreStored` 回放不重跑钩子）。

## 持久化（`.ymodel` minor 131）

- `cad:Dimension.breaks[]` 行在 `target`/`start`/`end` 之后稀疏写
  `"sources": [{"entity": <entity id>, "kind": "<line|polyline|circle|arc>"}]`；
  静态断口不写 `sources`（旧行字节形状不变）。无新顶层字段/`FieldKind`；
  descriptor 仅更新文档注释。
- 严格解码：`sources` 必须是非空数组；每项恰有 `entity`/`kind` 两键；`entity`
  为 entity 家族且非零；同断口实体不重复；≤16 项；未知 kind/额外键拒绝。
  缺键或 `null` 解码为静态断口；空数组拒绝（写侧不产生）。
- `FORMAT_MINOR` 130 → **131**；新增
  `FORMAT_MINOR_DIMENSION_BREAK_SOURCES = 131` 与 compile-time 断言
  （`== FORMAT_MINOR_FIELD_OBJECT_REFS + 1`）；`document_minor` 首选
  `DocumentSnapshot::has_dimension_break_sources()`（扫描 element payload 中
  `cad:Dimension.breaks[]` 行是否含 `sources` 键，任何存在即 131）；
  读门 `read/dimension_break_sources_gate.rs` 在 `max_entry_bytes_gate` 最先调用
  （低于 131 且带 `sources` → `unsupported_minor`，消息含 `sources`/131）。
  静态断口文档仍写 127；更早 minor 档案照常可开。
- 28 个 `crates/cad-store-zip/tests/*_minor.rs` 的
  `assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 130)` 改为 131，以及
  `tests/archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs` 的
  顶层 minor 钉值与描述补 131。字段 object_refs 的 `minor_of(&bytes) == 130`
  断言**不改**（该特性仍写 130）。

## 导出/导入

- DXF/DWG 导出仍只记 `export.dimension.break_dropped` note；不写 `sources`，
  也不写 `ACAD_DIMASSOC`（note 文案追加“gap source links are not written …
  no ACAD_DIMASSOC”）。生成的 content block 仍保留已断开的显示线段。
- `.ymodel` 写/读保留 `sources`（131 档）；`DimensionGeometry::from_persisted`
  签名不变（`breaks: Vec<DimensionBreak>` 内含来源）。

## 新增/修改测试（全部 NOT RUN）

cad-domain（`crates/cad-domain/src/dimension_tests/jog_break.rs`）：
- `break_sources_are_validated_bounded_and_survive_transforms`
- `break_gaps_record_their_crossing_sources_and_merge_overlapping_intervals`
- `associative_break_gaps_are_rebuilt_from_post_edit_sources`

cad-domain payload（`crates/cad-domain/src/ymodel/payload/tests/dimension_jog_break.rs`）：
- `associative_break_sources_round_trip_and_static_rows_keep_the_pre_131_shape`
- `break_source_decoding_is_strict_and_a_source_less_row_is_static`

cad-app（`crates/cad-app/src/tests/drawing/dimension_break_sources.rs`）：
- `dimbreak_records_crossing_sources_and_a_moved_source_rebuilds_in_one_transaction`
- `erasing_a_crossing_source_removes_its_gaps_with_dimbreak_source_lost`
- `moving_a_source_off_the_lines_removes_its_gaps_and_keeps_the_others`
- `a_dimension_moved_with_its_source_keeps_the_gaps_at_the_transformed_crossing`
- `static_breaks_are_not_recomputed_when_a_crossing_moves`
- `dimbreak_with_only_the_dimension_clears_associative_and_static_breaks`
- `a_locked_dimension_layer_skips_the_automatic_break_rebuild`
- `a_grip_stretch_of_a_crossing_line_rebuilds_the_gap`

cad-store-zip（`crates/cad-store-zip/tests/dimension_break_sources_minor.rs`）：
- `a_dimension_break_with_sources_is_minor_one_hundred_thirty_one`
- `a_dimension_with_only_static_breaks_keeps_the_minor_127_tier`
- `a_lower_minor_archive_carrying_break_sources_is_refused`
- `a_lower_minor_archive_without_break_sources_still_opens`

既有 R60 契约（`dimension_jog_break`、`dimension_jog_break_minor`）与 R58 关联
标注契约（`dimension_assoc`、`dimension_assoc_minor`）未改语义；R60 的静态断口
测试仍通过（静态行不写 `sources`）。

**NOT RUN 清单**：`cargo test -p cad-domain jog_break --locked`、
`cargo test -p cad-store-zip dimension_break_sources_minor --locked`、
`cargo test -p cad-store-zip dimension_jog_break_minor --locked`、
`cargo test -p cad-app dimension_break_sources --locked`、
`cargo test -p cad-app dimension_jog_break --locked`、
`cargo test -p cad-app dimension_assoc --locked`、
`cargo test -p cad-connector-acadrust --locked`、`cargo clippy`、`cargo fmt --check`。
合并后必须实际运行上述命令并以真实结果为准。

## 主控合并注意

1. **minor 131**：本轮仅本 lane 使用 minor（另一 lane bedit 占 ARGUMENT）。合并时
   以 `FORMAT_MINOR = 131` 为准，需同步：`cad-domain/src/ymodel/format_minor.rs`、
   `cad-store-zip/src/minor/format_minor_plain.rs`（常量/编译断言/`document_minor`）、
   `minor.rs` 顶层测试与表行、28 个 `*_minor.rs` 钉值、archive 描述、读门与
   `max_entry_bytes_gate` 调用顺序（131 gate 在最前）。
2. **签名**：`DimensionGeometry::from_persisted` 不变；
   `DimensionGeometry::with_breaks`/`with_jog`/`with_line_decorations` 不变；
   `DimensionBreak` 结构新增私有 `sources`（公开构造 `new` 不变，行为＝静态断口）。
3. **描述符**：无新 `FieldKind`（新增的只是 `breaks` 行内可选键）；若其它 lane
   改动 `crates/cad-domain/src/ymodel/descriptor/*` 的 Dimension 字段表需保留
   `jog`/`breaks` 顺序与文档注释。
4. **命令表/i18n**：不改 `ARGUMENT_SELECTORS`/命令计数/i18n。
5. **connector 文案**：`export/dimension.rs` 的 break note 消息追加
   “gap source links are not written either (no ACAD_DIMASSOC)”；旧测试仅断言
   子串 `1 DIMBREAK gap record(s) dropped`，应仍通过；若有对完整 note 文案的
   新断言需同步。
6. **测试 fixture**：新 app 测试把维度放在层 `LayerId(5)` 上以隔离锁层；
   `LayerAttributes` 默认未锁。
