# 应用域与界面 profile

> 决策见 [ADR-0053](adr/0053-application-domains.md)；插槽/插件扩展契约见
> [`docs/domain-ui-slots.md`](domain-ui-slots.md)。本文件记录**当前实现状态**与证据边界；
> 平台/载体结论以 `docs/compatibility.md` 与 AGENTS 平台表为准。

## 当前状态（2026-11-25，阶段 1–5）

| 能力 | 状态 | 证据 |
|---|---|---|
| 文档域字段 `application_domain`（minor 13，缺省不写） | 实现 | `cad-domain` header 契约、`cad-db` snapshot 往返、`cad-store-zip` minor 选择 |
| 导入推导（dwg/dxf/dgn→cad2d，ifc/rvt→bim，skp→concept，step→mechanical，其余不声明） | 实现 | `cad-app` import publish；无真实文件运行证据 |
| 用户写入 `cad_set_application_domain { domain }` | 实现（shared sink） | 共享 gate 契约 + `cad-app` header/脏标记契约；载体运行 **NOT VERIFIED** |
| `cad_status.applicationDomain` | 实现（无文档 `null`） | `cad-session` status 投影 |
| 前端 profile（4 域，token 解析，预览 store） | 实现 | `apps/desktop-ui/test/domains.test.ts` |
| 右导航栏居中的切换器模态框 + `<html data-domain>` 主题切换 | 实现；mechanical 下图标栏折叠为域切换器小芯片；对话框避开右上角视图立方 | 组件 + CSS token 契约；软件 Chromium 1600×1000 截图（layout-only），真机视觉 **NOT VERIFIED** |
| `cad2d` 参考结构 | 实现：文件/常用/插入/注释/参数化/视图/管理/输出/附加模块；Home/Insert/Annotate/View/Manage/Output 按参考面板顺序；已实现命令已接线（View→视口/坐标、Insert→内容、Annotate→注释缩放），无实现的面板仍显式 pending | `test/autocad-structure.test.ts` + `test/fixtures/autocad-2024-drafting.json`；视觉 **NOT RUN** |
| `bim` 参考结构 | 实现（阶段 4，2026-12-03 复刻）：顶部 BIM 域 ribbon（**文件** / 建筑 / 结构 / 钢 / 预制 / 系统 / 插入 / 注释 / 分析 / 体量和场地 / 协作 / 视图 / 管理 / 附加模块，选择时追加绿色 **修改** 上下文选项卡），**左侧** Revit 式两段停靠（属性 + 项目浏览器，数据来自 `cad_status`），绘图区左下 **视图控制栏**（含工作平面网格覆盖层）、底部 **Revit 风格状态栏**，BIM 功能区全部工具行使用原创彩色图标（166 个 `bim*` 彩色图标），大按钮图标 32px，1920 宽度下修改面板 10 个工具完整显示无溢出；项目浏览器单树顶部带 8 个图标过滤按钮；ViewCube 与右侧导航栏按官方 2026 截图调整；起始页按 2026 Start 选项卡截图重做卡片/品牌/按钮/响应式样式；属性调色板按官方 2026 Properties 截图调整类型选择器/分组标题/22px 行高/52% 标签列；状态栏增加设计选项切换下拉；管理面板增加全局参数入口，注释面板增加注释工具入口与注释标记库入口；属性调色板类型选择器可列出已载入族类型并经 `SETTYPE` 切换所选图元类型，类型属性区显示所选类型的真实参数；视图控制栏详细程度下拉真实可用（后端以曲线弦段密度近似）；文件后台视图增加最近文件页；工程图共享命令 `NEWSHEET`/`SHEETFORMAT`/`DRAWTITLE`/`DRAWDIM` 改为四域共享基座并补齐 BIM 域图纸/标题栏样式；Manage 页签 1920 宽度 fit 契约（无溢出，新增项目信息行后仍 1047.5px）；其余 BIM 页签 fit 审计（Architecture 页签 large tile 50px，zh 1764px/en 1808px）；视图控制栏状态/可访问性加固（scale selector、shadows pending、cut title、可换行 CSS）；BIM 托盘 More 面板滚动与 summary 省略；文件后台焦点陷阱/最近打开加载朗读/页面标题去重加固；状态栏读屏值/选择过滤器对话框方向键与 aria-busy/网格键盘；图纸行操作禁用门禁/焦点归位/删除确认目标与 Escape；视图类/信息类 BIM 面板审计（ViewRange/Templates/Filters/DesignOptions/GlobalParams/Phasing/ColorScheme/Worksets/Link/Levels/SystemBrowser/Cover/Addins/Query）触控 22px、窄托盘不溢出、C1 控制字符与 Unicode 长度校验、Worksets 尾部 ASSIGN 歧义拒绝；注释/洞口/基准工具面板 ±1e6 范围/零宽高/洞口形状与名称折叠校验、放置表格标题折叠/注释标记文本折叠与 ` = ` 列表分割、族面板元数据参数排除/裸 `.rfa` 路径拒绝、单位/图形属性对话框焦点陷阱/提交竞态/OK 语义；BIM 托盘与 Manage>设置接入材质浏览器（共享 MaterialsBody，wrapper 套 concept 样式作用域，PAINT 改为四域共享基座）；选项对话框焦点陷阱/同步提交门闩/可编辑输入观感；打印/PDF 导出/打印样式表/PDF 选项焦点与 busy 关闭阻断、sibling portal 焦点/Escape 顺序；关于对话框焦点陷阱/ARIA/禁用提示/22px；BIM 属性/类型编辑面板（折叠 aria-controls、类型参数命令准入、no-op 草稿清理、Enter/Escape/IME、错误 aria 关联）；项目信息/装配/竖梃面板空白折叠与精确寻址/空态静默/稳定行 key/aria；BIM 明细表面板（stale/刷新错误保留旧行/无文档门控/首次加载状态/筛选分页门控/行级 aria）；项目浏览器布局行 SPACE 激活/树键盘 ArrowLeft-Right/Space 激活/活动行滚动/title 与 22px；操作提示面板共享 InstructorPanel 工具键规范化/补 BIM 图标/role=status/换行与 24px；共享材质浏览器禁用文案按文档/选择区分、搜索清除 22px、aria-invalid、窄托盘换行；标题栏与尺寸面板草稿按字段键同步/切表清错误与提示/空坐标本地拒（8 字段）；BIM 域状态栏错误按钮 aria-label 含消息/背景进度 role=status+aria-live/禁用命令真实拒绝原因 title/长文本省略/22px；命令行组合框/历史草稿与 IME/aria-activedescendant/触控 22px；欢迎页最近/恢复快照 loading 朗读/稳定行 key/title/32px 轨道/窄窗按钮省略；共享弹出层焦点兜底/遮罩关闭/关闭防重/未知 kind 标题/嵌套焦点不抢；标题栏 app-mark 仅 cad2d 真按钮、QAT 域名上下文拒绝原因、QAT 下拉窄视口钳制、工作空间标题省略；文档标签页中键/关闭 22px/长列表横向滚动/键盘菜单与焦点恢复；图层面板无文档门控/当前层 title/窄托盘换行/触控 22px/BIM 可见性无文档禁用；功能区页签 Direction/Home/End/roving tabIndex（Ribbon/DomainRibbonBand）与 aria-selected 以解析页签为准、面板标题/分组 title、BIM 页签/小行/launcher/caret ≥22px；视图立方键盘菜单/焦点恢复/不可用框可交互与焦点轮廓/长标签裁剪；导航栏 hooks 顺序修复/方向键 Home-End/禁用真实原因/vertical toolbar/折叠 aria-controls/22px；共享右键菜单组合键关闭不吞键/子弹层守卫/替换重置 active/键盘 scrollIntoView/窄视口与长命令省略/22px；命名视图对话框 loading 区分/保存成功提示/嵌套 aria-hidden/焦点陷阱/busy 关闭阻断/22px；视口图层替代确认 busy 关闭阻断/useId/aria-describedby/aria-busy/窄窗换行/22px；快速选择值含括号引号/焦点陷阱/busy/预览省略/22px/导出；快速特性窗口/自定义（cad_waiting 重试、焦点/分层关闭、busy 守卫、长标签 title、22px、窄窗单列、顺序无关回读比较）；快速视图面板（关闭事件转发修复、重开不误报更新、首卡焦点、listitem 包装、reasonCode title、loading field.loading、22px）；快速计算器（非有限/指数回读/嵌套深度上限/内存溢出/IME/拖拽丢失/aria/title/22px/窄窗）；输入搜索选项（焦点陷阱、aria-describedby、22px、窄窗单列）；共享属性面板（param.* 错误识别、拒绝后重输 base 回退、选择/文档切换清草稿、IME/Escape 守卫、完整 title、select aria-invalid、22px、窄托盘）；图层状态对话框（无文档/加载/错误区分、busy 关闭守卫、无文档禁用、四对话框焦点陷阱/嵌套 aria-hidden、长名 title、22px、窄窗滚动）；文字样式对话框（busy 关闭、loading 区分、焦点陷阱、校验错误移出折叠、无选中禁用、字体省略+title、22px）；查找替换（逐字段 Enter 防误全部替换、IME 防、焦点陷阱/恢复、C1/行分隔符校验、替换框 aria-invalid、busyRef 重复提交、窄窗单列、22px）；标注样式对话框（busy 关闭守卫、焦点陷阱/嵌套 Compare 焦点、loading 区分、select 省略/aria-invalid、22px）；页面设置系列（busy 关闭、loading 区分/模型 loading 空行、Manager/Import 焦点环、嵌套 z-index、长名 title、22px、New 错误关联）；多重引线样式（新建 form 提交接线修复、busy 关闭、loading、焦点陷阱、字段 aria-invalid、22px）；图案填充编辑/调色板（模态焦点/恢复/IME、busy 关闭、loading、指数数值拒绝、透明 91-100 钳制 90、调色板焦点/长名 title、22px、420px 单列）；对象选择过滤器（busy 关闭守卫/22px/aria-busy，真实 FILTER 词表与命令）；数据提取（loading 区分、busy 关闭、新 status 判成功、路径空 title、引号保留前导空格、Enter+IME、aria）；字段对话框（busy 锁、OK title 原因、十进制精确校验拒静默舍入/hex、22px、窄窗单列、错误 id/aria）；比例列表（焦点/Tab/恢复/Escape 子态、busy 关闭锁、loading 区分、空态 role=status、22px、窄窗）；UCS 管理器（busy 关闭/`shell.pending` 守卫、loading 区分、aria/标题/长名省略、22px、窄窗）；UCS 详情（只读 6 字段 title/省略、非平面输入校验、无文档/loading 关快照、aria-describedby、22px）；图像调整（loading、busy 关闭、共享焦点陷阱、shell.pending、准入/新鲜 status 判失败、空数字不落 0、aria/长文本、22px、460px 窄窗）；工具选项板浮动选项（22px、标题省略+title、flyout Close title、窄窗 wrap；无伪造 OK/Cancel/命令）；工具选项板面板（loading 区分/空态分场景 role=status、菜单/头部焦点交接、菜单 Tab 回焦、长名 title+省略、无名行不清选择、22px/窄矮窗滚动）；工具选项板视图/工具属性（busy 锁全部控件/滑块等、Apply to 闭合校验、草稿归一、loading 区分、只读全名 title、关闭 title、22px）；BIM 视图过滤器（无文档/加载区分与按钮禁用、ADD 中独立 PARAM token 拒绝、初始空表单不报错 dirty 门控、窄托盘）；UCS 图标（仅 host iconVisible 显示、纯展示 pointer-events none、窄画布 max-width、无交互不伪造）；打印辅助（打印选项禁用 aria-describedby 原因、纸张预览极端值返回 null、预览窄窗最大宽度、正文按钮/图标 22px、测试归属 paper-view 修正）；图层行/详情（行操作 22px/actions 列 56→72、详情颜色 22px、IME Escape 不误取消、行级 Escape 关闭展开详情、列宽/布局 fixture 同步）；功能区内嵌下拉/菜单（galleryMenuPlacement 视口收缩定位、折叠菜单高度下限封顶、Escape/Tab 关闭并回焦+IME、当前颜色不重复写、长名称 title、禁用/pending 原因、菜单 22px）；视图样板在未登记 active 比例（如默认 `1:1` 不在 ACAD_SCALELIST）时 SAVE 存 null 并 APPLY 放行，不再误拒绝；视图控制栏视觉样式下拉真实可用；属性类型参数可在属性面板内联编辑（`FAMILYTYPEEDIT`），属性面板可编辑行（BIM psets 标量）支持内联编辑（`cad_set_selected_property`）；BIM 托盘接入图纸管理（新建/重命名/复制/删除/格式）与标题栏字段面板；视图样板捕获/应用详细程度（`.ymodel` minor 112）；视图过滤器支持参数条件（`VIEWFILTER ADD <name> <category> PARAM <parameter> <value...>`，`.ymodel` minor 110）；BIM 域文件选项卡打开官方风格文件后台页（Backstage：信息/新建/打开/保存/另存为/导出/打印/关闭/选项）（域 `statusBar` 槽，插件可整体重写）；命令行是应用级全局的（2026-12-12 起四个域共用）。真实命令（通用编辑、选择、标注、文字、导入 / 链接、实体、视图导航、管理、BIM 浏览、墙体 / 门窗 / 楼板 / 屋顶 / 天花板 / 楼梯 / 坡道 / 独立基础 / 条形基础 / 桩基础 / 栏杆 / 桁架 / 钢筋 / 钢筋集 / 风管 / 管道 / 桥架 / 线管 / 风管管件 / 管道管件 / 机械设备 / 卫浴洁具 / 电气设备 / 灯具 / 区域 / 空间 / 基准 / 房间 / 立面视图 / 标记 / 符号 / 视图标注 / 复制视图 / 地形 / 建筑地坪 / 分区 / 空调分区 / 体量 / 材质标记 / 颜色填充图例 / 钢板 / 螺栓 / 焊缝、材质提取（只读命令行报告）、族库面板、预制构件 / 预制钢筋 / 预制连接 / 分段 / 拆分表面、第三方附加模块面板、保护层设置（`COVER`，持久化 `tables/rebar-cover.json`，`.ymodel` minor 102）、按面建墙/屋顶（`WALLBYFACE`/`ROOFBYFACE`）、工作平面设置/显示（`WORKPLANESET`/`WORKPLANESHOW`，DOM 网格覆盖层）、阶段设置（`PHASING`）、按面建幕墙（`CURTAINBYFACE`）、钢构件端部缩短与斜接（`SHORTEN`/`MITER`）、族载入（`LOADFAMILY`/`LOADFAMILYTYPE` 元数据/类型写入与 `BimLoadFamily` 面板）、颜色方案（`COLORSCHEME` 与 `BimColorScheme` 面板）、连接（`CONNECTION`/`MODIFYCONNECTION`/`STRUCTURALCONNECTION`）、钢连接自动化（`STEELAUTOMATION`）、角切割与切口（`CORNERCUT`/`COPE`）、复制监视（`COPYMONITOR`）与只读协调审查（`COORDINATIONREVIEW`）、链接模型（`LINKIFC`/`LINKIFCMODEL`/`LINKREVIT`/`LINKREVITMODEL`，IFC/RVT 作为 xref 块链接合并，`BimLink` 面板）、工作集/本地同步/重载最新（`WORKSETS`/`SYNC`/`RELOADLATEST`，持久化 `tables/worksets.json`，`.ymodel` minor 105，`BimWorksets` 面板）、非矩形墙面洞口（`OPENINGPROFILE` CIRCLE/ELLIPSE/ARCH）、独立自由洞口（`OPENINGFREE`）、族类型参数编辑（`FAMILYTYPEEDIT`，可带引号字段）、非矩形楼板/屋顶洞口（`OPENINGPROFILESLAB` FLOOR|ROOF CIRCLE|ELLIPSE）、独立明细表对象（`SCHEDULE`）与图例数据对象（`LEGEND`）、族几何加载（`LOADFAMILYGEOM`，本地块/放置 INSERT，无几何显式拒绝）、视图样板（`VIEWTEMPLATE SAVE|APPLY|DELETE|LIST`，持久化 `tables/view-templates.json`，`.ymodel` minor 106，`BimViewTemplates` 面板）、洞口工具面板（`OPENINGPROFILE`/`OPENINGPROFILESLAB`/`OPENINGFREE`）与放置表格面板（`SCHEDULE`/`LEGEND`）、设计选项（`DESIGNOPTIONS`，持久化 `tables/design-options.json`，`.ymodel` minor 107，`BimDesignOptions` 面板）、项目基点/测量点（`PROJECTBASEPOINT`/`SURVEYPOINT`）、范围框（`SCOPEBOX`）、视图过滤器（`VIEWFILTER`，持久化 `tables/view-filters.json`，`.ymodel` minor 108，`BimViewFilters` 面板）、房间分隔线/面积边界/地界线（`ROOMSEPARATOR`/`AREABOUNDARY`/`PROPERTYLINE`）、注释标记（`KEYNOTE`）、全局参数（`GLOBALPARAM`，持久化 `tables/global-parameters.json`，`.ymodel` minor 109，`BimGlobalParameters` 面板）、剖面框（`SECTIONBOX`）、范围框裁剪（`SCOPECROP`）、房间标记（`ROOMTAG`）、带引线注释标记（`KEYNOTELEADER`）、标高符号（`SPOTELEVATION`）、坐标符号（`SPOTCOORDINATE`）、注释标记库（`KEYNOTEKEY`，持久化 `tables/keynote-library.json`，`.ymodel` minor 111，`BimKeynoteLibrary` 面板）、类型切换（`SETTYPE`，属性调色板类型选择器下拉）、视图详细程度（`DETAIL COARSE|MEDIUM|FINE`，影响显示曲线弦段密度，并随视图样板保存/应用）、面积标记/空间标记（`AREATAG`/`SPACETAG`，已接入注释工具面板）、明细表刷新（`SCHEDULEREFRESH`，原位/原题/同名重建，一步 undo）、图例刷新（`LEGENDREFRESH`，按当前类型定义原位重建，放置表格面板含刷新图例组）、族类型重命名/删除（`FAMILYTYPE RENAME|DELETE`，删除/重命名受引用约束）、项目信息（`PROJECTINFO LIST|SET|CLEAR`，`tables/project-info.json` minor 114，Manage>项目设置“项目信息”面板）、装配创建/删除/列表/重命名/创建视图（`ASSEMBLY`、`ASSEMBLYDELETE`、`ASSEMBLYLIST`、`ASSEMBLYRENAME`、`ASSEMBLYVIEW <装配名>` 按 Assembly Data/Members 创建持久命名视图，隐藏 Model 顶层非成员实体含标记、保留成员可见、不改当前会话隐藏/选择、同名视图拒绝 duplicate；`cad_status.assemblies` 投影，BIM 托盘“装配”面板列表/行内重命名/创建视图/删除）、竖梃创建（`MULLION` 精确竖直竖梃、`MULLIONH` 精确水平竖梃实体，BIM 托盘“竖梃”面板方向选择/竖直高度宽度深度/水平长度高度深度，体量和场地>按面建模行；同 category `mullion` 共享命名计数）、按面幕墙创建（`CURTAINBYFACE <spacing> <mullion> <depth> [PANEL <thickness>] [name...]` 在选中平面 B-Rep 面上生成幕墙框格；可选 PANEL 在每个 bay 生成 `curtain_panel` 精确嵌板（`Panel N`，face 平面内 clear 内表面、沿面外法向 w 挤出 thickness，Identity Data/Material 可聚合），与 frames 同一事务/一步 undo；BIM 托盘“按面幕墙”面板 5 字段（间距/竖梃宽度/深度/可选嵌板厚度/可选名称），Massing 按面建模行改为打开面板）；幕墙网格创建（`CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth> [PANEL <thickness>] [XPOS <p...>] [ZPOS <p...>] [MATERIAL <material...>] [NAME <name...>]` 在竖直 XZ 平面生成全部竖梃/横梃精确 mullion 实体，可选 PANEL 在每个 bay 内生成精确幕墙嵌板（category `curtain_panel`，name `Panel N` 独立计数，与 frames 同一事务/一步 undo）；可选 XPOS/ZPOS 局部偏移自定义网格线（≥2、0..=width/height、严格递增，不自动补端点；省略该轴仍 spacing 均分含两端），一次事务/一步 undo，BIM 托盘“幕墙网格”面板 13 字段（含可选嵌板厚度、网格线 X/Z 偏移、嵌板材料、组名称；MATERIAL 在 NAME 前、必须配 PANEL，材料 1..=64 无控制、每个 panel Identity Data 追加 Material 属性（可被 MATERIALTAKEOFF 聚合），NAME 最后余下全部 token、1..=64 无控制、空格折叠，每个 frame/panel Identity Data 追加 Group 属性，自动实体名不变，诊断追加 material/group）+ Massing 按面建模第 4 个 small 行；共享 mullion 命名计数）、标题栏 8 字段（Title/Sheet/Scale/Project/Author/ProjectNumber/Client/IssueDate，`MAKEDRAWING`/`NEWSHEET` 从 `PROJECTINFO` name/number/client/issue_date/author 自动填充，`PROJECTINFO SET|CLEAR` 同步所有图纸对应标题文本（独立一步实体事务，项目信息表写入沿用既有不可撤销语义），`DRAWTITLE` 8 token 编辑，标题栏与尺寸面板 8 字段）、属性面板按参数集分组显示且 PSet 分组可折叠（PSet 小标题，参数行去除冗余前缀、完整名保留在提示）、房间标记接入注释工具面板、Manage 小按钮标签去除命令名后缀并避免截断、共享图纸格式条标签不换行/十格式按钮两行网格；活动视图过滤器捕获/应用（视图样板 `filters`，`.ymodel` minor 113；`cad_status.activeViewFilters` 并在过滤器面板高亮），以及扩展注释工具面板（`BimAnnotationTools`）与基准与范围面板（`BimDatumTools`：项目基点/测量点/范围框/剖面框/范围框裁剪））走统一入口；`CHECKSYSTEMS` 是只读命令行报告（直段风管/管道/桥架/线管的端点连通、开路端与未检查构件），`SYSTEMBROWSER` 是只读命令行报告；系统选项卡的“系统浏览器”行是 action，打开左侧托盘的 System Browser 面板（`cad_bim_query` 分页行只查询 MEP 类别、按机械/管道/电气及类别分组、最多载入 1000 行、行内“选择”调用 `cad_select_entities`、支持刷新/无文档/stale/不支持等状态；仍没有按系统名/分区/分析系统分组）；`VSCURRENT` 支持 WIREFRAME/SHADED/XRAY 三种 3D 实体显示样式（线框只画边、X-Ray 半透明填充 + 不透明边线，场景可保存恢复）；BIM 功能区/左侧托盘/选项栏/状态栏按 2026 帮助文档截图做了一轮样式还原（非逐像素最终验收）；BIM 功能区 pending 官方工具已清零；非功能区/能力边界（通用锚定仍留待实现；BIM 功能区与 `bim.pending.kernel` 列出的能力缺口均已落地）仍由 `bim.pending.kernel` 陈述，不把已实现的墙体/门窗/楼板/屋顶/房间/族库浏览说成未实现；链接模型通过 xref 块合并几何（BIM 侧表/纹理/约束不合并），工作集为文档级本地工作共享（无中央服务器） | `test/bim-domain.test.ts`、`test/bim-dock.test.ts`、`test/bim-viewbar.test.ts` + `test/fixtures/revit-2024-bim.json`；Linux 真机截图见 `validation-bim-revit-ui-2026-12-03.md`；其它载体 **NOT VERIFIED** |
| `cad_set_view` / BIM 视图 | 实现（typed IPC，ADR-0059）：绝对 `eye/target/up/projection/mode` 或宿主按活动空间拟合的 `overview/plan/front/back/left/right`；BIM“视图”面板 6 个预设；真实变化记一步 `ZOOM PREVIOUS`，空图按 `view.set.empty` 拒绝 | `view_set` 7 项 + `tests_admission` 2 项 + `test/set-view.test.ts`；真实窗口/GPU **NOT VERIFIED** |
| `concept` 参考结构 | 实现（阶段 3）：顶部菜单栏（File/Edit/View/Camera/Draw/Tools/Window/Extensions/Help）、左侧 Large Tool Set、右侧默认托盘（Window → Default tray 可隐藏/恢复）；真实命令走统一入口，未实现工具显式 pending 并给出稳定理由 | `test/concept-domain.test.ts` + `test/fixtures/sketchup-2024-concept.json`；视觉/真机 **NOT RUN** |
| `concept` 操作逻辑 | 实现：Space=Select（取消活动工具）、官方单键 L/R/C/A/M/Q/S/F/T/O/H/Z/E/P/B/G、Shift+Z=FIT；状态栏 Measurements 复用宿主真实 `tool.params`，LINE 已支持输入长度/角度，RECTANG 宽/高，CIRCLE 半径，ROTATE 角度，MOVE 距离，SCALE 比例（0 为未设置，LINE 角度仅在长度为正时生效），其余无参数的工具显示真实步骤提示而不是假输入框。**P（Push/Pull）在所选是闭合平面轮廓时先把轮廓拉成新精确实体**（2026-11-27，`EXTRUDE` 同一命令），对已有实体仍拾取面移动；**Follow Me 同时选中轮廓与路径后把轮廓沿路径扫掠成闭合网格**（2026-11-27，零点工具 + 命令，无参数）；**旋转矩形**（三次点击的任意平面闭合矩形）与**扇形**（圆心+圆周点+终点角的闭合扇形，弧 24 段/圈）也已接线；**材质**（ADR-0062/0079/0081/0099）由托盘的 Materials 面板经 `cad_materials` 列出文档材质（名称/颜色/透明度）并可重涂、内置色块 + `PAINT <名称>` 涂当前选择；选中网格面时只涂该面（`faces` 快照，minor 25），`MATERIAL ... RENAME/COLOR/TRANSPARENCY/DELETE` 编辑文档材质行，渲染器按材质拆分网格 fragment、`MATERIALS` 报告文档材质，`tables/materials.json` 随文档保存（minor 19）；**场景**（ADR-0063）由托盘 Scenes 面板（`cad_scenes` host read 列表，点名称/×/输入框 dispatch `SCENE RESTORE/DELETE/SAVE`，活动行重命名 dispatch `SCENE RENAME <old> <new>`）与 `SCENE LIST` 承担，保存相机、2D/3D、工作平面、空间、样式（`tables/scenes.json`，minor 20）、图层可见性快照（`tags`，minor 23；恢复为会话图层覆盖）、Shadows/Fog 记录（`display`，minor 24）、显式柔化快照（`soften`，minor 28）、柔化清除表（`soften_cleared`，minor 29；恢复为一次 display 属性写入）、隐藏实体快照（`hidden`，minor 31；恢复为会话顶层隐藏集，保留嵌套/子元素隐藏）与剖面快照（`section`，minor 32；`null` 为真实无平面）；**柔化边线**（ADR-0064）的托盘面板按角度 dispatch `SOFTENEDGES <angle>`，把 per-entity 柔化角度写进显示属性（元素行 `render_attributes.soften`，minor 21）；**阴影与雾**（ADR-0065）的托盘面板通过 `cad_display` host read 读当前记录，勾选框/数值/颜色 dispatch `SHADOWS ON|OFF|SUN <az> <elev>` 与 `FOG ON|OFF|RANGE <start> <end>|COLOR <r> <g> <b>`，写入 `tables/display.json`（minor 22），渲染器把太阳当方向光、可见 shader 做距离雾；**投射阴影 NOT IMPLEMENTED**；**Outliner**（ADR-0066）由 `cad_outliner` 只读投影分组/INSERT/模型空间实体/块成员（前序 + `depth`、≤1024 行），面板本地展开折叠、点名称走既有 `cad_select_entities`（分组一次选中全部成员，块成员行不可选）；分组行可用 `GROUPEDIT RENAME` 改名，行可 Hide、隐藏行可逐行 Show（`SHOWOBJECTS`）、Show all（`HIDEOBJECTS`/`SHOWOBJECTS`/`UNISOLATEOBJECTS`，会话态），多选 + Group selected 走 `GROUP CREATE`，拖拽归组走 `GROUPEDIT REMOVE`/`ADD`，拖到 Ungroup 区域从旧组移除；顶层与分组成员行 ↑/↓ 走 `DRAWORDER BELOW/ABOVE`。**自由手绘**（ADR-0067）由概念域工具栏/菜单的 Freehand 启动 `SKETCH` 拖拽捕获：host 2 px 采样、松开提交一条开放 `LWPOLYLINE`（一步撤销），点击未拖动/3D 视图按名拒绝且不写文档。**量角器**（ADR-0068/0084）由概念域工具栏/菜单的 Protractor 启动 `BeginMeasurement(Protractor)`：先点顶点、再各点一条射线，结果走既有 `Angle3Points` 记录与角度格式化；`PROTRACTOR GUIDE` 从顶点沿第二射线写持久参考线。**三维文字**（ADR-0069）由 `TEXT3D <x> <y> <z> <height> <extrusion> <font|-> <text>` 用宿主 outline 字体引擎的已填充字形网格挤出 `AcDbSubDMesh`（一次事务/一步撤销；SHX/超预算按名拒绝；无字体对话框/旋转/对齐）。**构造参考线**（ADR-0084/0085）由 `DIST GUIDE`/`PROTRACTOR GUIDE` 写非实体 `tables/guides.json`（line 26 / point 27；DIST GUIDE 两点重合自动写 point），`GUIDE LIST|CLEAR|DELETE <n>|POINT|STYLE` 管理（STYLE 持久化颜色/虚线；concept 域 Styles 托盘提供颜色/虚线控件）；渲染为相机 overlay 的屏幕空间虚线段（6/4px × view_scale）/6px 三轴十字。**Flip Along**（ADR-0083）`FLIP X|Y|Z` 绕选择包围盒中心原地反射（源删除 + 副本、一步撤销；副本为新 entity id）。**外壳**（ADR-0070）`OUTERSHELL` 复用 `UNION` 的 manifold 布尔，把所选闭合网格体合并成一个外壳（一次事务/一步撤销；开放壳/非流形/精确实体/超预算/无 modeler 按名拒绝）。**修剪**（ADR-0071）`TRIMSOLID` 以第一个选中体为目标、其余为刀具，经既有 manifold 布尔做 subtract 并只替换目标（刀具保留，一次事务/一步撤销；开放壳/精确实体/跨空间/超预算按名拒绝）。**分割**（ADR-0072）`SPLITSOLID` 以第一个选中体为目标、其余为切割体，先并集切割体再同时插入外部/内部两块（切割体保留，一次事务/一步撤销；无交集/一侧为空/开放壳/精确实体/超预算按名拒绝）。**放置相机**（ADR-0073/0082）`CAMERA` 由两点捕获（眼睛、目标）设透视相机，只改视图并记 `ZOOM PREVIOUS`；`CAMERA TWO-POINT` 把当前透视相机放平（眼高、world +Z up、保留镜头），竖线保持竖直；`CAMERA WALK` 仍按名拒绝（WALK/LOOKAROUND 是独立工具）。**漫游/环视**（ADR-0074）`WALK`/`LOOKAROUND` 一点捕获或 typed 数值移动/转动透视相机（只改视图、`ZOOM PREVIOUS` 可撤销）；**样式面板**（ADR-0077/0104）暴露两个真实 token（`WIREFRAME`/`SHADED`，走 `VSCURRENT`）并高亮当前值，另有 body 边线开关与颜色（`EDGES`/`EDGECOLOR`，会话态，保留填充、隐藏/着色 body 边线，独立线不受影响）；**组件面板**（ADR-0076）列出块定义并接入 `INSERT <name>`（点一下放置）、`BLOCK <name>`（从选择定义）与 **Replace selected**（`REPLACECOMPONENT <name>`，替换当前选中的组件实例并保留变换/属性；无选择禁用并提示；不是按块名替换全图的 BREPLACE 语义）；外部文件替换/建议块画廊/缩略图/嵌套就地编辑仍未建模。**概念 Tags 面板**（round34，`conceptTags`，`ConceptTagsPanel.tsx`）读 `cad_layers`（自己的 `createLayersStore`）并用 `cad_set_layer_visible` 切可见性，显示当前标签与空态/错误；Layers 面板仍保留，新建/改名/删除/设为当前未建模。**照片匹配/叠加层面板**（ADR-0075）是真实 host-read 面板：Match Photo 报告未建模的能力，Overlays 只读列出渲染器拥有的通道；Camera 菜单的 Match Photo 行是真实面板动作 `SHELL_ACTIONS.matchPhoto`（不是 pending 行）；面板内动作 `MATCHPHOTO`/`OVERLAYS` 仍按名拒绝。剖面、推断/吸附锁定等仍未实现的部分仍是具名拒绝/显式 pending | `concept-domain.test.ts` + `tests_typed_dimensions` + `cad-host` press_pull 路由契约 + `docs/shortcuts.md` §3；宿主运行 **NOT VERIFIED** |
| 域/插件 UI 插槽 | 实现（客户端）：`domains/ui/` 的 `ribbon`/`menu`/`toolbar`/`tray` 槽、域注册与插件增量 patch（功能区/菜单/工具组/托盘可扩展，命令仍过共享准入）。公开插件面 `@yacr/plugin-api` 的 `api.ui.register` 已发布：声明式贡献、字面标签、`deactivate` 自动卸载、client-local 无描述符行 | `concept-domain.test.ts` + `plugin-api/ui.test.ts` + 插件包 `test/ui.test.ts`；视觉 **NOT RUN** |
| `mechanical`（机械设计，含零件/装配体/工程图）参考结构 | 实现（阶段 5，初步）：**菜单栏**（文件/编辑/视图/插入/工具/窗口/帮助）+ 域 ribbon（特征 / 草图 / 装配体 / 工程图 / 评估 / 视图 / 选项），**左侧**单管理器托盘（设计树（读宿主 `cad_mechanical_tree` 投影，含文档根节点、特征/实体分组）、PropertyManager、ConfigurationManager（列表/激活/创建/重命名/删除）、配合列表、图纸/标题栏/剖视/局部/注释/BOM/View Palette 面板、操作提示）、图形区顶部悬浮视图工具栏（真实 `VSCURRENT`/`FIT`/`VIEWBACK`/`ORBIT`/`PAN`/`ZOOM`/`SECTIONPLANE`/标准等轴测）；数值入口另有状态栏真实工具参数，命令行仍是应用级全局的；mechanical 下隐藏右侧图标栏（命令仍在 ribbon/菜单/视图工具栏与全局命令行）。**机械设计是一个域**：装配体与工程图是同一 ribbon 的选项卡和同一托盘的面板，不是独立应用域。**2026-12-25 结构对齐**：CommandManager 的选项卡条位于工具面板带**下方**（`DomainRibbonBand tabsPosition="below"`），**File 不在选项卡中**、仍保留菜单栏 File / 顶栏 QAT 路径，默认打开 Features 选项卡。**2026-12-25 快捷键**：机械域下方 CommandManager 支持 Ctrl+Page Up/Page Down 在真实页签间循环切换（纯 helper + below-only `window` keydown；文本输入、弹窗或已处理事件不接管；不改命令/IPC/存储），见 `test/domain-ribbon-keys.test.ts`。**2026-12-25 页签显示/隐藏**：右键单击 CommandManager 页签打开共享 `ContextMenu`（仅 mechanical below；session 级、不持久化），菜单按真实页签列出检查项（Tabs 语义），可显示/隐藏，最后一个可见页签不可隐藏，隐藏当前页签时活跃页签回落到第一个可见页签，Ctrl+Page Up/Page Down 只在可见页签间循环；无新命令/IPC/存储，见 `test/domain-ribbon-tab-visibility.test.ts` | `test/mechanical-domain.test.ts`、`test/mechanical-entrypoints.test.ts`、`test/domain-ribbon-placement.test.ts`、`test/view-palette.test.ts`、`test/feature-tree-menu.test.ts` + `test/fixtures/mechanical-2024.json`（`ribbonTabsPosition: "below"`）；软件 Chromium 1600×1000 截图（`scripts/ui-golden.cjs --open`，layout-only）；真实 GPU/真机视觉 **NOT VERIFIED** |
| FeatureManager 树读取 `cad_mechanical_tree`（`mechanicalTree` host read） | 实现：先投影会话的**已应用特征历史**（`EXTRUDE`/`EXTRUDECUT`/`SHELL` 成功记录，`applied`；撤销后 target 消失即过滤，redo 复现；`tables/feature-history.json`，minor 38；`FEATUREEDIT` 重放 base Extrude 并重算下游 EXTRUDECUT/SHELL（cut reach 从当前 body 重算）；`STRUCTURALMEMBER <size>` 把选中任意直线焊成垂直截面的方截面结构件（`STRUCTURALMEMBER PROFILE <name>` 走文档型材库，矩形/方管）（`tables/weldment.json`，minor 44），`ENDCAP <thickness>` 给选中结构件顶部加同截面实心盖板（`tables/weldment-features.json`，minor 45），`GUSSET <height> <thickness>` 在两根同底结构件间生成三角板（`tables/weldment-gussets.json`，minor 46），`WELDBEAD <leg> <length>` 沿两构件连线生成三角截面焊缝（`tables/weldment-welds.json`，minor 47）；`WELDPROFILE` 型材目录（`tables/weldment-profiles.json`，minor 48）与派生切割清单（`tables/weldment-cutlist.json`，minor 49；树“切割清单”节点）已接线；`ENDTRIM <angle>` 方形构件远端斜切（`tables/weldment.json` 行 `end_trim`，minor 51；树“端部修剪”）已接线；型材/近端修剪 pending；`WELDSYMBOL` 焊缝符号（`tables/weldment-symbols.json`，minor 53；树“焊缝符号”+ 首张图纸 paper 注释）已接线；`ROLLBACK <order>`/`ROLLFORWARD` 截断/恢复已应用链（标记按 target 存 `tables/feature-rollback.json`，minor 52；多 target 各自重建，下游行在树中按 body 显示“已回滚”）；`FEATURESUPPRESS/UNSUPPRESS` 抑制并隐藏/恢复 target，树过滤下游行；`FEATUREDELETE <order>` 删除 base 特征（连 body 与该 target 全部行）或重放剩余链删除下游行；`FEATUREREORDER <order> <new_order>` 交换同一 target 两条非 base 行的顺序并重放链（均一次事务/一步撤销；行集是会话元数据，撤销不回滚行集）），再按 `tables/features.json` 的求值顺序投影参数化定义（`schema_only`，无求值器），其后按实体 id 投影 `Body3d`（`ready` / `unavailable`）；页大小上限 1024，`total` 与 `truncated` 如实报告；无文档返回空树。特征行右键菜单只暴露真实命令：编辑特征（把 order/当前值载入编辑条并聚焦，仍由 Rebuild 提交 `FEATUREEDIT`）、抑制/解除抑制/回滚到此处/恢复（`FEATURESUPPRESS`/`FEATUREUNSUPPRESS`/`ROLLBACK`/`ROLLFORWARD`）；真实的删除/重排走 Feature History 托盘面板（`FEATUREDELETE`/`FEATUREREORDER`），不在右键菜单里伪造；双击特征行执行同一编辑载入 | `cad-host` 投影契约 + `host_read` 往返/无 seam 拒绝 + 前端解析/菜单契约；真实窗口 **NOT VERIFIED** |
| `mechanical` 装配体选项卡（首片） | 实现（初步）：机械设计 ribbon 的装配体选项卡 + 左侧管理器托盘，**插入零部件** / **重合配合** / **平行配合** / **移动**；托盘新增**配合**面板（`assemblyMates`：距离数值 + 应用距离/平行配合，列 `cad_mechanical_tree` 的 `mate` 行、点行选组件、逐行 `DELMATE`）。`INSERTCOMPONENT [<name>] <x> <y>` 复用块引用路径；`MATE COINCIDENT|DISTANCE <v>|PARALLEL` 把第二个组件解到第一个（重合/保持方向上的非负距离/复制局部 X 轴）并把配合写入 `tables/mates.json`（minor 37）；重合/平行也接受精确体平面（`brep:face:*`）或网格边（第 96 轮起新持久化键为显示网格顶点下标 `mesh:edge-vertices:<a>:<b>`，跨放置变换稳定；旧 `mesh:edge-index:*` 仍可读取）子元素，面/边混配按名拒绝；其余已实现配合见下文六种；`DELMATE` 删除触及所选组件的配合（只改会话，下一次保存持久化）。配合面板按类型排列已实现的六种配合（重合/平行/垂直/距离/角度/锁定），选择数不是 2 时禁用并提示；相切/同轴只以 pending 句子出现。`REPLACECOMPONENT <name>` 把选中组件的块定义替换为命名块，保留变换/属性；Assembly 托盘有对应面板。组件是块引用，不是独立零件文件 | `test/assembly-domain.test.ts`、`test/assembly-mates-panel.test.ts` + `crates/cad-app/tests/assembly_roundtrip.rs` + `cad-host` 树投影；软件 Chromium 截图（`assembly-mate.png`，layout-only）；真实 GPU/真机 **NOT VERIFIED** |
| `mechanical` 工程图选项卡/托盘（首片） | 实现（初步）：机械设计 ribbon 的工程图选项卡 + 左侧图纸托盘；`MAKEDRAWING` 创建 A4 图纸、14 条 paper 线 + 3 条标题栏 TEXT（标题/图号/比例）和一个真实 `PaperViewport` 投影视图（模型 XY 包围盒等比缩放居中），一个 revision/一个撤销步；图纸面板读 `cad_status.layouts`（含 `titleFields`），点行 `SPACE #<id>`；`DRAWTITLE` 改写标题字段，`DRAWDIM` 在视图内写按模型距离显示的线性尺寸，`DRAWBOM` 按块名计数写 ITEM/PART/QTY 表，插入后 `BOMSET`/`BOMDELETE` 改数量/零件名或删行并重建表格（行集存 `tables/drawing-bom.json`，minor 39）；`BOMTEMPLATE` 改表头/列宽/字高（非默认模板存 `tables/drawing-bom-template.json`，minor 40）；`BOMCOLUMN` 定义/删除文档级额外列（`tables/drawing-bom-columns.json`，minor 41；行值用 `BOMSET <item> <KEY> <value>`，列变化重排所有图纸）；`NEWSHEET` 追加 A4 图纸并切到新图纸（BOM 行集/模板按 sheet 保存，副本图层只在所属图纸可见）；`BOMROLLUP` 把其它图纸的 BOM 按零件汇总到活动空图纸（只读、ITEM/PART/QTY；存 `tables/bom-rollup.json`，minor 43）；派生列、额外列汇总、逐源数量与零件号派生仍 pending。`SECTIONVIEW` 面板输入一条轴对齐模型剖切线，对一个实体体的显示包围盒生成 `SECTION_<id>` 剖面图层 + 固定 45° 剖面线、第二个 paper viewport 与 `SECTION A-A` 标签（空腔/阶梯/局部剖、父视图剖切线/箭头、关联更新未实现）。`DETAILVIEW` 面板输入模型圆心/半径，把顶部视图几何裁剪到圆并放大（`DETAIL_<id>` 图层 + 边界圆 + `DETAIL A` 标签 + 新 viewport；父视图圆圈/非圆形边界/关联更新未实现）。`DRAWNOTE` 面板在图纸毫米坐标写 3.5 mm 自由文本注释（layer 0、一步撤销；引线/遮罩/符号未实现）。View Palette 托盘（Drawing 选项卡与 Insert > Model View）列出标准视图，点击分派既有 `DRAWVIEW FRONT|RIGHT|LEFT|BACK|BOTTOM|STANDARD`；导入源视图按 `VIEW RESTORE`/`VIEWSOURCE` 打开，无相机行为信息行。**没有拖放定位**，视图位置由宿主固定布局决定。图纸行可重命名/复制/删除（删除二次确认），工具栏 `+` 发 `NEWSHEET`；底层是既有 `LAYOUT RENAME|COPY|DELETE`，无新后端。空 BOM 面板提供真实 `DRAWBOM` 插入按钮；已有表格可用 `BOMRENUMBER` 重新编号、`BOMCLEAR` 清空（二次确认）、`BOMINSERT`/`BOMCOPY` 增行、`BOMMOVEUP`/`BOMMOVEDOWN` 调序、`BOMSORT PART|QTY` 排序，全部对 roll-up 表只读拒绝。`drawing.symbols` 托盘面板以 paper 坐标写 `BALLOON`/`DATUMFEATURE`/`GEOMTOL`/`SURFACEFINISH`/`HOLECALLOUT`（Drawing 选项卡 Annotate 面板的 `SHELL_ACTIONS.drawingSymbols` 行打开该面板）；`SURFACEFINISH` 写静态 TEXT + 8 mm 下划线，`HOLECALLOUT` 写静态 TEXT + 短引线，不关联模型、无引线箭头/符号库/孔图。`drawing.tables` 托盘面板输入 paper X/Y 后派发 `WELDCUTLIST`（焊件切割清单）/`SHEETLIST`（图纸索引）/`MATLIST`（材料表），三者写静态 paper 表格、各占独立 `draw_order` 带、重跑只替换自己的旧表。`BOMEXPORT <path.csv>` 把活动图纸的 BOM 行写成 CSV（宿主文件通道；无文件系统按 `unsupported-runtime: bom-export` 拒绝，不修改图纸）。`DRAWSMARTDIM`/`DRAWMODELITEMS`/`WELDSYMBOL` 与 `QLEADER` 都是真实入口；引线注释的关联/箭头、符号库、辅助/旋转视图与剖视/局部剖的关联更新仍未建模（不伪装成完成） | `tests/drawing/drawing_sheet.rs`、`test/sheet-actions.test.ts` + `test/domains.test.ts` + 软件 Chromium `drawing-sheet.png`（layout-only）；真实 GPU/真机 **NOT VERIFIED** |
| 每域主题持久化 `ui.theme.<domain>` | **未实现**（阶段 2） | — |
| `DOMAIN` 命令 / 文档属性入口 | 实现：裸 `DOMAIN` 打开切换器；`DOMAIN <id>` 有文档时写 `cad_set_application_domain`，无文档时只预览；参考名只做输入别名；未知 token 按 `domain.unknown` 具名拒绝。每个 profile 把同一行放在 **File**（共享 `ribbon/domain-entry.ts` 的 `DOMAIN_PANEL`：`cad2d` 文件页、`bim` 文件页、`concept` 文件菜单、`mechanical` 文件页），与导航坞 app 图标共用 store | `domains.test.ts` + `commands.test.ts`；文件信息面板显示只读域行 |
| 域行（文件信息） | 实现：有文档时显示中性域名（不显示参考软件名），无文档留空 | `FileInfoPalette` 契约；视觉 **NOT RUN** |
| 官方手册结构 fixture | 实现（结构转录；`bim` 的 File 页与九个 BIM 选项卡、`concept` 的九个菜单、`cad2d` 的选项卡均按参考顺序） | 同上 |
| 自有 golden 截图 | 实现（本地）：4 域 1600×1000，脚本 `scripts/ui-golden.cjs`，基线 `apps/desktop-ui/test/golden/ui/`；mechanical 另有 `--open` 文档验收截图（文档 / Insert 菜单 / 外观管理器）。装配体/工程图并回 mechanical 后，`mechanical.png` 与旧 `assembly.png`/`drawing.png` 基线需要重新生成 | 旧基线曾全绿；合并后的机械域基线 **NOT RUN**；软件 Chromium，layout-only；CI 未接线 |

**round34（UI 第 100 轮，2026-12-20）补记**：`mechanical` 新增 `mechanical.feature.primitives` 面板（7 个精确 3D 图元 `BOX`/`CONE`/`CYLINDER`/`SPHERE`/`TORUS`/`WEDGE`/`PYRAMID` 的真实共享基座入口，见 `test/mechanical-domain.test.ts` 与 `test/mechanical-entrypoints.test.ts`）；三域 pending/hint 文案真值清理并新增 `test/domain-pending-copy.test.ts`（不把已实现的墙体/门窗/楼板/屋顶/房间/族库、二维约束求解器、装配/配合与精确 `Body3d` 质量属性说成未实现）；`concept` 新增独立 `conceptTags` 面板（读 `cad_layers`、`cad_set_layer_visible` 可见性切换，见 `ConceptTagsPanel.tsx` 与 `test/concept-tags.test.ts`）；`bim` 的 Schedules 面板（`cad_bim_query` 只读分组）与 `BIMEXPORT <path.csv>` 文档级全量 CSV 导出已接线（见 `BimSchedule.tsx`、`bim_export.rs` 与 `test/bim-schedule-export.test.ts`）。证据来自上述前端/Rust 契约测试；GUI/真机 **NOT VERIFIED**。

## 命令名按应用域过滤（2026-12-12）

命令行本身是应用级全局的（四个域都渲染），但**命令名**按域过滤，表在
`apps/desktop-ui/src/commands/command-domains.ts`：

- `bim` 专属：`WALL`/`DOOR`/`WINDOW`/`FLOOR`/`ROOF`/`ROOM`/`LEVEL`/`LEVELEDIT`/`GRIDLINE`/
  `ELEVATION`/`BEAM`/`BRACE`/`COLUMN`/`DATUMPLANE`/`WALK`。
- `concept` 专属：`FOLLOWME`/`OUTERSHELL`/`TRIMSOLID`/`SPLITSOLID`/`PAINT`/`SOFTENEDGES`/
  `SHADOWS`/`FOG`/`SCENE`/`TEXT3D`/`FLIP`/`GUIDE`/`WALK`/`LOOKAROUND`/`MATCHPHOTO`/`OVERLAYS`/
  `MAKE2D`/`PIE`/`PROTRACTOR`/`REPLACECOMPONENT` 及 `CAMERA TWO-POINT`/`CAMERA WALK`/`DIST GUIDE`/`PROTRACTOR GUIDE`。
- `mechanical` 专属：装配/配合/工程图/BOM/焊件/特征链/`MAKEDRAWING`/`DRAWVIEW`/`SECTIONVIEW`/
  `DETAILVIEW`/`DRAWNOTE`/`EXTRUDECUT`/`SHELLBOX`/`DRAFTCHECK`/`INTERFERENCECHECK`/`SECTIONPROPS`
  等；`DATUMPLANE` 与 BIM 重叠，`REPLACECOMPONENT` 与 concept 重叠。
- 未列入三张表的名称（`LINE`/`CIRCLE`/`MOVE`/`SAVE`/`ZOOM`/`UNDO` 等）是共享 AutoCAD 基座，
  四个域都可执行。
- 跨域命令在命令行补全里显示为不可用（`command.domain`），提交、功能区、快捷键与唯一 IPC 入口
  （`queueCadCommand`）同样拒绝；切换域后命令集立即随 `renderedDomain` 改变。

**边界**：这是**前端准入**（用户指定的当前范围）；宿主 `cad_command` 词表没有按域裁剪，插件注册的
命令也不在这张表内。若将来需要宿主级强制，应把同一归属表下沉到 `cad-app`/`cad-ui-core`。

## 不变式

1. **域是文档属性**：切换写 `document.json`（一个 revision、`ChangeScope.header`），不转换数据。
2. **profile 只决定表现**：命令可用性仍由文档能力 ∩ 构建能力决定；缺能力 disabled + 稳定
   reason，不隐藏、不空成功。
3. **占位不撒谎**：四个已知域（`cad2d`/`bim`/`concept`/`mechanical`）均已接线，不再有已知域
   回退；未实现工具是带稳定理由的 disabled/pending 行，不是空成功。未知 token（旧/新宿主）仍
   回退到最成熟的 `cad2d`，并在画面上方提示中给出原始 token；文档域值与数据不变。
4. **中性 token**：文件名、命令与域界面只使用 `cad2d|bim|concept|mechanical`；切换器、域行与
   提示条**不显示**所参照的商业软件名。
5. **无文档只预览**：欢迎页切换不写盘、不改 `NEW` 默认。

## 2026-11-30：机械设计合并为单一应用域

- **域 token**：`ApplicationDomain` 与前端 `DomainId` 只保留 `cad2d | bim | concept | mechanical`。
  `assembly`/`drawing` 不再是域 token；旧归档若写出这两个值会在 header 读取时按
  `application_domain` 的未知 token 拒绝（开发期格式，无迁移承诺）。
- **界面**：原 `assembly`/`drawing` 的 ribbon 与托盘并入 `mechanical`——装配体、工程图是同一
  ribbon 的选项卡，配合列表/图纸/标题栏/剖视/局部/注释/BOM 是同一左侧托盘的面板；`assembly`/
  `drawing` 的独立 `register.ts`、`ribbon.ts`、`tray.ts` 已删除，功能模块仍在
  `domains/assembly`、`domains/drawing` 下作为机械域的部件被复用。
- **文案**：切换器、文件信息域行与回退提示不再显示所参照的商业软件名；`domain.reference.*`
  已从两个 i18n 目录移除，`DomainProfile.referenceKey` 删除。输入别名（如 `solidworks`）仍只作
  `DOMAIN` 的隐藏别名，不显示、不写入。
- **契约**：`test/fixtures/solidworks-2024-mechanical.json` 更名为
  `test/fixtures/mechanical-2024.json`；`assembly-domain.test.ts`/`drawing-domain.test.ts`
  改为断言机械域内的对应选项卡与托盘子集。

## 阶段 3 已落地（2026-11-25，concept）

- **布局**：`concept` 的顶部是真实菜单栏（复用 `RibbonMenuBar` 的键盘/定位/拒绝语义），
  左侧为 Large Tool Set 图标列，右侧为默认托盘；三者都是真实 flex 列，宿主按缩小后的
  `.native-input` 重新呈现。概念域的 Measurements 框是命令行之外的额外数值入口；命令行本身是应用级全局的。
- **默认托盘可见性**：`Window → Default tray` 从 pending 改为真实开关
  （`SHELL_ACTIONS.domainTray`），托盘标题行的关闭按钮走同一转换；只隐藏整列，各面板仍用
  自己的标题折叠。与概念建模的 Window → Default Tray 对应，状态是会话级 chrome 偏好，
  不写文档。
- **域切换入口**：`文件 → 应用域`（共享 `DOMAIN_PANEL`，`SHELL_ACTIONS.domainSwitcher`）与导航坞顶部的
  app 图标打开同一个居中的 switcher 模态框（选择先暂存，确定才写入；关闭/遮罩/Escape 取消）；命令行是应用级全局的，`DOMAIN` 在四个域都可用，这是 profile 内可见的切换路径。
- **结构来源**：官方 Help 的菜单/工具栏/托盘/默认单键表转录为
  `test/fixtures/sketchup-2024-concept.json`；图标全部自绘，不复制参考产品资源、截图或手册正文。
- **插槽与插件**：`domains/ui/` 定义 `menu`/`toolbar`/`tray` 三个数据槽（阶段 4 增加 `ribbon`）；
  `registerDomainUi` 注册域布局，`registerPluginUi` 以 `domain: '*'` 或具体域增量扩展。
  公开插件面是 `@yacr/plugin-api` 的 `api.ui.register`（声明式贡献、字面标签、
  `deactivate` 自动卸载）；它是 **client-local**，没有描述符行，能力表不得写成 supported。
  `plugins/ui.ts` 只保留宿主侧注册入口。
- **操作逻辑**：Space=Select、官方单键表、Shift+Z=FIT；输入框/弹窗/文本步/夹点拖拽期间让出键盘。
  Measurements 只渲染宿主真实投影的 `tool.params`；没有参数时显示真实步骤提示，**不伪造**长度/角度
  输入。
- **宿主未实现、仍显式拒绝**：`SWEEP`/`SECTIONPLANE` 等保持稳定拒绝；
  `EXTRUDE` 自 2026-11-25 起把所选闭合平面轮廓拉成新精确实体（LINE 闭环 / 闭合直线
  LWPOLYLINE / CIRCLE，+Z 或 -Z），`PRESSPULL` 自同日移动已有实体的面；二者都**不会**把
  任意 2D 线框自动识别成面。2026-11-27 起 Push/Pull 在所选**是**闭合平面轮廓时（矩形/圆等）
  先把轮廓拉成新实体——工具在起点识别这个选择并改走 `EXTRUDE` 的同一命令与事务（一次撤销），
  轮廓行保持原位；其它平面/扫描路径仍按 `extrude.not_planar` 等具名拒绝。
  2026-11-27 起 `FOLLOWME` 已接线：同时选中一条闭合直线轮廓与一条开放直线路径后按回车，把
  轮廓沿路径扫掠成闭合网格体（拐角在角平分面剪切、两端封盖、每面有 `face_sources` 身份），
  轮廓/路径保持原位，一次事务/一步撤销；圆/弧轮廓、闭合路径与反向路径按名拒绝，不是精确
  B-Rep。概念建模的推断锁定、场景/阴影/雾/照片匹配仍没有实现，不以按钮或空成功冒充。`concept` 的紧凑布局把同一批工具组折进现有抽屉
  （`MobileRibbonDrawer`），没有菜单栏/托盘的第二套实现；移动端视觉与真机 **NOT VERIFIED**。

## 阶段 4 已落地（2026-11-25，bim 初步）

- **布局**：`bim` 的 profile 是 `ribbon: true`、`surface: 'domain-ribbon'`、
  `placeholder: false`。顶部 `DomainRibbonBand` 渲染域注册的 `ribbon` 槽（保留 92px 面板带、
  溢出提示与共享 variant 弹层），不再挂载制图功能区；命令行是应用级全局的，继续渲染。**左侧** `DomainTray`
  承载属性 / 项目浏览器 / 可见性 / BIM 浏览 / 明细表 / 操作提示。
- **文件页**：第一个选项卡是带 accent 的 **文件**（BIM 的 File 页），面板内是
  `NEW/OPEN/SAVE/EXPORT/PLOT/CLOSE` 与 Options；紧随其后的单行共享面板 `domain` 是
  `应用域`（`SHELL_ACTIONS.domainSwitcher`）。文件命令是与制图 File 页、TitleBar QAT 完全相同的
  payload-free 命令（`SAVE` 恒写 `.ymodel`，其它格式走 `EXPORT`，因此没有独立的“另存为”行），
  不增加第二条派发通路。band 默认停在第一个**非 accent** 选项卡（建筑），与制图 ribbon 默认停在
  `home` 而不是 `file` 一致。
- **托盘可见性**：托盘有自己的标题行与关闭控件；`视图 → 窗口 → 显示/隐藏面板`
  （`SHELL_ACTIONS.domainTray`）与标题行按钮走同一个 store 转换。这是 chrome 偏好而非文档事实，
  与概念建模和 BIM 的托盘/用户界面开关对应；
  会话内有效，重新加载回到默认显示。
- **结构来源**：BIM 的选项卡与面板顺序转录为 `test/fixtures/revit-2024-bim.json`；只转录
  结构，不复制图标、截图或手册正文。域 ribbon 的选项卡状态是**局部表现状态**，不写
  `shell.ribbonTab`（那是制图表的状态）。
- **诚实边界**：尚未实现的 BIM 工具是 `RibbonPendingItem`（`bim.pending.kernel`/`bim.pending.mep` /
  `bim.pending.steel` / `bim.pending.precast` / `bim.pending.addins`），不是可点假按钮。`bim.pending.kernel`
  只陈述实际缺口：非矩形/独立洞口与锚定洞口、钢筋保护层、颜色方案、连接、链接、族加载/类型编辑、
  图例/独立明细表对象、按面建墙/屋顶/幕墙、复制监视/协调审查、工作共享、阶段；
  墙体/门窗/楼板/屋顶/房间/标高/轴网/立面/天花板/楼梯/坡道/独立基础/结构框架（`BEAM`/`BRACE`/`COLUMN`）/
  风管/管道/桥架/线管/区域/空间/视图标注/复制视图/地形/建筑地坪/分区/空调分区/体量/材质标记/
  颜色填充图例/族库浏览已接线
  （见 2026-12-05/06/16 节）。
  项目浏览器、族库托盘与 BIM 式明细表都有真实数据源（`cad_status` / `cad_bim_query`）。属性、可见性（图层）、
  BIM 浏览、通用编辑/标注/导入/实体/视图/管理命令是真实入口。
- **托盘位置**：BIM 界面把属性与项目浏览器停靠左侧，因此 `bim` profile 的 `traySide` 是 `left`
  （`concept` 保持概念建模的右侧）。托盘在 `.workspace__canvas` 之前渲染，`concept-tray--left`
  只翻转朝向画布的那条边，并停止为右缘导航坞预留 `--navrail-w`。**仍不声称**：没有停靠/浮动/
  拖动重排，左侧托盘也不是 BIM 的多面板独立窗口。
- **域切换入口**：`文件 → 应用域`（共享 `DOMAIN_PANEL`，`SHELL_ACTIONS.domainSwitcher`）与导航坞
  顶部的 app 图标打开同一个居中的 switcher 模态框（选择先暂存，确定才写入；关闭/遮罩/Escape 取消）。每个 profile 都把这一行放在 File，位置与文案一致；
  BIM/concept 也共用应用级全局命令行（`DOMAIN` 在四个域都可用），File 菜单是它们 profile 内的可见路径。
- **紧凑布局**：`MobileRibbonDrawer` 把 BIM 的已注册面板折入现有抽屉（无第二套 ribbon），不显示
  制图选项卡 chips；移动端视觉与真机 **NOT VERIFIED**。
- **BIM 视图**（ADR-0059）：`bim.views` 面板的 6 个真实 item（总览/平面/前/后/左/右立面）使用
  `viewPreset` 派发族 → `cad_set_view { preset }`；宿主按**活动空间**拟合，`plan` 是 2D 正交，
  其余是 3D 透视。绝对 `eye/target/up/projection/mode` 也走同一条 typed 通道（BIM UI 暂未提供
  相机对话框）。真实变化记一步 `ZOOM PREVIOUS`，空活动空间按 `view.set.empty` 拒绝。
- **未实现**：视图样板、族编辑器/类型切换、工作共享、钢筋/钢结构/预制/MEP 系统与管件仍未实现；视图/图纸树在项目浏览器中只读展示（`layouts` / 源视图投影），没有编辑或样板创建；导入家族类型在“族库”中只读展示并可选中实例。

## 阶段 4 界面复刻（2026-12-03）

在 Linux 真机（GNOME Wayland、Quadro P620、scale=1）上按 Revit 2024–2026 官方 light UI 的
**结构**重做 BIM 外框；只复制布局与交互位置，不复制图标、截图或产品资源。证据见
[`validation-bim-revit-ui-2026-12-03.md`](validation-bim-revit-ui-2026-12-03.md)。

- **选项卡顺序**：`文件 | 建筑 | 结构 | 钢铁 | 预制 | 系统 | 插入 | 注释 | 分析 | 体量和场地 |
  协作 | 视图 | 管理 | 附加模块`，与 Revit 全产品默认顺序一致；`文件` 是左侧蓝色块。
  钢铁/预制/系统/附加模块的每一行都是显式 pending（`bim.pending.steel` /
  `bim.pending.precast` / `bim.pending.mep` / `bim.pending.addins`），不是可点假按钮。
- **上下文“修改”**：有选择时在末尾追加绿色 `修改` 选项卡（`RibbonTab.contextual`，由
  `bimContextualTab` 从真实 `cad_status.selection` 生成），选择清空后自动退回第一个常驻选项卡；
  面板为选择/修改/几何图形/剪贴板，全部是既有真实命令。建筑页另保留常驻 `选择` 面板。
- **功能区样式**：`domains/bim/ribbon.css` 仅作用于 `:root[data-domain="bim"]`：30px 选项卡条、
  110px 面板带、白色活动页与 2px 顶部强调线、分栏细线、底部居中 10px 面板标题、32px 大按钮、
  16px 小按钮并恢复 visible label（制图 ribbon 仍隐藏小标签）。每个选项卡高度固定，切换不改变
  宿主采样的 CAD 分区矩形。
- **左侧停靠**：`BimDock` 渲染 Revit 式两段式停靠——上方 **属性**（类型选择器 + 真实
  `cad_status.selection` 分组行 + 类型属性 pending + 打开完整属性面板）、下方 **项目浏览器**
  （搜索框 + 视图/图纸/族/组/链接与参照/明细表树，全部来自宿主 `layouts`/`blocks`/`groups`/
  `references`；只有宿主给出精确实体 id 的组成员行可点击选择）。其余托盘面板保留在下方折叠区。
- **视图控制栏**：绘图区左下角 overlay（不占布局），顺序按 Revit：比例/详细程度（pending）→
  视觉样式（`VSCURRENT`）→ 阴影（读 `cad_display` 后 `SHADOWS ON|OFF`）→ 裁剪（pending）→
  临时隐藏/隔离/取消隔离（`HIDEOBJECTS`/`ISOLATEOBJECTS`/`UNISOLATEOBJECTS`）。未知视觉样式或
  不可读显示记录只显示具名 pending/错误句，不猜测状态。
- **状态栏**：BIM 通过 `statusBar` 槽注册 `BIM_STATUS_BAR`（左侧当前步骤/选择/视图/空间，右侧
  全屏/属性/文件信息/诊断/选项），由 `DomainStatusBar` 渲染；其它域未注册该槽，仍是制图
  `StatusBar`。插件 `api.ui.register({ statusBar })` 与域注册走同一 registry，spec 整体替换（后注册
  者胜），见 [`domain-ui-slots.md`](domain-ui-slots.md)。
- **选项栏**：BIM 通过 `optionsBar` 槽注册 `BIM_OPTIONS_BAR`（`bimContext`），由
  `BimOptionsBar` 渲染在功能区带正下方（默认）或状态栏上方（会话内右键“固定在底部”切换）。
  `修改 | <真实类别/类型>` 取自 `cad_status.selection` 的真实行，属性按钮走
  `SHELL_ACTIONS.properties`；活动工具显示 `cad_status.tool.key` 的真实名称并提供真实
  `CANCEL`；活动工具若由宿主投影了 `cad_status.tool.params`，在工具名之后、右侧动作之前
  复用 `toolParameterViews` / 共享 `ParameterControls` 渲染真实参数控件，步进与切换走
  `stepToolParameter` / `toggleToolParameter` 真实通道（无参数投影的工具不显示控件；参数多时
  单行横向滚动）；无选中且无工具时保持固定高度的空栏，不伪造选项。尚未实现工具级其它对话框
  与“固定在底部”的持久化；位置不写文档、不落盘；紧凑布局不渲染。见
  [`domain-ui-slots.md`](domain-ui-slots.md)。
- **未变**：域切换仍走 `cad_set_application_domain`；命令派发仍只有 `runItem` 一条通路；没有
  停靠/浮动/拖动重排。

## BIM 建筑模块与命名视图（2026-12-05）

- **建筑命令**：`WALL`（选中一条 LINE 作基线 + 声明默认 0.2×3.0，或 typed
  `WALL <x1> <y1> <x2> <y2> <thickness> <height> [name]`）经注入的 exact-solid modeler
  生成真实 `AcDb3dSolid`，并在**同一 revision / 同一撤销步**写入 `bim` 块（category `wall`）；
  无 modeler 的载体按 `unsupported-runtime: solid-modeler` 拒绝且不写任何行。
  `LEVEL` 在会话 `ELEV`（或 typed 高度）创建命名水平基准，`GRIDLINE` 读选中 LINE（或 typed
  端点）创建命名轴网线，`ROOM` 把选中闭合边界写成命名房间 + 面积/周长标签。四者都是 Work-only，
  ribbon 的建筑/房间/基准面板已接线。
- **BIM 侧表写路径**：`cad_db::DrawingDatabase::apply_entity_changes_with_bim` 把实体批次与
  `bim` 块合成一次 revision；`cad_history` 只接受**配对**的实体+BIM 混合同一步（BIM id 必须在
  同一 record 的实体补丁中且两侧存在性一致），undo/redo 通过同一 combined replay 恢复两侧。
  未配对的混合步仍按名拒绝（一条撤销不会跨两个 revision）。
- **命名视图**：`ELEVATION <name> <FRONT|BACK|LEFT|RIGHT|TOP>` 按模型 bounds 构造正交相机并写入
  既有 `tables/views.json`（不移动当前视口）；`TOP` 是 2D 平面，其余是 3D 观察相机。
  `cad_status.views` 投影 `NamedViewTable`，项目浏览器 **视图** 分组列出命名视图，点击派发
  `VIEW RESTORE <name>`。视图控制栏的比例/详细程度/裁剪仍是 pending。
- **仍未实现**：钢筋与钢结构连接/制作图元、预制、MEP 管件/设备/区域/系统检查、族加载/类型编辑、
  视图样板、图例/明细表模型；这些行保持显式 pending。楼梯/坡道/独立基础、结构框架
  （`BEAM`/`BRACE`/`COLUMN`）、风管/管道/桥架/线管、区域/空间已有真实命令（见 2026-12-05/06/16 节）。
  Windows/macOS/Android/Web 的运行时 **NOT VERIFIED**。

## 阶段 5 已落地（2026-11-25，mechanical 初步）

- **布局**：`mechanical` 的 profile 是 `ribbon: true`、`surface: 'domain-ribbon'`、
  `placeholder: false`、`traySide: 'left'`。顶部 `DomainRibbonBand`
  渲染域注册的 `ribbon` 槽；左侧 `DomainTray` 承载 FeatureManager / PropertyManager /
  ConfigurationManager（配置列表/激活/创建/重命名/删除；配置表修改随文档保存但不进撤销）/ 操作提示。命令行是应用级全局的，继续渲染；数值入口另有状态栏的工具参数控件
  （`status.tool.params`），对应参考软件的 PropertyManager 数值字段，不是第二套输入框。
- **结构**：该产品的 CommandManager 是**上下文相关**的，而本构建没有文档类型模型，因此
  `domains/mechanical/ribbon.ts` 固定一个**初步子集**（文件 / 特征 / 草图 / 装配体 / 工程图 /
  评估 / 视图 / 选项），由 `test/fixtures/mechanical-2024.json` 锁定；它**不是**整个
  参考产品的完整转录，也不复制图标/截图/手册正文。第一个选项卡是带 accent 的 **文件**，默认
  打开的却是**特征**（零件默认页），面板内含
  `NEW/OPEN/SAVE/EXPORT/PLOT/CLOSE`、Options 与共享 `domain` 面板（应用域切换器）。
- **真实命令**：草图（LINE/RECTANG/CIRCLE/ARC/POLYGON/ELLIPSE/SPLINE/PLINE/XLINE、TRIM/EXTEND/
  OFFSET/MIRROR/MOVE/ROTATE/SCALE/COPY/ERASE）、特征（EXTRUDE、SUBTRACT/UNION/INTERSECT、
  PRESSPULL、CHAMFEREDGE、ARRAYRECT/ARRAYPOLAR、HATCH）、工程图注释（DIMLINEAR/DIMALIGNED/
  DIMRADIUS、TEXT/MTEXT、QLEADER、VPORTS）、评估（MASSPROP、DIST/AREA/MEASUREGEOM）、视图
  （标准视图、VSCURRENT、PROJECTION、GRID、ORBIT/PAN/ZOOM/FIT/VIEWBACK/SWITCH2D3D）、选项
  （Options/Parameters/Properties/File info、LAYER、DIMSTYLE、STATUS/AUDIT/PURGE）全部走
  `runItem` → 共享准入；不新增派发通路。
- **原子读取 API**：新增 `cad_mechanical_tree`（`kind: "mechanicalTree"`，无参数）host read。
  `cad-host` 的投影只读 `tables/features.json` 与 `Body3d` 行，不评估特征、不重算网格、不复制
  B-rep；特征行状态固定为 `schema_only`（P2 只有 schema，`evaluate_feature` 仍是
  `rel.not_implemented`），实体行报 `ready`/`unavailable` 与拓扑 token。结果按 1024 行截断并显式
  返回 `total`/`truncated`；无 seam 的载体按 `unsupported-runtime: mechanicalTree` 具名拒绝。
- **诚实边界**：旋转/扫描/放样、圆角边、基准面/轴、草图智能尺寸、爆炸视图与工程图视图都已接线为
  真实命令；机械 ribbon 的 `RibbonPendingItem` 只剩 `mechanical.pierce`（二维约束求解器已落地，
  仅穿透约束未实现）与 `mechanical.new_part`（装配/配合已落地，组件是块引用、无独立零件文件）。
  孔/肋/拔模、曲面特征与相切/同轴配合等尚无内核或未提供入口，不得说成完成。ConfigurationManager 已接线为真实面板（读
   `cad_param_list` 的 `configurations`，点行经 `-PARAMETERS CONFIG [<name>]` 切换；
  `-PARAMETERS CONFIGNEW <name> [PARENT <parent>]` / `CONFIGRENAME` / `CONFIGDELETE` 创建、
  重命名、删除配置表行，配置表修改随文档保存但**不进撤销**；删除活动配置或仍有子配置的父配置按
  `param.config_active` / `param.config_has_children` 具名拒绝）。文档材质表与面涂刷是真实能力（外观管理器读 `cad_materials`；ribbon 的材质/外观
  按钮走 `MATERIALS`），但 per-part 外观树/任务窗没有建模。3D 镜像不是
  pending：ribbon 的“镜像”走真实 `MIRROR`，把选中的实体（含 `Body3d`）关于两个轴点
  定义的竖直平面反射成新副本（`cad-app` 的 `mirror_entities` 契约测试覆盖）。`MASSPROP` 既测闭合
  平面区域（面积/周长/包围盒/形心/2D 惯性矩；区域无体积/质量/密度/3D 惯性矩），也对精确
  `Body3d{Solid,Exact}` 经注入模型器同步报告体积/表面积/形心/3D 惯性张量（密度 1.0、精度为
  请求估计而非已证明界、显示网格不参与）；`Add`/`Subtract` 区域组合与 `.mpr` 输出仍未建模。

### 2026-11-28：机械设计外壳补强

- **菜单栏**：`domains/mechanical/menu.ts` 注册 `menu` 槽（文件 / 编辑 / 视图 / 插入 / 工具 /
  窗口 / 帮助），`DomainRibbon` 在 `domain-ribbon` profile 也注册 `menu` 时先渲染共享
  `RibbonMenuBar`、再渲染 CommandManager 带；同一 `runItem` 准入，不新增派发通路。fixture
  新增 `menuOrder`/`menus` 锁定菜单顺序。
- **单管理器托盘**：`DomainTray` 对 `mechanical` 渲染管理器标签
  （FeatureManager / PropertyManager / ConfigurationManager）而非多个可折叠 section；同一时间
  只显示一个 body，操作提示固定在底部。FeatureManager 树新增文档根节点、特征/实体分组标题与
  逐行图标，宿主 `total/truncated` 仍如实显示。
- **图形区视图工具栏**：`MechanicalHeadsUpToolbar` 悬浮在画布顶部，按钮全部是真实 token
  （`VSCURRENT`、`SECTIONPLANE`、`FIT`、`VIEWBACK`、`ORBIT`、`PAN`、`ZOOMIN`、`ZOOMOUT` 与
  typed 等轴测标准视图），禁用规则与 ribbon 相同。mechanical profile 下隐藏右侧
  图标栏，只保留一个小型域切换器；命令仍可从菜单/功能区/视图工具栏到达。
- **预览重渲染修复**：新增 `domains/ui/use-domain.ts`，`DomainRibbon` 与 `Workspace` 通过
  `useRenderedDomain` 订阅域 store。此前无文档时切换 preview 只改 `<html data-domain>` 与
  切换器，ribbon/托盘要等下一次宿主 status 轮询才更新。
- **二维草图约束求解器（P0/P1 首片）**：新增共享层 crate `cad-constraint`（纯 Rust、无 DB/GPU/
  IO）与 `GEOMCONSTRAINT <kind>` 命令。支持 LINE 端点上的重合/水平/竖直/平行/垂直/等长与
  driving length；用有限差分 Gauss-Newton/Levenberg-Marquardt 投影，报告残余、rank 与剩余 DOF，
  冲突时拒绝且不写库。`cad-app` 在 `SessionState` 保存本次会话的关系集合并 **每次重解全部关系**，
  几何写回是一事务/一 revision/一步撤销；New/Open/Close 清空会话。关系集随 `.ymodel` 写入
  **`tables/constraints.json`（minor 33）**：保存时由 `snapshot_document` 写入，打开时
  `install_snapshot` 解码、重解并装回 `SessionState`；坏行/孤儿/冲突按
  `constraint.table`/`constraint.orphan`/`constraint.conflict_on_load` 拒绝打开。删除受约束
  LINE 时关系随几何一起丢弃，不会写出孤儿行；撤销/重做删除只恢复几何，不恢复关系。`cad_status.constraintGlyphs` 由宿主
  用 viewport camera 投影为归一化锚点，机械视图渲染 H/V/=/∥/⊥/● 徽标，`length`/`radius`/`diameter` 行渲染保存的
  数值（`9`/`R2`/`⌀4`），`angular` 行渲染角度。FeatureManager 的 `cad_mechanical_tree` 在模型空间 `LINE`/`CIRCLE`/`ARC` 集合上投影一个“草图1”
  节点（`members` 为线段 id，`parameters` 为关系数），点选即选择这些线。圆弧/圆/样条/块成员及
  `DC*`/`AUTOCONSTRAIN`/`CONSTRAINTBAR`/`CONSTRAINTSETTINGS` 仍按名拒绝。DXF/DWG 导入的
  显式 `Distance`/`Angle`/`RadiusDiameter` 节点映射到同一张表（其它节点具名报告），
  导入后重解并写回几何；DXF/DWG 约束可反向写出并做 export→import 相等。`cad-constraint` 11 项 + `cad-app` 5 项 + 往返 6 项 +
  `app-web` 3 项持久化/状态契约；验收截图 `mechanical-constraint-sketch.png` 是 **重新打开** 带
  `tables/constraints.json` 的归档后，由持久化关系重新投影的矩形 + 约束徽标 + 驱动长度数值；
  FeatureManager 同时显示“草图1”节点与线/关系计数。
- **机械设计视图立方体**：mechanical profile 用带 `FRONT/RIGHT/TOP` 等标签的立方体替换
  球体；六面按同一相机 basis 投影、背面剔除、屏幕空间直立标签，点击面走标准视图，
  拖动仍走现有 orbit。其它 profile 保留球体。`viewcube-canvas` 新增立方体投影/拾取/绘制契约；
  `mechanical-*.png` 验收截图已更新。mechanical 的 ball token 单独覆盖为浅色，避免浅色 chrome
  下深色面/深色字。
- **真实三维零件验收**：新增 `test/fixtures/mechanical-box.ymodel`（一个由真实
  `HostController` + `solidcore` 生成、`ZipDocumentStore` 编码的 80×60×40 实体箱体）。
  acceptance 用 `--open` 打开它、`--view isometric` 进入等轴测，FeatureManager 显示“实体 1 /
  实体 #1”，画布显示真实三维实体；背景通过用户 `backgroundModel` 设置为中等蓝灰
  (`#8ea3b8`)，低于 `background_is_light` 的 0.5 阈值，避免浅色背景把高光面反相成黑色。
- **拉伸切除（EXTRUDECUT，首版）**：新增真实 `EXTRUDECUT` 命令与 ribbon“拉伸切除”。当前选择同时
  提供一个闭合平面轮廓（LINE 链 / 闭合直线 LWPOLYLINE / 单独 CIRCLE）和一个精确实体；命令把轮廓按
  through-all 方向/距离挤出成精确 cutter，再用 `Boolean::Subtract` 从目标体减去，原地替换（一
  revision / 一步撤销）。方向/距离由目标体 display bounds 与轮廓平面算出，没有 depth 字段；
  多目标/非精确实体按 `extrudecut.*` 拒绝，轮廓本身的验证沿用 `extrude.*` 具名拒绝。`tests/drawing/extrude_profile.rs`
  的 fake modeler 锁定 profile/目标拆分、ExtrudeProfile→Subtract 顺序与 through-all 参数；
  `cad-cli-tools/tests/solid_extrude_cut.rs` 用真实 `solidcore` 钻穿一个 80×60×40 箱体并验证
  undo 恢复；`mechanical-cutbox.ymodel` + `mechanical-extrude-cut.png` 为验收产物。
- **抽壳特性（首版）**：新增真实 `SHELLBOX` 命令与 ribbon“抽壳”（通用 `SHELL` 仍是具名拒绝）。`solidcore` 没有通用 shell
  操作（capability `shell: false`），所以命令只对**轴对齐长方体**（6 个平面、每轴 2 面、无
  placement）组合内核已支持的 **box primitive + exact Boolean::Subtract**：按最小边长 10% 生成
  壁厚，并在选中的平面（无面选择时默认顶面）开口，原地替换为新的精确 `Body3d`（一 revision / 一步撤销）。其它形状按
  `shell.requires_axis_aligned_box` 具名拒绝；参数化壁厚和多面同时移除仍需 PropertyManager
  字段，当前一次只移除一个选中平面（或默认顶面）。`cad-app` 的 `tests/drawing/shell.rs` 用 fake modeler 锁定 primitive 尺寸、
  subtract 谓词、原地 revision、空选择拒绝和选中 +X 面的开口方向；`mechanical-shell.ymodel` / `mechanical-shell-side.ymodel` 是真实
  `SolidCoreModeler` 生成的开顶/开侧壳体，`mechanical-shell.png` /
  `mechanical-shell-side.png` 为验收截图。
- **镜像特性**：ribbon 的“镜像”从 pending 改为真实 `MIRROR`；新增
  `crates/cad-app/src/tests/drawing/solids.rs` 契约，证明选中的 `Body3d` 关于竖直平面反射后
  新增一个副本、保留精确 B-rep 且落在反射侧。纯三维 `MIRROR3D X|Y|Z` / `ROTATE3D X|Y|Z <deg>`
  选择器已接线为真实命令（世界平面镜像复制并保留源对象；绕经原点的世界轴旋转；均一次事务/
  一步撤销），无三点自定义平面/交互轴拾取。
- **验收截图**：`scripts/ui-golden.cjs --open <fixture>` 在真实 wasm 会话打开文档后按四个 profile
  截图（不比对/不改基线）。本轮 1600×1000 软件 Chromium 结果见 `docs/handoff-archive/2026-11.md`
  对应条目；它只是布局/DOM 证据，不是 GPU、像素或真机验收。

## 后续阶段

- 把 `scripts/ui-golden.cjs` 接入 CI（需要固定 Chromium + 字体包，当前 build 需要网络）。
  `bim.png` / `concept.png` 基线早于已接线的 BIM/concept 界面，需重新生成（本轮 **NOT RUN**）。
- 移动端 concept 抽屉目前只折入工具组；后续再把 `menu` 槽（文件/编辑/相机等）作为抽屉头部入口，
  不新增第二套 UI。
- `ui.theme.<domain>` 每域主题设置；渲染器画布背景按域预设（当前 `theme` 仍只管 dark/light）。
- `ui.register` 已发布（client-local，无描述符行）。后续：插件自定义托盘 body（当前只有
  `pending`）、插件自带的 locale 切换（当前注册时固定字面文本）、以及移动端 concept 抽屉读取
  `uiLayoutFor` 而不是直接读 `CONCEPT_TOOLBAR`。
- `LINE`/`RECTANG`/`CIRCLE`/`MOVE`/`ROTATE`/`SCALE`/`OFFSET` 的长度/角度/比例/距离参数已接线；
  推断/吸附锁定与推拉/跟随是更大的内核工作，需要先做内核 spike。
- 其余参考面板（参数化、数据/链接、CAD 标准、动作录制器、自定义、发送、第三方应用）
  仍无对应命令实现，继续显式 pending；后续按 rewrite 指令逐条落地后再接线。
- `mechanical` 的后续：特征求值
  （ADR-0043 P2 仍只有 schema）、装配体更多配合/面边轴选择、关联/更新式工程图视图、per-part 外观树/任务窗；
  这些在实现前保持 pending，
  不得用 `cad_mechanical_tree` 的 `schema_only` 行冒充几何。文档材质表、面涂刷与 `MATERIALS`
  报告已是真实能力，不在 pending 之列。

## 验证命令

```bash
cargo test -p cad-domain -p cad-db -p cad-app -p cad-ui-core --lib --locked
cargo test -p cad-host mechanical --locked
cargo test -p cad-desktop-shell --test wire_goldens the_registered_command_set_equals_the_pre_migration_set --locked
cargo check -p app-web --target wasm32-unknown-unknown --locked
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && node --test test/bim-domain.test.ts test/concept-domain.test.ts test/mechanical-domain.test.ts)
python3 scripts/check-i18n.py && python3 scripts/check-file-size.py
```

全量门禁与真机/真实 GPU/截图对比：**NOT RUN**。
