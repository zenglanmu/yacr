# 上游 acadrust 依赖更新与新版支持能力审计（Round 43 / task-253）

> 范围：仅依赖调研与能力审计。**本轮不修改 `Cargo.toml` / `Cargo.lock`，不升级依赖**。
> 所有构建/测试命令 **NOT RUN**（按任务约束：未运行 `cargo check/test/build`、`npm`、`tsc`）。

## 1. 结论摘要

- 当前依赖：`acadrust = { version = "0.6.9", features = ["serde", "import"] }`（crates.io registry），
  `Cargo.lock` 中 `acadrust 0.6.9`，checksum `a0dcab7f550953dff02252a0b941a47918142097d50071311135253f0c5fd84f`。
- crates.io 与 GitHub Releases 的最新发布版本都是 **0.6.9**（无 0.6.10/0.7.0）。
- 上游 `main`（2026-12-21）比 `v0.6.9` 超前 **1567 个提交、806 个文件、+173092 / -8899 行**；
  `Cargo.toml` 的 `version` 仍然写着 `0.6.9`（未发布状态），依赖本体除 feature 拆分/`earcut`
  可选依赖外未变。
- **决定：本轮不改为 pinned git rev，保持 0.6.9 registry 版本。** 依据：
  1. `main` 体量过大且不是发布版本，其中包含多处会在本仓产生编译错误的破坏性变更：
     `ObjectType` 的 14 个变体载荷改为 `Box<T>`，本仓 `cad-connector-acadrust` 有 **66 处**
     使用这些变体；`AssociativeData` 的 11 个变体改为 `Box<T>`，本仓有 **9 处**；
     `ClassObjectData` / `DynamicBlockData` / `SolidHistoryOperation` 同类装箱；
     `AttributeDefinition` / `AttributeEntity` 新增公开字段 `single_line_value`。
     本轮禁止编译，无法确认 `--locked` 构建可通过。
  2. 行为性破坏风险：`DimStyle::new()` 的 `Standard` 默认值大幅改为英制默认；`Tolerance::new()`
     的 `text_height`/`dimension_gap` 由 `0.18/0.09` 改为 `0`；GDT 符号常量/辅助函数值修正；
     `ShxFont`/`ShxGlyph` 公开 API 破坏（本仓未直接使用 SHX API）。
  3. 改用 git 源会让 `--locked` 构建依赖构建机对 GitHub 的抓取（本仓现有依赖全部是 registry/path；
     wasm 构建链还有 `--offline` 的 cargo tree 守卫），CI/离线打包的确定性下降。
- 升级的净收益有限：本仓列出的多数 pending 能力在 **0.6.9 已经具备上游 API/模型**
  （Fields 引擎、Sheet Set 读写与字节加密、CTB/STB 解析与解析值、PSTYLEMODE、MLeaderStyle 22 字段、
  TableStyle Annotative、DimStyle A2 所需字段、XREF Bind 重命名辅助 `nested_copy`），
  `main` 的新增主要是 Civil 记录（与本项目无关）和一批读写/导出保真修复。
- 若后续决定升级，`main` 中真正对下一轮有用的新能力见 §8（推荐先做升级/编译适配轮，再落地特性）。

## 2. 上游调研记录

| 项 | 结果 | 来源 |
|---|---|---|
| crates.io 最新版 | `0.6.9`（`cargo info acadrust --registry crates-io`，`version: 0.6.9`，license MPL-2.0） | crates.io / cargo info |
| GitHub Releases 最新 | `v0.6.9`，published `2026-11-29T17:24:16Z` | <https://github.com/hakanaktt/acadrust/releases> |
| GitHub tags 最新 | `v0.6.9` → commit `468b9d8e317755209020d5d3f2f1c8a76210c47f` | <https://github.com/hakanaktt/acadrust/tags> |
| 上游默认分支 | `main`，HEAD `c5af96adb99b52a05f39b1aed813fc1a46a2b38a`（`2026-12-21 00:14:25 +0300`，PR #1591） | <https://github.com/hakanaktt/acadrust/commits/main> |
| compare `v0.6.9...main` | `status: ahead`，`ahead_by 1567`，`behind_by 0`，`total_commits 1567`；`806 files changed, 173092 insertions(+), 8899 deletions(-)` | GitHub compare API；本地 `git diff --stat v0.6.9 main` |
| 上游 `main` manifest | `version = "0.6.9"`、`edition = "2021"`；`render` 拆为无 GPU 的 `render` + 新 `gpu`（wgpu/pollster）；`earcutr` 换 `earcut`（均为可选，未启用）；新增 clippy/rustc `[lints]` 表 | 上游 `Cargo.toml` |
| 仓库来源 | `https://github.com/hakanaktt/acadrust`（cargo info/README 既有来源，非猜测） | `README.md`、`cargo info` |

说明：本仓启用的是 `serde` + `import`，上游 `render`/`export`/`gpu` 的改动不进入本仓构建；
`main` 上 `serde`/`import` 的依赖集合没有新增（`earcut` 仅在 `render` 下）。若未来升级为
`git = "https://github.com/hakanaktt/acadrust", rev = "c5af96adb99b52a05f39b1aed813fc1a46a2b38a"`，
`Cargo.lock` 的 `acadrust` 条目会从 registry 变为 git 源并记录该 rev；其余依赖预计只有
`acadrust` 源变化（未运行 `cargo update`，未验证）。

## 3. 更新决定与依据

**决定：本轮不改依赖（保持 `acadrust = "0.6.9"` registry）。**

理由（按权重）：

1. **不可在约束内验证 `--locked` 构建**。`main` 有 806 个改动文件、+17.3 万行，既不是 release
   也没有新版本号；本仓 `cad-connector-acadrust` 直接依赖大量 acadrust 公开类型，静态比对已发现
   确定的编译破坏点（见 §5）。本轮禁止 `cargo check/test/build`，不具备“改到可编译”的反馈闭环，
   不符合“改动可控且不破坏 `--locked` 构建”的升级门槛。
2. **git 源依赖引入获取风险**：本仓其余依赖全部为 crates.io/path；CI 无 `CARGO_NET_OFFLINE` 的
   普通 job 需要额外拉取 GitHub 仓库，`scripts/lib/wasm-toolchain.sh` 使用 `--offline` 的
   cargo tree 守卫要求本地已缓存该 git 源，离线打包/冷启动构建的复现性变差。
   `Cargo.lock` 记录 rev 可保证版本固定，但不能免除抓取。
3. **净收益不匹配成本**：本仓待办里的大多数“受 acadrust 限制”项在 0.6.9 已有对应 API/模型
   （见 §7），升级只带来少量保真修复（ATTDEF 多行、XREF 层/线型行辅助、DSTYLE 覆盖、下存注释性
   对象读取重建、当前命名打印样式句柄、若干导出修复）。这些可以等上游发版（0.7.0 或 0.6.10）
   或由专门的、允许编译的升级轮完成。
4. **行为变更会影响现有测试/渲染**：`Tolerance::new()` 不再填 `0.18/0.09`，
   而本仓 `crates/cad-connector-acadrust/src/primitives/polyline_semantics.rs::tolerance_frame`
   在 `text_height <= 0` 时回落 `2.5`，升级会改变 TOLERANCE 显示高度（应从 DIMSTYLE 解析）；
   `DimStyle::new()` 默认值改变会改变本仓 `export/dimension.rs::dimstyle_entry` 未显式赋值的字段；
   GDT 常量值变化会改变现有生成文本。需要同步测试基线与渲染逻辑，不能顺手升。

### 3.1 若未来升级：推荐的适配步骤（供后续轮）

1. 先建立编译基线（主控/独立 lane 运行 `cargo check -p cad-connector-acadrust --all-targets --locked`
   与 workspace check），不要与特性开发混在一个提交。
2. 适配 `ObjectType` / `AssociativeData` 等装箱变体（见 §5 清单，约 75 处静态位置）。
3. 适配新增字段/默认值变化（`single_line_value`、`DimStyle::new` 默认值、`Tolerance` 语义、
   GDT 常量、`ShxFont`）。
4. 重跑 `cad-connector-acadrust` 契约测试并逐项更新受影响的 golden（尤其是 DIMSTYLE 默认、
   TOLERANCE、打印样式）。
5. 再按 §8 落地上一轮 pending 特性；能力审计结论以本文件 §7 为依据。

## 4. `Cargo.toml` / `Cargo.lock` 变化

- **无变化**。未运行 `cargo update -p acadrust`（仅在更新依赖时才允许，且本轮不更新）。
- 当前 `Cargo.toml` 第 112 行：`acadrust = { version = "0.6.9", features = ["serde", "import"] }`。
- 当前 `Cargo.lock`：`acadrust 0.6.9`，source `registry+https://github.com/rust-lang/crates.io-index`，
  checksum `a0dcab7f550953dff02252a0b941a47918142097d50071311135253f0c5fd84f`。
- `docs/acadrust-patches.md` 台账仍为“无补丁”；本轮不新增 `[patch]`（AGENTS.md 铁律 1）。

## 5. 上游 `main` 相对 0.6.9 的 API 变化（含本仓适配清单）

以下为静态源码/CHANGELOG 比对结论（未编译验证）。完整 diff 见本地比较命令：
`git -C /tmp/acadrust-main diff v0.6.9^{commit} main -- src`。

### 5.1 已确认会破坏本仓编译的变更（待主控编译后回派）

| # | 变更 | 上游证据 | 本仓调用点（`crates/cad-connector-acadrust/src`） |
|---|---|---|---|
| A1 | `ObjectType` 载荷装箱：`Layout`、`PlotSettings`、`MultiLeaderStyle`、`TableStyle`、`TableContent`、`TableTemplate`、`ObjectContextData`、`Material`、`GeoData`、`SpatialFilter`、`BlockVisibilityParameter`、`Field`、`RegisteredClass`、`ProxyObject` 由 `T` 改为 `Box<T>` | `src/objects/mod.rs:498,512,514,543,565` 等 | 共 **66 处**：`Layout` 16、`MultiLeaderStyle` 21、`TableStyle` 9、`SpatialFilter` 5、`PlotSettings` 4、`TableContent` 4、`Field` 4、`ObjectContextData` 1、`GeoData` 1、`BlockVisibilityParameter` 1；分布在 `entity/table/table_semantics.rs`、`entity/xclip.rs`、`mleader_style.rs`、`builder*.rs`、`tests/`、`tests_*` 等。构造处需 `Box::new`，`clone()` 得到 `Box<T>` 而非 `T`，匹配处需解引用/调整绑定。 |
| A2 | `AssociativeData` 载荷装箱：`ValueDependency`、`GeomDependency`、`SurfaceActionBody`、`Network`、`AnnotationActionBody`、`ConstraintGroup`、`Variable`、`AsmBodyActionParam`、`ArrayActionBody`、`ArrayModifyActionBody`、`ViewRepHatchManager` 改为 `Box<T>` | `src/objects/associative.rs:65,73` 等 | 共 **9 处**：`AssociativeData::ValueDependency` 3、`GeomDependency` 3、`ConstraintGroup` 3（`entity/...` 约束导入/导出相关、`tests_constraints.rs` 等）。 |
| A3 | `ClassObjectData`（9 个变体）、`DynamicBlockData`（20+ 个变体）、`SolidHistoryOperation`（15 个变体）载荷装箱 | `src/objects/class_object.rs`、`src/objects/dynamic_block.rs` | 本仓未直接使用这些枚举（grep 0 处）；仅记录以说明上游变更面。 |
| A4 | `AttributeDefinition` / `AttributeEntity` 新增公开字段 `single_line_value: Option<String>`（serde 默认） | `src/entities/attribute_definition.rs:233`、`src/entities/attribute_entity.rs:77` | 本仓使用 `DxfAttributeDefinition::new(...)` 后逐字段赋值（`export/attribute.rs`），未对该类型做结构体字面量；预计编译通过。若后续新增结构体字面量必须补字段。 |
| A5 | `Tolerance::new()` 初始 `text_height`/`dimension_gap` 由 `0.18/0.09` 改为 `0`；GDT 常量与 `gdt_shapes` 值修正 | `src/entities/tolerance.rs:119`、`CHANGELOG.md` TOLERANCE 条目 | 本仓 `primitives/polyline_semantics.rs::tolerance_frame` 读取 `t.text_height`（<=0 回落 2.5），行为会变化；`tests_display_mline_tolerance.rs` 只构造 `Tolerance::new()` 未断言这两个字段。需要同步改为按 DIMSTYLE（DIMTXT*DIMSCALE/DIMGAP）取尺寸。 |
| A6 | `DimStyle::new()` 的 `Standard` 默认值改为英制默认（`dimdli` 3.75→0.38、`dimgap` 0.625→0.09、`dimexe` 1.25→0.18、`dimexo` 0.625→0.0625、`dimsah` true→false、`dimtad` 1→0、`dimtih/dimtoh` false→true、`dimdec` 2→4、`dimzin` 8→0、`dimaltd/dimalttd` 3→2、`dimtdec` 2→4、`dimtolj` 0→1、`dimtzin` 8→0、`dimpost` `"<>"`→`""`） | `src/tables/dimstyle.rs` diff | 本仓 `export/dimension.rs::dimstyle_entry` 使用 `DimStyle::new(name)` 后仅显式覆盖部分字段；未覆盖字段的写出值会变化，需核对 `tests_dim_style_a1.rs` 与导出快照。 |
| A7 | `ShxFont`/`ShxGlyph` API 破坏：`ShxFont::kind/info/escape_ranges` 字段改方法；`ShxGlyph` 变借用视图；`ShxErrorReason::{GlyphTooLong,BadGlyphName}`、`MAX_GLYPH_BYTES` 删除；`ShxFontInfo.width`、`ShxStrokes.{start,stopped,forgiven}` 新字段 | `src/shx.rs`、CHANGELOG | 本仓未使用 `acadrust::shx`（grep 0 处）；不直接破坏。 |
| A8 | 其它公开签名/枚举变化：`classes::arch::host::objects_owned_by(document, root: Handle)` → `is_root: impl Fn(Handle)->bool`；`TinOperation::Polygon` 改名 `DeleteLines`；Civil 的 `add_right_of_way`/`RightOfWay`/`RowCleanup`、`surface_intersection`/`batter_daylight` 等移除 | 对比脚本 + `src/classes/civil/*` | 本仓未使用 Civil/Arch API（仅通过通用 Entity/Object 处理）；低风险。 |
| A9 | 新增公开字段（加性，但结构体字面量会破）：`HeaderVariables.{current_plotstyle_handle,model_space_ucs_handle,paper_space_ucs_handle,template_description}`、`CadDocument.{last_owner,civil_session_edges,civil_session_crossed}`、`MText.frame_fill_properties`、`Polyline2D.seqend_handle`、`Vertex2D.handle`、`ReadStats.{consumed_source_records,ignored_source_records}`、`DxfWriter.precision` 等 | 各源文件 | 本仓未对这些类型做穷尽式结构体字面量（`CadDocument::new`/`DxfWriter::new` 使用构造器）；编译风险低，但读写数据形状变化需测试覆盖。 |

### 5.2 main 中的功能/保真修复（与 acadrust 通用部分相关，非 Civil）

- **ATTDEF/ATTRIB 多行属性**：新增 `single_line_value`；预 R2018 多行（`<TAG>_001` + `ACAD_MLATT`）
  合并时以 `\P` 连接为 `single_line_value`，DWG 默认 placement 从嵌入 MTEXT 推导；DXF/DWG 写出
  group 1 使用 single-line value，嵌入 MTEXT 只放格式化内容；DXF 读 `single_line_value`。
  （`src/io/dxf/multiline_attributes.rs`、`src/io/dxf/reader/section_reader.rs`、`src/io/dxf/writer/section_writer.rs`、`src/io/dwg/...`）
- **下存注释性对象重建（读）**：DWG/DXF 读取时重建 `AcadAnnotativeDecomposition` /
  `AcadAnnotativeMTextDecomposition`（block 引用、TEXT、MTEXT、dimension、hatch、leader、
  multileader，含 sharded read），并注册对应 context 类。
- **DSTYLE 覆盖**：`DimStyle::with_overrides(&ExtendedData)` 新增，支持按句柄应用
  DIMTXSTY(340)/DIMLDRBLK(341)/DIMBLK(342~344)/DIMLTYPE(345)+DIMLTEX1/2(346~347)；
  `CadDocument::dim_style_in_effect` 用于 explode/维度块/渲染（`src/document/dimension_block.rs`）。
- **XREF**：新增 `CadDocument::add_xref_layer`、`add_xref_linetype`（主机侧 `<xref>|<name>`
  依赖层/线型行）；`render` feature 新增 `CompileOptions::xref_files` 在无文件系统环境按名称
  渲染 xref（含嵌套 16 层/256 图、VISRETAIN 覆盖）——`render` 未启用，本仓不直接用。
- **当前命名打印样式**：新增 `HeaderVariables::current_plotstyle_handle`；DXF 读写 `$CEPSNTYPE`
  (380)/`$CEPSNID` (390)，DWG 读写 CPSNID（CEPSNTYPE=3），保护该句柄不被复用，悬空回退 ByLayer。
- **CTB 头长度上限**：`decompress_ctb` 对宣布超过 4 MiB 文本的 CTB 头先拒绝再解压。
- **表格/标注/其它读写修复**：TABLE 行方向 `rows_flow_up()`；表格块按 `horizontal_direction` 旋转；
  R2010+ cell styles 回填 title/header/data 行的 double-line spacing/border_type；LEADER 钩线
  DXF/DWG 一致与 `hookline_start`；SPATIAL_FILTER inverted clip 读写与 reactors；
  R12 DIMSTYLE 写 5/6/7 组箭头块名；扩展维度保留 AcDbDimension 基组；IMAGE clip group 290；
  DWG 索引缓存保存版本修复；DWG 记录回写保留最终 pad；`audit_header_and_xdata()`；
  Fields 新增 Viewport `AnnotationScale` 属性、内联 `%<\_FldIdx n` 处理；`plot_style::resolve_lineweight`
  在 **0.6.9 已修正**（`N-1`，本文件核对旧源码一致，不是 main 新增）。

## 6. 本仓调用点适配清单（未来升级时回派给主控编译）

- **必须适配（静态已确认）**：
  - `ObjectType::{Layout,PlotSettings,MultiLeaderStyle,TableStyle,TableContent,Field,SpatialFilter,ObjectContextData,GeoData,BlockVisibilityParameter}` 的构造/匹配/clone 共 66 处（§5.1 A1）。
  - `AssociativeData::{ValueDependency,GeomDependency,ConstraintGroup}` 共 9 处（A2）。
- **必须复核行为**：`Tolerance` 尺寸回落（A5）、`DimStyle::new` 默认值（A6）、GDT 常量（A5）、
  DIMSTYLE 导出与导入测试预期。
- **编译后回派的简单机械改动示例**：
  - `ObjectType::Layout(layout)` 构造 → `ObjectType::Layout(Box::new(layout))`；
  - `match object { ObjectType::MultiLeaderStyle(style) => ... }` 中的 `style` 变为 `&Box<MultiLeaderStyle>`，
    需要 `style.as_ref()`/自动解引用核对；`style.clone()` 需 `(**style).clone()` 或改类型；
  - `ObjectType::TableStyle(style)` 匹配在 `entity/table/table_semantics.rs` 中返回 `Option<&TableStyle>`，
    需要 `.as_ref()`。
- **无需修改**：本仓未用 `shx`、Civil、Arch、DynamicBlockData、ClassObjectData、SolidHistoryOperation；
  `AttributeDefinition::new` 路径不受新增字段影响（编译后确认）。
- 适配完成后必须运行（由主控/后续允许编译的 lane）：
  `cargo check -p cad-connector-acadrust --all-targets --locked`、
  `cargo test -p cad-connector-acadrust --locked`、workspace check/测试与 fmt/clippy；本轮 **NOT RUN**。

## 7. 新版支持能力矩阵（此前 pending 项）

状态图例：
- **0.6.9 已有** = 当前依赖已具备该 API/模型，本仓未接入或产品策略未接；
- **main 新增** = 仅 main（未发布）具备；
- **仍需自研** = 上游两版都没有对应模型/API；
- 落地判断：**无 minor** / **需 minor** / **需先升级** / **仍需自研**（按 `.ymodel` 字段/格式影响）。

| 能力项 | 此前缺口（本仓状态） | 0.6.9 上游现状（读 / 写 / DXF / DWG） | main 新增 | 下一轮落地判断 |
|---|---|---|---|---|
| **Fields**（FIELD/FIELDLIST 写入/求值/span/缓存） | minor 72 已建 `tables/fields.json`；`FIELD` 新建、ATTRIB/TABLE 字段、自动 FIELDEVAL/FIELDDISPLAY、嵌套公式 pending；UPDATEFIELD 仅 AcVar Date/Document 摘要 | **0.6.9 已有**：`fields::{NewField, field_spans, evaluate_code(resolve), inline_code, cell_field_text}`；`CadDocument::{set_text_field, set_table_cell_field, attach_attribute_fields(_mapped), update_fields, update_table_cell_fields, refresh_table_formulas, refresh_sheet_set_fields}`；`evaluate_code` 已支持 AcVar/AcDiesel/AcExpr/AcObjProp/AcSm/AcCount 家族；DXF/DWG Field/FIELDList 写出已存在 | 主要 lint/重构；新增 Viewport `AnnotationScale` 属性；内联 `%<\_FldIdx n`/嵌套 marker 处理增强；table block 随方向旋转 | **无 minor 也可扩展**（项目当前把 UPDATEFIELD 限定为 AcVar 子集是产品策略，不是上游阻塞；ATTRIB/TABLE 字段、FIELD 新建在 0.6.9 API 已可做；新建字段/求值 UI 仍自研）。新增 AnnotationScale 属性若采用需等升级/手工实现。 |
| **Sheet Set DST 加密/写/锁** | 当前仅只读投影（`connector/sheet_set.rs` 明确 read-only）；无写/锁 | **0.6.9 已有**：`sheet_set::{encode,decode}` 字节加密、`Element` 树、`SheetSetDatabase::{from_bytes,to_bytes,read,write}` 及 `add_subset/add_sheet/remove/set_file_reference/set_layout_reference/add_sheet_view/...` 编辑辅助；DXF/DWG 通过 xrecord/Field 表达 `refresh_sheet_set_fields` | 仅 unescape/导航字段解析修复 + 护栏；**无锁/密码/检入检出 API** | 加密读写在 **0.6.9 可做**（需 host 文件保存通道/策略确认，无 ymodel minor）；“锁”上游两版均无 → **仍需自研或保持显式 unsupported**。 |
| **DSD / PC3 / DWF** | DSD 只读解析已在项目侧；PC3、DWF/DWFx 底图与导出 pending/拒绝 | **0.6.9**：无 DSD/PC3 模块；DWF 仅 `entities/underlay.rs` 的 Underlay 定义 + `render` feature（当前未启用）内 `render::external::read_dwf` ASCII WHIP 向量子集；无 DWF/DWFx 导出 | **main 无 PC3/DSD**；DWF 仍仅 render 侧 Underlay 读取；无 DWF 导出/写 | 升级不解决；DSD 留在项目侧；PC3/DWF 导出 **仍需自研**。 |
| **plot_style CTB/STB 应用 / PSTYLEMODE** | 只读检视已做（`connector/plot_style.rs` + `STYLESMANAGER`）；应用/输出层做真实颜色·线宽·筛选未接；`PSTYLEMODE` 已有真值字段但无命名表应用 | **0.6.9 已有**：`PlotStyleTable::{from_bytes,to_bytes,to_text,resolve_color,resolve_lineweight,resolve_screening}`；`resolve_lineweight` 的 `N-1` 修复已在 0.6.9；`HeaderVariables::plotstyle_mode` 与 `$PSTYLEMODE` DXF 290 读写已存在；`current_plotstyle_type` 读写已有 | 新增 `current_plotstyle_handle`（DWG CPSNID / DXF `$CEPSNTYPE`380+`$CEPSNID`390）读写与保护；CTB 头大小上限 | **应用本身无需升级**（0.6.9 已给解析值；应用/绘图管道在项目侧，无 minor）；**当前命名打印样式句柄保真需先升级**。 |
| **ATTDEF 多行（AFLAGS bit32 / MTextFlag / embedded_mtext）** | 领域模型/导入导出尚不支持多行属性；此前静态只保留文本 | **0.6.9 已有**：`AttributeDefinition/Entity::{is_multiline,line_count,mtext_flag(MTextFlag 0/2/4),embedded_mtext}`；DXF 读组 71 的 `MTextFlag` + Embedded Object（AC1032+ 写）；DWG `att_type`；`io/dxf/multiline_attributes.rs` 有预 R2018 行合并辅助。**缺失**：`single_line_value`、group 1 single-line 语义、MTEXT 推导 placement。`AttributeFlags` 只有 1/2/4/8/16/128 位，无 bit32（两版均无独立 bit32 字段） | **main 新增**：`single_line_value`（结构体新字段）；预 R2018 合并写 single-line value + placement；DXF/DWG 写出 group 1 取 single-line/去格式文本；嵌入 MTEXT 仅放格式化内容 | 基本多行模型/读写可在 0.6.9 起步，但完整保真（尤其预 R2018、单行值）**需先升级**；项目领域/ymodel 落地需 **minor**（新字段/嵌套 MTEXT）；bit32 若指 AFLAGS 标志位，上游两版均未建模 → 需确认/自研。 |
| **DimStyle A2 字段** | A1（minor 71）已落地 12 项；A2 约 25 个控件（备用单位、公差、箭头块、线型/线宽、注释性等）pending；DimStyle 49 控件盘点 | **0.6.9 已有**：`tables::DimStyle` 85 个公开字段与 main **完全一致**（`dimalt/dimaltf/dimaltd/dimaltu/dimalttd/dimaltrnd/dimapost/dimaltz/dimalttz/dimtol/dimlim/dimtp/dimtm/dimtdec/dimtfac/dimtolj/dimtzin/dimblk*/dimldrblk/dimltex_handle/dimlwd/dimlwe/annotative/...`）；DXF/DWG DIMSTYLE 读写已支持 | **无新增 DimStyle 字段**；新增 `DimStyle::with_overrides` + `CadDocument::dim_style_in_effect`；但 `DimStyle::new()` 默认值改英制（行为风险） | A2 字段绝大多数在 **0.6.9 可做**（需 minor 73 及领域/UI 模型）；DSTYLE 实体级覆盖需先升级或自研；上游两版都无 `DIMBREAK`(break size) / draw-frame / sub-unit 等字段 → 这些仍自研或保持 pending。 |
| **MLeader 扩展字段** | minor 70 已落地 22 字段；`extendLeader` / `scaleToLayout` pending | **0.6.9 已有**：`entities::MultiLeader` / `objects::MultiLeaderStyle` 含 22 扩展字段；`extend_leader_to_text` 在 `MultiLeaderAnnotContext`；`style` 无 `extendLeader` 字段/组码 | main 对 multileader/multileader_style 只有 lint/格式重构（同字段；`then_some` 等），无新字段/新 API | **无升级收益**；`extendLeader` 无上游存储 → 仍需自研/保持 pending；`scaleToLayout` 为派生布局策略，非上游字段。 |
| **TableStyle Text Angle / 边框 Linetype / Annotative** | Round 69 已做 Direction + 行 Format；Text Angle、边框 Linetype、Annotative、图纸级样式表 pending | **0.6.9**：`TableStyle.annotative` **已存在**（XDATA `AcadAnnotative`）；`RowCellStyle` 无 text angle；`TableCellBorder` 有 `property_flags`(含 `LINE_TYPE` 位)/`border_type`(Single/Double)/`line_weight`/`color`/`is_invisible`/`double_line_spacing`，**无 linetype 句柄/名称值**；单元格级 `entities::table::CellStyle.rotation` 存在（实体级，不是行样式） | main 仅修 DXF：从 R2010+ cell styles 回填行边框 double-line spacing / border_type（`fill_row_borders_from_cell_styles`）；`rows_flow_up`；无 text angle/linetype 字段 | Annotative 在 **0.6.9 可做**（无 minor 或仅模型/UI 小改动）；Text Angle(行级)/边框 Linetype 上游两版无存储 → **仍需自研**（且 DXF 组码不往返，调研 46 已记）；图纸级样式表同样自研。 |
| **DXF/DWG 导出（样式/线型/表格/字段）** | 导出链已接 DXF/DWG 写出；存在若干写回保真实缺口 | **0.6.9 已有**：DxfWriter/DwgWriter 全量写出；`fields` 写 FIELD/FIELDList（`set_text_field`）、`DIMSTYLE`/`STYLE`/`LAYER`/`LTYPE`/`TABLESTYLE`/`TABLE`/多行 ATTDEF 等 | main 修复：R12 DIMSTYLE 5/6/7 组、扩展维度 AcDbDimension 基组、IMAGE clip 290、ByBlock 材质/阴影显示、实体材质、当前打印样式 CPSNID、DWG 索引缓存保存版本、DWG 记录最终 pad、R12 paper space viewport/二进制、扩展字典线性查找等 | 导出链本身 **0.6.9 可用**；上述保真修复需升级才能直接获得（或自研绕过）；无新 minor。 |
| **XREF Attach/Bind 辅助** | 只读/Reload/Detach/Path/Unload 已做；ATTACH/Bind pending（阻塞在命名/层表/写路径） | **0.6.9 已有**：`Block`/`BlockRecord` 的 xref 字段（`is_xref`/`xref_path`/`is_xref_overlay`/`is_xref_unloaded`）、`entities::block::Block::with_xref_path`、`nested_copy::{NestedCopyMode::Bind}` 重命名辅助；无主机层/线型行辅助函数 | **main 新增** `CadDocument::add_xref_layer`、`add_xref_linetype`（依赖层/线型命名与 xref 关联）；`render` 的 `CompileOptions::xref_files` | `nested_copy::Bind` 在 0.6.9 已可用；Attach 的层/线型行辅助**需先升级**（或自研同名逻辑，minor 视持久化）；渲染侧嵌套 xref 需 `render` feature（0.6.9 无）与本项目无关。 |
| **其他（顺带扫到的升级收益/变化）** | annotative 仅 TEXT/MTEXT 精确，其它 Partial；XCLIP/LEADER/Table 方向等既有实现 | 0.6.9 有基本 SPATIAL_FILTER、Underlay、Table、Leader hookline 字段 | main：下存注释性对象读取重建（block/text/mtext/dim/hatch/leader/mleader）；`SPATIAL_FILTER` inverted clip（`InvertedClip`）读写与 reactors；LEADER 钩线 DXF/DWG 一致与 `hookline_start`；Table `rows_flow_up`；Audit 新检查；`DrawOrder`/材质等 | 注释性读回保真、XCLIP 反转裁剪、LEADER 钩线 **需升级**；其余多为项目侧消费或低优先。 |

## 8. 推荐下一轮 2–3 个“因升级可解”的特性（前提：先完成升级与编译适配）

> 注意：本轮**不升级**；以下只有在后续单独升级轮把依赖固定到 `main` 某 rev（或等上游发版）
> 并通过 `--locked` 编译后才会解锁。若坚持 0.6.9，可先做 §7 中标注“无升级可做”的项
> （DimStyle A2 字段、ATTRIB/TABLE 字段、SheetSet 写、CTB/STB 应用、TableStyle Annotative 等）。

1. **ATTDEF/ATTRIB 多行属性完整往返（建议 minor 73）**
   - 依赖 main 的 `single_line_value`、预 R2018 `ACAD_MLATT` 合并、DXF/DWG group 1 single-line 值、
     嵌入 MTEXT placement 推导；0.6.9 只能到 `is_multiline`/`embedded_mtext` 基本层，无法保真
     “单行值 + 格式化 MTEXT”分离。
   - 落地面：`cad-domain`/`cad-db` 属性定义与明细增加多行/嵌入 MTEXT（或冻结 MText 快照）、
     connector 导入/导出、`tables`/`.ymodel` minor、`ATTDEF` 编辑/显示（可选）。
2. **XREF ATTACH 的依赖层/线型行与命名（无 minor 或小 minor）**
   - 使用 main 的 `CadDocument::add_xref_layer` / `add_xref_linetype` 生成主机侧
     `<xref>|<name>` 层/线型行并绑定 `xref_block_record_handle`；配合已有 `nested_copy::Bind`
     完成 ATTACH/Bind 后续片。0.6.9 缺这两个辅助，需要自己重写同逻辑（易错）。
   - 落地面：`cad-connector-acadrust/src/xref/*`、`-XREF ATTACH`/`BIND` 命令与 undo/重开。
3. **当前命名打印样式保留 + DSTYLE/维度覆盖保真（无 minor 或小 minor）**
   - main 的 `HeaderVariables::current_plotstyle_handle`（CPSNID + DXF 380/390）让
     `PSTYLEMODE=0` 的当前命名打印样式在 DXF/DWG 往返不丢；`DimStyle::with_overrides` /
     `dim_style_in_effect` 支持按句柄应用 DIMTXSTY/DIMBLK/DIMLTYPE 覆盖（维度块重建/渲染）。
   - 落地面：`connector/plot.rs`/`plot_style.rs` 与 `dimension/*` 的 DSTYLE 解析；可与
     “plot_style 应用/PSTYLEMODE” 或 “DimStyle 实体覆盖” 合并成一轮。
   - 备选第 3 项：**下存注释性对象读取重建**（main 对 block/text/mtext/dim/hatch/leader/mleader
     的早期格式分解读取自动合并），可显著减少 annotative 导入 `Partial` 面。

**不升级也可先做的（0.6.9 已支持，按 pending 优先级）**：
- DimStyle A2 字段（基于现有 85 字段与 DXF/DWG 读写；minor 73 计划）。
- Fields 的 ATTRIB/TABLE 字段与 `FIELD` 新建（`attach_attribute_fields`/`set_table_cell_field`/
  `NewField`/`set_text_field` 已存在；需领域模型/UI，无/小 minor）。
- Sheet Set DST 加密写/编辑（`to_bytes`/`write`/`add_sheet` 等已存在；需 host 保存路径与策略，
  锁/密码仍自研或显式拒绝）。
- CTB/STB 应用到出图（使用 `resolve_color/resolve_lineweight/resolve_screening`；已修 N-1）。
- TableStyle Annotative（`TableStyle.annotative` 已存在；模型/UI 接入即可）。

## 9. 未验证 / 风险

- **NOT RUN**：未运行任何 `cargo check/test/build`、`npm test/build`、`tsc`、fmt/clippy；
  未运行 `cargo update -p acadrust`（本轮不改依赖）。所有“可编译/可落地”均为静态分析结论，
  以未来主控编译与契约测试为准。
- **上游 main 为浮动开发分支**（非 tag/非 crates.io 发布，`Cargo.toml` 版本仍写 `0.6.9`）；
  若改 pin rev 需锁定 `c5af96adb99b52a05f39b1aed813fc1a46a2b38a`，并注意后续 main 继续变动。
- **git 依赖获取**：离线/受限网络环境需预缓存 git 源；`--locked` 只锁 rev 不保证可 fetch。
- **静态比对局限**：未枚举所有私有/内部 trait 变化与行为细节；§5 基于公开类型/函数签名与
  CHANGELOG 摘录；`ObjectType`/`AssociativeData` 装箱与默认值变化已确认，其它潜在编译问题需
  真实 `cargo check` 暴露。
- **本仓能力判断**以当前 worktree 代码（base `251265218`，FORMAT_MINOR 72 语境）为准；
  生产/发行说明与用户可见文案不在本审计范围。
- 5 条主要证据文件：`/tmp/acadrust-main`（upstream main clone，HEAD `c5af96a`）、
  `/home/zenglanmu/.cargo/registry/src/rsproxy.cn-e3de039b2554c837/acadrust-0.6.9`（当前依赖源码）、
  GitHub Releases/Tags/API、本仓 `Cargo.toml`/`Cargo.lock`、本仓 `crates/cad-connector-acadrust` 静态 grep。

## 10. 参考链接与命令（复核用）

- 上游仓库：<https://github.com/hakanaktt/acadrust>
- Releases：<https://github.com/hakanaktt/acadrust/releases>
- v0.6.9 release/tag：<https://github.com/hakanaktt/acadrust/releases/tag/v0.6.9>
- compare：<https://github.com/hakanaktt/acadrust/compare/v0.6.9...main>
- crates.io：<https://crates.io/crates/acadrust/0.6.9>
- 复核 diff（本地 clone 后）：
  ```bash
  git diff --stat v0.6.9^{commit} main
  git diff v0.6.9^{commit} main -- Cargo.toml src/fields.rs src/plot_style.rs src/sheet_set.rs \
    src/tables/dimstyle.rs src/entities/attribute_definition.rs src/objects/mod.rs src/objects/associative.rs
  ```
- 本仓调用点统计（只读 grep）：
  ```bash
  grep -rn "ObjectType::\(Layout\|PlotSettings\|MultiLeaderStyle\|TableStyle\|TableContent\|TableTemplate\|ObjectContextData\|Material\|GeoData\|SpatialFilter\|BlockVisibilityParameter\|Field\|RegisteredClass\|ProxyObject\)" \
    crates/cad-connector-acadrust/src | wc -l   # 66
  grep -rn "AssociativeData::\(ValueDependency\|GeomDependency\|ConstraintGroup\)" \
    crates/cad-connector-acadrust/src | wc -l   # 9
  ```
