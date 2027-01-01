# 命令行与快捷键参考

> **范围说明（2026-10-27 更正，取代原「历史文档」横幅）**：旧 UI crate 与 `yacr-linux` 已随
> 早期桌面 UI 退役删除（部分旧脚本改为非零 NOT IMPLEMENTED）。本文 §1–§5 **描述当前 React/Tauri 宿主**；
> 唯一保留的旧宿主内容都已**就地标注为「旧宿主时期（已退役）」**（§3 的键位历史段），不得当作现状。
> 当前架构与构建见 `docs/architecture.md`、`docs/react-linux-app.md`、`docs/build.md`、
> [ADR 0010](adr/0010-react-linux-host.md)。
>
> **证据上限**：本文的命令名/别名有 `scripts/check-command-docs.py`（对照
> `docs/autocad-2026-command-coverage.md`）的机器自检；**行为语义与
> 键位仍只有源码/契约证据**，没有真实窗口、真实按键或像素验收。

本文件是本程序（命令行 + 固定键位 + 绘制/编辑工具）的**单一诚实参考**。证据以**源码契约 + 单测**
为主；历史轮次的离屏/软件 Vulkan（lavapipe）证据**不代表**真实 GPU、真实窗口或真实设备；逐轮记录见
`docs/handoff-archive/`；未完成项与支持的硬件/平台结论见 `docs/compatibility.md`。

术语（**2026-10-27 更正**）：**canonical 选择子**是 `crates/cad-ui-core/src/session/commands.rs` 的
`COMMAND_TABLE`（每个都对应一个 `CommandId`）**加上**交互专用的测量/缩放步进选择子
（`DIST`/`MEASUREPOLYLINE`/`MEASUREANGLE`/`AREA`/`ID`、`ZOOMIN`/`ZOOMOUT`——它们**没有** `CommandId`）；
**别名**只来自同一文件的 `COMMAND_ALIASES`，作用仅是把输入**归一化**，不改变行为。命令行解析/补全/分发
在 `cad-ui-core`，所有宿主共享。（旧版本此处指向已删除的旧 UI crate `command_completion.rs::SELECTORS`。）

---

## 1. 命令行行为

- **前缀匹配**：输入按空白折叠并转大写后，先尝试**精确**匹配 canonical 选择子 / 别名
  （当前无门控，见下）；否则做**前缀**匹配。
  - **唯一前缀** → Enter 执行该命令。
  - **歧义前缀**（匹配多个）→ 命令行**保持打开**并给出候选（不猜测、不执行）。
  - **空 Enter**：**不执行任何命令**（`admitCommandText('')` 返回 `empty`，chrome 不回退到“重复上一条”）；
    要重跑旧命令请用 `↑` 从历史取回整行。（旧文档的“重复上一条成功分发的命令”是 **旧宿主时期**行为。）
  - **无法识别的名字**：chrome 侧就按 `command.unsupported` 拒绝（`isSupportedCommand` 为假，
    不转发给路由器）；若名字绕过 chrome 直达路由器，返回稳定字符串 `unsupported CAD command: <name>`。
    **`command.unknown` 这个 i18n 键没有消费方**（只剩在目录里）——旧文档“未知 → `command.unknown`、
    已识别未实现 → `command.unsupported`”的两分法**不是现状**。
- **补全候选**（`apps/desktop-ui/src/components/CommandLine.tsx` + `commands.ts::filterCommandSuggestions`；
  旧文档指向的命令栏组件已随早期桌面 UI 删除）：
  - 候选来源是 **`COMMAND_CATALOG`（显示目录）+ 宿主别名表**（`cad_command_aliases`），
    **不是**全部 120 个选择子；上限 **8** 条；排序 = 前缀命中 → 别名前缀 → 中缀命中 → 历史使用频次 →
    字母序（**不去重**，也**不是**纯字典序）。
  - 输入变化即时计算候选；候选只**填充**文本，**从不执行**命令。
  - `Tab`：**仅当有高亮行**时把命令行替换成该名字（**没有**“无高亮则第一项”的回退）。
  - `↑` / `↓`：候选列表打开时移动高亮；否则翻**命令历史**。
  - `Return`：无参数且存在高亮行时按该名字执行；**带参数**（如 `ZOOM 2`）时保留整行提交，
    不会被裸名字替换。
  - `Space`：**没有**特殊行为（旧文档的“填充选择器”不存在）。
  - `Esc`：关闭候选/交还焦点（IME 组合期间交给输入法）。
- **门控（2026-10-27 更正）**：当前**没有**门控。短别名（`L`、`C`、`M`、`CO`…）**始终可用**：
  `canonical_command_name` 无条件解析 `COMMAND_ALIASES`，没有任何生产代码读取
  `interaction.keyboardShortcuts`（该键只剩在 `crates/cad-app/src/viewer_config/tests.rs` 的测试夹具里）。
  旧文档「关闭时短别名保持未知」是 **旧宿主时期**的配置语义，不是现状。
- 命令行**不是** payload 解析器：坐标、路径、CAD 脚本、payload 一律不从这里转发给文档命令。

---

## 2. 命令表（只列**有行为注解**的选择子）

> **完整清单不在这里**：穷尽的 **195 个 `COMMAND_TABLE` 选择子**（含源码位置与契约断言）见
> `docs/autocad-2026-command-coverage.md` 的「词表总量」；本节只保留**有行为注解**的行。
> 选择子与别名的**唯一权威**是 `crates/cad-ui-core/src/session/commands.rs`
> （`COMMAND_TABLE` **196** / `MEASUREMENT_SELECTORS` **5** / `ZOOM_STEP_SELECTORS` **2** /
> `ARGUMENT_SELECTORS` **44** / `COMMAND_ALIASES` **67**）。
> 本表的 **canonical 列**只出现**被准入的名字**，**别名列**只出现 `COMMAND_ALIASES` 里的真实行；
> 键位、面板与 IPC 能力见 §2a，**不混进命令表**。

canonical 选择子（`work-only` 表示仅在工作模式可用，Viewer 模式由命令层显式拒绝）：

| canonical | 类别 | work-only | 别名 / 同义词 |
|---|---|---|---|
| `LINE` | 绘制 | 是 | `L` |
| `CIRCLE` | 绘制（圆心 + 半径点） | 是 | `C` |
| `CIRCLE 2P` | 绘制（**直径两端点** → 圆心/半径；`circle2p.degenerate` 拒绝重合点） | 是 | — |
| `CIRCLE 3P` | 绘制（**三点圆周** → 复用 `arc_parameters` 的外接圆；共线/重合按名拒绝） | 是 | — |
| `CIRCLE D` | 绘制（**圆心 + 直径距离点**：拾取距离是直径，半径为其一半） | 是 | — |
| `ARC` | 绘制（三点弧） | 是 | `A` |
| `XLINE` | 绘制（构造线，两点；**有界**：生成的是一条按模型包围盒/默认 1000 盒裁剪的**有限线段**，type-key `AcDbXline`；不是无限几何；一条事务/一步撤销） | 是 | `XL` |
| `RAY` | 绘制（射线，两点；**有界**：从起点到模型包围盒/默认盒方向上的**有限线段**，type-key `AcDbRay`；不是无限几何；一条事务/一步撤销） | 是 | — |
| `INSERT` | 块参照创建（**点-后-名**：先拾取插入点，再输入**本图已有块**的名称；`T(插入点)·T(−块基点)`，type-key `AcDbBlockReference`；**无块表写入**、无比例/旋转/属性；一条事务/一步撤销） | 是 | `I` |
| `BLOCK` | 块定义创建（**选择 → 基点 → 名称**：选中对象写入新块定义并移入 `SpaceId::Block`，几何**逐位保留**、只改空间；元数据存基点；参照为 identity `T(基点)·T(−基点)`，后续 `INSERT` 仍按 `T(I)·T(−基点)` 映射；一条事务/一步撤销，块级 undo 补丁） | 是 | `B` |
| `PASTEBLOCK` | 剪贴板 → 块（单点插入点；自动命名 `PasteBlockN`，成员为剪贴板条目的新 id 克隆、保持原坐标与显示属性；块基点 = `clipboard_base` 或世界原点；参照 `T(插入点)·T(−基点)`；一条事务/一步撤销；剪贴板不清空，成功后选中新参照） | 是 | — |
| `MOVE` | 编辑 | 是 | `M` |
| `COPY` | 编辑 | 是 | `CO`、`CP` |
| `ERASE` | 编辑 | 是 | `E` |
| `TRIM` | 编辑 | 是 | `TR` |
| `EXTEND` | 编辑 | 是 | `EX` |
| `BREAK` | 编辑（两点打断：**第一次拾取实体同时是第一断点**，第二点确定移除区间；支持 LINE/ARC/CIRCLE/SPLINE，CIRCLE 变 ARC；**Polyline 按名拒绝**；源实体保留为第一段，第二段新 id，一条事务/一步撤销） | 是 | `BR` |
| `DIVIDE` | 编辑（选择式：恰好 1 条 LINE/ARC/CIRCLE 或**直线段**折线，按**等弧长**放置 POINT 标记；开放曲线 N−1 个、闭合曲线 N 个（含起始参数）；`divideSegments` 2–1024；源保留，一条事务/一步撤销） | 是 | `DIV` |
| `LENGTHEN` | 编辑（选择式：恰好 1 条 LINE/ARC，按 `lengthenMode` Delta/Percent/Total 与 `lengthenValue` 改**末端**长度；一条事务/一步撤销，实体 id/图层/空间/draw order 保留） | 是 | `LEN` |
| `ROTATE` | 编辑 | 是 | `RO` |
| `SCALE` | 编辑 | 是 | `SC` |
| `MIRROR` | 编辑（保留原件） | 是 | `MI` |
| `FLIP` | 编辑（SketchUp Flip Along：`FLIP X\|Y\|Z` / `RED\|GREEN\|BLUE` 绕选择包围盒中心垂直于该轴的平面**原地**反射；源删除 + 镜像副本，一条事务/一步撤销；副本为新 entity id） | 是 | — |
| `GUIDE` | 构造参考线管理（裸/`LIST` 只读报告；`CLEAR` 一次整表清空、`DELETE <n>` 单条删除、`POINT <x> <y> <z>` 点标记；写入一步撤销，Viewer 拒绝） | 是 | — |
| `OFFSET` | 编辑（LINE / CIRCLE / **ARC** / **LWPOLYLINE**：直线段与**含弧段**；`Ellipse` 按名拒绝） | 是 | `O` |
| `MATCHPROP` | 编辑（**选择式**特性匹配：首个选中实体为源，其余为目标；转移 `layer`/`color`/`linetype`/`lineweight`/`transparency` 五项） | 是 | `MA` |
| `JOIN` | 编辑（合并选择为**一个**实体：共线 `LINE` 或同心相续 `ARC`；一条事务、一步撤销，仅这两种几何） | 是 | — |
| `FILLET POLYLINE` | 编辑（AutoCAD 的 **Polyline 模式**，独立选择子：**恰好 1 个**选中实体，每个**内顶点**用会话参数 `filletRadius` 换成两切点 + 一段圆弧；实体**原地重写**、一条事务/一步撤销；两线 `FILLET` 不变） | 是 | — |
| `CHAMFER POLYLINE` | 编辑（同上选择式：`chamferDistanceA` 量在**入边**、`chamferDistanceB` 量在**出边**——**我们的规则**，不是 AutoCAD 提示顺序的复刻） | 是 | — |
| `HATCHPOINT` | 绘制（**本项目选择子**：按内部点填充。在可见的**整实体闭合** `Circle` / 完整 `Ellipse` / 闭合 `Polyline` **以及 `LINE`/`ARC` 边链**中取**最小包含边界**，嵌套环作岛屿；`LINE`/`ARC` 用平面半边面行走、弧存**精确 bulge**；**不**使用当前选择、只认 `+Z` 同标高、只支持模型空间；填充参数与 `HATCH` 完全相同） | 是 | — |
| `TABLEDIT` | 编辑（`TABLEDIT <row> <col> [text]`、`MERGE`/`UNMERGE`/`STYLE`/`FORMAT`（含 `DATATYPE`/`UNIT`/`FMT`）与 `LOCK\|UNLOCK <row> <col> [CONTENT\|FORMAT\|ALL]`；内容锁/格式锁保护，UNLOCK 保留只读/关联；行列增删；一条事务/一步撤销） | 是 | — |
| `MATCHCELL` | 编辑（`MATCHCELL <src_r> <src_c> <dst_r> <dst_c> …` 复制源单元格格式（含数据格式/边距/颜色/填充），**不复制 state**；目标格式锁/只读拒绝；一条事务/一步撤销） | 是 | — |
| `HATCHEDIT` | 填充编辑（样式/图案/原点/颜色/透明度/图层/绘制顺序/边界增删/分离；`ASSOCIATE`/`DISASSOCIATE` 真实（仅记录、不自动重建）；裸命令打开 Hatch Edit 对话框；一条事务/一步撤销） | 是 | — |
| `EATTEDIT` | 块属性编辑（多选 INSERT 的值 + Text Options（样式/对正/字高/旋转/宽度/倾斜/换行/注释性）+ Properties（图层/颜色/线型/线宽）；`locked_position` 只锁位置；裸命令打开 Enhanced Attribute Editor；一条事务/一步撤销） | 是 | — |
| `REVCLOUD` | 绘制（**对象模式 v1**：恰好 1 条选中的**闭合直线段** LWPOLYLINE，把每条边换成一段向外弧（bulge 幅度 0.5）；无矩形/多边形绘制、无 Arc length、无拾取；实体原地重写、一条事务/一步撤销） | 是 | — |
| `WIPEOUT` | 绘制（**多边形遮罩 v1**：依次拾取边界点，**≥3 点**后回车结束 → 一个 `SemanticGeometry::Mask`（type-key `AcDbWipeout`、`inverted: false`、隐式闭合环不重复首点）；拒绝非有限点/非 `+Z` 共面/重复相邻点/零面积；`Frames ON/OFF/DISPLAY` 真实（ON=填充+边框且出图；OFF=仅填充；DISPLAY=显示边框但出图不画）、**无** `FRAME` 覆盖、**无** `Polyline`/`Erase Polyline`、**不检查**自交、不能拾取已有遮罩） | 是 | — |
| `POLYGON CIRCUMSCRIBED` | 绘制（`POLYGON` 的 **外切于圆**（`C`）构造，独立**多词**选择子、非别名：第二点落在**内切（相切）圆**上，拾取方向为**第一条边中点**，顶点半径 `R = r / cos(π/n)`，边心距恒为 `r`；n 取会话 `POLYSIDES`（3–1024）；闭合 `n` 顶点 LWPOLYLINE、零 bulge、逆时针、`+Z`；拒绝非有限点/零半径/非共面/边数越界；无 Edge、无数字半径定向 | 是 | — |
| `SCALETEXT` | 编辑（选择式：一个或多个 `TEXT`/`MTEXT`，按 `scaleTextFactor`（有限 **> 0**）缩放字高；MTEXT 的 `wrap_width` 同步缩放；`1.0` 为 no-op 并按名拒绝；一条事务/一步撤销，位置/旋转/对齐/样式保留） | 是 | — |
| `LAYOFF` | 图层（关闭选择所在图层，当前层除外；会话覆盖，不写 DWG、不升 revision） | 否 | — |
| `LAYERP` | 图层（恢复**上一次**覆盖状态；有界 16 步快照环，仅真实改动前压栈；会话内，不持久化） | 否 | — |
| `LAYISO` | 图层（隐藏选择**不在**的图层 + 当前层保留；会话覆盖，不写 DWG、不升 revision） | 否 | — |
| `RESTORELAYERS` | 图层（清空**全部**会话覆盖 = AutoCAD 的 LAYON/LAYUNISO 之意） | 否 | `LAYON`、`LAYUNISO` |
| `AREA OBJECT` | 测量（对当前选择的一个闭合实体求精确面积：圆 πr² / 完整椭圆 π·a·b / 闭合折线 bulge 解析面积；选择式，非交互拾取） | 是 | — |
| `COPYCLIP` | 剪贴板捕获（**只读**，无事务；**不记基点**） | 否 | — |
| `CUTCLIP` | 剪贴板剪切（捕获 + 一次事务删除；**不记基点**） | 是 | — |
| `COPYBASE` | 剪贴板捕获 **+ 基点**（选一个基点；只读、开 0 事务，Viewer 亦可用） | 否 | — |
| `CUTBASE` | 剪切 **+ 基点**（先删除成功、再提交剪贴板与基点；work-only） | 是 | — |
| `PASTECLIP` | 粘贴到**插入点**：平移 `插入点 − 基点`（无基点时基点为世界原点；与 COPY 同一个 `cad_db` 变换） | 是 | — |
| `PASTEORIG` | 粘贴到**原坐标**（忽略基点；等价改动前的 `PASTECLIP`） | 是 | — |
| `MEASURE` | 绘制（**官方 `MEASURE` 语义**：`MEASURE <interval>` 在当前选择的一条曲线上按固定**弧长**间距放 `POINT`；开放曲线不在端点之外放点、余量如实保留，环形目标含起点 mark；裸命令为 `measure.needs_interval`；`MEASURE B …`/`MEASURE BLOCK …` 不在文法内，块放置走 `DIVIDE` 的块选项；一条事务/一步撤销。测量入口是 `DIST`） | 是 | — |
| `DIST` | 测量：2 点距离 + 角度 + Δx/Δy/Δz；`DIST GUIDE` 在两点后写一条持久构造参考线 | 是 | — |
| `MEASUREANGLE` | 测量：3 点顶点角（纸空间显式拒绝） | 是 | — |
| `AREA` | 测量：**用户选点**闭合多边形面积（自交/非共面/少于 3 点拒绝） | 是 | — |
| `MEASUREPOLYLINE` | 测量：N 点开放链长度（需 `CONFIRM` 收尾） | 是 | — |
| `ID` | 测量（点坐标查询：单点拾取 → X/Y/Z + 空间 + 捕捉来源 + 精度；**故意跳过栅格捕捉与 `ORTHO`**） | 是 | — |
| `PDMODE` | 点显示模式（参数形式 `PDMODE <n>`：0 点/1 无/2 `+`/3 `×`/4 竖线；32 圆框 / 64 方框 / 96 两者，按固定段数线段近似）——写图纸头值、刷新显示、**不可撤销** | 是 | — |
| `PDSIZE` | 点显示大小（参数形式 `PDSIZE <n>`：>0 绝对图纸尺寸 / 0 视口比例 / <0 视口高度百分比）——同上 | 是 | — |
| `UNDO` | 历史 | 是 | `U` |
| `REDO` | 历史 | 是 | — |
| `CONFIRM` | 交互（工具进行中时 `Enter` → 确认；`ENTER` 是**真实别名**） | 是 | `ENTER` |
| `CANCEL` | 交互（取消最高优先级交互；`Esc` 是**键**，不是别名） | 否 | — |
| `SELECTALL` | 选择（全选可见模型空间对象） | 否 | — |
| `SELECTSIMILAR` | 选择（**v1 仅按几何类型**：把可见模型空间中与当前选择同类型的对象**并入**选择；无 layer/颜色/线型等属性匹配；仅模型空间） | 否 | — |
| `PAN` | 导航 | 否 | `P` |
| `FIT` | 导航（缩放到范围；`ZOOM EXTENTS` 是**真实别名**） | 否 | `ZOOM EXTENTS` |
| `ZOOM` | 导航（参数形式 `ZOOM <factor>` / `ALL` / `EXTENTS` / **`WINDOW`** / **`PREVIOUS`**；裸 `ZOOM` 显式拒绝） | 否 | `Z` |
| `ZOOMIN` | 导航（固定步进放大 `1.25×`，锚定视口中心） | 否 | — |
| `ZOOMOUT` | 导航（固定步进缩小，步进为放大的倒数） | 否 | — |
| `OPEN` | 宿主 | 否 | — |
| `NEW` | 宿主 | 否 | — |
| `CLOSE` | 宿主（关闭当前图纸并回到开始页；无未保存提示/多文档） | 否 | — |
| `SAVE` | 宿主（保存为原生 `.ymodel`） | 否 | `QSAVE`、`SAVEAS` |
| `EXPORT` | 宿主（导出为其它格式；目标扩展名决定写出器。参数形式 `EXPORT <token>`（ADR-0052）：`DXF` `DWG` `STL` `OBJ` `PLY` `OFF` `COFF` `IFC` `SKP` `GLB` `GLTF`，建议该格式的名字；目标扩展名不符按 `export.format_mismatch` 拒绝） | 否 | — |
| `PLOT` | 宿主（矢量导出 SVG/PDF；`.png` 目标改为当前 CAD 画面截图；Plot Options 8 项只读真值/pending（对象线宽/透明度 true、plot styles/background false，其余 pending 带原因）、Printer/Plotter 只读（无 device/PC3）、`PDF Options...` 打开 9 项只读 PDF Options 对话框；DWF/DWFx 明确拒绝；无 CTB/STB） | 否 | `PRINT` |
| `CAPTURE` | 宿主（当前 CAD 层画面导出 PNG；需 `canPlot`/已打开图纸；同一保存对话框） | 否 | — |
| `SWITCH2D3D` | 观察（2D 俯视 ↔ 3D 透视切换；切回 2D 恢复保存的相机） | 否 | — |
| `PROJECTION` | 观察（透视/正交切换） | 否 | — |
| `MODEL` | 空间（payload-free 切到模型空间；复用 `SPACE MODEL` 的校验 + 自动取景，Model 标签页走同一命令） | 否 | — |
| `PLAN` | 观察（`PLAN`/`PLAN CURRENT|UCS` 按活动 UCS 对齐，`PLAN WORLD` 显示世界 XY；倾斜 UCS 用透视相机并报告 `plan.perspective_fallback`） | 否 | — |
| `MODE` | 模式（**需 `Mode` 载荷**：Viewer/Work；裸调用按名拒绝） | 否 | — |
| `DIAGNOSTICS` | UI（诊断 / 性能面板；文件信息是另一个面板） | 否 | — |
| `AUDIT` | 诊断（逐实体跑 `cad-db` 校验并报告诊断；**只检测、不修复**；只读） | 否 | — |
| `GRID` | 显示（**仅**栅格叠加开关，2026-10-25 起真实选择器） | 否 | `GR` |
| `SNAP` | 显示（**栅格捕捉**开关 F9；会话状态，不写库，经 `interaction.gridSnapEnabled` 持久化） | 否 | — |
| `SNAPUNIT` | 显示（参数形式 `SNAPUNIT <value>`：栅格捕捉间距 sysvar，正十进制数，经 `interaction.snapSpacing` 持久化） | 否 | — |
| `OSNAP` | 显示（对象捕捉开关） | 否 | `OS` |
| `ORTHO` | 显示（正交约束开关；会话状态，不写库，经 `interaction.orthoEnabled` 持久化） | 否 | `OR` |
| `HOVERPREVIEW` | 显示（悬停预览开关） | 否 | — |
| `LAYOUT` | 布局（参数形式：`LIST`/`NEW <name>`/`RENAME <old> <new>`/`DELETE <name>`/`SET <name>`/`COPY <source> <new-name>`；写形式走真实布局事务，`SET` 经同一 `SPACE` 会话切换；`COPY` 复制视口并克隆/重指 `AcDbViewport` 帧实体（minor 63），删除布局级联帧；`TEMPLATE` 按名拒绝） | 否（写形式自行校验 Work 模式） | — |
| `LAYOUTMERGE` | 布局（`<source> <target>`：把源布局图纸空间实体移入目标并删除源布局、级联页面设置，一条事务/一步撤销；缺失/相同按名拒绝） | 是 | — |
| `LAYOUTWIZARD` | 布局（`<name> [<paper> <width> <height>] [ARRANGE ...]`：创建布局 + Authored 纸张 + 等分格视口（含 `AcDbViewport` 帧实体）；打印设备/打印样式/标题栏按名拒绝） | 是 | — |
| `VPORTS` | 视口（`<rows> <cols>` 或对称标准配置；在活动图纸布局创建等分格视口并链接 `AcDbViewport` 帧实体（minor 63），一条事务/一步撤销；非纸空间/命名配置/非对称配置按名拒绝） | 是 | `-VPORTS` |
| `MVIEW` | 视口（矩形两角或 `POLY <x> <y> ...` 创建并链接 `AcDbViewport` 帧；`LOCK\|UNLOCK [<index>]`、`HIDEPLOT ON\|OFF [<index>]` 写视口行（显式 0 基索引或 `CVPORT` 当前视口），`hide_plot` 走打印窄规则；`ON`/`OFF`/`SHADEPLOT`/`FIT`/`RESTORE`/`LAyer`/`OBJECT` 按名拒绝） | 是 | — |
| `VPMAX` | 视口（无载荷；仅在活动纸布局中把**首个**视口标记为最大化——纯会话显示状态，无图纸写入） | 否 | — |
| `VPMIN` | 视口（无载荷；清除 `VPMAX` 标记；空状态是**具名 no-op**，不是错误） | 否 | — |
| `VPCLIP` | 视口（`RECT` 矩形、`POLY <x> <y> ...` 多边形与 `OBJECT`（单个纸空间闭合直段 polyline）clip 都写入并真实渲染，并同步链接帧几何；无索引作用于 `CVPORT` 当前视口，显式索引优先；`DELETE` 按名拒绝 `vpclip.delete_not_implemented`（无 pre-clip 字段）；退化/自交/非共面按名拒绝；一条事务/一步撤销） | 是 | — |
| `VPSCALE` | 视口（`<scale>`：标准比例名或有限比例；写目标视口比例并保留模型锚点；零/非有限/未知比例/越界索引按名拒绝；一条事务/一步撤销） | 是 | — |
| `LAYVPI` | 视口图层（`<layer>[,<layer>...]`：在除当前视口外的全部视口写 `layer_overrides` 冻结；当前视口是唯一视口为 `layvpi.no_other_viewport`；绝不全局冻结） | 是 | — |

说明：
- `ZOOM <factor>` 是 AutoCAD 的**比例因子**缩放（2026-10-25 起可用）：`factor > 1` 放大，`factor < 1`
  缩小（与 `ZOOMIN`/`ZOOMOUT` 同一约定，复用同一条 `zoom_step` 路径），且缩放**锚定在视口中心**
  （中心点不动）。`factor` 的语法是**正的十进制数**：仅 ASCII 数字与至多一个两侧都有数字的小数点
  （`2`、`0.5`、`1.25`、`2.0`）。`ZOOM 0`、`ZOOM -1`、`ZOOM abc`、`ZOOM 2 3`、`.5`、`1e3` 一律
  **显式拒绝**（稳定原因写入 `cad_status.error`，相机不变）——不截断、不取默认值、不静默忽略。
  `ZOOM ALL` 与 `ZOOM EXTENTS` 是 **`ZOOM` 的参数写法**（不是命令名），与别名 `ZOOM EXTENTS`→`FIT`
  都走 `FIT` 路径。命令名与参数之间允许一个或多个空格/制表符，行尾空格忽略，大小写不敏感；
  不带参数的裸 `ZOOM` 仍走既有的“该命令需要 payload”显式拒绝，不会编造一个默认因子。
  这是**命令行参数**，不是新命令、不是新 IPC（不新增选择子）。
- **`ZOOM WINDOW` / `ZOOM PREVIOUS`（2026-10-28，都是 `ZOOM` 的参数写法）**：
  - `ZOOM WINDOW`：两角框选（宿主 box-gesture 路径，逻辑像素、实心带、**点击不会选择**），松手后**精确**框住该矩形
    （margin **`1.0`**，FIT 是 `1.05`——**我们的选择**）；矩形退化/非有限**什么都不派发**；**仅 2D 正交**，3D 按名拒绝
    （`zoom.window.requires_2d`），另一捕获或模态 pan 占着指针时 `zoom.window.capture_busy`。参数**只认全词**：`ZOOM W` 被拒。
  - `ZOOM PREVIOUS`：**每视口**一条上限 **16** 的视图栈，最旧丢弃；在**离散**视图变化**之前**记录快照（camera + view_mode +
    work_plane）——FIT/`ALL`/`EXTENTS`（真的取景时）、`ZOOM <factor>`/`ZOOMIN`/`ZOOMOUT`/旧 `Points` 缩放、`ZOOM WINDOW`、
    `STANDARDVIEW`（2D 下的 plan 视图是 no-op、不记）、`SWITCH2D3D`、`PROJECTION`、`RESETVIEW`。**pan、滚轮缩放、orbit 拖动
    **不记录**——这是**声明的偏离**（AutoCAD 会把这些也走一遍）。空栈不是错误：给 `zoom.previous.empty` 诊断、不动视图。
    参数**只认全词**：`ZOOM PREV` 被拒。
- `GRID` 只切换**显示栅格叠加**（会话状态，**默认关**；宿主还要 `view.overlays.grid` 偏好同时为真才真正绘制）。
  Options 的 Grid 写入会**同步**打开/关闭该会话开关（显式用户选择），F7/`GRID` 只切会话开关、不改偏好。
  它与栅格**捕捉**（`SNAP`/F9）是两个独立开关，`GRID` 不移动任何点。
- `SNAP` 切换**会话内的栅格捕捉**（默认**关**，与 AutoCAD 初始状态一致）：开启后每次取点把 **X 与 Y**
  四舍五入到会话捕捉间距的最近整数倍（`z` 原样保留，栅格捕捉是**二维**辅助）。**恰好一半**的值
  **远离零**取整（`x = 1.5 × spacing → 2 × spacing`，`-1.5 → -2`），这是本构建明确选择的规则。
  间距的默认值是 **10.0 图形单位**，这是**我们的选择**：AutoCAD 的初始 `SNAPUNIT` 来自样板（template）
  的单位设置，本仓库无法从图纸推断，因此显式声明而不是猜测。取点约束的**完整顺序**是
  **对象捕捉 → 栅格捕捉 → 正交**（宿主先做对象捕捉，会话内先量化再施加正交，因此正交仍决定最终轴；
  与 AutoCAD 内部顺序不同，属已记录的刻意偏差）。橡皮筋预览与提交点共用同一个会话约束函数
  （`crates/cad-app/src/session_state.rs::constrained_point`，量化规则在 `crates/cad-app/src/snap.rs`），
  因此预览不会与提交分歧。**实体拾取步骤不捕捉**（TRIM/EXTEND 等拾取的是实体而非点，与 `ORTHO` 一致）。
  它是会话/显示状态：不写数据库、不产生撤销步、不 bump revision，Viewer 与 Work 均可用。
  **用户的开关选择会持久化**：`cad_set_setting` 键 `gridSnapEnabled` 写入持久叶子
  `interaction.gridSnapEnabled`（同一份 `preference.json`），在**启动**与**每次权威换图（open/new）**后由宿主的同一 seeding 路径
  重新施加（默认仍未设置 = **关**，不写偏好就保持会话默认）。设置写入只在**活值不同**时才派发
  本开关的切换命令；值已相同是纯偏好写入，不再切换（不会把开关翻回去）。
- `SNAPUNIT <value>` 设置**会话内的捕捉间距**：只接受**正的十进制数**（`0.5`、`25`、`2.5`），语法与
  `ZOOM` 的数值部分相同（仅 ASCII 数字与至多一个两侧都有数字的小数点）。`SNAPUNIT 0`、`SNAPUNIT -5`、
  `SNAPUNIT abc`、`SNAPUNIT 2 3`、`.5`、`1e3`、`ALL` 一律**显式拒绝**（稳定原因写入
  `cad_status.error`，间距不变）；不带参数的裸 `SNAPUNIT` 仍走“该命令需要 payload”的显式拒绝，
  不会编造默认值。与 `ZOOM` 一样，这是**命令行参数**（同一套 `typed_command_argument` 机器），
  不是新命令层、不是新 IPC；成功设置只改会话状态，无数据库/历史写入。
  **间距会持久化**：`cad_set_setting` 键 `snapSpacing`（有限且 > 0 的实数）写入持久叶子
  `interaction.snapSpacing`（同一份 `preference.json`），并在**启动**与**每次权威换图**后重新施加到新会话（未设置时保持声明的 **10.0**；
  `0`、负数、非有限值一律是显式拒绝，绝不静默回落到默认值）。
- `ORTHO` 只切换**会话内的正交约束**（默认**关**，与 AutoCAD 初始状态一致）：开启后，绘图与测量的
  **下一次取点**被约束到相对该工具**上一个已取点**的水平或垂直方向（`|dx| >= |dy|` 取水平，
  恰好相等也取水平；`z` 保持原始输入值，正交是**二维**辅助，不在 Z 上移动点）。首个点没有参考点，
  因此原样使用；关闭时原样使用。它**不**包含极轴追踪、相对/绝对坐标输入模式。实现上顺序是
  **先对象捕捉、再栅格捕捉（`SNAP`）、最后正交**（与 AutoCAD 内部顺序不同，属已记录的刻意偏差）；
  只改会话/显示状态，不写数据库、不产生撤销步，Viewer 与 Work 均可用。
  橡皮筋预览与提交点共用同一约束（见 `crates/cad-app/src/ortho.rs`）。
  **用户的开关选择同样持久化**（`cad_set_setting` 键 `orthoEnabled` → 持久叶子
  `interaction.orthoEnabled`），启动与每次权威换图后重新施加；
  未设置时保持会话默认（**关**）。与 `SNAP` 一样，设置写入只在活值不同时派发切换命令。
- `COPYCLIP` 是**只读**捕获，Viewer 亦可用；`CUTCLIP`/`PASTECLIP` 为 work-only。
- `OPEN`/`NEW`/`CLOSE`/`SAVE`/`PLOT`/`CAPTURE` 为**宿主自有**：宿主未提供能力时命令层返回显式 `Unsupported`
  （不会静默 no-op）。
- 别名：**唯一权威**是 `crates/cad-ui-core/src/session/commands.rs::COMMAND_ALIASES`（**67** 行），
  本页 §2b 是它的转写。旧文档引用的旧 UI crate 别名/同义词/未实现命令三张表**已随早期桌面 UI 退役删除**，
  不要再去仓库里找它们。

### 2a. 不是命令行选择子（键位 / 面板 / IPC）

以下能力**真实存在**，但**不是**可键入的 canonical 选择子；把它们写进命令表会凭空造出名字。

- **标准视图（IPC）**：命令表里只有 `STANDARDVIEW`，它**需要载荷**（裸调用被显式拒绝）；六个正交视图
  与等轴测（`top`/`bottom`/`front`/`back`/`left`/`right`/`isometric`，`StandardView::ALL` 共 **7** 个键）
  由宿主 IPC **`cad_standard_view`** 投递（`crates/cad-desktop-shell/src/commands.rs`）。
  **`VIEW TOP`、`VIEW BOTTOM`、`VIEW MODE` 之类的“命令行名”不存在。**
- **选择加选**：普通单击替换当前选择；`Shift`+单击在共享输入路径里以 `SelectionMode::Add` 并入当前选择
  （与 `Shift`+框选一致）。没有 `Ctrl`/`Meta` 加选，也没有 `PICKADD` 系统变量。
- **清除选择**：**没有** `CLEAR SELECTION` / `DESELECT` 这个选择子或别名。`SELECTALL` 是全选；
  `CANCEL` 取消进行中的交互；`Esc` 是**键**（见 §3），**不是**命令名、也不是 `DESELECT` 的别名。
- **chrome 本地选择子**：`LAYER`、`PROPERTIES` 由 chrome 自己消费
  （`apps/desktop-ui/src/commands/commands.ts::LOCAL_CHROME_COMMANDS`）；`OPTIONS` 在
  `apps/desktop-ui/src/App.tsx::submitCommand` 里被同样地本地拦截（打开选项对话框）——三者都
  **不经过** CAD 路由器、也**不是** `COMMAND_TABLE` 成员。**没有** `TOOLS` / `RIBBON` / `PANELS` 命令。
- **测量多词写法**：`MEASURE` 现在按官方语义是**放置点的绘制命令**（不是测量入口；测量入口是 `DIST`），
  而 `MEASURE DISTANCE` / `MEASURE ANGLE` / `MEASURE AREA` / `MEASURE POLYLINE` 这些**多词名字不存在**；
  真名是 `DIST` / `MEASUREANGLE` / `AREA` / `MEASUREPOLYLINE`（见上表）。
- **键位与别名不是一回事**：`ENTER`→`CONFIRM` 是**唯一的**键名同形别名行；`ESC`、`ZE`、`Z E`、`DI`、
  `AA`、`ANGLE`、`DISTANCE`、`ZI`、`ZO`、`RIBBON` 等**都不在** `COMMAND_ALIASES` 里。
  键位见 §3，别名全集见 §2b。

---

## 2b. 现行 AutoCAD 风格命令别名（React 宿主，2026-10-25 起）

> 本节描述**当前** `crates/cad-ui-core/src/session/commands.rs::COMMAND_ALIASES` 的真实内容
> （旧宿主时期的别名表已随之删除）。命令行候选列表由宿主 IPC `cad_command_aliases` 提供，
> 前端不再维护第二份表；别名只是**候选/便捷输入**，准入与分发仍走 `cad_command` → 路由器
> 归一化（`normalize_command`/`canonical_command_name`），别名不会改变任何命令行为。

| 别名 | canonical | 别名 | canonical |
|---|---|---|---|
| `L` | `LINE` | `TR` | `TRIM` |
| `C` | `CIRCLE` | `EX` | `EXTEND` |
| `A` | `ARC` | `O` | `OFFSET` |
| `PL` | `PLINE` | `RO` | `ROTATE` |
| `REC` | `RECTANG` | `SC` | `SCALE` |
| `EL` | `ELLIPSE` | `MI` | `MIRROR` |
| `POL` | `POLYGON` | `AR` | `ARRAYRECT` |
| `PO` | `POINT` | `AL` | `ALIGN` |
| `SPL` | `SPLINE` | `S` | `STRETCH` |
| `T` | `TEXT` | `X` | `EXPLODE` |
| `M` | `MOVE` | `H` | `HATCH` |
| `CO` | `COPY` | `U` | `UNDO` |
| `CP` | `COPY` | `Z` | `ZOOM` |
| `E` | `ERASE` | `P` | `PAN` |
| `F` | `FILLET` | `OS` | `OSNAP` |
| `CHA` | `CHAMFER` | `GR` | `GRID` |
| `DLI` | `DIMLINEAR` | `OR` | `ORTHO` |
| `DAL` | `DIMALIGNED` | `DRA` | `DIMRADIUS` |
| `DDI` | `DIMDIAMETER` | `DAN` | `DIMANGULAR` |
| `DCE` | `DIMCENTER` | `MA` | `MATCHPROP` |
| `BR` | `BREAK` | `DIV` | `DIVIDE` |

全词同义词（同样在 `COMMAND_ALIASES` 内）：`PRINT`→`PLOT`、`SAVEAS`/`QSAVE`→`SAVE`、
`ZOOM EXTENTS`→`FIT`、`ENTER`→`CONFIRM`、`DBA`→`DIMBASELINE`、`DCO`→`DIMCONTINUE`、
`LAYUNISO`/`LAYON`→`RESTORELAYERS`、`NEWLAYER`→`CREATELAYER`、`LEN`→`LENGTHEN`、`I`→`INSERT`、`B`→`BLOCK`、
`XL`→`XLINE`（项目同义词，非 `acad.pgp`）、`TJUST`→`JUSTIFYTEXT`、`MTEDIT`→`TEXTEDIT`、
`-MTEXT`→`MTEXT`、`-LAYMCH`→`LAYMCH`、`-LAYMRG`→`LAYMRG`、`-LAYDEL`→`LAYDEL`、
`-PURGE`→`PURGE`、`-RENAME`→`RENAME`、`-OVERKILL`→`OVERKILL`、`-VIEW`→`VIEW`、`-VPORTS`→`VPORTS`、`-DIMSTYLE`→`DIMSTYLE`、`-GROUP`→`GROUP`、
`REGEN3`→`REGEN`、`-PAN`→`PAN`、`-LINETYPE`→`LINETYPE`
（2026-11-07 文字/图层/工具/绘制/视图/布局/标注/组/附加批次：别名只归一化到同一 `CommandId`/同一条写路径，不是第二套实现）。
本页缩写表 **42** 个 + 本句 **31** 个 = **73** 个，与 `COMMAND_ALIASES` 的长度一致。

诚实边界：这张表是**面向已实现命令的 AutoCAD `acad.pgp` 子集**，不是 `acad.pgp` 解析器，
也**不支持用户自定义别名**；目标命令不存在的缩写一律不收录，绝不用别名凭空造出命令。
`MA`（`MATCHPROP`）在该命令实现（选择式特性匹配）后进入本表；`MATCHPROP` 本身**无新 IPC**，
裸命令名即全部输入（`CommandPayload::None`，选择在应用时读取）。`SNAP`（栅格捕捉，F9）没有别名行：
它已是**自己的**规范选择子（不是别名），与 `OSNAP`（对象捕捉）和 `GRID`（显示栅格）互不为别名。

---

## 3. 固定键位（当前 React 宿主；旧宿主时期契约另附）

> 指针/手势导航（mouse/touch/pen、pinch、`interaction.leftDragPans`）见
> [`docs/input-modality.md`](input-modality.md)。

**键处理的真实位置（2026-10-27 更正，随文档加速器落地再次更新）**：全局 `keydown` 在
`apps/desktop-ui/src/App.tsx::onKeyDown`；文档加速器的**纯映射表**在
`apps/desktop-ui/src/commands/accelerators.ts`（`acceleratorCommand` / `acceleratorDispatch`）；
工具键在 `apps/desktop-ui/src/commands/commands.ts::toolCommandForKey`；制图功能键映射在
`apps/desktop-ui/src/cad/cad.ts::DRAFTING_ACCELERATORS`；浏览器默认键的抑制在
`apps/desktop-ui/src/defaults.ts`。旧页头引用的旧 UI 视图文件 **已随早期桌面 UI 退役删除**。

**当前源码里真的接线了的全局键**（`Alt`/`Meta` 一律放行给系统）：

| 键 | 动作 | 来源 |
|---|---|---|
| `Ctrl+A` | `SELECTALL`（全选可见模型空间对象） | 加速器表 |
| `Ctrl+C` | `COPYCLIP`（**应用内**剪贴板，不是 OS 剪贴板） | 加速器表 |
| `Ctrl+X` | `CUTCLIP`（应用内剪切：一次事务/一步撤销） | 加速器表 |
| `Ctrl+V` | `PASTECLIP`（应用内粘贴：进入**插入点**工具，平移 `插入点 − 基点`） | 加速器表 |
| `Ctrl+Shift+C` | `COPYBASE`（捕获 **+ 基点**；只读，Viewer 亦可用） | 加速器表 |
| `Ctrl+Shift+X` | `CUTBASE`（剪切 **+ 基点**；先删除再提交剪贴板） | 加速器表 |
| `Ctrl+Z` | `UNDO` | 加速器表 |
| `Ctrl+Y` / `Ctrl+Shift+Z` | `REDO` | 加速器表 |
| `Ctrl+Home` | `FIT`（缩放到范围） | 加速器表 |
| `Ctrl+O` | `OPEN`（需 `canOpen`） | 加速器表 |
| `Ctrl+N` | `NEW`（需 `canNew`，否则不派发） | 加速器表 |
| `Ctrl+S` / `Ctrl+Shift+S` | `SAVE`（保存为 `.ymodel`；需 `canSave`） | 加速器表 |
| `Ctrl+P` | `PLOT`（矢量 SVG/PDF；需 `canPlot`） | 加速器表 |
| `Ctrl+W` | 切换选择循环（`SETVAR SELECTIONCYCLING <next>`，与状态栏芯片同一映射；宿主不报告该块时不拦截） | `use-shell-shortcuts.ts` 直接分支（在 webview 默认守卫之前，`selectionCyclingCommand`） |
| `Shift+Space` | 选择循环：在 `SELECTIONCYCLING` 开启且光标处有 ≥2 个重叠候选时选下一个候选；与状态栏 `SC i/n` 徽标按钮、`SelectionCycleList` 候选行点击共用同一 `cycle_selection` 会话输入（宿主在实时光标处解析真实候选）；文本输入/工具/夹点期间不接管；`SELECTIONCYCLING=2` 时以浮动候选对话框呈现（非 Windows 模态；`Enter` 前进、`Esc` 本地关闭、不接管焦点）；候选行与 `selectionCycling.candidateRows` 契约见 `docs/compatibility.md` 第九十三/九十四轮小节 | `use-shell-shortcuts.ts` 分支（`cycleSelection`） |
| `Ctrl+0` | 切换 clean screen（隐藏 chrome） | `App.tsx` 直接分支 |
| `Ctrl+1` | 切换属性面板 | `App.tsx` 直接分支 |
| `Ctrl+9` | 切换停靠命令行的**显示**（桌面布局；移动端没有停靠命令行，不拦截） | `use-shell-shortcuts.ts` → `shortcutAction('commandLine')` |
| `F2` | 打开/关闭**命令历史文本窗口**（只读浮层：`shell.historyEntries` 的命令与拒绝句 + 宿主回声，`Command: ` 前缀，拒绝句原文；`Esc`/× 关闭并归还焦点，`PageUp`/`PageDown`/`Home`/`End` 滚动；桌面与移动布局均可用）。它**不再**切换命令行历史面板；该面板由命令行自己的历史按钮开合 | `use-shell-shortcuts.ts` → `shortcutAction('history')` → `setCommandHistoryOpen` |
| `F3` | 切换对象捕捉 `OSNAP` | `DRAFTING_ACCELERATORS` |
| `F7` | 切换显示栅格 `GRID`（默认关） | `DRAFTING_ACCELERATORS` |
| `F8` | 切换正交 `ORTHO` | `DRAFTING_ACCELERATORS` |
| `F9` | 切换**栅格捕捉** `SNAP`（默认关） | `DRAFTING_ACCELERATORS` |
| `F10` | 切换**极轴追踪**（`SETVAR AUTOSNAP <mask>`，保留其它位；宿主同时清 `ORTHO`） | `use-shell-shortcuts.ts` 分支（`polarCommand` → `polarTrackingCommand`） |
| `Enter` | 有**热夹点会话**且焦点不在输入框：发 `CONFIRM`（宿主模式循环）；否则**仅当工具有效且焦点不在输入框**：确认（发 `CONFIRM`）；否则交给输入控件/命令行 | `toolCommandForKey` |
| `Space` | 有**热夹点会话**且焦点不在输入框：发 `CONFIRM`（宿主模式循环，与 `Enter` 同一路径）；否则交给输入控件/工具/域键（命令行本身无特殊行为） | `toolCommandForKey` |
| 可打印字符 | 绘图区没有文本框/`aria-modal` 焦点且命令行可用时，自动聚焦命令行并输入该字符（AutoCAD 习惯）；多步命令的提示同此，无需先点命令行。命令行在所有应用域都渲染，命令名按域过滤（跨域命令按 `command.domain` 拒绝）；空格不触发自动聚焦（留给工具/域快捷键） | `commandLineTypeAhead` + `use-command-line.ts` |
| `Esc` | 有**热夹点会话**时发 `CANCEL`（宿主第一级结束会话；下一次 `Esc` 才走普通取消）；有活动工具、夹点拖拽或插件提示时发 `CANCEL`；否则关闭历史/诊断面板、让聚焦输入框失焦（**不清除选择**） | `App.tsx` + `toolCommandForKey` |

动态输入锁：`dyn-field` 字段机拥有按键时（绘图捕获、非文本输入/宿主弹窗），`Tab` 提交当前字段的锁定值并经 `cad_set_tool_parameter` 发 `dynLockX`/`dynLockY`/`dynLockDistance`/`dynLockAngle`（清除发 `dynLockClear`）；`Esc`/`<`/Enter 或步进/取消/完成清锁；近光标浮层只按宿主 `dynamicInput.locked` 回传画挂锁，不承载输入；详见 `docs/compatibility.md` 第九十四轮小节。动态输入 7 键（`DYNPIVIS`…`DYNINFOTIPS`）经 `SETVAR`/`SYSVDLG` 读写并持久化到偏好（`DYNPIVIS`/`DYNPICOORDS`/`DYNPIFORMAT` 影响显示/读数，其余 4 键仅存取，见 `docs/compatibility.md` 第九十五轮小节）。命令行的 `Tab` 补全行为见 §1。

**MTEXT 对话框本地 Undo/Redo（第九十六轮）**：TextEditDialog 的两个草稿 surface（Raw markup / Plain text）上 `Ctrl+Z` / `Ctrl+Y` / `Ctrl+Shift+Z` 只撤销/重做对话框草稿（内容+格式同一历史、最多 100 步、连续输入合并、IME 组合成一步、格式修改独立成步）；它**不是**图纸撤销（不调用宿主、`UNDO`/`REDO` 仍由 §3 表与 `Ctrl+Z`/`Ctrl+Y` 的图纸路径负责）；ACI 输入框与 IME 组合期间不接管；关闭对话框丢弃历史。Strikethrough/Overline/Clear 6 属性/ColorChooser（ACI/ByLayer/ByBlock/真彩）作用于真实选区；Ribbon 格式开关仍 pending。详见 `docs/compatibility.md` 第九十六轮小节。

**Grips ghost 预览（第九十六轮）**：仅 `native-below` 的 2D 热夹点会话中拖动**热夹点**时，宿主以只读方式把当前选择（Stretch 用热夹点几何，Move/Rotate/Scale/Mirror 用整选择仿射）显示为半透明青色 overlay 批；`OverlayInputs::grip_ghost` 进入 `overlay_fingerprint`（拖动目标变化即重建）。仅在预算内绘制（64 实体/256 批/20_000 顶点），超限、缺字体、不支持表示或 image/mask → 整幅不画并给单条 `overlay.grip-ghost-*` 诊断；3D 视图、非热夹点、`Copy` 被拒模式不出 ghost；每帧重建、无驻留缓存；只读无事务，释放仍按 §3/§2 的命令路径提交。热夹点颜色、多夹点/多实体、3D 夹点仍 pending。

**`concept` 域（SketchUp 参考）的固定键位（2026-11-25）**：只在渲染
`application_domain = concept` 时生效，表在 `apps/desktop-ui/src/domains/concept/shortcuts.ts`，
唯一调用点是 `ConceptShortcuts`（`Workspace` 挂载）。它仍走 `shell.canCommand` + `submitCommand`
同一入口；输入框、弹窗、工具终态文本步（`awaiting_text`）与夹点拖拽期间全部让给原所有者。

| 键 | 动作 |
|---|---|
| `Space` | Select 状态：有活动工具时发 `CANCEL`（与 Esc 同义），无工具时已是空闲指针 |
| `E` / `L` / `R` / `C` / `A` | `ERASE` / `LINE` / `RECTANG` / `CIRCLE` / `ARC2POINT`（官方 A = 2 点弧；3 点仍是 `ARC`/`ARC3POINT`） |
| `M` / `Q` / `S` / `F` | `MOVE` / `ROTATE` / `SCALE` / `OFFSET`（官方表把 Offset 放在 F，O 是 Orbit） |
| `P` / `B` / `G` | `PRESSPULL` / `MATERIALS` / `BLOCK`（前两者当前是稳定的宿主拒绝） |
| `T` / `O` / `H` / `Z` | `DIST` / `ORBIT` / `PAN` / `ZOOMIN`（宿主没有连续的 `ZOOM` 工具） |
| `Shift+Z` | `FIT`（Zoom Extents） |

**加速器表的三条规则（`commands/accelerators.ts`，一个调用点）**

- **表是纯函数**：`acceleratorCommand(event, context)` 只做「键 → 命令名」，不含 DOM/React/dispatch；
  `acceleratorDispatch(event, context, admitted)` 再套一层**共享准入**（`shell.canCommand` ＝
  `admitCommandText`，与 ribbon/QAT/命令行**同一个**函数，含 `canOpen`/`canNew`/`canSave`/`canPlot`、
  busy/loading、`FIT` 的 `canFit && documentLabel && entityCount` 门槛）。
- **派发 ⟺ `preventDefault`**：`acceleratorDispatch` 在准入拒绝时返回 `null`，调用点既不派发也
  **不** `preventDefault`——被拒的 chord 一个键都不吞（它随后是否被 `defaults.ts` 的浏览器默认守卫
  抑制，是既有行为，与加速器表无关）。
- **声明在前、决定在后**：它挂在 `Ctrl+0` 分支之后、`defaultPrevented` 守卫**之前**，正是因为
  `defaults.ts`（`bindBrowserDefaults`）会替 webview 抢 `Ctrl+P` 的打印动作；两个 `window` 监听器的
  注册顺序不能决定 `PLOT` 能不能用。该守卫本身只拦 reload / print / 页面缩放这几条浏览器命令。
- **拒答顺序**（每个 `return null` 都在查表之前，所以被拒的按键连映射都不会发生）：① IME 组合
  （`isComposing` 或遗留 `keyCode === 229`）→ ② 焦点在文本入口（`INPUT`/`SELECT`/`TEXTAREA` 或
  `contentEditable`，原生复制/粘贴/撤销/全选保持可用）→ ③ 宿主对话框开着（`cad_status.popup`）→
  ④ `toolActive || textStep || gripDragActive`（那三种情形归 Enter/Esc）→ ⑤ 按住 `Meta`/`Alt`
  或没有 `Ctrl` → ⑥ 查表（`Ctrl+Home`；字母里带 Shift 的形式只有 `Shift+C`/`Shift+S`/`Shift+X`/
  `Shift+Z` 四个（`Ctrl+Shift+V` 自 2026-11-01 起映射到 `PASTEBLOCK`，见下），因此
  `Ctrl+Shift+Home` **不会被误降级**成缩放到范围）。
- **Viewer 模式仍是宿主侧拒绝**：加速器只做 UI 准入，`MODE` 为 Viewer 时 work-only 命令由命令层
  显式报错——键位不是第二道模式门，也不会静默改成 no-op。

**仍然没有全局键的**：`Ctrl+Shift+Home`，以及其余
未列出的 `Ctrl+<字母/数字>`——加速器表**故意**拒绝任何别的带 Shift 字母，所以它们不会被降级成
非 Shift 的兄弟命令。这些键**不被本应用拦截**，webview 默认
照旧；其中 `F5`/`Ctrl+R`/`Ctrl+Shift+R`（重载）与 `Ctrl+=`/`Ctrl+-`（页面缩放）被 `defaults.ts`
抑制为无动作。`Ctrl+P` **不**属于这一类：它归 `PLOT`，`defaults.ts` 的打印抑制只在 `PLOT` 未被
准入（无文档/无 `canPlot`）时才会落到键上。

**旧宿主时期（已退役）的键位契约——历史记录，勿当作当前行为**：旧宿主用 capture/bubbling 两层处理器
（旧 UI 视图文件，已删除），并通过 `shortcut.unsupported` 报告未实现的 chord。该实现与报告通道
**都已随早期桌面 UI 退役**：`shortcut.unsupported` 现在只存在于两个 i18n 目录里，**没有任何代码消费**。

**绘制/编辑工具键**：工具本身**没有**专用快捷键，经命令行选择器（如 `L`/`C`/`M`/`CO`/`TR`/`E`/`A`/
`EX`/`RO`/`SC`/`MI`/`O`）或 ribbon 按钮启动；命令行对 MOVE/COPY/ROTATE/SCALE/MIRROR/OFFSET 与
ERASE 等的空选择/多选拒绝都是显式反馈。

---

## 4. 明确未支持的 AutoCAD 快捷键/命令（诚实）

> 逐条审计（词表总量 / 实现·部分·未实现三档 / 缺口规模）见 `docs/autocad-2026-command-coverage.md`；
> 本节的「未实现」清单与它一致。

- **功能键**：`F1`、`F4`、`F5`、`F6`、`F11`、`F12` 未接线。（`F2`/`F3`/`F7`/`F8`/`F9`/`F10`
  已接线，见 §3；`F5` 另被 `defaults.ts` 抑制为无动作。）**未接线的键不会“报告”**：当前 React 宿主
  **没有** `shortcut.unsupported` 的消费路径（该键只存在于两个 i18n 目录，无代码引用），所以按下是
  **静默无动作**（少数浏览器默认被 `defaults.ts` 抑制）。这是**已知的诚实缺口**，旧文档的
  “通过 `shortcut.unsupported` 报告、不会静默 no-op”是 **旧宿主时期**的行为，**不是现状**。
- **Ctrl 组合键**：§3 表里的 **13 个命令 / 15 个键写法**
  （`Ctrl+A/C/X/V/Z/Y/Shift+Z/Home/O/N/S/Shift+S/P` 加上 `Ctrl+Shift+C`/`Ctrl+Shift+X`；其中 `Ctrl+Y` 与
  `Ctrl+Shift+Z` 都是 `REDO`、`Ctrl+S` 与 `Ctrl+Shift+S` 都是 `SAVE`）已接线。
  以下 AutoCAD 常用组合键**本仓库没有接线**（静默无动作，或落到浏览器/系统默认，
  **不是** `shortcut.unsupported`）：
  - 面板/对话框：`Ctrl+2`（DesignCenter）、`Ctrl+3`（工具选项板）、`Ctrl+4`（图纸集）、
    `Ctrl+6`（dbConnect）、`Ctrl+7`（标记集）、`Ctrl+8`（快速计算器）。
  - 绘图开关：`Ctrl+B`（捕捉）、`Ctrl+D`（动态 UCS/坐标）、`Ctrl+E`（等轴测平面）、
    `Ctrl+F`（对象捕捉）、`Ctrl+G`（栅格）、`Ctrl+H`（拾取样式）、`Ctrl+I`（坐标）、
    `Ctrl+J`/`Ctrl+M`（重复）、`Ctrl+L`（正交）、`Ctrl+R`（视口）、`Ctrl+T`（数字化仪）、
    `Ctrl+U`（极轴）、`Ctrl+Q`（退出）；`Ctrl+W` **已接线到选择循环**（见 §3，`SETVAR SELECTIONCYCLING <next>`）。
  - 对象/超链接：`Ctrl+K`（超链接）未接线；`Ctrl+Shift+V`（**粘贴为块 `PASTEBLOCK`**）**已接线**
    （2026-11-01，v1：把**应用内**剪贴板变成自动命名的 `PasteBlockN` 块 + 一个插入点参照；不是 OS 剪贴板）。
    （`Ctrl+Shift+C`/`Ctrl+Shift+X` 已接线到 `COPYBASE`/`CUTBASE`，见 §3。）
  - 面板/组/约束：`Ctrl+Shift+H`（选项板）、`Ctrl+Shift+A`（组）、`Ctrl+Shift+I`（推断约束）、
    `Ctrl+Shift+L`（选择对象）、`Ctrl+Shift+P`（快速特性）、`Ctrl+Shift+W`（选择循环）。
  - `Ctrl+P` **已接线到 `PLOT`**（旧文档此处说它被打印守卫占住，已过时）：`PLOT` 未被准入时
    （无文档 / 无 `canPlot`）加速器不派发，键才落到 `defaults.ts` 的打印抑制上。
  - 未列出的 `Ctrl+<其他字母/数字>` 与所有 `Alt+` 组合**未映射**：`Alt`/`Meta` 一律放行给系统，
    其余未映射组合不拦截。
- **命令名的处理（2026-10-20 更正）**：此前本节引用旧 UI crate 的 `command_line.rs`
  的 `UNSUPPORTED_COMMANDS` 表，**该 crate 已随桌面 UI 迁移删除**，此处据实改写。现行机制：命令名对照
  `crates/cad-ui-core/src/session/commands.rs` 的命令表（**120 个选择子**，与 `CommandId` 变体一一对应；
  P6b 后由 67 增加，2026-10-25 再加 `GRID`，`MATCHPROP` 批，**2026-10-26 再加 `JOIN`/`LAYISO`/`LAYOFF`/
  `PDMODE`/`PDSIZE`，2026-10-27 再加 `LAYERP`/`AREA OBJECT`，**2026-10-28 再加 `COPYBASE`/`CUTBASE`/
  `PASTEORIG`，2026-11-01 再加 `HATCHPOINT`/`BREAK`/`DIVIDE`/`LENGTHEN`/`INSERT`/`SCALETEXT`/`BLOCK`/`PASTEBLOCK`/`XLINE`/`RAY`/`CIRCLE 2P`/`CIRCLE 3P`/`CIRCLE D`，2026-11-07 再加 `WIPEOUT`/`POLYGON CIRCUMSCRIBED`**——`ID` 是测量选择子、
  `LAYUNISO`/`LAYON` 是既有 `RESTORELAYERS` 的别名，都不新增 `CommandId`；`LAYERP` **已不是**别名）；
  不在表内的名字在 chrome 侧就按 `command.unsupported` 拒绝（**`command.unknown` 这个键没有消费方**，
  见 §1）；宿主侧「认识这个名字、但该路径不可用」（如 `PLOT`/`SAVE` 的受限路径）同样报告
  `command.unsupported`。两者都是显式反馈，**不静默忽略**。
- **仍未实现的 AutoCAD 名（据实）**：`POLYLINE`（旧式 heavy 2D 折线实体；我们只有 `PLINE` 创建的
  LWPOLYLINE，**不**给它造别名）、`WBLOCK`（`INSERT`/`BLOCK`/`PASTEBLOCK` 已实现 v1；`WBLOCK` 仍缺，
  见 `docs/compatibility.md`）、`IMPORT`、`XREF`、`PUBLISH`、`DIMSTYLE`（样式**编辑**
  命令未实现；DIMSTYLE **变量子集**与 `Standard` 样式表已实现）。**已实现**：`DIMLINEAR`/`DIMALIGNED`/
  `DIMRADIUS`/`DIMDIAMETER`/`DIMANGULAR`/`DIMORDINATE`/`DIMCENTER`，以及
  **`DIMBASELINE`/`DIMCONTINUE`**（2026-10-21 **解禁**并落地，P5f：**显式拾取基准线性标注**，命令
  **不持有任何跨命令状态**；N 点 + 回车、**一条事务/一步撤销**；基线按 `DIMDLI` 逐行外推；
  **仅线性基准、不写 `DIMCONTINUEMODE`、非关联**）；以及 **`HATCH` 创建**（2026-12-19 起裸 `HATCH`
  进入 **Pick points** 捕获（`DrawToolKind::HatchPick`，内部点 ≥1、Enter 应用、Esc 取消、多种子合并为一个 hatch）；
  `HATCH PATTERN`/`HATCH PATTERNFILE` 的 typed 形式仍以当前选择为边界；`SOLID`/用户自定义图案/预定义图案 + 样式参数；
  **`LINE`/`ARC` 边界边已可按端点缝合**（弧存精确 bulge，容差绝对 `1e-6`））。**预定义图案名已实现（2026-10-27）**：内置表**恰好三项**
  `ANSI31`/`ANSI32`/`ANSI37`，状态栏按**名字**选择（分段 chip），线上传的仍是 **1 基索引**
  （1/2/3，经 `cad_set_tool_parameter`）；表值是**我们的转录值**，**非** vendor 核实。
  **渐变创建已实现（2026-10-27）**：填充类型码 **`3`** + 四个参数（`hatchGradientKind`
  `0` Linear/`1` Spherical、`hatchGradientAngle` **度**、`hatchGradientColorA`/`B` **ACI 整数**），
  颜色**只有 ACI**（无真彩），ACI `0`（ByBlock）被拒，默认 1 红 / 5 蓝；`SPHERICAL` 在矩形/圆边界上
  会读成平色（按三角化顶点烘焙，不是径向）。**内部点求边界已实现（2026-11-01，`HATCHPOINT`，本项目选择子）**：
  拾取一个内部点后，在**可见的整实体闭合** `Circle` / 完整 `Ellipse` / 闭合 `Polyline` **以及可见
  `LINE`/`ARC` 边链**中取**最小包含边界**；`LINE`/`ARC` 用**平面半边面行走**（分支/悬挂边由面行走处理），
  弧存**精确 bulge**、不采样；嵌套环作为岛屿，种子本身存进 HATCH 的 `seeds`（DXF 组 98）；
  **一条事务/一步撤销**，边界实体保留。
  **v1 上限**：**不**使用当前选择、只认 `+Z` 同标高、仅模型空间；`SPLINE`/椭圆弧边、块成员边仍不支持；
  点落在边界上 / 找不到包含边界 / 两个等面积包含边界都是**具名拒绝**。
  **HATCH 仍未实现**：**关联性的自动重建/降级**（创建期来源记录已实现，minor 64，仅记录不重建；第九十六轮起 `HPASSOC` 系统变量与 `HATCHEDIT ASSOCIATE`/`DISASSOCIATE` 已真实，仍不自动重建）、实时预览、`HPGAPTOL`、AutoCAD 式模态图案选择对话框
  （自定义 `76=2` 图案名与 `.pat` 加载已由 `HATCH PATTERN`/`HATCH PATTERNFILE` 提供，见
  `docs/compatibility.md` 的 HATCH 行）。
- **`TEXT`/`MTEXT` 创建的两个参数（2026-10-28）**：**`textRotation`**（通道**度**，任意有限、**不 wrap**、
  默认 `0`；TEXT 与 MTEXT 都读，创建时**一次** `.to_radians()` 存弧度）与 **`mtextAttachment`**
  （闭集 **`1..=9`**，默认 `1`，**只给 MTEXT**：`1..=3` top / `4..=6` middle / `7..=9` bottom，每行左/中/右——
  `h = (code−1) % 3`、`row = (code−1)/3`，**永不产出 `TextAlignV::Baseline`**）。越界 code 与非有限旋转**按名拒绝**，
  不钳制、不折到邻居；`0` 度是合法值，默认值永不触发提交期拒绝。两个参数都经 `cad_set_tool_parameter`
  （**不新增选择子**）。**仍未实现**（编辑面更新）：MTEXT 的行距、分栏、背景填充、绘制方向、绘制流程内的
  MTEXT 对话框；`TEXT` 仍是**单行、在插入点**。**第九十六轮已实现**：TextEditDialog 本地 Undo/Redo、Strikethrough/Overline、字符级 Clear 6 属性、ColorChooser（ACI/ByLayer/ByBlock/真彩）；Ribbon 格式开关仍 pending。
- **`OFFSET` 的多边形范围**：支持 **LINE / CIRCLE / ARC / LWPOLYLINE（直线段与含弧段）**；拾取点同时决定
  **侧**与**距离**。**ARC 与 CIRCLE 共用同一距离模型**（新半径 = `|拾取点 − 圆心|`，`center`/`normal`/
  `start`/`sweep` **逐位保留**，顺时针 sweep 仍为负，只改半径）；`LINE` 取到无限直线的垂距。**折线**：整条
  同侧常数距离；直线段 `miter` 斜接，**弧段同心**（`R' = R − s·sign(sweep)`，圆心不变）；接点 line/line 走
  钉住的 miter、line/circle 与 circle/circle 取**离源顶点最近**的解析交点（0 个或两个等距 ⇒ `offset.join_failed`），
  相切按闭式判定；弧的 `start`/`sweep` 由接点重导并回验（`offset.arc_mismatch`）；**闭合环一趟**（含 wrap 角）、
  开口弧端**不封口**。**按名拒绝**：`offset.arc_collapsed`（半径耗尽，**不删除、不混合**）、`offset.join_failed`、
  `offset.ambiguous_plane`（全弦共线却带 bulge）、`offset.arc_mismatch`、`offset.bulge_segment`（只剩非有限/不可构造的 bulge）、
  `offset.collapsed`、`offset.non_planar`；**`ELLIPSE` 单独按名拒绝**——椭圆的等距偏移
  **不是**椭圆，不拿近似当实现。其余几何走通用 `Unsupported`
  （代码串仍是 `OFFSET supports LINE, CIRCLE, ARC and straight-segment LWPOLYLINE only, got …`——**含弧段折线已支持，该措辞未更新**），
  不创建、不部分执行。
  **没有全局自交修剪**：只在顶点处检测局部塌缩，远端偏移段之间的自交**不检查**（声明）。
- **`FILLET POLYLINE` / `CHAMFER POLYLINE` 的 v1 界限**（选择式，恰好 1 条**开放**、**直线段**、`+Z` 平面
  LWPOLYLINE，≥ 3 顶点；每个**内顶点**被改，两个端顶点不动、不造端帽、不产生新实体）：**闭合环**按名拒绝
  （`*.polyline_closed`，v1 只做开口；AutoCAD 会连闭合环一起倒角/圆角）；**任何带 bulge 的段**按名拒绝
  （`*.polyline_bulged_segment`，不悄悄拉直）；**非 `+Z` 平面**拒绝（`*.polyline_not_planar`）；`FILLET` 的
  `R ≤ 0` 拒绝（两线版 `R=0` 的移角形式没有折线等价物）；倒角 `A=B=0` 或负数拒绝；**角太大放不下**按名拒绝
  （`*.polyline_too_large`，**不**做 AutoCAD 的自动缩半径）；**不建模 `TRIMMODE`**（被修剪的源永远是这条折线
  本身，没有第二个对象）；**倒角 A/B 方向是我们的规则**（入边/出边）。全部拒绝都具名且在任何写入之前，
  Viewer 由命令层拒绝。
- **剪贴板是应用内的**，**不是**操作系统剪贴板：不与其他应用互通，也不跨文档（替换文档时清空），
  无 OS 剪贴板读写。**两个捕获形状 + 两个粘贴形状**（2026-10-28 起）：
  `COPYCLIP`/`CUTCLIP`（`Ctrl+C`/`Ctrl+X`）**不记基点**；`COPYBASE`/`CUTBASE`
  （`Ctrl+Shift+C`/`Ctrl+Shift+X`）在预选择之上**再选一个基点**并把它存进剪贴板元数据。
  **`PASTECLIP` 已改为插入点粘贴**（`Ctrl+V` 进入单点工具，平移 `插入点 − 基点`，无基点时基点为
  世界原点，复用 COPY 的同一个 `cad_db` 变换）；**要原坐标请用 `PASTEORIG`**——它就是改动前的
  `PASTECLIP`。`CUTBASE` 是「先删除成功、再提交剪贴板（含基点）」，失败的剪切不会毁掉旧剪贴板。
  **`PASTEBLOCK`（`Ctrl+Shift+V`）已实现 v1**：把应用内剪贴板变成自动命名的 `PasteBlockN` 块定义 +
  一个插入点参照（沿用剪贴板基点，无基点时世界原点），一条事务/一步撤销；**不是** OS 剪贴板，也不写
  `*U` 匿名块。块成员/图纸空间条目按名拒绝。
- **导出**：`SAVE` 是**有损 DXF 另存**（`Partial`，记录每次转换/丢弃），**不是** DWG 往返保存；
  `PLOT` 为矢量 SVG/PDF 导出，`CAPTURE` 为当前 CAD 画面 PNG 截图。**真实图纸上的导出兼容性未验证**。
- 任何未支持的能力都返回显式 `Unsupported`/`Partial` 或稳定诊断码，**绝不**把失败改写成空成功。

---

## 5. 平台与证据范围

- **桌面宿主是主验收面**：React/Tauri 宿主（Linux 原生 Wayland；X11 走 dom-canvas 载体）上的
  命令行、绘制/编辑命令与应用内剪贴板（ribbon / 右键菜单 / 命令行选择子 / §3 的 `Ctrl+C/X/V` 与
  `Ctrl+Shift+C/X` 加速器）均已接线；**键位只有 §3 列出的那些**（其余 `Ctrl+*` 未接线）。证据以源码契约 + 单测为主，
  真实窗口/像素证据见 `docs/validation-*.md`（历史轮次，不得推广）。
- `TRIM`/`EXTEND` 在桌面宿主已接线（与 Web 宿主同一命令路径）：目标支持 `LINE`/`ARC`（`TRIM` 另支持
  `CIRCLE`，且自 2026-10-27 起支持 `SPLINE` 目标——子曲线精确、**切割参数**来自采样），边界支持
  `LINE`/`ARC`/`CIRCLE`/`ELLIPSE`/`LWPOLYLINE`（含 bulge）。`INSERT` 目标与 `EXTEND` 的 `SPLINE` 目标
  仍显式 `Unsupported`；几何子集见 `docs/compatibility.md` 与 `docs/drawing-edit.md`。
- `PLOT`/`SAVE`/`NEW` 在桌面宿主可用（保存目标为 XDG portal `save_file`；`SAVE` 为有损 DXF）；
  Web/Android 宿主未接这些能力时显式 unsupported。
- **Android 本机未编译**（缺 Android 平台），`apps/app-android` 的绘制命令转发代码存在但**未编译
  验证**。
- **全部证据为合成/离屏**：不代表真实 GPU、真实窗口、真机或 vendor 兼容。`verify_ui` 的**文档**仍在
  `docs/verify-ui.md`（其顶部已标 **已退役（2026-10-16）**），但它描述的运行器 `scripts/verify-ui.sh`
  **已删除**（仓库里不存在；`scripts/check-linux-app.sh` 同样已退役），因此**没有可运行的 verify-ui
  脚本**，不得把它当作验证入口。逐轮记录见 `docs/handoff-archive/`。
