# acadrust 0.7.0 升级审计：新特性解锁与 connector 能力缺口（Round 53 / task-1）

> 范围：**只读审计**。本文件只记录静态源码/CHANGELOG 比对结论，不改代码与 Cargo 文件。
> 本轮所有构建/测试 **NOT RUN**（未运行 `cargo check/test/build`、`cargo update`、`npm`、`tsc`）。
> 审计时工作树已由并行升级 lane 改为 `acadrust 0.7.0`（见 §0），本文件按该基线描述；
> 文中的“已适配/已落地”指审计时 `git diff` 观察到的未提交改动，**不是运行通过证据**。

## 0. 审计基线

| 项 | 审计时状态 | 证据 |
|---|---|---|
| 依赖声明 | `acadrust = { version = "0.7.0", features = ["serde", "import", "arch"] }` | `Cargo.toml:112` |
| `Cargo.lock` | `acadrust 0.7.0`，checksum `1026488fb50e8c08052784dcfd193729d1321b894bd36ce5e90d7492d0ae2a9e` | `Cargo.lock:6-9` |
| 上游源码 | `/tmp/acadrust-0.7.0`（0.7.0 CHANGELOG 为 `CHANGELOG.md:1-589`） | 本地解压源码 |
| 旧版对照 | `~/.cargo/registry/src/rsproxy.cn-e3de039b2554c837/acadrust-0.6.9` | 本地 registry |
| 上游补丁 | 无；`docs/acadrust-patches.md` 仍为“无补丁”，符合 AGENTS.md 铁律 1 | `acadrust-patches.md` |
| 当前 `.ymodel` minor | `FORMAT_MINOR = 114`（审计时）；下文“需 minor”指新字段/新表写入档，具体号从 115 起由落地轮确定 | `crates/cad-domain/src/ymodel/format_minor.rs:598` |
| 并行升级 lane | 工作树中 `crates/cad-connector-acadrust/src` 已有未提交适配（`entity/extended.rs`、`entity/table/table_semantics.rs`、`entity/xclip.rs`、`mleader_style.rs`、`constraints*.rs`、测试等）；XCLIP 导入已改用 `inverted_clip` | `git status/diff`（审计时） |

审计方法：比对 0.6.9 与 0.7.0 的 `src/` 源码签名/字段/枚举变体，按 `docs/acadrust-upgrade-round43.md` §7
的 pending 矩阵逐项落到 `crates/cad-connector-acadrust/src` 当前实现。**所有“可落地”均为静态结论**，
以未来真实编译与契约测试为准。

## 1. 0.6.9 → 0.7.0 破坏性 API 变更及本仓受影响面

| # | 变更（上游证据） | 本仓受影响面（`crates/cad-connector-acadrust/src` 等） | 审计时状态 / 处置 |
|---|---|---|---|
| B1 | **Toolset 类改为 feature 门控，默认全关**：`aec/arch/mep/civil/mechanical/plant/map/raster`，`toolsets` 全开；关闭时其记录按未知实体/对象读取并原样写回（`src/classes/mod.rs`、`src/entities/extended_entity.rs:37-59`） | `entity/extended.rs:207,210,299,360-362` 使用 `ExtendedEntityData::{Arch,Aec}`、`classes::ToolsetEntity`、`classes::aec::arch::*`。**旧代码在 features 不带 `arch` 时不能编译**（`Arch` 变体消失） | **已适配**：`Cargo.toml` 已加 `arch` feature；`extended.rs` 已加 `Aec(_)` 臂并改用 `classes::aec::arch`。仅 `arch` 够用（`arch = ["aec"]`）；civil/mep 等本仓不消费，关闭后这些实体落 `EntityType::Unknown`（仍是显式未知/Opaque，无假成功） |
| B2 | **模块/类型重命名**：`classes::arch` → `classes::aec::arch`，`classes::civil` → `classes::aec::civil`，`classes::arch::mvblock` → `classes::aec::mvblock`；`ArchEntityData` → `ToolsetEntity`，`ArchObject` → `ToolsetObject`；`DxfWriter::omitted_architecture_records` → `omitted_aec_records`，`is_architecture_name` 删除；`ExtendedEntityData`/`ObjectType` 每个 toolset 一个新变体 | `entity/extended.rs` 代码已改；注释仍写 `ArchEntityData`（`extended.rs:285,289`）；`omitted_architecture_records`/`is_architecture_name` grep 0 处 | 代码已适配；注释待清理（低风险） |
| B3 | **大枚举载荷装箱**：`ObjectType::{Layout, PlotSettings, Material, Field, GeoData, TableStyle, MultiLeaderStyle, SpatialFilter, …}` 及 `ClassObjectData`/`AssociativeData`/`DynamicBlockData`/`SolidHistoryOperation` 部分变体改持 `Box` | 审计时静态 grep：装箱 `ObjectType::*` 变体在 connector 出现 **67 处**（Round 43 为 66）：`MultiLeaderStyle` 21、`Layout` 16、`TableStyle` 9、`TableContent` 5、`SpatialFilter` 5、`PlotSettings` 4、`Field` 4、`ObjectContextData` 1、`GeoData` 1、`BlockVisibilityParameter` 1；`AssociativeData::{ValueDependency,GeomDependency,ConstraintGroup}` **9 处** | 升级 lane 已改 `table_semantics.rs`（`TableStyle`/`TableContent` 加 `.as_ref()`）、`constraints*.rs`（`Box::new`）等；`SpatialFilter`/`ObjectType` 匹配处因 `&Box<T>` 自动解引用多数无需改。**必须由真实 `cargo check --all-targets --locked` 收口**（未运行） |
| B4 | **枚举新增变体**：`ProxyGraphicCommand`、`ProxyGraphicErrorReason`、`AuditIssueCode`、`RepairAction`、`AssociativeData`、`SolidHistoryOperation`、`ClassObjectData`；`ClassObjectData`（9 变体）、`DynamicBlockData`（20+）、`SolidHistoryOperation`（15）载荷装箱 | connector 对这些类型 grep 命中 **0**；仅 `ExtendedEntityData` 新变体（B1）需补臂 | 无直接编译面；穷尽匹配若未来引入需补臂 |
| B5 | **公开结构体新增字段**：`AppId`、`RasterImage`（`stored_class`）、`Table`/`TableRow`/`TableColumn`/`TableCell`（如 `empty_style_type`、`Table.break_data` 等）、`MText`（`frame_fill_properties`）、`AttributeEntity`/`AttributeDefinition`（`single_line_value: Option<String>`）、`Polyline2D`、`Polyline3D`、`PolygonMesh`、`Vertex2D`、`HeaderVariables`、`ReadStats`、`CompileOptions`、`Scene` | grep 未发现这些类型的结构体字面量：connector 用 `new(...)`/`Default::default()` 后逐字段赋值（如 `export/attribute.rs:106,166,292`、`primitives/polyline_semantics.rs:305`、`ReadStats::default()`）；`tests_display_table_extended/make_request.rs` 走构造器 | 编译风险低；`RasterImage.stored_class` 改变 GEOMAPIMAGE 的实体形状（见 §2 G） |
| B6 | **`TOLERANCE` 行为变更（破坏性）**：`Tolerance::new()` 的 `text_height`/`dimension_gap` 由 `0.18/0.09` 改为 `0`；R2000+ DWG 与 DXF 文件未存尺寸时两者为 0；`bounding_box` 用 0.18 虚高兜底 | `primitives/polyline_semantics.rs:249-292::tolerance_frame` 在 `text_height <= 0` 时回落 `2.5`。旧行为：R2000+ DWG 上游凭空造 `0.18`，connector 用它；新行为：变成 `2.5`（更偏离真值）。测试 `tests_display_mline_tolerance.rs:401` 构造 `Tolerance::new()` 未断言两字段 | **行为回归**：0.7.0 后 TOLERANCE 导入高度从 0.18 变 2.5。正确做法是按实体 DIMSTYLE（`DIMTXT*DIMSCALE`、`DIMGAP`，含 DSTYLE 覆盖）取尺寸；见 §2 C |
| B7 | **GDT 常量/辅助函数值修正（破坏性）**：`Tolerance::{position,perpendicularity,parallelism,concentricity,cylindricity,straightness,circularity,runout}_tolerance` 与 `gdt_symbols::{STRAIGHTNESS,CIRCULARITY,CYLINDRICITY,PARALLELISM,PERPENDICULARITY,ANGULARITY,POSITION,CONCENTRICITY,CIRCULAR_RUNOUT}`、`gdt_shapes` 全部改值；新增 `gdt_symbols::PROJECTED_TOLERANCE_ZONE` | connector 对 `gdt_symbols`/`gdt_shapes`/GDT 辅助构造 grep **0**；`cad-app/src/app_drawing/tolerance.rs:127` 只识别并拒绝 `{\Fgdt;…}` 记号（`tolerance.gdt_symbol`） | 无直接编译/行为影响；未来做 GDT 字体渲染时才会消费新常量（见 §2 T） |
| B8 | **`DimStyle::new()` 的 Standard 默认值改英制**（`dimdli 3.75→0.38`、`dimgap 0.625→0.09`、`dimexe 1.25→0.18`、`dimexo 0.625→0.0625`、`dimsah true→false`、`dimtad 1→0`、`dimtih/dimtoh false→true`、`dimdec 2→4`、`dimzin 8→0`、`dimaltd/dimalttd 3→2`、`dimtdec 2→4`、`dimtolj 0→1`、`dimtzin 8→0`、`dimpost "<>"→""`） | `export/dimension.rs:383::dimstyle_entry` 用 `DimStyle::new(name)` 后只写回部分字段；未覆盖字段的导出值会变。相关测试 `tests_dim_style_a1.rs`、`tests_dim_style_a2.rs`、`tests_dim_style_a3.rs`、`export/table` 快照 | **需复核**：DIMSTYLE 导出 golden/断言可能变化；不能顺手改，需在真实测试中核对 |
| B9 | **`Handle` 的 `Option` niche**：`Option<Handle>` 由 16 字节变 8 字节，`Handle::new(0x5C9D_E1B7_A3F2_468B)` 为 null；值为 `u64::MAX` 仍是合法值；值/顺序/Hash/Debug/serde 不变 | connector 用 `handle.value()` 转 `u64`/十六进制（如 `source_handle`），不依赖 `Option<Handle>` 布局 | 无实际影响（该魔数句柄几乎不可能出现） |
| B10 | **渲染/scene API**：`render` 拆出 `render-compile`；`Renderer`/`render_rgba` 需 `gpu` feature；`Fill::style`/`Stroke::style` 改 `Arc<Style>`；`EntityRef::insert_path` 改 `Arc<[Handle]>` | 本仓未启用 `render`/`gpu`/`export` feature；connector grep 无 `Fill`/`Stroke`/`EntityRef`/`CompileOptions` 使用 | 无影响 |
| B11 | **`ShxFont`/`ShxGlyph` 破坏**：字段改方法、`ShxGlyph<'a>` 借用视图、`ShxGlyph` 变 `Copy`；`ShxFontInfo.width`、`ShxStrokes.{start,stopped,forgiven}` 新字段；`ShxFont::strokes` 仅缺字形失败；删除 `ShxErrorReason::{GlyphTooLong,BadGlyphName}`、`MAX_GLYPH_BYTES` | connector grep 无 `acadrust::shx`；本仓 SHX 整形在 `crates/cad-representation/src/shx.rs`（自研，不依赖 acadrust） | 无影响；上游新公开 SHX 读取器见 §2 V（不消费，层次上也不属于 connector） |
| B12 | **行为变化/读写修复中的破坏点**（非签名）：`DwgReader` 对损坏 HANDLES 段报 `handles-damaged` 并计为 recovered（此前静默空图）；`DxfWriter` 不再丢弃外部应用对象（转 `ACAD_PROXY_OBJECT`）；`DimStyle::with_overrides`/`dim_style_in_effect` 新增；`DxfWriter::precision`、`ReadStats` 新计数等 | connector 读入口 `lib.rs` 检查 `read_with_stats`/`stream_completed`；无 acadrust 文档直通导出（导出从 yacr db 重建），故 DXF opaque 对象保留不影响本仓；损坏段变为错误需确认导入错误分类 | 需真实导入样本回归（损坏 HANDLES、外部对象 DXF）；本轮 **NOT RUN** |
| B13 | **`DwgReadOptions`**：字段与 0.6.9 相同（`max_mesh_faces`/`max_mesh_face_indices`/`max_decompressed_bytes`/`max_section_bytes`/`password`/`defer_solid_reference_point`/`skip_roundtrip_data` 已是 0.6.9 既有）；新增 `DwgReader::read_sharded_parallel` | `dwg_read_options()` 透传方式不变 | 无破坏；并行分片读为未消费新 API |

## 2. 新特性/修复矩阵（★ = 本仓此前 pending、0.7.0 已解锁）

图例：**已落地** = 工作树已接（静态）；**可落地** = 上游 API 已具备、本仓需改；**自动受益** = 无需改代码但行为/解析结果改善，需样本回归；
**未消费** = 本仓无对应模型，价值低或另有阻塞。

| 项 | 上游 0.7.0 API（路径/签名，均见 `/tmp/acadrust-0.7.0/src`） | 本仓现状与文件 | 落地判断（价值 / minor / 风险） |
|---|---|---|---|
| **A. ★ XCLIP 反转裁剪（读）** | `CadDocument::inverted_clip(&self, filter: Handle) -> Option<InvertedClip>`（`document/xclip.rs:195`；`InvertedClip { boundary: Vec<Vector2>, stored: Vec<Vector2> }`）；`set_inverted_clip(&mut self, filter: Handle, boundary: &[Vector2]) -> Option<()>`（`:213`）；`clear_inverted_clip(&mut self, filter: Handle)`（`:236`）；上游据 `ACAD_INVERTEDCLIP_ROUNDTRIP` / `_COMPARE` 两个 XRECORD 判反转 | `entity/xclip.rs`：旧版硬编码 `inside: true` 并报 `import.xclip_mode_unmodelled`；**工作树已改**：先 `acad.inverted_clip(filter_handle)`，Some 时用 `clip.boundary` 作 `BlockClip.vertices`，`inside=false`（见 `git diff entity/xclip.rs`）；未 Some 时仍回退 filter 边界 | **读已落地**。`entity/xclip.rs` 文档注明导出仍拒绝反转。需契约测试（合成含 roundtrip 记录的 DWG/DXF）；上游承认“块引用是否用同一记录是假设，无样本”，本仓测试只能证自洽，不能宣称 AutoCAD 样本验收 |
| **B. ★ XCLIP 反转裁剪（写）** | `CadDocument::set_inverted_clip(filter_handle, &boundary)`（在 SPATIAL_FILTER 的扩展字典里生成两条 `ACAD_INVERTEDCLIP_ROUNDTRIP*`） | `export/insert/write_clip.rs:23-30`：`!clip.inside` 直接 Err（`export.xclip_inverted_...` 具名拒绝）；`BlockClip` 已有 `inside` 字段（`cad-domain`） | **可落地、无需 minor**：`write_clip` 在 `clip.inside == false` 时先写常规 filter（boundary 用 `inverted.stored` 语义）再调 `set_inverted_clip(filter_handle, &drawn_boundary)`；风险：meet 上游“stored 是带 slit 的补集多边形”需要由 `boundary` 算出/理解其生成规则（读 `src/document/xclip.rs::set_inverted_clip` 源码），必须补 `export→import` 等式契约；尚无真实样本 |
| **C. ★ DSTYLE 实体级覆盖 + TOLERANCE/LEADER 尺寸** | `DimStyle::with_overrides(&self, xdata: &ExtendedData) -> Option<DimStyle>`（`tables/dimstyle.rs:365`，0.7.0 新增 DIMTXSTY 组 340 覆盖；组 3/4/341-347 也处理）；`CadDocument::dim_style_in_effect(&self, style: &DimStyle, xdata: &ExtendedData) -> DimStyle`（`document/dimension_block.rs:25`：应用 DSTYLE 并按 `dimtxsty_handle` 把 `dimtxsty` 解析成真实文字样式名） | 全 connector grep `DSTYLE`/`with_overrides`/`dim_style_in_effect` **0 处**；`dimension/imported_ext.rs:139::dim_style_values` 只按名字取 `acad.dim_styles.get(name)` 并用 `db_dim_style` 映射；实体 XDATA 字段是 `EntityCommon::extended_data`（`entities/mod.rs:498`）；`dimension/values.rs` 的 `DimensionStyleValues` 已是实体级快照 | **可落地、无 minor（若只改导入渲染快照）**：在维度实体导入时 `let style = acad.dim_style_in_effect(&table_style, &dim.base().common.extended_data);` → `db_dim_style` → `resolved`。价值高：DSTYLE 里的 DIMTXT/DIMGAP/DIMASZ/DIMLTYPE/箭头块/字符样式现在才生效。风险：含 DSTYLE 的图纸导入显示会变（golden 更新）；`ExtValue` 是 XDATA，不是本仓额外数据 |
| **C1. TOLERANCE 尺寸回落（0.7.0 行为回归修复）** | 同上（`Tolerance::text_height`/`dimension_gap` 0 时按样式 `DIMTXT*DIMSCALE`/`DIMGAP`）；`Tolerance::bounding_box` 用 0.18 兜底 | `primitives/polyline_semantics.rs:249::tolerance_frame` 现回落 2.5；`entity/convert/convert.rs` 调用它 | **必须随 0.7.0 同步**：把 TOLERANCE 实体按所属样式/DSTYLE 解析尺寸（`dimgap` 和 `text_height`），无法解析才回落（建议回退 0.18 并报 Partial，而非 2.5）；无 minor；风险：现有 tolerance 显示测试/`tests_display_mline_tolerance.rs` |
| **D. ★ LEADER 钩线与 DXF/DWG 顶点一致** | `Leader::hookline_start(&self, arrow_size: f64) -> Option<Vector3>`（`entities/leader.rs:346`，新）；`Leader::vertices` 在 DXF 也去掉 hook 起点（组 75=1）；`arrowhead_type` 不再当 hook 标志 | `dimension/convert/dimension_text.rs:297-340::leader_semantics`：只画 `l.vertices` 折线；`hookline_enabled` 时追加 `Partial("leader hookline is not drawn")` | **可落地、无 minor**：用 `hookline_start(arrow)` 追加钩线折线（箭头长度取 `DIMASZ*DIMSCALE` 的样式/DSTYLE 值，无则 0.18），并移除该 Partial 原因。风险：DXF 导入的多段线顶点数变化（旧测试/几何断言）；`Spline` 路径无钩线（上游规则） |
| **E. ★ 表格样式行文字角度 + 边框线型** | `RowCellStyle.rotation: f64`（rad，0.7.0 新，`objects/table_style.rs:343`；读取 R2010+ 单元格格式 “Text angle” 写入、写回）；`TableCellBorder.line_type: Handle`（0.7.0 新，`:253`；R2010+ grid format linetype 读写） | `entity/table/table_semantics.rs:343` 只取 `cell.rotation`（实体级 group 145）；`entity/table/grid_spacing.rs::row_style_snapshot` 不拷贝 `row.rotation`；`BorderView` 无 line_type，`table_semantics.rs:448` 明确声明“per-border line type is not modelled”；`export/table/table_style_record.rs::write_row_style` 不写 `target.rotation`/`line_type`；域模型 `TableRowStyle` 无 rotation、`TableBorder` 无 linetype（`crates/cad-domain/src/table_entity/{format.rs:244,similarity_tolerance.rs:65}`） | **部分可落地**：① 读：行级 `rotation` 作 cell 缺省旋转（值仍由 `cell.rotation` 优先）；② 数据保真：domain 加 `TableRowStyle.rotation` 与 `TableBorder.linetype`（或句柄映射名）才能导入/导出；**需 .ymodel minor**（新字段写入档）；③ 显示：行 rotation 可进几何（无 minor 之外成本）；边框线型仍无渲染 dash 源 → 出路仅数据往返，显示继续 Partial（不得写“已绘制”）。风险：`export/table/table_style_record.rs::table_style_matches` 需同步新字段；DXF 侧行 rotation 是否仅 R2010+ 写出需实测 |
| **F. ★ 表格自身流向与 R2010+ 表值** | `Table::own_flow_direction(&self) -> Option<i16>`（`entities/table.rs:2382`：先 `legacy_style_override.flow_direction`，再 `base_style` 的 FLOW_DIRECTION_BOTTOM_TO_TOP）；`Table::rows_flow_up(&self) -> bool`（`:2451`）；读取器把 R2010+ DWG 的 base cell style/行类型/文字高/无标题表头/块缩放等迁移到 DXF 与旧 DWG | `entity/table/grid_spacing.rs:133::table_style_snapshot` 的 direction 只看 `TableStyle.flow_direction`；`table_semantics.rs` 不调 `t.own_flow_direction()`；`TableStyleValues.direction` 已存在且显示按它排（`cad-domain/src/table_entity/display.rs:145`） | **可落地、无 minor**：direction 解析顺序改为 `t.own_flow_direction()`（若 Some）→ `TableStyle.flow_direction` → 默认 Down；这样 R2010+ 上流表不会画反。风险：R2010+ up-flow 表导入显示改变（现在才对）；`tests_table_export.rs`/`styled_table` 回归 |
| **G. ★ ATTDEF/ATTRIB 单行值 + 预 R2018 合并** | `AttributeDefinition.single_line_value: Option<String>`、`AttributeEntity.single_line_value: Option<String>`（新字段，serde default）；预 R2018 `<TAG>_001…` + `ACAD_MLATT` 合并时 `\P` 连接写入 `single_line_value`；DWG R2018 多行属性保留自身插入点；写出时组 1 写 single-line value（编辑后用去格式内容） | `entity/attribute_height.rs:261-290` 读 `mtext_flag`/`is_multiline`/`embedded_mtext`，用 `embedded_mtext.value` 或 `default_value`，**不读 `single_line_value`**；`export/attribute.rs:160-196,288-312` 以 `new(tag,prompt,value)` 写 multi-line + `embedded_mtext`，**不设 `single_line_value`**；`tests/attributes_multiline.rs` 只断言领域值往返 | **可落地、需 minor**：领域 `AttributeDefinition`/`AttributeValue`（或 flags 旁）新增可选 `single_line_value`，导入优先（有则存），导出写回；无 single_line_value 时 0.7.0 writer 会按去格式内容写组 1（旧测试对比领域值应仍过，但字节/golden 可能变）。价值：R14–R2016 多行属性、`%%C`/`Ø` 类单行值保真；风险：`tests/attributes_multiline.rs`、导出快照；新增字段仅在非空时写也通常需 minor |
| **H. ★ XREF 依赖层/线型辅助（原生 xref 导出）** | `CadDocument::add_xref_layer(&mut self, xref_name: &str, layer_name: &str, template: &Layer) -> Result<Handle>`（`document.rs:1883`：生成 `<xref>|<name>` 层、`xref_dependent=true`、绑定 `xref_block_record_handle`、模板 linetype 自动指 `<xref>|<linetype>`）；`CadDocument::add_xref_linetype(&mut self, xref_name: &str, line_type: &LineType) -> Result<Handle>`（`:1920`，已存在返回现有句柄，应在 add_xref_layer 前调用）；另修复：DXF/DWG 外部应用名保留 `|` 与块（#1913）、DXF 未加载 xref 保持 unloaded（组 71）、overlay 参考位（组 70，#1915） | **导入/运行时 ATTACH/BIND 已实现**：`crates/cad-app/src/app_xref_attach.rs`、`app_xref_bind.rs`、`crates/cad-connector-acadrust/src/xref/{merge_plan,attach_info,...}.rs`（`-XREF ATTACH/RELOAD/PATH/BIND`）；**导出仍是缺口**：`export/export_with_constraints.rs:164`、`export/entity/acis_tessellated_type_keys.rs:134-147`、`export/insert/insert_emission.rs:296` 以 `export.xref_content_dropped` / `export.xref_definition_not_written` 拒绝/丢弃，理由“v1 DXF exporter emits no xref attachment record or path” | **可落地、无需 minor（数据形状不变）**：本轮之后可做“原生 xref 导出”——写 xref `BlockRecord` 标志/路径、`add_xref_linetype`+`add_xref_layer` 生成主机侧依赖行、放置 INSERT，不再展开；需要 `export/tests/xref.rs` 反向改动与 AutoCAD 兼容证据（当前只有合成）。优先级中高但工作量在导出架构，不要与升级轮混做 |
| **I. ★ 实体裁剪 SPATIAL_FILTER DXF reactor / 变换文档修正** | DXF 读写保留 filter 的 `{ACAD_REACTORS` 与 `{ACAD_XDICTIONARY`；`inverse_block_transform`/`clip_bound_transform` 文档改正（第二矩阵进入裁剪平面） | `entity/xclip.rs` 只走 `extension_dictionary_handle` 链（不走 reactor）；DXF 读出后字典链现在可正确建立（旧 DXF 可能断） | **自动受益**：DXF XCLIP 链更可靠；需 DXF 裁剪样本回归；无 minor |
| **J. ★ GEODATA 地理参考** | `CadDocument::model_space_geodata(&self) -> Option<&GeoData>`、`model_space_geodata_handle(&self) -> Option<Handle>`、`model_space_geodata_mut(&mut self) -> Option<&mut GeoData>`、`set_model_space_geodata(&mut self, geodata: GeoData) -> Option<Handle>`（`document/georeference.rs:297-345`）；`GeoData::georeference(crs: &GeoCoordinateSystem, insertion_units: i16, design_point: Vector3, reference_point: Vector3) -> Self`（`:264`）；`GeoCoordinateSystem::projected(epsg:u32,name:impl Into<String>,unit:impl Into<String>,axes:[GeoAxis;2]) -> Self` / `::geographic(...)`（`:111,121`）、`with_wkt`、`apply_to(&mut GeoData)`；`GEODATA_DICTIONARY_KEY`、`GeoAxis`、`GeoCoordinateSystemKind` | 本仓无地理参考模型：`GEOGRAPHICLOCATION` 是具名拒绝（`crates/cad-app/src/command_id/extended/refusal_names.rs:193`：`geographiclocation.unsupported: this build has no geographic/GIS or online-map model`；`cad-ui-core/src/session/commands/refusal_table.rs:146` 接入）；connector 仅 `entity/xclip.rs:328` 在非 filter 对象上打印 `ObjectType::GeoData` 名字 | **可落地、需新表与 minor**：文档级 georeference（CRS EPSG/名称/单位/轴/WKT、设计点/参考点、北向/上向、单位比例）导入导出 + `GEOGRAPHICLOCATION` 读取与状态投影；上游**无 EPSG 数据库**，代码/名/单位由调用方给（不能自行查表）；价值中高（BIM/GIS 用户的真实需求），但属于新域功能，不应在升级轮做；风险：缺真实地理样本、CRS 合法性由调用方负责 |
| **K. ★ GEOMAPIMAGE 在线地图图片** | DWG 读取：`GEOMAPIMAGE` 实体读为 `RasterImage`，`stored_class: Option<Box<ImageStoredClass>>`，`ImageStoredClass.online_map: Option<Box<OnlineMap>>`，`OnlineMap { pixels: Arc<Vec<u8>>（RGBA，顶行先）、corners:[Vector3;4]、copyrights:Vec<String>、level_of_detail、resolution、map_type、image_body… }`（`entities/raster_image.rs:303-321`、`entities/online_map.rs`，`io/dwg/dwg_document_builder.rs:6467`）；`RasterImage` 本身以 `size`/插入点/`u,v` 放置、`clip_boundary` 为 `Outside`（`ClipMode::Outside`）；DXF 仍不读 | `entity/convert/convert.rs:420` → `primitives/polyline_semantics.rs:305::raster_image_semantics`：只取 `file_path`（GEOMAPIMAGE 为空 → `file: None`）、`size`、`clip`（会用 `inside=false`）；**内嵌 RGBA 像素被丢弃**，无 copyright/地图元数据；`resources/image` 内容寻址资源机制已存在（`cad-domain/src/resource.rs`，`BundledKind::Image`，key `<sha256前32hex>.<ext>`） | **可落地、需资源/编码工作**：把 `online_map.pixels` RGBA 编码为 PNG 存入 `resources/image`（新增 `file`=资源 key 引用），并保留/诊断 copyright 与 map_type；也可先只把 GEOMAPIMAGE 识别并报具名 Partial（不丢成普通不可见图像）。无新表，但 archive 资源写入需走既有 resource 机制（注意 `.ymodel` 读取门/资源 key 规则）；价值中（地图背景图可见）；风险：像素→PNG 需新依赖或自研 PNG 编码、体积大需预算、上游 `pixels` 是 `Arc<Vec<u8>>` 无 egui 转换 |
| **L. ★ 代理图形（proxy graphics）检查解码器 + 任意类访问器** | `EntityType::proxy_graphics_bytes(&self) -> Option<Vec<u8>>`（`entities/mod.rs:924`：先 `ExtendedEntityData::Proxy(p).graphics.data()`，再 `common.graphic_data`）；`EntityType::checked_proxy_graphics(&self) -> Option<Result<CheckedProxyGraphics, ProxyGraphicError>>`（`:940`）；`CheckedProxyGraphics { records: Vec<CheckedProxyGraphicRecord> }`，`decode_checked(&[u8])`/`encode_checked(&self)`（`entities/proxy_graphics/checked.rs:36-144`）；新增 `ProxyGraphicCommand::{Mesh{rows,columns,vertices,traits}, Shell{vertices,face_list,traits}, XLine([Vector3;2]), Ray([Vector3;2]), LwPolyline(Box<ProxyLwPolyline>), PlotStyleName(Vec<u8>), PushClip(Vec<u8>), PopClip, PushTransform2(Vec<u8>), …}`（`records.rs:6-80`）；上限 `MAX_PROXY_GRAPHICS_BYTES`（1 MiB）/`RECORDS`（65536）/`MAX_PROXY_TRANSFORM_DEPTH`（16）；`DxfWriter::omitted_opaque_objects()`（DXF 保外部 opaque 对象为 `ACAD_PROXY_OBJECT`） | `crates/cad-proxy`：`ProxyRecordDecoder` 仅按 0.6.5/0.6.9 布局解 type 21（FillOff）/36（UnicodeText），其余 `Unsupported`（`docs/proxy-support.md` 的脆弱声明）；connector `entity/convert/named_partial.rs:24::proxy_geometry` 只把 `common.graphic_data` 交给 `cad_proxy::ProxyPlayer::replay`，**忽略 `ExtendedEntityData::Proxy.graphics`**（`ACAD_PROXY_ENTITY` 分支传 `raw: None` 且 `proxy_geometry` 未用 `raw`）；`vendor.rs` 只取 TCH 的 `proxy.payload`（main），不取 graphics | **高价值、可落地（无 ymodel minor）**：① connector 改用 `checked_proxy_graphics()`/`proxy_graphics_bytes()` 取任意类的保存图形，修 `ACAD_PROXY_ENTITY` 无几何的旧缺口；② 在 `cad-proxy`/domain 增加对 0.7.0 新类型化记录的消费（XLine/Ray/LwPolyline 可直接成几何；Mesh/Shell 可按网格；PlotStyleName/PushClip/PopClip/PushTransform2 是可执行状态指令但缺渲染目标，应按证据只做数据保留或具名 Partial）。风险：0.7.0 对上界/畸形 payload 的拒绝语义与 `cad-proxy` 失败闭合契约不同（byte/record/transform 深度上限、`Unknown` 保留）；必须按 `docs/proxy-support.md` 逐条更新证据表；`UnicodeText` 仍只到单行文本。**不得**直接把 `CheckedProxyGraphics` 的 Mesh/Shell 当精确 B-Rep |
| **M. 下存注释性对象重建（自动受益）** | 读取时重建 `AcadAnnotativeDecomposition`（块引用、TEXT、MTEXT、带自身块的 DIMENSION、HATCH；每个注释比例一个上下文；块、副本、空比例层及视口冻结删除；dimension 的 DSTYLE 只重复样式/给出比例的覆盖丢弃）；`AcadAnnotativeMTextDecomposition`、Leader/MLeader 上下文；分片读同样重建（`io/dxf`, `io/dwg` reader；CHANGELOG 180-181） | `annotative.rs:161::context_overrides` 已读 `ObjectContextData` leaves，但仅 `ObjectContextKind::Text`/`MText` 有 placement（`:204-231`），其余 `unsupported`；旧下存注释对象此前可能按匿名 INSERT 块导入（本仓无 `AcadAnnotativeDecomposition` 处理） | **自动受益、无 minor**：下存注释 DWG/DXF 现在得到正确的注释实体 + 各比例上下文；TEXT/MTEXT 精确，块/尺寸/填充仍 `annotative.unsupported_entity` Partial（诚实）。风险：同一文件导入的实体集合变化（从 INSERT 变实体），`annotative` 相关测试需补；需真实下存样本 |
| **N. DWG underlay 类名（自动受益）** | DWG reader 把 `PDFREFERENCE`/`DWFREFERENCE`/`DGNREFERENCE` 映射为 underlay 对象类型（`io/dwg/dwg_stream_readers/object_reader/common.rs:244-246`） | `entity/convert/convert.rs:449` → `primitives/profile_extremes.rs:390::underlay_semantics`：只画 `Underlay::world_clip_boundary()`（≥3 点）为折线 + Partial（外部内容不加载），`weaker.rs:71` 标注 `AcDbUnderlayReference`；此前这些类很可能落 `Unknown`/Opaque | **自动受益、无 minor**：RW 下 PDF/DWF/DGN underlay 实体不再只是未知类（得到裁剪边界与具名 Partial）；风险：真实 underlay 样本导入结果/测试要回归；仍不加载外部位图/PDF 内容（保持 Partial） |
| **O. R14 HATCH 读为 HATCH（自动受益）** | 0.7.0 读取器把 R14 的匿名 `*X`/`*U` INSERT + `R14_HATCH_DATA` XDATA 重建为 HATCH（含镜像/循环/图案/种子），块被其他引用时保留；含不支持的边（样条）仍是 INSERT（CHANGELOG 177） | connector 的 `hatch.rs` 处理 `EntityType::Hatch`；此前 R14 隐藏为 INSERT（块展开显示为线，但 hatch 语义/填充边界丢失） | **自动受益、无 minor**：R14 图纸的 hatch 语义/填充恢复；需 R14 样本回归；风险：旧 R14 测试中“INSERT 展开”的预期可能变 |
| **P. 旧文件约束/顶点 id（自动受益）** | 预 R2010 DWG/DXF 折线顶点 id 写入/读取 `ACAD_XREC_ROUNDTRIP`（约束按边 id 命名）；R2013+ 约束组节点按 id；椭圆/弧关联边按版本布局；数组替换项 DXF 组 90；动态块约束参数组码 141-144（CHANGELOG 72,74,75,88,90,172） | `constraints.rs` 按 `AcDbAssoc2dConstraintGroup` 节点导入；`tests_constraints.rs`；本仓有 GEOMCONSTRAINT/DIMCONSTRAINT 求解器，但 DXF/DWG 约束导入是 `Partial`，依赖上游解析 | **自动受益**：旧 DWG/DXF 约束边引用更可靠；无 minor；需旧版本约束样本回归（当前无真实样本，只能合成，**不得**宣称 vendor 验收） |
| **Q. 旧 DMA/属性/视图等读写修复（自动受益）** | DXF POINT/LIGHT 角度由弧度改度（组 50/51，#1825）；非正位 ATTDEF/ATTRIB 不再把高程 0 的 11 点写出（#1837）；宽 POLYLINE 顶点宽 0 保留（#1833）；命名视图 UCS 引用读写改正（#77）；DWG 重复名 LTYPE 保持独立行（#1737）；DWG SEQEND/顶点显示值保留（#1758 等）；DXF TABLESTYLE 行无填充色读回 `Color::None`（#135）；DWG 对象记录保留最终 pad；`$TEMPLATE DESCRIPTION` 读写 | connector：`POINT` 图元角度目前未建模（`POINT` 仅位置）；`Light` 未消费；`Polyline` 顶点宽度是否读、`layers/linetypes` 导入、属性 z 由 `p3` 读取 | **自动受益/低优先**：多为解析保真；需样本；无 minor；其中 LTYPE 重名和属性高程可能影响现有导入断言，需回归 |
| **R. 0.7.0 新 `XREF` 应用名修复（自动受益）** | DXF/DWG 外部应用名保留 `|` 与块、未加载 xref 组 71、overlay 位（#1913/#1915） | connector `xref/` 与 `EntityType`/`BlockRecord` xref 标志读路径 | **自动受益**：xref 导入的 path/overlay/unloaded 标志更准；无代码；需 xref 样本回归（工作树已有 `tests_xref*`） |
| **S. 当前命名打印样式（CPSNID）** | `HeaderVariables::current_plotstyle_handle`（DXF `$CEPSNTYPE`380/`$CEPSNID`390、DWG CPSNID；句柄保护/悬空回退 ByLayer） | connector 无 plot 导出（`grep PlotSettings export` 0 处）；`imported_plot.rs` 读 `PlotSettings.current_style_sheet` 并报 `import.plot_style_unsupported`；`HeaderVariables` 无该字段消费 | **未消费/低优先**：先要有 plot settings 导出；届时用该句柄保真 PSTYLEMODE=0 当前命名打印样式。无 minor 影响（`document.json` 若存句柄/名称才需设计） |
| **T. GDT 字体/`gdt.shx` 辅助（新常量）** | `Tolerance::*_tolerance` 与 `gdt_symbols`/`gdt_shapes` 正确字母；`PROJECTED_TOLERANCE_ZONE`；`acadrust::shx` 新公开 SHX 读取器（`ShxFace`/`ShxPen`/`ShxRun`，真实 bigfont/unifont 布局，字形错误画到出错点）；`ShxFont::from_shared` 等 | connector 未用；`cad-app/src/app_drawing/tolerance.rs` 拒绝 `{\Fgdt;…}`；字体整形在 `cad-representation`（自研 SHX，含 shapes/unifont/bigfont 声明） | **未消费**：上游修正后的 GDT 字母常量可为以后 `TOLERANCE`/GDT 渲染提供依据，但本仓拒绝符号的根因（无 gdt 字体映射/渲染）不因上游自动解决；`acadrust::shx` 不引入到 representation（层次只允许 connector 依赖 acadrust） |
| **U. Fields 引擎** | `evaluate_code` 新增 `AcVar AnnotationScale`（视口）求值；`child_fields` 按 FIELD 子字段列表顺序（非句柄序）；内联 `%<\_FldIdx N>%` 处理；`attach_attribute_fields`/`set_table_cell_field`/`refresh_table_formulas` 等仍为 0.6.9 既有 | `field_eval.rs::evaluate_field_code` 只允许 `AcVar Date`/Document summary（产品子集，写死 gate）；`field_static.rs` 已知 evaluator 判定；`UPDATEFIELD` 子集不变 | **未消费**（产品策略，不是上游阻塞）：0.7.0 不改变本仓 UPDATEFIELD 子集；AnnotationScale/嵌套字段要在本仓放开 gate 才有意义 |
| **V. 动态块约束参数属性** | 块引用的动态属性现在列出 radial/diameter/angular 约束参数（`Unsupported dynamic constraint property` 去掉，#1603/#1604）；无 action 的 lookup 参数为空属性 | connector 仅建模 `BlockVisibilityParameter` 可见性（`dynamic.rs`），不消费其他动态参数；`dynamic.rs` 的 `BlockVisibilityParameter` 变体已装箱（B3） | **未消费**：本仓动态块仅可见性，无属性模型；无次要改动 |
| **W. 其他新 API 未消费** | `CadDocument::remove_layout`；`set_extension_dictionary(owner, dictionary)` / `owned_dictionaries()` / `extension_dictionary_handle_in`；`DwgWriter::encode_records(doc, handles)`；`ensure_xrecord` 写 reactors；`Audit::audit_header_and_xdata`；`read_sharded_parallel`；`RasterImage`/`DwgReader` 并行；`DxfWriter::precision`；`Document` 的 Civil 删除/set 写器等 | 无对应消费 | **未消费**：仅记录为可用 API。`separate/encode_records` 与 `.ymodel` L0 直通（未实现）相关，未来可做源记录直通（本轮不在范围） |

## 3. 优先落地建议（Top)

> 约束：先完成升级编译适配（B3/B6/B7/B8 回归）并跑通 `cargo check/test -p cad-connector-acadrust --locked`；
> 本轮只审计，**NOT RUN**。以下按“价值 / 成本 / 是否需 minor / 风险”排序。

1. **DSTYLE 生效 + TOLERANCE 尺寸 + LEADER 钩线（§2 C/C1/D）**——先修 0.7.0 行为回归，再顺带提升导入保真。
   - 改动集中在 `dimension/imported_ext.rs`（`dim_style_values` 接收实体 `extended_data`，调 `dim_style_in_effect`）、
     `primitives/polyline_semantics.rs::tolerance_frame`（按样式解析或在落回时用 0.18 并报 Partial）、
     `dimension/convert/dimension_text.rs::leader_semantics`（`hookline_start`）。
   - 无需 .ymodel minor；风险是显示 golden，必须补 DSTYLE 合成夹具（含 DIMTXSTY/箭头块/线型、TOLERANCE、hooked leader）。
2. **表格三项（§2 E/F）**——R2010+ 表格保真最直接的解锁：
   - `table_semantics` 的 cell rotation 回退到 `RowCellStyle.rotation`、direction 用 `Table::own_flow_direction()`；导出 `write_row_style` 写 `rotation`；
   - `TableRowStyle.rotation`/`TableBorder.linetype` 如需往返 → **需 .ymodel minor**；
   - 边框线型在渲染层仍无 dash 源，保持“数据可存、显示不画”的 Partial，不得宣称已渲染。
3. **XCLIP 反转裁剪导出补齐（§2 B）**——导入已由升级 lane 落地；导出 `write_clip` 用 `set_inverted_clip` 去掉
   `export.xclip_inverted_*` 具名拒绝并加 `export→import` 等式测试；无需 minor；风险是 upstream 的 stored
   补集多边形规则需读源码确认（无真实样本）。
4. **代理图形升级（§2 L）**——能力价值最大的一项：
   - 先做 connector 侧 `checked_proxy_graphics()`/`proxy_graphics_bytes()` 替换 `common.graphic_data` 单一来源，
     修 `ACAD_PROXY_ENTITY` 在 `ExtendedEntityData::Proxy.graphics` 的字节被忽略的问题（无 minor、低风险）；
   - 再在 `cad-proxy` 按 0.7.0 类型化记录扩展 XLine/Ray/LwPolyline/Mesh/Shell 与状态指令（按证据表逐条更新
     `docs/proxy-support.md`，保持失败闭合）；不要一次跨到渲染。
5. **原生 XREF 导出（§2 H）**——`add_xref_linetype`+`add_xref_layer`+修好的 xref block 写出，替换
   `export.xref_*` 丢弃；数据形状无 minor，但导出架构/兼容测试工作量大，独立一轮做，不和升级混。
6. **ATTDEF 单行值（§2 G）**——领域 + connector + 导出 group 1 语义；需 minor；价值集中在 R14–R2016
   多行属性与特殊字符码保真，建议排在 1–4 之后。
7. **GEODATA/GEOMAPIMAGE（§2 J/K）**——都是新域功能（georeference 表、内嵌图像资源/PNG），价值中高但
   需 minor/新模块/真实样本，单独立项；先做 GEOMAPIMAGE 的“识别并显式 Partial/资源”路径比完整
   `GEOGRAPHICLOCATION` 命令便宜。
8. **自动受益项回归（§2 M/N/O/P/Q/R/I）**——升级后必须补样本（匿名注释分解、R14 hatch、DWG underlay、
   旧约束）并更新测试预期；无代码改动但最容易出现“测试静默变化/旧断言失效”。
9. **保留不做的项**：GDT 字体渲染（§2 T）、Fields 子集放开（§2 U）、CPSNID/plot（§2 S）、动态块约束参数（§2 V）。

## 4. 未验证 / 风险与证据边界

- **NOT RUN**：本文件所有“可落地/已适配/自动受益”均为静态源码比对；未运行 `cargo check/test/build`、
  `cargo update`、`npm test/build`、`tsc`、fmt/clippy、任何导入样本或 AutoLISP/AutoCAD 对照。
  并发升级 lane 的编译结果与测试修正在本文件写作时尚未收集，**不得**把本文件当成编译通过证据。
- **上游 0.7.0 行为样本局限**：CHANGELOG 中许多条目依赖上游内部 capture/测试；本仓没有对应真实
  vendor DWG/DXF 样本（XCLIP inverted 的块引用记录上游自己也说“assumed，无样本”；
  GEOMAPIMAGE、注释分解、R14 hatch、underlay 类名均只有上游合成/记录，不构成 yacr 验收）。
- **静态匹配局限**：B3 的 67/9 处是审计时工作树 grep 计数，升级 lane 正在改动文件，数量会漂移；
  真实编译可能暴露更多 `Box<T>` / 枚举变体/穷尽匹配问题。
- **`extended.rs` 注释仍引用旧名 `ArchEntityData`**；属文档债务。
- 审计时 `fixtures/dxf/synthetic-acis-cube.dxf` 已被升级 lane 改动（`git diff --stat` 显示 414 行变化）；
  本文件未审计该 fixture 语义，仅说明工作树在并发变化。
- 五个主要证据：`/tmp/acadrust-0.7.0`（含 `CHANGELOG.md:1-589` 及 `src/`）、
  `~/.cargo/registry/src/rsproxy.cn-e3de039b2554c837/acadrust-0.6.9`、本仓 `Cargo.toml`/`Cargo.lock`、
  本仓 `crates/cad-connector-acadrust/src`（工作树）、`docs/acadrust-upgrade-round43.md` §7 与
  `docs/compatibility.md`（TABLE/TABLESTYLE/XREF/acadrust 段）。

## 5. 复核命令（只读，未运行）

```bash
# 上游 API 与字段
grep -rn 'fn inverted_clip\|fn set_inverted_clip' /tmp/acadrust-0.7.0/src/document/xclip.rs
grep -n 'fn with_overrides' /tmp/acadrust-0.7.0/src/tables/dimstyle.rs
grep -n 'fn dim_style_in_effect' /tmp/acadrust-0.7.0/src/document/dimension_block.rs
grep -n 'fn hookline_start' /tmp/acadrust-0.7.0/src/entities/leader.rs
grep -n 'pub rotation\|pub line_type\|fn own_flow_direction' /tmp/acadrust-0.7.0/src/objects/table_style.rs /tmp/acadrust-0.7.0/src/entities/table.rs
grep -n 'pub single_line_value' /tmp/acadrust-0.7.0/src/entities/attribute_*.rs
grep -n 'fn add_xref_layer\|fn add_xref_linetype' /tmp/acadrust-0.7.0/src/document.rs
grep -n 'fn model_space_geodata\|fn set_model_space_geodata\|fn georeference' /tmp/acadrust-0.7.0/src/document/georeference.rs
grep -n 'fn proxy_graphics_bytes\|fn checked_proxy_graphics' /tmp/acadrust-0.7.0/src/entities/mod.rs
grep -n 'struct OnlineMap' -A25 /tmp/acadrust-0.7.0/src/entities/online_map.rs

# 本仓现状（审计时）
grep -rn 'DSTYLE\|with_overrides\|dim_style_in_effect' \
  crates/cad-connector-acadrust/src | wc -l          # 0
grep -rn 'single_line_value' crates/cad-connector-acadrust/src | wc -l   # 0
grep -rn 'inverted_clip' crates/cad-connector-acadrust/src | head        # 工作树已接 xclip.rs
grep -rn 'ObjectType::\(Layout\|PlotSettings\|MultiLeaderStyle\|TableStyle\|TableContent\|TableTemplate\|ObjectContextData\|Material\|GeoData\|SpatialFilter\|BlockVisibilityParameter\|Field\|RegisteredClass\|ProxyObject\)' \
  crates/cad-connector-acadrust/src | wc -l          # 67（审计时）
grep -rn 'AssociativeData::\(ValueDependency\|GeomDependency\|ConstraintGroup\|SurfaceActionBody\|Network\|AnnotationActionBody\|Variable\|AsmActionParam\|ArrayActionBody\|ArrayModifyActionBody\|ViewRepHatchManager\)' \
  crates/cad-connector-acadrust/src | wc -l          # 9
```

## 6. 升级 lane 落地记录（2026-12-31，覆盖上文“尚未运行/未消费”的对应项）

> 上文 §0–§5 是审计时（未编译）的静态基线。本节记录随后实际完成的升级与接入，
> 以上文未更新处的“未消费/可落地”以本节为准。

**依赖与编译适配**

- `Cargo.toml`：`acadrust = { version = "0.7.0", features = ["serde", "import", "arch"] }`；
  `Cargo.lock` 升到 `0.7.0`（checksum `1026488fb50e8c08052784dcfd193729d1321b894bd36ce5e90d7492d0ae2a9e`）；
  无 `[patch]`。
- 工具集：开启 `arch`（连带 `aec`）；`entity/extended.rs` 改用 `classes::aec::arch` /
  `classes::ToolsetEntity`，`ExtendedEntityData::Aec` 归入既有 `Opaque` 臂。
- 装箱适配：`ObjectType::{TableStyle,TableContent,MultiLeaderStyle,SpatialFilter,PlotSettings,
  BlockVisibilityParameter}` 与 `AssociativeData::{ConstraintGroup,GeomDependency,ValueDependency}`
  的构造/克隆/查找处改 `Box::new` / `.as_ref()`（覆盖 lib 与全部测试模块）。
- 0.7.0 的 TABLECONTENT 字段副本：`field_static.rs` / `model_field.rs` 跳过 TABLECONTENT 拥有的
  字段副本，不再对 0.7.0 自己写出的 TABLE 误报字段接线 malformed。
- MTEXT 换行：0.7.0 读写保留真实换行（不再是 `\P`），更新对应导出契约断言。
- 合成夹具：重跑 `regenerate_synthetic_acis_cube_dxf` 更新
  `fixtures/dxf/synthetic-acis-cube.dxf`（仍是一实体立方体、可离散；合成数据，非 vendor 证据）。

**新特性接入**

1. **XCLIP 反转裁剪（导入）**：`entity/xclip.rs` 用 `CadDocument::inverted_clip(filter)` 读
   `ACAD_INVERTEDCLIP_ROUNDTRIP`；反转时 `BlockClip.vertices` 取绘制的边界、`inside=false`，
   普通裁剪保持 filter 边界、`inside=true`；不再发 `import.xclip_mode_unmodelled`。
   导出反转为既有具名拒绝（`BlockClip` 不存 `SPATIAL_FILTER` 需要的补集多边形）。
   测试：`tests_xclip::request::xclip_inverted_clip_reads_the_drawn_boundary_and_inside_false`。
2. **DSTYLE 实体级覆盖**：`dimension/imported_ext.rs::dim_style_values(name, xdata)` 用
   `CadDocument::dim_style_in_effect(style, xdata)`；维度与 LEADER 都传入实体
   `common.extended_data`，DIMTXT/DIMASZ/DIMGAP/箭头块/DIMTXSTY 句柄覆盖生效。
3. **LEADER 钩线**：`dimension/convert/dimension_text.rs::leader_semantics` 用
   `Leader::hookline_start(style.arrow_size)`：路径末段止于钩线起点、另写钩线段；
   无正 DIMASZ 时保留具名 Partial（样条仍无钩线）。
4. **TOLERANCE 零尺寸回落**：`tolerance_frame` 从自造的 `2.5` 改为 0.7.0
   `Tolerance::bounding_box` 同款 `0.18`，避免升级把 R2000+ 高度从 0.18 变 2.5；
   真正按 DIMSTYLE 取 `DIMTXT*DIMSCALE`/`DIMGAP` 仍未做（会改变既有显示测试，列为后续）。
   测试：`tests_display_mline_tolerance::tolerance_without_a_stored_height_uses_the_upstream_fallback`。

**本轮未接入（仍列后续）**：代理图形 `checked_proxy_graphics`/`proxy_graphics_bytes` 数据源切换
（`cad-proxy` 仍只解 21/36）、表格样式行文字角/边框线型（需域字段 + `.ymodel` minor）、
XREF 原生导出（`add_xref_layer`/`add_xref_linetype`）、ATTDEF/ATTRIB `single_line_value`（需 minor）、
GEODATA `model_space_geodata`/`GeoData::georeference`（需新表 + minor）、GEOMAPIMAGE 内嵌像素编码、
`DwgWriter::encode_records`。

**验证（本 lane 实际运行）**

- `cargo check -p cad-connector-acadrust --all-targets --locked --offline`：通过。
- `cargo check --workspace --all-targets --locked --offline`：通过。
- `cargo test -p cad-connector-acadrust --locked --offline`：全部通过（lib 716 passed, 1 ignored；
  各集成测试实例如输出）。
- `python3 scripts/check-architecture.py`：通过（42 packages）。
- `cargo fmt -p cad-connector-acadrust -- --check`：通过。
- `cargo clippy -p cad-connector-acadrust --all-targets --locked --offline -- -D warnings -A clippy::module-inception`：通过。
- `python3 scripts/check-file-size.py`：通过（9197 files）。
- **NOT RUN**：全量 workspace 测试、`cargo fmt --all -- --check`、全量 clippy、wasm32 构建、
  `check-i18n.py` 等全量门禁；真实 vendor DWG/DXF 样本回归。

## 5. Round 54 落地进展（2026-12-31，8 条并行 lane）

> 本节记录审计之后**已落地并合并**的项；上方 §0–§4 保持审计当时的静态结论不变。验证记录见
> `docs/validation-round54-2026-12-31.md`。全部证据仍以合成夹具/Rust 契约测试为主，**不是** AutoCAD/ODA 验收。

- **已落地**
  - §2 A/B 反转 XCLIP：导入（升级 lane）+ **DXF 导出**（stored 补集多边形 + `set_inverted_clip` roundtrip 记录；
    导出→导入等价测试）；二进制 DWG 仍具名拒绝 `export.xclip_clip_dropped`（上游 DWG 写器不写扩展字典链接）。
  - §2 C/C1/D 标注：TOLERANCE 按 DIMSTYLE/DSTYLE 解析 `DIMTXT*DIMSCALE`/`DIMGAP`（无样式才回落 0.18/0.09 +
    `import.tolerance_style_missing`），文字高/文字样式用 resolved 值；LEADER 箭头/钩线用 resolved `DIMASZ`（测试钉住）。
  - §2 E/F/G 表格与属性：`Table::own_flow_direction()` 流向；行级 `RowCellStyle.rotation` 默认文字角；
    边框线型名/句柄保真（**不画虚线**，仅存储/回写，未解析具名报告）；`.ymodel` minor **115**；
    `single_line_value` 导入/导出/领域字段，`.ymodel` minor **116**。`FORMAT_MINOR = 116`。
  - §2 H 原生 XREF 导出：xref `BLOCK_RECORD`（路径/未加载/overlay）+ `add_xref_linetype`/`add_xref_layer` 依赖表 +
    INSERT 不展开；旧 `export.xref_content_dropped`/`export.xref_definition_not_written` 移除；命名边界见 `docs/xref.md`。
  - §2 L 代理图形：`proxy_graphics_bytes()` 数据源（任意类/ACAD_PROXY_ENTITY 的保存图形）；`cad-proxy` 类型化记录
    （XLine/Ray/LwPolyline 几何；Mesh/Shell 仅显示网格；状态/文本记录保留 + Partial；畸形失败闭合；transform 深度 16）。
    逐条证据见 `docs/proxy-support.md`。天正插件回归（`plugins/tch` `npm test` 762 passed）已跑。
  - §2 M/N/O/P/Q/R/I 自动受益回归（合成）：下存注释分解、DWG underlay 类名、R14 HATCH、约束节点 id、损坏 HANDLES
    错误分类、POINT/LIGHT/宽折线/重名 LTYPE/TABLESTYLE/命名视图 UCS/xref 标志等（见 compatibility 表）。
- **未做（后续轮）**
  - §2 J GEODATA 地理参考、§2 K GEOMAPIMAGE 内嵌地图像素→资源（需要新表/导入资源通道，单独立项）。
  - §2 S CPSNID/plot、§2 T GDT 字体渲染、§2 U Fields 子集、§2 V 动态块约束参数（保留不做/未消费）。

## 6. Round 55 落地进展（2026-12-31 晚，8 条并行 lane）

> 验证记录见 `docs/validation-round55-2026-12-31.md`；均为合成/契约证据。

- **已落地**
  - §2 J GEODATA：`GeoReference` + `tables/georeference.json`（minor **117**）+ connector 导入（`model_space_geodata`）/导出（`set_model_space_geodata`）
    DXF/DWG 往返；`GEOGRAPHICLOCATION` 命令仍拒绝。边界：无 EPSG 数据库；R2013+ writer 不写 WKT（`export.georeference.wkt_not_written`）。
  - §2 K GEOMAPIMAGE：`online_map` RGBA → 最小自写 PNG → `DrawingDatabaseBuilder::insert_resource(BundledKind::Image, <sha256-32>.png, …)`；
    `Image.file` 指向资源 key；`cad-platform` 本地图片缓存按数据库内嵌 image 资源解码；版权/地图类型等元数据具名 `import.geomapimage_partial`。
  - §2 S CPSNID：`variables.plot_style`（minor **118**）保存 `$PSTYLEMODE` + 当前打印样式选择；导入解析 `current_plotstyle_type/handle` + `ACAD_PLOTSTYLENAME`
    字典，导出写 header 并重建 PlaceHolder；悬空/未知 type 回退 ByLayer + 诊断；CTB/STB 解析仍不实现。
  - §2 T GDT：`TOLERANCE` 的 `{\Fgdt;…}`/`\Fgdt;` 19 个符号码渲染为内置矢量字形（acadrust 0.7.0 `gdt_symbols`）；未定义字符仍 `tolerance.gdt_symbol`；
    仅命令路径（DXF 导入 TOLERANCE、MULTILEADER TOLERANCE 未接）。
  - §2 U Fields：`child_fields` 列表顺序、内联 `%<\_FldIdx N>%`、`\AcVar AnnotationScale` + 上游 `\AcObjProp Object(...).AnnotationScale`（视口 XRecord→Scale）；
    无来源 `NotEvaluated`；其它 AcVar/AcObjProp/AcDiesel/AcExpr 仍拒绝。
  - §2 V 动态块：`dynamic_block_properties` 参数（radial/diameter/angular 等）只读投影到 `DynamicBlockParameter` + `tables/blocks.json` `dynamic_parameters`
    （minor **119**）+ `cad_status.blocks[].dynamicParameters`；无动作/编辑；前端仅 wire 类型，面板未显示。
  - 另外：WBLOCK/-WBLOCK typed 写块（见 `docs/autocad-2026-command-coverage.md`）、ViewCube 边/角/小菜单与高亮（见验证文档）。
- **仍未做**：CPSNID 之外的完整 plot 导出/CTB-STB 应用、Fields 其它 evaluator、GDT SHX 读取器消费、动态块动作求值、GEOMAPIMAGE wasm 图片安装路径、
  `DwgWriter::encode_records`/`.ymodel` L0 直通。

## 7. Round 56 进展（2027-01-01，8 条并行 lane）

> 验证记录见 `docs/validation-round56-2027-01-01.md`；合成/契约证据。

- **修正 R54/R55 的结论**：上游 0.7.0 DWG 写器经 `write_common_non_entity_data` 回退写出 SPATIAL_FILTER 的扩展字典链接（R54 的“DWG 不写”判断有误）。
  connector 去掉 DWG 反转 XCLIP 拒绝并补 SPATIAL_FILTER→ACAD_FILTER 持久 reactor，DWG 反转矩形/多边形 round-trip 通过；**不需要 acadrust 补丁**
  （评估过 vendor，未保留；`docs/acadrust-patches.md` 仍为无补丁）。
- §2 T GDT 导入路径：共享 `cad_domain::gdt`（解析/19 码/矢量字形）；connector TOLERANCE 导入与 MULTILEADER TOLERANCE 内容显示接入；未知字符文本保留 + Partial。
- §2 U Fields：TABLE cell `_text` / ATTDEF / ATTRIB 字段主机（`FieldHostKind`，minor **120**）+ `UPDATEFIELD` 扩展；`refresh_table_formulas`/AcExpr 未做；
  导出仍只写 TEXT/MTEXT 行。
- 未消费/后续：GEODATA `GEOGRAPHICLOCATION` 命令面；GEOMAPIMAGE Web 查看器图片解码；动态块动作/编辑；`.ymodel` L0 直通；`DwgWriter::encode_records`。
- 另：DIMARC/DIMJOGGED（acadrust `DimensionArc`/`DimensionLargeRadial`，minor 121）、header 变量 8 项往返、HATCH 关联重建补齐、图标状态、WBLOCK（R55）已落地。

## 8. Round 57 进展（2027-01-01，8 条并行 lane）

- §2 K GEOMAPIMAGE：Web `viewer` wasm 会话已解码并上传文档自有图片资源（`BundledKind::Image` + textures）到 WebGL2（wasm 编译+host 测试通过，实际绘制 NOT VERIFIED）；文件型引用仍无解（frame + `image.unresolved`）。
- §2 U Fields：导出补齐 ATTDEF/ATTRIB/TABLE cell 主机 FIELD 对象；AcExpr 有界子集与表格公式重算（依赖顺序/环检测/格式图边界）；跨表引用/头依赖格式图/字符串运算仍不支持。
- §2 S/plots：命名页面设置库与布局 `PlotSettings` DXF/DWG 往返（模型化字段），未建模偏移/窗口/视图/flags/shade plot 仍具名 Partial；完整 plot 渲染/CTB-STB 应用仍未做。
- 另：每 INSERT 动态块参数（minor 122）、WBLOCK `*`/`SELECT` 模式、Sysvar 62、绘图区右键菜单。
- 仍未做：动态块动作求值/编辑；`.ymodel` L0 直通；`DwgWriter::encode_records`；GEOGRAPHICLOCATION 命令面；XLINE/RAY 真无限几何；PUBLISH/IMPORT/WBLOCK 交互式模式。

## 9. Round 58 进展（2027-01-01，8 条并行 lane）

- 标注文字格式（minor 123）：DIMTOL/DIMLIM/DIMALT/DIMPOST/DIMRND/DIMZIN/DIMALTF/DIMADEC/DIMAUNIT 等进入文本合成（`docs/validation-dim-text-format-r58.md`）。
- 关联式标注（minor 124）：DIMRADIUS/DIMDIAMETER/DIMARC/DIMJOGGED 选中来源的关联与同事务重建；DIMREASSOCIATE 真写。
- 嵌套 AcExpr 子字段（minor 125）；SPLINEDIT typed 子集；INTERFERE/SLICE 精确实体；命名图层状态 DXF/DWG 往返；HATCH 部分 STRETCH；剪贴板状态与开始页最近文件。
- 仍未做：动态块动作求值/编辑；`.ymodel` L0 直通；`DwgWriter::encode_records`；GEOGRAPHICLOCATION 命令面；XLINE/RAY 真无限几何；PUBLISH/IMPORT；跨表 field 引用；Fields 导出嵌套 children；DIMASSOC sysvar。

## 10. Round 59 进展（2027-01-01，8 条并行 lane）

- GEOGRAPHICLOCATION typed 命令（report/SET/RESET，georeference 整槽 + 历史 lane）；MLEADER 样条引线路径；Fields 嵌套子字段导出；DIMASSOC 0/1/2 + DIMREGEN/DIMDISASSOCIATE 真实写；标注文字格式补全（minor 126：DIMTOLJ/DIMFRAC/DIMLUNIT/DIMALTU/角度公差/英尺英寸零抑制）；SPLINEDIT ELEVATE；导航 pinch/指针手势历史边界；SLICE/INTERFERE 前端 UI（选择门槛/分步提示/interfereCreate 开关，i18n 11544）。
- 仍未做：动态块动作求值/编辑；`.ymodel` L0 直通/L1 不动点；`DwgWriter::encode_records`；XLINE/RAY 真无限几何；VIEWBASE 模型文档视图；跨表 field 引用；`-WBLOCK` 交互/`IMPORT`；`DIMASSOC` 对象图（DXF/DWG `ACAD_DIMASSOC`）；DIMOVERRIDE 文法放宽。

## 11. Round 60 进展（2027-01-01，8 条并行 lane）

- VIEWBASE/VIEWPROJ/VIEWUPDATE 有界模型文档视图（minor 128，视图记录表）；HPGAPTOL 间隙容差 + HATCH 边界桥接；DIMOVERRIDE 消费变量全集；MLEADER 多顶点创建（SPLINE 真 B-spline）；SLICE 平面选项（XY/YZ/ZX/Zaxis/View）；DIMJOGLINE/DIMBREAK 真实记录（minor 127）；AcDiesel 字段求值（对齐上游 0.7.0）；cad_status toolParameters 投影。
- 仍未做：动态块动作求值/编辑；`.ymodel` L0 直通/L1 不动点；`DwgWriter::encode_records`；XLINE/RAY 真无限几何；VIEWDETAIL/VIEWSECTION 模型文档细节/剖视；跨表 field 引用；`-WBLOCK`/`IMPORT` 交互；`DIMASSOC` 对象图（DXF/DWG `ACAD_DIMASSOC`）；SLICE Object/Surface 平面；HPGAPTOL 头/DXF 往返与 HATCHEDIT 桥接；MLEADER 交互多顶点/逐点编辑。

## 12. Round 61 进展（2027-01-01，8 条并行 lane）

- VIEWDETAIL/VIEWSECTION 模型文档详图/剖视（minor 129）；SLICE Object/Surface 平面；F2 命令历史文本窗口；跨表 AcExpr `table(%<\_ObjIdx n>%)` 引用（minor 130）；ATTEXT/-EATTEXT/EATTEXT 属性提取（CDF/SDF 模板）；MLEADER 交互多顶点捕获 + ADDVERTEX/REMOVEVERTEX；HPGAPTOL 扩展到 HATCHEDIT 与关联重建；FILLETEDGE/CHAMFEREDGE 多边一次事务。
- 仍未做：动态块动作求值/编辑；`.ymodel` L0 直通/L1 不动点；`DwgWriter::encode_records`；XLINE/RAY 真无限几何；`BEDIT`/`BCLOSE` 块编辑器；`PUBLISH` 批量发布；`IMPORT`/`-WBLOCK` 交互；`DIMASSOC` 对象图（DXF/DWG `ACAD_DIMASSOC`）；ATTEXT DXF 格式与 `-ATTEXT`；VIEWSECTION 3D 深度/剖面线；SLICE 其它平面类型；F2 与宿主 TEXTSCR 统一。

## 13. Round 62 进展（2027-01-01，8 条并行 lane）

- BEDIT/BCLOSE 有界块编辑器会话；PUBLISH 裸报告/64 页预算收尾（PDF/DSD 已在 main）；FLATSHOT 3D→2D 块；ATTEXT DXF 有界子集 + 15 个 BL: 模板字段；图层状态管理器状态投影/摘要/上限提示；DIMBREAK 关联交叉源（minor 131）；CONVTOMESH 精确体→三角网格；3DALIGN 三点对刚体三维对齐。
- 仍未做：动态块动作求值/编辑；`.ymodel` L0 直通/L1 不动点；`DwgWriter::encode_records`；XLINE/RAY 真无限几何；`IMPORT`/`-WBLOCK` 交互；`DIMASSOC` 对象图（ACAD_DIMASSOC）；`BSAVE`/`BSAVEAS`；PUBLISH DWF/多文档/后台；ATTEXT `-ATTEXT`/`C:QUOTE`/`C:DELIM`；FLATSHOT 精确弧/REPLACE/EXPORT；3DALIGN 1/2 点与缩放形式。

## 14. Round 63 进展（2027-01-01，8 条并行 lane）

- FLATSHOT `REPLACE`/`EXPORT <path.dxf>` + 精确圆/弧/椭圆投影（全可见/全隐藏才精确，混合回退采样 LINE）；BSAVE/BSAVEAS 块编辑器保存；MLEADERALIGN `DISTRIBUTE`/`COLUMN`（COLUMN 为声明扩展）；HPGAPTOL 三入口 UI；COPYHIST 本地复制 + F2 复制全部 + 布局 Publish Selected Layouts 菜单；ATTEXT `C:QUOTE`/`C:DELIM` 模板指令；模型文档视图族 catalog/ribbon/面板/门禁（归属仍共享基座）；XLINE/RAY 构造 base/direction 保真存取 + DXF/DWG 真实往返（minor 132；真无限几何仍不做）。
- 仍未做：XLINE/RAY 真无限几何（显示/TRIM/EXTEND 等仍有限裁剪段，TRIM/夹点不回写记录）；动态块动作求值/编辑；`.ymodel` L0 直通/L1 不动点；`DwgWriter::encode_records`；`IMPORT`/`-WBLOCK` 交互；`DIMASSOC` 对象图（ACAD_DIMASSOC）；PUBLISH DWF/多文档/后台；ATTEXT `-ATTEXT`；FLATSHOT 精确直线边/DXF 完整块定义；3DALIGN 1/2 点与缩放形式；BEDIT 对话框/独立编辑空间；VIEW* 命令 mechanical-only（插件 ownership 镜像未同步，暂共享基座）。
