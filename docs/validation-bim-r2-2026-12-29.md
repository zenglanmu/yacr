# BIM 域 Revit 复刻 R2 验证（2026-12-29，总第 308 轮）

范围：`bim` 应用域第 2 轮——再落地 9 条余留官方工具，补全选项栏“当前工具条件参数”、
项目浏览器“搜索在所有页签生效”，并修正材质标记的材质名解析。**用户可见文案不出现参考产品名、
不写开发说明**；不复制官方图标/截图/资源。

## 1. 参考来源

沿用 R1 记录的 Revit 2026 中文帮助文档（功能区/项目浏览器/选项栏/属性选项板/状态栏/视图控制栏/
类型选择器；本地对照不入库），另用《项目浏览器》搜索段（“搜索功能可在所有选项卡中运行……箭头键可用于
在搜索结果中上下移动。按 Enter 键打开选定视图”）与《选项栏》（“根据当前工具或选定的图元显示条件工具”）。

## 2. 本轮落地

### 2.1 9 条官方工具（真实实现）

| 命令 | 语法 | 真实行为 | 类别 |
|---|---|---|---|
| `CALLOUT` | `<x1> <y1> <x2> <y2> [name]` | 2D 平面详图索引：命名视图（相机拟合矩形，`persist_named_view`）+ 4 个标记实体（闭合 Polyline 边界、气泡 CIRCLE 圆心 (min.x−1.5, max.y+1.5) r=1、标签 TEXT 字高 1.0、气泡→矩形角的引线 LINE）。**两笔写入**（实体步 + 视图步 = revision +2、undo +2；历史层一步只允许一种写入，见边界） | 命名视图 |
| `DUPLICATEVIEW` | `<source> <new>` | 复制已存命名视图整行（camera/is_3d/saved_2d/work_plane/space/view_range/hidden 逐字段相等）→ 新名；1 笔视图表写入 = revision +1、undo +1；不写实体 | 命名视图 |
| `TOPOSURFACE` | `[name]` | 选中的闭合、平面、凸的直线边界 → 扇形三角剖分网格（`SemanticGeometry::Mesh`、`AcDbSubDMesh`）；支持倾斜平面；`Area` 为三角形面积和；psets Dimensions（Area/VertexCount/TriangleCount/BoundaryCount）、Identity Data；不需要 solid modeler | toposurface |
| `BUILDINGPAD` | `<x1> <y1> <x2> <y2> <thickness> [name]` | 两角规范化为轴对齐矩形，沿 −Z 挤出 thickness 的 `AcDb3dSolid`；psets Width/Depth/Thickness/Area/Volume + Min/Max 坐标 + 可选 Level；无 modeler 按 `solid-modeler` 拒绝 | building_pad |
| `BIMZONE` | `<name>` | 复用区域路径：选中闭合边界 → 边界 Polyline + 面积标签；pset `Zone Data`（Area/Perimeter）；auto 名 `Zone N` | zone |
| `HVACZONE` | `<name>` | 同上；pset `HVAC Zone Data`；auto 名 `HvacZone N` | hvac_zone |
| `MASSINSITU` | `<height> [name]` | 选中闭合平面直线轮廓 → 沿 +Z 挤出 height 的 `AcDb3dSolid`；psets Height/Area/Volume + 可选 Level；类别 `mass`、auto 名 `Mass N` | mass |
| `MATERIALTAG` | `[<x> <y>]` | 选中 1 个带 BIM 身份的构件：TEXT + 引线（与 TAG 同构）；材质名解析顺序：`element.material` 指向的 `BimDefinition::Material.name` → 定义缺失时回退原始引用字符串 → psets 的 `"Material"` 文本属性 → 否则 `materialtag.no_material`。TEXT 带 `material_tag` 身份与 `TaggedEntity`/`Material` psets | material_tag（静态注释） |
| `COLORFILLLEGEND` | `<x> <y> [title]` | 从真实 ROOM 构件（category `room` + psets `Area` 实数）生成静态图例：可选标题 TEXT + 每行 Mesh 色块（4 顶点带顶点色、2 三角形，固定 8 色调色板按行循环）+ 名称 TEXT + 面积 TEXT（`{:.2}`）；按 (名小写, 实体 id) 排序；无房间/全部缺面积 → `colorfilllegend.empty` 拒绝；psets RowCount/TotalArea；不需要 solid modeler | color_fill_legend（静态表） |

- 拒绝一律零写入/零 revision/零 undo；稳定 markers 见各实现文件头（`callout.*`、`duplicateview.*`、`toposurface.*`、`buildingpad.*`、
  `bimzone.*`/`hvaczone.*`（既有区域 markers + `*.payload`）、`mass.*`、`materialtag.*`、`colorfilllegend.*`）。
- 共享注册层：9 个 `CommandId`（Work-only）、`ArchCommand` 9 变体与 6 个新输入结构体、`drawing_command_set` 分发、
  `cad-ui-core` 命令表/9 个 selector/解析器（新文件 `bim_r2_arguments.rs`；裸 `TOPOSURFACE`/`MATERIALTAG` 经
  `bare_typed_argument` 路由）、前端 `BIM_COMMANDS`/catalog/语法门/ribbon 行、插件命令归属镜像（plugins/ai-agent `7192226`）、
  `bim.pending.kernel`/`bim.pending.mep` 文案同步。
- 诚实边界：CALLOUT 视图沿用当前视口 `view_range`/隐藏集（不改 crop；与 `VIEW SAVE` 一致）；CALLOUT 名称重复拒绝
  `callout.exists`，命名视图 32 行上限沿用 `view.cap_exceeded`；DUPLICATEVIEW 源名 trim 后精确匹配；TOPOSURFACE 仅单平面凸环
  （无断裂线/孔洞/高程点/边相交检测）；BUILDINGPAD 固定 z=0、轴对齐、向下；区域/体量沿用各自既有轮廓契约；
  MATERIALTAG 为静态标注（无联动、无类型/族材质继承）；COLORFILLLEGEND 为静态表（固定调色板与布局常量，不与房间联动）。

### 2.2 选项栏：当前工具的真实条件参数

- 当 `cad_status.tool` 存在时，`BimOptionsBar` 用既有 `toolParameterViews(...)` 投影 + 既有
  `ParameterControls`（ParameterFlag/ParameterChoices/ParameterGridChoices/ParameterSwatch/ParameterStepper）渲染真实参数控件，
  派发走既有 `shell.toggleToolParameter`/`shell.stepToolParameter`（无第二套状态机）。顺序：
  `修改 | <目标>` 或工具名 → 真实参数 → 属性（有选中）/CANCEL（受 `canCommand('CANCEL')` 门控）。
  参数多时在 26px 单行内横向滚动（`overflow-x:auto`，滚轮横滚）。无 `tool.params` 的工具不渲染任何参数控件；
  无选中且无工具仍为空栏。左侧标题在有工具时显示真实工具名（`tool.<key>` 目录名）。

### 2.3 项目浏览器：跨页签搜索与细节修正

- **搜索在所有页签生效**（`browserSectionsForView(sections, tab, query, t)`）：查询非空时过滤**全部分类**（固定分类顺序、仅保留命中
  分类），不再受当前页签限制；清空查询回到当前页签并恢复原展开集；搜索期间结果强制展开且不改写展开集；切换页签保留查询词。
  搜索模式有隐藏 `role="status" aria-live="polite"` 结果计数（key `bim.dock.browser.search_results`）。
- 树容器新增 `Home`/`End` 跳到首/末可见行；右键菜单打开时用 `useLayoutEffect` 测量并通过 `clampMenuPosition(...)` 夹取到视口内
  （窗口缩放期间不重新夹取）。
- 行为文档 `docs/project-browser-2026.md` 已更新。

## 3. 验证记录（2026-12-29，Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-ui-core --lib --locked` | 1682 passed，0 failed，1 ignored（含 `bim_r2_arguments` 新测试） |
| `cargo test -p cad-app --lib --locked` | 5832 passed，0 failed，3 ignored（含 9 命令新测试，拆分后共 6 个 `bim_r2_*` 模块 + 3 个兄弟模块） |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy -p cad-app -p cad-ui-core --lib --locked -- -D warnings -A clippy::module-inception` | exit 0（既有 `cad-db`/`cad-kernel-adapter` 的 `module_inception` 与本轮无关） |
| `python3 scripts/check-i18n.py` | OK，11285 keys，两侧一致，静态引用解析，无硬编码 CJK |
| `python3 scripts/check-file-size.py` | OK（8637 文件，上限 500 行） |
| `python3 scripts/check-file-naming.py` | OK |
| `python3 scripts/check-architecture.py` | OK（42 packages） |
| `(cd apps/desktop-ui && npm test)` | exit 0：tsc（四工程）通过；Node 6867 passed / 0 failed |
| `(cd apps/desktop-ui && npm run build)` | exit 0 |
| `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |
| GUI 证据运行（Wayland + Vulkan Quadro P620，`scripts/capture-full.sh --no-build`） | 5 张 PNG + 探针读回（见 §4） |

本轮主控复测/派发修复记录（均已合入并复跑通过）：

1. **材质标记真实缺陷**：`BimElement.material` 是 `bim-definitions` 中材质行的 **id**；原实现把 id 当显示文本，测试还构造了悬空引用
   （`ymodel.bim.dangling_reference`）。已派发修复：实现按定义名解析（找不到定义回退原字符串，再回退 psets `Material` 文本），
   测试使用真实 `BimDefinition::Material` 定义行并断言显示 `"Concrete"`。
2. **命名视图撤销/重做 revision 断言**：视图/实体 step 的 undo/redo 都是重放 patch（每次 +1 revision，不回滚 revision）；测试按真实
   语义修正（CALLOUT 两步撤销/重做各步 revision 递增已逐项断言）。
3. **测试模块超 500 行**：`cargo fmt` 后 `bim_r2_views/legend/zone` 超线，已拆为 6 个语义命名模块
   （`bim_r2_views`+`bim_r2_views_duplicate`、`bim_r2_legend`+`bim_r2_legend_color`、`bim_r2_zone`+`bim_r2_zone_mass`），
   测试函数一一对应、全部 ≤480 行。
4. **计数守卫**：新增 `bim.dock.browser.search_results` 使 i18n key 总数 11284→11285（19 个测试文件 47 处更新）；
   `ARGUMENT_COMMANDS` 343→352（3 处断言）；`MATERIALTAG` 图标 `hatch`→`properties`（hatch 家族图标独占断言）；
   `material_tag.rs` 补齐 `use super::tag::{...}` 导入。
5. clippy 说明同 R1：不加 `-A clippy::module-inception` 时既有依赖 crate 的同名模块 lint 在 `-D warnings` 下失败，非本轮引入。

## 4. 真实宿主 GUI 证据（合成 IPC/指针，非 OS 键鼠）

- 证据目录：`docs/evidence/bim-r2-2026-12-29/`（5 PNG + README）。截图由应用自身 `cad_capture_full` 写出，**未使用系统截图工具**。
- 探针：`scripts/lib/linux-bim/r2-evidence.js`。切换 `bim` 域后经 `cad_command` 执行 `WALL`/`RAILING`/`TRUSS`/`BUILDINGPAD`/
  `CALLOUT`/`MECHANICALEQUIPMENT`，用真实 `LINE` 捕获（在 `.native-input` 上合成 pointer 事件）画一个闭合矩形，
  把其 4 条 LINE 绑定为 `ROOM`/`BIMZONE`/`HVACZONE`，再执行 `COLORFILLLEGEND 14 10 Legend`，选中墙 `AcDb3dSolid #5`，
  可选启动真实工具（`CIRCLE`）。
- 读回：完整探针 `entityBefore=4` → `entityAfter=37`（19 个 R1 实体 + 4 矩形线 + ROOM/BIMZONE/HVACZONE 各 2 + COLORFILLLEGEND 4），
  **无 `cad command rejected` 行**（全部命令真实成功）；`optionsBarPresent=true`、标题 `修改 | wall`；
  05 号运行 `tool.key="draw.circle"`、参数块 `circleRadius/circleSides` 为真实投影，截图可见选项栏显示“圆半径 / 圆边数”控件。
- 证据图目视核对：视图页“详图索引/复制视图”、体量和场地页“内建体量/地形表面/建筑地坪”、注释页“材质标记/颜色填充图例”
  均为可用行；项目浏览器显示 8 页签且在“视图”分组列出 `Detail A` 命名视图；05 号选项栏显示真实工具参数。
- 边界：DOM 点击与指针为合成（非真实鼠标键盘）；PNG 仅作布局/行为证据，**不做像素 diff、着色/性能结论**；未对真实内核布尔/网格做逐顶点断言
  （命令参数由 fake modeler 合同测试钉死；真机运行只证明命令被接受、实体数变化与可见结果）。

## 5. 未运行 / NOT VERIFIED

- `cargo test --workspace --locked -- --test-threads=1`、`cargo check --workspace --all-targets`：**NOT RUN**（仅跑改动 crate 的 lib 测试）。
- wasm/Android/iOS/Windows/macOS 编译与运行时：**NOT RUN / NOT VERIFIED**。
- `check-tauri-capabilities`、`check-fixture-manifest`、`check-command-docs` 等其余门禁：**NOT RUN**。
- 选项栏：工具级其它对话框/弹出控件、位置持久化（仍会话内）未做；参数 ≥3 行的工具（如 HATCH）选项栏与既有浮动
  `ToolOptionsPanel` 仍会同时显示同一组真实参数（同一投影、同一通道；未改 `Workspace.tsx` 的互斥条件）。
- 项目浏览器：搜索期间右键展开/收拢仍清空搜索后才视觉生效（既有设计）；右键菜单仅在打开时夹取，窗口 resize 不重夹；
  没有“在项目浏览器中查找”右键命令。
- CALLOUT：两笔写入（实体 + 视图），非单事务；命名视图 ChangeSet 的视图表脏标记沿用 `VIEW SAVE` 既有实现（不改共享层）。
- 剩余 39 个 pending 官方工具仍显式 pending：附加模块清单、钢板/螺栓/焊缝/切割/连接（钢与预制）、系统浏览器/检查系统、
  颜色方案、连接、复制监视/协调审查、工作共享（工作集/同步/重新载入）、IFC/Revit 链接模型、族加载与类型编辑、材料统计、
  阶段、按面建墙/屋顶/幕墙、拆分表面、工作平面设置/显示、钢筋保护层等；Design Library 等联网内容按指示不实现。

## 6. 本轮进度小结

- 累计两轮：23 条 BIM 官方工具落地（R1 14 + R2 9）、项目浏览器 8 页签/搜索(跨页签)/键盘/展开收拢/缩放、选项栏（选中上下文 +
  固定底部 + 真实活动工具参数）、`钢` 选项卡名、材质标记定义名解析；真机证据 10 张 PNG（R1 5 + R2 5）。
- 剩余 pending 工具 39 个（上节列表），下一轮候选：状态栏官方结构、`COVER`（保护层设置持久化）、
  `SYSTEMBROWSER`/`CHECKSYSTEMS`、`LOADFAMILY`（.rfa 元数据导入当前文档）、`PHASING`、场地方向（拆分表面）、
  钢/预制连接等。
