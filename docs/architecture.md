# 架构与公共契约

需求权威：`CAD_IMPLEMENTATION_SPEC.md` v2.0（含 §21 桌面宿主增补）。
当前桌面 UI 决策见 [`docs/adr/0010-react-linux-host.md`](adr/0010-react-linux-host.md)；
原生 Wayland 后端见 [`docs/adr/0011-native-wayland-subsurface.md`](adr/0011-native-wayland-subsurface.md)；
跨宿主合成模型（DOM-on-top、共享层、弹窗层）见
[`docs/adr/0023-dom-on-top-cross-host-composition.md`](adr/0023-dom-on-top-cross-host-composition.md)。

> **迁移状态（2026-10-16，2026-10-23 增补）**：桌面 UI 已迁移为 **React + Tauri 原生宿主**
> （`apps/app-linux`，二进制 `yacr`）；旧 UI crate 与该 UI 工具包依赖已删除。2026-10-23 起合成方向为
> **DOM/WebView 在上、CAD 原生子表面在下**（ADR 0023），React UI 归并到唯一包 `apps/desktop-ui`，
> Tauri 薄壳下沉到新共享层 `cad-desktop-shell`；**X11/XWayland 自 2026-10-24 起走 DOM-canvas**
> （wasm/WebGL2 CAD 会话画进 DOM `<canvas>`，ADR 0024；仅当 WebGL2 不可用才输出
> `yacr: unsupported-runtime: webgl2` + 退出码 6，旧「`unsupported-backend: x11` + 退出码 4」为历史合同）。
> **2026-11-01 起 Android 退出 `dom-canvas` 集合**：`apps/app-android` 是原生 `native-below` 载体
> （原生 `CadSession` 持有 `cad-db`，wgpu/Vulkan 呈现到 WebView 之下的 `SurfaceView`，wasm 会话不实例化；
> ADR 0027）。Windows 宿主已实现但视觉未验证。本文只描述**当前树中真实存在**的 crate 与契约。旧 UI 合成
> （ADR 0002/0003）与实验宿主（ADR 0006）保留为历史记录，见各 ADR 顶部横幅；旧宿主验证证据见
> `docs/validation*.md`（历史，含 NOT RUN 边界）。

数据流：UI/CLI → Application/权限 → Command/DrawingTransaction → DB transaction →
ChangeSet → 查询/历史/依赖失效 → Representation → SceneDelta → Renderer → RenderHost。

已接线：导入→数据库（含 `OPEN` 经真实文件打开漏斗 + XDG portal 选择器）、显示表示→场景→wgpu、
绘图事务→撤销/重做、依赖失效、查询分页、**React/Tauri 宿主 + 原生 GTK/wgpu CAD 分区**
（`apps/app-linux`，见下）。

**未支持/未接线项按当前契约逐项查证，不再笼统断言整类 NotImplemented**：

- 宿主侧**保存/出图/导出**在当前 Linux 宿主显式 `Unsupported`（`apps/app-linux/src/platform.rs`）；
- `SWITCHBACKEND` 经本宿主不可用（显式拒绝，非静默）；
- **3D 观察与 ACIS 子集离散器在核心存在**（`cad-render-wgpu`、`cad-kernel-adapter`）；
  ACIS **已在导入期接线**：`3DSOLID`/`BODY`/`REGION`/`SURFACE` 离散为中性网格后正常显示
  （恒 `Partial`、源 ACIS 不保留，见 `docs/compatibility.md`「ACIS 实体显示状态」）；
  3D 观察**可达且有 GUI 控件**：视图标签的 3D 面板（2D/3D、投影、七种标准视图）+
  命令行 `SWITCH2D3D`、3D 下主键拖动 orbit（`docs/view-3d.md`），并非核心 NotImplemented；
  边界见 `docs/compatibility.md`、
  `docs/view-3d.md`、`docs/kernel-acis.md`；
- ~~当前 GUI 仅 `OPEN`/`FIT` + 原生导航接线；其余命令经真实漏斗显式拒绝，不空成功。~~
  **2026-10-26 更正（原句停在 2026-10-23 DOM-on-top 之前，已过期）**：绘制/编辑、测量、图层与属性
  读写命令均经真实漏斗接线，逐条边界以 `docs/compatibility.md` 为准；宿主侧**保存/出图/导出**在
  Linux 宿主仍显式 `Unsupported`。payload 缺失、Viewer 模式、未支持几何一律**显式拒绝**，绝不空成功。

> 2026-10-05 变更：用户批注子系统整体移除（提交 `0120d09`），`cad-annotations` crate
> 不再存在，F07/F08/F09 退出产品范围。2026-10-16 变更：桌面 UI 迁移为 React/Tauri，见 ADR 0010。

| 层 | 包与关键契约 |
|---|---|
| 领域 | cad-domain：强类型 ID、f64 几何、单位、容差、来源/完整性、TaskStamp |
| 权威数据库 | cad-db：DrawingDatabase/Builder、DrawingTransaction、ChangeSet；BIM 旁表（元素可选 `bim` 块快照、`tables/bim-definitions.json`、`tables/bim-relations.json`，写读两侧预算与严格解码） |
| 数据一致性 | cad-dependencies：DependencyIndex/Invalidation；cad-history：UndoRecord/RecoveryJournal |
| 几何 | cad-geometry：GeometryEngine；cad-kernel-adapter：SolidTessellator/SAT/SAB 隔离、`SolidModeler` 精确建模接缝与 `MeshModeler` 网格布尔/修复接缝；cad-kernel-solidcore：`SolidModeler` 的 solidcore 实现（固定 git revision 55ae49e，唯一允许命名 `solidcore*` 的 crate；中性 `BrepData` ↔ upstream record 双向转换、平面体/基本体/布尔/质量属性；解析曲面 lift（NURBS 载体 + 精确 form/pcurve，P2.1b）与**NURBS 面显示网格器**（`SolidTessellator` 的 `solidcore-tess` 实现，P2.1c-1；只对含 NURBS 面的 body 委派）已落地；圆角仍未实现）；cad-kernel-manifold：`MeshModeler` 的 `manifold-rust` 实现（精确固定 `=0.19.6`，唯一允许命名 `manifold-rust` 的 crate；封闭网格布尔、朝向修复/实体重建；P-MESH-0 接缝与 P-MESH-1a/1b 命令/宿主接线已落地：四个 `native-below` 载体（Linux/Windows/macOS/Android）都注入（Linux 有运行证据，其余仅跨目标编译/契约证据），`dom-canvas` 也注入同一内核但走**同步例外**（inline、阻塞 UI、无中途取消，总三角面 ≤ 200,000，超出按 `mesh.sync_budget` 拒绝））；cad-mesh-edit：无内核共享编辑层（位置焊接拓扑普查、`face_sources` 面区域、面/边移动/推拉/细分/平滑、边界环补洞（非平面投影）；P-MESH-2/3，无 kernel 依赖） |
| 连接器 | cad-connector-core：Importer/ImportRequest/ImportReport、Exporter/ExportJob/CompatReport、ConnectorDescriptor 等格式中立连接器契约、保守格式嗅探（SKP/DGN-V7/OLE/DWG/DXF/STEP/IFC/OBJ/STL/PLY/OFF；SKP 只认固定 32 字节头 `FF FE FF 0E` + UTF-16LE `SketchUp Model`，最先探测；DGN V7 只认固定魔数；OLE/CFB 魔数只说明复合文档，DGN V8 由 `cad-connector-dgn::sniff` 的 `Dgn~H` 根存储判定，否则由 RVT 适配器按流区分项目/家族；STEP 与 IFC 同属 ISO 10303-21，按 `FILE_SCHEMA` 区分）与 `MeshImport` 网格入库脚手架；`cad-app::ConnectorRegistry` 是唯一的格式派发表（每格式一个 `FormatConnector`：descriptor + 可选导入 lane（有序 probes）+ 导出 keys；probe 顺序与导出键仍由 `cad-app` 拥有）；cad-connector-acadrust：acadrust 适配器（DWG/DXF 导入 + 导出）；cad-connector-dgn：Bentley DGN V7/V8（`cadkit-dgn` 0.5.4，MIT OR Apache-2.0，精确固定、只读、未修改）的**矢量文档**适配器（level→Layer、linetype/text style、shared cell→Block/Insert、Line/Polyline/Circle/Arc/Ellipse/Spline/Text/Point 入 `cad-db`；不是网格预览；未知元素/栅格/level 显示标志等显式诊断 + Partial）；cad-connector-step：ISO 10303-21 STEP AP203/AP214/AP242（cadmpeg-codec-step + cadmpeg-ir + cadmpeg-tessellate，B-rep 面片化后入中性网格，含 occurrence 装配定位；对 IFC 字节按名拒绝 `import.step.ifc_schema_refused`，cadmpeg 不接触 IFC）；cad-connector-ifc：IFC2X3/IFC4/IFC4X3（ifc-lite-core + ifc-lite-geometry 28.3.0，MPL-2.0，精确固定版本；product 网格化、placement 烘焙为世界米、`IfcRelVoidsElement` 洞口布尔裁剪、单位 canonicalisation 与显式拒绝通道；IFC4 导出用 `ifc-lite-export` 28.3.0）；cad-connector-mesh：中立网格格式的导入与导出——Wavefront OBJ（tobj）、ASCII/二进制 STL（stl_io），以及 PLY（ASCII/binary_little_endian/binary_big_endian 1.0）与 OFF/COFF（仅 ASCII）的**手写解析器**，不新增第三方依赖；cad-connector-gltf：glTF 2.0/GLB 导入 + 导出（`gltf` 1.4.1 校验 + 手写场景遍历，GLB 与内嵌 buffer 的 JSON `.gltf`）；cad-connector-rvt：Autodesk Revit 项目/项目模板（`.rvt`/`.rte`，`rvt` 0.27.0 Apache-2.0 精确固定版本、**未修改**（启用 `unstable-research` 暴露 `rvt::research`；透明度规则已由上游 0.26.0/0.27.0 提供，`vendor/rvt` 补丁已移除，见 ADR-0035 与 `docs/rvt-patches.md` 的关闭记录））的**预览**适配器（RVT → 内部单缓冲 glTF → 中性网格；逐节点应用世界变换；release 状态作为绘制/拾取能力上限，测量恒 `Unsupported`；`.rfa`/`.rft` 按名拒绝 `import.rvt.family_no_geometry`）；cad-connector-skp：SketchUp 模型（`.skp`，`skpwright` 0.6.0 **GPL-3.0-only** 精确固定版本）的**预览**适配器（stream 容器 3–8/2013–2020 与 ZIP/tagged-record 容器 2026/2027；三角形 + 实例世界变换 + tag 扁平化但遵守可见性 + 材质颜色/不透明度，内嵌纹理导入为基色贴图（UV0），外部路径纹理回退平均色并报 `import.skp.texture_unavailable`；耳切/even-odd 三角化并把失败面记 `import.skp.faces_dropped`；release 状态作为绘制/拾取能力上限，2021–2025 仅容器等价 ⇒ `Unverified`，测量默认 `Unsupported`（只对有存储边的 SKP 载体报 `Partial`，见下）；真实 `MeshEdge` 记录随几何携带（ADR-0049）：每个可见面环每段都有真实记录的材质组升级为 `Body3d`（`SkpPreviewMesh`，三角形显示 + `BodyDisplay.edges` 存边界边），否则保持 `SemanticGeometry::Mesh` 并用 ADR-0045 的派生边界；未被 body 或已三角化面环覆盖的可见记录成为按边材质分组的 `Body3d::Wire`（`SkpPreviewEdges`）；`hidden`/`soft`/不可见图层的边剔除，`smooth` 不做法向平滑，曲线存两点弦，边只作显示/拾取（无 id/子元素与编辑）；吸附/测量按 ADR-0050 的窄声明：只有**实际插入非空 `BodyDisplay.edges`** 的载体报 `measure = Partial`，仅端点/中点，无面/三角/中心/象限/交点与面积/体积，release 天花板只收窄（`Partial` → `Unverified`），ACIS/其它 body 不受影响、仍不可吸附）。SKP 导出（ADR-0051）把所有源写进**一个**合并 root `GeometryRun`（钉死写出器只发第一个 root run），多源时记 `export.skp.entity_grouping_flattened`（`Partial`，实体分组丢失）；无三角形的 wire 体写成自由边（追加自己的端点、不焊接、N−1 链式、默认 flags/layer/material、`curve: None`，零长段 `export.skp.zero_length_edge`，曲线/逐边属性 `export.skp.edge_semantics_not_written`），`export.skp.wire_body_not_written` 退役；mesh 体的 stored 边集仍不复制（逐实体 `export.skp.stored_edges_not_written`）；`cad_app::import::FormatImporter` 是 `ConnectorRegistry` 的 `Importer` 薄包装（按 `FILE_SCHEMA` 把 IFC 路由到 `cad-connector-ifc`）；cad-proxy：ProxyRecordDecoder/ProxyPlayer；cad-resources：ResourceResolver |
| 显示 | cad-representation：ProviderRegistry/DisplayRepresentation；cad-spatial：SpatialIndex/PickHit |
| 场景/GPU | cad-scene：SceneDelta/SceneCache（只追加；删除走宿主 retire）；cad-render-wgpu：Renderer/RenderTarget（唯一依赖 wgpu） |
| 渲染会话 | cad-engine：UI 无关的 RenderSessionHandle、会话状态与 typed render/session protocol；直接依赖 cad-app/cad-db/cad-domain/cad-render-wgpu/cad-representation |
| 工作能力 | cad-measure：MeasurementEngine/SnapCandidate |
| 应用 | cad-app：Document/SessionState/Viewport/Workspace、CommandHandler/Tool |
| 查询 | cad-query：分页查询/Mixed/Unset；BIM 索引按 `(DatabaseId, Revision)` 懒建（category/level/type/material/property，成员 `BimKey`，facet 间 AND / 内 OR、`Eq/Ne/Contains`、term 上限 64） |
| 共享 UI 层 | **cad-ui-core：平台无关的 wire protocol、逻辑布局（layout）、CAD 会话（session，`CadSession`/`CadStatus`/44-command 表）、宿主 admission/error 状态（shell，`ShellState`）、**弹窗纯状态机（popup，`PopupKind`/`PopupAck`/`CadPopup`/allowlist/四触发）**、launch options、i18n 目录、BIM wire（冻结 camelCase 的单一 `cad_bim_query`——页与 facet `summary` 一次返回——与 `cad_select_entities`）；UI 框架与 GPU 无关 |
| 桌面壳共享层 | **cad-desktop-shell：唯一允许依赖 `tauri` 的共享层**——`#[tauri::command]` 薄壳与注册、主窗口/子 webview 构建（init scripts、`start_maximized`）、popup 命令到 `cad-ui-core::popup` 的接线、工具包无关 `threading`、通用证据驱动骨架、参数化平台实现（`ReactFiles`/`ReactSurface`/`ReactConfigStore`）；**禁止** gtk/gdk/gdkx11/ashpd/wgpu/cad-render-wgpu/cad-engine/iced/acadrust |
| 宿主编排 | cad-host：HostCore（命令路由、打开/保存/出图管线、状态推送、导航/绘制 sink）；**不依赖任何 UI 工具包，也不依赖 wgpu/web-sys/Android 类型** |
| 宿主平台契约 | cad-platform：PlatformFiles/ConfigStore/SurfaceSource/FontLoader/Persistence/TaskExecutor/Clipboard/HostLifecycle/RenderHost/**PluginStore** |
| 宿主组合根 | apps：app-linux（GTK/Wayland 平台缝 + 真实 Linux GUI）、app-windows（Win32/WebView2 平台缝，已实现、视觉未验证）、app-macos（AppKit/WKWebView + 原生 CAD 子 NSView + wgpu/Metal，已实现、仅 CI 编译门禁）、app-android（Tauri WebView + 原生 `native-below` CAD 会话，仅编译级证据）、app-web（Tauri/浏览器载体，wasm `dom-canvas` 会话）；**唯一桌面 React UI：`apps/desktop-ui`** |
| 自动化 | cad-diagnostics：统计/脱敏报告；cad-cli-tools：共用 Application 命令路径 |

## 载体（carrier）与 `cad-db` 权威

| `surfaceMode` | 宿主 | `documentOwner` | `cad-db` 唯一权威 | 像素 | 证据等级 |
|---|---|---|---|---|---|
| `native-below` | Linux 原生 Wayland、Windows、macOS、**Android（2026-11-01 起）** | `native` | 原生 `CadSession` | 原生 wgpu presenter 在 WebView/子表面之下（Android：Vulkan → `SurfaceView`） | Linux/Wayland 有界真实 GPU；Windows/macOS/Android 未验收（Android 仅编译级） |
| `dom-canvas` | X11/XWayland、浏览器/Web | `wasm` | 页面内 wasm `CadSession` | wasm/WebGL2 画进 DOM `<canvas>`，无第二原生表面 | 合成夹具 + 有界运行；硬件归属 NOT VERIFIED |

- 载体由 `cad_status.hostProfile { surfaceMode, documentOwner, palettesAvailable, standardViews }`
  **显式声明**（恒在字段）；React 树按数据标志渲染，不按平台分叉。
- **`cad-db` 权威每种载体只有一份**：`dom-canvas` 上 native 壳不得实例化第二份文档、不得镜像/缓存
  文档状态（铁律 8）；`native-below` 上 wasm 会话不得运行（Android 的 `dom-canvas` transport 有
  `surfaceMode` 门）。任何路径都不得同时有两个 presenter 画同一块像素。
- **事件是 push**：共享 `cad_event` 通道推送语义事件与 `status-changed`；`status-changed` 现在只在
  **首次 flush / 语义字段变化**时发送完整状态，`frameCount`/`cursorWorld` 这两个每帧字段改走轻量
  `cursor-changed`。语义事件（命令准入/拒绝、选择、工具步、文档、错误、弹窗、丢事件）另行推送；
  `cad_status` 只用于订阅/bootstrap 与 gap 恢复，**前端不轮询**。revision 现在按**事件**递增，空
  tick 不占 revision。
- 既有不变量（输入单一漏斗、renderer-only wgpu、无整幅回读、单 presenter、弹窗模态围栏）在两种
  载体上都成立，只是像素机制不同。

### 厂商插件管理器（2026-11-05）

插件管理器管理的是**离线解码器 bundle**（内置 `tch` + 用户安装），不是 CAD 文档，也不产生第二份
`cad-db` 或第二套显示权威：

- **`cad-platform::plugins::PluginStore` 是持久化缝**：trait 只传原始 JSON 文本与入口字节，
  不做 wire 解析；路径解析、id 包含检查、symlink 拒绝、4 MiB 上限与原子写（临时文件/目录 +
  rename）都在这一层。`FsPluginStore` 是文件系统实现，`NonPersistentPluginStore` 对每个读写
  返回稳定拒绝 `unsupported-runtime: plugin-store-unavailable`（不发明路径、不伪装成功）。
  这样 `cad-ui-core`（在 `cad-platform` 之上）不需要触碰文件系统，也不产生依赖环。
- **`cad-ui-core::session::plugins` 是纯 wire 模型**：`PluginPolicy`（`version:1` +
  `activeDecoder: "tch" | <id> | null`）、`PluginManifest`（合成/校验）、行/状态/变更结果、
  id 与文件名派生、base64 大小检查、稳定 reason。它没有文件系统、Tauri 或 GPU 访问；manifest
  的 `abi`/`entry`/id 一致性在这里判定。
- **`cad-desktop-shell::plugins` 只做五个命令与启动选择**：它把 `PluginStore` 与纯模型组合成
  `cad_plugin_status/install/enable/uninstall/read_entry`，并根据启动时读到的策略选择
  `sessionActiveDecoder`。没有第三份状态：状态命令和每个变更结果都走同一投影。
- **单解码器、持久化后重启**：策略里只有一个 active decoder；安装/启用/禁用/卸载立即写盘，
  但**不改当前会话**，`restartRequired = activeDecoder != sessionActiveDecoder`。没有热重载、
  没有 live unload；前端只显示宿主返回的 `restartRequired`，不自行猜测。
- **载体权威不变**：只有 `native-below` 提供插件注册表。`dom-canvas`（Linux X11/XWayland、Web）
  的 `cad_plugin_status` 是 `supported:false` + `plugin.unsupported_carrier: dom-canvas`，
  变更拒绝；纯 Web 由 adapter 按名拒绝。两种载体的内置 `tch` 仍 always-on，**不**因插件管理器
  缺位而关闭厂商解析。
- **调用方**：`apps/desktop-ui` 的 `plugins/plugin-manager.ts` 是唯一前端 wire 调用点；
  `host/invoke.ts` 把五个名字列为 shell-only，`web-adapter.ts` 只拒绝、不伪造。安装时的
  Blob URL 导入属于**插件字节校验**，不读 `cad-db`、不改变当前文档。

## 必须保持的边界

- 底图只能由 Builder 导入；领域修改只能通过事务正式提交。会话导航不使文档变脏。
- Document 共享不可变底图；Viewport 保存独立相机，不复制数据库。
- GPU/内核/UI 工具包/平台类型不得进入 domain/db；第三方类型不随意 re-export。
- **外部参照（XREF）按导入期资源处理**：加载器 trait 在 `cad-resources`
  （`XrefFileSource`/`check_xref_path`），桌面文件系统读取与 canonical 包含检查在
  `cad-platform`（`FsXrefSource`），importer 保持无文件系统/wasm-clean，`cad-db` 只保存
  导入期元数据（`ExternalReference`），不做 I/O 或路径解析。
- `cad-engine` 是 UI 无关的渲染会话协调层：直接依赖 `cad-app`、`cad-db`、`cad-domain`、
  `cad-render-wgpu` 与 `cad-representation`；不依赖 `cad-ui-core`/`cad-host`/任何 UI 工具包，
  也不直接依赖 wgpu；wgpu 类型仅由 renderer 通过其 API/re-export 提供。`cad-app` 不依赖 `cad-engine`。
- `cad-ui-core` 位于 UI 无关的应用/宿主契约**之上**（它依赖 `cad-host`，会话包装 `HostCore`）、
  具体宿主**之下**；必须保持 UI 工具包与 GPU 无关（无 wgpu/tauri/gtk/portal/平台类型），
  由 `scripts/check-architecture.py` 强制。它同时是**命令语义的唯一权威**：
  `session::wire` 一条命令一个函数（参数解析 → 共享门（`session::admission` /
  `shell::check_command`）→ 交给宿主的 sink），`AdmissionTarget`/`ControlReads`/`PopupTarget`
  是宿主唯一可插的缝；桌面宿主只提供**有界队列 sink + owner-thread 镜像读**，
  `dom-canvas` 宿主提供**直接调用 `CadSession` 的 sink**。门禁顺序、上限与全部诊断字符串
  都只在 `cad-ui-core`（宿主实现里没有策略）。
- **`cad-desktop-shell` 是唯一允许依赖 `tauri` 的共享层**，位于 `cad-ui-core` 之上、`app-*` 之下；
  非 Linux/Windows 目标编译为空壳（保住 wasm 门禁）。它不依赖 gtk/gdk/gdkx11/ashpd/wgpu/
  cad-render-wgpu/cad-engine/iced/acadrust（脚本强制）。
- **`apps/desktop-ui` 是唯一桌面 React UI 包**：单 React 树、`.native-input` 单一输入漏斗、
  in-DOM 弹窗/菜单；两个宿主的 `tauri.conf.json` 都指向 `../desktop-ui/dist`，**不得**再复制第二套 UI。
- **移动端是同一棵 chrome 的呈现，不是第二套 UI**：桌面/移动**只按屏幕宽度**切换
  （`apps/desktop-ui/src/layout/layout-mode.ts` 的 `MOBILE_MAX_WIDTH = 1024`，`max-width` 含端点；
  `data-layout` 由 `use-layout-mode.ts` 单点写到 `document.documentElement`（`<html>`）上，由 live
  `matchMedia` 订阅驱动，resize 不 reload；`main.shell` 不携带该属性，紧凑样式统一用
  `:root[data-layout="mobile"]` 守卫）。
  组件、状态、命令规则、wire 契约全部共享（命令行规则只在 `src/commands/command-line-model.ts`
  一处）；差异限于呈现：移动树的顶栏 + ribbon drawer + 全幅 CAD 分区 + 底部命令栏。**禁止**为移动端
  另开文档状态、另建命令表或另写一套输入/命令解析。
- **宿主传输缝在 chrome 侧（`apps/desktop-ui/src/host/`）**：构建期常量 `__YACR_RUNTIME__` ∈
  `tauri | web | android`（Vite `define`，默认 `tauri`）决定路由；**只有 `invoke.ts` import
  `@tauri-apps/api`**，`runtime.ts` 决定去向，`web-adapter.ts` 把 6 个命令映射到 wasm 会话的
  `shell_*` 导出，其余一律 `unsupported-runtime: <command>`。适配器**只拒绝、不伪造**：`dom-canvas`
  载体的命令词汇**只**是它真正能执行的四个（会话侧 `FIT`/`ZOOMIN`/`ZOOMOUT`，传输侧 `OPEN` = 文件
  选择器 + `open_bytes`），其余名字（含 `PAN`、图层、设置、测量、绘制）仍按名字拒绝；`cad_status`
  的 `canOpen` 由适配器抬成 `true`（选择器是 DOM 能力），`canFit` 来自会话（保留的图形范围）。
  这层是 **UI 侧**的路由，与 `cad-host`/`cad-platform` 的宿主编排分层正交（铁律 8 不变：wasm 会话是
  `dom-canvas` 宿主上唯一的 `cad-db` 权威）。证据见 `docs/validation-web-commands-2026-10-28.md`。
  **Android 不在这条适配器路径上**（2026-11-01，ADR 0027）：`android` 构建从 carrier `unknown` 起步，
  第一份 `cad_status` 到达后定为 `native-below`，`adapterOwnsData = carrier === 'dom-canvas' ||
  !tauriPresent()` 为 `false`，因此每条 CAD 命令都走 Tauri 的共享注册表。
  注意**载体侧**（2026-10-28 生产翻面）已不再受这四条限制：`apps/app-web` 的 **page 载体**跑的就是
  真 `CadSession`（`src/live.rs` + `src/page.rs`），`invoke` 一条入口服务**全部 20 条** wire 命令，
  `shell_commands()` = `admissible_names()`（174 个名字）、`shell_aliases()` = `alias_pairs()`（57 行），
  所以**适配器**仍然只路由四条，但会话本身已能执行其余命令；把 `web-adapter.ts` 改成单漏斗
  `invoke` 是**下一轮前端**的事（不是会话能力缺口）。同一 wasm 实例的 **worker/offscreen 载体**
  仍是旧的 viewer 会话（无 wire/输入/弹窗面），见 `docs/validation-dom-canvas-flip-2026-10-28.md`。
- **更新检测是 UI 侧派生能力（ADR 0032）**：唯一网络读取在
  `apps/desktop-ui/src/update/source.ts`（落地页 `downloads.json`，`no-store`、8 s、≤64 KB）；
  运行版本由共享纯命令 `cad_app_version` 按载体回答（`native-below` = 原生产物，`dom-canvas` =
  wasm 产物）；打开下载页是 shell 能力 `cad_open_release_page`（固定 URL、无调用方参数，平台 seam
  `ShellReleaseOpener`；每个现存原生载体都装一个（Linux/Windows/macOS `xdg-open`/`start`/`open`，
  Android `ACTION_VIEW`），从不安装 opener 的载体仍以稳定 `unsupported-runtime` 拒绝）。它不读写
  `cad-db`，不建立第二份文档状态，也不设置 `cad_status.popup` 模态门控。
- **每宿主产物互不共享**：桌面 `apps/desktop-ui/dist`（`npm run build`）、Web
  `apps/app-web/dist-ui`（`scripts/build-web-ui.sh`）、Android `apps/app-android/dist`
  （`scripts/build-android-ui.sh`）。三者用不同运行时常量编译，**不得**互相覆盖，也**不得**把其中
  一个当成另一个的证据；`apps/app-web/dist`（旧 vanilla harness）是**另一份**产物。
- **`app-*` 只保留平台缝**：GTK/overlay/owner、Wayland C shim、Win32 child HWND、portal/rfd 文件选择器、
  known-folders、redraw pump/tick（GTK `queue_draw` 与 Win32 `InvalidateRect` 机制不同，各自薄封装）。
  **可移植逻辑不得住在 `app-*`**——payload 组装、`\P` 映射、gate 逻辑、threading 协议都在共享层。
- **锁序不变量**：两个 `Arc<Mutex<…>>`（`Shared` + `RenderTelemetry`）固定获取顺序
  **Shared → RenderTelemetry**，严禁反向；`ShellTelemetry` 实现永不触碰 `Shared`。
- `cad-host` 不直接依赖 `wgpu`/`web-sys`/Android 类型；平台 I/O 一律经 `cad-platform` 的
  `PlatformFiles`/`ConfigStore`/`SurfaceSource` 契约（事件式、无 futures、无 `Send`），
  宿主特有的路径/对话框/表面度量只存在于 `app-*`。
- **renderer-only wgpu**：`cad-render-wgpu` 是唯一依赖 wgpu 的 crate。**importer-only acadrust**：
  `cad-connector-acadrust` 是唯一依赖 acadrust 的 crate；根 `[patch.crates-io]` 只允许单个 `acadrust`
  键、必须固定版本/revision 并在 `docs/acadrust-patches.md` 登记（ADR-0031），其它 patch 一律拒绝；
  当前上游未修改。**kernel-only solidcore**：`cad-kernel-solidcore` 是唯一依赖
  `solidcore`/`solidcore-ops`/`solidcore-record` 的 crate（git revision 固定，无 `[patch.crates-io]`
  条目，ADR-0036 D1），其余 `cad-*` 依赖 `solidcore*` 一律被门禁拒绝。**kernel-only
  manifold**：`cad-kernel-manifold` 是唯一依赖 `manifold-rust` 的 crate（精确固定 `=0.19.6`、
  无 `[patch.crates-io]`，ADR-0061），其余 `cad-*` 依赖 `manifold-rust` 一律被门禁拒绝。
- ChangeSet revision 不连续时重建快照；元数据不默认引发曲线重新离散。
- 测量结果锚点由原始 handle + instance path + subelement + 坐标回退构成；GPU 索引不是身份。
- TaskStamp 不匹配拒绝发布；取消不可中断库调用时至少阻止结果进入当前会话。
- DB revision、渲染设备 generation、任务 generation 分开处理。
- 注册冲突须明确排序/拒绝；当前注册表并未实现扩展分发。

`scripts/check-architecture.py` 校验当前依赖图、循环和核心隔离（含全 workspace 禁止 `iced`
等旧 UI 工具包依赖，覆盖 build/dev 与 target 表、workspace 继承别名）。
traits 是契约草案（0.1），实现前可通过 ADR 修正不足，不代表已稳定公共 API。

## 桌面宿主：React/Tauri + DOM-on-top 合成

决策见 ADR 0010（宿主）、ADR 0011（原生 Wayland 后端）与 ADR 0023（跨宿主合成模型）；
使用说明见 `docs/react-linux-app.md`；需求增补见 `CAD_IMPLEMENTATION_SPEC.md` §21。

- **组合（唯一方向）**：DOM/WebView **在上**，GTK `GtkOverlay` 内的中央原生 CAD 分区**在下**。
  - Wayland（生产）：app-owned `wl_subsurface` **无条件** `place_below(parent)`；GTK toplevel 必须
    app-paintable + 空 opaque region + 透明清屏，否则 CAD 不可见。`place_below` 是父级相对的双缓冲
    状态，随**父表面 commit** 生效，并在每个 surface generation 重建时重放。
  - Windows：`WS_CHILD | WS_VISIBLE | WS_DISABLED | WS_CLIPSIBLINGS` 的 CAD child HWND 用
    `SetWindowPos` 压到 wry 容器紧邻之下（每次布局/tick 幂等重排）；WebView2 背景 alpha 必须恰为 0。
  - X11/XWayland：**DOM-canvas 载体**（ADR 0024）——wasm/WebGL2 CAD 会话画进 WebView 内
    `<canvas>`（`surfaceMode: dom-canvas`），native 壳**不**建 CAD 会话/原生表面；WebGL2 不可用时
    显式拒绝（标记 `yacr: unsupported-runtime: webgl2` + 退出码 6）。旧 X child 路径编译/测试保留
    但运行时不可达；`yacr: unsupported-backend: x11` + 退出码 4 为**历史**合同。
- **历史区分**：整窗顶层透明 alpha 全屏叠加是历史 FAIL（ADR 0006）；本次成功的是**分区子表面
  `place_below`**，二者证据链不同。
- **单一输入漏斗**：CAD 表面**从不接收 OS 输入**。`.native-input`（DOM）→ `probe_input` → host
  准入门/队列 → `cad-host` 输入管线；指针捕获、双击时序、滚轮、右键、坐标空间与 resize 上报全部
  在这条漏斗内。Wayland 空 input region 与 Windows `WS_DISABLED` 是**防御纵深**。**不依赖原生
  命中原生穿透**。
- **弹窗层**：居中模态与锚定浮层都是**同一 React 树的 DOM 覆盖层**；host 侧模态围栏
  （`ShellState.popup` + `PopupKind` allowlist + 二次拒绝 + 四触发清除）是安全边界，与渲染机制无关。
- **合成/布局契约**：`.native-input` CAD 分区始终挂载并上报 `getBoundingClientRect()`（CSS px + DPR），
  宿主 `LayoutTracker` 据此更新 surface metrics——这是滚轮缩放锚定光标的前提。**生产透明不变量**：
  `.shell`/`.workspace`/`.workspace__canvas` 在 CAD 矩形内不得涂不透明底色（有结构性回归测试）。
- **平台范围**（2026-11-01 更正）：**原生 Wayland** 是唯一生产 Linux 后端；**X11/XWayland 走
  DOM-canvas**（ADR 0024，wasm/WebGL2 在 DOM `<canvas>`，WebGL2 缺失才拒绝 + 退出码 6）；Windows 宿主
  已实现（Tier 0 编译 + Wine 拒绝 smoke，视觉 **PENDING user real-Windows spike**）；macOS 是真实 Tauri
  宿主但**仅 CI 编译**；**Android 是原生 `native-below` 载体**（ADR 0027：原生 `CadSession` 持有
  `cad-db`，wgpu/Vulkan → WebView 之下的 `SurfaceView`，wasm 会话不实例化），**证据仅编译级，设备运行
  NOT VERIFIED**；Web 的 wasm CAD 会话已实现，其 host target 仍是 NOT IMPLEMENTED 空壳。
- **支持范围**：命令面**不以 OPEN/FIT 为界**（见上一条更正），以 `docs/compatibility.md` 与宿主能力
  布尔为准；未接线的 UI 控件显式禁用并标注原因；原生导航按实际源码能力支持（缩放/平移/fit）。
  **不新增投机 IPC**；需要 payload 的命令经真实漏斗显式拒绝，绝不空成功。**不是完整 CAD 产品**。
- **不变量不变**：单 presenter per drawable、renderer-only wgpu、db 唯一权威、无整幅回读；
  overlay 后缀**不再截断**（2026-10-25 更正）：新输入未提交时呈现完整 resident 场景并以
  `FrameCompleteness::PendingOverlayInputs` 显式标记（非静默）；实体 flags 经独立 catch-up 增量。
- **overlay suffix 快速路径（2026-11-05）**：`base_end` 之前的 base 才进入
  `DrawOrderCache`/`BatchFacts`；run-free（无 instance/arc/mesh run）的后缀提交保留 base plan、
  跳过 stream/chunk/arc GC 与整幅 pulled 重建，只做 suffix 上传 + pick 增量。计数器
  `draw_plan_rebuilds`/`gc_skipped_commits`/`pulled_suffix_skips` 经 `RuntimeDiagnostics` 与
  `[probe] pan-wait` 暴露。
- **光标 transient（ADR 0028，2026-11-05）**：crosshair/pickbox 由
  `cad_app::render_scene::cursor_geometry` 生成 `cad_scene::TransientCursor`，经
  `RenderSessionHandle::set_cursor_transient` 只标脏；renderer 用固定 6-instance 缓冲在 overlay
  pass 按 `CURSOR_DRAW_ORDER` 合并绘制。它**不**进入 `OverlayInputs`/场景准备/发布/commit，也**不**
  进入 id/pick pass。纯光标移动因此是 0 suffix commit；snap hints 仍是 committed overlay
  （工具态 churn 仍会提交）。

## 关键设计索引（按需点开）

| 主题 | 唯一权威 |
|---|---|
| 载体与合成（`native-below` / `dom-canvas`） | ADR 0010、0023、0024、0027；`AGENTS.md` 平台表 |
| 增量更新与渲染（ChangeSet → 失效 → 显示表示） | `docs/architecture.md`、`docs/core-invariants.md`、ADR 0007、ADR 0012、`docs/render-optimization-backlog.md` |
| 光标/合成层（transient overlay、base/overlay 分离） | ADR 0028、ADR 0023 |
| 设备协商与 GPU 预算 | ADR 0013、ADR 0026 |
| 多格式导入（DWG/DXF/RVT/IFC/STEP/OBJ/STL/PLY/SKP/DGN） | ADR 0033、`docs/compatibility.md`、`docs/dgn.md` |
| 依赖补丁策略 | ADR 0031 + `docs/acadrust-patches.md`；ADR 0035 已关闭（`rvt` 0.27.0 未修改，`docs/rvt-patches.md` 保留关闭记录） |
| 插件（厂商 ABI、拾取/属性、TS API） | ADR 0029、0030、0034、`docs/plugin-api.md` |
| 命令面与官方清单 | `docs/commands.md`、`docs/autocad-2026-command-coverage.md` |
| 宿主 I/O 与文件 | `docs/host-files.md`、`docs/react-linux-app.md`、`docs/windows-app.md`、`docs/macos-app.md`、`docs/android-host.md` |
| 证据边界 | `AGENTS.md` 平台表、`docs/compatibility.md`、`docs/validation*.md` |
| 逐轮记录（含迁移前 `docs/handoff.md` 的全部条目） | `docs/handoff-archive/2026-10.md`、`docs/handoff-archive/2026-11.md` |

## 历史（已退役 / 被取代）

- ADR 0002（旧 UI/wgpu 合成）、ADR 0003（浏览器旧 UI/wgpu）描述**旧 UI 基线**；
  桌面部分被 ADR 0010 取代，Web/Android UI 已退役（见 ADR 0010 与
  `docs/handoff-archive/2026-11.md` 的同日期条目）。
- ADR 0006（React + Tauri 实验）是本次迁移的**前身实验**，其“实验/未删旧代码”描述已过时。
- `docs/code-structure.md` 中描述旧 UI 渲染桥文件职责的段落属历史；当前宿主结构见本文与
  `docs/react-linux-app.md`。
