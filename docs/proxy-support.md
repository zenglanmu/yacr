# 代理支持（解码证据表 + 失败闭合契约）

`ProxyPlayer`/`ProxyRecordDecoder` 只消费实体的**公开代理图形字节**。connector 用
acadrust 0.7.0 的 `EntityType::proxy_graphics_bytes()` 选择字节来源：`ACAD_PROXY_ENTITY`
的 `ExtendedEntityData::Proxy.graphics` 优先，其次 `common.graphic_data`（DXF 92/310、DWG
graphic data）；空字节计为“没有”；同一实体只回放**一份**，不会把两处字节各画一次。
`raw_dwg_data` 从不当作代理缓存回放（`ProxyPlayer::inspect_raw_dwg` 显式返回
`Unverified`，不尝试解释）。

> 状态：**契约框架 + 合成测试**，**没有真实厂商样本**，因此不声明与天正/探索者
> 任何版本兼容。合成数据只能证明“我们自己按文档布局的编解码自洽”和“失败闭合”，
> 不能证明厂商格式正确。本轮新增的类型化记录布局取自 acadrust 0.7.0 公开源码
> `entities/proxy_graphics/records.rs`、`lwpolyline.rs`；connector 测试的输入字节由
> acadrust 0.7.0 自己的 `CheckedProxyGraphics::encode_checked` 生成，仍是**合成**输入。

## 1. 记录布局（framing）——证据

布局与 acadrust 0.6.5 `entities/proxy_graphics.rs` 的 `ProxyGraphics::decode`（该文件与 0.6.3 逐字节相同）
一致（同源 crate 公开实现）：

```text
u32 total_size        （含 8 字节头）
u32 record_count
重复 record_count 次：
  u32 record_size     （含 8 字节记录头）
  u32 record_type
  [u8; record_size-8] payload
```

来源：`acadrust-0.6.5/src/entities/proxy_graphics.rs`，
`ProxyGraphics::decode` / `encode`（常量 `HEADER_SIZE=8`、
`RECORD_HEADER_SIZE=8`、`UNICODE_TEXT_FIXED_SIZE=96`）。
本仓库复刻该布局并加严校验（见 §3）。acadrust 0.7.0 的 `checked.rs` 同样使用
`HEADER_SIZE=8` / `RECORD_HEADER_SIZE=8`，并把整条流的字节/记录数上限设为
`MAX_PROXY_GRAPHICS_BYTES = 1 MiB`、`MAX_PROXY_GRAPHICS_RECORDS = 65 536`，把
transform push（类型 29/30）嵌套上限设为 `MAX_PROXY_TRANSFORM_DEPTH = 16`。
本仓的字节/记录预算仍由 `DecodeLimits` 配置（`max_bytes`、`max_records`、`max_vertices`、
`max_stack_depth`；connector 把 `max_bytes` 设为导入文件预算），**不等同于**上游的
1 MiB/65 536；transform 嵌套默认上限与上游一致为 16（`DecodeLimits::max_transform_depth`）。

## 2. 逐 opcode 证据表

图例：**几何** = 产出 `SemanticGeometry`；**保留** = 按证据完整校验布局后原样保留到
`ProxyOutput.retained`（`RetainedRecord { record_type, name, reason, data }`）并记一条
具名 `Partial` 原因；**拒绝** = `CorruptData`/`Unsupported`，回放停止、原始 payload 进
`ProxyOutput.unsupported`。

| record_type | 含义（acadrust 0.7.0 名称） | 证据（`records.rs`/`lwpolyline.rs`） | 本仓库行为 | 状态 |
| --- | --- | --- | --- | --- |
| 1 | `Extents` | `1 => C::Extents([point, point])` | 校验两点 → 保留（元数据，不画几何） | 证据支持（无渲染目标） |
| 2 | `Circle` | `2 => Circle { center, radius, normal }` | 半径 > 0 且法向非零 → `SemanticGeometry::Circle`；否则保留并 `Partial`（不猜测） | 证据支持（几何） |
| 3 | `Circle3` | `3 => Circle3(3 points)` | 校验三点 → 保留（不做三点定圆转换） | 证据支持（无转换） |
| 4 | `CircularArc` | `4 => CircularArc { center, radius, normal, start_direction, sweep_angle, arc_type }` | 校验全部字段（含有限数）→ 保留 | 证据支持（无渲染目标） |
| 5 | `CircularArc3` | `5 => CircularArc3 { points, arc_type }` | 校验 → 保留 | 证据支持（无渲染目标） |
| 6 | `Polyline` | `6 => Polyline(Vec<Vector3>)`（count + 点） | ≥2 点 → `SemanticGeometry::Polyline`（开放、无 bulge、宽 0）；<2 点 → 保留 + `Partial` | 证据支持（几何） |
| 7 | `Polygon` | `7 => Polygon(Vec<Vector3>)` | 校验 → 保留（填充多边形不当作轮廓冒充） | 证据支持（无渲染目标） |
| 8 | `Mesh` | `8 => Mesh { rows, columns, vertices, traits }`（`rows*columns` 个点，余下字节为 traits） | 行/列 ≥2 时按 M×N 网格三角化为 `SemanticGeometry::Mesh`，**不是**精确 B-Rep；恒记具名 `Partial`；`rows/columns < 2` → 保留 + `Partial`；非空 traits 原样保留到 `retained`，不应用 | 证据支持（显示网格，Partial） |
| 9 | `Shell` | `9 => Shell { vertices, face_list, traits }`（face list：每面 `count` + `count` 个索引，负 count 为洞环） | 校验 face list 结构、索引越界 → `CorruptData`；无洞的 ≥3 边面按扇形三角化为 `SemanticGeometry::Mesh`，**不是**精确 B-Rep；恒记具名 `Partial`；带洞面整面不画（不把洞填实）并记 `Partial`；<3 顶点面跳过并记 `Partial`；无三角面 → 保留 + `Partial`；非空 traits 保留不应用 | 证据支持（显示网格，Partial） |
| 10/11 | `LegacyText` | `10/11 => LegacyText { position, normal, direction, text: Vec<u8>, height, width_factor, oblique_angle, styling }` | 按布局校验（字节串以 `0` 终止并 4 字节对齐；11 另有 declared_length/processing_mode/flag/font 字节串）→ 保留；文本是代码页相关字节，不猜 UTF-8/替换字符 | 证据支持（保留，Partial） |
| 12 | `XLine` | `12 => XLine([Vector3; 2])`（过两点的无限直线） | 两点不同 → `SemanticGeometry::Line` 取存储的两点线段并记具名 `Partial`（无限直线未裁剪）；两点重合 → 保留 + `Partial` | 证据支持（有限线段近似，Partial） |
| 13 | `Ray` | `13 => Ray([Vector3; 2])`（从第一点经第二点） | 同 12：`Line` 取存储的两点线段（从基点出发的有限段）并记具名 `Partial`；重合 → 保留 + `Partial` | 证据支持（有限线段近似，Partial） |
| 14 | `ColorIndex` | `14 => ColorIndex(u32)`，值必须 ≤256 | 校验 → 保留（解码后的几何没有逐图元颜色渲染目标） | 证据支持（保留，Partial） |
| 16 | `LayerIndex` | `16 => LayerIndex(u32)` | 校验 → 保留（无图层渲染目标） | 证据支持（保留，Partial） |
| 18 | `LineTypeIndex` | `18 => LineTypeIndex(u32)` | 校验 → 保留（无线型渲染目标） | 证据支持（保留，Partial） |
| 19 | `SelectionMarker` | `19 => SelectionMarker(u32)` | 校验 → 保留（选择标记不渲染） | 证据支持（保留，Partial） |
| 20 | `Fill` | `20 => Fill(bool)`，payload 1=true / 2=false | 更新回放状态的 `fill`（与 21 同类的状态应用），不产几何；其它值 → `CorruptData` | 证据支持（状态） |
| 21 | `FillOff` | acadrust 仅当 payload 为空时类型化 | 空 payload → 置 `fill=false`；非空 payload → **Unsupported**（保留原字节，不猜测） | 证据支持 |
| 22 | `EncodedColor` | `22 => EncodedColor(u32)` | 校验 → 保留（无颜色渲染目标） | 证据支持（保留，Partial） |
| 23 | `LineWeight` | `23 => LineWeight(i32)` | 校验 → 保留（无线宽渲染目标） | 证据支持（保留，Partial） |
| 24 | `LineTypeScale` | `24 => LineTypeScale(f64)` | 校验有限数 → 保留（无线型比例渲染目标） | 证据支持（保留，Partial） |
| 25 | `Thickness` | `25 => Thickness(f64)` | 校验有限数 → 保留（无厚度渲染目标） | 证据支持（保留，Partial） |
| 26 | `PlotStyleName` | `26 => PlotStyleName(rest bytes)` | 原样保留 payload + 具名 `Partial`（无打印样式渲染目标） | 证据支持（保留，Partial） |
| 27 | `PushClip` | `27 => PushClip(rest bytes)` | 原样保留 payload + 具名 `Partial`（无裁剪渲染目标） | 证据支持（保留，Partial） |
| 28 | `PopClip` | `28 => PopClip`（payload 必须为空） | 保留（空 data）+ 具名 `Partial`（无裁剪渲染目标）；非空 payload → `CorruptData` | 证据支持（保留，Partial） |
| 29 | `PushTransform` | `29 => PushTransform([f64; 16])`（16 个有限数） | 校验矩阵 → 保留 + 具名 `Partial`（变换状态**不应用**到后续几何）；计入 transform 嵌套深度 | 证据支持（保留，Partial） |
| 30 | `PushTransform2` | `30 => PushTransform2(rest bytes)` | 原样保留 payload + 具名 `Partial`（变换状态不应用）；计入嵌套深度 | 证据支持（保留，Partial） |
| 31 | `PopTransform` | `31 => PopTransform`（payload 必须为空） | 保留（空 data）+ 具名 `Partial`；递减嵌套深度；非空 payload → `CorruptData` | 证据支持（保留，Partial） |
| 32 | `PolylineWithNormal` | `32 => PolylineWithNormal { vertices, normal }` | 校验 → 保留（normal 未应用，不冒充世界坐标几何） | 证据支持（保留，Partial） |
| 33 | `LwPolyline` | `33 => LwPolyline(ProxyLwPolyline)`：`u32` 位流长度 + DWG 位编码（bit short/long/double/default double），flags 512 为闭合，位 1/2/4/8/16/32/1024 表示可选字段 | 位流严格按 `lwpolyline.rs` 解码；≥2 点 → `SemanticGeometry::Polyline`：点经 OCS arbitrary-axis 帧映射到 WCS、elevation 应用到 OCS 法向、-Z 挤压按镜像规则翻转 bulge 符号、闭合位保留、统一宽度；未建模字段记具名 `Partial`（逐点起止宽度/taper、负宽度、非零厚度、vertex id、未知 flag 位、bulge 数量不符、零挤压按 +Z）；<2 点 → 保留 + `Partial`；位流截断/计数越界/非有限值/尾随超过 3 字节 → `CorruptData` | 证据支持（几何；未建模字段 Partial） |
| 36 | `UnicodeText` | acadrust `decode_unicode_text`：96 字节定长前缀（position/normal/direction + height/width_factor/oblique）+ UTF-16LE，`0x0000` 终止，4 字节对齐 | 严格按该布局解码；96 字节内任一字段非有限、缺终止符/奇数尾字节/非法 UTF-16、长度不是 `align4(96+2*(terminator+1))` → **Corrupt**（保留原字节） | 证据支持（本仓库比 acadrust 0.6.x 更严，对齐 0.7.0 checked 校验） |
| 38 | `StyledUnicodeText` | `38 => StyledUnicodeText(ProxyStyledUnicodeText)`：position/normal/direction、UTF-16 文本、declared_length/processing_mode、height/width_factor/oblique/tracking、5 个 text flag + bold/italic、charset/pitch_family、family/font/big_font | 按布局完整校验（declared_length 与文本 UTF-16 长度一致，flag 仅 0/1，字节/字符串 4 字节对齐）→ 保留（样式化文本不渲染） | 证据支持（保留，Partial） |
| 51 | `Compatibility51Zero` | `51 if bytes == [0,0,0,0]` | 恰好 4 个零字节 → 保留 + 具名 `Partial`（不声称渲染器无操作）；其它 payload → `CorruptData` | 证据支持（保留，Partial） |
| 其他 | 未类型化 | acadrust 归为 `ProxyRecord::Unknown` / `CheckedProxyGraphicRecord::Unknown` | **Unsupported**，`ProxyOutput.unsupported` 保留原始 payload；回放停止 | 未支持，明确建模 |

**合成测试边界**：XLine/Ray 的两点线段、LwPolyline 的 OCS 映射与 bulge 翻转、Mesh/Shell 的三角化、
状态指令的保留与 `Partial` 均由本仓合成字节验证；没有真实 vendor 缓存证明这些记录在厂商流里的
实际语义/组合。

**仍是猜测/未支持，必须保持显式**：

- 表中未列出的 opcode（包括本仓是否有别的厂商私有记录）：一律 `Unsupported` 并保留原始字节，
  回放停止。**禁止**按“看起来像”推测顶点。
- 类型 1/3/4/5/7/10/11/14/16/18/19/22/23/24/25/26/27/28/29/30/31/32/38/51：布局已按证据校验并
  保留数据，但**没有渲染目标**（样式/裁剪/变换/旧文本/多边形/圆弧等不画、不应用）。它们使流
  降级为具名 `Partial`，**不得**报告为 `Complete`。
- `Transition`/变换：类型 29/30 的矩阵不作用于后续几何；含 PushTransform 的流中几何按源坐标
  绘制并标注 `Partial`（含“变换状态未应用”）。类型 27/28 的 clip 同理。
- `Mesh`/`Shell`：只作为显示网格（`SemanticGeometry::Mesh`），**不是精确 B-Rep**；带洞面整面跳过
  （不把洞填实），traits 不应用。不得写成精确几何或 B-Rep。
- `raw_dwg_data`：独立于代理图形字节，需另设样本验证的解析器；当前只报告 `Unverified`。
- 天正/探索者兼容性：**无真实样本，不声明**。`PROXYGRAPHICS=1` 只能由具备
  生成能力的源软件重新保存，本应用不能恢复不存在的数据。
- connector 的代理路径仍只用于没有语义几何的实体（`EntityType::Unknown(_)` 任意类名，以及
  `ACAD_PROXY_ENTITY` / `ExtendedEntityData::Proxy`）；带语义表示的已知实体仍画语义几何，其
  `graphic_data` 不叠加，避免重复绘制。字节来源用 `EntityType::proxy_graphics_bytes()` 的同一顺序
  （实体保存的 `Proxy.graphics` 优先于 `common.graphic_data`），只回放一次。

## 3. 失败闭合（fail-closed）契约

任何无法**按证据**完整解码的记录，都不允许产出“部分正确”的几何。实现规则：

1. **记录边界**（`metafile::decode`）：`record_size < 8`、`total_size` 撒谎、
   记录越界、记录列表未填满文件、payload 超过 `max_bytes`，全部报错
   （`CorruptData`/`Unsupported`），不返回部分记录。
2. **未知 opcode**：`Unsupported`；其后状态不可信 → 回放停止，原字节进入
   `ProxyOutput.unsupported`，完整性降级为 `Partial`/`Missing`。
3. **畸形记录**：定长不足、缺 `0x0000` 终止符、奇数尾字节、非法 UTF-16、
   非有限 f64、字段长度/计数不匹配、类型化命令的尾随字节（类型 33 的 4 字节对齐填充除外）、
   Shell 索引越界、LegacyText/StyledUnicodeText 的非法 enumerator/长度、类型 51 非四零、
   Circle/ColorIndex/Fill 非法值 → `CorruptData`；同样保留原字节、停止回放。
4. **顶点预算**：单条记录产出的顶点数在**写出之前**校验；超限则该记录几何
   整体**丢弃**（此前版本会把超限几何 append 进输出，属缺陷），结果为
   `Partial`/`Missing`。类型 33 在解析位流前按 `max_vertices` 与位流最小位数检查计数，避免超大分配。
5. **记录数预算**：`max_records` 在回放循环与 framing 两处都生效。
6. **递归/调度深度**：`max_stack_depth` 约束解码器链长度（`with_decoder`
   可无限追加，是本 crate 唯一真正无界的派发路径）；超限 → 拒绝并保留原文，
   不再继续咨询更深链路。
7. **变换嵌套深度**：类型 29/30 push、31 pop 维护 `ReplayState::transform_depth`；超过
   `DecodeLimits::max_transform_depth`（默认 16，与上游 `MAX_PROXY_TRANSFORM_DEPTH` 一致）→
   该 push 记录进 `unsupported`、`proxy.limit` 诊断、回放停止（`Partial`/`Missing`）。
8. **字节预算**：`max_bytes` 在 `replay`（整体）与 `metafile::decode`
   （单记录 payload）两处校验；类型化记录解码器入口也复查单记录 `record.data.len()`。

**原始字节保留**：`ProxyOutput.unsupported: Vec<UnsupportedRecord>`
（`record_type`、`reason`、`data`）保存被拒记录的精确 payload，供后续证据收集，
不重新解析缓存。**已解码但无渲染目标**的记录进 `ProxyOutput.retained: Vec<RetainedRecord>`
（`record_type`、`name`、`reason`、`data`），同样保留精确 payload，但回放继续、后续记录仍可信；
`ProxyOutput.completeness` 至少为具名 `Partial`。

## 4. 完整性与来源

- `ProxyOutput.completeness`：全部记录证据解码且完全应用 → `Complete`；有拒绝/超限 →
  `Partial`（已产出几何）或 `Missing`（无几何）；有记录**仅保留数据**（含 Mesh/Shell/状态指令/
  XLine/Ray 的具名损失）且无拒绝 → `Partial(reasons)`；空缓存 → `Missing`。
- `proxy.capture` 诊断记录类名、handle、缓存字节数、源版本。
- 普通语义实体已成功绘制时不得再叠加代理缓存。实现（audit B21，`cad-connector-acadrust`）：
  仅 `EntityType::Unknown(_)` 与 `EntityType::Extended(class_name == "ACAD_PROXY_ENTITY")`
  走代理路径（`proxy_geometry_allowed`）；已知实体（LINE/HATCH/…）只画语义几何，其
  `graphic_data` 不会被叠加，因此不会重复绘制。字节来源按
  `EntityType::proxy_graphics_bytes()`：`ExtendedEntityData::Proxy.graphics` 优先于
  `common.graphic_data`，空字节视为没有；同一实体只回放一次。
- **多片段保留（audit B21 已修）**：`proxy_geometry` 不再 `into_iter().next()`。一次回放
  产出的**全部** `SemanticGeometry` 都保留：单条保持自身，多条包成
  `SemanticGeometry::Compound`，由表示层逐条产出 primitive（例如一个实体里的
  UnicodeText + XLine + LwPolyline）。此前只有第一条存活，其余被静默丢弃。
- **来源与精度标注**：代理实体的 `GeometrySource` 记为 `ProxyCache`（而非
  `Analytic`），经 `cad-db::EntityRenderAttributes` → `DisplayFragment::geometry_source`
  传递；普通语义几何保持 `Analytic`。对应的 `DisplayFragment::precision` 为
  `Precision::Approximate { error_bound: None }`（代理缓存是厂商近似、错误界未暴露），
  语义几何为 `Precision::Analytic`。精度即由该来源区分：代理缓存是近似/不完整证据，
  不是解析解。
- 代理展开进入普通表示/索引/批处理，不为每条指令创建 draw call。

## 5. 测试与样本

- 单元测试（`crates/cad-proxy/src/tests.rs`）：截断记录、无终止符、超限顶点、
  递归炸弹（解码器链）、未知 opcode、已知+未知混合、空缓存、超限输入、
  raw_dwg 不当缓存、**单次回放保留全部几何记录（三条 UnicodeText → 三条）**；
  类型化记录（合成字节）：`typed_xline_and_ray_records_produce_partial_segments`、
  `typed_lwpolyline_decodes_world_and_mirrored_ocs_geometry`、
  `typed_lwpolyline_bulge_count_mismatch_is_named_partial`、
  `typed_mesh_and_shell_records_decode_to_display_meshes_partial`、
  `shell_hole_faces_are_not_filled_and_fail_closed_partial`、
  `typed_state_commands_are_retained_and_mark_the_stream_partial`、
  `typed_circle_polyline_and_fill_records_decode_cleanly`、
  `malformed_typed_payloads_are_corrupt_with_raw_bytes_retained`、
  `transform_nesting_above_the_limit_is_rejected`、
  `unicode_text_requires_the_exact_padded_length`。
- 合成字节语料（`crates/cad-proxy/tests/synthetic_corpus.rs` +
  `fixtures/proxy/*.hex`）：**合成，非厂商证据**，见
  `fixtures/proxy/README.md`（仍是 0.6.x 的 21/36 语料；类型化记录测试用本仓
  `BitWriter`/payload 构造器生成，不依赖真实样本）。
- 导入/表示契约（`crates/cad-connector-acadrust`、`crates/cad-representation`）：
  `proxy_geometry_compound` 保留全部片段、`proxy_geometry_allowed` 只对无语义几何的
  实体放行、代理来源记为 `ProxyCache`、`ByObject/ByLayer/ByBlock` 透明度解析；
  0.7.0 类型化记录导入（`tests_acadrust_070.rs`，输入由 acadrust 0.7.0 的
  `CheckedProxyGraphics::encode_checked` 合成）：
  `proxy_entity_saved_graphics_are_imported_as_geometry`（`ExtendedEntityData::Proxy.graphics`
  经 DXF writer/reader 与真实 importer 产出 XLine 线段 + 闭合 LwPolyline，`Partial`，
  `geometry_source = ProxyCache`，无 `import.proxy_no_cache`）、
  `proxy_graphics_bytes_prefer_the_entity_saved_graphics_over_common_data`（两处字节并存时
  只画实体保存的一份）、`proxy_without_cache_is_reported_and_a_malformed_cache_fails_closed`
  （保留 `import.proxy_no_cache` / `import.proxy_error`）。
- **仍缺**：天正/探索者真实样本（有缓存、无缓存、仅包围盒、不同版本、
  不同实体类别、真实类型化记录组合），以及损坏缓存的授权真实样本。没有这些，兼容性保持未验证。
  多片段保留只证明“我们自己按证据解码的记录不会互相覆盖”，不证明厂商记录的语义。

## 6. 接手清单

必须继续验证：记录边界、长度溢出、记录/顶点/状态栈/变换嵌套限制、格式版本。
后续若引入状态保存/恢复指令的**应用**（颜色/图层/裁剪/变换矩阵到几何），必须维护真实渲染目标
并有公开证据与样本；当前状态指令只做保留 + 具名 `Partial`，不做应用。Mesh/Shell 仍是显示网格，
在不能证明其为精确 B-Rep 前不得提升为精确几何。真实样本到位前，不得把任何厂商格式
标记为已支持。类型 38 `StyledUnicodeText`、10/11 `LegacyText`（代码页解码）、3/4/5 圆弧与 7
多边形、32 `PolylineWithNormal` 的渲染仍未做，保持保留/Partial；`checked_proxy_graphics()` 的
上游 checked 语义已用于对齐布局与 padding 校验，但 connector 的字节选择仍走
`proxy_graphics_bytes()`，解码在 `cad-proxy`（本仓不允许其他 crate 依赖 acadrust）。
