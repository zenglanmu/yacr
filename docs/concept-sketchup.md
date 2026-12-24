# SketchUp（`concept` 域）官方工具覆盖表

> 目的：给 `/loop` 一个**可数**的验收口径，而不是“看起来像 SketchUp”。
> 来源：本仓库 `apps/desktop-ui/src/domains/concept/{toolbar,menus,tray}.ts` 对官方
> Toolbars/Menus/Default Tray 的 clean-room 转写；工具名与分组来自官方帮助页，图标/文案是我
> 们自己的。**不复制** SketchUp 图标、截图或帮助正文。
>
> 证据边界：本表统计的是**命令面覆盖**——某个工具是否有真实命令、是否操作文档数据，不是
> vendor 等价、UX 保真或像素验收。每个 `full` 仍受该命令自己的文档边界约束。

## 1. 口径

| 状态 | 含义 |
|---|---|
| `full` | 该 token 有真实命令，按本仓文档的保真度执行其命名操作，失败有具名拒绝 |
| `partial` | 命令存在，但只覆盖官方语义的一个子集（例如只对精确 B-Rep 生效、没有 guide、只读面板） |
| `pending` | 没有实现；UI 显示为禁用/pending，**不显示可点假按钮** |
| `refusal` | 有稳定具名拒绝（比 `pending` 更明确，但仍不是功能） |

**50% 验收线**：官方工具单元（当前 69 个 toolbar/menu 单元）中 `full` 占比 ≥ 50%。
`partial` 不计入分子；它只用于说明“有命令但语义未满”。分母固定为本文列出的 69 个单元；
新增工具必须同时更新分母与表。

## 2. 汇总（2026-11-27）

| 状态 | 数量 | 占比 |
|---|---:|---:|
| `full` | 53 | **76.8%** |
| `partial` | 16 | 23.2% |
| `pending` | 0 | 0.0% |
| 合计 | 69 | 100% |

- 69 个 toolbar 单元里已无 `pending`；**菜单仍有 3 个 pending 行**（HIDDENGEOMETRY、EXTENSIONWAREHOUSE、SHORTCUTS），它们不计入这个分母。`MATCHPHOTO` 与 `OUTLINER` 的菜单行已改为真实托盘面板动作（`SHELL_ACTIONS.matchPhoto` / `outliner`）：只打开并聚焦各自的面板，不派发假命令；面板本身仍如实说明未建模的能力，不是已完成的功能。`ARC2POINT`/`ARC3POINT` 已接线（2026-12-12），官方 `A` 现在映射到 2 点弧。
- **50% 线已满足**（53/69 = 76.8%）；`full` + `partial` = 69/69 = 100% 有真实命令（其中 `full` 仍只有 53/69 = 76.8%；`partial` 不是验收，见各行的边界）；工具层不再有 `pending`。
- `full` 的主体仍是二维制图/编辑/导航/文件命令；SketchUp 特有的网格核心已完成布尔/修复：
  `UNION`/`SUBTRACT`/`INTERSECT` 现在同时接受精确 `Body3d{Solid,Exact}` 与闭合网格
  （混合选择按 `boolean.operand_class_mismatch` 拒绝），`MESHREPAIR`/`MESHREBUILD` 修复闭合网格；
  结果仍是**非精确**网格。`PRESSPULL` 现在同时支持精确面与带 `face_sources` 的网格面；
  `MOVE` 面选择、`MESHREFINE` 细分、`MESHSMOOTH` 平滑、`MESHCAP` 边界环补洞（含共面嵌套环带）
  已接线。
  `FOLLOWME`（2026-11-27）把「闭合轮廓 + 开放路径」扫掠成**闭合网格**（非精确 B-Rep）：
  轮廓/路径都保持原位、一次事务/一步撤销，拐角在角平分面上剪切，结果是单壳、外向、每面有
  `face_sources` 的 `AcDbSubDMesh`。轮廓可以是闭合直线 `LWPOLYLINE`、`LINE` 闭环或 `CIRCLE`
  （圆按 48 边形采样，SketchUp 的圆也是多边形）；弧线/bulge 轮廓、闭合路径与反向路径按名拒绝。
  **文档纹理库读取**（2026-11-30，ADR-0111）：`cad_textures` / `kind:"textures"` 走宿主读取
  seam，列出文档 `textures/<key>` 的 key 与字节数（≤1024 行，`total`/`truncated` 诚实），
  不解码、不返回字节；无文档为空列表，无 lane 的载体按 `unsupported-runtime: textures` 拒绝。
  **材质行纹理与渲染期 UV**（2026-11-30，ADR-0112）：材质行新增可选 `texture`（`tables/materials.json`，
  minor 55；非法 key `material.texture_invalid`，文档里不存在 `material.texture_unknown`），
  `MATERIAL <name> TEXTURE <key|NONE>` 一步撤销地改引用，`cad_materials` 行投影
  `texture`/`entities`/`faces`；`PAINT` 仍只做赋值，渲染期在 transform 前把 key 套到
  `Mesh`/`MeshWithStoredEdges`，无 UV 时按网格 XY 包围盒生成平面 UV（已有 importer UV 优先保留），
  逐面材质按面覆盖 fragment 纹理，文本 glyph 不生成纹理。纹理目前仍只由 glTF/SKP 连接器导入；
  **独立纹理文件导入、UV 编辑器/投影/平铺比例、非网格实体纹理**仍未实现。Linux 客户端有真实
  读取证据（`docs/validation-linux-mesh-materials-2026-11-30.md`）与赋值证据
  （`docs/validation-linux-material-texture-2026-11-30.md`）。
  **粘性边拓扑**（2026-11-30，ADR-0110）：概念域 `LINE` 提交后、切分面/建环面之前，先切分
  被新线穿过的共面边：已有 `LINE` 在交点处替换成两段（一个事务，`sticky.line_split`）；
  闭合网格的**特征边**（边界边或两侧 key 不同）插入顶点并扇开相邻三角形（`mesh.edge_split`，
  闭合/开放类别不变，同一网格一次事务）。新线保持一条、不并入网格；非共面/端点/非流形边
  按名拒绝；线实体显示属性不复制。Linux 客户端有真实点击证据，见
  `docs/validation-linux-mesh-sticky-2026-11-30.md`。
  **面/边推断**（2026-11-30，ADR-0109）：概念域的绘制捕获先通过拾取漏斗找光标下的网格面，
  命中面时装一个 sticky 平面，后续点用相机射线与它求交（仍在同一面）；本切片只在 `LINE`
  捕获且 `OSNAP` 开启时启用（`RECTANG` 等 +Z 工具关 `OSNAP` 时保持工作平面）；命中网格顶点/特征边
  时 `cad-measure` 的 `Endpoint`/`Midpoint` 候选优先。网格吸附只给真实特征边（边界边或两侧
  key 不同），三角剖分对角线不给 midpoint；没有面身份的网格只给顶点与外边界。测量捕获、
  其它域与精确实体不启用；非平面 key 不装平面。Linux 客户端有真实点击证据，见
  `docs/validation-linux-mesh-inference-2026-11-30.md`。
  **闭合 LINE 环建面**（2026-11-30，ADR-0108）：概念域里最后一条 `LINE` 闭合一个共面、
  简单的环时，命令层用 BFS 找最短回路并插入一行**开放** `Mesh` 面（稳定
  `loop:face:<hash>` key，耳切三角化，水平环朝 +Z）。面可选中、`PAINT` 可涂刷，Entity Info
  显示 1 个面；环线仍是独立实体，开放面按名拒绝 `PRESSPULL`/`MOVE`（闭合门禁）。插入是
  第二个事务（UNDO 先撤面再撤线）；重复闭合/撤销重画不叠第二张面；多段线、其它域、精确实体
  不参与。Linux 客户端有真实点击/涂刷证据，见
  `docs/validation-linux-mesh-loop-2026-11-30.md`。
  **面上画线切分**（2026-11-30，ADR-0107）：概念域的 `LINE` 提交后在闭合 `Mesh` 行上找
  一个与线方向平行、被线穿过的平面面，把该面切成两个 `face_sources` 区域；边界交点处新增
  顶点并切开相邻三角形，保持闭合 2-流形。切分是**第二个事务**（UNDO 先撤切分再撤线），线
  实体保持原位、不并入网格；每条线只切一个面，悬空/非平行/多交点/开放壳按名拒绝；
  精确实体与其它应用域不参与。Linux 客户端有真实点击证据，见
  `docs/validation-linux-mesh-split-2026-11-30.md`。
  **网格面擦除**（2026-11-30，ADR-0106）：`ERASE` 不再把网格面子元素选择降级成整实体删除；
  按 `Mesh.face_sources` key 删除该面的全部三角形，网格行、其余面与顶点通道保留，一次事务/
  一步撤销，提交后清空悬挂的面选择。擦最后一个面按 `mesh.erase_last_face`、边 key 按
  `mesh.erase_edges_not_implemented`、面/整实体混合按 `mesh.erase_mixed_selection` 具名拒绝；
  `OOPS` 不恢复面（只有 `UNDO` 恢复）。Linux 客户端有真实点击证据，见
  `docs/validation-linux-mesh-erase-2026-11-30.md`。
  **柔化边线**（2026-11-27，ADR-0064）：`SOFTENEDGES [<angle>]` 把所选三维体的
  `render_attributes.soften` 写成角度（默认 20°），渲染隐藏相邻面夹角 ≤ 阈值的边；无法与显示
  三角形匹配的边保持可见；一次写入一步撤销，元素行只在设置时写键（minor 21）。
  **阴影与雾**（2026-11-27，ADR-0065；投射阴影 2026-12-01，ADR-0113）：`tables/display.json`
  （minor 22）存文档太阳（方位角/高度角 + 开关）与雾区间/颜色；`SHADOWS`/`FOG` 各一次
  revision/一步撤销，渲染器把太阳当方向光替换相机 key light、可见 shader 按视距向雾色混合。
  **投射阴影**：太阳可另置 `cast`（`SHADOWS CAST ON|OFF`，minor 56），开启时原生 wgpu 渲染
  一次 2048² 深度图并按 3×3 PCF 把太阳漫反射项乘上阴影因子；2D 视图与 `cast=false` 不建 pass，
  加速 tier 在 cast 开启时被强制关闭以免分叉。地面接收体/软阴影/日期时间/北向角/逐面 cast-receive
  仍未实现；`dom-canvas`（Web 与 X11/XWayland）对 `SHADOWS CAST ON` 按
  `unsupported-runtime: shadows.cast` 拒绝。托盘 Shadows/Fog 面板通过 `cad_display` host read
  显示当前值并 dispatch 上述命令。
  **大纲**（2026-11-27，ADR-0066）：`cad_outliner` 投影分组 / INSERT / 模型空间实体 / 块成员
  （前序扁平 + `depth`，≤1024 行，`total`/`truncated` 诚实），托盘 Outliner 面板本地展开折叠、
  点名称用既有 `cad_select_entities` 选中（分组一次选中全部成员，块成员行不可选）；纯只读。
  **场景阴影/雾快照**（2026-11-27，ADR-0080）：`SCENE SAVE` 把文档 `tables/display.json`
  记录存进场景行的 `display`（minor 24）；`SCENE RESTORE` 在记录有差异时执行一次与
  `SHADOWS`/`FOG` 相同的显示写入（一步撤销），Viewer 下有差异则在改动前拒绝。
  **场景柔化清除**（2026-11-28，ADR-0094）：`SCENE SAVE` 记录无显式 soften 的 body
  （`soften_cleared`，≤1024，minor 29），恢复时在同一 display 属性事务里清空；超过上限的保存按
  `scene.soften_cleared_invalid` 拒绝。
  **场景柔化快照**（2026-11-28，ADR-0090）：`SCENE SAVE` 捕获有显式 `render_attributes.soften`
  的实体（≤1024，行的 `soften`，minor 28），恢复按一次 display 属性事务写回；无显式值的实体不被
  场景改动；Viewer 有差异时在改动前拒绝。
  **Outliner 逐行显示**（2026-11-28，ADR-0091）：新增会话命令 `SHOWOBJECTS`，把当前选择从
  `hidden_entities` 移除；隐藏行 Show 先选中该行 ids 再 dispatch，Viewer 合法、不写文档。
  **Outliner 组内行重排**（2026-11-28，ADR-0098）：分组成员按 `(draw_order,id)` 排序，组内
  entity 行可 ↑/↓ 走 `DRAWORDER BELOW/ABOVE`；块成员（不可选）与嵌套展开仍未建模。
  **Outliner 行重排**（2026-11-28，ADR-0097）：顶层 entity/INSERT 行 ↑/↓ 先选相邻行再
  dispatch `DRAWORDER BELOW/ABOVE`；Outliner 顶层按 `draw_order` 排序；分组行/块成员不重排。
  **Outliner 拖拽撤销分组**（2026-11-28，ADR-0096）：行拖到 Ungroup 区域，按旧 `parentGroup`
  分组 dispatch `GROUPEDIT "<旧组>" REMOVE`；无新命令/格式。
  **Outliner 拖拽归组**（2026-11-28，ADR-0095）：行拖到目标分组先 `GROUPEDIT REMOVE` 再从
  `GROUPEDIT ADD`（两步撤销）；分组成员行可 Remove from group；行顺序重排仍未实现。
  **Outliner 多选建组**（2026-11-28，ADR-0093）：Ctrl/Cmd/Shift 点击累计行选择，
  `cad_select_entities` 发送并集，名称输入 dispatch `GROUP CREATE "<name>"`；重排/拖拽归组仍未实现。
  **Outliner 隐藏/显示**（2026-11-28，ADR-0089）：行可 `HIDEOBJECTS` 隐藏（先选中该行 ids），
  隐藏态由 `cad_outliner.hidden` 标注，隐藏行可 `SHOWOBJECTS` 逐行显示，Show all 走
  `UNISOLATEOBJECTS`；无持久化。
  **Outliner 分组改名**（2026-11-28，ADR-0088）：分组行内输入 dispatch 既有
  `GROUPEDIT "<name>" RENAME "<new>"`，一步撤销；重排/拖拽归组/建组/隐藏仍未实现。
  **自动参考线点**（2026-11-28，ADR-0087）：`DIST GUIDE` 的两个拾取点重合时写 point 标记
  （不是退化为错误），测量仍返回 0 距离。
  **文档剖面**（2026-11-28，ADR-0103）：`SECTIONPLANE ON|OFF|TOGGLE|CLEAR|LIST|SET ...` 写
  `tables/sections.json`（minor 32）；模型空间 scene 构建用 `cad-scene::clip_delta` 真实裁剪
  网格/线/弧（conic 激活时转线段），简单闭合切边环耳切成 cap，嵌套孔/非流形边界只画切边；图片四边形/既有 clip 多边形按同一平面裁剪并插值 UV，wipeout mask 与纸空间不裁剪；场景保存/恢复
  剖面，View → Section Planes 菜单与命令线均为真实入口。
  **参考线样式**（2026-11-28，ADR-0101）：`GUIDE STYLE COLOR/DASH` 持久化共享颜色与虚线开关
  （`tables/guides.json` 的 style 行，minor 30），renderer 使用该颜色/开关；concept 域 Styles
  托盘提供颜色输入与虚线开关（dispatch 同一 `GUIDE STYLE`），其它域仍是 typed 命令。
  **参考线点与单条删除**（2026-11-28，ADR-0085）：`GUIDE POINT` 写 point-only 行（minor 27，
  三轴十字渲染），`GUIDE DELETE <n>` 删除一行；两者都是一次整表写入/一步撤销。
  **构造参考线**（2026-11-28，ADR-0084）：`DIST GUIDE` / `PROTRACTOR GUIDE` 在测量完成时写
  非实体 `tables/guides.json`（minor 26）；`GUIDE LIST|CLEAR` 管理，渲染器按模型包围盒把每条
  参考线由**相机 overlay** 画成有界虚线段（6/4 逻辑像素 × `view_scale`，缩放时 dash 周期随之更新），point 为 6px 三轴十字；`GUIDE STYLE COLOR/DASH` 持久化共享颜色/虚线开关（concept 域 Styles 托盘有控件）；不进实体/导出/拾取。
  **Flip Along**（2026-11-28，ADR-0083）：`FLIP X|Y|Z` 以选择包围盒中心为平面原地反射
  （源删除 + 镜像副本、一次事务/一步撤销、字形真反射）；新副本是新 entity id，块定义成员/子图元
  仍按名拒绝。
  **材质编辑表单**（2026-11-28，ADR-0100；纹理输入 2026-11-30，ADR-0112）：文档材质行 Edit 打开
  名称/颜色/透明度/纹理 key，只对变化字段发 `MATERIAL ... RENAME/COLOR/TRANSPARENCY/TEXTURE`
  （每条一步撤销）；非 canonical key 由前端拒绝。
  **材质编辑命令**（2026-11-28，ADR-0099；TEXTURE 2026-11-30，ADR-0112）：`MATERIAL <name> RENAME|COLOR|TRANSPARENCY|TEXTURE|DELETE`
  改文档材质行（一步撤销，delete 清实体/面赋值）；面板现有重涂 + Edit（名称/颜色/透明度/纹理）+ Delete；多字段保存按字段分命令。
  **逐面材质**（2026-11-27，ADR-0081）：`PAINT <name>` 接受带 `SubElementId` 的网格面选择，
  材质表行新增 `faces` 快照（minor 25）；渲染器按面材质把网格拆成多个 fragment（fragment 自带
  颜色/alpha；带纹理的面材质另带 texture key 与对齐 UV，2026-11-30/ADR-0112），未涂面保留实体颜色；陈旧 face key 只报告不重映射。
  **材质面板文档行**（2026-11-27，ADR-0079）：`cad_materials` 把 `tables/materials.json` 的
  名称/颜色/透明度（2026-11-30 起另含纹理 key 与实体/面赋值）投影给托盘，文档材质不再只存在于
  `MATERIALS` 文本报告；每个色块走既有 `PAINT <name>`（整实体或选中的网格面；逐面材质编辑器仍未建模）。
  **场景可见标签**（2026-11-27，ADR-0078）：`SCENE SAVE` 把每个图层的有效可见性存进
  `tables/scenes.json` 行的 `tags` 快照（minor 23），`SCENE RESTORE` 把它作为会话图层覆盖重新应用
  （不写图层表）；阴影/雾/软边/隐藏实体/剖面已随场景切换，场景缩略图仍未建模。
  **样式面板**（2026-11-27，ADR-0077）：托盘 Styles 从“只有主题切换”变成两行真实 token——
  `WIREFRAME`/`SHADED` 走既有 `VSCURRENT <token>`，当前 token 从 `cad_status.visualStyle` 高亮；
  其它样式名仍由命令层按 `vscurrent.style_not_implemented` 拒绝，界面主题与 SketchUp Style 分开。
  **实体边线**（2026-11-28，ADR-0104）：`EDGES` 是 payload-free 会话开关，关闭后 shaded body
  保留填充但发 `MeshWithoutEdgeOverlay`，wire-only body 画空；独立线实体/尺寸不受影响；Styles
  托盘有真实开关，`cad_status.bodyEdges` 投影当前值；`EDGECOLOR` 设置/重置 body 边线颜色，
  带存储边线的 body 拆成彩色 line fragment，`cad_status.bodyEdgeColor` 投影当前色。
  **组件面板**（2026-11-27，ADR-0076；2026-11-30 增补）：托盘 Components 从只读列表变成可操作面板——每行
  `INSERT <name>`、名称输入 + `BLOCK <name>`（块名经 pending text 在捕获点后自动应用）、以及
  **Make unique** 动作走裸 `MAKEUNIQUE`（当前选区必须恰好是一个模型空间块参照：克隆其块定义，
  只让该实例独立；多选/嵌套就地编辑未建模）；命令层仍负责未知块/空选择/重名/不可寻址拒绝。
  **照片匹配/叠加层面板**（2026-11-27，ADR-0075）：`MATCHPHOTO`/`OVERLAYS` 从 pending 变成真实
  host-read 面板——Match Photo 报告 `modeled:false` + 稳定原因，Overlays 只读列出渲染器拥有的通道；
  两个动作都是具名拒绝（`matchphoto.not_implemented` / `overlays.not_implemented`），不写文档。
  2026-12-20 起 Camera 菜单的 Match Photo 行也改为真实面板动作（`SHELL_ACTIONS.matchPhoto` →
  `focusTrayPanel('concept.match_photo')`），不直接派发 `MATCHPHOTO`；面板内动作按钮仍以同一稳定原因拒绝。
  **漫游/环视**（2026-11-27，ADR-0074）：`WALK` 与 `LOOKAROUND` 从 pending 变成真实视图导航
  （一点捕获或 typed 数值），只改透视相机、记 `ZOOM PREVIOUS`，平面/退化输入按名拒绝。
  **放置相机**（2026-11-27，ADR-0073）：`CAMERA` 从 pending 变成真实的两点工具——先点眼睛、
  再点目标，设一个透视相机（eye/target/世界 +Z up、沿用当前 FOV），只改视图并记 `ZOOM PREVIOUS`；
  `CAMERA TWO-POINT` 把当前透视相机放平（眼高、world +Z up、保留镜头），竖线保持竖直；`CAMERA WALK` 仍按名拒绝（WALK/LOOKAROUND 是独立工具）。
  **分割**（2026-11-27，ADR-0072）：`SPLITSOLID` 以第一个选中体为目标、其余为切割体，先并集
  切割体，再把目标分成外部（`−`）与内部（`∩`）两块同时插入，切割体保留；无交集/一侧为空按名拒绝，
  其余校验同 Trim。
  **修剪**（2026-11-27，ADR-0071）：`TRIMSOLID` 以第一个选中体为目标、其余为刀具，经既有
  manifold 布尔做 subtract 折叠并只替换目标（刀具行保留），一次事务/一步撤销；开放壳/非流形/
  精确实体/跨空间/超预算/无 modeler 都在启动前按名拒绝。
  **外壳**（2026-11-27，ADR-0070）：`OUTERSHELL` 复用 `UNION` 的 manifold 网格布尔，把所选闭合
  网格体合并成一个外壳（一次事务/一步撤销）；开放壳/非流形/精确实体/超预算/无 modeler 都在启动前
  按名拒绝。
  **三维文字**（2026-11-27，ADR-0069）：`TEXT3D` 用宿主 outline 引擎的**已填充字形网格**挤出
  一个 `AcDbSubDMesh`（盖沿用显示三角形、侧墙来自边界边），一次事务/一步撤销；SHX 描边与超预算
  按名拒绝，无字体对话框/旋转/对齐。
  **自由手绘**（2026-11-27，ADR-0067）：`SKETCH` 从裸选择器变成真实拖拽工具——host 按 2 px
  步长采样（≤1024 点）、松开经 `screen_to_world` 投影后喂给捕获并以既有 `SKETCH` 命令写入一条
  开放 `LWPOLYLINE`（一次事务/一步撤销）；点击未拖动是 `sketch.too_few_points`，3D 视图是
  `sketch.requires_plan_view`，两者都不写文档。
  **场景**（2026-11-27，ADR-0063）：`tables/scenes.json`（minor 20）存命名相机/空间/样式快照，
  `SCENE SAVE/RESTORE/LIST/DELETE/RENAME` 各按一条 revision/一步撤销（RESTORE 是会话应用，记
  `ZOOM PREVIOUS`；`RENAME <old> <new>` 用两个可带引号的 token，保留整行内容与行位置，
  只改行名且不会恢复视图），托盘 Scenes 面板通过 `cad_scenes` host read 列表并 dispatch 恢复/保存/
  删除/重命名；可见 Tags、阴影/雾、柔化、顶层隐藏实体与剖面随场景切换（ADR-0065/0090/0094/0102/0103），场景缩略图仍未建模。
  **材质**（2026-11-27，ADR-0062；纹理 2026-11-30，ADR-0112）：`tables/materials.json` 存命名材质
  （颜色 + 透明度 + 可选纹理 key，minor 55）与每个实体一个赋值，`PAINT <名称>` 涂当前选择（内置
  12 色首次涂刷落成文档行），渲染在展开时用材质色覆盖实体颜色/透明度、材质纹理覆盖 display
  primitive 纹理（无 UV 的网格补平面 XY UV，importer UV 优先）；一次表写入 = 一次 revision =
  一步撤销，删除实体清掉赋值。
  边身份使用几何派生 `mesh:edge:<bits>` key，`MOVE` 可移动边；wire-only 边/跨多个三角形边的
  stored polyline 仍不可编辑，因此本表的“76.8%”不是“SketchUp 已复刻七成半”的营销结论。
- **矩形→推拉的核心回路已闭环**（2026-11-27）：Push/Pull 在所选是闭合平面轮廓时（闭合直线
  LWPOLYLINE、LINE 闭环、单个 CIRCLE）先把轮廓拉成新的精确实体，再对实体继续推拉；轮廓本身
  仍是文档里的持久输入。轮廓必须平行 XY、沿 ±Z 拉伸（这是 `EXTRUDE` 的既有边界），其它平面
  按 `extrude.not_planar` 具名拒绝，不静默换轴。
- P-MESH-1a/1b 已实现（2026-11-26；2026-11-27 起四个 `native-below` 载体均注入
  `ManifoldMeshModeler`）：Linux 有运行/契约证据，Windows/macOS/Android 只有跨目标编译/契约
  证据（运行时 NOT VERIFIED）；`dom-canvas`（Web、X11/XWayland）注入同一内核但走**同步例外**
  （inline、阻塞 UI、无中途取消，总三角面 ≤ 200,000，超出按 `mesh.sync_budget` 拒绝）。

## 3. Toolbar 单元

### Getting Started（15；full 11 / partial 4 / pending 0）

| 工具 | token | 状态 | 边界 |
|---|---|---|---|
| Select | `SELECT` | full | 选择/框选；子元素选择受各命令模型限制 |
| Eraser | `ERASE` | partial | 删除整实体；选中网格面（`Mesh.face_sources` key）时删除该面的全部三角形，网格行与其余面保留；选中 `mesh:edge:` 边时：边界边带走其一个面，两个共面面共享边则合并成一个 key（三角形全保留，保留较大区域的身份），非共面/面内部对角线/非流形/未知边按名拒绝。一次命令只改一条边（`mesh.erase_edge_one_at_a_time`），边/面混选 `mesh.erase_mixed_sub_elements`；一次事务/一步撤销，提交后清空选择；擦掉最后一个面按 `mesh.erase_last_face` 拒绝（本层无独立边几何）；面选择与整实体选择混合按 `mesh.erase_mixed_selection` 拒绝（ADR-0106） |
| Line | `LINE` | full | CAD 线；**概念域**绘制点会推断所在网格面平面（sticky on-face）并吸附网格顶点/特征边中点；新线穿过已有共面 `LINE` 时把被穿过的线在交点分成两段（`sticky.line_split`），穿过闭合网格特征边时在该边插入顶点并扇开相邻三角形（`mesh.edge_split`，闭合类别不变）；在闭合网格的平行平面面上画线时把该面切成两个源面（新增边界顶点与相邻三角形一致化，派生 key，网格仍闭合；切分是第二个事务，线实体不并入网格；每条线只切一个面，其它域与精确实体不切）；**闭合共面 LINE 环**在最后一条线提交后自动建一个开放面行（稳定 `loop:face:<hash>` key，可选中/涂刷，Entity Info 显示 1 个面；第二个事务，环线保持独立，开放面仍不能推拉） |
| Arc | `ARC` / `ARC2POINT` | full | 官方 `A` = 2 点弧：起点、终点、bulge 点（弦垂距即拱高），经同一 `arc_parameters` 写 `AcDbArc`；3 点形式仍是 `ARC`/`ARC3POINT` |
| Rectangle | `RECTANG` | full | 两角捕获；Measurements 的 `rectWidth`/`rectHeight` 为有符号值（负值按相反方向），命令线 `RECTANG W,H`/`RECTANG W H` 写同两个参数 |
| Offset | `OFFSET` | full | 二维偏移；网格面偏移未实现 |
| Move | `MOVE` | full | 实体移动；距离框的 `3x`/`3*`/`3/` 生成外部/内部数组（原对象保留，一次撤销）；面/边级跟随推拉未实现 |
| Rotate | `ROTATE` | full | |
| Scale | `SCALE` | full | `SCALE AXES <x> <y> <z>` 绕选择包围盒中心逐轴缩放；圆/弧/椭圆按名拒绝非均匀像，精确 B-rep 的 exact 声明降级为 `body.nonuniform_scale` |
| Mirror | `MIRROR` | partial | 是 CAD 镜像，不是 SketchUp 的 Flip 语义 |
| Tape Measure | `DIST` | partial | 距离 + `DIST GUIDE`（完成两点后写一条持久构造参考线，`tables/guides.json`）；`GUIDE POINT <x> <y> <z>` 创建点标记，`GUIDE DELETE <n>` 单条删除，`GUIDE LIST`/`CLEAR` 管理；无偏移/延伸/多次复制模式 |
| Paint Bucket | `MATERIALS` | partial | `MATERIALS` 是只读材质报告（文档材质 + 内置调色板），托盘的 Materials 面板是真实色块调色板，点击 dispatch `PAINT <名称>` 涂**当前选择**；没有“点一个面涂一个面”的拾取，材质行可引用已导入纹理（`MATERIAL <name> TEXTURE <key\|NONE>`，ADR-0112）但**没有独立纹理文件导入/UV 投影工具**，也没有 INSERT 级联（ADR-0062） |
| Orbit | `ORBIT` | full | |
| Pan | `PAN` | full | |
| Zoom Extents | `FIT` | full | |

### Drawing（8；full 6 / partial 2 / pending 0）

| 工具 | token | 状态 | 边界 |
|---|---|---|---|
| Line | `LINE` | full | 同上（概念域的面上画线切分面，见 ADR-0107；闭合共面 LINE 环建开放面，见 ADR-0108） |
| Freehand | `SKETCH` | partial | 真实拖拽工具（概念域工具栏/菜单不再 pending）+ `SKETCH` 命令：按下开始采样、移动追加（2 px 步长、1024 上限）、松开提交**一条开放 LWPOLYLINE**（一次事务/一步撤销，不闭合/不拟合）；点击未拖动 `sketch.too_few_points`、3D 视图 `sketch.requires_plan_view`；无压感/曲线拟合/自动切面 |
| Rectangle | `RECTANG` | full | 两角捕获；有符号 `rectWidth`/`rectHeight`（负值按相反方向），命令线 `RECTANG W,H` |
| Rotated Rectangle | `RECTANGROTATED` | full | 三次点击：角点、第一边端点、宽度点；在三点确定的平面上生成一个闭合四顶点 `LWPOLYLINE`（可直接推拉/跟随） |
| Circle | `CIRCLE` | full | `circleSides`：`0` 保持解析圆，`3..=1024` 生成分段闭合 `LWPOLYLINE`（SketchUp 的分段圆） |
| Polygon | `POLYGON` | full | |
| Arc | `ARC` / `ARC2POINT` | full | `ARC2POINT`：起点、终点、bulge 点；`ARC`/`ARC3POINT` 仍是三点形式 |
| Pie | `PIE` | partial | 三次点击：圆心、圆周点（半径）、终点角；弧按 24 段/圈采样成**闭合直线** `LWPOLYLINE`。三点捕获只能确定 ≤180° 的转向，更大的扇形需 `ARC`+`LINE` |

### Edit（7；full 6 / partial 1）

| 工具 | token | 状态 | 边界 |
|---|---|---|---|
| Move | `MOVE` | full | `3x`/`3*`/`3/` 数组：`MOVEARRAY` 一次事务创建副本、原对象保留（外部 `i×delta`，内部 `i×delta/count`） |
| Push/Pull | `PRESSPULL` | full | 精确面或带 `face_sources` 的网格面；**所选为闭合平面轮廓时把轮廓拉成新精确实体**（矩形/圆的第一次推拉，走 `EXTRUDE` 的同一命令与事务，轮廓保持原位）；Ctrl 对面做复制：精确单平面环用 `ExtrudeProfile` 生成新体、原体不动（网格面/带孔/放置体按名拒绝）；双击重复上次距离（第一次点击选中面/体）；无面身份且非轮廓时拒绝；边移动由 `MOVE` 处理 |
| Rotate | `ROTATE` | full | |
| Follow Me | `FOLLOWME` | full | 把所选闭合直线轮廓沿所选开放直线路径扫掠成闭合网格体（拐角按角平分面剪切、两端封盖，一面一个 `face_sources` 身份，可继续 `PRESSPULL`）；`CIRCLE` 轮廓按 48 边形采样；弧线/bulge 轮廓（投影会变椭圆）、闭合路径、通过点选路径面驱动 |
| Scale | `SCALE` | full | `SCALE AXES <x> <y> <z>` 绕选择包围盒中心逐轴缩放；圆/弧/椭圆按名拒绝非均匀像，精确 B-rep 的 exact 声明降级为 `body.nonuniform_scale` |
| Mirror/Flip | `MIRROR` / `FLIP` | partial | `MIRROR` 是 CAD 镜像（保留原件、新增副本）；`FLIP X\|Y\|Z`（`RED/GREEN/BLUE`）是 SketchUp Flip Along：绕**选择包围盒中心**、垂直于该轴的平面**原地**反射（源删除 + 镜像副本，一次事务/一步撤销，文字字形真反射）。**边界**：副本获得新 entity id（不是同一 group/component 对象身份）；块定义成员/子图元按名拒绝；`MIRROR` 与 `FLIP` 的选区/显示属性继承差异沿用既有规则 |
| Offset | `OFFSET` | full | 二维 |

### Construction（6；full 3 / partial 3 / pending 0）

| 工具 | token | 状态 | 边界 |
|---|---|---|---|
| Tape Measure | `DIST` | partial | 真实两点距离；`DIST GUIDE` 在两点完成后写一条**持久构造参考线**（`tables/guides.json`；两点重合时自动写 point 标记；非实体、无图层/导出/拾取，渲染为有界**虚线段**（transient overlay，dash/gap = 6/4 逻辑像素 × `view_scale`；无 view_scale 时回退模型 period；线长仍是模型包围盒 10 倍、≥1000 单位，不是真无限线））；`GUIDE POINT <x> <y> <z>` 写点标记（minor 27，渲染为 6px 三轴十字）；`GUIDE STYLE COLOR r g b`/`STYLE DASH ON|OFF` 写共享样式行（minor 30；concept 域 Styles 托盘有颜色/虚线控件）；`DIST GUIDE` 两点重合时也自动写该点标记，`GUIDE DELETE <n>` 单条删除、`GUIDE LIST`/`CLEAR` 管理。无偏移/延伸/多次复制模式 |
| Dimension | `DIMLINEAR` | full | 是 CAD 标注，不是 SketchUp LayOut 尺寸 |
| Protractor | `PROTRACTOR` | partial | 真实三点角度量具（`BeginMeasurement(Protractor)`：先点顶点、再各点一条射线，结果按 `Angle3Points` 记录并格式化角度；普通模式只读、不写文档）+ 托盘/工具栏/菜单真实工具；`PROTRACTOR GUIDE` 在三点点完后从顶点沿**第二条射线**写一条持久参考线（同一 `tables/guides.json`）；guide 点/单条删除/清空与 Tape 共用 `GUIDE POINT`/`DELETE`/`LIST`/`CLEAR`。**未建模**：其它 guide 类型/角度圆弧、无限线渲染与虚线 |
| Text | `TEXT` | full | 二维文字 |
| Axes | `UCS` | full | 会话坐标轴 |
| 3D Text | `TEXT3D` | partial | `TEXT3D <x> <y> <z> <height> <extrusion> <font\|-> <text>`：用宿主已安装的 outline 字体引擎取**已填充字形面**（与显示/TXTEXP 同一份），挤成 `AcDbSubDMesh`（上下盖 + 每个边界边侧墙），一次事务/一步撤销；SHX 描边字体按 `text3d.not_solid` 拒绝、超出预算按 `text3d.budget` 拒绝；无字体选择对话框、旋转/对齐/斜体/描边、截面或圆角 |

### Camera（9；full 6 / partial 3 / pending 0）

| 工具 | token | 状态 | 边界 |
|---|---|---|---|
| Orbit | `ORBIT` | full | |
| Pan | `PAN` | full | |
| Zoom In | `ZOOMIN` | full | |
| Zoom Out | `ZOOMOUT` | full | |
| Zoom Extents | `FIT` | full | |
| Previous | `VIEWBACK` | full | |
| Position Camera | `CAMERA` | partial | 真实两点放置：先点眼睛、再点目标 → `CAMERA` 设一个透视相机（eye/target/世界 +Z up、沿用当前 FOV），保存 2D 相机并进入 3D（只改视图，无文档写入/撤销，记 `ZOOM PREVIOUS`）。`CAMERA TWO-POINT` 把当前透视相机**放平**（target z = eye z、world +Z up、保留镜头），竖直边保持竖直；已水平时报 `camera.two_point_unchanged`。**未建模**：lens-shift 倾斜两点透视（相机俯仰时仍保持竖线）、相机高度锁定/拖动；`CAMERA WALK` 仍按名拒绝（WALK/LOOKAROUND 是独立工具） |
| Walk | `WALK` | partial | 真实视图导航：裸 `WALK` 一点捕获（走到该地面点，眼睛 z 不变）或 `WALK <distance>` 沿水平视向前进（负值后退），target 随 eye 平移（视向/距离不变），记 `ZOOM PREVIOUS`，只改视图、Viewer 合法；平面/正交视图 `walk.requires_perspective`、零步 `walk.no_distance`、垂直视向 `walk.degenerate_view`；不含碰撞/上下楼/连续按键漫游 |
| Look Around | `LOOKAROUND` | partial | 真实视图导航：裸 `LOOKAROUND` 一点捕获（固定 eye 看向该点）或 `LOOKAROUND <yaw> <pitch>`（度，绕世界 +Z 偏航、绕相机右轴俯仰，保持视距），记 `ZOOM PREVIOUS`，只改视图、Viewer 合法；平面视图 `lookaround.requires_perspective`、看向眼点 `lookaround.no_direction`、垂直极点 `lookaround.pole`；不含自由拖动/连续环视 |

### Views（7；full 7）

七个标准视图（top/bottom/front/back/left/right/isometric）由 `STANDARD_VIEWS` 与
`cad_set_view` 承担。

### Solid Tools（6；full 3 / partial 3 / pending 0）

| 工具 | token | 状态 | 边界 |
|---|---|---|---|
| Union | `UNION` | full | 精确 `Body3d{Solid,Exact}` 或闭合网格；混合选择拒绝；网格结果非精确 |
| Subtract | `SUBTRACT` | full | 同上 |
| Intersect | `INTERSECT` | full | 同上 |
| Outer Shell | `OUTERSHELL` | partial | `OUTERSHELL` 把所选**闭合网格体**经既有 manifold 布尔路径合并成一个外壳（`AcDbSubDMesh`，一次事务/一步撤销）；启动前按名拒绝 `<2` 个操作数、开放壳（`outershell.open_shell`）、非流形（`non_manifold`）、精确实体（`not_mesh`）、超预算（`budget`）与无 modeler 载体；不含“保留内部空腔/逐体 shell 偏移”，也不接受精确实体或混合类 |
| Trim | `TRIMSOLID` | partial | `TRIMSOLID`：**第一个选中体是目标**、其余选中体是刀具；经既有 manifold 布尔做 `Subtract` 折叠（`target − cutter…`），只删除目标并插入结果，**刀具行原样保留**；一行 `AcDbSubDMesh`、一次事务/一步撤销。启动前按名拒绝 `<2`、子元素/实例路径、跨空间、非网格（精确实体提示用 `SUBTRACT`）、开放壳/非流形、输入 >1M 三角形与无 modeler 载体；不含“刀具也参与后续分组/材质继承”或精确实体裁剪 |
| Split | `SPLITSOLID` | partial | `SPLITSOLID`：**第一个选中体是目标**、其余是切割体；worker 先并集切割体，再算 `target − ∪cutters`（外部）与 `target ∩ ∪cutters`（内部），**两块同时插入**、目标删除、切割体保留，一次事务/一步撤销；`splitsolid.no_intersection` / `empty_piece` 拒绝无解切割；开放壳/非流形/精确实体/跨空间/超预算/无 modeler 都在启动前按名拒绝；不含“切割体本身被分割”或精确实体分割 |

### Standard（11；full 11）

New/Open/Save/Cut/Copy/Paste/Erase/Undo/Redo/Print/Toolbars 由既有文件与编辑命令承担；
它们不是 SketchUp 特有，但官方工具栏包含这些单元。

## 4. Default Tray 面板（不计入 69 单元）

| 面板 | 状态 | 边界 |
|---|---|---|
| Entity Info | full | 属性行来自 `PropertyRow`；带 `face_sources` 的网格新增只读 `faces` 行（distinct source key 数），无面身份的网格不显示该行而不是显示 0 |
| Components | partial | 真实面板：列出块定义（名称 + 成员数）；每行 **Insert** 走 `INSERT <name>`（块名预先交给捕获，点一下就放置），名称输入 + **Create from selection** 走 `BLOCK <name>`（基点点一下即定义），**Make unique** 走裸 `MAKEUNIQUE`（克隆当前**单个**模型空间块参照的块定义，只让该实例独立；`cad_status.blocks` 新增 `<源> unique` 行，UNDO 恢复旧块表）；每行 **Replace selected** 走 `REPLACECOMPONENT <name>`（把当前选中的组件实例替换为该块定义并保留变换/属性；无选择时按钮禁用并提示，空选择/非组件/未知块按宿主具名原因原样显示；`REPLACECOMPONENT` 在 concept 与 mechanical 两域都准入）。命令层仍负责未知块/空选择/重名/不可寻址/图纸空间/缺定义/动态可见性等具名拒绝。**未建模**：组件缩略图、右键替换/重载、外部文件替换（External File）、建议块画廊/最近块、按块名替换全图引用（不是 BREPLACE 语义）、嵌套组件的就地编辑、拖放与组件浏览器搜索、多选批量设为唯一；面板只列出前 12 个（`cad_status.blocks` 的上限） |
| Styles | partial | 真实面板：两行 `WIREFRAME`/`SHADED` 走既有 `VSCURRENT <token>`（当前 token 高亮，来自 `cad_status.visualStyle`），另保留界面主题切换、**实体边线** 开关（`EDGES`，`cad_status.bodyEdges`；保留填充、隐藏 body 边线覆盖层，独立线实体不受影响）与 **边线颜色**（`EDGECOLOR DEFAULT|<r> <g> <b>`；带存储边线的 body 拆成彩色 line fragment，`cad_status.bodyEdgeColor`）。**未建模**：基于材质/贴图的 SketchUp 样式、profiles/深度提示/端点/背景等其它边/面开关、样式库保存/缩略图/水印；界面主题不是 SketchUp Style |
| Tags | partial | 独立概念 Tags 面板（`conceptTags`，`ConceptTagsPanel.tsx`）：读 `cad_layers`（自己的 `createLayersStore`，不与 Layers 面板共享 store），切换可见性走 `cad_set_layer_visible`，显示当前标签与空态/错误；Layers 面板仍保留。**未建模**：新建/重命名/删除标签、设为当前 |
| Instructor | full | 工具提示/步骤 |
| Materials | partial | 托盘真实列出**文档自己的**材质（`cad_materials` / `kind:"materials"`：名称、sRGB 色、透明度、可选纹理 key、实体/面赋值；来自 `tables/materials.json`）并可直接 `PAINT <name>` 重涂；下方保留内置 12 色调色板（首次涂刷落成文档行），`MATERIALS` 报告仍可用。**逐面涂刷**：选中网格面（pick 的 `SubElementId` / `Mesh.face_sources` key）时只涂该面，材质表行的 `faces` 快照（minor 25）；渲染器按材质把网格拆成多个 fragment（未涂面保留实体颜色，透明材质乘实体 alpha），陈旧 face key 不重映射并报 `representation.material_face_inert`。**编辑器**：`MATERIAL <name> RENAME|COLOR|TRANSPARENCY|TEXTURE|DELETE` 直接改文档材质行（rename 保 seq/赋值；delete 清实体与面赋值；一步撤销）；面板文档材质行提供 **Edit**（名称/颜色/透明度/纹理 key，按变更字段各发一条命令；多字段保存是多步撤销）与 **Delete**。**纹理**：`cad_textures`（`kind:"textures"`）列出连接器已存入文档的 base-colour 纹理 key 与字节数（glTF/SKP 导入；无文档=空列表，无 lane 的载体具名拒绝）；材质行可引用其中一个 key（minor 55），`PAINT` 后渲染期把 key 落到 `Mesh`/`MeshWithStoredEdges`，无 UV 时生成平面 XY UV（importer UV 优先，文本 glyph 除外）；**未建模**：独立纹理文件导入命令、UV 编辑器/投影/平铺比例偏移、非网格实体纹理、材质缩略图/拖放；整实体涂刷仍在 |
| Scenes | partial | 真实面板 + `SCENE SAVE/RESTORE/LIST/DELETE/RENAME`：场景保存相机、2D/3D、工作平面、空间与 `WIREFRAME`/`SHADED` 样式（`tables/scenes.json`，minor 20），保存每个图层**保存时的有效可见性**（行的 `tags` 快照，minor 23）、文档 **Shadows/Fog 记录**（行的 `display` 快照，minor 24）、**显式逐实体柔化角度**（行的 `soften` 快照，minor 28）、**无显式柔化的 body 列表**（行的 `soften_cleared`，minor 29）、**会话隐藏的顶层实体**（行的 `hidden`，minor 31；空数组是真实快照，旧档缺字段则不触碰隐藏集）与**文档剖面**（行的 `section`，minor 32；`null` 是真实“无平面”捕获）；恢复把标签快照作为会话图层覆盖应用（不写图层表），阴影/雾各写一次，柔化按一次 display 属性事务写回显式值并清空 cleared body，隐藏集只替换当前文档的顶层 refs（嵌套/子元素隐藏保留），剖面有差异时写一次 section slot（一步撤销），Viewer 下有差异的恢复在改动前按 `PermissionDenied` 拒绝。`RENAME <old> <new>` 只改行名（旧/新名可带空格或引号；一次 revision/一步撤销，保留全部快照与行位置；活动场景名由面板在确认后同步），不恢复视图。**未建模**：场景缩略图、隐藏几何/边级快照、多剖面/section box；剖面带孔/非流形切面不封盖、不裁 wipeout mask/点云 |
| Shadows | partial | 托盘面板（开关 + 方位角/高度角 + 应用）+ `SHADOWS [ON|OFF|SUN <az> <elev>|CAST ON|OFF]`：把文档太阳当作方向光替换相机相对 key light，`tables/display.json`（minor 22），一次写入一步撤销。**投射阴影**（ADR-0113）：`cast` 行（minor 56）开启时原生 wgpu 建 2048² 深度图 + 3×3 PCF，只乘太阳漫反射项；2D 与 cast 关闭不建 pass，cast 关闭像素不变。`dom-canvas` 拒绝 `CAST ON`（`unsupported-runtime: shadows.cast`）。**未建模**：地面接收体/shadow catcher、软阴影/半径、light/dark 滑杆、日期时间/北向角、逐面 cast/receive、拖动实时预览；面板 hint 与命令报告都写明 |
| Fog | partial | 托盘面板（开关 + 区间 + 颜色）+ `FOG [ON|OFF|RANGE <start> <end>|COLOR <r> <g> <b>]`：可见颜色 shader 按片元到视点距离向雾色混合（模型单位区间，`tables/display.json` minor 22）；没有天空/背景混合、没有距离百分比表达 |
| Match Photo | partial | 真实面板 + host read（`cad_match_photo` / `kind:"matchPhoto"`）：明确报告 `modeled:false` 与稳定原因（照片匹配模型未建模：无照片导入/相机求解/照片背景），Camera 菜单行打开该面板（`SHELL_ACTIONS.matchPhoto`），面板动作按钮 dispatch `MATCHPHOTO`，命令以 `matchphoto.not_implemented` 具名拒绝；不伪造照片列表 |
| Soften Edges | partial | 托盘面板（角度 0..=180 + 应用）+ `SOFTENEDGES [<angle>]`：按相邻显示三角形夹角隐藏柔化边（默认 20°，0 只隐藏共面边），per-entity 存 `render_attributes.soften`（minor 21），一次写入一步撤销；没有 Smooth normals/逐边手工柔化；场景可捕获/恢复显式 `render_attributes.soften`，并清除保存时无显式值的 body（ADR-0090/0094） |
| Overlays | partial | 真实面板 + host read（`cad_overlays` / `kind:"overlays"`）：只读列出**渲染器实际拥有**的叠加通道（坐标轴/网格/选中高亮/捕捉提示/选择框/悬停高亮/测量读数/绘制预览）及其当前开关；没有用户管理的叠加定义模型，动作按钮 dispatch `OVERLAYS`，以 `overlays.not_implemented` 具名拒绝 |
| Outliner | partial | 托盘面板（`cad_outliner` 只读投影：分组 / INSERT / 模型空间实体 / 块成员，前序 + `depth`，本地展开折叠）+ 点名称走既有 `cad_select_entities` 选择（分组发全部成员；块成员行不可选并说明原因）；**分组行可改名**：行内输入 dispatch 既有 `GROUPEDIT "<name>" RENAME "<new>"`（一步撤销；名称含 `"`/换行时按钮不提供）；行可 **Hide**（先 `cad_select_entities` 再 `HIDEOBJECTS`，隐藏态由 `cad_outliner.hidden` 标注）、隐藏行可 **Show**（同一选择后 `SHOWOBJECTS`，只移除选中 refs）并有 **Show all hidden**（`UNISOLATEOBJECTS`）。**多选 + Group selected**：Ctrl/Cmd/Shift 点击行累计选择，名称输入 dispatch 既有 `GROUP CREATE "<name>"`（一步撤销；名称含 `"`/换行时按钮禁用）。**拖拽归组**：把行拖到分组行上先 `GROUPEDIT "<旧组>" REMOVE` 再从 `GROUPEDIT "<目标>" ADD`（两步撤销）；分组成员行有 **Remove from group**；拖到 **Ungroup** 区域按旧组 `GROUPEDIT REMOVE`（一步/组）。**行重排**：顶层 entity/INSERT 行与**分组成员 entity 行** ↑/↓ 先选同 scope 的 [相邻行, 当前行] 再 dispatch `DRAWORDER BELOW/ABOVE`（一步撤销；顶层与组内成员均按 `(draw_order, id)` 排序）。分组行本身、块成员顺序与嵌套展开仍未建模，只投影模型空间 |

## 5. 本轮验收与后续

- **P-MESH-0（已实现 2026-11-26）**：网格内核接缝 + 真实布尔/修复**原语**
  （`MeshModeler` 在 `cad-kernel-manifold`，真实内核测试）。
- **P-MESH-1a/1b（已实现 2026-11-26）**：复用 `UNION`/`SUBTRACT`/`INTERSECT` 接网格体
  （结果写新的 `AcDbSubDMesh`，不冒充来源/精确）；`MESHREPAIR`（orientation）与
  `MESHREBUILD`（winding rebuild）修复闭合网格，返回 `Partial` 报告；worker + 取消 +
  陈旧检查 + 一条事务/一步撤销。open shell 仍按 `mesh.not_closed` 拒绝。
- **P-MESH-2（已实现 2026-11-26）**：SKP 面身份（`Mesh.face_sources`）+ 面选择
  `MOVE`/`PRESSPULL` + `MESHREFINE` 细分 + `MESHSMOOTH` 平滑；边选中使用几何派生
  `mesh:edge:<bits>` key，`MOVE` 平移两个端点，全部在无内核共享层 `cad-mesh-edit`。
  wire-only 边/跨多个三角形边的 stored polyline 仍不可编辑。
- **P-MESH-3（已实现 2026-11-26）**：`MESHCAP` 对简单边界环做补片并逐洞报告；平面环直接补，
  非平面环投影到最佳拟合平面后补并标 `non_planar`；多个独立环各自补；共面嵌套环按奇偶深度
  成组，外环以内环为孔做环带（annulus），深度 2 的岛独立补；自交/退化环、同向绕行或找不到
  可见桥的嵌套组仍按名拒绝且保持开口。
- **真实 SKP 样本（2026-11-26）**：本地 `house.skp`（2,237,796 bytes，SHA-256
  `9cd2689df7c1bf0d1ce0d496e4e83c9367abab6d8ff3e21dc9bb8162e982dd30`，不入库）导入
  64 meshes / 1440 triangles；`face_sources` 1440 条、28 个 distinct keys；网格内核拓扑
  21 closed / 41 open / 2 non-manifold（后者也带 boundary edge，按 `mesh.not_closed` 拒绝），
  21 个闭合网格修复成功、41 个开放网格按 `mesh.not_closed` 拒绝。该 SKP 测试仍是内核级；
  app 命令路径由 `mesh_command`/`mesh_real_samples` 覆盖。详见 `docs/validation-mesh-2026-11-26.md`。
- 工具层与托盘面板都没有 `pending`；Match Photo/Overlays 是只读/具名拒绝的真实面板（ADR-0075），
  其余面板也都已有真实 body；Shadows/Fog/Outliner/Scenes/Soften Edges/
  Protractor 都已是有真实命令与面板的 `partial`（`cad_display`/`cad_outliner`/`cad_scenes`）。
  任何一项实现都要同时改本表、改 UI（从 `pending` 改为命令）并补契约测试。
- **Linux 客户端 SKP 证据（2026-11-30）**：`scripts/linux-concept-evidence.sh` 用
  `YACR_PROBE_CAD_SCRIPT_FILE` 在真实 `app-linux`（Wayland `native-below`，Quadro P620 /
  Vulkan / Mailbox）中打开本地 `house.skp`（66 个预览实体），切到 `concept`，用 synthetic
  DOM pointer events 画两组矩形轮廓 + LINE 路径，两次 Follow Me 各生成一个
  `AcDbSubDMesh`；点击一个 `followme.wall.0.3` 面并 `ERASE`（三角形 `12→10`、面 `6→5`，选择清空，
  `UNDO` 恢复 `12`）；另一个共线两段 `PLINE` 路径的 Follow Me 体点击交汇边并 `ERASE`
  合并两个共面墙面（面 `10→9`、三角形仍 `20`，`UNDO` 恢复 `10`）；再把两个 `AcDbSubDMesh`
  `UNION` 成**一个**结果体（实体 `73→72`，网格行 `2→1`）。取点前按
  `cad_status.snapEnabled` 关闭 object snap，避免房屋存储边把
  第二个轮廓吸成非平面。**不是 OS 鼠标**、不是像素/性能或 SketchUp/Trimble 验收；
  `house.skp` 仅本地（`.gitignore`，入库许可未确认）。详见
  `docs/validation-linux-concept-2026-11-30.md` 与
  `docs/validation-linux-mesh-erase-2026-11-30.md`。
- **Web 概念域点击验收（2026-11-30）**：`scripts/web-ui-concept-case.cjs`（接入
  `scripts/web-ui-smoke.cjs`）用真实点击覆盖：域切换、69 个工具单元、9 个菜单、13 个托盘
  面板、`Line`/`Rectangle`/`Erase`、**两次 Follow Me**（点击画矩形轮廓 + LINE 路径 →
  `AcDbSubDMesh`）、**Union**（两个网格 → 一个结果体）以及 69 单元有界 sweep。
  真实 GPU（NVIDIA Quadro P620 / ANGLE Vulkan）与 SwiftShader 各 **35/35 checks**；后者只是
  软件渲染下的 UI/命令证据。外部 CC0 `fixtures/gltf/BoxVertexColors.glb` 由
  `cargo test -p cad-connector-gltf --test cc0_box_vertex_colors` 覆盖导入契约，**不能**
  从这个只编了 DWG/DXF 的 Web 包打开。sweep 只验证入口，不证明 30 个 `tool-started` 单元的
  完整语义；该 Web 用例不覆盖 native 宿主或 `.skp`。详见
  `docs/validation-concept-ui-2026-11-30.md`。
- **官方行为深测第一轮（2026-12-12）**：新增概念域 typed-argument 谓词直测
  （`apps/desktop-ui/test/concept-argument-grammar.test.ts`）、Measurements box 官方对照
  （`concept-measurements-official.test.ts`）、概念命令所有权全表（`command-domains.test.ts`
  遍历 `DOMAIN_COMMANDS.concept`）、`FLIP` 文字真反射与 `TEXT3D` 退化尺寸契约；并修正本地
  `SCENE` 网关只按空格/制表符切分关键字（与宿主 `scene_grammar.rs` 逐字一致）。本轮只有
  Rust/Node 契约与 fmt/clippy 证据，无 GUI/GPU/像素/真机。详见
  `docs/validation-concept-parity-2026-12-12.md`。

## 6. UI 外观与交互复刻（2026-12-23 起）

- **顶部 chrome**：菜单栏下方的横向 Getting Started 工具栏（`ConceptTopToolbar`）与
  左侧 Large Tool Set（`DomainToolbar`）按官方界面量图值排版，图标/按钮复用真实命令，
  无 pending 假按钮。工具栏显示与选项由 `concept/toolbar-prefs.ts` 的 9 行 store 控制；
  `View > Interface > Toolbars` 打开 `ConceptToolbarsDialog`（408×343 Toolbars/Options
  两页签；Reset/Reset All 真实；New/Rename/Delete 因自定义工具栏未建模而禁用）。
- **默认面板**：右侧 `ConceptTray` 359px，面板默认折叠，标题行/面板头/关闭按钮与右键
  面板清单（✓ 可见性切换）按 2026.0 Release Notes 行为实现；`tray-layout.ts` 为
  chrome-local 可见性 store。Manage Trays / Make Tray / 面板拖拽/浮动仍 **未实现**。
- **状态栏/Measurements**：`ConceptStatusBar`（34px 高、左侧提示、右侧 200×28
  Measurements 框），复用共享参数投影与 `ParameterControls`；Geo-location 状态栏按钮
  未建模，**没有**伪造按钮；Model Info 按钮已在第二轮接入（见 6.1）。
- **证据边界**：像素值来自官方 Help 参考图的人工量取并锁定进前端 fixture/CSS 断言；
  没有许可截图的逐像素 diff、真实宿主鼠标点击或其它平台运行时验收。参考截图不
  入库。详见 `docs/validation-sketchup-ui-2026-12-23.md`。

### 6.1 第二轮（2026-12-23）

- **Preferences / Model Info**：`Window > 首选项` 打开 704×410/492 的
  `ConceptPreferencesDialog`（10 分类，Workspace 的“使用大工具按钮”与 Reset Workspace
  真实作用于 toolbar-prefs/tray-layout；Shortcuts 为真实只读表；其余页为官方形状禁用
  控件）。`Window > 模型信息`（也由状态栏左侧 info 按钮打开）打开 474×396 的
  `ConceptModelInfoDialog`（11 分类；Statistics/File/Units 显示真实状态数据；其余页
  禁用控件）。两者均为 chrome-local fixed 覆盖层，不写文档、无新 host 设置通道。
- **Tags/标记**：`ConceptTagsPanel` 使用真实 `createLayersStore` 支持新建、重命名、
  设为当前、可见性与删除（宿主原话失败显示）；中文面板标题/文案用官方“标记”。
- **Materials**：Select 页按官方 2026 面板重做（122px 预览框与颜色推导的 CSS 立方体、
  只读名称、Select/Edit、来源筛选、5 列立方体网格）；Auto/Cube/Flat 预览模式是
  chrome-local 会话状态（不持久化），纹理仅显示真实 key 指示；PAINT/MATERIAL/
  MATERIALS/材质浏览器等真实命令全部保留。
- **AI 插件**：修复开发模式（Vite）下插件脚本/样式 URL 错误落到 `tauri://localhost/`
  的问题（使用实际文档 base 解析），开发与生产均能加载 AI 助手侧栏插件。

### 6.2 第三轮（2026-12-23）

- **托盘管理**：`Window > 管理托盘…` 打开 504×518 的 `ManageTraysDialog`（左列默认
  面板、右列 14 个真实面板复选框改写 `tray-layout` 可见性；New/Rename/Delete 因多托盘
  未建模而禁用）；托盘/面板标题右键菜单也有入口。
- **场景标签栏**：文档标签下方新增 concept 专用 `ConceptSceneTabs`：读 `cad_scenes`，
  点击 `SCENE RESTORE <name>`，`+` 以自动名称 `SCENE SAVE <name>`；确认后才点亮激活态；
  命令走唯一 `submitCommand` 漏斗，失败显示真实原因。激活态不跨文档持久化。
- **Shadows/Fog/Soften 面板**：按官方布局重绘；真实接线 `SHADOWS ON|OFF|CAST|SUN`、
  `FOG ON|OFF|RANGE|COLOR`、`SOFTENEDGES <angle>`；时间/日期/On faces/On ground 等未建模
  官方控件禁用并中性提示。
- **工具栏变体与术语**：Line/Arc/Rectangle 的 caret 打开真实变体菜单（Line/Freehand、
  Arc 三类+Pie、Rectangle/Rotated Rectangle），无 Lasso 不造假项；顶部/左侧工具栏只在
  有 variants 时显示 caret。中文术语更新为使用入门、扩展程序、实体信息、默认面板、卷尺、
  橡皮擦、2/3 点弧形、旋转矩形等（未确定的未改）。无长按开菜单；菜单共享 key 与工具栏
  新标签可能不完全一致。

### 6.3 第四轮（2026-12-23）

- **Entity Info**：`EntityInfoPanel` 显示真实选择摘要、Info/Controls 页签、Tag/Instance/
  Definition/Type 字段与真实选择属性行；Controls/Toggles 无真实数据时为禁用/空态，
  字段只读（编辑仍走 Properties）。机械的 `mechanical.properties` 会复用此组件。
- **Components**：`ComponentsPanel` 提供真实搜索过滤（大小写不敏感/无结果）、模型中
  集合头/真实总数/中性预览、组件行 Insert/Replace 与创建/设为唯一；保留全部既有真实
  命令；只渲染 status.blocks 前 12 行（超过有真实截断提示，搜索仍覆盖完整列表）；
  不伪造缩略图/组件库。
- **Scenes**：Scenes 面板改为真实 `+` 自动命名保存（复用 scene-tabs 命令构造/确认），
  场景卡片列表（真实名称/space/style/3D，占位缩略图槽），行内 Restore/Delete（删除
  二次确认），保存/删除等待 `cad_scenes` 读回确认，失败/未确认不假成功；无 Update/
  Rename/Export/Animation/Play 假按钮。
- **Outliner**：搜索框（type=search/Escape 清空）、kind 图标、折叠 chevron、眼睛可见性
  按钮与选中/匹配/隐藏样式；搜索保留匹配行+祖先且不修改原折叠集；过滤期间暂停排序/
  拖拽/折叠（中性提示），其余真实操作保留。

### 6.4 第五轮（2026-12-23）

- **Styles**：`StylesPanel` 提供 Select/Edit 外观，当前样式预览与两个真实样式瓦片
  （`VSCURRENT WIREFRAME|SHADED`）；Edit 中保留真实 `EDGES`/`EDGECOLOR`/`GUIDE STYLE`
  控件并保留 ThemeToggle 额外功能，官方其它类别禁用中性提示，无假样式库。
- **Instructor / 实用面板**：`InstructorPanel` 显示当前工具名/提示/当前步骤/按键与禁用
  媒体占位；Match Photo/Overlays/Make 2D 统一 `.concept-utility` 外观，真实读取/拒绝/
  命令语义不变。
- **菜单**：Window 拆为官方五组（trays/preferences/services/components/panels），
  Edit/Camera/Tools 新增真实命令入口（BLOCK/HIDEOBJECTS/UNISOLATEOBJECTS/PURGE/
  PROJECTION/ERASE）；New Tray、3D Warehouse、Collaboration Bar、Component Options/
  Attributes、Extension Manager、Help Center 为 honest pending；Default Tray 仍为直接
  切换行，未做逐面板子菜单。
- **托盘拖拽/浮动**：面板标题可拖拽重排（Alt+↑/↓ 键盘同效），拖出默认托盘成为页面内
  浮动面板窗（340px、可拖标题、停靠/关闭/焦点/Esc），停靠回默认托盘，Manage Trays 与
  隐藏/Reset 联动；顺序/浮动/位置为会话级不持久化；无 Make Tray/多托盘/托盘间拖拽。

### 6.5 第六轮（2026-12-23）

- **Preferences 真实设置**：General 的自动保存间隔（真实 `recoveryInterval`，精确秒
  0..3600）与 Compatibility 的鼠标滚轮反转（真实 `zoomWheel`）已通过既有
  `cad_settings`/`cad_set_setting` 真实读写（OK 只写变化字段并回读确认，失败保留草稿；
  Cancel/X 丢弃）；其它页仍禁用/只读。
- **Model Info Units**：Units 页可编辑真实 document units（Length format/precision/unit、
  Angle format/precision/direction/clockwise），经 `UNITS ...` 命令逐条提交，页面内
  Apply + 关闭/切页丢弃草稿；Area/Volume/吸附等无后端字段禁用 `—`。
- **Materials Edit**：Edit 页按官方分组重排，真实 Name/Color/Opacity/Texture 字段与
  Save/Cancel/Delete 命令保留；PBR/Image Size/Colorize/Section Fill 等无后端字段禁用
  中性提示；Select 页与预览模式不变。
- **Default Tray 子菜单**：`Window > 默认面板` 为可勾选子菜单（显示/隐藏默认面板 +
  14 个面板项），勾选反映真实 tray layout（浮动算可见），通用菜单 renderer 可选
  `menuChecked` 支持 `menuitemcheckbox`/`aria-checked`；其它域菜单行为不变。

### 6.6 第七轮（2026-12-23）

- **多托盘**：命名自定义托盘（每面板唯一归属 hidden/Default/自定义），Manage Trays 可
  新建/重命名/删除、按托盘勾选移动面板；`Window > New Tray...` 打开 Manage Trays 并
  聚焦新建；浮动面板右键“设为托盘”；自定义托盘为页面内 fixed 窗口（可拖动/置顶/折叠/
  关闭仅隐藏）；跨托盘拖拽已接线；会话级不持久化，无 OS 窗口、无自定义托盘内部重排。
- **自定义工具栏**：Toolbars 对话框 New/Rename/Delete 真实可用（New 选名称+工具）；
  自定义 toolbar 会话级 store，可见行渲染在 Getting Started 下方，按钮走共享
  runItem；内置项不可改名/删除；Reset All 不删除自定义；创建后无内容编辑 UI。
- **Model Info 深链与 Purge**：打开可指定分类（geo pin 状态栏按钮打开 geo-location），
  Statistics Purge 启用时关闭 Model Info 并打开真实 Purge 对话框；Fix Problems 保持
  禁用；Geo 页仍无真实位置数据。
- **Entity Info Tag**：layer 行可编辑时 Tag 变为标签下拉（真实 `cad_layers` 读取 +
  `applySelectedProperty('layer', name)` 写入，等待宿主回显确认、失败原话/重试/禁用）；
  其它字段/Controls/Toggles 仍只读。

### 6.7 第八轮（2026-12-23）

- **工作区持久化**：托盘布局（hidden/order/floating/positions/自定义托盘/栈）写入
  `localStorage['yacr.concept.trayLayout']`；工具栏偏好与自定义工具栏写入
  `yacr.concept.toolbars` / `yacr.concept.custom-toolbars`；均为 versioned JSON、严格
  校验/损坏回退/不可用降级内存、无跨 tab 同步；位置拖动 150ms 防抖，Reset 清键。
- **Model Info File**：真实文件名只读 + Title/Author/Subject/Keywords/Comments 可编辑
  input（以及既有 custom 字符串属性）通过 `DWGPROPS <KEY> "..."` 逐字段提交；引号/
  控制字符本地拒绝；Apply dirty 才可用，关闭/切页丢弃草稿。
- **Preferences Shortcuts**：真实搜索/函数列表/Add Shortcut 捕获/Assigned 列表/Clear/
  Reset All；自定义快捷键覆盖与默认表持久化到 `localStorage['yacr.concept.shortcuts']`；
  支持单字母 a-z 与 Shift+字母，Space 仍 Select，Ctrl/Alt/Meta 等拒绝；编辑即时生效，
  Cancel 不撤销；Import/Export 禁用。

### 6.8 第九轮（2026-12-23）

- **Scenes 激活与更新**：Scene Tabs 与 Scenes 面板共用会话级 active scene store；面板
  提供真实“更新场景”按钮，经 `SCENE SAVE <active>` 更新当前场景（active 只由已确认的
  恢复/保存设置，初始未知，不伪造高亮；unchanged no-op 不谎报修改）。
- **工具栏反馈**：顶部/左侧/自定义工具栏按真实 `cad_status.tool` 高亮活动工具，并在
  tooltip 中显示当前默认或自定义快捷键（如 `Line (L)`）；待定/变体父项/未知命令不
  误高亮；仅 concept 域启用。
- **Materials 预览模式**：Auto/Cube/Flat 缩略图模式持久化到
  `localStorage['yacr.concept.materialsView']`，Select/Edit 预览共享；损坏/不可用回退
  Cube，reset 清键。
- **Workspace 工具栏开关**：Preferences Workspace 新增真实“显示入门工具栏”/“显示大工具
  集”开关，立即联动并持久化 toolbar store（与 Toolbars 窗口共享同一状态；Cancel 不回
  滚这两项）。

### 6.9 第十轮（2026-12-23）

- **自定义工具栏编辑工具**：Toolbars 对话框选中自定义行后可“编辑工具…”，复用新建模态
  勾选真实工具，经 `setCustomToolbarTools` 增删；未知/重复被拒绝，取消不改，空工具集
  允许。
- **菜单真实入口**：Preferences 支持打开指定页深链（Help > Shortcuts 直达快捷键页）；
  Extensions > Extension Manager 经 concept 专用 action 打开现有 Options/Plugins 页；
  剩余 7 个无后端菜单项继续禁用中性提示。
- **Components 分解 / Outliner 缩放**：Components 在真实选择且命令可准入时提供
  `EXPLODE`；Outliner 基于宿主选择提供 `ZOOM OBJECT`；均走唯一命令 funnel，宿主拒绝则
  显示真实错误。
- **菜单快捷键提示**：concept 菜单行右侧显示当前默认或自定义快捷键（`O`、`H`、`Z`、
  `Shift+Z` 等），随快捷键覆盖实时更新；其它域菜单不显示、不改变 DOM/role。

### 6.10 第十一轮（2026-12-23）

- **Preferences 更多真实设置**：General 新增“显示格式转换通知”（`formatNoticeEnabled`）；
  Files 新增本应用“支持文件搜索路径”真实列表（`supportFileSearchPaths`：添加/移除/上下
  移，OK 仅变化时写一次有序数组并回读确认）。
- **Entity Info 可写属性**：其他属性区将 host 可写的 `color`/`linetype`/`lineweight`/
  `transparency` 接真实编辑（grammar 校验、真实 options 才 select、不造假值；经
  `applySelectedProperty` 写入并等待回显/超时/重试，Tag 仍专用）。
- **应用内帮助中心**：Help > 帮助中心打开本地参考窗口，分类/搜索真实工具、说明、当前
  快捷键与命令名；“运行工具”经唯一 funnel 执行并可失败显示原话；只覆盖真实 command，
  无在线文档/外链。帮助中心菜单不再 pending（剩 6 个无后端项）。
- **Chrome 小完善**：concept 域 `Shift+S` 聚焦标题栏搜索框（非命令行派发）；
  托盘位置防抖写入在 `pagehide`/`beforeunload`/卸载时 flush。

### 6.11 第十二轮（2026-12-23）

- **自定义托盘内重排**：自定义托盘窗口内面板标题可拖拽重排（同托盘按指针前后插入）
  并支持 `Alt+↑/↓`；跨托盘拖到窗口仍 append，Default/Manage Trays 语义不变；重排立即
  持久化。
- **自定义工具栏工具顺序**：New/Edit Tools 模态新增有序工具列表与上移/下移按钮，按
  用户选择顺序保存（去重/未知仍拒绝），空工具集允许。
- **Model Info File 自定义属性**：可新增、删除/撤销既有自定义属性（本地草稿，Apply 时
  经真实 `DWGPROPS CUSTOM` 写/删），空名/空值/引号/控制字符/重复校验，失败保留草稿与原话。
- **Outliner 擦除**：基于宿主真实选择与 `ERASE` 准入新增擦除按钮，走唯一命令 funnel；
  host 单事务/一步撤销，无假确认/假成功，失败显示原话。

### 6.12 第十三轮（2026-12-23）

- **场景重命名**：新增真实 `SCENE RENAME <old> <new>`（支持引号与 `\"`/`\\` 转义）、
  DB 原位改名保留全部场景内容与顺序/一步撤销、App 诊断 `scene.renamed`；Scenes 面板
  新增“重命名场景”行内编辑（校验/Enter/Escape/aria/失败原话），确认后共享 active
  scene store rekey，标签高亮同步；Tabs 暂未双击重命名。
- **Model Info > 组件**：Components 页展示真实 `cad_status.blocks` 列表（名称/成员数/
  总数、空态/不可用态），只读不造假，无描述/缩略图/动作。
- **Default Tray 动态标签**：`Window > 默认面板` 的显隐行根据真实 tray 状态显示
  “隐藏默认面板”/“显示默认面板”；共享菜单 renderer 支持可选 `menuLabel` resolver，
  其它域/无 resolver 行为不变。
- **Components 双击/键盘插入**：真实组件行可双击或聚焦后 Enter/Space 插入（与行按钮
  共用唯一 handler，经 shell funnel），无单击误插入/嵌套按钮冒泡，失败显示原话。

### 6.13 第十四轮（2026-12-23）

- **Scene Tabs 重命名**：tab 双击或 `F2` 进入行内重命名（预填/Enter/Escape/blur），
  经真实 `SCENE RENAME` 提交；单击恢复加 400ms 延迟消歧双击；成功确认后仅在原 active
  时 rekey，非 active 重命名不改 active；失败保留编辑并显示宿主原话。
- **Outliner 右键菜单**：行右键显示真实 Zoom Selection / Erase / Rename / Hide-Show /
  Group / Remove from Group；菜单项只反映真实门控，禁用有中性提示；键盘/焦点/点击外
  语义完整；未选中行先走真实选择 wire。
- **Manage Trays 删除确认**：删除自定义托盘先显示窗口内确认层（含名称与面板回默认
  说明），确认才删除；取消/Escape/遮罩/切换/外部删除/Reset 均安全清理确认；焦点与
  aria 完整。
- **Model Info Credits / Rendering**：Credits 显示真实 author（空态中性），Rendering
  显示真实 visualStyle/边线/边线颜色/参考线样式；无后端按钮仍禁用，缺失字段显示不可用。

### 6.14 第十五轮（2026-12-23）

- **Scenes 纯大小写重命名**：Scenes 面板与 Scene Tabs 共用 `sceneRenameStoredName` 确认
  逻辑，纯大小写改名不再因旧名仍存在而误报未确认；失败保留编辑器与宿主原话。
- **Scene Tabs 右键菜单**：真实 tab 右键提供恢复、更新（仅激活场景）、重命名、删除
  （同浮层二次确认）；右键不改 active，菜单含键盘/焦点/点击外关闭与禁用中性提示。
- **Section Plane 菜单**：View > 显示 的剖切平面项成为真实子菜单：显示/隐藏/切换/列出/
  清除，经已有 SECTIONPLANE 语法和宿主；SET 仍走命令行输入。
- **Instructor 了解更多**：当前工具可映射到真实帮助条目时启用，打开 Help Center 并
  预选该工具；无映射工具禁用并给出中性提示，无外链/假帮助。

### 6.15 第十六轮（2026-12-23）

- **自定义托盘/面板标题右键菜单**：标题或托盘内面板标题右键弹出 14 面板勾选清单，
  可把面板移入该托盘或移回默认托盘；支持键盘/焦点/点击外关闭，并与拖拽/折叠/关闭/
  Manage Trays 共存。
- **ScenesBody 拆分**：Scenes 面板体从 `tray-display-bodies.tsx` 迁到
  `ConceptScenesPanel.tsx`，原文件降至 514 行；行为、导出与 tray dispatcher 保持不变。
- **设置剖切平面对话框**：View > 剖切平面 > 设置剖切平面… 打开六数字输入（Origin/Normal），
  本地校验后生成真实 `SECTIONPLANE SET ...`，经唯一命令 funnel 提交并等待宿主日志确认。
- **Model Info > 组件清理**：Components 页新增真实“清除未使用项”，在命令准入时先关闭
  Model Info 再打开既有 Purge 对话框，不显示假清理结果。

### 6.16 第十七轮（2026-12-23）

- **自定义托盘停靠**：自定义托盘可停靠左/右或浮动（右键菜单/Manage Trays），停靠后
  作为 Workspace 的真实 flex 栏占位（左：工具栏后、画布前；右：画布后、默认托盘前），
  空侧不占位；支持多托盘纵向堆叠、折叠/关闭/面板拖拽/右键菜单；停靠状态持久化，移动
  端不显示停靠栏（可切回浮动），Default Tray 仍固定右侧。
- **浮动临时托盘标题右键菜单**：窗口标题右键提供真实 Make Tray / Close，含键盘/焦点/
  点击外关闭；Make Tray 失败保留临时窗并显示中性提示，不假成功。
- **View > 网格/用户坐标系勾选**：Grid 与 UCS 图标行按真实 `status.gridEnabled`/
  `ucs.iconVisible` 显示 checkmark，缺失字段保持普通菜单行；UCSICON 命令仍为 UCS 报告
  （图标切换需 `UCSICON ON|OFF`）。

### 6.17 第十八轮（2026-12-23）

- **Model Info Dimensions / Text**：Dimensions 页显示真实 `status.dimStyles`（名称/当前/
  大小/比例/小数位/文字样式等），Text 页显示真实 `status.textStyles`（字体/字体样式/
  大字体/高度/宽度/注释性等）；只读、缺失显示不可用、保留原禁用设置控件。
- **UCS 图标菜单**：View > UCS 图标行改用真实裸 `UCSICON` 切换命令，勾选仍反映
  `ucs.iconVisible`；原 UCS 工具仍在工具栏/命令行/Help，但菜单不再有 UCS 报告行。
- **Default Tray 浮动/停靠**：Default Tray 支持停靠左/右或浮动（标题右键菜单、pin/双击
  停靠、X/Escape 隐藏），浮动时脱离右侧 flex 列并在页面内浮动（可拖标题/位置 clamp）；
  状态持久化；移动端不渲染浮动 Default Tray（偏好保留）。

### 6.18 第十九轮（2026-12-23）

- **Component Attributes 菜单**：`Window > Components > 组件属性` 改为真实 `BATTMAN`
  命令入口，经唯一 funnel/local selector 打开已实现的 Block Attribute Manager；
  无文档按文档范围准入禁用；`Component Options` 仍为 pending。
- **Preferences Drawing 真实设置**：新增“光标与网格”分组：显示网格（`grid`）、
  十字光标大小（`crosshairSize` 1..100%）、拾取框大小（`pickboxSize` 1..50px），经
  既有设置读写/草稿/回读确认；读取 `crosshairPercent`、写入 `crosshairSize`；
  官方禁用控件保持不动。

### 6.19 第二十轮（2026-12-23）

- **Tags 颜色编辑**：点击标记色块展开行内编辑器，可输入真彩色 #RRGGBB（原生取色器）
  或索引色 aci:1–255，经真实 `setProperty(layer,'color',...)` 写入并重读刷新；ACI 与
  RGB 分开（改 RGB 明确转为 true color）、本地校验、失败原话/取消不写/焦点返回。
- **Manage Trays 默认托盘停靠**：选中 Default Tray 时显示真实“停靠位置：左/右/浮动”
  单选，直接读写 Default Tray 停靠状态并持久化；隐藏时仍可设置偏好；与自定义托盘
  停靠控件互不串扰；无新 i18n/新 IPC。

### 6.20 第二十一轮（2026-12-23）

- **Tags 搜索与线型**：工具栏新增搜索过滤（仅过滤真实图层行，无 folder/假分组）；
  Dashes 列改为真实线型下拉，选项来自 host `currentProperties.linetypeOptions`（过滤
  ByLayer/ByBlock），经 `setProperty(layer,'linetype',...)` 写入并重读；缺失选项/符号
  时禁用不造假；编辑/过滤时安全关闭行内颜色与重命名编辑器。

### 6.21 第二十二轮（2026-12-23）

- **Outliner 重命名快捷**：真实分组行名称双击或聚焦名称按 F2 进入现有行内重命名
  （自动全选、Enter 提交、Escape 取消）；双击只选择一次不折叠，输入/按钮内 F2 不触发；
  无 GROUPEDIT/非分组行保持原行为。
- **Scenes 面板右键菜单**：真实场景行右键提供恢复、更新（仅活动场景）、重命名、删除
  （菜单内确认阶段）；右键不改 active，菜单含键盘/焦点/点击外关闭与禁用中性提示；
  与 Scene Tabs 菜单复用同一模型。

### 6.22 第二十三轮（2026-12-23）

- **F1 帮助中心**：concept 域 F1（非输入/对话框/IME 等上下文）打开本地帮助中心；
  有活动工具可映射时预选当前工具，否则打开首页；捕获阶段阻止浏览器/共享快捷键并
  复用现有 Help Center，无新命令/IPC。
- **Model Info Text 当前样式**：Text 页按真实 `currentProperties.textStyle` 标记当前
  文字样式（trim/大小写不敏感匹配）；不在文字样式列表中时以真实说明呈现、不伪造行；
  缺失 current 时不显示任何当前标记。
- **iOS 独立 CI**：`.github/workflows/ios.yml` 仅保留 `workflow_dispatch`，分支 push
  不再自动运行；发布 tag 的 `ios-release` 仍由 `build.yml` 负责。

### 6.23 第二十四轮（2026-12-23）

- **Scenes 播放动画**：Scenes 面板新增真实播放/停止按钮，场景 >=2 时按 active 下一项
  环绕次序逐个 `SCENE RESTORE`（每步经唯一 funnel，等待确认后延迟 1.5s），每个场景
  一次、末尾停止；失败/手动交互/文档切换/卸载/外部 active 变化即停止；无平滑过渡
  （零过渡+延迟，不循环）。
- **Outliner 拆分**：行右键菜单浮层拆到 `outliner-row-menu.tsx`，`outliner-body.tsx`
  降到 767 行；行为/命令/文案/aria/CSS 保持不变，导出与挂载链兼容。

### 6.24 第二十五轮（2026-12-23）

- **Getting Started 搜索按钮**：顶栏最左新增真实搜索 magnifier（top-only action），
  点击聚焦/选中标题栏 InfoCenter 搜索框；不进入左栏/命令目录/快捷键表，无新搜索状态/
  IPC；复用既有 InfoCenter helper。
- **Section Plane 工具栏**：共享 `SECTION_PLANE_ITEM` 加入 Large Tool Set 的 Camera
  组末尾：父项裸切换 + ON/OFF/TOGGLE/LIST/CLEAR 真实变体 + “设置剖切平面…” action；
  View > Display 子菜单复用同一定义，Help/快捷键去重集合保持真实。

### 6.25 第二十六轮（2026-12-23）

- **Workspace 导航/ViewCube 开关**：Preferences Workspace 新增真实“导航”分组：显示
  导航栏（`navbarVisible`）、2D/3D 视图显示 ViewCube（`viewCubeIn2d`/`viewCubeIn3d`）；
  经既有 `cad_settings` 读取、仅变化字段写 `cad_set_setting`、回读确认/失败保留草稿；
  不编辑 `navvcubeDisplay` bitmask，Reset Workspace 不重置 root 设置。
- **顶栏扩展管理器**：Getting Started 最右（FIT 后）新增真实 Extension Manager 图标，
  复用既有 `conceptExtensionManager` action 打开 Plugins 页；为 top-only action，不进入
  左栏/命令目录/快捷键表，不添加仓库/布局假按钮。

### 6.26 第二十七轮（2026-12-23）

- **顶栏 Zoom Window**：Getting Started navigate 组在 Zoom Out 与 Zoom Extents 间新增
  真实 `ZOOM WINDOW` 按钮（复用 View > Navigate 同 identity item）；top-only，命令经
  唯一 funnel；2D 两角 capture/3D 拒绝由 host，无文档准入与裸 ZOOM 一致。
- **Scenes 面板拆分**：场景行右键菜单浮层拆到 `ScenePanelContextMenu.tsx`（187 行），
  `ConceptScenesPanel.tsx` 998→819 行；状态/播放 timer/pointerdown/清理仍由 ScenesBody
  持有，行为/命令/文案/aria/CSS 零变更。

### 6.27 第二十八轮（2026-12-23）

- **Preferences 对话框拆分**：静态禁用页（Accessibility/Applications/Graphics/Template）
  与通用 disabled helper 抽到 `ConceptPreferencesStaticPages.tsx`；
  `ConceptPreferencesDialog.tsx` 848→648 行；共享状态与全部 live 页/写入/回读/确认逻辑
  保留，行为零变更。
- **Model Info 对话框拆分**：通用 controls、静态禁用页（Animation/Classifications/Geo）
  与侧栏 tablist 抽到独立 display-only 模块；`ConceptModelInfoDialog.tsx` 812→670 行；
  Units/Credits/Rendering/Statistics 等状态与行为保留，行为零变更。

### 6.28 第二十九轮（2026-12-23）

- **Outliner 全部展开/折叠**：搜索工具栏新增本地 plus/minus 按钮，折叠仅包含真实
  `hasChildren` 行的 key（含嵌套/容器），展开清空 collapsed；无变化不重渲染；无 IPC/
  存储/命令；无真实可折叠行时禁用中性 title。
- **Scenes 本地播放间隔**：播放按钮下新增 0.5–5 秒（0.5 步进）数字输入、重置 1.5 秒、
  中性 hint/错误；版本 1 localStorage 持久化、坏值回退 1.5s、非法不写；播放中禁用输入，
  定时器使用当前间隔；这是本应用本地设置，非文档/官方动画字段。

### 6.29 第三十轮（2026-12-23）

- **Zoom Window 三处共享**：`VIEW_ZOOM_WINDOW_ITEM` 单一 item 同时用于 Getting Started
  顶栏、View > Navigate 子菜单与 Large Tool Set Camera 组（`ZOOM WINDOW` argument form，
  无独立命令 id/active 映射）；Help Center 与 Shortcuts 各保留真实一条，可绑定但无默认键；
  command token 经既有 ZOOM argument form 准入/派发。
- **Scenes 播放间隔拆分**：播放间隔控件/本地偏好生命周期抽到 `ScenePlayInterval.tsx`
  （`ScenePlayInterval` + `useScenePlayInterval`）；`ConceptScenesPanel.tsx` 925→845
  行，播放 timer/队列/停止仍留 ScenesBody；DOM/aria/行为不变。

### 6.30 第三十一轮（2026-12-23）

- **Scenes 行键盘**：行主按钮聚焦时 F2 进入现有 inline 重命名（任意真实行、仅 active
  rekey）；Delete 仅进入现有删除确认（不直接删，另一行确认时替换）；守卫输入/确认/重命名/
  菜单/IME/修饰键/busy/playing；aria-keyshortcuts 按可用性；无新命令/IPC。
- **Tags 行键盘**：名称按钮聚焦时 F2 进入现有行内重命名、Delete 进入现有删除确认
  （不直接删；已有其它行确认时忽略）；纯 helper 处理键位/修饰键/IME/守卫；title 合并
  快捷键提示；无 store 旁路/IPC/新存储。

### 6.31 第三十二轮（2026-12-23）

- **Model Info > Animation 本地 Scene Delay**：`scene-play-delay.ts` 扩为共享外部 store
  （useSyncExternalStore），Scenes 播放间隔与 Model Info 动画页共用同一本机设置；动画页
  的 Scene Delay 为真实可编辑 0.5–5 秒数字输入 + 重置 + 本地 hint/错误；Scene Transitions
  仍保持禁用占位（无过渡后端）；不写文档/不新增 host 设置/IPC/Rust。

### 6.32 第三十三轮（2026-12-23）

- **Preferences > Graphics 图形后端**：新增真实“图形后端”选择（`wgpu_backend`：
  auto/vulkan/dx12），经既有设置草稿/仅变化写入/回读确认；缺失/未知值禁用不猜；
  hint 说明下次启动生效；其余 Graphics 官方参考控件保持禁用占位；不新增 host 字段/
  IPC/Rust。

### 6.33 第三十四轮（2026-12-23）

- **Model Info Statistics 核查入口**：Statistics 页新增真实“核查图形…”按钮，经
  `shell.canCommand('AUDIT')` 准入后先关闭 Model Info 窗口再走唯一 funnel 运行裸
  `AUDIT`（detect-only，不修复、不发送 Fix 参数）；原“修正问题”保持禁用；Purge/统计
  行/其它页不变。

### 6.34 第三十五轮（2026-12-23）

- **Outliner 选中行 Delete**：行名称/行聚焦且为面板选中可选择行时 Delete 调用既有真实
  `ERASE`（唯一 funnel，无确认，同现有 Erase 按钮/右键）；输入/嵌套按钮/重命名/菜单/
  IME/修饰键/命令不可用时忽略；Backspace 不变；aria-keyshortcuts 按可用性组合 F2/Delete；
  不新增命令/IPC/状态。

### 6.35 第三十六轮（2026-12-23）

- **Preferences Files 字体目录**：Files 页新增真实字体目录组：显示保存选择/实际生效
  目录与缺失警告，native-below 下经现有目录选择器挑目录（取消不写、拒绝原话），清除
  保存选择写空字符串；OK 仅变化写 `fontsDir` 并经回读确认；不新增 host 字段/IPC/Rust。
- **顶栏仓库图标**：Getting Started 在 FIT 后、Extension Manager 前加入共享 pending
  的 3D Warehouse/Extension Warehouse 图标（禁用中性“此版本中不可用。”），与 Window
  菜单共享同一 pending 对象；不入左栏/命令目录/快捷键/Help，无假动作。

### 6.36 第三十七轮（2026-12-23）

- **Materials/Styles 画廊键盘导航**：材质与样式 tile 网格支持方向键/Home/End 本地焦点
  移动（按列 clamp 不绕回、跳过禁用/不存在项），Enter/Space 保持原生 click 执行一次
  选择/切换；仅绑定 tile 网格、不影响表单/其它控件；无新命令/IPC/状态。

### 6.37 第三十八轮（2026-12-23）

- **Help Center 条目键盘**：工具/快捷键条目列表支持 ArrowUp/Down/Home/End 单列本地
  焦点移动（clamp、过滤后仅可见行），Enter/Space 原生 click；分类 tab/搜索/Run Tool/
  Escape 等行为不变。
- **Tags 行名称焦点导航**：可见真实标签名称按钮支持 ArrowUp/Down/Home/End 焦点移动，
  跳过禁用/不存在项；F2/Delete 编辑/删除确认语义保留，编辑器/确认/颜色/busy 打开时
  不导航；无 store/IPC/新状态。

### 6.38 第三十九轮（2026-12-23）

- **Scenes/Outliner 行焦点导航**：Scenes 行主按钮与 Outliner 可选择行名称按钮支持
  ArrowUp/Down/Home/End 本地焦点移动（按可见/启用 DOM 顺序、clamp 不绕回、跳过
  disabled/不可选择项）；Enter/Space 原生 click（恢复/选择一次）；F2/Delete/选择/
  折叠/搜索/右键/播放/拖拽/分组等语义保留；无新命令/IPC/状态。

### 6.39 第四十轮（2026-12-23）

- **Shortcuts 命令列表焦点**：Preferences > Shortcuts 命令列表支持 ArrowUp/Down/
  Home/End 本地焦点移动（过滤后仅可见启用行、clamp 不绕回）；capturing 时不处理，
  Enter/Space 原生选择；新增 focus-visible 样式；无新命令/IPC/状态。
- **顶栏 pending Layout**：Getting Started 顶栏 services 组新增禁用 pending
  `LAYOUT_APP`（“发送到布局”，drawing 图标、中性“此版本中不可用。”）；与真实 LAYOUT
  图纸布局命令无关，不入左栏/目录/快捷键/Help，无假动作。

### 6.40 第四十一轮（2026-12-23）

- **Scenes/Outliner 行渲染拆分**：Scenes 行展示抽到 `ScenePanelRow.tsx`
  （`ScenePanelRows`/`ScenePanelRow`，`ConceptScenesPanel` 897→831 行）；Outliner 行
  展示抽到 `outliner-row.tsx`（`OutlinerRow`，`outliner-body` 886→752 行）；状态/
  handlers/键盘/拖拽/右键/播放/timer/active 等仍留主体，DOM/文案/aria/CSS 零变更。

### 6.41 第四十二轮（2026-12-23）

- **Components 列表焦点导航**：真实组件/块行支持 ArrowUp/Down/Home/End 本地焦点移动
  （只遍历有 tabIndex 的可插入行、搜索过滤后仅可见、disabled 行不参与、边界 clamp）；
  Enter/Space 维持原插入一次逻辑；不新增命令/IPC/状态。

### 6.42 第四十三轮（2026-12-23）

- **MaterialsPanel 拆分**：预览与 Select 网格/工具栏抽到 `MaterialsPreview.tsx` 与
  `MaterialsGallery.tsx`，`MaterialsPanel.tsx` 851→699 行；共享状态/Edit 表单/命令/
  网格键盘/hooks 仍留主体，DOM/文案/aria/CSS 零变更。
- **preferences-draft 拆分**：设置词汇/类型/解析 helper 抽到
  `preferences-draft-defaults.ts`（277 行），`preferences-draft.ts` 867→669 行；
  58 个导出 API 兼容，writes 顺序/wire/Reset 语义不变。

### 6.43 第四十四轮（2026-12-23）

- **Shortcuts 导入/导出**：Preferences > Shortcuts 新增真实“导入…/导出…”：
  - 导出生成 version 1 `{version:1,shortcuts:{...}}` JSON（只导出非 null 覆盖、键排序）
    并通过 Blob/anchor 下载为 `yacr-shortcuts.json`；
  - 导入经标准文件 input + File.text() 读取，严格校验命令/key/重复/默认冲突后**全量
    替换** overrides（空 shortcuts 清空；非法整档拒绝并显示局部错误，不改现有覆盖）；
  - 复用现有存储 key/version 1 与 setShortcut 冲突规则；无新命令/IPC/Rust；真实文件
    选择/保存未做人工验收，仅 anchor download 能力探针与 Node 测试。

### 6.44 第四十五轮（2026-12-23）

- **outliner.ts 拆分**：行模型/命令构建/行名称键盘 helper 分别抽到 `outliner-rows.ts`、
  `outliner-commands.ts`、`outliner-navigation.ts`，`outliner.ts` 813→525 行；43 个
  具名导出经 re-export 保持兼容，命令/行为/顺序零变更。

### 6.45 第四十六轮（2026-12-23）

- **Preferences > Graphics MSAA**：Graphics 页“多重采样抗锯齿”改为真实选择（`off`/
  `2x`/`4x`），读取 `snapshot.msaaMode`、仅变化写 `msaaMode` 并回读确认；缺失/非法值
  禁用不猜默认；hint 复用 Options 说明，不承诺重启/即时 GPU；其余 Graphics 控件保持
  禁用占位；不新增 host/Rust/IPC/i18n/存储 key。

### 6.46 第四十七轮（2026-12-23）

- **Preferences > Workspace 颜色主题**：Workspace 顶部“界面外观”分组新增真实“颜色主题”
  选择（`theme` dark/light），复用 Options 文案/help；读取 snapshot.theme、仅变化写
  `cad_set_setting('theme')` 并回读确认，确认后才 `applyConfirmedTheme` 应用；缺失/
  非法禁用不猜；Reset Workspace 保留；与 StylesPanel 即时主题开关共用同一 root setting；
  不新增 host/Rust/IPC/i18n/存储 key。

### 6.47 第四十八轮（2026-12-23）

- **Preferences > Drawing 显示辅助**：在“光标与网格”后新增真实“显示辅助”组：
  UCS 图标（`axes`）、高亮选中对象（`selectionHighlight`）、捕捉标记（`snapHints`）、
  对象捕捉（`snapEnabled`）、悬停预览（`hoverPreview`）5 个严格 boolean 复选；缺失
  禁用不猜、仅变化写/回读确认、失败保留/取消丢弃/Reset 保留；复用 Options 文案/help。
- **draft transitions 拆分**：`conceptPreferencesWrites` 移到
  `preferences-draft-transitions.ts`（237 行），`preferences-draft.ts` 697→631 行，
  导出/API/写入顺序兼容（新增 5 keys 在 theme 后）。

### 6.48 第四十九轮（2026-12-23）

- **Preferences > Drawing 选择/夹点/捕捉**：新增真实数值组：对象捕捉框
  （`apertureSize` 1–50 px）、夹点大小（`gripSize` 1–255 px）、夹点显示上限
  （`gripObjLimit` 0–32767 对象）、捕捉间距（`snapSpacing` >0–1,000,000）；严格类型/
  范围/文本草稿解析、缺失禁用不猜、仅变化写/回读确认、失败保留/取消丢弃/Reset 保留；
  transitions 拆出后写入顺序兼容；无新 host/Rust/IPC/存储 key。

### 6.49 第五十轮（2026-12-23）

- **Preferences > Drawing 指针与导航**：新增真实组：左键拖动平移（`leftDragPans`）、
  3D 环绕灵敏度（`orbitSensitivityPercent` 25–200%）、双指平移/缩放死区
  （`pinchPanDeadzonePx`/`pinchZoomDeadzonePx` 2–48 px）、允许双指手势中途切换
  （`pinchSwitchChannel`）；严格类型/范围/文本解析、缺失禁用不猜、仅变化写/回读精确
  确认、失败保留/取消丢弃/Reset 保留；新 `preferences-draft-pointer.ts` 承载映射，
  无新 host/Rust/IPC/存储 key。

### 6.50 第五十一轮（2026-12-23）

- **MSAA status 投影 + Rendering 只读抗锯齿**：`cad_status` 新增加性可选 `msaaMode`
  （Rust `msaa_mode: Option<String>`，从当前 settings 真实投影；无 session 省略；TS
  parser 仅接受缺省或 off/2x/4x）；Model Info > Rendering 的“使用消除锯齿纹理”改为
  真实只读状态（可用时 checked=mode!=='off' 并显示真实 token；缺失/非法/无文档禁用
  中性 unavailable 不猜）；不可编辑/不写 host/无新 IPC/异步；旧 Rendering rows 不变。

### 6.51 第五十二轮（2026-12-23）

- **Preferences > Workspace 背景色**：“界面外观”组新增真实模型背景（`backgroundModel`）
  与图纸背景（`backgroundPaper`）颜色选择（原生 color input + hex 文本），严格 `#RRGGBB`
  校验、规范 lowercase、缺失/非法禁用不猜；仅变化写/回读确认/失败保留/取消丢弃/Reset
  保留；主题单独变时不写背景（host 重置后的背景由回读采纳），主题+背景同写按
  theme→backgroundModel→backgroundPaper 顺序（背景胜出）；无新 host/Rust/IPC/存储 key。

### 6.52 第五十三轮（2026-12-23）

- **Outliner/Scenes 键盘上下文菜单**：可选择行名称 / 场景行主按钮支持 Shift+F10 或
  ContextMenu 键打开现有行右键菜单（真实按钮 rect 作 anchor、复用现有菜单模型/焦点/
  动作与 trigger 返回）；普通 F10/修饰键/IME/重命名/确认/菜单已开/播放/不可用守卫；
  鼠标右键行为与菜单项不变，无新 state/命令/IPC/存储。

### 6.53 第五十四轮（2026-12-23）

- **Scene Tabs / 托盘面板头键盘上下文菜单**：Scene Tab 按钮与托盘面板头/折叠 toggle
  支持 Shift+F10 或 ContextMenu 键打开现有 tab 菜单/面板可见性菜单（真实按钮 rect 作
  anchor、复用现有菜单模型/动作与 trigger 焦点返回）；普通 F10/修饰键/IME/菜单已开/
  重命名/忙碌/禁用守卫；Alt+Arrow 面板移动、拖拽、折叠、右键与鼠标菜单行为不变；无新
  state/命令/IPC/存储。

### 6.54 第五十五轮（2026-12-23）

- **结构拆分（行为不变）**：`ConceptSceneTabs.tsx` 922→744 行，菜单 overlay 抽到
  `SceneTabContextMenu.tsx`（187 行）；`ConceptPreferencesDialog.tsx` 770→612 行，
  无状态标题栏/侧边栏/footer 抽到 `ConceptPreferencesChrome.tsx`（111 行）、General 页
  抽到 `ConceptPreferencesGeneralPage.tsx`（136 行）；具名导出/状态所有权/DOM/交互行为
  与测试断言保持。

### 6.55 第五十六轮（2026-12-23）

- **结构拆分（行为不变）**：`ConceptScenesPanel.tsx` 847→720 行，header/list/actions 抽到
  `ScenesPanelHeader.tsx`（62 行）、`ScenesPanelList.tsx`（98 行）、
  `ScenesPanelActions.tsx`（123 行）；`preferences-draft.ts` 808→637 行，严格 snapshot
  映射/seed/字体目录草稿 helper 抽到 `preferences-draft-settings.ts`（190 行），原导出
  经重导出保持；行为/所有权/测试断言保持。

### 6.56 第五十七轮（2026-12-23）

- **结构拆分（行为不变）**：`outliner-body.tsx` 786→644 行，toolbar/header/list 抽到
  `outliner-toolbar.tsx`（78 行）、`outliner-body-header.tsx`（136 行）、
  `outliner-list.tsx`（242 行）；`MaterialsPanel.tsx` 699→470 行，Edit 表单抽到
  `MaterialsPanelEdit.tsx`（318 行，含既有 opacity 局部 state）；共享状态/命令/键盘/
  菜单/DOM 与导出保持。

### 6.57 第五十八轮（2026-12-23）

- **结构拆分（行为不变）**：`ConceptModelInfoDialog.tsx` 713→583 行，Credits/Rendering/
  Statistics 页抽到 `ConceptModelInfoCreditsPage.tsx`（50 行）、
  `ConceptModelInfoRenderingPage.tsx`（72 行）、
  `ConceptModelInfoStatisticsPage.tsx`（81 行）；`ConceptTagsPanel.tsx` 751→576 行，
  行/颜色编辑器抽到 `TagsPanelRow.tsx`（184 行）、`TagsColorEditor.tsx`（120 行）；
  共享状态/命令/键盘/菜单/DOM 与导出保持。

### 6.58 第五十九轮（2026-12-24）

- **Custom/Docked/Floating 托盘键盘上下文菜单**：三类托盘的面板头/标题栏/折叠 toggle
  支持 Shift+F10 或 ContextMenu 打开现有面板可见性/托盘菜单（复用 tray-panel-menu
  helper，真实 rect anchor、focus trigger 返回、IME/修饰键/菜单已开守卫）；Alt+Arrow
  重排、拖拽、停靠/浮动、折叠、鼠标右键、菜单动作/aria 保持；无新 state/命令/IPC/存储。

### 6.59 第六十轮（2026-12-24）

- **结构拆分（行为不变）**：`ConceptTray.tsx` 751→628 行，面板行/菜单抽到
  `ConceptTrayPanel.tsx`（111 行）、`ConceptTrayMenu.tsx`（93 行）；
  `ConceptToolbarsDialog.tsx` 737→524 行，列表/编辑器抽到
  `ToolbarsDialogList.tsx`（177 行）、`ToolbarsDialogEditor.tsx`（212 行）；共享状态/
  命令/菜单/焦点/保存取消/键盘与导出保持。

### 6.60 第六十一轮（2026-12-24）

- **结构拆分（行为不变）**：`EntityInfoPanel.tsx` 667→459 行，字段/Toggles/属性控件抽到
  `EntityInfoFields.tsx`（172 行）、`EntityInfoControls.tsx`（161 行）；
  `ManageTraysDialog.tsx` 641→461 行，标题/动作/列表/停靠/面板抽到
  `ManageTraysChrome.tsx`（92 行）、`ManageTraysList.tsx`（158 行）、
  `ManageTraysDock.tsx`（101 行）、`ManageTraysPanels.tsx`（44 行）；共享状态/动作/
  键盘/焦点/DOM/导出保持。

### 6.61 第六十二轮（2026-12-24）

- **结构拆分（行为不变）**：`ConceptSceneTabs.tsx` 744→613 行，标签列表/消息行抽到
  `SceneTabStrip.tsx`（239 行）；`ConceptCustomTrays.tsx` 662→532 行，面板/菜单抽到
  `CustomTrayPanel.tsx`（125 行）、`CustomTrayMenu.tsx`（92 行），host 保留兼容包装与
  状态所有权。

### 6.62 第六十三轮（2026-12-24）

- **结构拆分（行为不变）**：`ConceptPreferencesDrawingPage.tsx` 588→169 行，四组设置抽到
  `DrawingPreferencesGrid.tsx`（125 行）、`DrawingPreferencesHelpers.tsx`（142 行）、
  `DrawingPreferencesSelection.tsx`（156 行）、`DrawingPreferencesPointer.tsx`（178 行）；
  `ConceptModelInfoDialog.tsx` 583→428 行，Units 页抽到
  `ConceptModelInfoUnitsPage.tsx`（229 行），状态/提交漏斗/导出/键盘保持。

### 6.63 第六十四轮（2026-12-24）

- **结构拆分（行为不变）**：`ConceptPreferencesDialog.tsx` 612→419 行，10 分支页面路由与
  CompatibilityPage 抽到 `ConceptPreferencesPageContent.tsx`（222 行）；共享 state/读写/
  settle/主题/Reset/Esc/焦点/deep-link/页导航留窗口，导出与 DOM 保持。

### 6.64 第六十五轮（2026-12-24）

- **结构拆分（行为不变）**：`ConceptTagsPanel.tsx` 576→496 行，工具栏/提示/表头抽到
  `TagsPanelToolbar.tsx`（102 行）、`TagsPanelNotice.tsx`（67 行）、
  `TagsPanelHeader.tsx`（19 行）；`MaterialsPanel.tsx` 470→419 行，头部/标签/提示/动作/
  模式菜单抽到 `MaterialsPanelHeader.tsx`（44 行）、`MaterialsPanelTabs.tsx`（39 行）、
  `MaterialsPanelNotice.tsx`（35 行）、`MaterialsPanelActions.tsx`（41 行）、
  `MaterialsPanelModeMenu.tsx`（59 行）；共享状态/命令/键盘/DOM 与导出保持。

### 6.65 第六十六轮（2026-12-24）

- **结构拆分（行为不变）**：`ConceptTagsPanel.tsx` 496→426 行，列表区域抽到
  `TagsPanelList.tsx`（185 行）；`ConceptTray.tsx` 628→548 行，面板列表/默认托盘壳抽到
  `DefaultTrayPanelList.tsx`（82 行）、`DefaultTrayShell.tsx`（218 行）；共享状态/命令/
  拖拽/键盘/焦点/DOM 与导出保持。

### 6.66 第六十七轮（2026-12-24）

- **结构拆分（行为不变）**：`ConceptScenesPanel.tsx` 720→628 行，动画播放 timer/queue/
  state/effect 抽到 `useScenesPlayback.ts`（183 行）；主体保留读取/命令漏斗/菜单/选择/
  重命名/删除确认/键盘与 interval 控件绑定；行为、时序、导出保持。

### 6.67 第六十八轮（2026-12-24）

- **结构拆分（行为不变）**：`ConceptSceneTabs.tsx` 613→504 行，菜单状态/打开/关闭/动作/
  focus 抽到 `useSceneTabMenu.ts`（208 行）；`ConceptTray.tsx` 548→425 行，菜单状态/
  placement/dismissal/键盘/动作抽到 `useDefaultTrayMenu.ts`（202 行）；共享命令/数据/
  拖拽/面板/导出与行为保持。

### 6.68 第六十九轮（2026-12-24）

- **结构拆分（行为不变）**：`ConceptScenesPanel.tsx` 628→538 行，行菜单/删除确认状态与
  打开/关闭/动作/focus 抽到 `useScenePanelMenu.ts`（254 行，两个 hook）；共享读取/命令
  漏斗/播放 hook/重命名/拖拽/DOM/导出保持。

### 6.69 第七十轮（2026-12-24）

- **结构拆分（行为不变）**：`ConceptCustomTrays.tsx` 532→385 行，菜单状态/placement/
  dismissal/键盘/focus/动作抽到 `useCustomTrayMenu.ts`（225 行）；
  `ConceptScenesPanel.tsx` 538→479 行，名称/重命名编辑器抽到 `useScenePanelRename.ts`
  （134 行）；共享读取/命令/播放/菜单/拖拽/DOM/导出保持。

### 6.70 第七十一轮（2026-12-24）

- **结构拆分（行为不变）**：`ConceptScenesPanel.tsx` 479→390 行，读取 state/ref 与唯一
  readScenes effect 抽到 `useScenesPanelData.ts`（171 行，两个 hook）；命令漏斗/结算/
  播放/菜单/重命名/选择/键盘与 tray 导出保持。
- **真实宿主探针**：合成 DOM 事件验证 Scenes F2 重命名、Shift+F10 菜单打开/Escape 关闭、
  恢复后播放按钮 `data-playing=true`。

### 6.71 第七十二轮（2026-12-24）

- **结构拆分（行为不变）**：`ConceptToolbarsDialog.tsx` 524→320 行，状态/store/actions/
  effects 抽到 `useToolbarsDialogState.ts`（308 行）；`ConceptSceneTabs.tsx` 504→345 行，
  数据读取/结算/effect 抽到 `useSceneTabsData.ts`（297 行，两个 hook）；窗口/标签/命令
  漏斗/菜单/重命名/DOM/导出与行为保持。

### 6.72 第七十三轮（2026-12-24）

- **结构拆分（行为不变）**：`ConceptDockedTrays.tsx` 467→310 行，菜单状态/placement/
  dismissal/键盘/focus/动作抽到 `useDockedTrayMenu.ts`（241 行）；
  `ConceptFloatingTrays.tsx` 453→303 行，对应菜单逻辑抽到 `useFloatingTrayMenu.ts`
  （218 行）；托盘布局/拖拽/停靠/关闭/DOM/导出保持。

### 6.73 第七十四轮（2026-12-24）

- **结构拆分（行为不变）**：`EntityInfoPanel.tsx` 459→183 行，读取/写入/settlement/effects/
  派生/键盘抽到 `useEntityInfoData.ts`（399 行）；`ManageTraysDialog.tsx` 461→281 行，
  state/refs/effects/store/动作抽到 `useManageTraysState.ts`（262 行）；窗口/面板/Fields/
  Controls/DOM/导出与行为保持。

### 6.74 第七十五轮（2026-12-24）

- **Scenes / Materials 面板本地搜索**：Scenes 与 Materials 分别新增搜索框、清除按钮与
  “无匹配”状态（仅按真实场景名/材质名 trim+大小写不敏感过滤）；过滤仅影响列表/tile
  显示，active/编辑/命令/播放/选择仍按完整集合；行/tile 键盘导航按过滤后可见项；
  搜索为本地会话态，不持久化、不写 host/IPC/存储。真实 Linux 合成 DOM 探针与截图验证
  Scenes 搜索 `Al` 只剩 Alpha、`zzz` 显示无匹配、Escape 清空恢复 3 行；Materials 搜索
  仅 Node 契约，未做真实探针/截图。

### 6.75 第七十六轮（2026-12-24）

- **结构拆分（行为不变）**：`ConceptPreferencesDialog.tsx` 419→127 行，全部共享状态/
  读取/确认/主题/Reset/焦点/页面导航抽到 `useConceptPreferencesDialog.ts`（347 行）；
  `ConceptShortcutsPage.tsx` 448→318 行，命令列表/侧栏抽到
  `ShortcutsCommandList.tsx`（51 行）、`ShortcutsSidePanel.tsx`（208 行）；窗口/页面/
  DOM/导出与行为保持。

### 6.76 第七十七轮（2026-12-24）

- **Preferences > Files 引用路径类型（refPathType）**：host 新增 `RefPathType` 设置 key/
  `cad_set_setting` 支持/持久化回滚/`HostSettings`/`CadSettings` 快照字段；Files 页新增
  真实下拉（full/relative/none），严格 snapshot 读取、缺失禁用不猜、仅变化写入/回读
  确认/失败取消/Reset 保留；i18n +5；Rust 定向测试 6+10+2 passed，真实 Linux 合成截图
  显示“引用路径类型：相对路径”及 help。

### 6.77 第七十八轮（2026-12-24）

- **结构拆分（行为不变）**：`ConceptModelInfoDialog.tsx` 428→259 行，共享状态/订阅/
  焦点/键盘/派生/命令抽到 `useModelInfoDialog.ts`（204 行）；`ConceptHelpDialog.tsx`
  380→212 行，状态/搜索/分类/条目键盘/运行工具抽到 `useConceptHelpDialog.ts`
  （231 行）；Units/Help 窗口 JSX/导出/行为保持。

### 6.78 第七十九轮（2026-12-24）

- **Preferences > Drawing 环绕极点模式**：Pointer & Navigation 新增真实 `orbitPoleMode`
  select（clamp/free/roll，复用 Options 文案）；严格 snapshot 读取、缺失禁用不猜默认、
  仅变化写/回读确认/失败取消/Reset 保留；无新 host/IPC/存储/i18n/CSS；真实 Linux 合成
  截图显示“三维旋转极点行为”下拉当前“1-保持视图…”。

### 6.79 第八十轮（2026-12-24）

- **Preferences > Graphics GPU 存储/预算**：新增真实 `gpuStorageDisabled` 复选与
  `gpuBudgetPercent`（10–80%）输入，复用 Options 文案/范围；存储禁用时预算行隐藏且不
  写入，严格 snapshot 读、缺失禁用不猜、仅变化写/回读确认/失败取消/Reset 保留；真实
  Linux 合成截图验证勾选/取消勾选时预算行显隐与 80% 值。

### 6.80 第八十一轮（2026-12-24）

- **Preferences > Files 导出默认值**：新增真实 `plotFormat`/`dxfVersion`/`acisVersion`
  选择（默认 PDF/2010/7.0，复用 Options 文案与闭集）；严格 snapshot 读、缺失禁用不猜、
  仅变化写/回读确认/失败取消/Reset 保留；补 `CadSettings` `dxfVersion`/`acisVersion`
  快照字段（旧 JSON 默认 2010/7.0）；真实 Linux 合成截图确认三项可用并显示 help。

### 6.81 第八十二轮（2026-12-24）

- **Preferences > Files PDF 图层/导入上限**：导出默认值组新增真实 `pdfIncludeLayers`
  checkbox（复用 PDF Options 文案）；导入默认值组新增 `importMaxMeshEdges`（100000–
  100000000，单位段）输入；严格 snapshot 读、缺失/非法禁用不猜、仅变化写/回读确认；
  导入上限输入宽 96px 完整显示 16000000；真实 Linux 合成截图确认控件/help 与布局。

### 6.82 第八十三轮（2026-12-24）

- **真实宿主 UI 写入验证（无源码改动）**：合成 DOM 操作 Files 导出默认值（DXF 2018/
  ACIS 21.0）、PDF 图层/导入上限（true/20000000）、refPathType（none）、orbitPoleMode
  （free）并点击确定，读取 `cad_settings` 确认真实写入，随后经 host IPC 恢复基线并读回；
  合成事件非真实键鼠，恢复非 UI 路径，未测重启保持。

### 6.83 第八十四轮（2026-12-24）

- **Materials 搜索真实宿主验证（无源码改动）**：打开 12 材质合成夹具，在材质托盘输入
  `Red` 后真实宿主返回 filtered=[Red]、before 12 项；截图确认搜索框 Red+清除按钮、tile
  网格仅 Red 一个，原托盘控件布局正常。合成 DOM 输入/截图非真实键鼠/像素验收。

### 6.84 第八十五轮（2026-12-24）

- **GPU 设置真实宿主写入验证（无源码改动）**：取消勾选“禁用 GPU 存储”后预算行出现，
  输入 60 并确定 → `cad_settings` 读回 `gpuStorageDisabled=false`/
  `gpuBudgetPercent=60`；host IPC 恢复 true/80 读回。合成 DOM 非真实键鼠，恢复非 UI 路径，
  未测真实 GPU re-attach。

### 6.85 第八十六轮（2026-12-24）

- **搜索随文档切换重置**：MaterialsPanel 新增 `documentLabel` effect 清空本地 `query`（不动
  selected/edit/tab/entries）；Scenes 经核实基线 effect 已清空 query 并关闭 transient，
  仅补强契约测试。MaterialsPanel 432 行，effect 计数更新；无可见布局变化。

### 6.86 第八十七轮（2026-12-24）

- **结构拆分（行为不变）**：`ConceptPreferencesFilesPage.tsx` 509→360 行，导出默认值/
  导入默认值两组抽成 `FilesExportDefaultsGroup.tsx`（163 行）、
  `FilesImportDefaultsGroup.tsx`（66 行）展示组件；原 DOM/class/aria/id/option/help/顺序
  与 handlers/状态保持。

### 6.87 第八十八轮（2026-12-24）

- **真实宿主回归验证（无源码改动）**：Files 页拆分后真实截图哈希与拆分前相同；Preferences
  Files 修改 DXF 2018/PDF 图层勾选/导入上限 20000000 后点击取消，`cad_settings` 保持
  2010/false/16000000；Materials 搜索 `zzz` 显示“没有匹配的材质”、Escape 清空恢复 12 个
  tile。均为合成 DOM 事件，非真实键鼠/像素验收。

### 6.88 第八十九轮（2026-12-24）

- **Components 草稿随文档切换重置**：ComponentsPanel 新增 `[documentLabel]` effect 清空
  本地组件名/搜索词/插入/替换/爆炸错误草稿（不动 shell/blocks/selection/命令）；初始挂载
  no-op；新增 components-panel 契约测试；无可见布局变化。

### 6.89 第九十轮（2026-12-24）

- **Outliner transient 随文档切换重置**：outliner-body 新增 `[documentLabel]` effect 清空
  搜索/折叠/选择/重命名/分组/菜单/拖拽/三错误；不重置 state/nonce，首挂载 no-op（空集合
  保引用）；新增 outliner-document-reset 契约测试，行数 661；无可见布局变化。

### 6.90 第九十一轮（2026-12-24）

- **Shortcuts 过滤真实宿主验证（无源码改动）**：真实宿主快捷键页初始 93 行，输入“缩放”
  过滤为 3 行（缩放S/范围缩放Shift+Z/窗口缩放），输入 zzz 显示“没有匹配的功能”，清空
  恢复 93 行。合成 DOM 输入非真实键鼠/IME。

### 6.91 第九十二轮（2026-12-24）

- **Outliner 旧文档异步结果守卫**：新增 documentRef 与 7 处异步动作守卫（5 处
  selectBimEntities + 2 处 submitCommand），切换文档后迟到 then/catch 不再写错误/nonce
  或执行 runCommand；同文档行为不变，read effect live 保留；useRef 计数 1→2；无真实
  host 取消/WebView 文档切换验收。

### 6.92 第九十三轮（2026-12-24）

- **Components 旧文档异步错误守卫**：新增 documentRef，insert/explode 的 submitCommand
  catch 与 replaceSelected 的 await/catch 加 stale 守卫；旧文档晚到失败不再写 insert/
  replace/explode 错误；同文档行为不变；useRef 计数 0→1；无 host 取消/真实文档切换验收。

### 6.93 第九十四轮（2026-12-24）

- **Tags 旧文档异步结果守卫**：documentRef 与 5 个 async handler（linetype/create/rename/
  remove/color）await 后 guard；旧文档迟到 ack 不写 form/colorDraft/错误/结束状态；store
  写仍执行；finally 仍释放 applying 标志；useRef 6→7，行数 438；无 host 取消/真实文档
  切换验收。

### 6.94 第九十五轮（2026-12-24）

- **Outliner 搜索真实宿主验证（无源码改动）**：真实宿主大纲托盘 before 四行 AcDbLine#1..4；
  输入 Line 仍四行；输入 zzz 显示“没有与“zzz”匹配的对象”；Escape 清空恢复四行。合成
  DOM 输入/键盘事件非真实键鼠/IME。

### 6.95 第九十六轮（2026-12-24）

- **Help Center 旧文档运行结果守卫**：useConceptHelpDialog 新增 documentLabel/documentRef，
  runSelected await 后成功/失败 stale 时不写 error、不关闭 Help，仅释放本地 busy；useRef
  5→6、setBusy(false) 2→4；新增 help-stale-guard 测试并修正 help-center close 位置断言；
  无真实文档切换/WebView 验收。

### 6.96 第九十七轮（2026-12-24）

- **Tags 搜索真实宿主验证（无源码改动）**：真实宿主标记托盘 before 一行 0Continuous；
  输入 0 保持一行；输入 zzz 显示“没有名称包含“zzz”的标记。”；Escape 清空恢复一行。
  合成 DOM input/keydown 非真实键鼠/IME，未测重命名/虚线/颜色/当前标记/删除确认。

### 6.97 第九十八轮（2026-12-24）

- **Help Center 搜索真实宿主验证（无源码改动）**：真实宿主帮助中心初始 92 行，输入“直线”
  过滤为 `直线L`，输入 zzz 显示“没有匹配的工具。”，清空恢复 92 行。合成 DOM input 非
  真实键鼠/IME，未测分类/键盘/Run Tool/deep-link。
