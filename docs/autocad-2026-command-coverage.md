# AutoCAD 2026 官方命令覆盖清单（按字母序）

> **这是清单审计，不是验收。** 「已实现」只表示**命令路径存在**并有契约/单测覆盖；不表示与
> AutoCAD 行为等价，也不表示在真实窗口/真实 GPU/真实图纸上验证过。逐条能力边界以
> `docs/compatibility.md` 为权威。
>
> **本文是覆盖事实的唯一文档**：官方 981 条逐条状态 + 下一批 100 条的计划与进度 +
> 项目词表/命令边界/缺口规模审计。原 `docs/autocad-command-coverage.md` 与
> `docs/autocad-2026-next-100-plan.md` 已于 2026-11-07 合并进本文并删除；旧文档里的路径与
> 章节引用均指本文对应内容。
>
> **证据边界**：本清单的状态来自**源码表 + 既有契约测试 + 本文件的静态映射**；
> 没有 GUI/像素/运行时证据。Windows/macOS/Android/Web 结论均为 **NOT VERIFIED**。
>
> **行为级官方文档核验**是另一条通道：`docs/command-conformance/` 用官方命令参考
> 逐条驱动真实浏览器 chrome 与 native Wayland 宿主（提示、动态输入/坐标输入、选项效果、
> 预览颜色），并生成 `status.md`（Web 深检查）、`catalog-status.md`（981 条全量 smoke）
> 与 `native-status.md`（native Wayland 深检查）。当前 **207 条**深检查已运行：Web **207 全 PASS /
> 0 PARTIAL / 0 BLOCKED**；全量 smoke **796/796 PASS**。native（117 条场景）上一次运行为
> **117 PASS**，但本轮 `DIMANGULAR`/`TEXTEDIT` 的 native 深检查 **NOT RUN**（spec 断言已同步，
> 不把 Web 结果当作 native 证据）。`ATTDEF` 已在空白文档通过：`New` 会安装文档化的 `STANDARD` 文字样式（`StyleId(0)`），空白 STYLE 表不再为空；修复由 `attdef_writes_on_a_blank_document_that_carries_the_standard_style` 回归测试固定。`DIMANGULAR` 的首步已建模 `Arc`/`Circle` 方法（+Z 平面曲线派生三点形式；折线与离面曲线按名拒绝）；`TEXTEDIT` 的 Web 深检查改为按实体生产 `position` 做真实指针命中后替换文本（此前的 FAIL 是测量点击了陈旧的画布比例，不是产品拾取缺口）。3D 图元的 chrome 规格是
> `<name>.requires_points` 载荷边界检查，不是创建检查；创建仍由既有 Rust/kernel 契约测试覆盖。
> 本文件仍是**命令名覆盖**的唯一清单，两者不可互相替代。

## 数据来源

- 官方命令索引：<https://help.autodesk.com/view/ACD/2026/ENU/?page=commands>
- 27 个字母页（`3D*` + `A*`–`Z*`；K、Y 官方为空）以及 83 个 `-VARIANT` 独立参考页，
  检索日期 **2026-11-06（UTC）**，全部返回 HTTP 200。
- 官方索引 **981** 条 = **815** 条标准命令 + **83** 条 Express Tools + **83** 条
  `-` 前缀命令行变体（官方不列在 A–Z 索引，但在各自参考页交叉链接）。
- 只含**命令**，不含系统变量；不含 `acad.pgp` 别名（Autodesk 单独发布别名表）。

## 总计

| 指标 | 数量 |
| --- | ---: |
| 官方命令总数 | **981** |
| 完整实现 | **289** |
| 部分实现（有写明的界） | **691** |
| **已实现合计（完整 + 部分）** | **980** |
| 未实现 | **1** |

> **禁止的读法**：上述百分比/计数只是本清单的逐条计数，**不是**「AutoCAD 兼容率」。
> 同名命令的选项、提示顺序、系统变量副作用基本没有逐条对照；`部分实现` 的界之外一律
> 显式 `Unsupported`/`InvalidInput`。

> **2026-11-24 增补（严格收口 B7a：`PYRAMID` 截断 + `DIMREASSOC` 恢复测量值）**：`PYRAMID` 补上 AutoCAD 的 `Top radius` 截断：typed 行扩为 `PYRAMID [INSCRIBED|CIRCUMSCRIBED] <sides> <cx> <cy> <radius> <height> [<top_radius>]`，modeler seam 新增 `PrimitiveSpec::PyramidNgonFrustum`，顶/底两环复用同一 `ngon_ring` 构造（同一个 authored 平面 B-rep 路径，侧面是顶点形式同一平面内的梯形），仍是同一 `AcDb3dSolid`（一条事务/一步撤销；DXF/DWG 导出路径不变）。`top_radius` 须有限且严格落在 `(0, radius)`：`0` 是 AutoCAD 提示的默认顶点形式并映射到既有 `PyramidNgon`，等于底半径是直棱柱按 `pyramid.equal_radii` 拒绝，越界/负值/非有限按 `pyramid.top_radius` 拒绝，全部写前发生。`DIMREASSOC` 从非关联 no-op 变成真实写：对预选中的每个带文字覆盖（`DIMEDIT TEXT` 同一实体字段）的标注清除覆盖、恢复测量值，逐实体报告 `dimreassoc.restored`，无覆盖者报 `dimreassoc.no_override` 且不写，非标注选择按 `dimreassoc.not_dimension` 在写入前拒绝整批；一条事务/一步撤销，无可写时不建事务（`dimreassoc.unchanged`）。`DIMREASSOCIATE` 保持独立的非关联 no-op（不是 `DIMREASSOC` 的别名）。两者按严格口径晋升**完整实现**：`PYRAMID` 仅剩 `Edge` 拾取与已有多边形作底（交互提示属 ADR 全局范围），`DIMREASSOC` 的源对象关联（`DIMASSOC`）与 `DIMREASSOCIATE` 同为全局范围。计入 **289 完整 + 690 部分 / 979 已实现**；证据仅 Linux Rust 契约（含真实 solidcore 的截断 n 边形体与 DXF 往返），GUI/GPU/像素/真机 NOT RUN。

> **2026-11-24 增补（严格三命令收口：`PYRAMID` / `LAYERSTATESAVE` / `LEADER`+`QLEADER`）**：`PYRAMID` 新增 typed 正则 n 边形底（`PYRAMID [INSCRIBED|CIRCUMSCRIBED] <sides> <cx> <cy> <radius> <height>`），顶点环直接复用 `POLYGON`/`POLYGON CIRCUMSCRIBED` 的同一构造数学，经 modeler seam 新增的 `PrimitiveSpec::PyramidNgon` 走既有的 authored 平面 B-rep 写出，仍是同一 `AcDb3dSolid`（一条事务/一步撤销；`pyramid.sides`/`pyramid.radius`/`pyramid.invalid_point`/`pyramid.degenerate_extent` 写前拒绝）。`LAYERSTATESAVE` 新增 `<name>`/`?` 命令行形式，经同一 `LayerStateSave` 路由落到既有会话层状态存储（32 上限/同名替换/空名由语法拒绝不变；无库写、无修订、无历史）。`LEADER`/`QLEADER` 的 typed 形式补上 `CONTENT MTEXT|BLOCK <name>|TOLERANCE`（与 `MLEADER` 同一创建路径与 DXF 往返，文本可为空），`QLEADER` 另补 `ARROW ON|OFF`（逐线 `LEADER_LINE 40` + 覆盖位 16，往返）与 `MAXPOINTS`（`> 2` 按 `mleader.option_max_points`、`< 2` 按 `qleader.invalid_max_points` 拒绝且不写）。三者均**不晋升**：`PYRAMID` 仍缺 `Top radius` 截断（seam 无 truncated spec）与 `Edge`/已有多边形作底（交互拾取），`LAYERSTATESAVE` 仍缺对话框与 DWG 命名层状态表，`LEADER`/`QLEADER` 仍缺注释 `Copy an object`（MULTILEADER 只有 text/none/block/tolerance，无法表达）。故合计仍为 **282 完整 + 697 部分 / 979 已实现**；证据仅 Linux Rust 契约（含真实 solidcore 的 n 边形体与 DXF 往返），GUI/GPU/像素/真机 NOT VERIFIED。

> **2026-11-24 增补（命名视图补全）**：`NEWVIEW` 按严格口径升为**完整实现**：新增 typed `NEWVIEW <name>`（保存当前显示）与 `NEWVIEW WINDOW <name> <x1> <y1> <x2> <y2>`（按世界矩形取景并保存，复用 `ZOOM WINDOW` 的 `framing_rect`/`plan_camera`，不改当前相机），两者都写入 `tables/views.json`，一条事务/一步撤销；无参数仍报告 `newview.needs_name`，对话框属构建级全局范围。`VIEWBACK`/`VIEWFORWARD` 现把 pan/orbit 连续手势按每次手势记入同一个每视口历史（首个命令记录，后续合并；指针抬起/`cancel_tool` 结束；离散命令开启新段），`VIEWFORWARD` 与 `ZOOM PREVIOUS` 共用同一后退/前进历史，不再有独立引擎；二者仍**部分实现**，剩余缺口是：ViewCube 的 `cad_orbit` 拖拽没有结束信号（连续两次拖拽之间若无其它命令会合并），以及 pinch 多点手势没有起止边界、按连续导航不记录。该批计入 **280 完整 + 699 部分 / 979 已实现**；无 GUI/GPU/像素/真机证据。

> **2026-11-24 增补（命名视图持久化）**：`VIEW`/`-VIEW`/`VIEWGO` 三个官方名字按严格口径升为**完整实现**。命名视图从会话内存迁入文档表 `tables/views.json`（`.ymodel` minor **18**，位于块属性 14、`Text.mirrored` 15、GROUP 17 之后（16 现为未用档；二维约束最终落 33）；本批不改写任何既有档位），行内保存相机、2D/3D 模式、切回 2D 的相机、工作平面与活动空间；`VIEW SAVE`/`DELETE` 是一条事务/一步撤销，恢复仍只应用会话相机/空间。DXF/DWG 的 `VIEW` 表经 acadrust 导入导出：源只存世界高度，正交比例按 `height/1000` 显式转换并逐行报告 `import/export.view_camera_approximated`，无布局名的 paper-space 行按 `import.view_paper_space_unresolved` 跳过。`NEWVIEW` 与 `VIEWBACK`/`VIEWFORWARD` 的后续补全见上一条“命名视图补全”。该批计入 **274 完整 + 705 部分 / 979 已实现**；证据仅 Linux Rust 契约，GUI/GPU/像素/真机 NOT VERIFIED。

> **2026-11-24 增补（严格读收口：时间戳/UNITS 读数）**：`document.json` → `variables.document_times` 新增可选的持久化创建/最后更新时间（Unix 秒；未保存或旧档不写键，逐字节兼容）。`SAVE` 的 `.ymodel` 写路径做**一次**时钟读取：快照编码与该次写入相同的实例，写入成功后 live 文档才记录它（失败不推进时间）；打开时由 `cad-db` 读回。`TIME`/`EDITTIME` 报告真实存储值，未保存/旧档按 `time.not_stored`/`edittime.not_stored` 明说；elapsed command time/elapsed timer/活跃编辑时长与本地时区仍具名 NOT TRACKED，因此两者**不晋升**，继续部分实现。`UNITS`/`-UNITS`：存储的 `units_display`（长度格式、角度格式/精度/基准角/旋向）与 `Document.units.decimal_places` 现在真正驱动状态栏坐标、命令窗口回显/日志与测量诊断的排版（Rust 单一 `UnitsDisplay::format_length/format_angle`，React `cad_status.units` + 同一镜像 helper），不再是固定 4 位；`$INSUNITS` 插入缩放与 UNITS 对话框仍是**全局范围**（命令报告按名声明）⇒ 两者按严格口径晋升**完整实现**。计入 **282 完整 + 697 部分 / 979 已实现**；证据仅 Linux Rust/前端契约，GUI/GPU/像素/真机 NOT VERIFIED。

> **2026-11-24 增补（图层选择收口：`LAYCUR` / `LAYMCH` / `-LAYMCH` / `LAYMCUR` / `LAYERPMODE`）**：`LAYCUR`/`LAYMCH` 的实体层写入从「仅模型空间」扩到**模型空间与任一图纸布局的顶层对象**（含顶层 `INSERT`，只改参照自身的 `layer`，块成员不动）；嵌套块成员/块定义成员/子图元仍按名拒绝（无 in-place 块编辑会话，改块定义会影响所有实例）。`LAYMCUR` 改用与 `LAYLCK`/`LAYFRZ` 相同的 `layer_named_by` 规则，接受图纸空间、块定义成员与嵌套拾取的有效层。`LAYERPMODE` 按 AutoCAD 的「存于图纸」语义落到文档头 `document.json` → `variables.layer_pmode`：默认 ON 不写键（旧档逐字节不变），`OFF` 写入 false，一条 header-only revision、无撤销；`LAYERP` 快照推送直接读该文档值，不再有会话副本。五个官方名字因此晋升**完整实现**（`-LAYMCH` 是 `LAYMCH` 的同一实现）。合计 **287 完整 + 692 部分 / 979 已实现**；证据仅 Linux Rust 契约（`laycur`/`laymch`/`laymcur`/`layerpmode`/`layerstate` + 快照往返），GUI/GPU/像素/真机 NOT VERIFIED。

> **2026-12-06 增补（2D 收口与 UI 接线，不改变 979 已实现 / 289 完整 / 690 部分）**：
> `SELECTSIMILAR` 默认改为 AutoCAD `SELECTSIMILARMODE` 130（Layer + Name），新增 Linetype scale / Plot style
> 维度并把块成员按 INSERT 有效图层比较（实体级 plot style 未建模，只比较有效层名）；`SSX FLAG` 实现为 DXF
> 组 66 attributes-follow（含 `Compound` 递归与模板 seed），`THICKNESS`/`VECTOR` 仍具名拒绝；`REVCLOUD` 新增
> typed 坐标构造 `RECT|RECTANGULAR <p1> <p2>`、`POLY|POLYGONAL <p...> [CLOSE] [ARC <n>]`、
> `FREEHAND <p...> [CLOSE] [ARC <n>]`（无坐标形态保持选择派生，`Calligraphy` 仍架构级未实现）；
> `GEOMCONSTRAINT CONCENTRIC` 与两点 `DIMCONSTRAINT ALIGNED|DISTANCE <v>` 接线（两条 LINE 的形式仍具名拒绝，
> 避免端点对漂移）；`CLASSICGROUP` 面板补 create/rename/delete/逐成员 remove/按组选中成员（仍缺口：无
> “把当前选择加入编组”控件，宿主不暴露选择 id）；机械/概念域把 Smart Dimension、Sweep、Section Properties、
> Material/Appearance、Outliner、More mates 从 pending 接到已实现命令或现有托盘。计数不变：`CLASSICGROUP`、
> `SSX`、`REVCLOUD`、`DIMCONSTRAINT`/`GEOMCONSTRAINT` 仍有写明的界。证据仅 Linux Rust/前端契约，
> GUI/GPU/像素/真机 NOT VERIFIED。

> **2026-12-06 增补（2D 收口 II，计数不变）**：`HATCHEDIT` 支持模型空间与图纸布局
> （跨空间/跨布局按 `hatchedit.space_mismatch` 拒绝，块定义 `hatchedit.block_space`；draw-order /
> recreate-boundary / separate-hatch 按空间规划）；`TEXTMASK MASK SOLID` 用既有 `solid_mesh` 生成
> `AcDbSolid` 背景，与 `Wipeout` 共用会话配对，`TEXTUNMASK` 识别两种表示，`3dface` 仍具名拒绝，
> `WIPEOUT FRAME` 接受单数拼写；`QSELECT`/`FILTER`/`GETSEL` 的候选集扩到块实例成员（保留
> `InstancePath`，`LAYER` 用 INSERT 有效层、`SPACE` 用顶层空间、`NAME` 用根块名；循环/深度与
> 100_000 候选预算按 `select_filter.block_expansion`/`select_filter.candidate_budget` 拒绝），
> 成员 ref 对编辑命令仍只读。计数不变：`HATCHEDIT` 仍完整，`TEXTMASK`、`QSELECT`、`FILTER` 仍有写明界。
> 证据仅 Linux Rust 契约，GUI/GPU/像素/真机 NOT VERIFIED。

> **2026-12-06 增补（属性文件与 ViewCube 手势收口，计数不变）**：`ATTOUT <path.csv>` / `ATTIN <path.csv>`
> 接线为真实文件通道——RFC4180 CSV（`block,entity,tag,value`），经宿主 `write_named_file`/`read_named_file`；
> `ATTOUT` 只读、Viewer-legal，`ATTIN` 整文件校验后用一个事务应用（一次修订/一步撤销），未知实体/块/tag、
> 重复行与坏文件写前拒绝；无文件系统按 `unsupported-runtime: attout`/`attin` 拒绝。只接受 `.csv`、
> 不生成 AutoCAD 提取模板、不特判 `constant` 标记，故两者仍为**部分实现**；`ATTEXT`/`EATTEXT`/
> `-EATTEXT` 已于 2027-01-01 接线为真实提取（见下方增补），`-ATTEXT` 保持具名拒绝。`cad_orbit` 新增可选 `phase begin/update/end`：ViewCube 拖拽结束即收口一次
> 导航历史段（`VIEWBACK`/`VIEWFORWARD`），未知 phase 按 `orbit.unknown_phase` 拒绝；pinch 仍无 phase。
> 证据仅 Linux Rust/前端契约，GUI/GPU/像素/真机与其它载体 NOT VERIFIED。

> **2027-01-01 增补（连续导航手势收口，计数不变）**：`probe_input` 的 `pinch` 接受可选 `phase`
> `begin/update/end`（省略 = 旧的无相位连续 pinch；未知 token 按 `pinch.unknown_phase` 拒绝）。一次
> 带相位 pinch 手势（中点平移 + 增量缩放的任意组合）记入**一段** `VIEWBACK`/`VIEWFORWARD` 历史：
> 首个实际相机变化记录手势前视图，后续样本合并，空/无变化不记；`end` 收口且**不动相机**；
> `cancel_tool`/blur/`pointercancel`/丢失 pointer capture 结束段并保留已生效视图与已记录历史。前端
> 双指 pointer pinch、WebKit `gesture*`、`ctrl`+wheel pinch 流都发 `begin/update/end`（`ctrl`+wheel
> 以 500 ms 静默收口一次）。原生指针 drag pan/orbit 仍由 `pointer_down`/`pointer_up`/`pointer_cancel`
> 自括边界，指针抬起即收口一段。单次 wheel 刻度（含轮滚突发）维持既有“连续导航不记历史”规则；
> 离散 `ZOOM<factor>`/`ZOOMIN`/`ZOOMOUT` 仍各记一段。剩余边界：无 `phase` 的 pinch（旧前端、Linux GTK
> 原生触控板 `NativePinch`）仍不记历史。证据仅 Linux Rust/前端契约，GUI/GPU/像素/真机与其它载体
> NOT VERIFIED。

> **2027-01-01 增补（经典属性提取 `ATTEXT` / `-EATTEXT` / `EATTEXT`，计数不变）**：`ATTEXT <path>
> [CDF|SDF|DXF] [TEMPLATE <path>]`、`-EATTEXT` 与 `EATTEXT` 由具名拒绝变为真实只读提取（Viewer-legal，
> 无事务/无修订/无 undo）：从预选顶层 `INSERT` 提取已存属性值，经宿主 `write_named_file` 写输出文件、
> 模板经宿主 `read_named_file` 读取，无文件系统按 `unsupported-runtime: attext` 拒绝。无模板 CDF 复用
> ATTOUT 的 `block,entity,tag,value` RFC4180 CSV（本仓有界扩展）；带 `TEMPLATE` 的 CDF/SDF 用官方
> 模板行 `field_name Cwww000|Nwwwddd`（每 INSERT 一条记录，C 字段单引号且左对齐空格填充，N 字段按
> 小数位且右对齐，缺 tag 按字段类型填空格或零），模板字段按模板顺序输出。**R62 增补**：`DXF` 不再
> 拒绝，写出**本仓有界的 ASCII DXF 提取子集**（`AC1015` HEADER + ENTITIES 段，每条选中 INSERT 的
> 官方记录类型 `INSERT`（组 5 句柄、8 图层、66=1、2 块名、10/20/30 插入点、41/42/43 比例、50 旋转）/
> 每条属性 `ATTRIB`（1 值、2 tag、70=0）/ `SEQEND`，以 `ENDSEC`/`EOF` 结束，CRLF 与三位右对齐组码；
> 无模板按存储顺序输出全部已存属性，带 `TEMPLATE` 时属性 tag 字段按模板顺序选择/排序 ATTRIB 并对
> 缺 tag 按 CDF/SDF 规则填空，`BL:` 字段不追加 ATTRIB；组 5/`BL:HANDLE` 优先源 DXF 句柄否则十进制稳定
> 实体 id；单引号是普通文本，CR/LF/NUL 与非有限块属性按 `attext.value` 拒绝；输出含 `SECTION/ENTITIES`
> 包装、不含块定义/表/对象，**不冒充 AutoCAD `.dxx` 裸实体流字节兼容**）；模板支持 15 个官方 `BL:` 块
> 字段（`BL:NAME`/`BL:HANDLE`/`BL:LAYER` C，`BL:LEVEL`/`BL:X`/`Y`/`Z`/`BL:NUMBER`/`BL:ORIENT`/
> `BL:XSCALE`/`YSCALE`/`ZSCALE`/`BL:XEXTRUDE`/`YEXTRUDE`/`ZEXTRUDE` N，按 INSERT 放置变换、图层表与源
> 句柄取值；`BL:LEVEL`/`BL:NUMBER` 恒为 1）与属性 tag 混排按模板顺序输出，未知/类型不符 `BL:` 字段、
> 只有 `BL:` 没有属性 tag 的模板仍按 `attext.template` 拒绝。**R63 增补**：模板支持 CDF 指令
> `C:QUOTE <char>`（字符字段引号字符，默认 `'`）与 `C:DELIM <char>`（字段分隔符，默认 `, ` 逗号+空格；
> 设置后以该单字符直接分隔、不再加空格），位置任意、全局生效、各至多一次、不计入 256 字段上限、不满足
> 属性 tag 要求（仅 `BL:` 或仅指令模板仍拒绝）；缺参数/空白/多字符/多余文本/控制字符/重复/生效引号=分隔符/
> 未知 `C:` 指令按 `attext.template` 拒绝。CDF 字符值含生效引号字符（默认 `'`；`C:QUOTE` 后原单引号变
> 普通文本）或数值文本含生效分隔符（官方约束）按 `attext.value` 拒绝，字符值内分隔符因带引号是普通文本；
> 无指令时默认 CDF 输出与 R61/R62 字节逐字相同，无模板 CDF（ATTOUT 同字节 CSV）不受影响；SDF（固定宽、
> 无引号/分隔符）与 DXF（组码对）校验后忽略指令。SDF 无模板按 `attext.template_required`，坏模板/缺值/
> 超宽/坏路径/选择规则/写失败均按 `attext.*` 写前拒绝零写入。不特判 `constant`；无对话框/交互提示。
> `-ATTEXT` 保持 `-attext.unsupported` 具名拒绝。三者仍为 **部分实现**（有界），计数不变
> （289 完整 + 691 部分 / 980 已实现）。证据仅 Linux Rust/前端契约；
> GUI/GPU/像素/真机与其它载体 NOT VERIFIED。

> **2027-01-01 增补（图层状态管理器状态投影与摘要，计数不变）**：`cad_status` 新增 additive 可选块
> `layerStates: { states: [{ name, description, layerCount, restoreMask? }], capacity: 32 }`，由
> `CadSession::snapshot` 从会话 store（`SessionState::layer_states`）按保存顺序投影：live 会话恒输出
> （空 store 为真实 `states: []` + `capacity: 32`），无会话（probe/unsupported）省略块；store 不记录
> 当前状态名，故块不带 `current`，管理器保留中性占位。图层特性管理器工具栏的 Layer States Manager
> 对话框在既有名称/空间/描述列下新增每行「层数 + 恢复掩码」摘要（来自 `cad_status.layerStates`，块
> 缺省时回退 `cad_layer_states` 行），并在 32 上限时显示上限提示；既有 New/Update/Edit/Rename/Delete/
> Import/Export/Restore 与两步确认删除继续经共享 `LAYERSTATE`/`LAYERSTATESAVE` 命令漏斗，无新宿主
> wire 命令。证据仅 Linux 静态/契约（本轮未运行 cargo/npm），GUI/GPU/像素/真机 NOT VERIFIED。
> **2027-01-01 增补（R62 `PUBLISH` PDF/DSD 有界批量发布，计数不变）**：`PUBLISH` 从整命令具名拒绝
> 改为真实有界的 PDF 子集（仍为**部分实现**，计数不变）：`PUBLISH PDF <path.pdf> [layout...]` 按
> 给定顺序（省略布局时按布局表顺序发布全部非空纸面布局并跳过空布局；Model 行永不成为页面）经
> `export_pdf_layouts`/`export_pdf_layouts_selected` + `plan_plot_for_record` 生成一个多页 PDF，每页
> 按该布局 PLOTSETTINGS 的纸尺寸/边距/旋转/比例，经宿主 `write_named_file` 原子写盘（无文件系统
> `unsupported-runtime: publish`）；`PUBLISH DSD <path.dsd> PDF <path.pdf>` 仅发布 DSD 中确认属于
> 当前打开 `.dwg`、Setup 为空、非 model/非空且不重复的布局（按 DSD 顺序；`[Target]`/发布选项不应用、
> 无 `.csv` 日志；外部 DWG 按 `publish.dsd.foreign_dwg` 拒绝）。只读不改图（无事务/无修订/无 undo，
> Viewer-legal）；每批**同步上限 64 页**（`cad_host::save::MAX_PDF_LAYOUT_PAGES`，超出写前按
> `publish.page_budget` 拒绝，无 worker/进度/取消，不伪装进度）；未知/重复/空/Model 布局、无文档、
> 写失败均为命名拒绝且零写入。chrome 裸 `PUBLISH` 打开 Publish Sheets 对话框（提交
> `PUBLISH PDF ...`），宿主裸 `PUBLISH` 成为只读报告 `publish.needs_payload`（不再是
> `publish.unsupported`）；`-PUBLISH`/`AUTOPUBLISH` 及 DWF/DWFx/BP3/多文档/后台/日志/绘图仪形式
> 保持具名拒绝。证据仅 Linux Rust 契约与既有前端契约；本轮完整 cargo/npm 测试 **NOT RUN**（见
> `docs/validation-publish-r62.md`），GUI/GPU/像素/真机与其它载体 NOT VERIFIED。

## 状态口径

- **已实现**：可键入的命令路径存在，行为落库/落会话状态；未支持选项显式拒绝。
- **部分实现**：命令可用，但有下表写明的界；界之外显式拒绝。
- **未实现**：键入该名得到 `command.unsupported`（或 chrome 不承认该名字）。
- **同名不同义**：`TRACE`（AutoCAD 2026 是协作追踪；本项目同名命令是旧式宽线带）**不计**为已覆盖，
  表中状态写成「未实现（同名不同义）」并注明。（`MEASURE` 自 2026-12-19 起按官方语义真实化——
  沿对象按间距放点——已计入部分实现；测量入口的真实名字是 `DIST`/`AREA`/`MEASUREGEOM`。）

> **2026-11-24 UI 接线（不新增官方 AutoCAD 命令名）**：`cad2d` 的 AutoCAD 2024 参考功能区补齐已实现命令的
> 入口——View→视口（`VPORTS`/`MVIEW`/`VPCLIP`/`VPMAX`/`VPMIN`/`VPSCALE`/`LAYVPI`）、
> View→坐标（`UCSICON`）、Insert→内容（`TOOLPALETTES`）、Annotate→注释缩放（`SCALELISTEDIT`），
> 以及 chrome-local 的 `DOMAIN` 命令。无实现的参考面板继续 `pending`；这不改变 981 条的
> 实现状态计数，也没有运行/像素证据（`autocad-structure` 契约测试锁定接线）。

> **2026-11-24 增补（严格会话令牌收口：`FINDINCLUDE`/`MULTIPLE`/`TFRAMES`）**：`FINDINCLUDE` 不再是死设置——会话令牌 `find_include` 直接决定 `-FIND`/`FIND` 的块通道：ON 搜索块定义与已加载外部参照物化出的块（按 `external reference 'NAME'` 命名），OFF 只搜模型空间/图纸布局并在报告写明排除；未加载或无块的参照无论令牌如何都按名与状态（`missing` 等）列为未搜索来源。`MULTIPLE` 的重复循环接到唯一捕获确认漏斗：每次成功确认后重开同一绘图/编辑捕获（`multiple.repeated`），`Esc`/`CANCEL` 停止，重开失败 `multiple.repeat_failed`，512 次守卫 `multiple.repeat_limit`；一次性/测量命令无捕获可重开，按名 `multiple.not_repeatable` 拒绝且不武装。`TFRAMES` 经 `DisplaySettings::frames_visible` 到达派生批次：ON 显示光栅图像边框（并按 `WIPEOUTFRAME` 显示遮罩边框），OFF 同时隐藏两者而 WIPEOUT 仍遮罩、图像仍绘制纹理；外部参照边框未建模（xref 是展开块几何），按名声明。三者均为会话状态，无库写/修订/历史。`HIGHLIGHTNEW` 仍为**部分实现**：渲染器只有选中/悬停/隐藏三个 in-stream 位，新对象高亮需要新增第四位与各管线着色（或新增绘制通道），本轮不加，标志不消费。计入 **264 完整 + 715 部分 / 979 已实现**；证据仅 Linux Rust 契约，GUI/GPU/像素/真机 NOT VERIFIED。

> **2026-11-24 增补（严格 2D 收口）**：`TEXTALIGN`（`SETSPACING`/`CURRENTVERTICAL`/`CURRENTHORIZONTAL`）、`TCIRCLE`（`SLOT`/`OFFSET`/`CONSTANT`）、`DONUT`（填充圆盘/环）、`HATCHGENERATEBOUNDARY`（图纸布局 hatch）、`ADDSELECTED`（ARC/POLYLINE/INSERT）、`GETSEL`（COLOR/LINETYPE/SPACE）、`MEASUREGEOM VOLUME`（单一体精确 body 路径）、`CENTERMARK`（可配置臂长）、`CENTERLINE`（延伸/间隙）九个命令按严格口径升为**完整实现**；`CENTERMARK`/`CENTERLINE` 的产出是普通 `LINE`（非关联为声明边界，与 `DIMCENTER` 同类）。计入 **213 完整 + 766 部分 / 979 已实现**；窗口/GPU/像素/真机证据仍 NOT VERIFIED。

> **2026-11-24 增补（严格 2D 收口 II，`CHPROP`/`BREAKATPOINT`）**：`CHPROP` 与 `BREAKATPOINT` 按严格口径升为**完整实现**。`CHPROP` 从「移到当前层 + 重置 ByLayer」改为**typed 属性列表**（`layer`/`color`/`linetype`/`lineweight`/`transparency`，与 `SETENTITYPROPERTY` 共用 `PropertyValue` 语法与 `plan_entity` 应用器），模型空间与图纸空间直取实体、一条事务/一步撤销，未建模属性（`text`/thickness/material/plot style/linetype scale）**按名拒绝**；`CHANGE` 用同一属性写路径，但 AutoCAD 的 change-point 分支仍未实现，保持部分。`BREAKATPOINT` 从 LINE/ARC/开放 LWPOLYLINE 扩到 CIRCLE、整椭圆/椭圆弧、开放 SPLINE 与闭合 LWPOLYLINE：开放曲线拆两段，闭合环在断点开成单段整圈弧（单点无法留下两段非退化片段）；闭合 SPLINE（需旋转节点域）与其它非曲线种类**按名拒绝**。`FLATTEN` 扩到竖直 INSERT（只移动插入点 z 与属性文字 z，块定义不改；成员非平或放置倾斜按名拒绝）以及 TEXT/SHAPE/MASK/XY 平面 IMAGE/COMPOUND，`MESH`/`Body3d`/派生显示的 DIMENSION/HATCH/MULTILEADER/TABLE 仍按名拒绝，故保持部分。
>
> **2026-11-24 增补（严格 2D 收口 III，参照编辑族）**：`REFEDIT`、`-REFEDIT`、`REFSET` 与 `REFCLOSE` 按严格口径升为**完整实现**。`REFCLOSE SAVE` 不再只回写几何：成员的**图层**取克隆、**绘图次序**由克隆在模型空间的相对序在既有成员槽位上置换（未编辑成员与隐藏成员不动，宿主对象的模型空间次序不直接抄进块）、变更的**渲染属性**（颜色/线型/线宽/透明度）随同一次显示写入回写，成员自身不会继承克隆的块/可见性归属；`REFSET ADD` 的宿主对象在 `SAVE` 时仍是**移入**（同 id），`REMOVE` 仍在 `SAVE` 时删除原成员、模型空间副本保留，二者都只是会话状态；嵌套 INSERT 成员按引用保留（提取合成放置、写回合成逆变换），嵌套实例选择是稳定 `refedit.nested` 拒绝；动态可见性下隐藏成员不提取且描述符保留，`REFSET REMOVE` 删除受控成员时把其 id 从 `member_entities` 与各状态中剪除（不留悬空 id）。仅剩参照淡显/锁定显示概念、交互拾取/`Save/Discard` 提示与外部参照编辑子系统（本构建无 xref 会话）等构建级全局范围。
>
> **2026-11-24 增补（严格 2D 收口续）**：`HATCH`/`-HATCH` 的支持域（`Circle`/完整 `Ellipse`/闭合 `Polyline`/`LINE`+`ARC` 边链；solid/user-defined/predefined/gradient 四种会话填充与 `PATTERN`/`PATTERNFILE` 两种命令名通道）已无剩余拒绝路径，契约测试逐组合证明——仅剩创建期**关联性**与实时预览/对话框，二者都是构建级全局范围。`IMAGEATTACH` 新增可选的 `[<rotation_deg>]`（绕 `+Z` 逆时针、烘进 `u`/`v` 基）与**活动图纸布局**目标（走布局自身 draw-order 的实体写入路径；`Block` 定义 `imageattach.block_space`、失效布局 `imageattach.unknown_layout` 按名拒绝）。`VPSYNC` 新增可选的**0 基**主视口索引（`VPSYNC [<master>]`，默认 `0`；越界 `vpsync.master_out_of_range`、不 clamp、一条事务/一步撤销）。`HATCH`、`-HATCH`、`IMAGEATTACH`、`VPSYNC` 四个官方名字晋升为**完整实现**。
>
> **2026-11-24 增补（严格报告收口）**：`BCOUNT` 扩到**整图**（模型空间 + 各图纸布局）与选择集作用域，块定义内嵌套参照按名报告不计数（AutoCAD 同限），Select objects 交互提示属 ADR 全局范围；`DBLIST` 列出块定义成员与全部三个已建模空间，XDATA/扩展字典/字典/代理对象不保留并按名报告；`JULIAN` 新增 `JULIAN <YYYY-MM-DD>`（也接受 `YYYY/MM/DD`，可跟 `[T ]HH:MM[:SS]`）日历转儒略日形式，非法日期按 `julian.invalid_date` 拒绝；`PAGESETUP`/`-PAGESETUP` 的 typed 写入与拒绝契约补齐后晋升（唯一残留绘图仪/CTB/STB 属 ADR 全局范围）。`ALIASEDIT` 的 `ADD`/`REMOVE` 补上宿主 `preference.json` 根键 `commandAliases` 持久化（跨会话恢复；写入失败按 `aliasedit.not_persisted` 回滚；失效/冲突的持久行启动时按名丢弃并记诊断）后晋升；`SYSVARMONITOR`（无后台通知、不持久化）仍有真实缺口，保持**部分实现**。四批合计计入 **254 完整 + 725 部分 / 979 已实现**；2026-11-24 另将 `MIRROR`/`EXPLODE` 晋升为**完整实现**（`MIRRTEXT=1` 字形镜像位与 `EXPLMODE` 会话通道），合计 **256 完整 + 723 部分 / 979 已实现**；证据仅 Linux Rust 契约，GUI/GPU/像素/真机 NOT VERIFIED。

> **2026-11-24 增补（严格图层状态收口，`LAYERP`/`LAYWALK`）**：`LAYERP` 的快照不再是“仅覆盖”：每次真实图层设置改动前记录**会话覆盖 + 层表属性的改动前行**（`off`/`frozen`/`locked`/colour/linetype/lineweight/transparency/plottable），恢复经与其它图层写相同的 `LayerPatch` 路径，**一条事务/一步撤销**；纯覆盖步仍不写库/不升 revision，16 步上界与“仅真实改动前压栈”不变，`LAYERSTATE RESTORE` 的多行写入也计为一步。`LAYWALK` 的 typed 输入补齐**层名通配过滤**（`*`/`?`，复用 `-LAYER ?` 的同一大小写不敏感规则；零匹配按 `layers.walk.unknown_filter` 拒绝且不写任何覆盖），对话框/逐对象 walk 属交互 chrome。`LAYERSTATE` 仍是**部分实现**：会话内 32 个命名快照、RESTORE 多行一条事务/一步撤销，但没有 DWG 命名层状态表持久化（不新增表）。两者晋升后计入 **252 完整 + 727 部分 / 979 已实现**；证据仅 Linux Rust 契约（`layerp`/`layerstate`/`laywalk`），GUI/GPU/像素/真机 NOT VERIFIED。

> **2026-11-24 增补（严格收口 III：元数据/系统变量/单位/安装信息/页面设置）**：`DWGPROPS` 从只读报告扩成真实文档摘要（`title`/`author`/`subject`/`keywords`/`comments` + 自定义属性；一条命令一次 revision、header-only `ChangeSet`、无 undo patch；空值清除；值有长度/NUL 界；`document.json` → `variables.metadata` 只在非空时写出，旧档逐字节不变），并补一条 `.ymodel` 快照往返契约后晋升**完整实现**（无对话框属全局范围；DXF/DWG 导出器不携带摘要信息，属连接器边界）。`SYSVDLG` 新增 `<name>` 读取、`<name> <value>` 编辑、`SAVE|RESTORE <file.json>`（版本化 `yacr.sysvar` JSON，宿主 named-file 桥；不是 AutoCAD `.svf`；未建模变量按名字拒绝；文件未知变量/重复名/非法值在写入前整体拒绝；多条 header 值经 `apply_header_values` 落在同一 revision）后晋升**完整实现**（无交互对话框属全局范围；无值变量在保存时省略，恢复不清空）。`UNITS`/`-UNITS` 现在真实写入声明单位与线性小数位（`Document.units` 一条 header revision，无 undo patch），并读取实时值而不是写死的「4 位小数」；角度格式/精度/方向与长度 *format* 表未建模，保持**部分实现**。`ACADINFO` 报告扩到真实目标 OS/架构、文档单位/精度与应用域，并显式报告「不写信息文件」；许可证/硬件/模块枚举属全局范围，保持**部分实现**。`PSETUPIN`/`-PSETUPIN` 更正为「同图纸内复制已存 `PLOTSETTINGS`」的真实边界；跨文件导入没有可用的源文档页面设置提取路径（宿主文件桥只能读字节，`cad-app` 无 DWG/DXF/DWT 页面设置读取），因此两者都保持**部分实现**（`-PSETUPIN` 从完整降回部分，原状态过度声明）。上述批次合计计入 **264 完整 + 715 部分 / 979 已实现**；仅 Linux 契约测试，GUI/GPU/像素/真机 NOT VERIFIED。
>
> **2026-11-24 增补（严格报告收口）**：`BCOUNT` 扩到**整图**（模型空间 + 各图纸布局）与选择集作用域，块定义内嵌套参照按名报告不计数（AutoCAD 同限），Select objects 交互提示属 ADR 全局范围；`DBLIST` 列出块定义成员与全部三个已建模空间，XDATA/扩展字典/字典/代理对象不保留并按名报告；`JULIAN` 新增 `JULIAN <YYYY-MM-DD>`（也接受 `YYYY/MM/DD`，可跟 `[T ]HH:MM[:SS]`）日历转儒略日形式，非法日期按 `julian.invalid_date` 拒绝；`PAGESETUP`/`-PAGESETUP` 的 typed 写入与拒绝契约补齐后晋升（唯一残留绘图仪/CTB/STB 属 ADR 全局范围）。`ALIASEDIT` 的 `ADD`/`REMOVE` 补上宿主 `preference.json` 根键 `commandAliases` 持久化（跨会话恢复；写入失败按 `aliasedit.not_persisted` 回滚；失效/冲突的持久行启动时按名丢弃并记诊断）后晋升；`SYSVARMONITOR`（无后台通知、不持久化）仍有真实缺口，保持**部分实现**。三批合计计入 **250 完整 + 729 部分 / 979 已实现**；证据仅 Linux Rust 契约，GUI/GPU/像素/真机 NOT VERIFIED。

> **2026-11-24 增补（严格报告收口）**：`BCOUNT` 扩到**整图**（模型空间 + 各图纸布局）与选择集作用域，块定义内嵌套参照按名报告不计数（AutoCAD 同限），Select objects 交互提示属 ADR 全局范围；`DBLIST` 列出块定义成员与全部三个已建模空间，XDATA/扩展字典/字典/代理对象不保留并按名报告；`JULIAN` 新增 `JULIAN <YYYY-MM-DD>`（也接受 `YYYY/MM/DD`，可跟 `[T ]HH:MM[:SS]`）日历转儒略日形式，非法日期按 `julian.invalid_date` 拒绝；`PAGESETUP`/`-PAGESETUP` 的 typed 写入与拒绝契约补齐后晋升（唯一残留绘图仪/CTB/STB 属 ADR 全局范围）。`ALIASEDIT` 的 `ADD`/`REMOVE` 补上宿主 `preference.json` 根键 `commandAliases` 持久化（跨会话恢复；写入失败按 `aliasedit.not_persisted` 回滚；失效/冲突的持久行启动时按名丢弃并记诊断）后晋升；`SYSVARMONITOR`（无后台通知、不持久化）仍有真实缺口，保持**部分实现**。四批合计计入 **254 完整 + 725 部分 / 979 已实现**；证据仅 Linux Rust 契约，GUI/GPU/像素/真机 NOT VERIFIED。
>
> **2026-11-24 增补（严格 2D 收口 IV，`XPLODE`）**：`XPLODE` 按严格口径升为**完整实现**。在既有 EXPLODE 一级块分解之上补齐 AutoCAD 的 `All/Color/LAyer/LType/LWeight/Inherit from parent block/Explode` 控制：`layer`/`color`/`linetype`/`lineweight` 经与 `CHPROP`/`SETENTITYPROPERTY` 共用的 `plan_entity` 属性应用器写入每个子实体；`Inherit` 把块成员 layer 0 归到参照图层，并把 `ByBlock` 颜色/线型/线宽/透明度按参照的实际值（显式或参照图层的表行）解析；块属性值按 AutoCAD 的 XPLODE/EXPLODE 行为丢弃，块定义的 `ATTDEF` 作为普通实体产出（`BURST` 才是保值命令），成功诊断报告丢弃数量。块参照是唯一输入域（与 `BURST` 相同的一级块范围）；`transparency`/`ltscale`/`thickness`/`material`/plot style 按名拒绝，`Inherit` 与显式属性列表互斥；非均匀放置/冻结层/XREF 按名拒绝；`Individually` 交互提示不提供（全局交互范围）。一条事务/一步撤销。`TOLERANCE` **不晋升**：其分解本身是声明式表示，但单元格语法仍是 `|` 分隔的 ≤6 个纯文本格，未实现 AutoCAD 对话框的槽位语义（两个公差槽、三个基准槽、投影高度、基准标识）与 GDT 符号字体、`%%v`、`^J` 语法（新增 `tolerance.gdt_symbol`/`tolerance.multiline`/`tolerance.dxf_separator` 具名拒绝），故保持部分。上述批次合计计入 **267 完整 + 712 部分 / 979 已实现**；证据仅 Linux Rust 契约，GUI/GPU/像素/真机 NOT VERIFIED。

> **2026-11-24 增补（严格编组持久化，`GROUP`/`-GROUP`/`UNGROUP`/`GROUPEDIT`）**：编组不再只存在于会话，`cad-db` 新增持久表 `tables/groups.json`（行序列号、名字、描述、DXF selectable 标志、有序成员实体 id），`FORMAT_MINOR` **17**（14 = 块属性、15 = `Text.mirrored`；16 现为未用档，二维约束最终落 33；不改旧档号）。`GROUP`/`-GROUP`/`UNGROUP`/`GROUPEDIT` 的 create/delete/rename/add/remove/list 全部走 `DrawingDatabase::apply_group_changes`：一条事务、一次 revision、一步撤销，`ChangeScope.tables = {Groups}`；名字大小写不敏感与 64 上限拒绝保留。DXF/DWG 按 `AcDbGroup` 导入/导出，名字经 `ACAD_GROUP` 字典往返，描述/selectable 保留；未写出的成员（v1 图纸空间延后）按 `export.group_member_not_written` 具名报告，组本身不丢。上述批次合计计入 **271 完整 + 708 部分 / 979 已实现**；`CLASSICGROUP` 面板仍只读（列出持久编组与成员 id，无面板内 create/delete/rename/add/remove 控件，按组替换选择无宿主通道），保持部分实现。证据仅 Linux Rust 契约（cad-app/cad-db/cad-store-zip/cad-connector-acadrust），GUI/GPU/像素/真机 NOT VERIFIED。
>
> **2026-11-24 增补（严格单位/信息文件收口）**：`UNITS`/`-UNITS` 在既有 `<unit> <precision>` 之外补齐 Units 对话框里可存放的文档级设置：长度 *format*（`LENGTH scientific|decimal|engineering|architectural|fractional`）、角度格式/精度（`ANGLE decimal|dms|gradians|radians|surveyors <0..=8>`）与方向/基准角/旋向（`ANGLE DIRECTION east|north|west|south|other [<degrees>] [CW|CCW]`）。设置写入 `document.json` → `variables.units_display`（仅非默认值写出，旧档逐字节不变），与声明单位同命令时只升 **一条 revision / header-only `ChangeSet` / 无 undo patch**；空补丁、越界精度与非有限基准角在写入前按名拒绝。两者仍为**部分实现**：设置已落库并报告，但坐标/测量读数仍用固定小数位、尚未按存储的长度/角度格式重排，`$INSUNITS` 插入缩放语义与 UNITS 对话框（宿主 UI）未建模。`ACADINFO` 新增 `ACADINFO <file.json>`，经宿主 named-file 桥写出 **版本化 `yacr.acadinfo` v1 JSON**（产品/版本/构建/目标 OS/架构 + 文档 id/修订/实体数/单位/精度/应用域；`notCollected` 明列许可证/硬件/模块），非 `.json` 目标与无文件 sink 的宿主按 `acadinfo.*` 拒绝，裸命令报告同一快照 ⇒ 晋升**完整实现**（许可证/硬件/模块枚举属全局范围；不写任何时间戳）。`TIME`/`EDITTIME` **不晋升**：`document.json` 没有创建/更新时间字段，新增字段属新持久化 schema 且每次 revision 都需要写路径时钟，本轮不发明值，两者继续显式 `time.not_tracked`/`edittime.not_tracked`。
>
> **2026-11-24 增补（严格 2D 收口 V：`CDORDER`/`BTRIM`/`BEXTEND`/`DIMROTATED`）**：四个命令按严格口径升为**完整实现**。`CDORDER` 不再只重排模型空间：按**绘制顺序范围**（`SpaceId`：模型空间、每个图纸布局、每个块定义，与 `HATCHTOBACK`/`DRAWORDER` 同一范围模型）逐范围按颜色索引升序重排，空选择=全图所有范围、选择只动所选行所在的范围，保留候选占用的槽位，一条事务/一步撤销。`BTRIM`/`BEXTEND` 改用**与独立 `TRIM`/`EXTEND` 同一条目标派发**（`plan_trim_target`/`plan_extend_target`）：`BTRIM` 支持 LINE/ARC/CIRCLE/ELLIPSE（含椭圆弧）/开放或闭合 LWPOLYLINE/SPLINE/HATCH（HATCH 经 loop、LWPOLYLINE 经共享链模型），`BEXTEND` 支持 LINE/ARC/椭圆弧/开放 SPLINE；无交互拾取时 TRIM 侧取曲线（或 HATCH loop）的弧长中点、EXTEND 侧取终点；首个选中 INSERT 的成员几何仍是边界；一条事务/一步撤销，不可规划的目标按名拒绝且不写。`DIMROTATED` 补上**文字覆盖**（与 `DIMEDIT TEXT` 同一实体字段和校验，`dimrotated.bad_text`）与**对象选择形式**（开放 LINE/ARC/椭圆弧/SPLINE/LWPOLYLINE 取两端点，CIRCLE/整椭圆取尺寸线方向的两个极值点并拒绝倾斜平面），交互角度/对象提示属全局交互范围；仍为非关联。上述批次合计计入 **279 完整 + 700 部分 / 979 已实现**；证据仅 Linux Rust 契约，GUI/GPU/像素/真机 NOT VERIFIED。

## 下一批 100 条命令实施计划与进度（2026-11-07）

> **这是排期与范围记录，不是验收。** 每条命令落地时必须在本文与 `docs/compatibility.md`
> 写明真实边界；“已实现/部分实现”只表示命令路径存在且有契约测试，不表示与 AutoCAD 行为等价，
> 也没有 GUI/GPU/像素/真机/vendor 证据。

> **进度（2026-11-07）**：**99/100 计入官方覆盖** + **1 条同名不同义不计入**。
> 官方清单从 123 提升到 **222 已实现（50 完整 + 172 部分）/ 759 未实现**。
> 100 个名字中 `TRACE` 是 AutoCAD 2026 的协作追踪，本构建同名命令是旧式宽线带，
> 按“同名不同义”排除（当时与 `MEASURE` 同一口径；`MEASURE` 已于 2026-12-19 按官方语义真实化）。

> **2026-11-08 增补**：`CLOSE` 以“关闭当前唯一文档”的部分实现计入

> **2026-11-09 增补（pilot）**：`QTEXT`/`FILL`/`TFRAMES`/`REGENAUTO`/`ISODRAFT` 五个会话令牌（无渲染器效果，如实标为部分）与 `BCOUNT`/`COUNT`/`EDITTIME`/`JULIAN`/`XLIST` 五个只读报告计入 **233 已实现（50 完整 + 183 部分）/ 748 未实现**；全部 Viewer-legal、无事务/修订/历史。

> **2026-11-09 增补（Wave 2）**：`DRAGMODE`/`APERTURE`/`ISOPLANE`/`HIGHLIGHTNEW`/`TRAYSETTINGS`/`TEXTSCR`/`GRAPHSCR`/`FINDINCLUDE`/`FINDMATCH`/`REVCLOUDPROPERTIES` 十个会话令牌（无渲染器消费，两个只读形式明说设置器未实现）、`SYSVARMONITOR`/`SYSVDLG`/`VTOPTIONS`/`ALIASEDIT`/`WHOHAS`/`ACADINFO`/`PTYPE`/`SCALELISTEDIT` 八个只读报告，以及 `HYPERLINKOPTIONS`…`MVSETUP` 十二个**具名拒绝**（`CadError::Unsupported` + 稳定原因串，不写库/不升修订/不入历史）计入 **263 已实现（50 完整 + 213 部分）/ 718 未实现**；全部 Viewer-legal。具名拒绝是「命令路径存在且如实拒绝」的部分实现，不是可用功能。

> **2026-11-09 增补（Wave 3）**：`MSPACE`/`PSPACE` 两个会话空间切换（复用现有 `MODEL`/`SPACE` 路径，无第二套空间权威；`PSPACE` 无图纸布局时 `pspace.no_layout`）、`STYLE`/`-STYLE` 文字样式只读列表、`MLEADERSTYLE` 多重引线样式只读列表、`BLOCK?` 块定义只读列表（复用 `XLIST` 的 `drawing.blocks()`），以及 `DIMREASSOC`/`DIMREASSOCIATE` 两个非关联 no-op 报告；另加 `DIMJOGGED`…`CONSTRAINTSETTINGS` 二十二个**具名拒绝**（`CadError::Unsupported` + 稳定原因串，不写库/不升修订/不入历史）计入 **293 已实现（50 完整 + 243 部分）/ 688 未实现**；全部 Viewer-legal。具名拒绝是「命令路径存在且如实拒绝」的部分实现，不是可用功能。
> **2026-11-09 增补（Wave 4）**：`CENTERMARK`/`CENTERLINE`/`NCOPY`/`COPYTOLAYER`/`-COPYTOLAYER`/`CDORDER`/`FLATTEN`/`XPLODE`/`BTRIM`/`BEXTEND`/`CHANGE`/`CHPROP` 十二个**真实选择式 2D 编辑**（复用既有创建漏斗、`plan_trim`/`plan_extend`、`plan_entity` 与 EXPLODE 路径；均为 Work-only，一条事务/一步撤销；各自写明部分边界），以及 `BSCALE`…`CHSPACE` 十八个**具名拒绝**（`CadError::Unsupported` + 稳定原因串，不写库/不升修订/不入历史）计入 **323 已实现（50 完整 + 273 部分）/ 658 未实现**。具名拒绝是「命令路径存在且如实拒绝」的部分实现，不是可用功能。
> **2026-11-09 增补（Wave 5）**：`ATTDISP` 一个会话令牌（默认开；不写图/不升修订；Wave 5 当时无块属性模型，2026-11-24 后已落地，见 `ATTDEF`/`ATTDISP` 当前行），`BATTMAN`/`BATTORDER` 两个块定义只读列表（复用 `drawing.blocks()`，并明说 `*.attributes_not_modeled`），`XREF`/`-XREF`/`EXTERNALREFERENCES` 三个外部参照**导入期溯源**只读报告（真实读取 `drawing.external_references()`，不虚构行；`EXTERNALREFERENCES` 另报 `palette_not_implemented`），`EXTERNALREFERENCESCLOSE` 一个具名 no-op（无选项板可关）；另加 `ATTDEF`…`CLASSICXREF` 二十三个**具名拒绝**（`CadError::Unsupported` + 稳定原因串，不写库/不升修订/不入历史）计入 **353 已实现（50 完整 + 303 部分）/ 628 未实现**；全部 Viewer-legal。具名拒绝是「命令路径存在且如实拒绝」的部分实现，不是可用功能。
> **2026-11-09 增补（Wave 6）**：`DWGLOG`/`LOGFILEON`/`LOGFILEOFF` 三个名字共用**一个会话图形日志令牌**（默认关；本构建不写日志文件、不写图/不升修订），`DWGPROPS` 一个只读文档报告（文档 id/修订/实体数；标题、作者、自定义特性**未建模**），`DWFFORMAT`/`EXPORTPDF` 两个**只读能力报告**（DWF/DWFx 不导出；PDF 由宿主经 `PLOT` 负责，二者都不是错误）；另加 `SAVEALL`…`AUTOPUBLISH` 二十四个**具名拒绝**（`CadError::Unsupported` + 稳定原因串，不写库/不升修订/不入历史）计入 **383 已实现（50 完整 + 333 部分）/ 598 未实现**；全部 Viewer-legal。具名拒绝是「命令路径存在且如实拒绝」的部分实现，不是可用功能。
> **2026-11-09 增补（Wave 7）**：`BVSTATE`/`-BVSTATE` 两个**只读动态块可见性报告**（逐选中 INSERT 读取 `DrawingDatabase::block_dynamic_visibility` 的活动状态；无 INSERT 报 `*.no_selection`，无描述符或活动状态未解析报 `*.not_set`，绝不猜测；不设置状态/不写库/不升修订）；另加 `BACTION`…`DCLINEAR` 二十八个**具名拒绝**（`CadError::Unsupported` + 稳定原因串，覆盖动态块动作/参数/查找表/构造几何/按状态隐藏显示、块编写选项板、参数重置与几何/尺寸约束；不写库/不升修订/不入历史）计入 **413 已实现（50 完整 + 363 部分）/ 568 未实现**；全部 Viewer-legal。具名拒绝是「命令路径存在且如实拒绝」的部分实现，不是可用功能。
> **2026-11-09 增补（Wave 8）**：`ELEV` 一个**只读会话标高令牌报告**（默认 0.0；`ELEV <height>` 设置形式未实现，不按标高创建对象），`UCSICON` 一个会话开关（默认关；不渲染任何 UCS 图标）；另加 `UCS`/`UCSMAN`/`TABLET`/`TASKBAR`/`REINIT`/`SYSWINDOWS`/`MENU`/`RIBBON` 八个**具名拒绝**（`CadError::Unsupported` + 稳定原因串：无 UCS 模型、无数字化仪/设备初始化模型、无菜单文件模型，窗口装饰/布局/功能区可见性由宿主负责；不写库/不升修订/不入历史）计入 **423 已实现（50 完整 + 373 部分）/ 558 未实现**；全部 Viewer-legal。具名拒绝是「命令路径存在且如实拒绝」的部分实现，不是可用功能。
> **2026-11-09 增补（Wave 9）**：`ARRAY`/`-ARRAY`/`ARRAYCLASSIC` 三个阵列路由（`ArrayRect`/`ArrayPolar` 载荷转交现有 `ARRAYRECT`/`ARRAYPOLAR`）、`BLEND` 与 `BREAKLINE` 两个真实 2D 编辑（三次样条桥接、锯齿折断线；符号/切线规则为声明式）、`-BLOCK`/`-INSERT` 两个已实现别名、`-BOUNDARY`/`-HATCH`/`-HATCHEDIT`/`EXOFFSET` 四个部分别名、`DIM` 只读路由报告、`UNITS` 只读单位报告，以及 `ARCTEXT`…`UPDATEFIELD` 十二个具名拒绝计入 **448 已实现（66 完整 + 382 部分）/ 533 未实现**；全部 Viewer-legal 或 Work-only 边界已写明，无 GUI/GPU/像素证据。
> **2026-11-09 增补（Wave 10）**：`-LAYER` 只读图层表、`-SCALELISTEDIT` 只读真实比例表、`LAYERSTATESAVE`/`NEWVIEW` 两个载荷路由、`LWEIGHT`/`-LWEIGHT`/`COLOR`/`-COLOR`/`-UNITS`/`COPYHIST` 六个只读会话/日志报告、`HELP`…`TRANSPARENCY` 十个具名拒绝，以及 `DSETTINGS`/`QUICKPROPERTIES`/`CLASSICLAYER`/`COMMANDLINE`/`COMMANDLINEHIDE` 五个 chrome 本地选择子计入 **473 已实现（66 完整 + 407 部分）/ 508 未实现**；无 GUI/GPU/像素证据。
> **2026-11-09 增补（Wave 11）**：`3DALIGN`…`3DZOOM` 二十五个 3D/网格/曲面/3D 导航/打印名全部按**具名拒绝**计入（`CadError::Unsupported` + 稳定原因串，不写库/不升修订/不入历史）；3D 优先级低于 2D，本批只提供诚实命令路径，不计为可用 3D 功能。计入 **498 已实现（66 完整 + 432 部分）/ 483 未实现**。
> **2026-11-09 增补（Wave 12）**：`3DSIN`…`SCRIPT` 二十五个文件/导入导出/扩展运行时名全部按**具名拒绝**计入（`CadError::Unsupported` + 稳定原因串；不写库/不升修订/不入历史）；唯一矢量输出仍是 `PLOT`（SVG/PDF）。计入 **523 已实现（66 完整 + 457 部分）/ 458 未实现**。
> **2026-11-09 增补（Wave 13）**：`PAGESETUP`/`-PAGESETUP` 只读页面设置报告、`CONVERTPOLY` 只读单一多段线表示报告，以及 `PSETUPIN`…`LAYTRANS` 二十二个具名拒绝（页面设置导入/打印样式/表格/字段/远程文字/拼写/超级填充/视口对齐同步/图层转换；表格已真实落地（模型 + 创建 + TABLEDIT）；TABLESTYLE/TINSERT/MATCHCELL/TABLEEXPORT 仍拒绝）计入 **548 已实现（66 完整 + 482 部分）/ 433 未实现**；无 GUI/GPU/像素证据。
> **2026-11-09 增补（Wave 14）**：`BOX`…`ROTATE3D` 二十五个 3D 实体图元/布尔/剖切/边编辑名全部按**具名拒绝**计入（稳定原因串，不写库/不升修订/不入历史）；3D 仍低于 2D，不计为可用 3D 功能。计入 **573 已实现（66 完整 + 507 部分）/ 408 未实现**。
>
> **2026-12-14 更新**：`MIRROR3D` 与 `ROTATE3D` 已从具名拒绝晋升为真实选择变换（`MIRROR3D X|Y|Z` 世界平面镜像复制并保留源对象；`ROTATE3D X|Y|Z <deg>` 绕经原点的世界轴旋转；均一次事务/一步撤销，复用既有 MIRROR/transform 写路径）。二者仍为部分实现：无三点自定义平面、无交互轴/基点拾取。
>
> **2026-11-17 增补（ADR-0036 阶段 C1/C2/C3）**：`BOX`/`CONE`/`CYLINDER`/`SPHERE`/`TORUS`/`WEDGE`/`PYRAMID`
> 七种图元改为**真实创建**（显式点 → 模型器 → 一条 `AcDb3dSolid` 实体）；`UNION`/`SUBTRACT`/`INTERSECT`
> 改为**真实后台布尔任务**（**C1/C2**）；**C3a `MASSPROP` 对精确 body 接线、C3b `face_sources`
> 由 `BrepTessellator` 写入 `brep:face:<shell>/<face>`、C3c `VSCURRENT` 成为会话级 3D body
> 视觉样式（默认 SHADED，与 AutoCAD 的 2D-wireframe 初始值有意偏离）**（均 2026-11-17 完成）。
> 状态仍是**部分实现**（交互式尺寸提示、NURBS 面的**显示**（`solidcore-tess`，P2.1c）、圆角/抽壳、`SURFACE` 家族未实现），所以计数不变；曲面 lift/曲面布尔自 P2.1b 起可用，倒角自 P2.0 起可用。
> 证据仅 Linux 契约/单元（真实 solidcore，body 含 `cad-cli-tools` 的 BOX/CYLINDER 用例），
> GPU/像素、性能与非 Linux 载体 **NOT VERIFIED**（仅编译/契约）；`3DSOLID`/`BODY` 仍是实体类型键，不是命令。
> **2026-11-09 增补（Wave 15）**：`SURFBLEND`…`MESHUNCREASE` 二十五个曲面/网格名全部按**具名拒绝**计入（稳定原因串，不写库/不升修订/不入历史）；3D 仍低于 2D。计入 **598 已实现（66 完整 + 532 部分）/ 383 未实现**。
> **2026-11-09 增补（Wave 16）**：`IMAGE`…`DGNADJUST` 二十五个图像/PDF/DGN 底图名全部按**具名拒绝**计入（`IMAGE`/`-IMAGE`/`IMAGEATTACH`/`IMAGECLIP`/`IMAGEADJUST`/`-IMAGEADJUST` 已于 2026-11-10 晋升：前两者只读报告，其余真实写入；其余仍拒绝）（稳定原因串，不写库/不升修订/不入历史）。计入 **623 已实现（66 完整 + 557 部分）/ 358 未实现**。
> **2026-11-10 增补（Wave 17）**：24 个名字按**具名拒绝**计入 + `ARRAYPATH` 真实（`CadError::Unsupported` + 稳定原因串，不写库/不升修订/不入历史；`ACTBASEPOINT`…`ASSISTANTOPEN`）：`ACTBASEPOINT`/`ACTIVITYINSIGHTSCLOSE`/`ACTIVITYINSIGHTSOPEN`/`ACTMANAGER`/`ACTRECORD`/`-ACTSTOP`/`ACTSTOP`/`ACTUSERINPUT`/`-ACTUSERMESSAGE`/`ACTUSERMESSAGE`/`ADCCLOSE`/`ADCENTER`/`ADCNAVIGATE`/`ADJUST`/`AMECONVERT`/`ANALYSISCURVATURE`/`ANALYSISDRAFT`/`ANALYSISOPTIONS`/`ANALYSISZEBRA`/`ANIPATH`/`APPAUTOLOADER`/`APPSTORE`/`ASSISTANTCLOSE`/`ASSISTANTOPEN`（`ARRAYPATH` 在同日晋升为真实 path array，见其命令行）。计入 **648 已实现（67 完整 + 581 部分）/ 333 未实现**。具名拒绝是「命令路径存在且如实拒绝」的部分实现，不是可用功能。
> **2026-11-10 增补（Wave 18）**：24 个名字按**具名拒绝**计入（`CadError::Unsupported` + 稳定原因串，不写库/不升修订/不入历史；`ATTACHURL`…`COMPILE`）：`ATTACHURL`/`BDETECT`/`BLOCKICON`/`BLOCKSDATAOPTION`/`BLOCKSPALETTE`/`BLOCKSPALETTECLOSE`/`BLOCKTOXREF`/`BREP`/`BROWSER`/`BSEARCH`/`CENTERDISASSOCIATE`/`CENTERREASSOCIATE`/`CENTERRESET`/`CHECKSTANDARDS`/`CHURLS`/`COMMANDMACROS`/`COMMANDMACROSCLOSE`/`-COMPARE`/`COMPARE`/`COMPARECLOSE`/`COMPAREEXPORT`/`COMPAREIMPORT`/`COMPAREINFO`/`COMPILE`。计入 **674 已实现（67 完整 + 607 部分）/ 307 未实现**（`CAMERA` 于 2026-11-27 从具名拒绝升为真实的 `Position Camera` 两点视图工具）。具名拒绝是「命令路径存在且如实拒绝」的部分实现，不是可用功能。
> **2026-11-10 增补（Wave 19）**：25 个名字按**具名拒绝**计入（`CadError::Unsupported` + 稳定原因串，不写库/不升修订/不入历史；`CONVERTOLDLIGHTS`…`CUSTOMIZE`）：`CONVERTOLDLIGHTS`/`CONVERTOLDMATERIALS`/`CONVTOMESH`/`CONVTONURBS`/`CONVTOSOLID`/`CONVTOSURFACE`/`COORDINATIONMODELATTACH`/`COPYFROMTRACE`/`COPYLINK`/`COPYM`/`COUNTAREA`/`COUNTAREACLOSE`/`COUNTCLOSE`/`COUNTFIELD`/`COUNTLIST`/`COUNTLISTCLOSE`/`COUNTNAVNEXT`/`COUNTNAVPREV`/`COUNTTABLE`/`CUI`/`CUIEXPORT`/`CUIIMPORT`/`CUILOAD`/`CUIUNLOAD`/`CUSTOMIZE`。计入 **698 已实现（67 完整 + 631 部分）/ 283 未实现**。具名拒绝是「命令路径存在且如实拒绝」的部分实现，不是可用功能。
> **2026-11-10 增补（Wave 20）**：25 个名字按**具名拒绝**计入（`CadError::Unsupported` + 稳定原因串，不写库/不升修订/不入历史；`CVADD`…`-DGNEXPORT`）：`CVADD`/`CVHIDE`/`CVREBUILD`/`CVREMOVE`/`CVSHOW`/`-DATAEXTRACTION`/`DATAEXTRACTION`/`DATALINK`/`DATALINKUPDATE`/`DBCCLOSE`/`DBCCONFIGURE`/`DBCDEFINELLT`/`DBCDEFINELT`/`DBCONNECT`/`DCRADIUS`/`DCVERTICAL`/`DELAY`/`DETACHURL`/`DETECTCLOSE`/`DETECTCONVERT`/`DETECTPRIMARY`/`DETECTREMOVE`/`DETECTREVIEWNEXT`/`DETECTREVIEWPREV`/`-DGNEXPORT`。计入 **723 已实现（67 完整 + 656 部分）/ 258 未实现**。具名拒绝是「命令路径存在且如实拒绝」的部分实现，不是可用功能。
> **2026-11-10 增补（Wave 21）**：25 个名字按**具名拒绝**计入（`CadError::Unsupported` + 稳定原因串，不写库/不升修订/不入历史；`DGNEXPORT`…`FREESPOT`）：`DGNEXPORT`/`-DGNIMPORT`/`DGNIMPORT`/`DGNMAPPING`/`DIGITALSIGN`/`DISTANTLIGHT`/`DOWNLOADMANAGER`/`DRAWINGRECOVERY`/`DRAWINGRECOVERYHIDE`/`DVIEW`/`DWFADJUST`/`-DWFATTACH`/`DWFATTACH`/`DWFCLIP`/`DWFLAYERS`/`EDGESURF`/`EDITSHOT`/`EXPLAN`/`EXPORTDWF`/`EXPORTDWFX`/`EXPRESSMENU`/`EXPRESSTOOLS`/`FADEMARKUP`/`FLATSHOT`/`FREESPOT`。计入 **748 已实现（67 完整 + 681 部分）/ 233 未实现**。具名拒绝是「命令路径存在且如实拒绝」的部分实现，不是可用功能。
> **2026-11-14 DGN 文档导入（ADR-0033 D11）**：`OPEN`/文件关联已支持独立 `.dgn` 文档
> （`cad-connector-dgn`，Bentley V7/V8 矢量数据）。这不改变 `DGNIMPORT`/`-DGNIMPORT`/
> `DGNATTACH`/`-DGNATTACH`/`DGNCLIP`/`DGNLAYERS`/`DGNADJUST`/`DGNEXPORT`/`-DGNEXPORT`/
> `DGNMAPPING` 的具名拒绝：它们是把 DGN 合并/附着到当前 DWG 的另一套映射/事务语义，仍未实现。
> 打开 `.dgn` 文档 ≠ `DGNIMPORT`。
> **2026-11-10 增补（Wave 22）**：25 个名字按**具名拒绝**计入（`CadError::Unsupported` + 稳定原因串，不写库/不升修订/不入历史；`FREEWEB`…`-GRAPHICSCONFIG`）：`FREEWEB`/`GCCOINCIDENT`/`GCCOLLINEAR`/`GCCONCENTRIC`/`GCEQUAL`/`GCFIX`/`GCHORIZONTAL`/`GCPARALLEL`/`GCPERPENDICULAR`/`GCSMOOTH`/`GCSYMMETRIC`/`GCTANGENT`/`GCVERTICAL`/`GEOGRAPHICLOCATION`/`GEOMAP`/`GEOMAPIMAGE`/`GEOMAPIMAGEUPDATE`/`GEOMARKLATLONG`/`GEOMARKME`/`GEOMARKPOINT`/`GEOMARKPOSITION`/`GEOREMOVE`/`GEOREORIENTMARKER`/`GOTOURL`/`-GRAPHICSCONFIG`。计入 **773 已实现（67 完整 + 706 部分）/ 208 未实现**；其中 `GEOGRAPHICLOCATION` 于 Round 59 升为有界 stored-georeference 报告/SET/RESET 命令（仍计入部分实现）。具名拒绝是「命令路径存在且如实拒绝」的部分实现，不是可用功能。
> **2026-11-10 增补（Wave 23）**：25 个名字按**具名拒绝**计入（`CadError::Unsupported` + 稳定原因串，不写库/不升修订/不入历史；`GRAPHICSCONFIG`…`MATBROWSEROPEN`）：`GRAPHICSCONFIG`/`HIDE`/`HLSETTINGS`/`-HYPERLINK`/`HYPERLINK`/`-INSERTCONTENT`/`INSERTOBJ`/`-INTERFERE`/`INTERFERE`/`LIGHT`/`LIGHTLIST`/`LIGHTLISTCLOSE`/`LIVESECTION`/`LOAD`/`LSP`/`LSPSURF`/`MAKELISPAPP`/`MARKUP`/`-MARKUPASSIST`/`MARKUPASSIST`/`MARKUPCLOSE`/`-MARKUPIMPORT`/`MARKUPIMPORT`/`MATBROWSERCLOSE`/`MATBROWSEROPEN`。计入 **798 已实现（67 完整 + 731 部分）/ 183 未实现**。具名拒绝是「命令路径存在且如实拒绝」的部分实现，不是可用功能。
> **2026-11-10 增补（Wave 24）**：25 个名字按**具名拒绝**计入（`CadError::Unsupported` + 稳定原因串，不写库/不升修订/不入历史；`MATEDITORCLOSE`…`OPENDWFMARKUP`）：`MATEDITORCLOSE`/`MATEDITOROPEN`/`MATERIALASSIGN`/`MATERIALATTACH`/`MATERIALMAP`/`MATERIALS`/`MATERIALSCLOSE`/`MIGRATEMATERIALS`/`MKLTYPE`/`MKSHAPE`/`MOVEBAK`/`MSLIDE`/`NAVBAR`/`NAVSMOTION`/`NAVSMOTIONCLOSE`/`NAVSWHEEL`/`NAVVCUBE`/`NEWSHEETSET`/`NEWSHOT`/`OLECONVERT`/`OLELINKS`/`OLEOPEN`/`OLERESET`/`OLESCALE`/`OPENDWFMARKUP`。计入 **823 已实现（67 完整 + 756 部分）/ 158 未实现**。具名拒绝是「命令路径存在且如实拒绝」的部分实现，不是可用功能。
>
> **第二批 100 条（Wave 13–16）已交付**：页面设置/表格/字段/转换报告 + 3D 实体/曲面/网格/底图的诚实拒绝；全部结论仍仅 Linux 编译 + 契约测试，GUI/GPU/像素/真机 NOT VERIFIED。
>
> **本轮 100 条（Wave 9–12）已交付**：2D 真实编辑/别名/路由/报告 + 3D/文件扩展的诚实拒绝；全部结论仅 Linux 编译 + 契约测试，GUI/GPU/像素/真机 NOT VERIFIED。
> **2026-11-09 增补（P1 晋升批）**：按 AutoCAD 2026 ENU 帮助页逐条核对后，`ALIGN`、`BREAK`、`DIVIDE`、`SELECTSIMILAR`、`MATCHPROP`、`SETBYLAYER`、`LIST`、`DIMSPACE`、`TORIENT` 九条从**部分实现**晋升为**完整实现**：补齐 1/3 对点 ALIGN（3 对点为平面刚性、不缩放）、椭圆 BREAK、全曲线 DIVIDE + 块对齐、SELECTSIMILAR 默认「图层+类型」与 `Name`/`Object style`、MATCHPROP 的 Text/Dimension/Hatch 特殊组、SETBYLAYER 透明度与 Include blocks、LIST 的纸空间/块空间与样式名、DIMSPACE 的 Auto=2×文字高度/`0` 对齐/角度标注、TORIENT Reverse（本项目扩展）。`LENGTHEN` 补了近端语义、开放多段线/椭圆弧/开放样条与 DY，但**开放样条延长**仍是具名拒绝，故保留**部分实现**。三处实现偏差已按官方语义修正：ALIGN 三对点禁缩放、SELECTSIMILAR 默认集、DIMSPACE Auto 公式。计入 **423 已实现（59 完整 + 364 部分）/ 558 未实现**；全部结论仍只覆盖 Linux 编译与契约测试，GUI/GPU/像素 NOT VERIFIED。
>
> **2026-11-11 增补（Wave 25）**：`-LAYER` 从只读报告晋升为**完整实现**（一行一个选项的写形式：`NEW/N`、`MAKE/M`、`SET/S`、`RENAME/R`、`DELETE/D`、`ON`/`OFF`、`FREEZE/F`/`THAW/T`、`LOCK/LO`/`UNLOCK/U`、`COLOR/C`、`LTYPE/L`、`LWEIGHT/LW`、`PLOT|P`；名单逗号分隔，含空格的值/名称可用双引号；整行原子、一条事务/一步撤销；写形式经 Work-only `SetLayerProperty` 载体，Viewer 拒绝，裸命令/`?` 仍 Viewer-legal）；`ZOOM` 补齐 `OBJECT`/`nX`/图纸空间 `nXP`（View → navigate 增加 `ZOOM OBJECT` 按钮；`nX`/`nXP` 仅命令行），仅 `DYNAMIC` 仍具名未实现；DWG 保存选择器在写入前提示实验性/新文件/不覆盖源图（`save.picker_waiting_dwg`）。计入 **823 已实现（68 完整 + 755 部分）/ 158 未实现**；全部结论仅 Linux 编译 + 契约测试，GUI/GPU/像素/真机 NOT VERIFIED。

> **2026-11-12 增补（Wave 26，目标 100 条）**：本轮已推进 **100 个命令名**（其中 12 个是之前未实现的 chrome/QuickView/QuickCalc 名字，`SHAPE`/`SHP2BLK`、`REDEFINE`/`UNDEFINE` 也由未实现转为已实现；其余为部分实现补强或已实现命令的行为扩展）。真实 2D：编辑/绘制 `OFFSET`（闭合环 gap）、`FILLET`（椭圆对）、`MPEDIT`（LINE/ARC→POLYLINE）、`MOCORO`（预校验）、`BREAK`（椭圆弧）、`DIVIDE`（椭圆弧等弧长）、`JOIN`（SPLINE 源混合焊接）、`PEDIT`（顶点子菜单）、`PLINE`（bulge+Close）、`ELLIPSE`（弧+旋转）、`SPLINE`（CV/degree）、`POINT`（Multiple payload）、`TRIM`/`EXTEND`（椭圆/椭圆弧）、`ARRAYRECT`（有符号间距）、`ARRAYPOLAR`（AutoCAD fill 规则）、`HATCH`（`.pat` 解析）、`HATCHEDIT`（CUSTOM/边界）；标注/文字 `TXTEXP`、`ARCTEXT`、`QLEADER`/`LEADER`/`MLEADER`（引线选项）、`TEXTMASK`/`TEXTUNMASK`、`TEXTALIGN`、`TEXTFIT`、`TXT2MTXT`；布局/视口 `VPLAYER`、`MVSETUP`、`PSBSCALE`、`PSTSCALE`、`VPMAX`（真实相机快照/恢复）、`ALIGNSPACE`、`VPSYNC`、`VPCLIP`/`MVIEW`（多边形写入）、`LAYVPI`；查询 `MASSPROP`（闭合样条/填充环）、`MEASUREGEOM`（RADIUS 弧/圆）、`STATUS`/`TIME`；命令/块/图像 `SHAPE`、`SHP2BLK`、`MINSERT`、`ADDSELECTED`、`IMAGECLIP`（多边形）；会话/UI `APERTURE`（真实拾取孔径）、`PTYPE`、`REVCLOUDPROPERTIES`，以及 `RIBBON`/`RIBBONCLOSE`/`HIDEPALETTES`/`SHOWPALETTES`/`FILETAB`/`FILETABCLOSE`/`QVDRAWING(+CLOSE)`/`QVLAYOUT(+CLOSE)`/`QUICKCALC`/`QCCLOSE`/`UPDATETHUMBSNOW`/`WORKSPACE`/`WSSAVE`/`WSSETTINGS`/`TOOLBAR`/`-TOOLBAR`（chrome 本地选择子）。
>
> **不得读成完整**：多边形视口/图像 clip 数据真实但当前表示层只接受 3/4 点 clip（`*.polygon_not_renderable`，按 partial 计）；`MVSETUP` 是简单等分网格而非 AutoCAD Standard 配置；`PSBSCALE`/`PSTSCALE` 为单方向/单视口声明规则；`TRIM` 的 POLYLINE/INSERT/HATCH 目标与 `EXTEND` 的 SPLINE 目标仍具名拒绝；`HATCH` 自定义图案无命令行选择通道；`TEXTALIGN` 分布/斜排、`TEXTFIT` 真实宽度拉伸、`TXT2MTXT` UNIFORM 行距、`PEDIT`/`PLINE` 宽度仍受域限制；`SHAPE` 按 name 只建行不解析；`MINSERT`/`ARRAYPOLAR`/`ARRAYRECT` 非关联。证据仅 Linux 编译 + 契约测试，GUI/GPU/像素/真机 NOT VERIFIED；Windows/macOS/Android/Web NOT VERIFIED。计入 **840 已实现（105 完整 + 735 部分）/ 141 未实现**。
>
> **840 已实现（105 完整 + 735 部分）/ 141 未实现**；无未保存修改提示，无多文档。

> **2026-11-12 增补（Wave 27，目标 100 条）**：本轮推进 **100 个命令名**：4 个真实只读报告（`RECOVER`/`RECOVERALL` 逐实体 `validate_entity` 完整性扫描并明示磁盘 DWG 修复未建模；`PURGEAECDATA` 明示本构建无 AEC 模型；`SHOWURLS` 明示不保留超链接数据）、5 个 chrome 本地选择子（`TOOLPALETTES`/`TOOLPALETTESCLOSE`/`TPNAVIGATE` 仅 Blocks 页的工具选项板浮窗、`PERFANALYZER`/`PERFANALYZERCLOSE` 只读宿主性能面板），以及 91 个具名拒绝（3D 实体/曲面/剖切/点云、render/灯光/视觉样式/视图基、云共享/图纸集/外部参照比较/部分打开/`XCLIP`/`PASTESPEC`；`CadError::Unsupported` + 稳定原因串）。全部新名字 Viewer-legal，无事务/修订/历史；报告与面板只读真实数据，缺失指标显示 N/A，不伪造 0。
>
> **不得读成完整**：`RECOVER` 不做磁盘 DWG 修复与重新打开（`recover.file_level_not_modeled`）；`RECOVERALL` 只扫描单文档（`recoverall.single_document`）；`PURGEAECDATA`/`SHOWURLS` 只报缺模型、不清理/不列 URL；`TOOLPALETTES` 只有 Blocks 页，`TPNAVIGATE` 只接受 `Blocks`；`PERFANALYZER` 无命令录制/采样，面板指标全来自宿主 `cad_status.performance`。计入 **940 已实现（107 完整 + 833 部分）/ 41 未实现**；证据仅 Linux 编译 + Rust 契约测试 + React 单测，GUI/GPU/像素/真机 NOT VERIFIED。

> **2026-11-12 增补（Wave 28，官方名收尾）**：最后 **39 个**未实现名按**具名拒绝**计入
> （`CadError::Unsupported` + 稳定原因串）：Parameters Manager（`PARAMETERS`/`-PARAMETERS`/`PARAMETERSCLOSE`）、
> in-place 参照编辑（`REFEDIT`/`-REFEDIT`/`REFSET`/`REFCLOSE`）、协作追踪（`TRACEBACK`/`TRACEEDIT`/`TRACEFRONT`/
> `TRACEPALETTEOPEN`/`TRACEPALETTECLOSE`/`TRACEVIEW`）、脚本引擎（`RESUME`/`RSCRIPT`/`SCRIPTCALL`）、
> VBA/LISP/slide（`VBAMAN`/`VBAPREF`/`VBASTMT`/`VLISP`/`VSLIDE`/`VSSAVE`）、云文件交换
> （`OPENFROMWEBMOBILE`/`SAVETOWEBMOBILE`）、`PSOUT`/`SAVEIMG`/`WMFOPTS`/`ULAYERS`/`REDIR`/`REDIRMODE`/
> `REPURLS`/`PASTEASHYPERLINK`/`STANDARDS`/`QUICKCUI`/`RTUCS`/`VIEWPLAY`/`WALKFLYSETTINGS`/`WEBLOAD`/
> `-PARTIALOAD`。全部 Viewer-legal：不写库、不升修订、不入历史。
>
> **官方 981 条已无「未实现」的可用命令名**：仅 `TRACE` 一条按**同名不同义**不计入（本仓库同名命令
> 是旧式宽线带），它的官方语义在本构建仍无对应实现。（`MEASURE` 已于 2026-12-19 按官方语义
> 真实化：沿对象按弧长间距放 `POINT`，块放置未做，故计入部分实现；测量入口的真实名字是 `DIST`。）
> 计入 **980 已实现（289 完整 + 691 部分）/ 1 未实现（同名不同义）**；证据仅 Linux 编译 + Rust 契约测试，
> GUI/GPU/像素/真机 NOT VERIFIED。

> **2026-11-12 增补（Wave 29，真实 2D 升级，无新命令名）**：`TRIM` 新增 **LWPOLYLINE 目标**（开放/闭合；bulge 还原为精确 ARC 后求交，保留拾取投影所在窗口，子弧 bulge 精确保留；一条事务/一步撤销；EXTEND 的 POLYLINE 目标仍按名拒绝）。该升级不改变 981 条状态总计，仍计入 **979 已实现（107 完整 + 872 部分）/ 2 未实现（同名不同义）**；证据仅 Linux 契约测试，GUI/GPU/像素 NOT VERIFIED。

> **2026-11-12 增补（Wave 29b）**：`HATCHEDIT` 新增 **`PATTERN <内置图案名>`**（按名称从现有 `.pat` 库取图案，保留 hatch 的角度/比例/double；未知名 `hatchedit.unknown_pattern`、缺名 `hatchedit.needs_pattern_name`、实心/渐变 `hatchedit.pattern_requires_pattern` 均具名拒绝；一条事务/一步撤销）。任意用户 `.pat` 图案文件仍需宿主文件 I/O，未接入。不影响 981 条状态总计。

> **2026-11-15 增补（Wave 30，晋升计划 P4/P5）**：`LAYDEL`/`-LAYDEL`、`LAYTHW`、`RENAME`/`-RENAME`、`LAYMRG`/`-LAYMRG`、`LAYOUTWIZARD`、`LENGTHEN`、`FILLET`、`CLIP`、`CLIPIT`、`STRETCH`、`JOIN`、`TXT2MTXT`、`HATCHEDIT`、`HATCHSETORIGIN`、`HATCHTOBACK`、`LTSCALE`、`MASSPROP`、`SOLID`、`DIMANGULAR`、`WIPEOUT`、`FIND`/`-FIND`、`COLOR`/`-COLOR`、`IMAGECLIP`、`VPCLIP`、`MVIEW`、`LAYVPI`、`VPSCALE`、`DIMTEDIT`、`FILL`、`QTEXT`、`VIEWRES`、`EXTRIM`、`OOPS`、`PURGE`、`DRAWORDER`、`TEXTTOFRONT`、`-DIMSTYLE`、`-OVERKILL`、`-PAN`、`COUNT`、`SELECTCOUNT`、`GRADIENT`、`HATCHSETBOUNDARY`、`-PSETUPIN` 由**部分实现**晋升为**完整实现**。`LAYDEL`/`-LAYDEL`——删除范围从「模型空间实体」扩到**模型空间 + 每个图纸布局 + 每个块定义内的全部实体**（`cad-db` 用单一 `entities` 表按 `layer` 过滤；块成员删除复用 ERASE 的 `delete_entity` + 显示状态路径，撤销时成员关系一并还原），并剪除各图纸视口该层的 `layer_overrides` 键（原先会留下悬空键）；实体补丁、布局补丁与层行仍是**一条事务/一步撤销**，重做再次删除。`laydel.layer_in_use` 拒码已删除；选择输入可以是**模型空间或任一图纸布局**的顶层实体（块内成员/子元素按 `laydel.block_space` 拒绝）——后一条缺口是**真机 GUI 验证**抓到的：图纸空间选择当时被 `laydel.selection` 拒绝，而契约测试没覆盖；当前层/`0` 层仍拒绝，锁定层的实体删除由数据库以 `layer.locked` 拒绝且**不发布**（不是静默成功）。会话层状态（`LAYERSTATE SAVE`）是会话数据，不在删除范围内，恢复悬空层仍按 `layerstate.dangling_layer` 拒绝。`LAYTHW` 同时解开绘图级 `frozen` 与**每个图纸布局、每个视口**的冻结覆盖（`PaperViewport::layer_overrides` 中值为 `true` 的项；显式 `false` 覆盖、视口裁剪/矩阵与 `frozen_in_new_viewport` 保留），层补丁 + 布局补丁一条事务/一步撤销。旧文档「本构建无视口模型」是**陈旧的借口**：先写测试再改代码时，两个新测试在旧实现下确实失败。`RENAME`/`-RENAME` 的 `LINETYPE` kind 不再是具名拒绝：改名与层/实体线型引用的级联在同一次 `cad-db` 校验写入里完成（一次 revision、一次 `ChangeSet`），撤销/重做对称；`Continuous` 不可改名，创建/删除线型仍不支持。`LAYMRG`/`-LAYMRG` 补上**各图纸视口 `layer_overrides` 的源层键剪除**（此前留下指向已删层的死键、`layout_patches` 硬编码为空），与实体/层行同一条记录。`LENGTHEN` 的开放样条**延长**按声明的端点切线直尾实现（缩短仍是精确子曲线）⇒ 晋升为**完整实现**；`FILLET` 补齐**SPLINE 对**与**零半径全部平面对**（含 CIRCLE↔CIRCLE 复用 TRIM 的 CIRCLE→ARC 规则）⇒ 晋升为**完整实现**。`LAYOUTWIZARD` 新增 `ARRANGE` 等分格视口排列（铺在本次 Authored 纸张上，复用 `VPORTS` 网格助手），打印设备/打印样式/标题栏逐条明说未实现。`CLIP`/`CLIPIT` 改为真实命令：分派到既有 `IMAGECLIP`/`XCLIP` 写路径（`RECT`/`POLY`/`ON`/`OFF`/`DELETE`，`CLIPIT` 用选择里的 LINE/ARC/LWPOLYLINE 建闭合边界），并在写入前按名字拒绝表示层画不出的情形（块参照的多边形裁剪、非凸/自交图像多边形、旋转/倾斜参照、底图裁剪）。`TXT2MTXT` 的 `UNIFORM <factor>` 用新增的 MTEXT `TextLineSpacing`（DXF 44/73 往返）实现，导入侧的 `text.line_spacing_style_unsupported` blanket 拒绝随之收窄为只针对退化 factor。`HATCHEDIT` 新增 `ORIGIN <x> <y>`（图案相位原点，折回 pattern 行 43/44 导出）与 `PATTERNFILE <path.pat> [<name>]`（经宿主文件桥读用户 `.pat`，组 76 = 2 Custom）。`HATCHSETORIGIN` 不再是恒拒绝：图案原点只能经定义行到达，因此命令以**首个定义行的合成基点**为锚（`HatchGeometry::absolute_pattern_origin()`），写入 `P − 合成基点`，行列/角度/比例全部参与（`(0.5,1)` + `P=(2,3)` ⇒ 位移 `(1.5,2)`）；无定义行的图案保留收窄的 `missing_field`，非有限位移 `unrepresentable`，实体/渐变 `not_pattern`，一条事务/一步撤销。`HATCHTOBACK` 按 `SpaceId` 逐范围（模型空间、各图纸布局、各块定义）先规划后写入，各范围 hatch 连续排在该范围最低非 hatch 次序之下并保持相对次序，i64 下溢仍按范围拒绝，一条事务/一步撤销、拒绝时不写任何范围。`LTSCALE` 的导出缺口（`$LTSCALE` 不回写）已关闭：导出器把数据库值写进 `header.linetype_scale`（HEADER `9/$LTSCALE` + `40`，不转换，不可表示值声明并保留默认 1.0），SAVE→OPEN 往返有导出测试钉住。`SOLID` 的**创建路径**也改写真 `SOLID` 记录（边界序 → 存储序末两位互换，三角重复 `13`），但**导入**的 `SOLID`/`TRACE` 仍重新导出为 polyface mesh（导入器把两类合并成同一 type key），因此仍为部分实现。`MASSPROP` 补上 2D 惯性：`cad-geometry` 新增 `inertia.rs`（Green 公式多边形矩、每段 bulge 的圆缺精确矩与 `α<1e-2` 级数、平行轴合成、精确换标、2×2 对称张量主轴），逐对象 `massprop.inertia` 与汇总 `massprop.summary_inertia`（`I1/I2`、`axis1/axis2`、主角、坐标系）；圆/椭圆/折线/解析填充环精确，样条与导入被拉直的填充边采样并标注 `exact=false`；体积/质量/密度/3D 惯性矩、`Add`/`Subtract`、`.mpr` 归入全局范围按名拒绝。`SOLID` 还补上类溯源：导入器不再把 `SOLID`/`TRACE` 合并成同一 type key（`support::entity_class_name` 用 acadrust 的 `Solid::is_trace` 分成 `AcDbSolid`/`AcDbTrace`，`entity/convert.rs` 让坏角点的占位实体也带真实类），导出写 `0/SOLID` 或 `0/TRACE`（均 `100/AcDbTrace`，边界→存储序末两位互换），有导入→导出→再导入的 DXF/DWG 双路径往返测试 ⇒ 晋升。`DIMANGULAR` 的三点形式从「只到载荷层」变成真实交互：捕获端改成逐步语法（`CaptureStep::{Point,Pick,PickOrPoint}` + 实时 `CapturePlan`），首步接受线**或**自由点，首次捕获决定形式，混用按 `dimangular.capture.mixed` 拒绝；实时 plan 驱动 `remaining`/`is_ready`/`intent`、预览与状态行；React 步骤提示与两份 i18n 同步为四步（首条「选线或指定顶点」）。`WIPEOUT` 补上两块：`WIPEOUTFRAME 0|1|2`（与 `Frames` 选项同一会话令牌，`SETVAR` 可读写）；矢量出图改为**页面背景 flood**（普通遮罩在几何后按 draw order 填充，`inverted` 用页面环 + 边界环的多环 even-odd 补集，SVG `fill-rule="evenodd"` / PDF `f*`）。同时纠正了一个错误自述：既有遮罩**本来就可拾取**（CPU 拾取目录带 `FAMILY_MASK`，沿闭合边界命中），`SELECTALL`/`QSELECT`/`ERASE`/`MOVE`/`HIDEOBJECTS` 均有契约测试；真正缺的只是选择/悬停**高亮**（渲染器 flag 表只解析 GPU pick key，引擎如实报 `flags.unresolved`），按全局范围保留。`FIND`/`-FIND` 改为**整图遍历**（模型空间 + 每个图纸布局，按空间分组报告；跨空间替换一条事务/一步撤销，拒绝时哪里都不写）；所有文字通道（含表格单元格，取证其显示同样走 `SemanticGeometry::Text` → `parse_mtext`）都按投影匹配，`\P`/`%%d`/`\S`/`^I` 语义正确；部分命中结构化码按 `find.mtext_partial_code` 拒绝、替换文本会被语法重画的按 `find.mtext_replacement_not_literal` 拒绝；块定义内命中按只读通道具名列出。`COLOR`/`-COLOR` 从只读报告变成真实会话输入：`<0..=256>`/`BYLAYER`/`BYNAME`/`BYBLOCK` 写令牌（不 clamp、不默认，越界 `color.invalid_value`、非颜色词 `color.invalid_argument`），并且**创建漏斗消费该令牌**（`NewEntityInsert` 带颜色槽；`256` 保持 ByLayer 行逐字节不变，`0` 存 ByBlock，`1..=255` 经同一 ACI 表解析）；React 命令行同样放行（域判定留在宿主，不把具名拒绝压成通用拒绝）。`IMAGECLIP` 的非凸裁剪不再 fan-triangulate：耳切成凸耳后各自与图像矩形求交，逐凸片段绘制（面积精确、凹口为空、`Complete`、无诊断），凸环输出逐字节不变；无法三角化的环按名拒绝（`image.clip_self_intersecting`/`.clip_arity`/`.clip_degenerate`/`.clip_unsupported`）而不是丢面积；渲染器无需改动（每个片段仍是既有凸 fan 契约）。视口族补齐：新增 **`CVPORT`** 会话系统变量（每布局一个 0 基索引、命令行 1 基、纯会话状态、越界 `cvport.out_of_range` 不 clamp、无视口 `cvport.no_viewports`、模型空间 `cvport.paper_space_required`），`LAYVPI` 无索引即「除当前视口」、`VPSCALE`/`VPCLIP` 无索引作用于当前视口；`VPCLIP` 的多边形裁剪在表示层真实渲染（折线按交点分段、圆锥曲线按参数切分、网格/填充/图像按耳切凸窗求交，矩形逐字节不变），导入侧按 DXF 组 340 解析真实多边形边界。`VPMAX`/`VPMIN` 仍按布局第一个视口（其助手同时服务 `MVSETUP`/`PSBSCALE`/`PSTSCALE`），作为声明的残留。`DIMTEDIT` 的 justify 覆盖全部标注类型（角标注锚定在**已绘制弧**的起/终/中角，坐标标注锚定在引线端点），`OBLIQUE` 变为可键入的具名拒绝；同轮 `DIMEDIT` 增加 `HOME`/`ROTATE`、`DIMOVERRIDE` 增加 `DIMTXSTY`（仍为部分实现：延伸线 oblique 与颜色/文字适配变量无模型，逐条具名拒绝）；`DIMBREAK`/`DIMJOGGED`/`DIMJOGLINE` 因 acadrust 的 `Dimension` 枚举与 DXF 均无 break/jog 记录而保持拒绝（加了字段也会在导出时静默丢失）。显示令牌真正到达派生批次：`FILL OFF` 画 HATCH 边界环 / `AcDbSolid` 奇偶边界边 / 宽折线偏移轮廓（显示与矢量出图都跟随）；`QTEXT ON` 把字形片段替换为 bbox 闭合矩形（无 extent 时报 `qtext.extent_unknown`）；`VIEWRES` 成为弦分段上限（解析圆锥不受影响，声明）。`VSCURRENT` 保持具名拒绝（线框是本渲染器唯一实现模式），`LWEIGHT` 因渲染器**没有宽线光栅化**而保持部分实现并具名报 `render.lineweight_not_drawn`。编辑广度补齐：`EXTRIM` 目标集等于 TRIM 可裁集（含椭圆/椭圆弧/`LWPOLYLINE`）且不可裁目标逐对象具名跳过；`OOPS` 恢复 ERASE 整批并覆盖 `BLOCK` 移出的整批、重复执行具名空操作、撤销后快照重新可用；`PURGE` 新增 `delete_block`/`delete_style`/`delete_linetype` 三个 API 与在用拒绝，块/样式/线型一条事务一步撤销；`DRAWORDER`/`TEXTTOFRONT` 改为按 `SpaceId` 逐范围规划后写入。计入 **979 已实现（185 完整 + 794 部分）/ 2 未实现（同名不同义）**。证据：`cargo test -p cad-app --locked laydel` **10 passed**、`laythw` **5 passed**、`laymrg` **6 passed**、`layer_commands` **69 passed**、`rename` **15 passed**、`layer_undo` 1 passed、`cargo clippy -p cad-app --all-targets` 干净、`scripts/check-file-size.py` 通过；**真机 GUI 运行与截图见本轮交接**（`native-below` / Vulkan `Quadro P620`），Windows/macOS/Android/Web 本轮 NOT VERIFIED。

### 纪律

- 2D 优先；3D/实体/约束/表格/外部参照/点云/渲染/发布类命令不在本 100 条内。
- 每条命令：Rust 命令路径 + `COMMAND_TABLE` + dispatch + 能力门 + React 目录/gating/i18n
  + 契约测试；未支持选项一律具名拒绝。
- 每 wave 独立 worktree/分支，隔离 `CARGO_TARGET_DIR`；合并后由 orchestrator 统一更新本文、
  `docs/compatibility.md`、`docs/handoff-archive/2026-11.md`。
- 共享单表（`CommandId`、`COMMAND_TABLE`、dispatch、UI catalog、i18n）冲突由 orchestrator
  按显式路径合并；合并后重跑 cad-app/cad-ui-core/前端全量/门禁。
- 本轮所有结论仅 Linux 本机编译/契约；Windows/macOS/Android/Web 运行时 NOT VERIFIED。

### 已交付（按批次，100 个名字）

| 批次 | 数量 | 名字 |
|---|---:|---|
| 文字 | 10 | `JUSTIFYTEXT`/`TJUST`、`TSCALE`、`TEXTALIGN`、`TCOUNT`、`TCIRCLE`、`TEXTMASK`、`TEXTUNMASK`、`MTEDIT`、`-MTEXT` |
| 图层 | 10 | `LAYMCH`/`-LAYMCH`、`LAYMRG`/`-LAYMRG`、`LAYDEL`/`-LAYDEL`、`LAYERSTATE`、`LAYERPMODE`、`LTSCALE`、`LAYWALK` |
| 选择 | 10 | `QSELECT`、`FILTER`、`GETSEL`、`SSX`、`SELECTCOUNT`、`-FIND`、`FIND`、`HIDEOBJECTS`、`ISOLATEOBJECTS`、`UNISOLATEOBJECTS` |
| 视图 | 10 | `REDRAW`、`REDRAWALL`、`REGEN`、`REGENALL`、`VIEW`、`-VIEW`、`VIEWGO`、`VIEWBACK`、`VIEWFORWARD`、`VPOINT` |
| 实用工具 | 10 | `PURGE`/`-PURGE`、`RENAME`/`-RENAME`、`SETVAR`、`TIME`、`DBLIST`、`TREESTAT`、`MREDO`、`MULTIPLE` |
| 绘制/修改 | 10 | `DONUT`、`SOLID`、`HELIX`、`MLINE`、`MLSTYLE`、`TREX`、`EXTRIM`、`MPEDIT`、`-OVERKILL`、`DRAWORDER` |
| 布局/视口 | 10 | `LAYOUT`、`LAYOUTMERGE`、`LAYOUTWIZARD`、`VPORTS`、`-VPORTS`、`VPMAX`、`VPMIN`、`VPCLIP`、`VPSCALE`、`LAYVPI` |
| 标注 | 10 | `DIMSTYLE`、`-DIMSTYLE`、`DIMTEDIT`、`DIMEDIT`、`DIMOVERRIDE`、`DIMREGEN`、`DIMDISASSOCIATE`、`QDIM`、`DIMJOGLINE`、`DIMBREAK` |
| 组/注释 | 10 | `GROUP`、`-GROUP`、`UNGROUP`、`GROUPEDIT`、`QLEADER`、`LEADER`、`TEXTFIT`、`HATCHSETBOUNDARY`、`HATCHSETORIGIN`、`XDLIST` |
| 绘制/视图补充 | 10（计 9） | `SKETCH`、`MOCORO`、`MSTRETCH`、`-PAN`、`VIEWRES`、`VSCURRENT`、`REGEN3`、`LINETYPE`、`-LINETYPE`；`TRACE` 同名不同义，不计入 |

### 计划中被替换/未交付的名字

初版 wave 中的 `DIMARC`、`DIMJOGGED`、`DIMREASSOCIATE`、`WHOHAS`、`-BLOCK`、`BMAKE`、
`WBLOCK`、`-WBLOCK`、`-INSERT`、`MINSERT`、`ATTDEF`、`ATTEDIT`、`-ATTEDIT`、`ATTSYNC`、
`-HATCH`、`-HATCHEDIT`、`TOLERANCE`、`FIELD`、`RTEXT`、`RTEDIT`、`DIMINSPECT`、
`-DIMINSPECT`、`DIMEX`、`DIMIM`、`SPACETRANS`、`MVIEW`、`MVSETUP`、`SAVEALL`、`QNEW`、
`REVERT`、`SCRIPT`、`RESUME`、`RSCRIPT`、`DELAY`、`LOGFILEON`、`LOGFILEOFF`、`TXTEXP`
**未实施**；由同域的已交付名字替换。**未实现不等于永远不做**，它们仍在官方清单里保持
「未实现」，缺口规模见 §5。

> **2026-11-09 更正（Wave 2）**：上段列出的 `WHOHAS`、`MVIEW`、`MVSETUP` 已在 Wave 2 以
> **部分实现**计入：`WHOHAS` 是单文档只读报告，`MVIEW`/`MVSETUP` 是具名拒绝（`Unsupported` +
> 稳定原因串）。「部分实现」只表示命令路径存在并如实回答，不等于功能可用。

> **2026-12-19 增补（第九十轮能力同步：`MEASURE` 真实化 + 交互层收口）**：`MEASURE` 不再按「同名不同义」排除——typed `MEASURE <interval>` 现按官方语义在**当前选择的一条曲线**上按固定**弧长**间距放 `POINT`（`LINE`/`ARC`/开放 `LWPOLYLINE`/`SPLINE`/椭圆弧；`CIRCLE`/整圈 `ARC`/完整 `ELLIPSE`/周期闭合折线含起点 mark；开放曲线不在端点之外放点、余量如实保留；每个 mark 是活动层模型空间新 `POINT`，源曲线保留；一条事务/一步撤销），裸命令 `measure.needs_interval`，`MEASURE B …` 不在文法内（块放置走 `DIVIDE`）⇒ 状态为**部分实现**（无块放置）；测量入口的真实名字仍是 `DIST`（`CommandId::Measure`）。计入 **980 已实现（289 完整 + 691 部分）/ 1 未实现（`TRACE` 同名不同义）**。同一批的交互层能力已写进对应行：裸 `HATCHEDIT` 打开 Hatch Edit 对话框（字段来自 `cad_status.hatchEdit`，仍写真实 `HATCHEDIT <option>` 行）、裸 `HATCH` 进入 Pick points 捕获、`PAGESETUP SAVE|RENAME|DELETE` 命名页面设置库（`.ymodel` `variables.page_setups`，不升 minor）、表格单元格选择 + 上下文面板（`cad_status.tableCell`）、`UCS`/`UCSMAN` 具名表与 `MLSTYLE`/`LAYERSTATE` 表落到 `.ymodel` 头部、动态输入 P0（`cad_status.dynamicInput`，无 7 键/负值；标注输入与 DynLock 后由第九十二/九十四轮接线）、拾取候选与 `SELECTIONCYCLING`/Shift+Space、`GRIPSIZE`/`GRIPOBJLIMIT` 为真实 Options 字段。证据仅 Linux Rust/前端契约与构建，GUI/GPU/像素/真机 NOT VERIFIED。

> **2026-12-19 增补（第九十一轮交互层同步，不改变 980 已实现计数）**：本批不新增官方命令名，只落交互层：
> Grips 会话 P0（点击夹点→hot 不写；`Space`/`Enter` 循环 `Stretch→Move→Rotate→Scale→Mirror`；首 `Esc` 结束会话、次 `Esc` 取消；
> `Move` 走 `MoveEntities` 一条事务/一步撤销；`cad_status.gripSession` 状态投影、状态栏只读徽标与右键 `grip` 段；`Rotate`/`Scale`/`Mirror`
> 提交与 `Copy`/`Base point` 后由第九十二/九十四轮接线（见对应增补）、多夹点、ghost 预览、热夹点颜色仍 pending；ghost 预览已于第九十六轮实现）；动态输入浮层**只读**字段（`dynFieldRows`；entry 生产者未接、
> 不建 DOM input、无浮层内编辑）；选择循环 `SC i/n` 状态栏徽标（只读、点击/列表盒未接）；Plot 对话框 Page setup 下拉与 `Add...`
> （选择只载入字段不写盘、无名字→布局绑定；`Import…`/跨文件 `PSETUPIN` 仍 pending）与 `PAGESETUP SAVE|RENAME|DELETE` 前端准入。
> `HATCHEDIT` 对话框、`HATCH` Pick points 捕获、表格单元格选择（`cad_status.tableCell`）、命名页面设置库与 `GRIPSIZE`/`GRIPOBJLIMIT` 保持第九十轮状态。
> 证据仅 Linux Rust/前端契约测试与构建，GUI/GPU/像素/真机 NOT VERIFIED。

> **2026-12-20 增补（第九十三轮能力同步，不改变 980 已实现计数）**：本批不新增官方命令名，状态计数不变：
> `ATTDEF`/`-ATTDEF`/`BATTMAN`/`BATTORDER`/`TABLEDIT` 保持完整实现，`PSETUPIN`/`-PSETUPIN`/`TABLE` 保持部分实现。
> - **HATCH 创建期边界选项**：Pick points 载荷 `HatchPickOptions { boundary_set, excluded, additions }` 接 Rust 创建管线
>   （边界集只限 Pick Points；Remove 重发现不删源；Add 合并整实体闭形 loop；具名拒绝见 `HATCH` 行）；前端捕获当时尚未接选项
>   （第九十四轮已接会话选择子/Ribbon 三行并投影摘要；仍无交互对象点选式 Remove/Add、无当前视口默认边界集）；`HATCHEDIT ADDBOUNDARIES`/`REMOVEBOUNDARIES` 命令级真实，对话框内边界增删仍 pending。
> - **ATTDEF/BATTMAN**：ATTDEF 对话框接 Lock/Annotative/Width/Oblique/Boundary width；BATTMAN 对话框 Move Up/Down 走真实 `BATTORDER`
>   （constant 拒绝 `attribute.constant_order`），Sync 走 `ATTSYNC`；`Multiple lines`/`Justification`/`Text style`/`Pick point` 与
>   BATTMAN 的 Select block/Edit/Remove/Apply/Settings 当时仍 pending（第九十五轮起 `Edit`/`Remove` 已真实）；connector 分开读写 group 70/280 锁位并合并到域 `locked_position`。
> - **PSETUPIN 跨文件导入**：新增 `PSETUPIN LIST <path>` / `PSETUPIN FROM <path> <name>... [REDEFINE]`（`-PSETUPIN` 同；`*` 选全部），
>   源仅 `.ymodel`（≤128MiB、路径 ≤4096B），宿主经 PlatformFiles 读取 + DocumentArchive 解码，整批原子合并进当前库头部
>   `variables.page_setups`（不升 minor、无撤销步），保留旧同一图纸复制；Page Setup Manager `Import...` 真实接线
>   （路径输入 + 名称勾选 + Redefine/Cancel）。仍 pending：只支持 `.ymodel`、无原生文件选择器、无进度分包/增量解码。
> - **Table 行列命令**：`TABLEDIT INSERTROW ABOVE|BELOW`、`DELETEROW`、`INSERTCOL LEFT|RIGHT`、`DELETECOL` 真实（锚定当前
>   `tableCell`，纯 `table_entity::ops` 重建 `TableGeometry`，保留单元内容与格式/合并/边距/宽高，一条事务/一步撤销）；
>   contextual-table 6 项在有 cell 时真实、无 cell 仍 pending；数据格式/样式对话框、逐行边距、per-table direction/format 写回仍 pending。
> - **选择循环候选列表**：`cad_status.selectionCycling.candidateRows[]` 投影真实候选行（最多 16、全有或全无）；状态栏徽标在有通道时
>   可点击循环（无通道只读），`SelectionCycleList` 列表盒显示真实标签/高亮/点击循环（无通道或拒绝时只读说明）；值 `2` 的浮动候选对话框已于第九十四轮接线（非 Windows 模态；像素呈现仍 pending）。
> - **MTEXT 格式写回纯模型**：新增 `text-format-edit.ts`（Bold/Italic/Underline/Color 可逆编辑、全文/UTF-16 区间、未知码保留、畸形拒绝），
>   未接 UI（raw textarea 选区不是解码区间；第九十五轮已接 UI）；背景/分栏/字段仍未建模。
>
> 第九十一轮增补中「选择循环徽标只读/点击与列表盒未接」「`Import…`/跨文件 `PSETUPIN` 仍 pending」已被本条取代；证据仅 Linux Rust/前端
> 契约测试与构建，GUI/GPU/像素/真机 **NOT VERIFIED**。


> **2026-12-20 增补（第九十四轮能力同步，不改变 980 已实现计数）**：本批不新增官方命令名，状态计数不变。
> - **Grips R/S/M（P0）**：`GRIP_MODE_WIRED` 五模式全 true（Stretch/Move/Rotate/Scale/Mirror）；Rotate/Scale/Mirror 走既有
>   `RotateEntities`/`ScaleEntities`/`MirrorEntities` 整选择预检，一条事务/一步撤销；Mirror 默认替换源、Copy 保留源并把新 id 回写选择；
>   Rotate/Scale Copy 与 Stretch Copy 按名拒绝 `grip.copy_pending`；零/恒等为 no-op；无 ghost；多夹点/3D 夹点/热夹点颜色仍 pending。
> - **布局视口对象化 P0（`.ymodel` minor 63）**：`PaperViewport` 增 `frame`/`source_handle`/`locked`/`hide_plot`（旧默认省略，旧档字节不变）；
>   1:1 同纸空间 `AcDbViewport` 帧链接校验（`viewport.frame_missing`/`wrong_type`/`wrong_space`/`duplicate`）；`FORMAT_MINOR=63`；
>   `MVIEW`/`VPORTS` 同一 combined write 建帧；`LAYOUT COPY` 克隆并重指帧（`layout.copy.viewport_frames`），`ERASE`/`LAYOUT DELETE` 级联；
>   选中帧属性只读 4 行，几何编辑 `viewport.not_a_polyline`、属性写 `viewport.read_only`；`hide_plot`/图层 Plot 列走打印窄规则。
>   `locked` 当时仅存储（P0；第九十五轮已参与 `VPSCALE`/`ALIGNSPACE`/`VPSYNC` 拒绝）；DXF/DWG 帧导出/夹点、MVIEW 选项、剪裁/着色/MAXACTVP/视口锁交互仍 pending（第九十五轮 MVIEW `LOCK`/`HIDEPLOT`/`POLY` 已接）。
> - **HATCH 边界集前端**：`DrawTool::apply_hatch_pick_option` 从当前真实选择写 BoundarySet/Remove/Add；会话选择子
>   `HATCHBOUNDARYSET`/`HATCHREMOVEBOUNDARIES`/`HATCHADDBOUNDARIES`；Ribbon 三行真实；`cad_status.tool.hatchPick` 计数摘要。
>   仍无画布内对象点选式 Remove/Add、当前视口默认边界集、Select Objects、关联性、实时预览（`HPGAPTOL` 于第 60 轮实现，见 `HATCH` 行）。
> - **DynLock**：`cad_status.dynamicInput.locked[]`（x/y/distance/angle）经瞬态 `dynLock*` ToolParameter 通道；`constrained_point`
>   在 snap→polar/ORTHO 后应用锁，预览与提交同源；锁在步进/undo/cancel/complete/切模式清除；浮层挂锁只认宿主回传；未做 7 键/持久化/其它 DYNMODE。
> - **选择循环值 2**：`selectionCyclingModal` 在 value=2 + enabled + candidates≥2 + 真实 `candidateRows` 时渲染浮动候选对话框
>   （非 Windows 模态；行点击/Enter 走同一 `cycle_selection`，Esc 本地关闭；不接管焦点）；值 0/1 仍列表盒。
> - **MTEXT 写回现状**：纯模型 `text-format-edit.ts` 仍在但**未接 UI**（第九十五轮已接 UI）；第九十四轮仅调研写回 UI 解码选区映射，未改仓库。
> - 第九十三轮增补中 HATCH 前端捕获与选择循环值 2 对话框的旧 pending 表述、第九十一轮中
>   Rotate/Scale/Mirror 提交与 Copy/Base point 的旧 pending 表述已被本条取代。证据仅 Linux Rust/前端契约测试与构建，GUI/GPU/像素/真机 **NOT VERIFIED**。


> **2026-12-20 增补（第九十五轮能力同步，不改变 980 已实现计数）**：本批不新增官方命令名，状态计数不变。
> - **HATCH 关联性 P0（`.ymodel` minor 64）**：`HatchGeometry.assoc.paths`（`loop_index`+`boundaries`，严格校验）创建/编辑保留、DXF 组 71/97/330 读写（有效句柄，缺句柄诊断不伪造）、`hatchEdit.associative` 真实；**仅记录，不自动重建/降级**（2026-12-21 S5 已补齐自动重建/退化，见 `HATCH` 行）；`ASSOCIATE`/`DISASSOCIATE`/`DRAWORDER BOUNDARY` 仍按名拒绝（第九十六轮起 `HATCHEDIT ASSOCIATE`/`DISASSOCIATE` 已真实，`DRAWORDER BOUNDARY` 仍拒绝）。
> - **BATTMAN EDIT/REMOVE**：`BATTMAN EDIT <block> <tag> [TAG/PROMPT/DEFAULT/MODES]`、`BATTMAN REMOVE <block> <tag>` 真实（定义级 patch 一条事务/一步撤销；tag 改名迁移所有引用值；constant/最后属性/未知/重复/空编辑拒绝），Manager Edit Attribute 表单 + Remove 二次确认；`Apply`/`Select block`/`Settings`/`Help` 仍 pending。
> - **MTEXT 写回 UI P0**：`text-format-map.ts` raw/plain 源映射 + `text-format-dialog.ts` 选区模型；Plain 改只读可选 textarea，Bold/Italic/Underline/Color（ACI）/Clear 作用于真实选区（无选区/单行 TEXT/畸形/切 token 拒绝）；Apply 仍走唯一 `cad_set_selected_text`；Ribbon 仍 pending、Undo/Redo 未做（第九十六轮已做对话框本地 Undo/Redo）。
> - **DYN 7 键**：`DYNPIVIS`/`DYNPICOORDS`/`DYNPIFORMAT`/`DYNDIGRIP`/`DYNDIVIS`/`DYNTOOLTIPS`/`DYNINFOTIPS` 入持久偏好（`interaction.dyn*`、`CadSettingKey` 50 键）、`MODELLED_SYSTEM_VARIABLES` 39、`SETVAR`/`SYSVDLG`/`SYSVARMONITOR`；`DYNPIVIS`/`DYNPICOORDS`/`DYNPIFORMAT` 接真实显示/输入语义，其余 4 键仅读写/投影（行为 pending）；`DYNMODE` 0..3 未动。
> - **布局视口 P1**：`MVIEW LOCK|UNLOCK [<index>]`/`HIDEPLOT ON|OFF [<index>]`/`POLY`；`VPCLIP POLY`/`OBJECT`（`DELETE` 按名拒绝）；属性可写 `viewport_locked`/`viewport_hide_plot`，`locked` 令 `VPSCALE`/`ALIGNSPACE`/`VPSYNC` 拒绝；`MVSETUP`/`LAYOUTWIZARD` 建帧；`MVIEW ON/OFF`/`SHADEPLOT`/`FIT`/`RESTORE`/`LAyer`/`OBJECT` 按名拒绝；不升 minor。
> - 第九十三/九十四轮增补中 HATCH 关联性仅调研、BATTMAN Edit/Remove pending、MTEXT 写回未接 UI、DYN 7 键未做、MVIEW 选项未做、视口属性只读的旧表述已被本条取代。证据仅 Linux Rust/前端契约测试与构建，GUI/GPU/像素/真机 **NOT VERIFIED**。


> **2026-12-20 增补（第九十六轮能力同步，不改变 980 已实现计数）**：本批不新增官方命令名，状态计数不变。
> - **Table 单元格格式/锁 P0（`.ymodel` minor 65）**：`TableCellFormat` 下沉 `cad-domain`、`TableCellState(u8)`（内容/格式锁、只读、关联）；cell 可选 `format`/`state` 仅非默认写出、`FORMAT_MINOR=65`/`has_table_cell_format_state`、pre-65 正确读档、DXF state/format 往返；`TABLEDIT LOCK|UNLOCK <r> <c> [CONTENT|FORMAT|ALL]`（UNLOCK 保留只读/关联）、`TABLEDIT FORMAT … DATATYPE/UNIT/FMT`（不兼容 `tabledit.format_conflict`）；内容锁 `tabledit.content_locked`、格式锁 `tabledit.format_locked`；`MATCHCELL` 复制 format 不复制 state、目标格式锁/只读 `matchcell.format_locked`；行列保留 format/state；`cad_status.tableCell.state`；显示渲染/完整数据格式对话框未接。
> - **HATCH 关联编辑**：`HPASSOC` 根偏好 `hatchAssoc`/`SETVAR`/`SYSVDLG`（默认 1、只接受 0/1、`MODELLED_SYSTEM_VARIABLES` 40；0 只阻止新关联）；`HATCHEDIT DISASSOCIATE` 清 `assoc`（不变 `hatchedit.unchanged`）；`HATCHEDIT ASSOCIATE` 预选 hatch+闭合边界对象按已存环重建（不匹配/多 hatch/无源/块成员拒绝，不重写几何，内部点形式未建模）；Hatch Edit 对话框/上下文 Ribbon 关联行真实；仍不自动重建/降级（S5；2026-12-21 S5 已补齐，见 `HATCH` 行）。
> - **Plot/PDF Options**：Plot Options 8 项固定真值/pending（对象线宽/透明度 true、plot styles/background false，其余 pending 带原因）；Printer/Plotter 只读、不伪造 PC3；`PdfOptionsDialog` + `cad/pdf-options.ts` 9 项只读（2 固定、1 not applicable、6 pending），Plot 对话框入口；DWF/DWFx 拒绝测试钉住；未改输出器/PC3/CTB/STB。
> - **EATTEDIT Text Options/Properties**：payload/文法 style/justify/width/oblique/wrap/annotative/layer/color/linetype/lineweight（+位置/字高/旋转），一事务/undo；`locked_position` 只锁位置；值层锁定 `attribute.layer_locked`、未知样式/对正拒绝；`ATTSYNC` 重置实例覆盖（含 value-level annotative）且 `locked_position` 保留位置；`cad_status` 的 text/properties 行、Enhanced Attribute Editor 三页签真实；ATTDEF STYLE/JUSTIFY 真实；`Select block`/`Backwards`/`Upside down`/`Plot style`/`Help` 等 pending。
> - **Grips ghost P1**：`ghost_transform`（Move/Rotate/Scale/Mirror + Stretch 热夹点几何，Mirror 交换 winding）；overlay 批预算 64/256/20k，超限/缺字体/不支持表示 → 整幅不画 + 单条 `overlay.grip-ghost-*`；fingerprint/OverlayInputs 接入；仅 2D 热会话热夹点拖动、Copy 被拒不出 ghost；只读无事务、每帧重建（无驻留缓存）。
> - **MTEXT UI P1**：对话框本地 Undo/Redo（100 步、内容+格式、IME 安全、不动图纸撤销）、Strike/Overline、字符级 Clear 6 属性（保留字体/字高/段落）、ColorChooser（ACI/ByLayer/ByBlock/真彩）；Ribbon 仍 pending。
> - **调研 35**：Layer States `.las` 导入/导出清单（无官方文本规范、社区 2022+ 结构、290 语义冲突、需真实夹具、`.las` 与点云扩展名冲突需嗅探）；仅调研，未实现。
> - 本节取代第九十五轮增补中 `HATCHEDIT ASSOCIATE`/`DISASSOCIATE` 仍按名拒绝、MTEXT 对话框 Undo/Redo 未做、Grips ghost pending 等旧表述。证据仅 Linux Rust/前端契约测试与构建，GUI/GPU/像素/真机 **NOT VERIFIED**。

## 部分实现 → 完整实现 晋升计划（50 条，2026-11-09 起）

> **2026-11-24 范围修订（ADR-0054/ADR-0055）**：二维几何/尺寸约束不再按 ADR-0043 D14 的“不做
> 约束求解器”整体排除；`GEOMCONSTRAINT`/`DIMCONSTRAINT`/`DC*`/`DELCONSTRAINT`/
> `AUTOCONSTRAIN`/`CONSTRAINTBAR`/`CONSTRAINTSETTINGS` 进入有界二维约束的支持域（3D 装配/配合、
> 全局优先级、特征历史仍是非目标）。块属性模型（ATTDEF/ATTRIB）也由 ADR-0055 从全局排除移到
> 支持域。`GEOMCONSTRAINT` 的 LINE 首片已实现（共享 `cad-constraint`；关系集写入
> `tables/constraints.json`，minor 33，打开时重解并装回会话；机械视图渲染徽标）；
> 其余约束命令在实现并补齐事务/DXF/渲染契约之前仍是 `部分实现`；不得因为范围放开而改状态。

> **这不是验收，是排期与口径。** 目标是把 50 条已经存在的 `部分实现` 命令在**支持域内**补到
> `完整实现`。晋升后该命令行不再写任何「界」；做不到的保留 `部分实现` 并缩小界，绝不把缺口
> 改写成空成功。

**晋升口径**

- `完整实现` = 该命令在其支持域内没有剩余的可写明缺口（覆盖表与 `docs/compatibility.md` 都不再
  列界）。
- **全局范围声明**（不再逐条计入某命令的界）：3D/实体/曲面/B-rep、UCS、无人值守对话框/逐选项
  提示、多文档、OS 级剪贴板、真实打印样式/绘图仪、协作/云端、**关联性/反应器**（R58 起
  标注对一个 CIRCLE/ARC 源的单向上游有界关联与同事务重建已实现；完整双向对象图/点关联/
  反应器仍属构建级范围）、**厚度/拉伸方向**、**材质与命名打印样式**。这些是构建级范围，
  不是单条命令的晋升
  目标。**二维约束与块属性不属于全局排除**：ADR-0054 只放开有界二维几何/尺寸约束（三维装配/
  配合、全局优先级与特征历史仍排除）；ADR-0055 放开块属性模型，状态在实现落地前仍是 `部分实现`。
- **未建模能力（会阻止相关命令晋升，不得当作豁免）**：多段线宽度/`plinegen`/顶点子菜单、
  文字字形镜像（`MIRRTEXT=1`）、分类/自定义对象特性、MULTILEADER 导入未覆盖的内容（背景/分栏/
  自定义箭头/打断/非默认平面）、实体标志位/挤出矢量、标注文字的字形级对齐/排版、`3DFACE` /
  `2D SOLID` 实体、文字行距/段落间距、多段线样式（REVCLOUD Calligraphy）。落在这些能力的命令
  **保留 `部分实现`**，并在界里写明具体缺的能力。
- 命令自身的选项顺序、提示文案与系统变量副作用仍按 AutoCAD 2026 帮助页核对；**已核对过**
  `ALIGN`/`LENGTHEN`/`BREAK`/`DIVIDE`/`SELECTSIMILAR`/`MATCHPROP`/`SETBYLAYER`/`LIST`/
  `DIMSPACE`/`TORIENT` 的 2026 ENU 页面，并据此修正了三处实现偏差（ALIGN 三对点禁缩放、
  SELECTSIMILAR 默认仅图层+类型、DIMSPACE Auto = 2×标注文字高度）。
- 支持域内做不到的能力必须保留**具名拒绝**，该命令继续算 `部分实现`。
- 晋升不新增命令名，因此不改 `CommandId`/`COMMAND_TABLE`/UI catalog/i18n；只改实现、契约测试、
  本条文档与 `docs/compatibility.md`。

**分批与退出条件**

| 批次 | 命令 | 退出条件（支持域内） |
| --- | --- | --- |
| P1 | `ALIGN` `LENGTHEN` `BREAK` `DIVIDE` `SELECTSIMILAR` `MATCHPROP` `SETBYLAYER` `LIST` `DIMSPACE` `TORIENT` | 1/3 对点对齐、四种 LENGTHEN 模式、`F` 首点与多段线打断、椭圆/样条/含 bulge 折线等分与块等分、按属性相似选择、MATCHPROP 设置子集、SETBYLAYER 透明度与块内、LIST 全部已建模属性、DIMSPACE 间距值、TORIENT 全模式 |
| P2 | `CHAMFER` `FILLET` `PEDIT` `JOIN` `OFFSET` `STRETCH` `MIRROR` `EXPLODE` `QSELECT` `FILTER` | Angle/Trim/Multiple/Undo 与多段线、PEDIT Join/Width/Fit/Spline/Decurve/Edit vertex、折线/样条连接、椭圆偏移、文本整体拉伸与多边形窗口、全部实体镜像、标注/多重引线/非均匀块分解、QSELECT/FILTER 全属性与 Append/Exclude |
| P3 | `OVERKILL` `AUDIT` `QDIM` `DIMTEDIT` `REVCLOUD` `WIPEOUT` `TEXTMASK` `TXT2MTXT` `HATCHEDIT` `SSX` | 共线/部分重叠去重、AUDIT 可修复项、QDIM 圆/弧、DIMTEDIT 全选项、矩形/多边形修订云线、WIPEOUT/TEXTMASK 边框模型、TXT2MTXT 选项、HATCHEDIT 图案/颜色、SSX 全属性 |
| P4 | `LAYDEL` `-LAYDEL` `LAYMRG` `-LAYMRG` `LAYFRZ` `LAYLCK` `LAYULK` `LAYTHW` `RENAME` `-RENAME` | 图层表写入纳入 `DrawingUndoRecord`（一条事务/一步撤销），并补齐图纸空间/块内实体与 Settings 选项；基础改动是 `cad-history` 的 `LayerPatch` + 应用器 |
| P5 | `CLIP` `CLIPIT` `VPORTS` `VPSCALE` `VPCLIP` `LAYVPI` `LAYOUTMERGE` `LAYOUTWIZARD` `MVIEW` `MVSETUP` | `cad-db` 新增 image clip 写路径与 `Layout`/`PaperViewport` 变更 API；`LAYVPI` 另需 per-viewport 图层状态模型 |

**进度**：

- P1 **已完成**（2026-11-09）：9 条晋升（`ALIGN` `BREAK` `DIVIDE` `SELECTSIMILAR` `MATCHPROP`
  `SETBYLAYER` `LIST` `DIMSPACE` `TORIENT`），`LENGTHEN` 因开放样条延长未实现保留 `部分实现`。
  **2026-11-15 补齐**：开放样条延长按声明的端点切线直尾实现（增量精确、原曲线逐点不变、接缝 C0/G1），
  `LENGTHEN` 晋升为**完整实现**。
- P2 **已完成**（2026-11-09）：按严格口径 2 条晋升（`CHAMFER` `OFFSET`）；其余保留 `部分实现`：
  **2026-11-15 补齐**：`FILLET` 的 SPLINE 对与零半径全部平面对（含 CIRCLE↔CIRCLE）已实现，晋升为**完整实现**；
  `STRETCH` 的多边形/lasso **交互捕获**已接线（`stretchWindow` 参数）、`JOIN` 的 `JOIN CLOSE` 混合 SPLINE 已闭合
  （`Spline.closed` + DXF 70 bit 1 往返），三者都晋升为**完整实现**。
  `PEDIT`（多段线宽度/`plinegen`/顶点子菜单）、`QSELECT`/`FILTER`（分类/自定义特性）。
  `MIRROR`（`MIRRTEXT=1` 字形镜像）与 `EXPLODE`（`EXPMODE`/`EXPLMODE` 会话通道）已于
  2026-11-24 补齐并晋升为**完整实现**。
- P3 **已完成**（2026-11-09）：按严格口径 3 条晋升（`OVERKILL` `AUDIT` `QDIM`）；其余保留
  `部分实现`：`SSX`（`THICKNESS`/`VECTOR`；`FLAG` 已于 2026-12-06 实现）、
  `DIMTEDIT`（字形级对齐）、`REVCLOUD`（`Calligraphy`）、
  `TEXTMASK`（`3dface`/`Solid`）。`TXT2MTXT` 的 `UNIFORM` 行距 2026-11-15 已实现并晋升为**完整实现**；
  `HATCHEDIT` 的 `Add/Remove Boundaries` 已实现并计入完整实现（本段历史表述已过期）。
- P4 **基础完成**（2026-11-10）：`cad-history` 的 `LayerPatch` + 应用器已落地；`LAYDEL`/`-LAYDEL`、`LAYMRG`/`-LAYMRG`、`LAYFRZ`、`LAYLCK`、`LAYULK`、`LAYTHW`、`RENAME`/`-RENAME`、`LAYERSTATE RESTORE` 的图层表写入均纳入 `DrawingUndoRecord`（一条事务/一步撤销）。仍保留图纸空间/块内实体与 Settings 选项边界，故仍为**部分实现**，没有把边界算作完成。
- P4 **部分推进**（2026-11-15）：`LAYDEL`/`-LAYDEL` 补齐**图纸布局与块定义内实体**（`cad-db` 单一 `entities` 表按 `layer` 过滤）并剪除各图纸视口的该层 `layer_overrides` 键，实体补丁 + 布局补丁 + 层行一条事务/一步撤销 ⇒ 两条晋升为**完整实现**；`laydel.layer_in_use` 拒码随之删除。同一轮 `LAYTHW` 补齐**每个图纸布局/视口的冻结覆盖**（`layer_overrides` 中 `true` 项清除；显式 `false` 覆盖、视口裁剪/矩阵与 `frozen_in_new_viewport` 保留），层补丁 + 布局补丁一条事务/一步撤销 ⇒ 也晋升为**完整实现**（旧文档「本构建无视口模型」的借口经测试证伪：旧实现下 2 个新测试确实失败）。同一轮 `RENAME`/`-RENAME` 补齐 **`LINETYPE` kind**：改名在 `cad-db` 的单次校验写入内把层属性/实体属性的引用一并级联（一次 revision、一次 `ChangeSet`），撤销/重做对称 ⇒ 两条晋升为**完整实现**；`Continuous` 不可改名、创建/删除线型仍不支持。同一轮 `LAYMRG`/`-LAYMRG` 补上**各图纸视口 `layer_overrides` 的源层键剪除**（此前会留下指向已删层的死键，且 `layout_patches` 硬编码为空），与实体/层行同一条记录 ⇒ 两条晋升为**完整实现**（交互 Settings 属全局范围；目标固定为当前层是声明的偏离）。仍保留 `LAYFRZ`/`LAYLCK`/`LAYULK` 的界（视口级冻结标记 + 嵌套/xref 拾取），故 P4 未整体完成。
- P5 **部分完成**（2026-11-10）：`cad-db` 布局/视口写 API + `LayoutPatch` 已落地；`LAYOUT` 的 `NEW/RENAME/DELETE`、`LAYOUTMERGE`（升为**已实现**）、`LAYOUTWIZARD` 的布局创建、`VPORTS`/`-VPORTS`、`VPCLIP RECT`、`VPSCALE`、`PAGESETUP`/`-PAGESETUP`、`PSETUPIN`/`-PSETUPIN`、`MVIEW`、`LAYOUTWIZARD` 纸张已真实写入并一条事务/一步撤销。`CLIP`/`CLIPIT` 2026-11-15 从具名拒绝改为真实命令（两条晋升为**完整实现**）；`STRETCH` 的多边形/lasso 交互捕获接线（晋升为**完整实现**）；`JOIN` 为 `Spline` 增加 `closed` 标志（DXF 70 bit 1 往返 + 闭环出图）并让 `JOIN CLOSE` 的混合 SPLINE 真正闭合（晋升为**完整实现**）。`LAYOUTWIZARD` 2026-11-15 补齐**等分格视口排列**（`ARRANGE`，复用 `VPORTS` 的网格助手并铺在本次 Authored 纸张上）⇒ 晋升为**完整实现**（打印设备/打印样式/标题栏与交互提示属全局范围，逐条具名报告）。仍保留 `MVSETUP`、视口选择与多边形裁剪边界（跨文件页面设置已于 2026-12-20 以仅源 `.ymodel` 的 `PSETUPIN LIST|FROM` 落地）；`VPMAX`/`VPMIN` 仍是会话标记。每批落地后更新本表、总计与 `docs/compatibility.md`，并单独提交。

## 严格完整 wave（2026-11-24 起，进行中）

> **这不是验收，是当前排期与口径。** 本轮目标是把命令从 `部分实现`/具名拒绝推进到支持域内
> **没有剩余可写缺口**的 `完整实现`；不放宽为“改状态不实现”，也不把 ADR 全局范围缺口算作
> 单命令完成。当前清单 **289 完整 / 690 部分 / 2 未实现**，只有真正合并且契约测试通过的
> 命令才改状态。

| 批次 | 范围 | 状态 |
| --- | --- | --- |
| M1a 图层/视口 | `LAYLCK`/`LAYULK`/`LAYFRZ`（跨空间选择 + `Vpfreeze`）、`VPMAX`/`VPMIN` 文档对账 | **已合并**（+4 complete） |
| M1b 3D 图元 | `BOX`/`CONE`/`CYLINDER`/`SPHERE`/`TORUS`/`WEDGE` 的 typed 选项与 `ELEV`；`PYRAMID` 的 typed 正则 n 边形底（复用 `POLYGON` 顶点数学 + 既有 authored B-rep），2026-11-24 B7a 补上 `Top radius` 截断（`PyramidNgonFrustum`，同一 `ngon_ring` + 同一 authored 平面 B-rep） | **已完成** 7/7；`PYRAMID` 已晋升完整实现，剩余 `Edge`/已有多边形作底属交互提示（ADR 全局范围） |
| M1c 3D 运算 | `UNION`/`SUBTRACT`/`INTERSECT` 提交前单壳校验、`XEDGES`、`3DORBIT`/`3DPAN` | **已合并**（+6 complete；`3DZOOM` 仍 partial） |
| M1d 参数管理器 | `PARAMETERS`/`-PARAMETERS`/`PARAMETERSCLOSE` + Parametric→Manage 面板 | **已合并**（+3 complete + 面板） |
| M1e 全局范围核对 | `-PURGE`（别名无独有缺口）、`DIMDISASSOCIATE`/`DIMREGEN`/`DIMREASSOCIATE`（关联性属全局范围）；`DIMREASSOC` 的文字恢复补成真实写后也晋升 | **已合并**（+5 complete：`-PURGE`、`DIMDISASSOCIATE`、`DIMREGEN`、`DIMREASSOCIATE`、`DIMREASSOC`）；`BLOCK?`/`NCOPY`/`MOCORO` 仍 partial（各有真实缺口，见各行；`LAYERPMODE`/`LAYCUR`/`LAYMCH`/`LAYMCUR` 已在 2026-11-24 图层选择收口晋升；`DIMROTATED`/`BTRIM`/`BEXTEND`/`CDORDER` 已在 2026-11-24 严格收口 V 晋升）；R59 起 `DIMDISASSOCIATE`/`DIMREGEN` 补成真实写并见各自行 |
| M1f 2D 小缺口 | `TEXTALIGN`/`TCIRCLE`/`DONUT`/`HATCHGENERATEBOUNDARY`/`ADDSELECTED`/`GETSEL`/`MEASUREGEOM`/`CENTERMARK`/`CENTERLINE` | **已合并**（+9 complete；CENTERMARK/CENTERLINE 的普通 LINE 非关联模型是声明边界） |
| M1g 2D 严格收口 II | `CHPROP`（typed 属性列表）、`BREAKATPOINT`（CIRCLE/整椭圆/椭圆弧/开放 SPLINE/闭合 LWPOLYLINE）；`CHANGE`/`FLATTEN` 扩写但仍有具名缺口 | **已合并**（+2 complete；`CHANGE` 的 change-point 与 `FLATTEN` 的 3D/派生显示缺口见各行） |
| M2 块属性 | ADR-0055：ATTDEF/ATTRIB 模型、minor 14、DXF/渲染/命令/面板 | **已合并**（+13 complete；ATTIN/ATTOUT/ATTEXT/EATTEXT 文件 lane 仍 partial） |
| M3 约束 | ADR-0054：有界二维几何约束求解器、minor **33**/轴坐标 **34**/终点坐标 **35**/POINT **36**（16 未用）、DXF 节点 | P0/P1、长度/角度/半径/直径/轴向/坐标尺寸与 DXF/DWG 导入导出已接线；其它尺寸仍 partial |
| M4 动作录制器 | ADR-0056：ACTRECORD/ACTSTOP/ACTUSERINPUT/ACTUSERMESSAGE/ACTMANAGER | **已合并**（+7 complete + Manage 面板；无真实文件对话框/GUI 证据） |
| M1h 填充/底图/视口 | `HATCH`/`-HATCH` 支持域闭合（关联性/预览为全局范围）、`IMAGEATTACH` 旋转 + 图纸布局、`VPSYNC` 可选主视口、`HATCHEDIT` 索引对账 | **已合并**（+5 complete；`HATCHEDIT` 的 `ORIGIN`/`PATTERNFILE` 早已实现，索引 stale 本次修正） |
| M1i 报告/会话 | `BCOUNT`（整图/选择集）、`DBLIST`（块成员+三空间）、`JULIAN <date>`、`ALIASEDIT` 持久化、`PAGESETUP`/`-PAGESETUP` | **已合并**（+6 complete；`SYSVARMONITOR` 因无后台通知/持久化仍 partial） |
| M1j 参照编辑族 | `REFEDIT`/`-REFEDIT`/`REFSET`/`REFCLOSE` 的成员图层/绘图次序/渲染属性回写、动态可见性成员保留与描述符剪除、嵌套引用保留 + 嵌套实例具名拒绝 | **已合并**（+4 complete） |
| M1k 文本屏幕/托盘/查找大小写 | `TEXTSCR`/`GRAPHSCR` 接共享 chrome 文本屏幕（`cad_status.textScreen`，正文复用命令行历史同一折叠与序列化，无第二套历史）；`TRAYSETTINGS` 接状态栏托盘与托盘设置面（`cad_status.traySettings`，唯一开关即该会话旗标；无状态栏载体按名拒绝）；`FINDMATCH` 接入 `-FIND`/`FIND` 同一匹配器（ON 区分大小写，覆盖 MTEXT/单行 TEXT/MULTILEADER/表格单元格） | **已合并**（+4 complete；无 GUI/像素/真机证据） |
| M1l 图层历史/漫游 | `LAYP` 恢复层属性 + 覆盖的快照（一次 LayerPatch/一步撤销）、`LAYWALK` 通配符过滤 | **已合并**（+2 complete；`LAYERSTATE` 因无 DWG 命名状态表仍 partial） |
| M1m 元数据/系统变量/单位/信息/页面设置 | `DWGPROPS` 摘要元数据、`SYSVDLG` 编辑/保存/恢复、`UNITS`/`-UNITS` 单位格式与读数、`ACADINFO` 真实配置、`document_times` 时间戳、`PSETUPIN`/`-PSETUPIN` 边界对账 | **已合并**（+5 complete：`DWGPROPS`、`SYSVDLG`、`ACADINFO`、`UNITS`、`-UNITS`；`-PSETUPIN` 从完整降回 partial：跨文件未实现（2026-12-20 已补仅源 `.ymodel` 的跨文件导入，仍为 partial）；`TIME`/`EDITTIME` 已存时间戳但耗时/计时器未跟踪，仍 partial） |
| M1n 查找/重复/边框 | `FINDINCLUDE` 块/xref 通道、`MULTIPLE` 捕获重复、`TFRAMES` 图像/遮罩边框开关 | **已合并**（+3 complete；`HIGHLIGHTNEW` 因渲染器无第四标志位仍 partial） |
| M1o 镜像/分解 | `MIRROR` 的 `MIRRTEXT=1`（`Text.mirrored` + DXF 71 bit2/MTEXT normal）与 `EXPLODE` 的 `EXPLMODE` 会话通道 | **已合并**（+2 complete；`Text.mirrored` 占 minor 15） |
| M1p XPLODE 属性控制 | `XPLODE` 的 `All`/`Color`/`LAyer`/`LType`/`LWeight`/`Inherit from parent block`/`Explode` typed 控制、属性值回退为块定义 `ATTDEF`、非均匀/冻结层/XREF 具名拒绝；`TOLERANCE` 单元格语法缺口保持 partial | **已合并**（+1 complete） |
| M1q 编组持久化 | `tables/groups.json`（minor 17）、`GROUP`/`-GROUP`/`UNGROUP`/`GROUPEDIT` 写入与撤销、DXF/DWG `AcDbGroup` 往返 | **已合并**（+4 complete；`CLASSICGROUP` 面板仍只读，保持 partial） |
| M1r 命名视图持久化 | `tables/views.json`（minor 18）、`VIEW`/`-VIEW`/`VIEWGO`/`NEWVIEW` 保存/删除/恢复/撤销、DXF/DWG `VIEW` 表往返、pan/orbit 导航历史 | **已合并**（+4 complete；`VIEWBACK`/`VIEWFORWARD` 仍 partial） |
| M1s 2D 收口 V | `CDORDER` 逐绘制顺序范围重排、`BTRIM`/`BEXTEND` 复用 TRIM/EXTEND 目标派发、`DIMROTATED` 文字覆盖 + 对象选择形式 | **已合并**（+4 complete；交互提示仍属全局范围） |
| M1t 图层选择收口 | `LAYCUR`/`LAYMCH`/`-LAYMCH`/`LAYMCUR` 支持模型空间与图纸布局的顶层对象（含顶层 INSERT）；`LAYERPMODE` 改为文档头设置并持久化（只有 OFF 写入 `document.json`，旧档逐字节不变） | **已合并**（+5 complete；嵌套块成员/块定义成员/子图元仍按名拒绝，交互 Select objects 属全局范围） |
| M1u 严格收口 B7a | `PYRAMID` 的 `Top radius` 截断（`PyramidNgonFrustum` + 同一 `ngon_ring`/authored 平面 B-rep，`0`=顶点、等半径 `pyramid.equal_radii`、越界 `pyramid.top_radius`）；`DIMREASSOC` 恢复被覆盖的标注文字到测量值（预选、逐实体报告、无覆盖不写、非标注写前拒绝、一条事务/一步撤销） | **已合并**（+2 complete；`PYRAMID` 剩余 `Edge`/已有多边形作底与 `DIMREASSOC` 的源对象关联同为 ADR 全局范围） |
| M5 其他面板 | 发布/传递/标准/CUI/点云/PDF 底图 | 分析完成；多数是 `L`/架构级缺口，按 ADR/子系统逐个评估 |
| M1v 2D 收口/接线（2026-12-06） | `SELECTSIMILAR` 默认与图层属性、`SSX FLAG`、`REVCLOUD` typed 坐标、`GEOMCONSTRAINT CONCENTRIC` + 两点 `DIMCONSTRAINT ALIGNED/DISTANCE`、UI 接线（CLASSICGROUP/机械/概念） | **已合并**（无 complete 计数变化；`CLASSICGROUP` 面板仍 partial，缺 `GROUPEDIT ADD` 当前选择；两 LINE 距离仍具名拒绝） |
| M1w 2D 收口 II（2026-12-06） | `HATCHEDIT` 图纸布局、`TEXTMASK MASK SOLID` + `WIPEOUT FRAME`、`QSELECT`/`FILTER` 块实例成员 | **已合并**（无 complete 计数变化；`TEXTMASK` 的 `3dface` 与 `QSELECT`/`FILTER` 的自定义特性仍 partial） |
| M1x 属性文件/导航（2026-12-06） | `ATTOUT`/`ATTIN` CSV 文件通道；`cad_orbit` phase 收口 ViewCube 拖拽 | **已合并**（无 complete 计数变化；`ATTOUT`/`ATTIN` 仍 partial：仅 `.csv`、无提取模板、不特判 constant；pinch 仍无 phase） |

**已明确的诚实缺口**：`ARCHIVE`、`STANDARDS`、`CHECKSTANDARDS`、全部 `CUI*`、`CUSTOMIZE` 仍是
架构级未建模（sheet set / DWS / CUIx），不得靠改状态凑数；点云/PDF 内容与约束求解器属于新子系统，
需要各自的 ADR/模型后才能进入 complete。

## 已实现 / 部分实现命令索引（按字母序）

> 本索引覆盖官方清单里所有当前为「已实现」或「部分实现」的名字（含 `-` 别名）；
> 状态与说明与下方全量清单逐条一致，边界细节以 `docs/compatibility.md` 为权威。
> 另列一个**项目自己的多词选择子** `POLYGON CIRCUMSCRIBED`（不属于官方 981 条，不计入总计）。

| Command | 状态 | 说明 |
| --- | --- | --- |
| `-3DOSNAP` | 部分实现 | 具名拒绝（`-3dosnap.unsupported: no 3D object-snap model`）。 |
| `-ACTSTOP` | 完整实现 | `ACTSTOP` 的命令行拼写，同一实现与文件桥拒绝。 |
| `-ACTUSERMESSAGE` | 完整实现 | `ACTUSERMESSAGE` 的命令行拼写，同一实现。 |
| `-ARCHIVE` | 部分实现 | 具名拒绝（`-archive.unsupported`）：本构建无图纸集归档打包模型；命令行拼写。 |
| `-ARRAY` | 部分实现 | `ARRAY` 的命令行拼写，同一实现与边界（含 `RECT`/`POLAR`） |
| `-ATTACH` | 部分实现 | 具名拒绝（`-attach.unsupported`）：不附着外部参照或底图；命令行拼写。 |
| `-ATTDEF` | 完整实现 | `ATTDEF` 的命令行拼写，同一实现（含 `WIDTH`/`WRAP`/`OBLIQUE`/`LOCK`/`ANNOTATIVE` 语法；bare 对话框为 `ATTDEF`）。 |
| `-ATTEDIT` | 完整实现 | `ATTEDIT` 的命令行拼写，作用于该块全部 INSERT。 |
| `-ATTEXT` | 部分实现 | 具名拒绝（`-attext.unsupported`）：本构建的经典提取走 `ATTEXT` / `-EATTEXT` / `EATTEXT` typed 行；`-ATTEXT` 保持具名拒绝（本构建不提供 `-ATTEXT` 的 typed 语法，避免第二条提取路径）。 |
| `-BCPARAMETER` | 部分实现 | 具名拒绝（`-bcparameter.unsupported`）：本构建无动态块参数模型；命令行拼写。 |
| `-BEDIT` | 部分实现 | `-BEDIT <块名>`：`BEDIT` 的命令行拼写，同一实现/会话与拒绝；裸 `-BEDIT` 按 `bedit.needs_block` 拒绝。 |
| `-BLOCK` | 已实现 | `BLOCK` 的命令行拼写；同一实现/写入路径。 |
| `-BOUNDARY` | 完整实现 | 一个内部点 → 每个发现的闭合环一条闭合非关联多段线（含嵌套岛）；边界仅整实体圆/完整椭圆/闭合多段线、同 `+Z` 平面；**选项（载荷携带）**：`Boundary set` 用命名实体子集替换全图自动发现（校验直取/模型空间/可见/闭合候选；空集 `boundary.set_empty`、非候选 `boundary.set_not_candidate`，**绝不悄悄放宽回全图**），`Island detection` 开启时外层与每个内层各写一条折线并用 `boundary.islands` 明说「闭合折线不能携带孔洞列表，外层/孔洞关系仅由该诊断表达」，关闭时只写外层并把每个被跳过的内层逐条具名（`boundary.island_detection_off`）；整组环一条事务/一步撤销，源实体保留 |
| `-BREPLACE` | 部分实现 | 具名拒绝（`-breplace.unsupported`）：BREPLACE 的命令行拼写。 |
| `-BVSTATE` | 部分实现 | 只读：每个选中 INSERT 的活动动态块可见性状态（`-bvstate.report`）；无 INSERT 报 `-bvstate.no_selection`，无状态报 `-bvstate.not_set`；不设置状态。 |
| `-COLOR` | 完整实现 | `COLOR` 的命令行拼写，同一解析器与 dispatch（同一令牌、同一拒绝码；裸形式仍报告）。 |
| `-COMPARE` | 部分实现 | 具名拒绝（`-compare.unsupported: this build has no drawing-compare/diff model`）。 |
| `-COPYTOLAYER` | 部分实现 | 真实编辑：同 COPYTOLAYER，命令行拼写；一条事务/一步撤销。 |
| `-DATAEXTRACTION` | 部分实现 | 具名拒绝（`-dataextraction.unsupported: this build has no data-extraction/attribute-template model`）。 |
| `-DGNATTACH` | 部分实现 | 具名拒绝（`-dgnattach.unsupported: DGN underlays are not implemented`）。 |
| `-DGNEXPORT` | 部分实现 | 具名拒绝（`-dgnexport.unsupported: this build has no DGN exporter`）。 |
| `-DGNIMPORT` | 部分实现 | 具名拒绝（`-dgnimport.unsupported: this build has no DGN importer/exporter or mapping model`）。 |
| `-DIMINSPECT` | 部分实现 | 具名拒绝（`-diminspect.unsupported`）：同一具名拒绝的命令行拼写。 |
| `-DIMSTYLE` | 完整实现 | `DIMSTYLE` 的命令行拼写：同一解析器与同一处理器，七个选项（`LIST`/`CURRENT`/`SET`/`NEW`/`MODIFY`/`RENAME`/`DELETE`）逐项测试证明无第二条路径 |
| `-DWFATTACH` | 部分实现 | 具名拒绝（`-dwfattach.unsupported: this build has no DWF/DWFx underlay or export model`）。 |
| `-EATTEXT` | 部分实现 | `ATTEXT` 的命令行拼写：`-EATTEXT <path> [CDF|SDF|DXF] [TEMPLATE <path>]`，同一提取语法/格式/写入路径与 `attext.*` 拒绝码；只读、Viewer-legal；裸命令走稳定 `-eatttext.needs_path` 回退。边界同 `ATTEXT`（CDF/SDF 真实，DXF 为有界 ASCII DXF 提取子集，模板支持属性 tag、15 个 `BL:` 字段与 `C:QUOTE`/`C:DELIM` CDF 指令（SDF/DXF 忽略指令），无对话框）。 |
| `-ETRANSMIT` | 部分实现 | 具名拒绝（`-etransmit.unsupported`）：本构建无 eTransmit/zip 打包模型；命令行拼写。 |
| `-EXPORT` | 部分实现 | 具名拒绝（`-export.unsupported`）：请用 PLOT/EXPORT；本构建只有一条矢量导出路径；命令行拼写。 |
| `-FIND` | 完整实现 | `-FIND <needle>`：与 `FIND` 同一遍历与匹配实现（模型空间 + 全部图纸布局，按画出来的文本）；比较方式读取会话 `FINDMATCH`（默认 OFF = ASCII 不区分大小写，ON = 区分大小写）；只报告、不写库 |
| `-GRAPHICSCONFIG` | 部分实现 | 具名拒绝（`-graphicsconfig.unsupported: renderer/graphics configuration is owned by the host`）。 |
| `-GROUP` | 完整实现 | `GROUP` 的别名（同一 `CommandId`/持久编组表路径）；建组/改名/增删成员各一条事务一步撤销，DXF/DWG 导入导出 `AcDbGroup` |
| `-HATCH` | 完整实现 | `HATCH` 的命令行拼写：同一解析器/处理器与同一支持域（整实体闭合边界 + LINE/ARC 边链；solid/user/predefined/gradient 与 `PATTERN`/`PATTERNFILE`）；hatch 写入边界所在空间（模型空间或同一图纸布局，`hatch.block_space`/`hatch.mixed_space` 按名拒绝）；创建期关联性 P0（第九十五轮，minor 64）与 S5 自动重建/退化（2026-12-21）见 `HATCH` 行（边界经 MOVE/STRETCH/GRIPSTRETCH/ERASE/TRIM/EXPLODE/参数与约束更新后同事务重建，`hatch.rebuilt`/`hatch.association_lost`；`HATCHEDIT ASSOCIATE`/`DISASSOCIATE` 第九十六轮真实，`HPASSOC` 亦真实），实时预览仍 pending；**2026-12-20 第九十四轮**：Pick points 载荷与前端捕获/会话选择子/Ribbon 三行均接 `HatchPickOptions`（边界集/Remove/Add 从当前真实选择取 refs；`cad_status.tool.hatchPick` 计数摘要） |
| `-HATCHEDIT` | 完整实现 | `HATCHEDIT` 的命令行拼写：同一解析器与同一处理器（含 `ORIGIN` 与 `PATTERNFILE`；`ASSOCIATE`/`DISASSOCIATE` 同 `HATCHEDIT`（第九十六轮真实），`Annotative`/`DRAWORDER BOUNDARY` 仍按名拒绝） |
| `-HYPERLINK` | 部分实现 | 具名拒绝（`-hyperlink.unsupported: this build has no hyperlink storage model`）。 |
| `-IMAGE` | 部分实现 | 只读报告所有 IMAGE 实体（id/空间/file key/pixels/visible/clip/origin，`-image.*` 诊断码）；Viewer-legal，不写库。 |
| `-IMAGEADJUST` | 部分实现 | 真实：选中一个 IMAGE，`IMAGEADJUST <brightness> <contrast> <fade> [MONO|COLOR]` 或 `RESET`（各 0..=100，50/50/0 中性）；一条事务/一步撤销；渲染顺序 mono→contrast→brightness→fade-to-background（声明近似）。 |
| `-INPUTSEARCHOPTIONS` | 部分实现 | 具名拒绝（`-inputsearchoptions.unsupported`）：同一具名拒绝的命令行拼写。 |
| `-INSERT` | 已实现 | `INSERT` 的命令行拼写；同一实现/写入路径。 |
| `-INSERTCONTENT` | 部分实现 | 具名拒绝（`-insertcontent.unsupported: this build has no content-palette insertion model`）。 |
| `-INTERFERE` | 部分实现 | 具名拒绝（`-interfere.unsupported: the command-line INTERFERE prompt is not modeled; use INTERFERE with the current selection`）。 |
| `-LAYDEL` | 完整实现 | `LAYDEL` 的命令行拼写，同一实现：全部空间实体 + 各图纸视口 `layer_overrides` 剪除 + 层行，一条事务/一步撤销。 |
| `-LAYER` | 已实现 | 裸命令/`? [pattern]` 为只读图层表报告（名称/可见/off/frozen/locked/当前层，`layer.entry`；`*`/`?` 通配符过滤，无匹配报 `layer.no_match`）；写形式一行一个选项（大小写不敏感）：`NEW/N`、`MAKE/M`、`SET/S`、`RENAME/R`、`DELETE/D`、`ON`/`OFF`、`FREEZE/F`/`THAW/T`、`LOCK/LO`/`UNLOCK/U`、`COLOR/C`（ACI 数字/七个标准色名/`aci:N`/`#RRGGBB`/`rgb:…`）、`LTYPE/L`、`LWEIGHT/LW`、`PLOT/P Y/N`；名单逗号分隔，含空格的值/名称可用双引号；整行原子（先解析全部名称与值再发布候选库），一条事务/一步撤销（多行 patch 同一 `DrawingUndoRecord`），无变化为 `layer.unchanged` 且不升修订；`MAKE`/`SET` 复用当前层规则（locked/frozen/off 先拒绝），`OFF`/`FREEZE` 对当前层按 `layer.current_*` 拒绝；写形式经 Work-only `SetLayerProperty` 载体，Viewer 拒绝。逐选项交互重提示属全局范围。 |
| `-LAYMCH` | 完整实现 | `LAYMCH` 的别名，同一实现：第一个选中对象的层为目标，其余顶层对象（模型/图纸空间，含顶层 INSERT）移入；一条事务/一步撤销 |
| `-LAYMRG` | 完整实现 | `LAYMRG` 的命令行拼写，同一实现：实体重写 + 源层行删除 + 各图纸视口该层覆盖键剪除，一条事务/一步撤销。 |
| `-LINETYPE` | 完整实现 | `LIST`/`SET <name>`；**`CREATE <name> <dash>,<gap>,… [DESCRIPTION <text>]`**（名称按共享命名语法、重复大小写不敏感 `linetype.exists`、`Continuous` 保留、图案按 DXF 组 49 元素校验：正=划、负=空、有限、至少一段可见划 `linetype.bad_pattern`）与 **`DELETE <name>`**（在用 `linetype.in_use` 报出引用者、`linetype.continuous_undeletable`）真写线型表，一条事务/一步撤销；导出写全部行、导入可重建，创建行有往返测试；`-LINETYPE` 同选择子/同解析器/同处理器；`DESCRIPTION` 带文本按 `linetype.description_not_modelled` 拒绝（行无描述列） |
| `-LWEIGHT` | 部分实现 | 同一线宽显示报告的命令行拼写。 |
| `-MARKUPASSIST` | 部分实现 | 具名拒绝（`-markupassist.unsupported: this build has no collaboration markup/trace model`）。 |
| `-MARKUPIMPORT` | 部分实现 | 具名拒绝（`-markupimport.unsupported: this build has no collaboration markup/trace model`）。 |
| `-MLEDIT` | 部分实现 | `MLEDIT` 的命令行拼写，同一实现与边界 |
| `-MTEXT` | 部分实现 | `MTEXT` 创建工具的别名（同一两角 + 终端文本捕获）；无第二实现 |
| `-OBJECTSCALE` | 部分实现 | 具名拒绝（`-objectscale.unsupported`）：同一具名拒绝的命令行拼写。 |
| `-OVERKILL` | 完整实现 | `OVERKILL` 的命令行拼写：同一语法、同一去重实现，同输入产出字节级相同结果；非法参数由共享语法拒绝且不记录 |
| `-PAGESETUP` | 完整实现 | 裸命令只读报告；typed 形式写入 Authored PLOTSETTINGS（纸张/比例/旋转），未知布局/空纸名/非正尺寸/非正比例在写前按名拒绝；一条事务/一步撤销；同一解析器 ⇒ `SAVE <name> <layout>`/`RENAME <old> <new>`/`DELETE <name>` 三个命名页面设置库首词形式同样可用（库写只动 `.ymodel` 头部 `variables.page_setups`）；绘图仪/CTB/STB 属 ADR 全局范围。 |
| `-PAN` | 完整实现 | `PAN` 的命令行拼写：同一相机移动实现，只改视图、不写库/不入撤销（按设计，非缺口） |
| `-PARAMETERS` | 完整实现 | 命令行列/编辑器 `NEW|SET|RENAME|DELETE` 与表达式语法；读形式输出参数表；名字/引用/循环等错误按名拒绝；一条事务/一步撤销。 |
| `-PARTIALOAD` | 部分实现 | 具名拒绝（`-partiaload.unsupported: no partial layer-index open/load model`）。 |
| `-PDFATTACH` | 部分实现 | 具名拒绝（`-pdfattach.unsupported: PDF underlays are not implemented`）。 |
| `-PDFIMPORT` | 部分实现 | 具名拒绝（`-pdfimport.unsupported: PDF geometry import is not implemented`）。 |
| `-PDFSHXTEXT` | 部分实现 | 具名拒绝（`-pdfshxtext.unsupported: PDF SHX text conversion is not implemented`）。 |
| `-PLOT` | 部分实现 | 具名拒绝（`-plot.unsupported`）：请用 PLOT；本构建只有一条矢量出图路径；命令行拼写。 |
| `-PLOTSTAMP` | 部分实现 | 具名拒绝（`-plotstamp.unsupported`）：本构建无打印戳记模型；命令行拼写。 |
| `-PLOTSTYLE` | 部分实现 | 具名拒绝（`-plotstyle.unsupported`）：打印样式列表的命令行拼写。 |
| `-POINTCLOUDATTACH` | 部分实现 | 真实后台附件：`POINTCLOUDATTACH <path> [<x> <y> <z>] [<scale>]`（`-POINTCLOUDATTACH` 同实现）；经宿主 named-file 桥读文件，原生载体后台线程解码（phase `decode`/`finalize`，`cad_status.pointCloudAttachProgress` 投影，终态 done/stale/cancelled/failed 状态行），按活动 UCS `WorkPlane` 的基点/旋转及可选 UCS 局部原点/缩放生成一个 `AcDbPointCloud` 并内嵌内容寻址 `pointcloud` 资源；创建走共享 create 漏斗一条事务/一步撤销。`dom-canvas`/无文件桥按 `unsupported-runtime: pointcloudattach` 拒绝；坏扩展名/无文档/Viewer 在宿主读取前按名拒绝；解码错误保留 `pointcloud.*` 标记。裁剪/样式/颜色映射/管理器/提取未实现（其余 `POINTCLOUD*` 仍具名拒绝）；仅 Linux Rust 契约/后台 worker 测试；真实 GUI/GPU/大文件性能/其它载体运行时 NOT VERIFIED。 |
| `-POINTCLOUDMANAGER` | 部分实现 | 具名拒绝（`-pointcloudmanager.unsupported: no point-cloud attachment/crop/style model`）。 |
| `-PSETUPIN` | 部分实现 | `PSETUPIN` 的命令行拼写，共用同一解析器：保留同一图纸布局复制，并同样支持跨文件 `LIST <path>` / `FROM <path> <name>... [REDEFINE]`（源仅 `.ymodel`、无原生文件选择器） |
| `-PUBLISH` | 部分实现 | 具名拒绝（`-publish.unsupported`）：本构建无批量发布模型；命令行拼写。 |
| `-PURGE` | 完整实现 | `PURGE` 的命令行拼写：别名规范化到同一 `CommandId::Purge` 与同一处理器（裸命令/`Layer`/`Block`/`Style`/`Linetype`），无别名独有缺口 |
|  `-REFEDIT` | 完整实现 | 真实：`REFEDIT`/`-REFEDIT` 仅接受一个直接可寻址的相似变换（均匀缩放 > 0 + 旋转 + 平移、非镜像）模型空间 INSERT，把可见块成员按 INSERT 变换克隆到模型空间（一条事务），源 INSERT 走会话隐藏；`REFSET ADD|REMOVE`（裸 = ADD）只改会话工作集；`REFCLOSE SAVE` 逆变换写回成员几何、**图层**（取克隆）与**绘图次序**（按克隆相对序在既有成员槽位上置换，未编辑成员不动）以及变更的渲染属性，新增宿主对象移入块、移出成员删除并把其 id 从动态可见性描述符剪除，一条事务/一步撤销；`DISCARD` 删除克隆、块定义不变。嵌套 INSERT 成员按引用保留（提取合成放置、写回合成逆变换），嵌套实例选择按 `refedit.nested` 拒绝；隐藏的动态可见性成员不提取、不改写且描述符保留。全局范围：参照淡显/锁定显示概念、交互拾取提示/对话框、外部参照编辑子系统（本构建无 xref 编辑会话）、会话状态不可撤销（撤销删光克隆会清理会话）；QSAVE 应用层拒绝（`refedit.save_blocked`）。 |
| `-RENAME` | 完整实现 | `RENAME` 的命令行拼写，同一实现：六种 kind 真实重命名，含 `LINETYPE` 与其引用级联，一条表补丁/一步撤销。 |
| `-RENDER` | 部分实现 | 具名拒绝（`-render.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| `-SCALELISTEDIT` | 完整实现 | `SCALELISTEDIT` 的命令行拼写：同一解析器与同一处理器（读写同一 `ACAD_SCALELIST` 表，旧 `write_unsupported` 已移除） |
| `-SHADEMODE` | 部分实现 | 具名拒绝（`-shademode.unsupported: no 3D shaded display mode; VSCURRENT owns the 2D display token`）。 |
| `-SHAREVIEW` | 部分实现 | 具名拒绝（`-shareview.unsupported: no Autodesk cloud sharing/view model`）。 |
| `-STYLE` | 已实现 | `STYLE` 的命令行拼写，同一 grammar/写入路径与边界 |
| `-TABLE` | 部分实现 | 真实创建（与 `TABLE` 同实现）：`-TABLE <rows> <cols> <col_width> <row_height> <x> <y>`，+X/+Z、空单元格/Standard、一条事务/一步撤销；无对话框。
| `-UNITS` | 完整实现 | 与 `UNITS` 同一实现臂：裸命令报告实时单位/精度/长度格式/角度设置；`<unit> <precision>`、`LENGTH <format>`、`ANGLE <format> <precision>`、`ANGLE DIRECTION ...` 写同一 `document.json` 头部（一条 revision、无 undo patch）；存储设置驱动状态栏坐标、命令窗口回显与测量诊断排版；`$INSUNITS` 插入缩放与 Units 对话框属全局范围。 |
| `-VIEW` | 部分实现 | `VIEW` 的别名，同一实现 |
| `-VISUALSTYLES` | 部分实现 | 具名拒绝（`-visualstyles.unsupported: no visual-style/3D display model; VSCURRENT owns the 2D display token`）。 |
| `-VPORTS` | 部分实现 | `VPORTS` 的别名，同一实现（显式网格 + 对称标准配置；同一次写入建链接的 `AcDbViewport` 帧实体）；同一边界 |
| `-WBLOCK` | 部分实现 | typed `-WBLOCK` 三种形态：`<block-name> <path.dxf|dwg>` 写独立块文件（闭合块定义+嵌套块+成员/依赖样式表行+块基点 INSERT）；`* <path>` 把当前整图经 connector 导出管线（`ExportRequest`/`ConnectorRegistry`、宿主 `ExportOptions`、`ExportSpace::Model`，等同整图另存）写成独立 DXF/DWG；`SELECT <path>` 把当前选择集（模型空间顶层整实体）连同渲染属性/ATTDEF、依赖图层/样式表与选中 INSERT 可达块定义（含嵌套）写成独立 DXF/DWG。三者均经宿主 named-file 写通道；不修改文档/不升修订/不入历史；空选择/纸面/块成员/子元素/跨文档/坏路径/扩展名按名 `wblock.*` 零写入；无文件系统 `unsupported-runtime: wblock`；DWG 为实验性有损 writer。裸 `-WBLOCK` 仍为 `-wblock.unsupported`；交互式 Insertion base/对话框未实现。 |
| `-XBIND` | 部分实现 | 具名拒绝（`-xbind.unsupported`）：本构建无外部参照绑定/插入模型；命令行拼写。 |
| `-XREF` | 部分实现 | 只读：外部参照导入溯源报告（`-xref.entry`/`-xref.summary`）；附着/卸载/重载/绑定未实现。 |
| `3DALIGN` | 部分实现 | 三对点全 3D **刚性**对齐（旋转+平移，不缩放、不反射）：6 点交互捕获（源1/目标1/源2/目标2/源3/目标3，与 ALIGN 同序）→ 主机提交“三源点+三目标点”的 `Points`；源/目标三角形各构造右手正交标架，`R = V·Uᵀ`（det=+1）、`t = q1 − R·p1`，经共享变换漏斗原地修改，一步事务/一步撤销，图层/属性保持；空选择/非有限/重合/共线/非全等/不可变换几何按名 `3dalign.*` 拒绝零写入，恒等 `3dalign.unchanged`，Work-only；1/2 对点形式、缩放与反射未实现（用 2D ALIGN）。 |
| `3DARRAY` | 部分实现 | 具名拒绝（`3darray.unsupported: 3D arrays are not modeled; use ARRAY/ARRAYRECT/ARRAYPOLAR`）。 |
| `3DCLIP` | 部分实现 | 具名拒绝（`3dclip.unsupported: no 3D clipping-plane model`）。 |
| `3DCORBIT` | 部分实现 | 具名拒绝（`3dcorbit.unsupported: no continuous 3D orbit controller`）。 |
| `3DDISTANCE` | 部分实现 | 具名拒绝（`3ddistance.unsupported: no interactive 3D distance navigation`）。 |
| `3DDWF` | 部分实现 | 具名拒绝（`3ddwf.unsupported: DWF/DWFx export is not implemented; use PLOT for SVG/PDF`）。 |
| `3DEDITBAR` | 部分实现 | 具名拒绝（`3deditbar.unsupported: no NURBS/spline edit bar`）。 |
| `3DFACE` | 部分实现 | 具名拒绝（`3dface.unsupported: no 3DFACE entity model`）。 |
| `3DFLY` | 部分实现 | 具名拒绝（`3dfly.unsupported: no 3D fly navigation`）。 |
| `3DFORBIT` | 部分实现 | 具名拒绝（`3dforbit.unsupported: no free 3D orbit controller`）。 |
| `3DMESH` | 部分实现 | 具名拒绝（`3dmesh.unsupported: no free-form mesh creation model`）。 |
| `3DMOVE` | 部分实现 | 具名拒绝（`3dmove.unsupported: no 3D move gizmo`）。 |
| `3DORBIT` | 完整实现 | `ORBIT` 的别名：同一相机/拖动处理与拒绝路径，无第二导航引擎；`3DORBITCTR` 仍是独立具名拒绝。 |
| `3DORBITCTR` | 部分实现 | 具名拒绝（`3dorbitctr.unsupported: no 3D orbit-center model`）。 |
| `3DOSNAP` | 部分实现 | 具名拒绝（`3dosnap.unsupported: no 3D object-snap model`）。 |
| `3DPAN` | 完整实现 | `PAN` 的别名：同一导航漏斗与拒绝路径，无第二导航引擎。 |
| `3DPOLY` | 部分实现 | 具名拒绝（`3dpoly.unsupported: no 3D polyline entity model`）。 |
| `3DPRINT` | 部分实现 | 具名拒绝（`3dprint.unsupported: no 3D print model`）。 |
| `3DPRINTSERVICE` | 部分实现 | 具名拒绝（`3dprintservice.unsupported: no STL export or 3D print service`）。 |
| `3DROTATE` | 部分实现 | 具名拒绝（`3drotate.unsupported: no 3D rotate gizmo`）。 |
| `3DSCALE` | 部分实现 | 具名拒绝（`3dscale.unsupported: no 3D scale gizmo`）。 |
| `3DSIN` | 部分实现 | 具名拒绝（`3dsin.unsupported: 3DS import is not implemented`）。 |
| `3DSWIVEL` | 部分实现 | 具名拒绝（`3dswivel.unsupported: no 3D swivel navigation`）。 |
| `3DWALK` | 部分实现 | 具名拒绝（`3dwalk.unsupported: no 3D walk navigation`）。 |
| `3DZOOM` | 部分实现 | 具名拒绝（`3dzoom.unsupported: no perspective 3D zoom navigation`）。 |
| `ABOUT` | 已实现 | chrome 本地选择子：打开 About 对话框（与 File > About 同一路径） |
| `ACADINFO` | 完整实现 | 裸命令报告产品版本/构建 + 目标 OS/架构 + 文档修订/实体数/单位/精度/应用域；`ACADINFO <file.json>` 经宿主 named-file 桥写出**版本化 `yacr.acadinfo` v1 JSON**（`notCollected` 明列许可证/硬件/模块），非 `.json` 目标与无 sink 宿主按 `acadinfo.*` 拒绝。无对话框/许可证/硬件/模块枚举属全局范围。 |
| `ACISIN` | 部分实现 | 具名拒绝（`acisin.unsupported: ACIS (SAT) import is not implemented`）。 |
| `ACISOUT` | 部分实现 | 具名拒绝（`acisout.unsupported: ACIS (SAT) export is not implemented`）。 |
| `ACTBASEPOINT` | 部分实现 | 具名拒绝（`actbasepoint.unsupported: action-recorder macros are not modeled (no recorder state, file, or playback)`）。 |
| `ACTIVITYINSIGHTSCLOSE` | 部分实现 | 具名拒绝（`activityinsightsclose.unsupported: this build has no Activity Insights data model`）。 |
| `ACTIVITYINSIGHTSOPEN` | 部分实现 | 具名拒绝（`activityinsightsopen.unsupported: this build has no Activity Insights data model`）。 |
| `ACTMANAGER` | 完整实现 | Manage→Action Recorder 面板 + `LIST/PLAY/DELETE/CONTINUE`；回放逐步经正常命令漏斗，失败报步骤号；`DELETE` 只删会话条目、不删磁盘文件。 |
| `ACTRECORD` | 完整实现 | 开始会话宏录制，只捕获成功执行的非控制命令（规范化选择子 + 保留原拼写参数）；typed 目标路径经宿主文件桥；无文件桥按 `unsupported-runtime: action-recorder` 拒绝。 |
| `ACTSTOP` | 完整实现 | 停止录制并把版本化 JSON 宏写到目标路径；无文件桥/写失败按名拒绝；会话条目保留。 |
| `ACTUSERINPUT` | 完整实现 | 记录一个“等待用户输入”步骤；回放在此暂停，等待 `ACTMANAGER CONTINUE`。 |
| `ACTUSERMESSAGE` | 完整实现 | 记录消息步骤；回放按步骤显示/暂停；不执行任意脚本。 |
| `ADCCLOSE` | 部分实现 | 具名拒绝（`adcclose.unsupported: this build has no DesignCenter content palette`）。 |
| `ADCENTER` | 部分实现 | 具名拒绝（`adcenter.unsupported: this build has no DesignCenter content palette`）。 |
| `ADCNAVIGATE` | 部分实现 | 具名拒绝（`adcnavigate.unsupported: this build has no DesignCenter content palette`）。 |
| `ADDSELECTED` | 完整实现 | `ADDSELECTED <x> <y>` 按选中类型/属性新建一个实体（LINE/CIRCLE/ARC/POLYLINE/INSERT/POINT/TEXT/MTEXT），保留图层/颜色/线型/线宽/透明度；其余种类按名拒绝 |
| `ADJUST` | 部分实现 | 具名拒绝（`adjust.unsupported: this build has no underlay/image fade-contrast-monochrome model`）。 |
| `ALIASEDIT` | 完整实现 | `ADD <alias> <target>`/`REMOVE <alias>`/`LIST`/bare；运行时别名先于静态表解析（可遮蔽内建），仅删除运行时行；`ADD`/`REMOVE` 经宿主 `preference.json` 根键 `commandAliases` 持久化并在新会话恢复，写入失败按 `aliasedit.not_persisted` 回滚；目标失效/冲突的持久行在启动时按名丢弃并记诊断；无交互对话框（ADR 全局范围） |
| `ALIGN` | 已实现 | 1 对点移动、2 对点平移+旋转+可选均匀缩放、3 对点平面**刚性**（旋转+平移，不缩放）；退化/非共面/非全等/镜像按名拒绝；3 对点的 3D 平面旋转属全局范围 |
| `ALIGNSPACE` | 完整实现 | **八位小数**的键入形式 `ALIGNSPACE <model_ax> <model_ay> <paper_ax> <paper_ay> <model_bx> <model_by> <paper_bx> <paper_by>`（两对模型↔图纸点，处理器需要两对才能推出比例；编一个 1:1 是造假），构造与载荷相同的 `Points`；比例/平移写入 `model_to_paper`，一条事务/一步撤销；Work-only、需图纸空间、退化点对/无视口按名拒绝；旋转仍按 `alignspace.rotation_ignored` 声明（无字段可存） |
| `AMECONVERT` | 部分实现 | 具名拒绝（`ameconvert.unsupported: this build has no AME solid model`）。 |
| `ANALYSISCURVATURE` | 部分实现 | 具名拒绝（`analysiscurvature.unsupported: this build has no 3D curvature/draft/zebra analysis display`）。 |
| `ANALYSISDRAFT` | 部分实现 | 具名拒绝（`analysisdraft.unsupported: this build has no 3D curvature/draft/zebra analysis display`）。 |
| `ANALYSISOPTIONS` | 部分实现 | 具名拒绝（`analysisoptions.unsupported: this build has no 3D curvature/draft/zebra analysis display`）。 |
| `ANALYSISZEBRA` | 部分实现 | 具名拒绝（`analysiszebra.unsupported: this build has no 3D curvature/draft/zebra analysis display`）。 |
| `ANIPATH` | 部分实现 | 具名拒绝（`anipath.unsupported: this build has no camera-animation model`）。 |
| `ANNORESET` | 部分实现 | 具名拒绝（`annoreset.unsupported`）：本构建无注释性对象模型。 |
| `ANNOUPDATE` | 部分实现 | 具名拒绝（`annoupdate.unsupported`）：本构建无注释性对象模型。 |
| `APERTURE` | 已实现 | `APERTURE <n>`（整像素 1..=50）写会话孔径并让 snap/候选拾取真实使用（overlay 于配置默认值；PICKBOX 保持独立）；bare 为只读报告 |
| `APPAUTOLOADER` | 部分实现 | 具名拒绝（`appautoloader.unsupported: this build has no plug-in autoloader registry`）。 |
| `APPLOAD` | 部分实现 | 具名拒绝（`appload.unsupported: no plug-in/application loader model`）。 |
| `APPSTORE` | 部分实现 | 具名拒绝（`appstore.unsupported: the host owns this browser/store/chrome action`）。 |
| `ARC` | 已实现 | 三点弧；payload 可写 `(center,radius,start,sweep)`（负 sweep = CW），S-C-E/S-C-A/S-E-A 的几何都可表达；交互关键字 SCE/SCA/SEA/Continue 尚未接线 |
| `ARCHIVE` | 部分实现 | 具名拒绝（`archive.unsupported`）：本构建无图纸集归档打包模型。 |
| `ARCTEXT` | 已实现 | 沿选中 ARC 等角步放置逐字符 `TEXT`（切线旋转、倒置翻转），保留高度/样式/字体/图层，源文字被消费；每字符一个 TEXT 是声明表示偏离；+Z、单行 |
| `AREA` | 已实现 | — |
| `ARRAY` | 部分实现 | 路由 + **键入形式**：`ARRAY RECT <rows> <cols> <row-spacing> <col-spacing>` 与 `ARRAY POLAR <items> <fill-angle> <center-x> <center-y>` 写入规划器已读的同一会话通道并重新派发既有载荷（份数/摆放/上限/撤销步仍是规划器的）；`-ARRAY` 与 `ARRAYCLASSIC` 证明是同一命令（`array_router`），共用该键入行；拒绝码 `array.count`/`array.spacing`/`array.angle`/`array.cap`（规划器自己的常量）/`array.selection` | **仍部分实现**：关联性、`Levels`、旋转网格（`ANGLE`）与 `Path` 无模型/无通道；`ARRAYCLASSIC` 的旧式对话框属 chrome/全局 |
| `ARRAYCLASSIC` | 部分实现 | 路由 + **键入形式**：`ARRAY RECT <rows> <cols> <row-spacing> <col-spacing>` 与 `ARRAY POLAR <items> <fill-angle> <center-x> <center-y>` 写入规划器已读的同一会话通道并重新派发既有载荷（份数/摆放/上限/撤销步仍是规划器的）；`-ARRAY` 与 `ARRAYCLASSIC` 证明是同一命令（`array_router`），共用该键入行；拒绝码 `array.count`/`array.spacing`/`array.angle`/`array.cap`（规划器自己的常量）/`array.selection` | **仍部分实现**：关联性、`Levels`、旋转网格（`ANGLE`）与 `Path` 无模型/无通道；`ARRAYCLASSIC` 的旧式对话框属 chrome/全局 |
| `ARRAYCLOSE` | 部分实现 | 具名拒绝（`arrayclose.unsupported`）：本构建无关联阵列编辑状态。 |
| `ARRAYEDIT` | 部分实现 | 具名拒绝（`arrayedit.unsupported`）：本构建无关联阵列编辑状态。 |
| `ARRAYPATH` | 部分实现 | 真实 v1：当前选择第一个实体为路径、其余为项目，等弧长分布，`ARRAYPATH <count> [ALIGN]`；一条事务/一步撤销；无关联性/持久路径参数。 |
| `ARRAYPOLAR` | 部分实现 | 独立、非关联副本；角度步长改为 AutoCAD 规则：半圈 `fill/(items−1)`、整圈 `fill/items`；负 fill 支持；关联编辑未建模 |
| `ARRAYRECT` | 部分实现 | 独立、非关联副本；**有符号行/列间距**（负值向负方向阵列）；`Levels`/网格 `angle` 无工具参数通道；`Path`/关联编辑未建模 |
| `ARX` | 部分实现 | 具名拒绝（`arx.unsupported: no ObjectARX loader model`）。 |
| `ASSISTANTCLOSE` | 部分实现 | 具名拒绝（`assistantclose.unsupported: this build has no Autodesk Assistant model`）。 |
| `ASSISTANTOPEN` | 部分实现 | 具名拒绝（`assistantopen.unsupported: this build has no Autodesk Assistant model`）。 |
| `ATTACH` | 部分实现 | 具名拒绝（`attach.unsupported`）：不附着外部参照或底图。 |
| `ATTACHURL` | 部分实现 | 具名拒绝（`attachurl.unsupported: this build has no hyperlink storage model`）。 |
| `ATTDEF` | 完整实现 | 定义作为块成员创建（tag/prompt/default/flags/order/text placement；语法已接 `WIDTH`/`WRAP`/`OBLIQUE`/`LOCK`/`ANNOTATIVE`/`STYLE`/`JUSTIFY`）；裸 `ATTDEF` 打开 Attribute Definition 对话框（Lock position/Annotative/Width factor/Oblique/Boundary width/Justification（`JUSTIFY`）/Text style（`STYLE`）真实，未知样式按名拒绝；`Multiple lines`/`Pick point`/`Help` 仍 pending）；connector 把 DXF group 70 锁位与 R2007+ group 280 `lock_position` 分开读写并合并到域 `locked_position`（往返测试） |
| `ATTDISP` | 完整实现 | Normal/On/Off 显示模式；值由实例展开绘制（constant 恒显），不写库/不升修订；出图用 Normal。 |
| `ATTEDIT` | 完整实现 | 单选 INSERT 的属性值编辑；tag 大小写不敏感，constant/unknown/locked 按名拒绝；一条事务。 |
| `ATTEXT` | 部分实现 | `ATTEXT <path> [CDF|SDF|DXF] [TEMPLATE <path>]`：从预选顶层 `INSERT` 提取已存属性值到用户命名文件（经宿主 `write_named_file`；模板经宿主 `read_named_file`），只读、Viewer-legal（无事务/无修订/无 undo）。无模板 CDF 输出与 `ATTOUT` 相同的 `block,entity,tag,value` RFC4180 CSV（本仓有界扩展）；带 `TEMPLATE` 的 CDF/SDF 按官方模板行 `field_name Cwww000|Nwwwddd` 每 INSERT 一条记录（C 字段单引号/左对齐空格填充，N 字段按小数位/右对齐；缺 tag 按字段类型填空格或零），属性 tag 与 `BL:` 块字段按模板顺序混排（模板最多 256 个字段）。`DXF` 写出有界 ASCII DXF 提取子集：`AC1015` HEADER + `ENTITIES` 段，每条选中 INSERT 一条 `INSERT`（组 5 句柄、8 图层、66=1、2 块名、10/20/30 插入点、41/42/43 比例、50 旋转）、每条属性一条 `ATTRIB`（1 值、2 tag、70=0）、`SEQEND`，`ENDSEC`/`EOF` 结束（CRLF、三位右对齐组码）；无模板按存储顺序输出全部已存属性，带 `TEMPLATE` 时属性 tag 字段按模板顺序选择/排序并对缺 tag 按 CDF/SDF 规则填空、`BL:` 字段不追加 ATTRIB；组 5/`BL:HANDLE` 优先源 DXF 句柄否则十进制稳定实体 id；单引号允许，CR/LF/NUL 与非有限块属性按 `attext.value` 拒绝；不含块定义/表/对象，不冒充 AutoCAD `.dxx` 裸实体流字节兼容。`SDF` 无模板按 `attext.template_required`、坏模板 `attext.template`、缺值/引号/换行 `attext.value`、SDF 超宽 `attext.width`、无选择/非 INSERT/无值 `attext.no_selection`/`attext.not_insert`/`attext.empty`、坏参数 `attext.argument`/`attext.path`、读失败 `attext.template_read_failed`、写失败 `attext.write_failed` 均写前拒绝零写入；无文件系统 `unsupported-runtime: attext`。边界：模板支持属性 tag 与 15 个官方 `BL:` 字段（`BL:NAME`/`BL:HANDLE`/`BL:LAYER` 为 C，`BL:LEVEL`/`BL:X`/`BL:Y`/`BL:Z`/`BL:NUMBER`/`BL:ORIENT`/`BL:XSCALE`/`BL:YSCALE`/`BL:ZSCALE`/`BL:XEXTRUDE`/`BL:YEXTRUDE`/`BL:ZEXTRUDE` 为 N；`BL:LEVEL`/`BL:NUMBER` 恒为 1；未知/类型不符/只有 BL: 的模板按 `attext.template` 拒绝）；`C:QUOTE`/`C:DELIM` 模板指令支持（CDF 字符字段引号字符/字段分隔符覆盖，默认 `'`/`, `；全局、各至多一次、不计字段数；非法/重复/未知/生效引号=分隔符按 `attext.template`；字符值含生效引号或数值含生效分隔符按 `attext.value`；SDF/DXF 校验后忽略）；不特判 `constant`；无对话框。 |
| `ATTIN` | 部分实现 | `ATTIN <path.csv>`：经宿主 `read_named_file` 读 RFC4180 CSV（表头 `block,entity,tag,value`），整文件先校验（表头/重复/实体/块名/tag），再以一个 `AttributeCommand::Import` 事务应用全部值（一次修订/一步撤销）；未知实体/块/tag、重复行、坏文件写前拒绝；无文件系统 `unsupported-runtime: attin` | 只写 `INSERT` 上已存在的值 tag（缺 tag 不物化）；不特判 `constant` 标记；只接受 `.csv`（AutoCAD `.txt` 拼写按 `attin.path` 拒绝）；无对话框 |
| `ATTIPEDIT` | 完整实现 | 单选 INSERT 的值编辑。 |
| `ATTOUT` | 部分实现 | `ATTOUT <path.csv>`：导出预选顶层 `INSERT` 的全部块属性为 RFC4180 CSV（表头 `block,entity,tag,value`，entity 为十进制实体 id）；经宿主 `write_named_file` 写盘，只读、Viewer-legal；无选择/非 INSERT/无属性/坏路径具名拒绝；无文件系统 `unsupported-runtime: attout` | 只接受 `.csv`（AutoCAD `.txt` 拼写按 `attout.path` 拒绝）；不生成 AutoCAD 属性提取模板格式；无对话框 |
| `ATTREDEF` | 完整实现 | 重定义块属性并显式重写所有引用值；一条事务/一步撤销。 |
| `ATTSYNC` | 完整实现 | 把块定义属性同步到所有引用；已有 tag 保留值但 flags/text options/layer/appearance 重置为定义（清除 EATTEDIT 覆盖，含 value-level annotative），`locked_position` 保留存储位置；缺 tag 物化默认值；constant 取定义默认值；不再匹配定义的旧值丢弃并报告；一条事务/一步撤销；裸命令报告/同步选择。 |
| `AUDIT` | 已实现 | `Fix any errors detected? [Yes/No]`（默认 No）+ 分段报告（头变量/块定义/Pass 1/2/`Total errors found N fixed M`）；只修复 `validate_entity` 可证明可修复的行（ObjectId 归一、非法 TEXT wrap→None），一条事务；修复不可撤销（`audit.repairs_not_undoable`）；`AUDITCTL` 属宿主文件 I/O 全局 |
| `AUTOCONSTRAIN` | 部分实现 | 具名拒绝（`autoconstrain.unsupported`）：本构建无几何约束模型。 |
| `AUTOPUBLISH` | 部分实现 | 具名拒绝（`autopublish.unsupported`）：本构建无自动发布模型。 |
| `BACTION` | 部分实现 | 具名拒绝（`baction.unsupported`）：本构建无动态块动作模型。 |
| `BACTIONBAR` | 部分实现 | 具名拒绝（`bactionbar.unsupported`）：本构建无动态块动作模型。 |
| `BACTIONSET` | 部分实现 | 具名拒绝（`bactionset.unsupported`）：本构建无动态块动作模型。 |
| `BACTIONTOOL` | 部分实现 | 具名拒绝（`bactiontool.unsupported`）：本构建无动态块动作模型。 |
| `BASE` | 完整实现 | `BASE` 报告已存基点，`BASE <x> <y> [<z>]` 写 `$INSBASE`（一条记录/一次修订）并导出回写；`SETVAR INSBASE` 可读；Work-only；无撤销步（`base.no_history`） |
| `BASSOCIATE` | 部分实现 | 具名拒绝（`bassociate.unsupported`）：本构建无动态块动作模型。 |
| `BATTMAN` | 完整实现 | 完整块属性管理器报告（定义/值/顺序/stale）；裸 `BATTMAN` 打开 Block Attribute Manager 对话框（Sync→`ATTSYNC`，Move Up/Down→整序 `BATTORDER`，constant 行禁用并由宿主拒绝；`Edit...`/`Remove` 已于第九十五轮真实：Edit Attribute 表单提交 `BATTMAN EDIT <block> <tag> [TAG/PROMPT/DEFAULT/MODES]`、Remove 二次确认提交 `BATTMAN REMOVE <block> <tag>`，定义级 patch 一条事务/一步撤销，tag 改名迁移所有引用值（未匹配报告），constant 改 tag/mode 拒绝 `attribute.constant_tag`/`attribute.constant_mode`、删除最后属性 `attribute.last_attribute`；Select block/Apply/Settings/Help 仍 pending）。 |
| `BATTORDER` | 完整实现 | 写属性定义顺序并显式重写到引用；裸命令报告；constant 定义位置固定（移动即 `attribute.constant_order` 拒绝且不写）；一条事务/一步撤销。 |
| `BAUTHORPALETTE` | 部分实现 | 具名拒绝（`bauthorpalette.unsupported`）：本构建无块编辑器。 |
| `BAUTHORPALETTECLOSE` | 部分实现 | 具名拒绝（`bauthorpaletteclose.unsupported`）：本构建无块编辑器。 |
| `BCLOSE` | 部分实现 | `BCLOSE SAVE|DISCARD`：关闭有界块定义编辑会话（裸 `bclose.needs_option`、无会话 `bclose.no_session`）。`SAVE` 一条事务/一步撤销：成员几何/图层/绘图次序/变更的渲染属性写回，删除工作副本的成员移出，会话期间新建的模型空间实体并入块，工作副本删除，块行替换（成员表 + 动态可见性描述符按存活成员裁剪，只读动态参数保留），`BlockPatch` 的 before/after 进历史；`INSERT` 实例经同一 `ChangeSet` 的成员行更新失效重建。`DISCARD` 删除工作副本且定义不变（新画实体留在模型空间）。会话期间块定义被其它命令重定义按 `bclose.block_changed` 拒绝且保留会话；`SAVE` 期间的活动会话阻止 `SAVE`（`bedit.save_blocked`）；Work-only。边界：无独立编辑空间/参照淡显；块定义格式不变（无新 `.ymodel` minor） |
| `BCONSTRUCTION` | 部分实现 | 具名拒绝（`bconstruction.unsupported`）：本构建无动态块构造几何。 |
| `BCOUNT` | 完整实现 | 只读：统计**整图**（模型空间 + 各图纸布局）顶层块参照实例数，按块名分组；选择集非空时只统计所选块参照（非块对象按名忽略）；块定义内嵌套参照按名报告不计数（与 AutoCAD 的 BCOUNT 限制一致）；无 Select objects 交互提示（ADR 全局范围）；无事务/修订/历史。 |
| `BCPARAMETER` | 部分实现 | 具名拒绝（`bcparameter.unsupported`）：本构建无动态块参数模型。 |
| `BCYCLEORDER` | 部分实现 | 具名拒绝（`bcycleorder.unsupported`）：本构建无动态块夹点模型。 |
| `BDETECT` | 部分实现 | 具名拒绝（`bdetect.unsupported: this build has no object-detection model`）。 |
| `BEDIT` | 部分实现 | `BEDIT <块名>`（精确→大小写不敏感唯一；未知 `bedit.unknown_block`、同名歧义 `bedit.ambiguous_block`、裸 `bedit.needs_block`、非法名 `bedit.invalid_name`）：按名打开一个块定义的有界编辑会话——把该定义的**全部**成员按原块坐标克隆进模型空间（一条事务/一步撤销；保留图层与渲染属性；嵌套 INSERT 按引用原样复制），选中副本；会话记录块 id/名、定义快照、副本→成员映射、打开前实体 id 集。之后普通命令编辑/移动/删除副本（删副本=删成员），会话期间新建的模型空间实体（id ≥ BEDIT 时的实体分配水位）在 `SAVE` 时并入块。动态块保留可见性描述符与只读动态参数；自引用块 `bedit.self_reference`、xref 块 `bedit.xref_block_unsupported`、已有块编辑会话 `bedit.already_editing`、REFEDIT 激活 `bedit.refedit_active`（反向 `refedit.block_edit_active`）。Work-only。边界：无对话框、无独立编辑空间/参照淡显/隔离；实例在 `SAVE` 前仍画旧定义；新实体并入模型空间的坐标即块坐标 |
| `BESETTINGS` | 部分实现 | 具名拒绝（`besettings.unsupported`）：本构建无块编辑器。 |
| `BEXTEND` | 已实现 | 真实编辑：首个选中 INSERT 成员为边界；其余选中对象走与 `EXTEND` 同一条目标派发（LINE/ARC/椭圆弧/开放 SPLINE，闭合/多段线目标按名拒绝），拾取点为曲线终点；一条事务/一步撤销；无交互边界提示（全局范围）。 |
| `BGRIPSET` | 部分实现 | 具名拒绝（`bgripset.unsupported`）：本构建无动态块参数模型。 |
| `BLEND` | 部分实现 | 真实编辑：两条开放 `LINE`/`ARC`/`LWPOLYLINE` 最近端点之间一条三次 `SPLINE`；内部控制点沿源切线取间隙 1/3（声明规则）；无曲线连续性选项。 |
| `BLOCK` | 已实现 | — |
| `BLOCK?` | 部分实现 | 只读列出块定义与成员数（复用 `XLIST` 的 `drawing.blocks()`）；不是块编辑器。 |
| `BLOCKICON` | 部分实现 | 具名拒绝（`blockicon.unsupported: this build has no block thumbnail/preview model`）。 |
| `BLOCKREPLACE` | 部分实现 | 具名拒绝（`blockreplace.unsupported`）：需要两个块定义；无块替换编辑器。 |
| `BLOCKSDATAOPTION` | 部分实现 | 具名拒绝（`blocksdataoption.unsupported: this build has no data-collection consent dialog model`）。 |
| `BLOCKSPALETTE` | 部分实现 | 具名拒绝（`blockspalette.unsupported: this build has no Blocks palette; block insertion is the INSERT path`）。 |
| `BLOCKSPALETTECLOSE` | 部分实现 | 具名拒绝（`blockspaletteclose.unsupported: this build has no Blocks palette; block insertion is the INSERT path`）。 |
| `BLOCKTOXREF` | 部分实现 | 具名拒绝（`blocktoxref.unsupported: block-to-xref replacement needs a writable block table and xref attachment, neither modeled`）。 |
| `BLOOKUPTABLE` | 部分实现 | 具名拒绝（`blookuptable.unsupported`）：本构建无动态块查找表。 |
| `BMPOUT` | 部分实现 | 具名拒绝（`bmpout.unsupported: raster BMP export is not implemented; use PLOT for vector SVG/PDF`）。 |
| `BOUNDARY` | 完整实现 | 一个内部点 → 每个发现的闭合环一条闭合非关联多段线（含嵌套岛）；边界仅整实体圆/完整椭圆/闭合多段线、同 `+Z` 平面；**选项（载荷携带）**：`Boundary set` 用命名实体子集替换全图自动发现（校验直取/模型空间/可见/闭合候选；空集 `boundary.set_empty`、非候选 `boundary.set_not_candidate`，**绝不悄悄放宽回全图**），`Island detection` 开启时外层与每个内层各写一条折线并用 `boundary.islands` 明说「闭合折线不能携带孔洞列表，外层/孔洞关系仅由该诊断表达」，关闭时只写外层并把每个被跳过的内层逐条具名（`boundary.island_detection_off`）；整组环一条事务/一步撤销，源实体保留 |
| `BOX` | 完整实现 | 显式两点 + typed Cube/Center+corner/Length（plan 基面取会话 `ELEV`）→ `AcDb3dSolid`；一条事务/一步撤销；交互提示属 ADR 全局范围。 |
| `BPARAMETER` | 部分实现 | 具名拒绝（`bparameter.unsupported`）：本构建无动态块参数模型。 |
| `BREAK` | 已实现 | 两断点 + `F` 首点覆盖；`LINE`/`ARC`/`CIRCLE`/`SPLINE`/整椭圆/**椭圆弧**/`LWPOLYLINE`；圆→弧；第二点可投影；**无多段打断**（AutoCAD 无此模式） |
| `BREAKATPOINT` | 完整实现 | 交互工具：拾取对象后指定断点（断点可投影到对象）；LINE/ARC/CIRCLE/整椭圆与椭圆弧/开放 SPLINE/开放或闭合 LWPOLYLINE；开放曲线拆两段，闭合环在断点开成单段整圈弧；闭合 SPLINE 与其它非曲线种类按名拒绝；一条事务/一步撤销 |
| `BREAKLINE` | 部分实现 | 真实编辑：两点之间一条带声明式锯齿折断符号的开放折线；符号宽 15%、深 5%（声明规则）；无块式折断符号。 |
| `BREP` | 部分实现 | 具名拒绝（`brep.unsupported: this build has no 3D solid history/brep model`）。 |
| `BREPLACE` | 部分实现 | 具名拒绝（`breplace.unsupported`）：需要两个块定义；无块替换编辑器。 |
| `BROWSER` | 部分实现 | 具名拒绝（`browser.unsupported: the host owns this browser/store/chrome action`）。 |
| `BSAVE` | 部分实现 | 块编辑保存（Work-only，无参数；仍为 `ExtendedCommandId`）：把当前 `BEDIT` 工作集按 `BCLOSE SAVE` 规则写回被编辑块定义（成员几何/图层/槽位置换 draw_order/变更渲染属性、删副本成员并从动态可见性描述符剪除、并入新实体、替换块行、`BlockPatch` 进历史、同一 `ChangeSet` 使 INSERT 重建）并**保持会话打开**——同一事务重建工作副本（新实体 id，按保存后成员顺序）并更新会话基线（定义/元数据快照、副本→成员映射、水位、选择）；一条事务/一步撤销。无改动 `bsave.unchanged` 空操作（无事务）；无会话 `bsave.no_session`；非法 payload `bsave.invalid_option`；定义被其它命令重定义 `bsave.block_changed`；自引用 `bsave.self_reference`；`clone_failed`/`order_exhausted`/`block_missing`。撤销/重做恢复保存前状态并由 reconcile 丢弃派生会话。边界：无对话框；撤销后会话不复活 |
| `BSAVEAS` | 部分实现 | `BSAVEAS <新块名>`（Work-only typed 参数，`ARGUMENT_SELECTORS`/`ARGUMENT_COMMANDS` 行；块名 trim/非空/单行/≤1024/非法字符 `bsaveas.invalid_name`；与现有块名精确或 ASCII 不区分大小写重名 `bsaveas.name_exists`；裸 `bsaveas.needs_name`；错 payload `bsaveas.invalid_option`）：把当前 `BEDIT` 工作集另存为**新块定义**——新 block id、新成员实体 id（存活工作副本的几何/图层/渲染属性按计划 draw_order，并入实体移入新块）、保留原块 base point、名字=new-name；**原块定义与成员不变**；会话切换到新块并重建工作副本；一条事务/一步撤销；诊断 `bsaveas.applied`（新块名/id）。无会话 `bsaveas.no_session`；定义重定义 `bsaveas.block_changed`；`clone_failed`/`order_exhausted`/`block_missing`。边界：runtime 新建块不能带动态可见性描述符（新块为普通块；原块描述符/只读动态参数留在原块）；无对话框；撤销移除新块并丢弃会话 |
| `BSCALE` | 部分实现 | 具名拒绝（`bscale.unsupported`）：需要比例因子与插入参照；请对选中块参照用 SCALE。 |
| `BSEARCH` | 部分实现 | 具名拒绝（`bsearch.unsupported: this build has no convert-to-block search model`）。 |
| `BTABLE` | 部分实现 | 具名拒绝（`btable.unsupported`）：本构建无动态块查找表。 |
| `BTESTBLOCK` | 部分实现 | 具名拒绝（`btestblock.unsupported`）：本构建无块编辑器。 |
| `BTRIM` | 已实现 | 真实编辑：首个选中 INSERT 成员为边界；其余选中对象走与 `TRIM` 同一条目标派发（LINE/ARC/CIRCLE/ELLIPSE/椭圆弧/LWPOLYLINE/SPLINE/HATCH），拾取点为曲线或 HATCH loop 的弧长中点；一条事务/一步撤销；无交互边界提示（全局范围）。 |
| `BURST` | 完整实现 | 一级 EXPLODE + 值转 TEXT（含常量）；一条事务/一步撤销。 |
| `BVHIDE` | 部分实现 | 具名拒绝（`bvhide.unsupported`）：本构建无按可见性状态隐藏实体的 API。 |
| `BVSHOW` | 部分实现 | 具名拒绝（`bvshow.unsupported`）：本构建无按可见性状态显示实体的 API。 |
| `BVSTATE` | 部分实现 | 只读：每个选中 INSERT 的活动动态块可见性状态（`bvstate.report`）；无 INSERT 报 `bvstate.no_selection`，无状态报 `bvstate.not_set`；不设置状态。 |
| `CAL` | 部分实现 | 具名拒绝（`cal.unsupported`）：未实现表达式求值器；不写图。 |
| `CAMERA` | 部分实现 | 真实视图工具：两点捕获（眼睛、目标）设透视相机（eye/target/世界 +Z up、沿用当前 FOV），保存 2D 相机并进入 3D；`CAMERA TWO-POINT` 把当前透视相机放平（竖线保持竖直）；只改视图、记 `ZOOM PREVIOUS`，不写文档；Walk 仍是具名拒绝。 |
| `CDORDER` | 已实现 | 真实编辑：按颜色索引升序、**逐绘制顺序范围**（模型空间、各图纸布局、各块定义）重写存储绘制顺序；空选择=全图所有范围，选择只动所在范围；保留候选占用的槽位；一条事务/一步撤销；无对话框（全局范围）。 |
| `CENTERDISASSOCIATE` | 部分实现 | 具名拒绝（`centerdisassociate.unsupported: center marks/centerlines are not modeled, so associativity/reset has nothing to edit`）。 |
| `CENTERLINE` | 完整实现 | 真实编辑：恰好两条平行直线之间创建一条中间直线，覆盖投影重叠；`EXTENSION <d>`/`GAP <d>` 可调；一条事务/一步撤销；产出普通 `LINE`（非关联，声明边界）。 |
| `CENTERMARK` | 完整实现 | 真实编辑：每个选中圆/圆弧圆心两条交叉直线；默认臂长=半径 10%，`ARM <d>`/`<factor>x` 可配；一条事务/一步撤销；产出普通 `LINE`（非关联，声明边界）。 |
| `CENTERREASSOCIATE` | 部分实现 | 具名拒绝（`centerreassociate.unsupported: center marks/centerlines are not modeled, so associativity/reset has nothing to edit`）。 |
| `CENTERRESET` | 部分实现 | 具名拒绝（`centerreset.unsupported: center marks/centerlines are not modeled, so associativity/reset has nothing to edit`）。 |
| `CHAMFER` | 已实现 | `Distance`/`Angle`/`Method`/`Trim`/No-Trim/`Polyline` 全顶点；双零距离/角度=仅延伸相交；`Angle=0` 且距离>0 按名拒绝；`Multiple`/命令内 `Undo` 属逐选项提示全局范围；负距离按名拒绝 |
| `CHAMFEREDGE` | 部分实现 | 一次 **一条或多条边** 拾取的真实编辑（Round 61）：当前选择须为恰好一个精确 `AcDb3dSolid`（面引用折叠到所属 body；实例/块引用、非模型空间、非精确 payload 按 `chamferedge.*` 拒绝）；命令启动后**循环拾取边**，每次拾取把像素命中点 `PickHit.point` 存为一个边种子（**不是**工作平面投影，命中必须是所选 body），`Enter`（或右键）完成并按拾取顺序把种子依次应用到**演化中的 B-rep**（每次内核按自身容差选最近共享直线边），全部成功才提交为**一条事务**的原地替换（同一实体 id/type key/layer/space/显示属性，一次 revision、一步撤销/redo 对称）；**任一条边失败/不匹配则整条命令零写入**（先在局部副本上模拟，拒绝原因按名透传，无部分应用）；一次命令最多 32 条边，超过按 `chamferedge.edge_budget` 拒绝（捕获层拒绝第 33 次拾取：`draw kind 'chamferedge' has reached its maximum of 32 edge picks`）；两个种子坐标相同按 `chamferedge.duplicate_seed` 拒绝；倒角距离仍取 `chamferDistanceA/B`（两者须 `> 0`；`0/0` 默认按 `chamferedge.distance_invalid` 拒绝）；每条边一个 `chamferedge.applied` 诊断（单次拾取的旧 `SolidEdgeSeed` payload 与单边诊断逐字不变）。无子边身份/边高亮/预览、无逐边距离/变半径、无 NURBS 圆角；曲面体现在能 lift；合成 seam 被跳过（rim 拾取 `solid.edge_not_found`；两个不同面共享的光滑 seam 仍 `solid.chamfer_failed`，谓词级钉住）。证据仅 Linux 契约（合成 `cad-app`/`cad-host` + 真实内核 `solid_command`），GPU/像素/非 Linux **NOT VERIFIED**。 |
| `CHANGE` | 部分实现 | 真实编辑：与 `CHPROP` 相同的 typed 属性列表（layer/color/linetype/lineweight/transparency）；一条事务/一步撤销；AutoCAD 的 change-point 分支与交互提示未实现。 |
| `CHECKSTANDARDS` | 部分实现 | 具名拒绝（`checkstandards.unsupported: this build has no CAD standards (DWS) model`）。 |
| `CHPROP` | 完整实现 | typed 属性列表（layer/color/linetype/lineweight/transparency），与 `SETENTITYPROPERTY` 同一语法/应用器；模型与图纸空间直取实体；未建模属性（text/thickness/material/plot style/linetype scale）按名拒绝；一条事务/一步撤销；无交互提示（全局交互范围）。 |
| `CHSPACE` | 完整实现 | 模型↔图纸按**活动视口已解析变换**（`to_paper`/`to_model`，与显示同一解析）改写几何并重指 space，一条事务/一步撤销；无选择/无图纸/无可用视口/视口实体/跨空间混合选择/块内成员/无法精确变换的种类（`MULTILEADER`/`SHAPE`/`OPAQUE`/`COMPOUND`）/标注（本构建无关联模型，无法排除跨空间依赖）逐条具名拒绝且不写 |
| `CHURLS` | 部分实现 | 具名拒绝（`churls.unsupported: this build has no hyperlink storage model`）。 |
| `CIRCLE` | 已实现 | — |
| `CLASSICGROUP` | 部分实现 | chrome 面板：列出文档持久编组（`tables/groups.json`）与成员实体 id，行聚焦/展开/关闭；create（`GROUP CREATE`，捕获当前选择）/rename/delete/逐成员 remove 走真实命令，按组选中成员走 `cad_select_entities`（空组、嵌套实例路径、非安全十进制 id 按名拒绝并显示宿主原文） | 面板无“把当前选择加入已有编组”的控件：`cad_status` 不暴露当前选择 id，无法构造 `GROUPEDIT ADD`；无面板内对话框（全局交互范围） |
| `CLASSICIMAGE` | 部分实现 | chrome 面板：只读列出 IMAGE 实体（id/空间/file key/pixels/可见/clip 摘要），行聚焦/关闭；attach/clip/adjust 仍是独立命令 |
| `CLASSICINSERT` | 已实现 | chrome 面板：列出真实块定义（名称/成员数/基点），插入动作走既有 `INSERT` 点位+名称流程（面板在宿主确认文字步后提交块名）；无块元数据的定义不可插入（不伪造基点） |
| `CLASSICLAYER` | 部分实现 | chrome 本地选择子：打开现有图层面板；紧凑布局像 LAYER 一样拒绝。 |
| `CLASSICXREF` | 部分实现 | 真实只读外部参照报告 + chrome 面板（`cad_status.references` 的 name/status/reason），行聚焦/关闭/Esc；attach/detach/reload 仍按名拒绝 |
| `CLEANSCREENOFF` | 部分实现 | chrome 本地选择子：显式退出 clean-screen；只恢复 chrome 可见性，不重开各面板 |
| `CLEANSCREENON` | 部分实现 | chrome 本地选择子：显式进入 clean-screen；只隐藏 chrome，不记录各面板的独立开关 |
| `CLIP` | 完整实现 | 选择式（恰好 1 个目标）：`CLIP RECT <minx> <miny> <maxx> <maxy>`（目标自身裁剪空间）、`CLIP POLY x1 y1 …`（仅光栅图像，凸且不自交；世界坐标）、`CLIP ON|OFF|DELETE`（块参照的 ON/OFF 写 `BlockClip::visible`）；分派到既有 `IMAGECLIP`/`XCLIP` 写路径，一条事务/一步撤销。块参照的多边形裁剪**按名拒绝**（`clip.polygon_block_not_renderable`：表示层只画矩形块裁剪），旋转/倾斜参照沿用 `xclip.rotation_not_renderable`/`xclip.non_xy_plane`；图像的 ON/OFF 无字段（`clip.on_unsupported`）；PDF/DGN/DWF 底图裁剪未建模（`clip.not_clippable` 带类型名）。 |
| `CLIPIT` | 完整实现 | 预选择：1 个光栅图像目标 + `LINE`/`ARC`/`LWPOLYLINE` 组成的闭合边界（复用 JOIN 链接器与 `VPCLIP` 的多边形校验），写入图像裁剪，一条事务/一步撤销；开放/自交/退化/非凸边界、目标不是图像（块参照按 `clipit.polygon_block_not_renderable`）、多目标、无边界逐条具名拒绝；圆弧边界是声明式 32 弦近似（诊断里写明）。 |
| `CLOSE` | 部分实现 | 关闭当前文档并回到开始页；无未保存修改提示（没有 dirty 模型），无多文档。 |
| `CLOSEALL` | 部分实现 | 具名拒绝（`closeall.single_document`）：本构建只有一个文档；请用 CLOSE。 |
| `CLOSEALLOTHER` | 部分实现 | 具名拒绝（`closeallother.single_document`）：只存在一个文档。 |
| `COLOR` | 完整实现 | `COLOR <0..=256>`（0=ByBlock、1..=255=ACI、256=ByLayer）/`BYLAYER`/`BYNAME`/`BYBLOCK` 写会话令牌（`color.set`，不写库/不入撤销），裸命令只读报告（`color.report`）；越界 `color.invalid_value`、非颜色词 `color.invalid_argument`，不 clamp 不默认；**所有经创建漏斗的新实体写入该 ACI**（`256` 保持 ByLayer，行逐字节不变）。全局范围：无调色板对话框 |
| `COMMANDLINE` | 部分实现 | chrome 本地选择子：显示并聚焦命令行。 |
| `COMMANDLINEHIDE` | 部分实现 | chrome 本地选择子：隐藏命令行（与状态栏开关同一状态）。 |
| `COMMANDMACROS` | 部分实现 | 具名拒绝（`commandmacros.unsupported: this build has no command-macro palette model`）。 |
| `COMMANDMACROSCLOSE` | 部分实现 | 具名拒绝（`commandmacrosclose.unsupported: this build has no command-macro palette model`）。 |
| `COMPARE` | 部分实现 | 具名拒绝（`compare.unsupported: this build has no drawing-compare/diff model`）。 |
| `COMPARECLOSE` | 部分实现 | 具名拒绝（`compareclose.unsupported: this build has no drawing-compare/diff model`）。 |
| `COMPAREEXPORT` | 部分实现 | 具名拒绝（`compareexport.unsupported: this build has no drawing-compare/diff model`）。 |
| `COMPAREIMPORT` | 部分实现 | 具名拒绝（`compareimport.unsupported: this build has no drawing-compare/diff model`）。 |
| `COMPAREINFO` | 部分实现 | 具名拒绝（`compareinfo.unsupported: this build has no drawing-compare/diff model`）。 |
| `COMPILE` | 部分实现 | 具名拒绝（`compile.unsupported: this build has no SHX shape/font compiler or loader`）。 |
| `CONE` | 完整实现 | 显式三点 + typed 底面 Radius/Diameter/2P + Top radius（plan 基面取会话 `ELEV`）→ `AcDb3dSolid`；上下半径相等按 `cone.equal_radii` 拒绝；一条事务/一步撤销。 |
| `CONSTRAINTBAR` | 部分实现 | 具名拒绝（`constraintbar.unsupported`）：本构建无约束模型。 |
| `CONSTRAINTSETTINGS` | 部分实现 | 具名拒绝（`constraintsettings.unsupported`）：本构建无约束模型。 |
| `CONVERT` | 部分实现 | 具名拒绝（`convert.unsupported`）：通用对象转换未实现。 |
| `CONVERTCTB` | 部分实现 | 具名拒绝（`convertctb.unsupported`）：CTB 转换未实现（无 CTB/STB 模型）。 |
| `CONVERTOLDLIGHTS` | 部分实现 | 具名拒绝（`convertoldlights.unsupported: this build has no legacy light/material conversion model`）。 |
| `CONVERTOLDMATERIALS` | 部分实现 | 具名拒绝（`convertoldmaterials.unsupported: this build has no legacy light/material conversion model`）。 |
| `CONVERTPOLY` | 部分实现 | 只读报告（`convertpoly.single_representation`）：本构建只存一种 `LWPOLYLINE` 表示，无旧式多段线可转换。 |
| `CONVERTPSTYLES` | 部分实现 | 具名拒绝（`convertpstyles.unsupported`）：打印样式转换未实现（无 CTB/STB 模型）。 |
| `CONVTOMESH` | 部分实现 | 有界转换（Round 62）：选中模型空间整 3D 实体（精确 `Body3d`，或已是 `Mesh` 则跳过）→ 每个新的 `AcDbSubDMesh` 行：优先取实体存储的显示三角网格，无显示缓存时由共享 tessellator 从精确 B-Rep 三角化；源实体行删除，layer/space/显示属性（颜色/线型/线宽/透明度）/draw_order 保留，一条事务/一步撤销/redo；`convtomesh.applied` 诊断（顶点/三角数/来源）。纯网格选择 `convtomesh.already_mesh` 空操作；无精确几何且无显示三角网格或三角化不完整 `convtomesh.no_tessellation`；线体 `convtomesh.wire_body`；超过 200000 三角/600000 顶点 `convtomesh.budget` 零写入不截断；选区中任一失败整命令零写入；空选区/非实体/块成员/子元素/纸面/foreign/missing 按名拒绝。结果为网格，永不写回精确 B-Rep；不新增 ARGUMENT 选择子；`CONVTONURBS`/`CONVTOSOLID` 仍具名拒绝。 |
| `CONVTONURBS` | 部分实现 | 具名拒绝（`convtonurbs.unsupported: 3D solids, surfaces and meshes are not modeled`）。 |
| `CONVTOSOLID` | 部分实现 | 具名拒绝（`convtosolid.unsupported: 3D solids, surfaces and meshes are not modeled`）。 |
| `CONVTOSURFACE` | 部分实现 | 具名拒绝（`convtosurface.unsupported: 3D solids, surfaces and meshes are not modeled`）。 |
| `COORDINATIONMODELATTACH` | 部分实现 | 具名拒绝（`coordinationmodelattach.unsupported: this build has no Navisworks coordination-model attachment model`）。 |
| `COPY` | 已实现 | — |
| `COPYBASE` | 部分实现 | 应用内剪贴板 + 基点；不是 OS 剪贴板，不跨应用 |
| `COPYCLIP` | 部分实现 | 应用内剪贴板；不是 OS 剪贴板，不跨应用 |
| `COPYFROMTRACE` | 部分实现 | 具名拒绝（`copyfromtrace.unsupported: this build has no collaboration trace model`）。 |
| `COPYHIST` | 部分实现 | 界面 chrome 本地复制（R63）：有文档时把 F2 命令历史窗口的同一文本（`commandWindowRows` + `commandWindowText`）经 `navigator.clipboard.writeText`（不可用/被拒时回退临时 textarea + `execCommand('copy')`）写入系统剪贴板，成功由状态条提示“已复制”；两种写入都失败提示“复制失败”，空历史不写剪贴板并提示“暂无命令记录”，均不假成功。无文档仍按文档域准入拒绝（`plot.no_document`）；不新增宿主 wire 命令。宿主直连 `COPYHIST` 仍为只读报告 `copyhist.not_tracked`（会话不存命令历史文本）。 |
| `COPYLINK` | 部分实现 | 具名拒绝（`copylink.unsupported: OLE/clipboard linking is owned by the host`）。 |
| `COPYM` | 部分实现 | 具名拒绝（`copym.unsupported: this build has no multi-copy (Repeat/Array/Divide/Measure) session model`）。 |
| `COPYTOLAYER` | 部分实现 | 真实编辑：首个选中实体图层为目标，其余实体以新 id 复制到该层；原实体不变；一条事务/一步撤销；无图层提示。 |
| `COUNT` | 完整实现 | 模型空间**顶层**对象计数（含块成员排除），读取当前选择但不改动它、不升 revision、不入撤销；既有两条测试已逐句钉住该边界 |
| `COUNTAREA` | 部分实现 | 具名拒绝（`countarea.unsupported: this build has no object-count session model`）。 |
| `COUNTAREACLOSE` | 部分实现 | 具名拒绝（`countareaclose.unsupported: this build has no object-count session model`）。 |
| `COUNTCLOSE` | 部分实现 | 具名拒绝（`countclose.unsupported: this build has no object-count session model`）。 |
| `COUNTFIELD` | 部分实现 | 具名拒绝（`countfield.unsupported: this build has no object-count session model`）。 |
| `COUNTLIST` | 部分实现 | 具名拒绝（`countlist.unsupported: this build has no object-count session model`）。 |
| `COUNTLISTCLOSE` | 部分实现 | 具名拒绝（`countlistclose.unsupported: this build has no object-count session model`）。 |
| `COUNTNAVNEXT` | 部分实现 | 具名拒绝（`countnavnext.unsupported: this build has no object-count session model`）。 |
| `COUNTNAVPREV` | 部分实现 | 具名拒绝（`countnavprev.unsupported: this build has no object-count session model`）。 |
| `COUNTTABLE` | 部分实现 | 具名拒绝（`counttable.unsupported: this build has no object-count session model`）。 |
| `CUI` | 部分实现 | 具名拒绝（`cui.unsupported: this build has no CUIx customization model`）。 |
| `CUIEXPORT` | 部分实现 | 具名拒绝（`cuiexport.unsupported: this build has no CUIx customization model`）。 |
| `CUIIMPORT` | 部分实现 | 具名拒绝（`cuiimport.unsupported: this build has no CUIx customization model`）。 |
| `CUILOAD` | 部分实现 | 具名拒绝（`cuiload.unsupported: this build has no CUIx customization model`）。 |
| `CUIUNLOAD` | 部分实现 | 具名拒绝（`cuiunload.unsupported: this build has no CUIx customization model`）。 |
| `CUSTOMIZE` | 部分实现 | 具名拒绝（`customize.unsupported: this build has no tool-palette customization model`）。 |
| `CUTBASE` | 部分实现 | 应用内剪贴板 + 基点；不是 OS 剪贴板，不跨应用 |
| `CUTCLIP` | 部分实现 | 应用内剪贴板；不是 OS 剪贴板，不跨应用 |
| `CVADD` | 部分实现 | 具名拒绝（`cvadd.unsupported: NURBS control-vertex editing is not modeled`）。 |
| `CVHIDE` | 部分实现 | 具名拒绝（`cvhide.unsupported: NURBS control-vertex editing is not modeled`）。 |
| `CVREBUILD` | 部分实现 | 具名拒绝（`cvrebuild.unsupported: NURBS control-vertex editing is not modeled`）。 |
| `CVREMOVE` | 部分实现 | 具名拒绝（`cvremove.unsupported: NURBS control-vertex editing is not modeled`）。 |
| `CVSHOW` | 部分实现 | 具名拒绝（`cvshow.unsupported: NURBS control-vertex editing is not modeled`）。 |
| `CYLINDER` | 完整实现 | 显式三点 + typed 底面 Radius/Diameter/2P（plan 基面取会话 `ELEV`）→ `AcDb3dSolid`；一条事务/一步撤销；交互提示属 ADR 全局范围。 |
| `DATAEXTRACTION` | 部分实现 | 具名拒绝（`dataextraction.unsupported: this build has no data-extraction/attribute-template model`）。 |
| `DATALINK` | 部分实现 | 具名拒绝（`datalink.unsupported: this build has no external data-link model`）。 |
| `DATALINKUPDATE` | 部分实现 | 具名拒绝（`datalinkupdate.unsupported: this build has no external data-link model`）。 |
| `DBCCLOSE` | 部分实现 | 具名拒绝（`dbcclose.unsupported: this build has no dbConnect/external database model`）。 |
| `DBCCONFIGURE` | 部分实现 | 具名拒绝（`dbcconfigure.unsupported: this build has no dbConnect/external database model`）。 |
| `DBCDEFINELLT` | 部分实现 | 具名拒绝（`dbcdefinellt.unsupported: this build has no dbConnect/external database model`）。 |
| `DBCDEFINELT` | 部分实现 | 具名拒绝（`dbcdefinelt.unsupported: this build has no dbConnect/external database model`）。 |
| `DBCONNECT` | 部分实现 | 具名拒绝（`dbconnect.unsupported: this build has no dbConnect/external database model`）。 |
| `DBLIST` | 完整实现 | 只读列出模型空间、各图纸布局与各块定义内的全部实体（id/handle/type/layer/space/draw order）；块成员单独成行并标注 `Block(<name>)`；XDATA/扩展字典/字典/代理对象不保留并按名报告；无事务/修订/历史。 |
| `DCALIGNED` | 部分实现 | 具名拒绝（`dcaligned.unsupported`）：本构建无尺寸约束模型。 |
| `DCANGULAR` | 部分实现 | 具名拒绝（`dcangular.unsupported`）：本构建无尺寸约束模型。 |
| `DCCONVERT` | 部分实现 | 具名拒绝（`dcconvert.unsupported`）：本构建无尺寸约束模型。 |
| `DCDIAMETER` | 部分实现 | 具名拒绝（`dcdiameter.unsupported`）：本构建无尺寸约束模型。 |
| `DCDISPLAY` | 部分实现 | 具名拒绝（`dcdisplay.unsupported`）：本构建无尺寸约束模型。 |
| `DCFORM` | 部分实现 | 具名拒绝（`dcform.unsupported`）：本构建无尺寸约束模型。 |
| `DCHORIZONTAL` | 部分实现 | 具名拒绝（`dchorizontal.unsupported`）：本构建无尺寸约束模型。 |
| `DCLINEAR` | 部分实现 | 具名拒绝（`dclinear.unsupported`）：本构建无尺寸约束模型。 |
| `DCRADIUS` | 部分实现 | 具名拒绝（`dcradius.unsupported: this build has no dimensional-constraint model`）。 |
| `DCVERTICAL` | 部分实现 | 具名拒绝（`dcvertical.unsupported: this build has no dimensional-constraint model`）。 |
| `DELAY` | 部分实现 | 具名拒绝（`delay.unsupported: this build has no script runner, so a timed pause has no effect`）。 |
| `DELCONSTRAINT` | 部分实现 | 删除当前选择引用的会话关系；几何不变、无 revision/撤销步，下一次保存写入更短的关系表。 |
| `DETACHURL` | 部分实现 | 具名拒绝（`detachurl.unsupported: this build has no hyperlink storage model`）。 |
| `DETECTCLOSE` | 部分实现 | 具名拒绝（`detectclose.unsupported: this build has no object-detection model`）。 |
| `DETECTCONVERT` | 部分实现 | 具名拒绝（`detectconvert.unsupported: this build has no object-detection model`）。 |
| `DETECTPRIMARY` | 部分实现 | 具名拒绝（`detectprimary.unsupported: this build has no object-detection model`）。 |
| `DETECTREMOVE` | 部分实现 | 具名拒绝（`detectremove.unsupported: this build has no object-detection model`）。 |
| `DETECTREVIEWNEXT` | 部分实现 | 具名拒绝（`detectreviewnext.unsupported: this build has no object-detection model`）。 |
| `DETECTREVIEWPREV` | 部分实现 | 具名拒绝（`detectreviewprev.unsupported: this build has no object-detection model`）。 |
| `DGNADJUST` | 部分实现 | 具名拒绝（`dgnadjust.unsupported: no DGN underlay adjustment model`）。 |
| `DGNATTACH` | 部分实现 | 具名拒绝（`dgnattach.unsupported: DGN underlays are not implemented`）。 |
| `DGNCLIP` | 部分实现 | 具名拒绝（`dgnclip.unsupported: no DGN underlay clip model`）。 |
| `DGNEXPORT` | 部分实现 | 具名拒绝（`dgnexport.unsupported: this build has no DGN exporter`）。 |
| `DGNIMPORT` | 部分实现 | 具名拒绝（`dgnimport.unsupported: this build has no DGN importer/exporter or mapping model`）。 |
| `DGNLAYERS` | 部分实现 | 具名拒绝（`dgnlayers.unsupported: no DGN underlay layer model`）。 |
| `DGNMAPPING` | 部分实现 | 具名拒绝（`dgnmapping.unsupported: this build has no DGN importer/exporter or mapping model`）。 |
| `DIGITALSIGN` | 部分实现 | 具名拒绝（`digitalsign.unsupported: this build has no digital-signature model`）。 |
| `DIM` | 部分实现 | 只读路由报告（`dim.available`/`dim.router_only`）：列出已实现的 `DIM*` 创建选择子；不创建标注，无交互式类型提示。 |
| `DIMALIGNED` | 已实现 | — |
| `DIMANGULAR` | 完整实现 | 两线形式（2 次拾线 + 弧位置）与**三点形式（顶点 + 两侧点 + 弧位置）都从同一次交互捕获可达**：首步 `CaptureStep::PickOrPoint`「选弧/圆/线或给顶点」，首次捕获决定形式，另一类捕获是具名 `dimangular.capture.mixed` 拒绝，绝不静默改写。首步还接受 **+Z 平面的 `Arc`/`Circle`**：主机从曲线派生三点形式的点（Arc 给圆心/起点/终点，只需弧位置；Circle 给圆心/首端点，再要第二端点与弧位置）。拾取范围 `Line`/`Arc`/`Circle`；折线、离面弧/圆（`dimangular.arc.off_plane`/`dimangular.circle.off_plane`）、退化/共线/弧位置落在顶点/缺当前层按名拒绝；一条事务/一步撤销 |
| `DIMARC` | 部分实现 | 弧长标注：真实 `Dimension` 实体（`DimensionKind::ArcLength`，中心/半径/起终角/圆弧点/引线），一条事务/一步撤销；裸命令取选中的单个 ARC 实体，或 typed `DIMARC <cx> <cy> <radius> <start_angle_deg> <end_angle_deg>`；DXF/DWG 的 `ARC_DIMENSION` 经 acadrust 往返（局部圆弧/引线显示为声明近似）；无选择/非 ARC/非法参数按 `dimarc.selection`/`dimarc.not_arc`/`dimarc.degenerate` 具名拒绝零写入；交互拾取提示未实现。**R58 有界关联**：选中 ARC 形式在 `cad:Dimension.assoc`（`.ymodel` minor 124，`center_radius_angles` 锚点：中心+半径+源弧起终扫掠）记录源 ARC，源经 MOVE/STRETCH/GRIP/约束等编辑后同一事务/一步撤销内重建（`dim.rebuilt`），源 ERASE 或帧失效则清关联、保留旧几何/文字并报 `dim.association_lost`（含原因）；typed 形式非关联；DXF/DWG 导出不写 `ACAD_DIMASSOC`，导出报告具名 `export.dimension.association_dropped`，再导入为非关联。；R59：`DIMASSOC` 0/1 时该实体拾取形式创建不关联（0 报 `dimassoc.unsupported`，1 报 `dimassoc.non_associative`），=2 才记录；显式 `DIMREASSOCIATE` 在任何取值下仍可关联 |
| `DIMBASELINE` | 已实现 | — |
| `DIMBREAK` | 部分实现 | **R60 有界真实实现（Work-only）+ R62 关联断口**：恰一个线性/对齐标注 + 0/多个同空间交叉 `LINE`/`POLYLINE`/`ARC`/`CIRCLE`；按 XY 计算尺寸线/绘制出的尺寸界线与交叉对象交点，记录固定宽 1.0 的断口（`cad:Dimension.breaks`，`.ymodel` minor 127；target=`dimension_line`/`extension_line_1`/`extension_line_2` + 世界端点），显示行在断口处真实断开；R62 起每个断口记录交叉实体来源 `sources: [{entity, kind}]`（`.ymodel` minor **131**，旧无 `sources` 行仍解码为静态断口）；交叉源被 MOVE/STRETCH/GRIP/ROTATE/SCALE/MIRROR 或参数/约束改写时，共享写路径在同一事务/ChangeSet 重算关联断口（固定宽 1.0、与 DIMBREAK 同一交叉/重叠合并规则，多源多目标、维度与源同批移动按变换后状态重算），诊断 `dimbreak.rebuilt`（含 count，仅断口实际变化）；源被 ERASE → 移除其断口 + `dimbreak.source_lost`；源改到不相交 → 移除 + `dimbreak.source_no_intersection`；源变为不支持的几何类型 → 移除 + `dimbreak.source_unsupported`；静态断口（无 sources）保持静态不重算；维度层 locked/frozen 时跳过重建（同关联标注）；一条事务/一步撤销（`dimbreak.applied`）；仅选标注=移除全部断口（含 sources；`dimbreak.removed`，无则 `dimbreak.unchanged`）；无交点 `dimbreak.no_intersection`、不支持对象 `dimbreak.unsupported_object`、跨空间 `dimbreak.space`、非线/对齐 `dimbreak.unsupported_kind`、图片显示 `dimbreak.picture` 均零写入；新断口覆盖同目标重叠旧断口、保留不相交旧断口；测量/文字不变；DXF/DWG 导出具名 `export.dimension.break_dropped`（不写 sources、不写 `ACAD_DIMASSOC`；content block 保留已断开的线段） |
| `DIMCENTER` | 已实现 | — |
| `DIMCONSTRAINT` | 部分实现 | `[<length>]` 给一条 LINE 写驱动长度；`ANGULAR <deg>` 给两条 LINE 写 `(0,180)` 度夹角；`RADIUS|DIAMETER <value>` 给一个 CIRCLE/ARC 写半径/直径；`HDIST|VDIST <value>` 写一条 LINE 的水平/竖直跨度；`COORDX|COORDY <value>` 写起点 X/Y、`COORDXEND|COORDYEND <value>` 写终点、`COORDXPOINT|COORDYPOINT <value>` 写 POINT 实体坐标。随 `tables/constraints.json` 持久化（轴/起点 34、终点 35、POINT 36），机械视图显示对应标签；其它尺寸类型具名拒绝。 |
| `DIMCONTINUE` | 已实现 | — |
| `DIMDIAMETER` | 已实现 | R58 有界关联：实体拾取 CIRCLE/ARC 的形式在 `cad:Dimension.assoc`（`.ymodel` minor 124）记录源与 `center_radius` 锚点（中心+半径+引线方向，直径的另一 chord 端点由对侧半径重算），源经 MOVE/STRETCH/GRIP/约束等编辑后同事务/一步撤销内重建（`dim.rebuilt`），源 ERASE 或帧失效清关联保留旧几何/文字（`dim.association_lost`）；DXF/DWG 不写 `ACAD_DIMASSOC`（导出 `export.dimension.association_dropped`）。；R59：`DIMASSOC` 0/1 时该实体拾取形式创建不关联（0 报 `dimassoc.unsupported`，1 报 `dimassoc.non_associative`），=2 才记录；显式 `DIMREASSOCIATE` 在任何取值下仍可关联 |
| `DIMDISASSOCIATE` | 完整实现 | **R59 真实写（Work-only）**：payload-free，当前选择为输入；对每个带 `assoc` 的选中维度仅清除关联记录（几何/文字/样式/图层/显示逐字不变），非关联维度跳过并具名 `dimdisassociate.not_associative`，一条事务/一步撤销（`dimdisassociate.applied` + `dimdisassociate.cleared`）；空选择 `dimdisassociate.selection` 拒绝；无可清时 `dimdisassociate.unchanged`（零写入/不升修订/无历史）；Viewer 按 `requires_work_mode` 拒绝；完整对象关联图（`ACAD_DIMASSOC`）仍属全局范围 |
| `DIMEDIT` | 部分实现 | 对所有选中标注 `TEXT <override>`（组 1，`<>` 占位，≤1024）、`RESET`、`HOME`（恢复组 11 哨兵）与 `ROTATE <deg>`（组 53，`0` = 派生，非有限按 `dimedit.bad_rotation`）；`OBLIQUE <deg>` 已可键入但按 `dimedit.oblique_unsupported` 具名拒绝；一条事务/一步撤销，`dimedit.unchanged` 无变化 | 延伸线 oblique（DIMSTYLE 组 52）未建模：acadrust 的 `DimStyle` 无该字段、导出器已声明丢弃组 52，加了字段也无法往返 —— 按全局范围保留具名拒绝 |
| `DIMEX` | 部分实现 | 具名拒绝（`dimex.unsupported`）：未建模标注样式导出文件。 |
| `DIMIM` | 部分实现 | 具名拒绝（`dimim.unsupported`）：未建模标注样式导入文件。 |
| `DIMINSPECT` | 部分实现 | 具名拒绝（`diminspect.unsupported`）：标注域不存储检验数据。 |
| `DIMJOGGED` | 部分实现 | 折弯大半径标注：真实 `Dimension` 实体（`DimensionKind::LargeRadial`，定义点/chord/折弯角/覆盖中心/折弯点），测量=定义点到 chord 点距离；一条事务/一步撤销；裸命令/选中 CIRCLE 或 ARC 配 typed `DIMJOGGED <center_x> <center_y> <jog_x> <jog_y> [<angle_deg>]`，或显式点 `DIMJOGGED <def_x> <def_y> <chord_x> <chord_y> <jog_x> <jog_y> <center_x> <center_y> [<angle_deg>]`；DXF/DWG 的 `LARGE_RADIAL_DIMENSION` 经 acadrust 往返（折弯排列为声明近似）；无选择/非圆或弧/非法参数按 `dimjogged.argument`/`dimjogged.selection`/`dimjogged.not_circle_or_arc`/`dimjogged.degenerate` 具名拒绝零写入；交互提示未实现。**R58 有界关联**：选中 CIRCLE/ARC 形式记录源实体（`.ymodel` minor 124 `assoc`，`center_radius_chord` 锚点：中心+半径+折弯/chord 方向；折弯点与覆盖中心随源中心位移），源编辑后同事务重建（`dim.rebuilt`），源 ERASE/失效清关联保留旧几何（`dim.association_lost`）；显式点形式非关联；DXF/DWG 导出丢弃关联并具名 `export.dimension.association_dropped`。 |
| `DIMJOGLINE` | 部分实现 | **R60 有界真实实现（Work-only）**：恰一个选中线性/对齐标注（其它类型 `dimjogline.unsupported_kind`）；`ADD <x> <y>` 把点投影到尺寸线（超出 `dimjogline.outside`），记录 `cad:Dimension.jog`（位置 + 高度=样式箭头大小 `DIMASZ`，非正回退 1.0），显示在尺寸线上加抬高的折弯符号；`REMOVE` 清除；重复 ADD 覆盖（相同为 `dimjogline.unchanged` 无事务）；一条事务/一步撤销（`dimjogline.applied`）；测量/文字不变；图片显示 `dimjogline.picture`；`.ymodel` minor 127；DXF/DWG 导出具名 `export.dimension.jog_dropped`（content block 保留折弯段） |
| `DIMLINEAR` | 已实现 | — |
| `DIMORDINATE` | 已实现 | — |
| `DIMOVERRIDE` | 部分实现 | 闭集的实体快照变量 = 合成消费的 `DimensionStyleValues` 字段与整个 `DimensionTextFormat` 快照：`DIMTXT`…`DIMTXSTY` 及 `DIMTFAC`/`DIMTOL`/`DIMLIM`/`DIMTP`/`DIMTM`/`DIMTDEC`/`DIMTZIN`/`DIMTOLJ`/`DIMFRAC`/`DIMALT`/`DIMALTF`/`DIMALTD`/`DIMALTRND`/`DIMALTU`/`DIMALTZ`/`DIMAPOST`/`DIMALTTD`/`DIMALTTZ`/`DIMAUNIT`/`DIMADEC`/`DIMAZIN`（`DIMTXSTY <name>` 按 `resolve_dim_style` 精确→大小写不敏感解析，未知名 `dimoverride.bad_value` 绝不静默回退 Standard，导出可往返）；数值按变量域校验（`DIMLUNIT 1..=5`、`DIMALTU 1..=7`、`DIMZIN`/`DIMALTZ`/`DIMTZIN`/`DIMALTTZ 0..=15`、`DIMFRAC 0..=4`、`DIMTOLJ 0..=2`、`DIMAUNIT 0..=3`、`DIMADEC -1..=8`、`DIMAZIN 0..=3`、精度 `0..=8`、因子/舍入正或非负/有限；`DIMTOL` 与 `DIMLIM` 互斥），非法值 `dimoverride.bad_value` 零写入；覆盖后重新合成**显示文本实际变化**且不改 DIMSTYLE 表；未知变量 `dimoverride.unknown_variable`、仅表变量 `dimoverride.unsupported_variable` 分别具名拒绝；一条事务/一步撤销、undo/redo 对称 | `DIMCLRD/RE/RT`（标注显示无逐图元颜色）、`DIMJUST/DIMATFIT/DIMTIX/DIMTOFL/DIMTIH/DIMTOH`（无文字适配/对齐模型）、`DIMDLE`/`DIMSCALE`（无快照槽）、`DIMLTYPE/DIMLWD/DIMLWE/DIMLTEX1/DIMLTEX2`（无线宽/线型快照）、箭头块/填充/`DIMANNO`/子单位等仅表字段、`DIMCONTINUEMODE`（图纸级）按名拒绝 |
| `DIMRADIUS` | 已实现 | R58 有界关联：实体拾取 CIRCLE/ARC 的形式在 `cad:Dimension.assoc`（`.ymodel` minor 124）记录源与 `center_radius` 锚点（中心+半径+引线方向），源经 MOVE/STRETCH/GRIP/约束等编辑后同事务/一步撤销内重建（`dim.rebuilt`，保留样式/图层/文字覆盖/对齐/显式文字锚点平移），源 ERASE 或帧失效清关联保留旧几何/文字并报 `dim.association_lost`（含原因）；非关联维度行为不变；DXF/DWG 不写 `ACAD_DIMASSOC`（导出 `export.dimension.association_dropped`）；R59：`DIMASSOC` 0/1 时该实体拾取形式创建不关联（0 报 `dimassoc.unsupported`，1 报 `dimassoc.non_associative`），=2 才记录；显式 `DIMREASSOCIATE` 在任何取值下仍可关联 |
| `DIMREASSOC` | 完整实现 | 真实写（2026-11-24）：对预选中的每个带文字覆盖的标注清除覆盖（与 `DIMEDIT TEXT` 同一实体字段）以恢复测量值，逐实体 `dimreassoc.restored`；无覆盖者报 `dimreassoc.no_override` 且不写；非标注选择按 `dimreassoc.not_dimension` 在写入前拒绝整批；一条事务/一步撤销，无可写时不建事务（`dimreassoc.unchanged`）；Work-only（Viewer 拒绝）。R58 起保持既有行为且保留已有有界关联记录（重建文字显示不清 `assoc`）；完整反应器对象图与 `ACAD_DIMASSOC` 导出仍属全局范围 |
| `DIMREASSOCIATE` | 完整实现 | **R58 真实写**：payload-free；预选恰好一个标注 + 一个模型空间 CIRCLE/ARC（上下文的块成员/子元素/图纸空间按 `dimreassociate.not_addressable`/`dimreassociate.paper_space` 拒绝，数量/类型不符 `dimreassociate.selection`，不可关联子类型 `dimreassociate.not_associable`，源帧不合法 `dimreassociate.rebuild`），按子类型锚点（`center_radius`/`center_radius_angles`/`center_radius_chord`）挂载关联并 `rebound_to_source` 重建定义/显示/测量（保留样式、图层、文字覆盖与对齐）；一条事务/一步撤销（`dimreassociate.applied` + `dimreassociate.associated`），已一致时不写（`dimreassociate.unchanged`）；Work-only（Viewer 拒绝）。R59：`DIMASSOC` 0/1/2 系统变量为真实读写（默认 2；0/1 创建不关联；显式 `DIMREASSOCIATE` 在任何取值下仍可关联）；完整对象关联图（点关联、反应器）仍属全局范围 |
| `DIMREGEN` | 完整实现 | **R59 真实写（Work-only）**：payload-free；对当前文档所有带 `assoc` 的维度按当前源 CIRCLE/ARC 几何用 `rebound_to_source` 重建定义/显示/测量（一条事务/一步撤销），逐维度 `dim.rebuilt` + 汇总 `dim.regen`（重建/丢失/未变计数）；源缺失/失效时仅清关联、保留旧几何/文字并报 `dim.association_lost`；无关联维度 `dimregen.none`、全部已最新 `dimregen.unchanged`（均不改图不入历史）；payload 按 `dimregen.payload` 拒绝；Viewer 拒绝 |
| `DIMROTATED` | 已实现 | 三点拾取（两原点 + 尺寸线位置）+ 会话 `dimRotation`（度，任意有限值，不回绕/不归一化）+ 可选文字覆盖（与 `DIMEDIT TEXT` 同一字段/校验）+ 对象选择形式（开放 LINE/ARC/椭圆弧/SPLINE/LWPOLYLINE 取端点；CIRCLE/整椭圆取尺寸线方向两个极值点）；非关联；一条事务/一步撤销；交互角度/对象提示属全局范围 |
| `DIMSPACE` | 已实现 | 首个线性/对齐/角度标注为基准；显式间距（`0` = 对齐）或 Auto = **2 × 基准样式文字高度**；角度标注按同心弧半径步进；模型空间；关联重排属全局范围 |
| `DIMSTYLE` | 完整实现 | `LIST`/`CURRENT` 报告存储行；`SET <name>` 写会话当前样式（只影响**新**建标注）、`NEW <name>`（以**存储的** `Standard` 或指定基准为模板）、`RENAME`、`DELETE`、`MODIFY <var> <value>` 都真写样式表（`apply_dim_style_change`，一条记录/一次修订；重拼写为权威空操作；`Standard` 不可删）；被已存标注快照引用的行不可改名（`dimstyle.in_use`）；**非追溯**（ADR-0017）：既有标注保留解析快照并在诊断中说明；行内没有的字段按名拒绝；SAVE→OPEN 往返有测试 |
| `DIMTEDIT` | 完整实现 | `MOVE`/`LEFT`/`RIGHT`/`CENTER`/`HOME`/`ANGLE`（`ROTATE`→`ANGLE`）；Left/Right/Center 移动锚点并设置字形级 `h_align`，**角标注按已绘制弧的起/终/中角锚定、坐标标注按引线特征端/引线端/中点锚定**（全部标注类型覆盖）；Angle 固定文字中心、`0` 复位；`OBLIQUE <deg>` 可键入并按 `dimtedit.oblique_unsupported` 具名拒绝（字形倾斜无字段 = 全局范围）；一条事务/一步撤销 | 唯一残留：角标注的显示是导入图片（无弧子图）时按 `dimtedit.justify_unsupported` 拒绝且不写 |
| `DIST` | 已实现 | — |
| `DISTANTLIGHT` | 部分实现 | 具名拒绝（`distantlight.unsupported: 3D light objects are not modeled`）。 |
| `DIVIDE` | 已实现 | `LINE`/`ARC`/`CIRCLE`/`SPLINE`/`ELLIPSE`（含椭圆弧）/含 bulge 折线，按**等弧长**；开放 `N−1`、闭合 `N`；块对齐 Yes/No |
| `DONUT` | 完整实现 | 类型化 `DONUT <cx> <cy> <inner> <outer>`；用 SOLID 三角网格路径建填充圆盘（inner=0）或环（inner>0）；一条事务/一步撤销；无中心拾取提示 |
| `DOWNLOADMANAGER` | 部分实现 | 具名拒绝（`downloadmanager.unsupported: this build has no download-manager model`）。 |
| `DRAGMODE` | 部分实现 | 会话令牌 `dragmode`（默认 ON）；渲染器不消费，无拖动预览。 |
| `DRAWINGRECOVERY` | 部分实现 | 具名拒绝（`drawingrecovery.unsupported: this build has no drawing-recovery manager model`）。 |
| `DRAWINGRECOVERYHIDE` | 部分实现 | 具名拒绝（`drawingrecoveryhide.unsupported: this build has no drawing-recovery manager model`）。 |
| `DRAWORDER` | 完整实现 | `FRONT`/`BACK`/`ABOVE`/`BELOW`；按 `SpaceId` 逐范围（模型空间、各图纸布局、各块定义）先规划后写入，范围内保持相对顺序，耗尽按 `draworder.order_exhausted` 整批拒绝；ABOVE/BELOW 参照与移动对象不同范围时 `draworder.reference_scope`；一条事务/一步撤销 |
| `DSETTINGS` | 部分实现 | chrome 本地选择子：打开现有 Options 对话框（Drafting 页），不读写图纸。 |
| `DVIEW` | 部分实现 | 具名拒绝（`dview.unsupported: this build has no 3D camera/target view model`）。 |
| `DWFADJUST` | 部分实现 | 具名拒绝（`dwfadjust.unsupported: this build has no DWF/DWFx underlay or export model`）。 |
| `DWFATTACH` | 部分实现 | 具名拒绝（`dwfattach.unsupported: this build has no DWF/DWFx underlay or export model`）。 |
| `DWFCLIP` | 部分实现 | 具名拒绝（`dwfclip.unsupported: this build has no DWF/DWFx underlay or export model`）。 |
| `DWFFORMAT` | 部分实现 | 只读能力报告（`dwfformat.not_supported`）：本构建不导出 DWF/DWFx；请用 PLOT 输出 SVG/PDF。 |
| `DWFLAYERS` | 部分实现 | 具名拒绝（`dwflayers.unsupported: this build has no DWF/DWFx underlay or export model`）。 |
| `DWGCONVERT` | 部分实现 | 具名拒绝（`dwgconvert.unsupported: batch DWG conversion is not implemented`）。 |
| `DWGLOG` | 部分实现 | 会话令牌（默认关）：翻转 `dwglog`；无日志文件、不写图/不升修订。 |
| `DWGPROPS` | 完整实现 | 报告文档 id/修订/实体数 + 标题/作者/主题/关键字/注释/自定义属性；`DWGPROPS <field> <text>` / `CUSTOM <name> <text>` 写 `document.json` → `variables.metadata`，空值清除，一条 revision / header-only `ChangeSet` / 无 undo patch；`.ymodel` 快照往返有契约；无对话框（全局范围），DXF/DWG 导出器不携带摘要信息。 |
| `DXBIN` | 部分实现 | 具名拒绝（`dxbin.unsupported: DXB import is not implemented`）。 |
| `EATTEDIT` | 完整实现 | 多选 INSERT 的值 + 块局部位置/字高/旋转/样式/对正/宽度因子/倾斜/换行/注释性/图层/颜色/线型/线宽编辑（`STYLE`/`JUSTIFY`/`WIDTH`/`OBLIQUE`/`WRAP`/`ANNOTATIVE ON\|OFF`/`LAYER`/`COLOR`/`LINETYPE`/`LINEWEIGHT`）；`locked_position` 只拒绝位置覆盖（其它仍可编辑），值层锁定 `attribute.layer_locked`、未知样式/对正拒绝；一条事务/一步撤销；Enhanced Attribute Editor 的 Attribute/Text Options/Properties 三页签真实（第九十六轮），Apply/OK 提交同一 typed `EATTEDIT` 行；pending：`Select block`、`Backwards`/`Upside down`（无字段）、`Plot style`、`Help`。 |
| `EATTEXT` | 部分实现 | `EATTEXT <path> [CDF|SDF|DXF] [TEMPLATE <path>]`：与 `ATTEXT` 同一提取实现与 `attext.*` 拒绝码（CDF/SDF 真实，DXF 为有界 ASCII DXF 提取子集，模板支持属性 tag、15 个 `BL:` 字段与 `C:QUOTE`/`C:DELIM` CDF 指令）；只读、Viewer-legal；无提取向导对话框；裸命令走稳定 `eatttext.needs_path` 回退。 |
| `EDGE` | 部分实现 | 具名拒绝（`edge.unsupported: no 3D face-edge visibility model`）。 |
| `EDGESURF` | 部分实现 | 具名拒绝（`edgesurf.unsupported: 3D mesh surfaces are not modeled`）。 |
| `EDITSHOT` | 部分实现 | 具名拒绝（`editshot.unsupported: this build has no ShowMotion named-view/motion model`）。 |
| `EDITTIME` | 部分实现 | 只读：当前 UTC 时钟 + 文档修订/实体数 + 持久化的创建/最后更新时间（`variables.document_times`，`edittime.creation`/`edittime.last_updated`；旧档/未保存按 `edittime.not_stored` 明说）；活跃编辑时长与会话 uptime 仍 `edittime.not_tracked`。 |
| `ELEV` | 完整实现 | `ELEV <height>`（有限小数，可负）写会话标高，裸形式报告；`SETVAR ELEV` 可读写；**令牌有真实消费者**：创建漏斗三个入口在事务开启前按该标高做纯 z 平移（经唯一的变换权威），`ELEV 0.0` 与旧构建逐字节相同；复制/编辑路径保留源自身 z（逐条列在 `app_drawing/elevation.rs`）；拒绝 `elev.invalid_value`/`.unsupported_kind`/`.invalid_geometry` 且不开事务 |
| `ELLIPSE` | 已实现 | 轴端点整椭圆；payload 新增 **弧模式**（`start`/`sweep`，≤一圈）与**绕长轴旋转**（`normal` + `ratio·cos R` 的 DXF 投影规则）；点击臂仍只产整椭圆 |
| `ERASE` | 已实现 | — |
| `ETRANSMIT` | 部分实现 | 具名拒绝（`etransmit.unsupported`）：本构建无 eTransmit/zip 打包模型。 |
| `EXOFFSET` | 完整实现 | `OFFSET` 独立思考拼写，同一规划器：`LINE`/`CIRCLE`/`ARC`/`LWPOLYLINE`（含弧段）/`ELLIPSE`→样条/`SPLINE`→样条，`Through`/`Distance`/`Multiple`/`Erase`/`Layer`/`OFFSETGAPTYPE` 全部继承，一条事务/一步撤销（逐类 + `Multiple` + 拒绝均有契约） |
| `EXPLAN` | 部分实现 | 具名拒绝（`explan.unsupported: this build has no UCS model; the world +Z plan path is PLAN`）。 |
| `EXPLODE` | 完整实现 | 一层分解；标注→线/弧/箭头网格/文字、多重引线→引线/样条/箭头网格/MTEXT、非均匀块可表示子集；`EXPLMODE`/`EXPMODE` 会话开关（`EXPLODE MODE 0\|1`、`SETVAR EXPLMODE 0\|1`）真实门控非均匀 INSERT | `TEXT`/`SPLINE`/`SHAPE`/`OPAQUE`/`IMAGE`/`MASK`/`MINSERT`/`XREF`/`Table` 与遗留 `Compound` 键按名拒绝；箭头仍是 `MESH`（无 2D-solid 变体）；非均匀块中不可精确表示的成员按名拒绝 |
| `EXPORT` | 部分实现 | 导出为其它格式，目标扩展名决定写出器（dxf/dwg/stl/obj/ply/off/coff/ifc/skp/glb/gltf）；DWG/SKP 写出为实验性，vendor **NOT VERIFIED**。参数形式 `EXPORT <TOKEN>`（ADR-0052）建议该格式的名字，扩展名不符按 `export.format_mismatch` 在写前拒绝 |
| `EXPORTDWF` | 部分实现 | 具名拒绝（`exportdwf.unsupported: this build has no DWF/DWFx exporter`）。 |
| `EXPORTDWFX` | 部分实现 | 具名拒绝（`exportdwfx.unsupported: this build has no DWF/DWFx exporter`）。 |
| `EXPORTLAYOUT` | 部分实现 | 具名拒绝（`exportlayout.unsupported`）：请用 PLOT（单一布局，SVG/PDF）。 |
| `EXPORTPDF` | 部分实现 | 只读能力报告（`exportpdf.use_plot`）：PDF 导出由宿主经 PLOT 负责，本命令自身不写文件。 |
| `EXPORTSETTINGS` | 部分实现 | 具名拒绝（`exportsettings.unsupported`）：本构建无导出设置模型。 |
| `EXPORTTOAUTOCAD` | 部分实现 | 具名拒绝（`exporttoautocad.unsupported: exporting to another AutoCAD version is not implemented`）。 |
| `EXPRESSMENU` | 部分实现 | 具名拒绝（`expressmenu.unsupported: this build has no Express Tools menu/library loader`）。 |
| `EXPRESSTOOLS` | 部分实现 | 具名拒绝（`expresstools.unsupported: this build has no Express Tools menu/library loader`）。 |
|  `EXTEND` | 部分实现 | 目标 LINE/ARC/**ELLIPSE（含椭圆弧）**/**开放 SPLINE（沿端点切线直线延伸：追加 degree+1 共线控制点与新端节点，C0/G1，不重拟合、不改源参数化）**；弧可超过半圈（至整圈前）；闭合样条/非钳制端点/无前方交点/非共面边界具名拒绝；CIRCLE/整椭圆/折线/INSERT/HATCH 目标按名拒绝 |
| `EXTERNALREFERENCES` | 部分实现 | 只读：外部参照导入溯源报告（`externalreferences.entry`/`.summary`）；无选项板（`.palette_not_implemented`）。 |
| `EXTERNALREFERENCESCLOSE` | 部分实现 | 具名 no-op（`externalreferences.close_not_implemented`）：无外部参照选项板可关闭。 |
| `EXTRIM` | 完整实现 | 第一个选中为边界，其余为被裁对象；目标集 = TRIM 可裁集（`LINE`/`ARC`/`CIRCLE`/`SPLINE`/`ELLIPSE`/椭圆弧/`LWPOLYLINE`，折线保留含其弧长中点的窗口）；不可裁目标按 `extrim.unsupported_target` 逐对象跳过并保留其余裁剪，采样样条的近似切点以 `extrim.approximate_cut` 明示；无可裁目标 `extrim.nothing_changed` 且不开事务；一条事务/一步撤销。声明：载荷无侧点通道，按目标中点选侧 |
| `EXTRUDE` | 部分实现 | 具名拒绝（`extrude.unsupported: 3D extrusion is not implemented`）。 |
| `FADEMARKUP` | 部分实现 | 具名拒绝（`fademarkup.unsupported: this build has no collaboration markup/trace model`）。 |
| `FIELD` | 部分实现 | 具名拒绝（`field.unsupported`）：字段未实现（无字段模型）。 |
| `FILETAB` | 已实现 | chrome 本地选择子：显示文件/图形标签栏（单文档构建仍有该标签） |
| `FILETABCLOSE` | 已实现 | chrome 本地选择子：隐藏文件/图形标签栏 |
| `FILL` | 完整实现 | 会话令牌 `fill`（默认 ON）真正到达派生批次：`FILL OFF` 时 HATCH 画边界环（顶点/捕捉点与填充一致）、`AcDbSolid` 画奇偶关联边界边（共享对角线自动消失）、宽折线画闭合偏移轮廓（与填充带同一偏移），矢量出图同样生效；不写库/不入历史。声明不切换：裸内核/B-rep 网格、标注箭头、WIPEOUT 遮罩（自有令牌）、图像 |
| `FILLET` | 完整实现 | `Radius`/`Trim`/`Polyline`、平行线自动半径；`R>0` 覆盖 **LINE/ARC/CIRCLE/ELLIPSE(+椭圆弧)/SPLINE** 的任意两两组合（SPLINE 用精确 `sub_curve` 修剪，椭圆/样条数值相切解 + 交替投影抛光）；`R=0` 是**全部 10 种平面对**的尖角（含 CIRCLE↔CIRCLE 用 TRIM 的两交点 CIRCLE→ARC 规则把两个圆都切成拾取侧弧、圆弧/椭圆/样条按自身区间修剪、LINE 可延伸到角点）；被修剪对象保持 id/图层/空间/draw order，一条事务/一步撤销；相切/不相交/非共面/非平面逐条具名拒绝。命令内 `Multiple`、`Undo` 与多解循环属全局交互范围 |
| `FILLETEDGE` | 部分实现 | 一次 **一条或多条边** 拾取的真实圆角（Round 61）：选中恰好一个精确 `AcDb3dSolid`（面引用折叠到 body；实例路径/非模型空间/非精确体按 `filletedge.*` 拒绝）；命令启动后**循环拾取边**（种子 = 像素命中点 `PickHit.point`，非工作平面投影），`Enter`（或右键）完成并按拾取顺序把种子依次应用到**演化中的 B-rep**（内核按自身容差选最近共享直线边），全部成功才提交为**一条事务**的原地替换（同一实体 id/type key、一次 revision、一步撤销/redo 对称）；**任一条边失败则整条命令零写入**；一次命令最多 32 条边，超过按 `filletedge.edge_budget` 拒绝（捕获层拒绝第 33 次拾取：`draw kind 'filletedge' has reached its maximum of 32 edge picks`）；两个种子坐标相同按 `filletedge.duplicate_seed` 拒绝；半径取 `filletRadius`（须 `> 0`；二维 `FILLET` 的默认 `0` 按 `filletedge.radius_invalid` 拒绝）；每条边一个 `filletedge.applied` 诊断（单次拾取的旧 `SolidEdgeSeed` payload 与单边诊断逐字不变）。无子边身份/高亮/预览、无逐边半径/变半径；圆角角部与 `Blend::Curvature` 未承载；曲面 rim 仍答 `solid.edge_not_found`；几何拒绝 `solid.fillet_failed`。证据仅 Linux 真实内核契约 + 合成 `cad-app`/`cad-host` 契约，GPU/像素/非 Linux **NOT VERIFIED**。 |
| `FILTER` | 部分实现 | `AND`/`OR`/`XOR`/`NOT` 递归逻辑树（括号、元数校验）、相对运算符、已建模属性集；嵌套块成员参与；只读；**分类/自定义特性未建模**；**命名 `.nfl` 过滤器未实现** |
| `FIND` | 完整实现 | `FIND <needle> [=> <replacement>]`：**整图遍历**（模型空间 + 每个图纸布局，按空间分组报告），跨空间替换**一条事务/一步撤销**，拒绝时哪里都不写；**所有文字通道按「画出来的文本」匹配**（MTEXT/带文字 MULTILEADER/`AcDbText`（含导入成 `Text` 的 ATTRIB/ATTDEF）/表格单元格，经同一投影与转义往返）；块定义内命中按**只读通道**具名列出（`block definitions, read-only (edit with BEDIT)`），FIND 不改块定义；比较方式读取会话 `FINDMATCH`（默认 OFF = ASCII 不区分大小写，ON = 区分大小写） |
| `FINDINCLUDE` | 完整实现 | 会话令牌 `find_include`（默认 ON）是 `-FIND`/`FIND` 的块通道开关：ON 搜索块定义与已加载外部参照物化出的块（按 `external reference 'NAME'` 命名），OFF 只搜索模型空间与各图纸布局并在报告写明 `excluded by FINDINCLUDE OFF`；未加载/无块的参照始终按名与状态（`missing` 等）列为未搜索来源；无库写/修订/历史，Viewer-legal。 |
| `FINDMATCH` | 完整实现 | 切换会话 `find_match_case`（默认 OFF）；`-FIND`/`FIND` 的报告与替换共用该标志：ON 按精确字节（区分大小写），OFF 按 ASCII 不区分大小写；覆盖 MTEXT/单行 TEXT/MULTILEADER/表格单元格。 |
| `FLATSHOT` | 部分实现 | 有界实现（Round 62，`CommandId::FlatShot`，Work-only，裸命令/当前选择即输入，`FLATSHOT <arg>` 不在 `ARGUMENT_SELECTORS` 中）：选中顶层模型空间 `Body3d`（solid/sheet/wire）与 `Mesh`，取活动视口相机 `view_basis()` 的 `right`/`up` 为纸面轴、`-forward` 为模型→观察者视向，复用 `MAKE2D`/`DRAWVIEW HIDDEN` 的 `collect_filtered` + `hlr::classify` 对所选源做可见/隐藏线分类；固定预算 `MAX_HIDDEN_EDGES=2000`/`MAX_HIDDEN_TRIANGLES=4000`/`MAX_HIDDEN_PAIRS=1000000`/`MAX_HIDDEN_SEGMENTS=5000`，超限 `drawing.view_hlr_budget`、空投影 `drawing.view_empty` 零写入不截断；输出新块定义 `FLATSHOT`（重名 `FLATSHOT_2..FLATSHOT_10000`，`flatshot.name_exhausted`）与一个模型空间 `INSERT`（块基/插入点=投影包围盒中心、单位变换，2D 几何为视图平面坐标 `z=0`，与投影源重叠）：隐藏 `LINE` 先写入 `FLATSHOT_HIDDEN` 层（引用/同事务创建 `DASHED` 线型行，复用/创建规则与撤销同 `DRAWVIEW HIDDEN`）、可见 `LINE` 写入 `FLATSHOT_VISIBLE` 层（层名重名用 `_2.._10000` 后缀）；块、成员、INSERT、两层与线型行同一事务/一步撤销/redo；源对象不修改；拒绝零写入：`flatshot.selection`/`foreign_document`/`not_addressable`/`missing`/`not_model_space`/`unsupported_source`/`view_unavailable`/`name_exhausted` 与 `layer.locked`/Viewer（`PermissionDenied`）；无相机或退化视向按 `flatshot.view_unavailable` 拒绝（不静默回退世界顶视）；2D 普通实体/文本/INSERT 不支持，混合选择整命令拒绝；输出只有 `LINE` 段（显示三角化/边缓存 HLR，不保留精确 `ARC`/`CIRCLE`）；静态、无关联更新；无 `REPLACE`（删源）/`EXPORT`（文件）选项、无对话框、无按图层/分块拆分；成功诊断 `flatshot.created` 并选中新 `INSERT`。 |
| `FLATTEN` | 部分实现 | 真实编辑：LINE/POLYLINE/CIRCLE/ARC/ELLIPSE/POINT/SPLINE、TEXT/SHAPE/MASK/XY 平面 IMAGE/COMPOUND，以及竖直 INSERT（只改插入点 z 与属性文字 z，不编辑块定义；成员非平/放置倾斜按名拒绝）的 z 置 0；一条事务/一步撤销；MESH/Body3d/派生显示的 DIMENSION/HATCH/MULTILEADER/TABLE 按名拒绝（Express 投影行为简化为 z=0）。 |
| `FREESPOT` | 部分实现 | 具名拒绝（`freespot.unsupported: 3D light objects are not modeled`）。 |
| `FREEWEB` | 部分实现 | 具名拒绝（`freeweb.unsupported: 3D light objects are not modeled`）。 |
| `FS` | 完整实现 | Express 工具、仅命令行（无功能区按钮）；取当前唯一选择为种子，把接触的可见模型空间对象并入选择。**`FSMODE=ON` 走传递相切链**（每类几何解析切线，样条用精确 NURBS 导数），`OFF` 与旧直接接触逐字节一致；`fs.chain_nontangent`/`fs.chain_ambiguous`/`fs.chain_bound`（上限 64，不截断）全部在选择变更**之前**拒绝；成功时 `fs.mode` 报告模式/实体数/接触数 | **仍部分实现**：`FSMODE ON| Express 工具、仅命令行；取当前唯一选择为种子并入接触的可见模型空间对象。**`FSMODE=ON` 走传递相切链**（解析切线，样条用精确 NURBS 导数），`OFF` 与旧直接接触逐字节一致；`fs.chain_nontangent`/`.chain_ambiguous`/`.chain_bound`（上限 64，不截断）全部在选择变更前拒绝；**`FSMODE` 是真实命令**（`ON|OFF|1|0`，裸形式报告）且 `SETVAR FSMODE` 可读写；`fs.mode` 报告模式/实体数/接触数 |
| `GATTE` | 完整实现 | 按块名全局改所有引用值。 |
| `GCCOINCIDENT` | 部分实现 | 具名拒绝（`gccoincident.unsupported: this build has no geometric-constraint model`）。 |
| `GCCOLLINEAR` | 部分实现 | 具名拒绝（`gccollinear.unsupported: this build has no geometric-constraint model`）。 |
| `GCCONCENTRIC` | 部分实现 | 具名拒绝（`gcconcentric.unsupported: this build has no geometric-constraint model`）。 |
| `GCEQUAL` | 部分实现 | 具名拒绝（`gcequal.unsupported: this build has no geometric-constraint model`）。 |
| `GCFIX` | 部分实现 | 具名拒绝（`gcfix.unsupported: this build has no geometric-constraint model`）。 |
| `GCHORIZONTAL` | 部分实现 | 具名拒绝（`gchorizontal.unsupported: this build has no geometric-constraint model`）。 |
| `GCPARALLEL` | 部分实现 | 具名拒绝（`gcparallel.unsupported: this build has no geometric-constraint model`）。 |
| `GCPERPENDICULAR` | 部分实现 | 具名拒绝（`gcperpendicular.unsupported: this build has no geometric-constraint model`）。 |
| `GCSMOOTH` | 部分实现 | 具名拒绝（`gcsmooth.unsupported: this build has no geometric-constraint model`）。 |
| `GCSYMMETRIC` | 部分实现 | 具名拒绝（`gcsymmetric.unsupported: this build has no geometric-constraint model`）。 |
| `GCTANGENT` | 部分实现 | 具名拒绝（`gctangent.unsupported: this build has no geometric-constraint model`）。 |
| `GCVERTICAL` | 部分实现 | 具名拒绝（`gcvertical.unsupported: this build has no geometric-constraint model`）。 |
| `GEOGRAPHICLOCATION` | 部分实现 | 有界 typed 命令：裸/`REPORT` 只读报告已存 `tables/georeference.json`（CRS 名/EPSG/类型/单位/轴/设计点/参考点/北向/上向/比例等已建模字段，未设置字段报 `not set`/`none`，Viewer 可读）；`SET <crs_name> [EPSG <code>] [KIND PROJECTED 或 GEOGRAPHIC] [UNIT <unit>] [AXES <a1> <a2>] [NORTH <deg>] [UP <x> <y> <z>] [DESIGN <x> <y> <z>] [REFERENCE <x> <y> <z>] [SCALE <factor>]` 整槽替换（一修订/一撤销步，Work-only），`RESET`/`CLEAR` 清除（无则具名空操作）；非法/未知/重复/缺值按 `geographiclocation.argument`/`geographiclocation.<field>` 零写入拒绝。只存取文档记录：不做坐标系投影/重投影/大地测量计算，不联网/无在线地图/GIS；`definition`/`wkt`/单位代码/比例估计/海平面/投影半径不作为键入字段（`SET` 整槽替换时取默认或空，导出由结构化字段生成定义）。 |
| `GEOMAP` | 部分实现 | 具名拒绝（`geomap.unsupported: this build has no geographic/GIS or online-map model`）。 |
| `GEOMAPIMAGE` | 部分实现 | 具名拒绝（`geomapimage.unsupported: this build has no geographic/GIS or online-map model`）。 |
| `GEOMAPIMAGEUPDATE` | 部分实现 | 具名拒绝（`geomapimageupdate.unsupported: this build has no geographic/GIS or online-map model`）。 |
| `GEOMARKLATLONG` | 部分实现 | 具名拒绝（`geomarklatlong.unsupported: this build has no geographic/GIS or online-map model`）。 |
| `GEOMARKME` | 部分实现 | 具名拒绝（`geomarkme.unsupported: this build has no geographic/GIS or online-map model`）。 |
| `GEOMARKPOINT` | 部分实现 | 具名拒绝（`geomarkpoint.unsupported: this build has no geographic/GIS or online-map model`）。 |
| `GEOMARKPOSITION` | 部分实现 | 具名拒绝（`geomarkposition.unsupported: this build has no geographic/GIS or online-map model`）。 |
| `GEOMCONSTRAINT` | 部分实现 | `GEOMCONSTRAINT <kind>` 支持 LINE 上的重合/水平/竖直/平行/垂直/等长与锁定长度；共享 `cad-constraint` 求解器，一事务/一步撤销。关系集写入 `tables/constraints.json`（minor 33）并打开时重解；圆弧/圆/样条/块成员具名拒绝。 |
| `GEOREMOVE` | 部分实现 | 具名拒绝（`georemove.unsupported: this build has no geographic/GIS or online-map model`）。 |
| `GEOREORIENTMARKER` | 部分实现 | 具名拒绝（`georeorientmarker.unsupported: this build has no geographic/GIS or online-map model`）。 |
| `GETSEL` | 完整实现 | `GETSEL LAYER\|TYPE\|COLOR\|LINETYPE\|SPACE <value>`；替换选择；只读（不写库/不升修订/不入历史） |
| `GOTOSTART` | 部分实现 | 具名拒绝（`gotostart.unsupported`）：切换到开始页由宿主负责。 |
| `GOTOURL` | 部分实现 | 具名拒绝（`gotourl.unsupported: this build has no hyperlink storage model`）。 |
| `GRADIENT` | 完整实现 | 渐变填充取自会话渐变通道（形状/角度/两色 ACI→sRGB），创建时写入 `AcDbHatch` 渐变参数并保留边界，一条事务/一步撤销 |
| `GRAPHICSCONFIG` | 部分实现 | 具名拒绝（`graphicsconfig.unsupported: renderer/graphics configuration is owned by the host`）。 |
| `GRAPHSCR` | 完整实现 | 清除会话文本屏幕旗标（`cad_status.textScreen`）；共享 chrome 的文本屏幕窗口随之关闭并返回图形。 |
| `GRID` | 已实现 | — |
| `GROUP` | 完整实现 | 持久编组表（`tables/groups.json`，minor 17，上限 64、名字大小写不敏感）；裸命令/`LIST` 只读、`CREATE` 从选择集建组、`DELETE` 只移除名字；一条事务/一步撤销；DXF/DWG 按 `AcDbGroup` 导入导出（名字经 `ACAD_GROUP` 字典） |
| `GROUPEDIT` | 完整实现 | `ADD`/`REMOVE` 从选择集或键入实体 id 增删、`RENAME`（允许仅改大小写）；持久编组表一条事务/一步撤销；不写实体几何 |
| `HATCH` | 完整实现 | 整实体闭合边界（`Circle`/完整 `Ellipse`/闭合 `Polyline`）+ `LINE`/`ARC` 边链；**`HATCH PATTERN <name>` 与 `HATCH PATTERNFILE <path.pat> [<name>]`**（文件优先→内置回退；无名的文件须恰好一个图案；组 76 = 2/1）；solid/user/predefined/gradient 四种会话填充与角度/比例/`HPDOUBLE`/样式；hatch 写入边界所在空间（模型空间走共享漏斗、图纸布局走布局自身 draw-order；块定义/混合空间按名拒绝）；空边界 `hatch.selection`、未知/缺名/文件读失败逐条具名拒绝；**裸 `HATCH` 于 2026-12-19 起进入 Pick points 捕获**（`AtLeast(1)` 内部点、Enter 应用、Esc 取消；多种子合并为一个 hatch；预选边界 `Hatch { refs }` 载荷仍存在但裸命令不再走它；`HATCH PATTERN`/`HATCH PATTERNFILE` 的 typed 形式仍以当前选择为边界）。**创建期边界选项（2026-12-20）**：Pick points 载荷 `HatchPickOptions { boundary_set, excluded, additions }` 已接管线（边界集只限 Pick Points，空集/非候选 `hatch.set_empty`/`hatch.set_not_candidate`；Remove 先于发现排除源实体再重发现、源保留，非法 ref `hatch.remove_not_candidate`、无界 `hatch.boundary_not_found`；Add 合并种子平面整实体闭形 loop，冲突 `hatch.add_conflict`、非法 ref `hatch.add_not_candidate`；一事务/一步撤销；诊断 `hatch.points_boundary_set`/`hatch.points_removed`/`hatch.points_added`）；**前端捕获与 Ribbon 已接线（2026-12-20 第九十四轮）**：`HATCHBOUNDARYSET`/`HATCHREMOVEBOUNDARIES`/`HATCHADDBOUNDARIES` 从当前真实选择写捕获选项，Ribbon Boundary Set New / Remove Boundaries / Add Boundaries 三行真实，`cad_status.tool.hatchPick` 投影计数摘要；仍无画布内对象点选式 Remove/Add、无当前视口默认集、无 Select Objects。**关联性 P0（2026-12-20 第九十五轮，minor 64）**：创建（选对象/拾点）按最终成环源记录每环来源实体（`HatchGeometry.assoc.paths`，严格校验；当时仅来源记录，2026-12-21 S5 已补齐自动重建/退化，见后文）；`.ymodel` 写 `cad:Hatch.assoc`，DXF 读写组 71/97/330（仅有效句柄；缺句柄具名诊断不伪造）；`HATCHEDIT` 保留/重排既有路径；`hatchEdit.associative` 为真实记录；**关联编辑（第九十六轮）**：`HPASSOC` 根偏好 `hatchAssoc`/`SETVAR`/`SYSVDLG`（默认 1、只接受 0/1、`MODELLED_SYSTEM_VARIABLES` 40；0 只阻止新 hatch 记录、不清已有），`HATCHEDIT DISASSOCIATE` 清记录、`HATCHEDIT ASSOCIATE` 预选 hatch+闭合边界对象按已存环重建记录；Hatch Edit 对话框/上下文 Ribbon 关联行真实。**S5 关联重建（2026-12-21，minor 64 记录不变）**：边界实体经共享写入路径编辑（MOVE/STRETCH/GRIPSTRETCH/ERASE/TRIM/EXPLODE、参数绑定/约束求解、受控 API 编辑等）后，按后批边界实体自动重建关联 hatch 的 loop/plane/display 并保留 `assoc`，与源编辑同事务、同 revision、同一 ChangeSet、一步撤销且 redo 对称（诊断 `hatch.rebuilt`）；不可重建（来源缺失、不闭合、不支持类型、自交/退化/构造拒绝）仅清 `assoc`、保留旧几何与显示并报 `hatch.association_lost`；非关联 hatch 不动、锁定/冻结 hatch 层跳过、off/frozen 边界层仍重建；两边界弧环按创建路径精确拆分一条弧。**HPGAPTOL 间隙容差（第 60 轮）**：系统变量 `HPGAPTOL`（默认 `0.0`，根偏好 `hpgapTol`，只接受无符号十进制、无指数；`0` 不桥接且旧行为/旧拒绝文案逐字不变）为 HATCH 创建（选对象、Pick points、HATCHPOINT 与共享边界路径的 GRADIENT）读取：对 `LINE`/`ARC` 开放边链/内部点发现的**自由端点**（度为 1 的端点节点）按间隙从小到大贪心配对（并列按节点索引），每端点最多用一次，距离 ≤ `HPGAPTOL` 时在两端点间插入**直线段**桥接（bulge 0，不改源图元、不建桥接实体、不作关联来源；完整弧保持精确 `tan(sweep/4)`；两段含弧环精确二分半弧）；超出容差的缺口仍按原 `hatch.boundary_open`（选对象）/`hatch.boundary_not_found`（内部点）拒绝；桥接后自交/退化/无法填充由既有创建校验链具名拒绝零写入（自交/不可填充走 `HatchGeometry::new`，无面积无平面的退化环走 `resolve_plane` 的 `hatch.boundary_degenerate`；不修复）；成功诊断 `hatch.gap_bridged`（间隙数 + 容差，`HPGAPTOL 0` 不产生）；不新增 HATCH 参数；**R63 UI**：间隙公差用户可见——Hatch Creation 上下文 Ribbon 的 Options > Gap Tolerance 行打开 chrome-local Gap Tolerance 对话框，HATCH 捕获期的 Hatch Options 面板与 Hatch Edit 对话框 More Options 也有同一字段；值读 `cad_status.systemVariables[]` HPGAPTOL 行、经既有命令漏斗 `SETVAR HPGAPTOL <value>` 写入（无文档/旧宿主未投影/只读载体禁用；`0` 关闭桥接；无新 wire 命令/无新 HATCH 参数/无 `.ymodel` minor）；**全局范围/仍 pending**：GUI 反应器/实时联动、实时预览与图案选择对话框 |
| `HATCHEDIT` | 完整实现 | 多目标；**模型或图纸布局**（跨空间选择按 `hatchedit.space_mismatch` 拒绝）；`Style`/`PatternType`（含 **CUSTOM 76=2**）/`PATTERN <内置图案名>`/`PATTERNFILE <path.pat> [<name>]`/`ORIGIN <x> <y>`/`Angle`/`Scale`/`Solid`/`Gradient`/`Color`/`Transparency`/`Layer`/`DrawOrder`/`Recreate Boundary`/`Separate`/`Add-Remove Boundaries`；一条事务/一步撤销；边界增删/分离/重建保留或重排既有 `assoc.paths`（第九十五轮，不自动开启关联；`hatchEdit.associative` 为真实记录；HATCHEDIT 自身不触发 S5 边界重建，S5 由共享写入路径在边界实体编辑时处理）；`HATCHEDIT ASSOCIATE`/`DISASSOCIATE` 第九十六轮真实（`DISASSOCIATE` 清记录，`ASSOCIATE` 预选 hatch+闭合边界对象按已存环重建、不匹配/多 hatch/无源/块成员拒绝、不重写几何，内部点形式未建模）；`Annotative`/`DRAWORDER BOUNDARY` 仍按名拒绝；**裸 `HATCHEDIT` 打开 Hatch Edit 对话框**（chrome-local；字段来自 `cad_status.hatchEdit`，按依赖顺序组装真实 `HATCHEDIT <option>` 行，本地全量校验，失败不半应用；带参形式不被拦截）；对话框内渐变 ramp/shift、经其它对象的边界增删、预览、继承特性仍 pending；**R63**：More Options 的 Gap Tolerance 行真实（读 `cad_status.systemVariables[]` HPGAPTOL 行、`SETVAR HPGAPTOL <value>` 经既有命令漏斗，OK 的 HATCHEDIT 行不变） |
| `HATCHGENERATEBOUNDARY` | 完整实现 | 预选择 hatch（模型空间或图纸布局）；每个 loop 一条非关联闭合多段线（同层同空间、保留 bulge、含内岛）；源 hatch 保留；无关联性 |
| `HATCHSETBOUNDARY` | 完整实现 | 恰好一个 hatch + 一条闭合 Polyline/Circle/**完整 Ellipse**（整椭圆采样为单个 64 点环、无 bulge），共面性校验；部分椭圆按 `hatchsetboundary.open_ellipse` 拒绝且不开事务；用 `HatchGeometry::new` 重建、丢弃旧种子 |
| `HATCHSETORIGIN` | 完整实现 | 绝对图案原点：以首个定义行的合成基点为锚（`absolute_pattern_origin()`）写入 `P − 合成基点`，变换后的行列/角度/比例全部参与；无定义行图案保留收窄的 `missing_field`；一条事务/一步撤销 |
| `HATCHTOBACK` | 完整实现 | 按 `SpaceId` 逐范围重排（模型空间、各图纸布局、各块定义）：先规划后写入，保持相对次序，i64 下溢按范围拒绝；一条事务/一步撤销 |
| `HELIX` | 部分实现 | 平面螺旋 `Polyline`；`height>0` 按 `helix.3d_not_implemented` 拒绝 |
| `HELP` | 部分实现 | 具名拒绝（`help.unsupported`）：帮助系统由宿主负责，未实现。 |
| `HIDE` | 部分实现 | 具名拒绝（`hide.unsupported: the renderer has no 3D hidden-line removal`）。 |
| `HIDEOBJECTS` | 部分实现 | 会话隐藏集；经共享可见性谓词影响拾取/渲染（FLAG_HIDDEN）；无数据库写/撤销；隐藏点标记 overlay 仍可能绘制（声明） |
| `HIDEPALETTES` | 已实现 | chrome 本地选择子：隐藏功能区+选项板+文件标签（同一 clean-screen 形态状态） |
| `HIGHLIGHTNEW` | 部分实现 | 会话令牌（默认 ON）；不渲染新功能高亮。 |
| `HLSETTINGS` | 部分实现 | 具名拒绝（`hlsettings.unsupported: this build has no hidden-line display settings model`）。 |
| `HYPERLINK` | 部分实现 | 具名拒绝（`hyperlink.unsupported: this build has no hyperlink storage model`）。 |
| `HYPERLINKOPTIONS` | 部分实现 | 具名拒绝（`hyperlinkoptions.unsupported`）：无超链接存储模型。 |
| `ID` | 已实现 | — |
| `IGESEXPORT` | 部分实现 | 具名拒绝（`igesexport.unsupported: IGES export is not implemented`）。 |
| `IGESIMPORT` | 部分实现 | 具名拒绝（`igesimport.unsupported: IGES import is not implemented`）。 |
| `IMAGE` | 部分实现 | 只读报告所有 IMAGE 实体（id/空间/file key/pixels/visible/clip/origin，`image.*` 诊断码）；Viewer-legal，不写库；无 External References 面板。 |
| `IMAGEADJUST` | 部分实现 | 真实：选中一个 IMAGE，`IMAGEADJUST <brightness> <contrast> <fade> [MONO|COLOR]` 或 `RESET`（各 0..=100，50/50/0 中性）；一条事务/一步撤销；渲染顺序 mono→contrast→brightness→fade-to-background（声明近似）。 |
| `IMAGEAPP` | 部分实现 | 具名拒绝（`imageapp.unsupported: no external image-editor association model`）。 |
| `IMAGEASYNCWAIT` | 部分实现 | 具名拒绝（`imageasyncwait.unsupported: no asynchronous image loading model`）。 |
| `IMAGEATTACH` | 完整实现 | 真实创建 `SemanticGeometry::Image`：`IMAGEATTACH <file> <x> <y> <w_px> <h_px> <units_per_pixel> [<rotation_deg>]`；逻辑 key 经 `image_resource_key` 规范化（拒绝绝对路径/`..`/URL）；`+Z` 平面、可选绕 `+Z` 逆时针旋转烘进 `u`/`v` 基（0° 逐字节不变）；目标是会话活动空间：模型空间走共享创建漏斗，图纸布局走该布局自身 draw-order 的实体写入路径（`imageattach.block_space`/`.unknown_layout`/`.invalid_rotation` 按名拒绝）；一条事务/一步撤销；宿主在提交后按 key 集变化重载纹理（大小写敏感文件系统用逐段不敏感回退），未解析 key 进入宿主图像报告。 |
| `IMAGECLIP` | 完整实现 | `IMAGECLIP <minx> <miny> <maxx> <maxy>` / `IMAGECLIP POLY <x1> <y1> …` / `IMAGECLIP OFF`：clip 存 `Vec<[f64;2]>`，世界坐标经 u/v 映射；**非凸环按耳切分块**，每块与图像矩形各自求交后作为凸片段绘制（面积精确、无重叠、凹口为空），凸边形输出逐字节不变；无法三角化的环按名拒绝（`image.clip_self_intersecting`/`.clip_arity`/`.clip_degenerate`/`.clip_unsupported`），绝不丢面积 |
| `IMAGEEDIT` | 部分实现 | 具名拒绝（`imageedit.unsupported: no external image-editor model`）。 |
| `IMAGEQUALITY` | 部分实现 | 具名拒绝（`imagequality.unsupported: no image display-quality model`）。 |
| `IMPORT` | 部分实现 | 具名拒绝（`import.unsupported: the generic IMPORT picker is not implemented`）。 |
| `IMPRINT` | 部分实现 | 具名拒绝（`imprint.unsupported: no 3D imprint model`）。 |
| `INPUTSEARCHOPTIONS` | 部分实现 | 具名拒绝（`inputsearchoptions.unsupported`）：输入搜索设置未建模。 |
| `INSERT` | 已实现 | — |
| `INSERTOBJ` | 部分实现 | 具名拒绝（`insertobj.unsupported: this build has no OLE object storage model`）。 |
| `INTERFERE` | 部分实现 | 当前选择 2–8 个整实体/网格的只读两两干涉报告（复用 `INTERFERENCECHECK` 的 AABB 证明、精确布尔求交/质量属性引擎、每命令 4 对预算与 `interference.*` 具名候选语义；无选 2–8 按 `interference.selection` 拒绝、非实体/非闭合/无精确 B-Rep 按名拒绝/候选）。默认只报告；会话工具参数 `interfereCreate`（`cad_set_tool_parameter` 标志，默认 false；无命令参数词表项、无 UI 控件）为 true 时每个正体积重叠对创建一个新的精确 `AcDb3dSolid`（新 id，layer/space/显示属性沿用该对第一个选中实体），全部新体一条事务/一步撤销；非重叠/接触/零体积不建实体，候选对不建实体。无 modeler/内核忙/网格等按 `interference.no_modeler`/`interference.kernel_busy`/`interference.mesh_not_supported` 候选报告；`-INTERFERE` 仍是具名拒绝。证据仅 Linux 契约（`cad-app` 合成模型器 + `cad-cli-tools` 真实 `solidcore` 重叠两盒体积/层/undo），GPU/像素/非 Linux **NOT VERIFIED**。 |
| `INTERSECT` | 完整实现 | 后台布尔（C2）：选中 ≥2 个平面或曲面 `AcDb3dSolid` 实体，worker 折叠后一条事务/一步撤销替换为一个实体；曲面操作数参与内核布尔（`nurbs.faces`；无 box / 无精确 pcurve 仍按名拒绝）；无模型器按 `unsupported-runtime: solid-modeler` 拒绝；操作数被编辑则 `Stale`（状态 `solid.boolean_stale`，图纸不变）；布尔运行期间图元创建按 `solid.boolean_busy` 拒绝；布尔结果在提交前校验为单个连通非空壳，多壳/空壳按 `solid.boolean_result_not_single_shell` 拒绝且不写库/不升修订/不退操作数。 |
| `ISODRAFT` | 部分实现 | 会话令牌 `isodraft`；不切换等轴测平面/光标，无视觉变化。 |
| `ISOLATEOBJECTS` | 部分实现 | 会话隐藏集：隐藏除当前选择外的模型空间对象；无数据库写/撤销 |
| `ISOPLANE` | 部分实现 | 循环会话令牌 LEFT→TOP→RIGHT；无等轴测光标/捕捉变化。 |
| `JOIN` | 完整实现 | 混合 LINE/ARC/多段线/SPLINE/椭圆弧精确焊接为有理 B 样条；SPLINE 源对象接受接触的 LINE/ARC/椭圆弧；**`JOIN CLOSE` 的混合 SPLINE 已实现**：`Spline` 新增 `closed` 标志（DXF 组 70 bit 1 往返；闭合样条按闭环出图/拾取），焊接后置位；链两端不重合按 `join.not_closed` 拒绝、空隙按 `join.not_contiguous` 拒绝，**不桥接**；已闭合对象作源按 `join.closed_object` 拒绝；一条事务/一步撤销 |
| `JPGOUT` | 部分实现 | 具名拒绝（`jpgout.unsupported: raster JPEG export is not implemented; use PLOT for vector SVG/PDF`）。 |
| `JULIAN` | 完整实现 | 只读：当前 UTC 时刻的儒略日（整数日 + 小数）；`JULIAN <YYYY-MM-DD>`（也接受 `YYYY/MM/DD`，可跟 `[T ]HH:MM[:SS]`）把日历时刻（UTC）转换为儒略日；非法/不存在的日期按 `julian.invalid_date` 拒绝，不 clamp。 |
| `JUSTIFYTEXT` | 部分实现 | `JUSTIFYTEXT <H> <V>`（H∈LEFT/CENTER/RIGHT，V∈BASELINE/BOTTOM/MIDDLE/TOP）；只改 `h_align`/`v_align`，位置不动；非文字目标逐条 `justifytext.not_text` 跳过；空选择拒绝；`TJUST` 为同一实现 |
| `LAYCUR` | 完整实现 | 预选择输入（不弹 Select objects）；把每个选中顶层对象（模型空间或任一图纸布局，含顶层 INSERT）移到当前层；嵌套块成员/块定义成员/子图元按名拒绝；当前层缺失/目标层锁定显式拒绝；一条事务/一步撤销 |
| `LAYDEL` | 完整实现 | 选择式（选中对象可是**模型空间或任一图纸布局**的顶层实体；块内成员/子元素按 `laydel.block_space` 拒绝）：删除选中对象所在层在**模型空间、每个图纸布局、每个块定义内**的全部实体（`cad-db` 单一 `entities` 表按 `layer` 过滤；块成员走 ERASE 同一删除路径，成员关系由显示状态还原），并剪除各图纸视口的该层 `layer_overrides` 键；当前层/`0` 层拒绝，锁定层的实体删除由数据库以 `layer.locked` 拒绝且不发布；实体补丁、布局补丁与层行一条事务/一步撤销，重做再次删除。会话层状态（`LAYERSTATE SAVE`）不重写，恢复悬空层仍按 `layerstate.dangling_layer` 拒绝。 |
| `LAYER` | 已实现 | chrome 本地选择子：打开图层面板 |
| `LAYERCLOSE` | 已实现 | chrome 本地选择子：关闭图层面板（面板关闭按钮走同一命令） |
| `LAYERP` | 完整实现 | 有界 **16** 步快照环（仅真实改动前压栈）：会话覆盖 + 层表属性（`off`/`frozen`/`locked`/colour/linetype/lineweight/transparency/plottable）的改动前状态；属性经 `LayerPatch` 一条事务/一步撤销恢复，纯覆盖步不写库、不升 revision；重命名/删除/新增层不恢复（与官方一致）；不持久化（会话级，与 AutoCAD 一致） |
| `LAYERPALETTE` | 部分实现 | 具名拒绝（`layerpalette.unsupported`）：无独立图层调色板，请用 `LAYER`。 |
| `LAYERPMODE` | 完整实现 | `ON\|OFF`；文档头设置（AutoCAD 亦存入图纸），`OFF` 时任何图层设置变更（覆盖或层表属性）都不推 `LAYERP` 快照；默认 ON、只有 OFF 写入 `document.json` → `variables.layer_pmode`（旧档逐字节不变）；一条 header-only revision、无撤销；裸命令报告当前值 |
| `LAYERSTATE` | 部分实现 | `LAYERSTATE SAVE\|RESTORE\|LIST\|DELETE <name>`；最多 32 个命名状态；RESTORE 的多行图层属性写入经 `LayerPatch` 一条事务/一步撤销；**快照表随 `.ymodel` 写入 `document.json` → `variables.layer_states`（opt-in，旧档解出空表，打开恢复）**；仍无 DWG 命名层状态表；`.las` 导入/导出已按 R60 接线（见 compatibility LAYERSTATE 行）；**2027-01-01**：新增 `cad_status.layerStates` 投影与管理器每行层数/恢复掩码摘要、上限提示（见上增补；不改变命令状态） |
| `LAYERSTATESAVE` | 部分实现 | `LAYERSTATESAVE <name>` / `?` 经同一 `LayerStateSave` 路由落到**同一**层状态存储（与 `LAYERSTATE SAVE`/`LIST` 相同的 32 上限、同名替换与空名语法拒绝；无库写/修订/历史）；裸命令仍报告缺少 New Layer State 对话框（`layerstatesave.needs_name`），`RESTORE`/`DELETE` 载荷按 `layerstatesave.option` 拒绝。仍缺：对话框本身与 DWG 命名层状态表（表已随本行所述 `.ymodel` 头部持久化，不是 DWG 表）。 |
| `LAYFRZ` | 完整实现 | 跨模型空间/图纸空间/块成员选择；bare 冻结绘图级 `frozen`，`LAYFRZ VP [idx,…]`（或 `VIEWPORTS`）写每视口 `layer_overrides`（Vpfreeze）；当前层在目标视口包含 `CVPORT` 时拒绝；一条事务/一步撤销；交互对话框属 ADR 全局范围。 |
| `LAYISO` | 已实现 | — |
| `LAYLCK` | 完整实现 | 跨模型空间/图纸空间/块成员选择（嵌套按有效层解析，含当前层）；只改 `locked`；一条事务/一步撤销；交互对话框属 ADR 全局范围。 |
| `LAYMCH` | 完整实现 | 选择式：第一个选中对象的图层为目标，其余顶层对象（模型空间/图纸布局，含顶层 INSERT）移入（一条事务/一步撤销）；空选择/<2 对象/嵌套块成员/块定义成员/子图元按名拒绝；无交互 Select objects |
| `LAYMCUR` | 完整实现 | 预选择输入（不弹 Select objects）；取第一个选中对象的层（模型/图纸空间、块定义成员或嵌套拾取的有效层）并用既有的锁定/冻结/关闭当前层拒绝；仅会话状态 |
| `LAYMRG` | 完整实现 | 选择式：选中对象的层合并到当前层（重写模型/图纸/块内实体 + 删除源层行 + 剪除各图纸视口该层 `layer_overrides` 键），实体补丁 + 布局补丁 + 层行一条事务/一步撤销，重做再次合并；当前层/`0` 层不能作源（与 AutoCAD 一致），**声明的偏离**：目标固定为当前层、无交互 source/target 提示，目标可以是 `0` 层（AutoCAD 是否拒绝未查证）；会话 `LAYERSTATE` 不重写，恢复悬空层仍按 `layerstate.dangling_layer` 拒绝 |
| `LAYOFF` | 已实现 | — |
| `LAYON` | 已实现 | — |
| `LAYOUT` | 完整实现 | `NEW`/`SET`/`DELETE`/`RENAME` 不变；`COPY <source> <new-name>` 在一个校验批次里复制布局行、其全部视口（clip 含旧 3 点形、`model_to_paper` 比例、`layer_overrides`）、图纸空间实体（新 id）与存储的页面设置（标 Authored）；`AcDbViewport` 帧实体随视口以新 id 克隆并重指（无别名，诊断 `layout.copy.viewport_frames`；2026-12-20 第九十四轮）；`TEMPLATE` 为解析期具名拒绝（本构建无跨图纸模板导入，绝不映射成 `COPY`） |
| `LAYOUTMERGE` | 已实现 | 把源布局的图纸空间实体移入目标并删除源布局（plot settings 级联），同一事务/一步撤销；同一布局拒绝 |
| `LAYOUTWIZARD` | 完整实现 | `LAYOUTWIZARD <name> [<paper> <width> <height>] [ARRANGE <Single|TwoVertical|TwoHorizontal|ThreeVertical|ThreeHorizontal|Four>] [PLOTDEVICE|PLOTSTYLE|TITLEBLOCK <name>]`：创建布局 + 应用 Authored 纸张 + 按该纸张生成等分格视口（复用 `VPORTS` 的 `grid_viewports_on_sheet`），布局行/视口/页面设置/链接 `AcDbViewport` 帧实体（第九十五轮同批）同一条事务/一步撤销；未知排列/未知键/重复键/缺值逐条具名拒绝且不写；打印设备、打印样式表与标题栏按请求逐条 `layoutwizard.*_not_implemented`（明说未应用），交互式向导提示属全局范围 |
| `LAYTHW` | 完整实现 | 无选择输入（载荷即拒绝）；解冻全部图层——绘图级 `frozen` 标志与**每个图纸布局、每个视口**的冻结覆盖（`PaperViewport.layer_overrides` 中值为 `true` 的项；显式 `false` 覆盖、视口裁剪/矩阵与 `frozen_in_new_viewport` 保留）一次清除；层补丁 + 布局补丁同一事务/一步撤销，重做再次清除 |
| `LAYTRANS` | 部分实现 | 具名拒绝（`laytrans.unsupported`）：图层转换标准未实现。 |
| `LAYULK` | 完整实现 | 跨模型空间/图纸空间/块成员选择（嵌套按有效层解析）；只改 `locked`；一条事务/一步撤销；交互对话框属 ADR 全局范围。 |
| `LAYUNISO` | 已实现 | — |
| `LAYVPI` | 完整实现 | 无索引时冻结所选图层于**除 `CVPORT` 当前视口之外的全部视口**（AutoCAD 语义），显式索引形式优先；当前视口是唯一视口时按 `layvpi.no_other_viewport` 拒绝而非「全视口冻结」；图层表写入一条事务/一步撤销 |
| `LAYWALK` | 完整实现 | 逗号分隔层名或层名通配过滤（`*`/`?`，与 `-LAYER ?` 同一规则、大小写不敏感）；保持命名/匹配层 + 当前层，其余走会话覆盖（同 LAYISO 原子路径）；未知名/空列表/零匹配过滤拒绝；对话框与逐对象 walk 属交互 chrome |
| `LEADER` | 部分实现 | 同一共享引线计划（创建一个 MULTILEADER）；typed `CONTENT MTEXT\|BLOCK <name>\|TOLERANCE` 四种内容（含空文本无内容，块/公差经 MLEADER 唯一创建路径与 DXF 往返）；一条事务/一步撤销。仍缺：注释 `Copy an object`（MULTILEADER 内容仅 text/none/block/tolerance，无法表达）与设置对话框/箭头块选择/样条-直线提示/注释比例（全局范围）。 |
| `LENGTHEN` | 完整实现 | `DE`/`PER`/`TOT` 从**靠近拾取点**的端点改长度；`DY` 拖一端；`LINE`/`ARC`/开放多段线/椭圆弧/开放样条；闭合对象拒绝。开放样条**缩短**是精确子曲线；**延长**按声明的**端点切线直尾**策略（沿单位端切线追加一个钳制节点段，`degree+1` 个共线等距控制点，尾长恰为增量；原曲线在其节点域上逐点不变），接缝只保证 C0/G1、曲率不延续；闭合/未钳制/切线退化/非正增量/结果非法逐条具名拒绝；一条事务/一步撤销 |
| `LIGHT` | 部分实现 | 具名拒绝（`light.unsupported: 3D light objects are not modeled`）。 |
| `LIGHTLIST` | 部分实现 | 具名拒绝（`lightlist.unsupported: 3D light objects are not modeled`）。 |
| `LIGHTLISTCLOSE` | 部分实现 | 具名拒绝（`lightlistclose.unsupported: 3D light objects are not modeled`）。 |
| `LIMITS` | 完整实现 | `LIMITS <minx> <miny> <maxx> <maxy>` 一次修订写两角；`SETVAR LIMMIN|LIMMAX` 保留另一角（缺角 `limits.other_corner_unset`，不编造）；导出回写两个头变量（半存状态 `export.note.limits_half_stored`）；`LIMITS ON|OFF`（LIMCHECK）具名拒绝（本构建无点钳制路径）；无撤销步（`limits.no_history`） |
| `LINE` | 已实现 | — |
| `LINETYPE` | 完整实现 | `LIST`/`SET <name>`；**`CREATE <name> <dash>,<gap>,… [DESCRIPTION <text>]`**（名称按共享命名语法、重复大小写不敏感 `linetype.exists`、`Continuous` 保留、图案按 DXF 组 49 元素校验：正=划、负=空、有限、至少一段可见划 `linetype.bad_pattern`）与 **`DELETE <name>`**（在用 `linetype.in_use` 报出引用者、`linetype.continuous_undeletable`）真写线型表，一条事务/一步撤销；导出写全部行、导入可重建，创建行有往返测试；`-LINETYPE` 同选择子/同解析器/同处理器；`DESCRIPTION` 带文本按 `linetype.description_not_modelled` 拒绝（行无描述列） |
| `LIST` | 已实现 | 读取当前选择；报告模型/图纸/块空间、图层、draw order、颜色/线型/线宽/透明度/线型比例/可见性、文字样式/标注样式/块名与几何摘要；厚度/拉伸方向属未建模的全局范围 |
| `LIVESECTION` | 部分实现 | 具名拒绝（`livesection.unsupported: this build has no section-object model`）。 |
| `LOAD` | 部分实现 | 具名拒绝（`load.unsupported: this build has no SHX shape-file loader`）。 |
| `LOFT` | 部分实现 | 具名拒绝（`loft.unsupported: 3D loft is not implemented`）。 |
| `LOGFILEOFF` | 部分实现 | 会话令牌置关（`logfileoff.toggled`）；无日志文件。 |
| `LOGFILEON` | 部分实现 | 会话令牌置开（`logfileon.toggled`）；无日志文件。 |
| `LSP` | 部分实现 | 具名拒绝（`lsp.unsupported: this build has no AutoLISP runtime or compiler`）。 |
| `LSPSURF` | 部分实现 | 具名拒绝（`lspsurf.unsupported: this build has no AutoLISP runtime or compiler`）。 |
| `LTSCALE` | 完整实现 | 一个正有限小数；写数据库 `$LTSCALE`（一次 revision，无撤销）；导出写 HEADER `9/$LTSCALE` + `40`，SAVE→OPEN 往返；不可表示的值声明为 `export.note.linetype_scale` 并保留 DXF 默认 1.0 |
| `LWEIGHT` | 部分实现 | 只读报告会话线宽显示令牌（默认 ON，`lweight.report`） | `cad-render-wgpu` **没有宽线光栅化**（`line_instanced.wgsl` 明确写着宽度只携带不绘制，非零线宽一律报 `render.lineweight_not_drawn`），因此 `LWDISPLAY` ON/OFF 无对象可切换；需要屏幕空间四边形扩展 + 宽度钳制的渲染器特性；LWEIGHT 对话框未实现 |
| `MAKELISPAPP` | 部分实现 | 具名拒绝（`makelispapp.unsupported: this build has no AutoLISP runtime or compiler`）。 |
| `MARKUP` | 部分实现 | 具名拒绝（`markup.unsupported: this build has no collaboration markup/trace model`）。 |
| `MARKUPASSIST` | 部分实现 | 具名拒绝（`markupassist.unsupported: this build has no collaboration markup/trace model`）。 |
| `MARKUPCLOSE` | 部分实现 | 具名拒绝（`markupclose.unsupported: this build has no collaboration markup/trace model`）。 |
| `MARKUPIMPORT` | 部分实现 | 具名拒绝（`markupimport.unsupported: this build has no collaboration markup/trace model`）。 |
| `MASSPROP` | 完整实现 | 闭合圆/整椭圆/闭合折线 + **闭合 SPLINE（采样）** + **HATCH 环嵌套净面积**；**二阶矩 `Ix/Iy/Ixy`（绕形心）、`J`、`kx/ky`，汇总另给主惯性矩 `I1/I2`、主轴 `axis1/axis2`、主角与坐标系**；圆/椭圆/折线（含 bulge 圆缺）/解析填充环为精确值，样条与导入被拉直的填充边为采样并标注 `exact=false`；**3D body（C3a，2026-11-17）**：精确 `Body3d{Solid, Exact}` 经注入模型器**同步**报体积/表面积/质心/`Ixx`/`Iyy`/`Izz`/`Iyz`/`Izx`/`Ixy`（density 1.0、请求相对精度 1e-6、**显示网格不参与**），稳定拒绝 `massprop.body_modeler_unavailable`/`body_not_liftable`（模型器拒绝该 B-Rep：曲面已可 lift，剩下的是无 `(u,v)` box / 无精确 pcurve / 多壳·空腔等结构性原因）/`body_kernel_failed`/`body_not_exact`/`body_not_solid`/`mixed_selection`；区域的体积/质量/密度/3D 惯性矩仍按名拒绝（`massprop.solid_unsupported`），`Add`/`Subtract`、`.mpr` 仍未建模；证据仅 Linux 契约/单元（body 含 `cad-cli-tools` 真实内核的 BOX/CYLINDER 用例），无 GPU/像素 |
| `MATBROWSERCLOSE` | 部分实现 | 具名拒绝（`matbrowserclose.unsupported: this build has no material/texture model`）。 |
| `MATBROWSEROPEN` | 部分实现 | 具名拒绝（`matbrowseropen.unsupported: this build has no material/texture model`）。 |
| `MATCHCELL` | 完整实现 | `MATCHCELL <src_r> <src_c> <dst_r> <dst_c> […]` 复制源单元格的**完整逐格格式**：文字高、文字样式（名/id/字体）、四条边框、**对齐（1–9）与文字旋转**、文字色/填充/单元格边距/数据格式三元组；**目标 cell 的 `state` 不复制**；文本、合并跨度与位置不动；目标格式锁/只读 `matchcell.format_locked`、无目标 `matchcell.no_targets`、无变化 `matchcell.unchanged`；一次重建/一条事务/一步撤销 |
| `MATCHPROP` | 已实现 | Basic 六项 + Settings 子集；Text 组复制文字样式与字体、Dimension 组复制标注样式、Hatch 组复制填充样式/图案/渐变；**不**复制字高、标注覆盖值与填充原点（与 AutoCAD 一致）；异类目标跳过该组并报告 |
| `MATEDITORCLOSE` | 部分实现 | 具名拒绝（`mateditorclose.unsupported: this build has no material/texture model`）。 |
| `MATEDITOROPEN` | 部分实现 | 具名拒绝（`mateditoropen.unsupported: this build has no material/texture model`）。 |
| `MATERIALASSIGN` | 部分实现 | 具名拒绝（`materialassign.unsupported: this build has no material/texture model`）。 |
| `MATERIALATTACH` | 部分实现 | 具名拒绝（`materialattach.unsupported: this build has no material/texture model`）。 |
| `MATERIALMAP` | 部分实现 | 具名拒绝（`materialmap.unsupported: this build has no material/texture model`）。 |
| `MATERIALS` | 部分实现 | 具名拒绝（`materials.unsupported: this build has no material/texture model`）。 |
| `MATERIALSCLOSE` | 部分实现 | 具名拒绝（`materialsclose.unsupported: this build has no material/texture model`）。 |
| `MEASUREGEOM` | 完整实现 | DISTANCE/ANGLE/AREA/POLYLINE 复用工具；RADIUS 完成弧长/扫掠角/弦长/圆面积；VOLUME 走单一体精确 MASSPROP body 路径（多体/非实体按名拒绝） |
| `MENU` | 部分实现 | 具名拒绝（`menu.unsupported`）：本构建无菜单文件模型，界面固定。 |
| `MESH` | 部分实现 | 具名拒绝（`mesh.unsupported: free-form mesh creation is not implemented`）。 |
| `MESHCAP` | 部分实现 | 具名拒绝（`meshcap.unsupported: mesh capping is not implemented`）。 |
| `MESHCOLLAPSE` | 部分实现 | 具名拒绝（`meshcollapse.unsupported: mesh collapse is not implemented`）。 |
| `MESHCREASE` | 部分实现 | 具名拒绝（`meshcrease.unsupported: mesh creasing is not implemented`）。 |
| `MESHEXTRUDE` | 部分实现 | 具名拒绝（`meshextrude.unsupported: mesh extrusion is not implemented`）。 |
| `MESHMERGE` | 部分实现 | 具名拒绝（`meshmerge.unsupported: mesh merge is not implemented`）。 |
| `MESHOPTIONS` | 部分实现 | 具名拒绝（`meshoptions.unsupported: no mesh tessellation options model`）。 |
| `MESHPRIMITIVEOPTIONS` | 部分实现 | 具名拒绝（`meshprimitiveoptions.unsupported: no mesh primitive options model`）。 |
| `MESHREFINE` | 部分实现 | 具名拒绝（`meshrefine.unsupported: mesh refinement is not implemented`）。 |
| `MESHSMOOTH` | 部分实现 | 具名拒绝（`meshsmooth.unsupported: mesh smoothing conversion is not implemented`）。 |
| `MESHSMOOTHLESS` | 部分实现 | 具名拒绝（`meshsmoothless.unsupported: no mesh smoothness level model`）。 |
| `MESHSMOOTHMORE` | 部分实现 | 具名拒绝（`meshsmoothmore.unsupported: no mesh smoothness level model`）。 |
| `MESHSPIN` | 部分实现 | 具名拒绝（`meshspin.unsupported: mesh edge spin is not implemented`）。 |
| `MESHSPLIT` | 部分实现 | 具名拒绝（`meshsplit.unsupported: mesh face split is not implemented`）。 |
| `MESHUNCREASE` | 部分实现 | 具名拒绝（`meshuncrease.unsupported: mesh uncreasing is not implemented`）。 |
| `MIGRATEMATERIALS` | 部分实现 | 具名拒绝（`migratematerials.unsupported: this build has no material/texture model`）。 |
| `MINSERT` | 已实现 | `MINSERT <block> <rows> <cols> <row_spacing> <col_spacing> <x> <y>`：矩形 INSERT 阵列，ARRAYRECT 单元规则 + INSERT `T(i)·T(-base)`，一条事务；独立副本（域无 MINSERT 实体，非关联） |
| `MIRROR` | 完整实现 | `MIRRTEXT=0` 可读镜像（位置镜像、文字保持可读）与 `MIRRTEXT=1` 真反射（文字/MTEXT 的字形镜像位、基线半转，标注测量文字同样置位）、`MIRROR ERASE YES/NO`、标注反射后重合成；文字镜像位随 `.ymodel`（minor 15）与 DXF/DWG 往返 | `Shape`/`Opaque`/`MULTILEADER`/块定义成员按名拒绝（无镜像表示）；块参照只反射放置 |
| `MIRROR3D` | 部分实现 | `MIRROR3D X\|Y\|Z`：关于世界坐标平面镜像复制当前选择并保留源对象（INSERT/体/弧/椭圆/标注/文字走既有 MIRROR 路径），一次事务/一步撤销；只支持三个世界平面，无三点自定义平面。 |
| `MKLTYPE` | 部分实现 | 具名拒绝（`mkltype.unsupported: this build has no .lin definition-file writer`）。 |
| `MKSHAPE` | 部分实现 | 具名拒绝（`mkshape.unsupported: this build has no SHX shape compiler`）。 |
| `MLEADER` | 完整实现 | 单簇/单线；旧 4 坐标创建 = 2 顶点，typed `PATH <count> …` 创建 = 2..=64 顶点（首点 arrow、末点 landing、中间 bends；`LINE` 折线 / `SPLINE` 真 NURBS 曲线（4 顶点三次 B-spline），`INVISIBLE` 不绘制；超界 `mleader.point_budget`、连续重合 `mleader.leader_degenerate`、非有限/离面拒绝零写入；旧 4 坐标输出逐字不变；`mleader.vertices` 报告实际顶点数，`mleader.spline_two_vertices` 仅 2 顶点样条保留）；**创建选项 `PATHTYPE LINE|SPLINE`（省略时按解析样式的路径，Standard 默认直线；显式选项写逐线 `170`+覆盖位 1）、`DOGLEG <len>`、`DOGLEGANGLE <deg>`、`ATTACH <1-3> <0-10>` 已实现**（落库到组 `40`/`11`/`179`/`173`/`171`/`174`，经唯一派生规则 `created_with_options`，DXF 往返）；狗腿/箭头/字高默认取 `Standard` 样式表 | 单簇/单线；旧 4 坐标 = 2 顶点输入，`PATH <count> …` = 2..=64 顶点输入（路径类型按 `PATHTYPE` 或样式）；**创建选项** `PATHTYPE LINE|SPLINE`/`DOGLEG`/`DOGLEGANGLE`/`ATTACH`/`STYLE <name>`/`TEXTANGLE HORIZONTAL|PARALLEL|OPTIMIZED`（`174` 实体覆盖 + `175` 样式继承，掩码 `0x2000`）**与无内容创建**（`172 = 0`）全部实现并 DXF 往返；默认值与旧写入器逐字节相同（`174/175 = 1`、掩码 0）| 单簇/单线；旧 4 坐标 2 点输入或 `PATH` 2..=64 点输入；创建选项 `DOGLEG`/`DOGLEGANGLE`/`ATTACH`/`STYLE <name>`/`TEXTANGLE HORIZONTAL|PARALLEL|OPTIMIZED`（实体 `174` + 样式 `175` + 掩码 `0x2000`）与**四种内容类型** `CONTENT MTEXT\|BLOCK <name>\|TOLERANCE`（含无内容，实体 `172`、样式 `170`）全部实现并 DXF 往返；块内容写真实 `BLOCK_RECORD` 且**按块基点摆放**（`T(loc)·R·S·T(−base)`，基点创建时从 `BlockMetadata` 解析并存入载荷，显示与导出都不再回读定义；无基点按 `mleader.block_metadata_missing` 拒绝）；公差框与 `TOLERANCE` 共用同一域规则；默认 MText/无内容的输出逐字节不变 | **声明的边界（非静默丢失）**：块属性（`330/177/44/302`）不应用/不绘制（导入具名原因，块属性属全局范围）；`CONTEXT_DATA 47/14/93` 无模型归属（写默认值，颜色归入「每实体一色」）；**供方**公差识别受限（acadrust 0.6.8 的实体读取器把 `172 = 3` 折成 none，源码若样式 `170` 非 Tolerance 仍读作文本，上游限制，具名）；`MLEADERALIGN`/`MLEADERCOLLECT`/`TEXTEDIT` 对非文本内容按名拒绝（其语义是字符串合并）；无交互 `Options` 子提示；`CONTENT_DATA 15` 与块基点的配对关系按 INSERT 一致的读法实现，**未**用供方非零基点块核对 |
| `MLEADERALIGN` | 部分实现 | `LEFT/RIGHT/CENTER [spacing]` 对齐多条 MULTILEADER 的文字 X 或等距纵排；`DISTRIBUTE [spacing]` 在首尾文字 X 之间等距分布（省略间距取现有最左/最右 X，给定间距则从最左文字 X 起按该间距逐名排布，Y 不变）；`COLUMN <count> <spacing>` 按列数与统一网格间距排成多列（**声明扩展**：2026 官方 MLEADERALIGN 选项为 Distribute / Make leader segments parallel / Specify spacing / Use current spacing，列排属于 MLEADERCOLLECT；本仓按文字 Y 从上到下、同 Y 按选择顺序稳定排序，锚点 `(min X, max Y)`，行主序填 `count` 列，X/Y 均按间距）；箭头锚定，其余顶点/根落点/文字整体平移（含 SPLINE 路径）；一条事务/一步撤销；已等距/列吻合按 `mleaderalign.unchanged` 空操作零写入；四种模式互斥、不可组合（`mleaderalign.argument`）；`mleaderalign.column_count` / `mleaderalign.spacing` 具名拒绝零写入；无交互式参考点拾取/选项子提示 |
| `MLEADERCOLLECT` | 完整实现 | 合并 ≥2 MULTILEADER 为一条（根/线拼接、文本以 `\P` 连接、根落点重定向）并删除源，一条事务/一步撤销；**样式/覆盖掩码/平面不一致的源现在接受**：逐线路径类型（`170`，覆盖字 `93` bit1）与箭头大小（`40`，bit16）按逐线覆盖保留，各根保留自身狗腿（`40`/`11`），无逐线组的字段（文本高 `41`、landing gap `145`、文字样式 `343`、实体缩放 `45`、使能位 `290/291`）与唯一的平面框（`110/111/112/297`）取自首条并逐项报告（`mleadercollect.style_adopted`/`.plane_adopted`）；带 `reserved` 源数据仍按名拒绝；DXF 往返测试覆盖 |
| `MLEADEREDIT` | 完整实现 | `ADD <x> <y>` / `REMOVE <index>`（可清空一个根，整条最后一条 `mleaderedit.last_line`）+ **`PATHTYPE <i> LINE|SPLINE|INVISIBLE`**（组 `170` + 覆盖字 `93` bit1；`SPLINE` 由当前顶点重建 NURBS 曲线显示，切回 `LINE` 保留顶点并回到折线，`INVISIBLE` 继续不绘制路径/箭头；>1024 顶点按 `mleaderedit.spline_budget`、全重合顶点/不足按 `mleaderedit.spline_degenerate`/`spline_vertices` 按名拒绝且零写入）、**`ARROWSIZE <i> <size>`**（组 `40` + bit16）、**`BYSTYLE <i> PATH|ARROW`**（清位并从样式重盖）；全部经唯一 MULTILEADER 写入器往返；一条事务/一步撤销，索引越界/不可用尺寸按名拒绝；多顶点线（创建 `PATH` 或导入）`ADD` 保留原折点、`PATHTYPE` 按全部当前顶点重建（4 顶点三次样条）、`REMOVE` 按 0-based 线索引；`ADD` 语义仍是追加一条**引线**（不是加点）；`ADDVERTEX <line> <index> <x> <y>` / `REMOVEVERTEX <line> <index>`（R61）逐顶点编辑单条线的 bends：插入 index 1..=len-1、只删内部顶点（arrow 与派生 dogleg_start 结构顶点按 `mleaderedit.vertex_endpoint` 拒绝；删除内部顶点重连邻点并把上一折点直连 dogleg_start，root landing/text 不动），顶点数 2..=1024（`mleaderedit.vertex_budget`）、非有限/离面/连续重合/索引按 `mleaderedit.vertex`/`.plane`/`.vertex_degenerate`/`.vertex_index` 拒绝零写入，LINE/SPLINE 按当前顶点经唯一 `MultiLeaderGeometry::new` 重建（SPLINE degree `min(3, n-1)`，与创建一致） |
| `MLEADERSTYLE` | 已实现 | `?`/`LIST`/`SET`/`NEW`/`RENAME`/`DELETE`/`MODIFY`；一条 mleader-style patch/一步撤销；`Standard` 不可删；新 MLEADER 解析当前样式；既有引线保留烘焙快照 |
| `MLEDIT` | 部分实现 | 两独立 LINE 的可表示子集：`MERGE/CLOSED/CROSS/TEE` 清理（把各自最近端点 trim/extend 到交点）、`OPEN` 在交点断开、`BREAK` 移除两条平行线之间的带；一条事务；导入的 `AcDbMline` 复合体按名拒绝；无 join/cap/fill/顶点模型（`mledit.residual`） |
| `MLINE` | 部分实现 | 2..=1024 点基线，每段每元素一条 `LINE`，拐点按**斜接（miter）**偏移对齐（默认 MLINE 接头）；180° 反向按 `mline.join_degenerate` 拒绝；无 cap/fill、无 `AcDbMline` 实体 |
| `MLSTYLE` | 部分实现 | 最多 16 个命名样式，喂 MLINE；名称/间距/当前样式随 `.ymodel` 写入 `variables.multiline_styles`（opt-in，打开恢复）；不写 DWG |
| `MOCORO` | 部分实现 | `MOVE`→`COPY`→`ROTATE`→`SCALE` 链式复用既有变换漏斗；写入前预校验全部数值；一条事务/一步撤销；无命令内 `Undo`/交互 gizmo（全局 `UNDO` 等价） |
| `MODEL` | 已实现 | payload-free 选择子，复用 SPACE MODEL 的校验 + 自动取景；Model 标签页走同一命令 |
| `MOVE` | 已实现 | — |
| `MOVEBAK` | 部分实现 | 具名拒绝（`movebak.unsupported: the backup-folder location is owned by the host filesystem`）。 |
| `MPEDIT` | 部分实现 | 批量 `CLOSE`/`OPEN`/`REVERSE` + **LINE/ARC→POLYLINE 精确转换**；`WIDTH <w>` 经共享 PEDIT 执行器对整批写统一宽度；`JOIN`/`FIT`/`SPLINE`/`DECURVE`/`UNDO` 委托 PEDIT；`LTYPE GEN` 经同一共享路径按名拒绝（无 `plinegen`）；异质批按 PEDIT 选择规则整批拒绝 |
| `MREDO` | 部分实现 | 重做 N 步（默认 1），每步一条历史移动；空栈拒绝；不足时 `mredo.partial` |
| `MSLIDE` | 部分实现 | 具名拒绝（`mslide.unsupported: this build has no slide (SLD) writer`）。 |
| `MSPACE` | 部分实现 | 会话切换到模型空间，复用现有 `MODEL` 路径（仅会话状态）；已在模型空间时为具名 no-op。 |
| `MSTRETCH` | 完整实现 | `MSTRETCH <base_x> <base_y> <delta_x> <delta_y> <x1> <y1> <x2> <y2> [<x1> <y1> <x2> <y2> …]` 与载荷一一对应（窗口是逻辑像素，base/delta 是世界点）；奇数 token 按 `mstretch.argument_odd` 拒绝（绝不截断半个窗口）；退化窗口/零位移由规划器在事务前拒绝；一个包络计划、一条事务/一步撤销 |
| `MTEDIT` | 部分实现 | `TEXTEDIT` 的别名（同一 `CommandId`/路径）；编辑当前单选的 Text/MText/MULTILEADER 字符串；无第二编辑路径 |
| `MTEXT` | 部分实现 | 两角宽度模型；无行距/分栏/背景填充；**2026-12-20 第九十五/九十六轮**：格式写回 UI 已接（`text-format-map.ts` raw/plain 源映射 + `text-format-dialog.ts` 选区模型；TextEditDialog 只读可选 Plain textarea，Bold/Italic/Underline/Overline/Strike/Color（ColorChooser：ACI/ByLayer/ByBlock/真彩）/Clear（仅清 6 个字符属性，保留字体/字高/段落）作用于真实选区；无选区/单行 TEXT/畸形/切 token 拒绝；对话框本地 Undo/Redo 100 步（内容+格式、IME 安全、不动图纸撤销）；Ribbon 仍 pending） |
| `MULTIPLE` | 完整实现 | 裸命令武装「下一次捕获命令」，`MULTIPLE <捕获命令>` 武装指定命令；每次成功确认后经唯一捕获确认漏斗重开同一捕获（`multiple.repeated`），`Esc`/`CANCEL` 停止（清除武装），重开失败 `multiple.repeat_failed`，512 次守卫 `multiple.repeat_limit`；裸命令首次确认后固定为该命令；一次性/测量命令无捕获可重开，按名 `multiple.not_repeatable` 拒绝且不武装；会话状态 only，无库写/修订/历史。 |
| `MVIEW` | 完整实现 | 矩形（2 点）与**多边形（≥3 点）视口创建**，两种形状都真实渲染（多边形裁剪对折线/圆锥曲线/网格/图像全支持）；导入的多边形视口边界经组 340 解析后同样渲染；退化/自交/非共面按名拒绝；同一次写入链接一个 `AcDbViewport` 帧实体（minor 63；几何编辑 `viewport.not_a_polyline`）；**第九十五轮（P1）**：`MVIEW LOCK\|UNLOCK [<index>]`、`HIDEPLOT ON\|OFF [<index>]`、`MVIEW POLY <x> <y> ...` 真实（目标 = 显式 0 基索引或 `CVPORT` 当前视口；一条事务/一步撤销；值不变 `mview.unchanged`；`ON/OFF`/`SHADEPLOT`/`FIT`/`RESTORE`/`LAyer`/`OBJECT` 按名拒绝 `mview.*_not_implemented`）；属性行 `viewport_locked`/`viewport_hide_plot` 可写（另两行只读 `viewport.read_only`）；`hide_plot`/图层 Plot 列走打印窄规则，`locked` 令 `VPSCALE`/`ALIGNSPACE`/`VPSYNC` 拒绝 |
| `MVSETUP` | 部分实现 | `MVSETUP <rows> <cols> <scale>` 在活动图纸布局建等分视口网格并设比例（第九十五轮同批为每个视口建链接 `AcDbViewport` 帧实体）；非 AutoCAD Standard 配置；无 Align/Create/Options/title-block 提示 |
| `NAVBAR` | 部分实现 | 真实设置写入 `NAVBAR [ON\|OFF]`（持久化导航栏可见性）；无 SteeringWheels/ShowMotion/3Dconnexion。 |
| `NAVSMOTION` | 部分实现 | 具名拒绝（`navsmotion.unsupported: this build has no 3D navigation/ViewCube model`）。 |
| `NAVSMOTIONCLOSE` | 部分实现 | 具名拒绝（`navsmotionclose.unsupported: this build has no 3D navigation/ViewCube model`）。 |
| `NAVSWHEEL` | 部分实现 | 具名拒绝（`navswheel.unsupported: this build has no 3D navigation/ViewCube model`）。 |
| `NAVVCUBE` | 部分实现 | 真实设置写入 `NAVVCUBE [ON\|OFF]`（按当前 2D/3D 视图类别切显示位）；`PROPERTIES` 具名拒绝；无罗盘/边角目标/动画。 |
| `NCOPY` | 部分实现 | 真实编辑：选中块参照成员按世界变换复制到模型空间；一条事务/一步撤销；无嵌套选择界面。 |
| `NETLOAD` | 部分实现 | 具名拒绝（`netload.unsupported: no .NET application loader model`）。 |
| `NEW` | 已实现 | — |
| `NEWSHEETSET` | 部分实现 | 具名拒绝（`newsheetset.unsupported: this build has no sheet-set model`）。 |
| `NEWSHOT` | 部分实现 | 具名拒绝（`newshot.unsupported: this build has no ShowMotion named-view/motion model`）。 |
| `NEWVIEW` | 完整实现 | typed `NEWVIEW <name>` 保存当前显示；`NEWVIEW WINDOW <name> <x1> <y1> <x2> <y2>` 按世界矩形取景并保存（复用 `ZOOM WINDOW` 的 `framing_rect`/`plan_camera`，不改当前相机）；两者都写入 `tables/views.json`，一条事务/一步撤销；无参数报告 `newview.needs_name`；窗口形式仅 2D 正交（`newview.window.requires_2d`）；Viewer 下写形式按 `PermissionDenied` 拒绝；无对话框/缩略图（全局范围） |
| `OBJECTSCALE` | 部分实现 | 具名拒绝（`objectscale.unsupported`）：本构建无注释性对象模型。 |
| `OFFSET` | 已实现 | `Through`/`Erase`/`Layer`/`Multiple`(单步)/固定距离；椭圆与椭圆弧→**样条**；`OFFSETGAPTYPE` Sharp/Fillet/Chamfer（含闭合环全部 wrap 角）；闭合环自交拒绝；开放折线远端自交未检查（AutoCAD 未文档化） |
| `OFFSETEDGE` | 部分实现 | 具名拒绝（`offsetedge.unsupported: no 3D face/edge offset model`）。 |
| `OLECONVERT` | 部分实现 | 具名拒绝（`oleconvert.unsupported: this build has no OLE object storage model`）。 |
| `OLELINKS` | 部分实现 | 具名拒绝（`olelinks.unsupported: this build has no OLE object storage model`）。 |
| `OLEOPEN` | 部分实现 | 具名拒绝（`oleopen.unsupported: this build has no OLE object storage model`）。 |
| `OLERESET` | 部分实现 | 具名拒绝（`olereset.unsupported: this build has no OLE object storage model`）。 |
| `OLESCALE` | 部分实现 | 具名拒绝（`olescale.unsupported: this build has no OLE object storage model`）。 |
| `OOPS` | 完整实现 | 恢复最近一次 ERASE 的**整批**实体，并覆盖 `BLOCK` 移出的整批行（定义保留成员，OOPS 放回独立副本）；恢复用新 id；重复执行是具名空操作 `oops.already_restored`（无事务/无撤销项），**撤销该恢复会让快照重新可用** | `WBLOCK` 在本构建无删除路径（声明）；`CUTCLIP/CUTBASE` 不记录快照 |
| `OPEN` | 已实现 | — |
| `OPENDWFMARKUP` | 部分实现 | 具名拒绝（`opendwfmarkup.unsupported: this build has no DWF markup model`）。 |
| `OPENFROMWEBMOBILE` | 部分实现 | 具名拒绝（`openfromwebmobile.unsupported: no Autodesk Account (web/mobile) file-exchange model`）。 |
| `OPENSHEETSET` | 部分实现 | 具名拒绝（`opensheetset.unsupported: no sheet-set (DST) model`）。 |
| `OPTIONS` | 已实现 | chrome 本地选择子：打开选项对话框 |
| `ORTHO` | 已实现 | — |
| `OSNAP` | 已实现 | — |
| `OVERKILL` | 已实现 | 容差（`0`=精确）、忽略 Color/Layer/Linetype/LTScale/Lineweight/Transparency、段优化与 `NOBREAK`、共线部分重叠/端到端合并、弧覆盖圆、重复段删除；保留最低 `(draw_order,id)`；一条事务/一步撤销 |
| `PAGESETUP` | 完整实现 | 裸命令只读报告每个布局的入库 `PLOTSETTINGS`；`PAGESETUP <layout> <paper> <width> <height> [<num>:<den>] [0|90|180|270]` 写入 Authored 记录，未知布局/空纸名/非正尺寸/非正比例在写前按名拒绝；一条事务/一步撤销；**命名页面设置库（2026-12-19）**：`PAGESETUP SAVE <name> <layout>`（捕获该布局生效页面设置，同名大小写不敏感替换）、`RENAME <old> <new>`、`DELETE <name>`；库行 `{name, paper, width, height, rotation, margins?, scale?, plot_type?, paper_units?}` 写入 `.ymodel` 头部 `variables.page_setups`（opt-in、容量 32、不升 minor、无撤销步），`cad_page_setups` 读取；**2026-12-19 第九十一轮补充**：Plot 对话框 Page setup 下拉（`<None>`+命名库条目；选择只载入字段、**不写盘**、不建名字→布局绑定）与 `Add...`（提交真实 `PAGESETUP SAVE <name> <layout>` 并重读）已真实接线，`PAGESETUP SAVE\|RENAME\|DELETE` 前端准入已接（带引号名规则）；**2026-12-20**：Page Setup Manager `Import...` 真实接线（`PSETUPIN LIST <path>` 载入源库 + 名称勾选 + `PSETUPIN FROM <path> <name>... [REDEFINE]`，冲突先让选 Redefine/Cancel；路径输入、无原生文件选择器/进度分包；跨文件仅源 `.ymodel`）；绘图仪/CTB/STB 属 ADR 全局范围。 |
| `PAN` | 已实现 | — |
| `PARAMETERS` | 完整实现 | chrome-local Parameters Manager 面板：列出用户参数，创建/重命名/删除、值/表达式编辑；一条事务/一步撤销；求解器驱动的二维约束参数未建模。 |
| `PARAMETERSCLOSE` | 完整实现 | 幂等关闭 Parameters Manager 面板；再次关闭仍成功。 |
| `PARTIALOAD` | 部分实现 | 具名拒绝（`partiaload.unsupported: no partial layer-index open/load model`）。 |
| `PARTIALOPEN` | 部分实现 | 具名拒绝（`partialopen.unsupported: no partial layer-index open/load model`）。 |
| `PASTEASHYPERLINK` | 部分实现 | 具名拒绝（`pasteashyperlink.unsupported: no hyperlink storage model`）。 |
| `PASTEBLOCK` | 部分实现 | 应用内剪贴板 → 自动命名块；不是 OS 剪贴板 |
| `PASTECLIP` | 部分实现 | 应用内剪贴板；不是 OS 剪贴板，不跨应用 |
| `PASTEORIG` | 部分实现 | 应用内剪贴板；不是 OS 剪贴板，不跨应用 |
| `PASTESPEC` | 部分实现 | 具名拒绝（`pastespec.unsupported: clipboard special-paste (OLE/format selection) is not modeled; use PASTECLIP or PASTEBLOCK`）。 |
| `PCEXTRACTCENTERLINE` | 部分实现 | 具名拒绝（`pcextractcenterline.unsupported: no point-cloud extraction model`）。 |
| `PCEXTRACTCORNER` | 部分实现 | 具名拒绝（`pcextractcorner.unsupported: no point-cloud extraction model`）。 |
| `PCEXTRACTEDGE` | 部分实现 | 具名拒绝（`pcextractedge.unsupported: no point-cloud extraction model`）。 |
| `PCEXTRACTSECTION` | 部分实现 | 具名拒绝（`pcextractsection.unsupported: no point-cloud extraction model`）。 |
| `PDFADJUST` | 部分实现 | 具名拒绝（`pdfadjust.unsupported: no PDF underlay adjustment model`）。 |
| `PDFATTACH` | 部分实现 | 具名拒绝（`pdfattach.unsupported: PDF underlays are not implemented`）。 |
| `PDFCLIP` | 部分实现 | 具名拒绝（`pdfclip.unsupported: no PDF underlay clip model`）。 |
| `PDFIMPORT` | 部分实现 | 具名拒绝（`pdfimport.unsupported: PDF geometry import is not implemented`）。 |
| `PDFLAYERS` | 部分实现 | 具名拒绝（`pdflayers.unsupported: no PDF underlay layer model`）。 |
| `PDFSHXTEXT` | 部分实现 | 具名拒绝（`pdfshxtext.unsupported: PDF SHX text conversion is not implemented`）。 |
|  `PEDIT` | 部分实现 | `Close`/`Open`/`Join`/`Fit`/`Spline`/`Decurve`/`Reverse`/`Undo` + LINE/ARC/SPLINE 转换；Edit vertex 子菜单（NEXT/PREVIOUS/INSERT/MOVE/STRAIGHTEN）；**`WIDTH <w>` 真实**：对多选多段线写统一宽度（0=细线）；`EDIT WIDTH <seg> <start> <end>` 只写可表示的单段 `start==end`（即统一宽度）；一条事务/一步撤销；逐段锥形宽度（DXF 40/41）与 `Ltype gen` 未建模，按名拒绝 |
| `PERFANALYZER` | 部分实现 | chrome 本地选择子：非模态性能面板，只读显示宿主 `cad_status.performance` 与文档/会话计数；缺失指标显示 N/A（不伪造 0），无命令录制/采样。 |
| `PERFANALYZERCLOSE` | 已实现 | chrome 本地选择子：关闭性能分析浮窗（幂等成功）。 |
| `PFACE` | 部分实现 | 具名拒绝（`pface.unsupported: no 3DFACE/mesh entity model`）。 |
| `PLAN` | 部分实现 | `PLAN`/`PLAN CURRENT|UCS` 显示活动 UCS 的 XY 平面，`PLAN WORLD` 显示世界 XY；世界朝向走既有 2D top/plan 路径，倾斜/旋转 UCS 用对齐 UCS 法向的 3D 透视相机并报告 `plan.perspective_fallback`（渲染器 3D 路径仅透视，不冒充正交像素）；会话/视图状态，不写库 |
| `PLANESURF` | 部分实现 | 具名拒绝（`planesurf.unsupported: no planar-surface entity model`）。 |
|  `PLINE` | 已实现 | `Geometry(Polyline)` 接受 bulge 弧段与 Close；**统一宽度**由 `polylineWidth` 工具参数或 `Geometry(Polyline)` 自带 `width` 写入（0=细线），表示层按 ±w/2 实心带宽绘制；逐段 start/end 锥形宽度未建模；交互逐顶点 Undo 未建模 |
| `PLOT` | 部分实现 | 仅矢量 SVG/PDF；无 CTB/STB、无批量多布局；第九十六轮：Plot Options 8 项只读固定真值/pending（对象线宽/透明度 true、plot styles/background false，其余 pending 带原因）、Printer/Plotter 只读（无 device、不伪造 PC3）、`PdfOptionsDialog`+`cad/pdf-options.ts` 9 项只读（2 固定/1 not applicable/6 pending）与 Plot 对话框入口；DWF/DWFx 明确拒绝；未改输出器/PC3/CTB/STB |
| `PLOTSTAMP` | 部分实现 | 具名拒绝（`plotstamp.unsupported`）：本构建无打印戳记模型。 |
| `PLOTSTYLE` | 部分实现 | 具名拒绝（`plotstyle.unsupported`）：命名打印样式未实现（无 CTB/STB 表）。 |
| `PLOTTERMANAGER` | 部分实现 | 具名拒绝（`plottermanager.unsupported`）：本构建无绘图仪配置模型。 |
| `PLT2DWG` | 部分实现 | 具名拒绝（`plt2dwg.unsupported: HPGL (PLT) import is not implemented`）。 |
| `PNGOUT` | 部分实现 | 具名拒绝（`pngout.unsupported: raster PNG export is not implemented; use PLOT for vector SVG/PDF`）。 |
| `POINT` | 已实现 | 单点 + **payload 多点 `Multiple`**（n 个 `AcDbPoint`，一条事务/一步撤销）；交互重复捕获（Exact(1)）未接线 |
| `POINTCLOUDATTACH` | 部分实现 | 真实后台附件：`POINTCLOUDATTACH <path> [<x> <y> <z>] [<scale>]`（`-POINTCLOUDATTACH` 同实现）；经宿主 named-file 桥读文件，原生载体后台线程解码（phase `decode`/`finalize`，`cad_status.pointCloudAttachProgress` 投影，终态 done/stale/cancelled/failed 状态行），按活动 UCS `WorkPlane` 的基点/旋转及可选 UCS 局部原点/缩放生成一个 `AcDbPointCloud` 并内嵌内容寻址 `pointcloud` 资源；创建走共享 create 漏斗一条事务/一步撤销。`dom-canvas`/无文件桥按 `unsupported-runtime: pointcloudattach` 拒绝；坏扩展名/无文档/Viewer 在宿主读取前按名拒绝；解码错误保留 `pointcloud.*` 标记。裁剪/样式/颜色映射/管理器/提取未实现（其余 `POINTCLOUD*` 仍具名拒绝）；仅 Linux Rust 契约/后台 worker 测试；真实 GUI/GPU/大文件性能/其它载体运行时 NOT VERIFIED。 |
| `POINTCLOUDCOLORMAP` | 部分实现 | 具名拒绝（`pointcloudcolormap.unsupported: no point-cloud attachment/crop/style model`）。 |
| `POINTCLOUDCROP` | 部分实现 | 具名拒绝（`pointcloudcrop.unsupported: no point-cloud attachment/crop/style model`）。 |
| `POINTCLOUDCROPSTATE` | 部分实现 | 具名拒绝（`pointcloudcropstate.unsupported: no point-cloud attachment/crop/style model`）。 |
| `POINTCLOUDMANAGER` | 部分实现 | 具名拒绝（`pointcloudmanager.unsupported: no point-cloud attachment/crop/style model`）。 |
| `POINTCLOUDMANAGERCLOSE` | 部分实现 | 具名拒绝（`pointcloudmanagerclose.unsupported: no point-cloud attachment/crop/style model`）。 |
| `POINTCLOUDSTYLIZE` | 部分实现 | 具名拒绝（`pointcloudstylize.unsupported: no point-cloud attachment/crop/style model`）。 |
| `POINTCLOUDUNCROP` | 部分实现 | 具名拒绝（`pointclouduncrop.unsupported: no point-cloud attachment/crop/style model`）。 |
| `POINTLIGHT` | 部分实现 | 具名拒绝（`pointlight.unsupported: no 3D light model`）。 |
| `POLYGON` | 已实现 | 默认内接 + 外切多词选择子；`Edge` 法与数字半径无输入通道；边数取会话 `POLYSIDES` |
| `POLYGON CIRCUMSCRIBED` | 已实现 | **本项目多词选择子**（不属于官方 981 条，不计入上方总计）：`POLYGON` 的 `Circumscribed about circle`（`C`）构造；第二点落在**内切（相切）圆**上，拾取方向为第一条边中点，`R = r / cos(π/n)`；共享会话 `POLYSIDES`；无 Edge/数字半径定向 |
| `POLYSOLID` | 部分实现 | 具名拒绝（`polysolid.unsupported: 3D solid primitives are not implemented`）。 |
| `PRESSPULL` | 部分实现 | 具名拒绝（`presspull.unsupported: no press/pull model`）。 |
| `PREVIEW` | 部分实现 | 具名拒绝（`preview.unsupported`）：本构建无打印预览窗口。 |
| `PROJECTGEOMETRY` | 部分实现 | 具名拒绝（`projectgeometry.unsupported: no 3D solid edge/geometry projection model`）。 |
| `PROPERTIES` | 已实现 | chrome 本地选择子：打开特性面板 |
| `PROPERTIESCLOSE` | 已实现 | chrome 本地选择子：关闭特性面板（面板关闭按钮走同一命令） |
| `PROPULATE` | 部分实现 | 具名拒绝（`propulate.unsupported`）：本构建无特性传播模型。 |
| `PSBSCALE` | 完整实现 | 同一 paper/model 因子作用于块参照与 **`MULTILEADER`/`TABLE` 文本**（标注文字高 + 宽度边界 + 样式快照高度，使蒙版/非蒙版读法不分歧；根/引线/箭头/平面与列宽/行高/合并/边框不动）；独立 `TEXT` 按 `psbscale.not_block` 拒绝；一条事务/一步撤销 |
| `PSETUPIN` | 部分实现 | 保留同一图纸布局复制（`PSETUPIN <source-layout> <target-layout>`，一步撤销；无源 `psetupin.no_source`）；跨文件导入（仅源 `.ymodel`）：`PSETUPIN LIST <path>` 只读源命名库，`PSETUPIN FROM <path> <name>... [REDEFINE]` 原子导入（`*` 选全部；同名冲突无 REDEFINE 为 `pagesetupimport.name_exists`，`REDEFINE` 替换；整批校验，只改头部 `variables.page_setups`，无撤销步、不升 minor）；宿主有界读取源 `.ymodel`（≤128MiB、路径 ≤4096B；取消/陈旧/busy/失败具名拒绝）。缺口：仅 `.ymodel`、无原生文件选择器、无进度分包/增量解码。 |
| `PSOUT` | 部分实现 | 具名拒绝（`psout.unsupported: PostScript output is not implemented; use PLOT for SVG/PDF`）。 |
| `PSPACE` | 完整实现 | 复用同一 `switch_space_command` 路径，不写库/不升修订/不入历史、不动 `CVPORT` 标记；无图纸布局 `pspace.no_layout`；**已在图纸空间时是 `pspace.noop`**（保留活动布局与相机，位级不变） |
| `PSTSCALE` | 完整实现 | 同一因子作用于 `TEXT`/`MTEXT`（高度 + MTEXT wrap 宽度）与 **`MULTILEADER`/`TABLE` 文本**（含样式快照高度）；块参照按 `pstscale.not_text` 拒绝；退化存储长度 `*.degenerate`、非法结果 `*.invalid_result`；一条事务/一步撤销 |
| `PTYPE` | 已实现 | `PTYPE <code> [size]` 委托既有 `PDMODE`/`PDSIZE` 头部写入（两次 header 写、无 header undo 补丁）；bare 为只读报告 |
| `PUBLISH` | 部分实现 | **PDF/DSD 子集（R62）**：`PUBLISH PDF <path.pdf> [layout...]`（指定顺序或全部非空纸面布局；Model 行排除、空布局跳过）与 `PUBLISH DSD <path.dsd> PDF <path.pdf>`（仅当前 `.dwg` 匹配、Setup 为空、按 DSD 顺序）经 `export_pdf_layouts`/`export_pdf_layouts_selected` + `plan_plot_for_record` 生成一个多页 PDF，经宿主 `write_named_file` 写盘；每页按该布局 PLOTSETTINGS 的纸/边距/旋转/比例；只读不改图（Viewer-legal）；≤64 页同步上限（`publish.page_budget`）；无文件系统 `unsupported-runtime: publish`；裸 `PUBLISH` 宿主只读报告 `publish.needs_payload`、chrome 打开 Publish Sheets。**R63 菜单接线**：布局标签右键菜单与汉堡菜单的 `Publish Selected Layouts...` 不再是 pending 行——打开同一 Publish Sheets 对话框并预选当前布局（标签右键=该标签；汉堡=活动纸面布局；Model 标签回退对话框默认全选），确认后走既有 `PUBLISH PDF <path> [layout...]`。仍缺 DWF/DWFx/BP3/多文档/图纸集/后台/日志/绘图仪与进度/取消。 |
| `PURGE` | 完整实现 | 清理未使用的**图层**（复用 `DELETELAYER` 引用拒绝）、**块/文字样式/线型**（新增 `delete_block`/`delete_style`/`delete_linetype` 与 `ensure_*` 在用判定，块成员同批删除；`block.in_use`/`style.in_use`/`linetype.in_use`/`style.standard_undeletable`/`linetype.continuous_undeletable` 逐对象具名拒绝）；块/样式/线型为一条批/一条事务/一步撤销 | 图层删除仍**有意不记历史**（`DELETELAYER` 既有行为）；仅导入才存在的未命名块行不作为候选（声明） |
| `PURGEAECDATA` | 部分实现 | 只读能力报告：本构建不导入/建模 AEC 对象，无 AEC 数据可清理（`purgeaecdata.no_aec_model`）；不写库。 |
| `PUSHTODOCSCLOSE` | 部分实现 | 具名拒绝（`pushtodocsclose.unsupported: no Autodesk Docs connector model`）。 |
| `PUSHTODOCSOPEN` | 部分实现 | 具名拒绝（`pushtodocsopen.unsupported: no Autodesk Docs connector model`）。 |
| `PYRAMID` | 完整实现 | 显式三点（正方形底面对角点/顶点）与 typed 正则 n 边形底（`PYRAMID [INSCRIBED\|CIRCUMSCRIBED] <sides> <cx> <cy> <radius> <height> [<top_radius>]`，复用 `POLYGON` 顶点数学）→ 同一 `AcDb3dSolid`（`Body3d{Solid,Exact}` + 显示网格/边线）；`ELEV` 决定底面 z；`top_radius` 截断经 seam 的 `PyramidNgonFrustum` 走出同一 authored 平面 B-rep（两环同一 `ngon_ring`，侧面梯形），`0`=顶点、等于底半径按 `pyramid.equal_radii`、越界/负/非有限按 `pyramid.top_radius` 写前拒绝；另有 `pyramid.sides`/`pyramid.radius`/`pyramid.invalid_point`/`pyramid.degenerate_extent` 与正方形底的 `pyramid.invalid_base`/`pyramid.base_not_coplanar`；一条事务/一步撤销。剩余 `Edge` 拾取与已有多边形作底属交互提示（ADR 全局范围）；布尔属其它命令。 |
| `QDIM` | 已实现 | `Continuous`/`Staggered`/`Baseline`/`Ordinate`/`Radius`/`Diameter` + `Datum Point`/`Edit`/`Settings`；Staggered 步长 = `DIMDLI`（声明）；Ordinate 基准默认 `(0,0,0)`；不支持项逐条 `qdim.skipped`；一条事务/一步撤销；角度不是 QDIM 模式 |
| `QLATTACH` | 部分实现 | 具名拒绝（`qlattach.unsupported`）：本构建无 QLEADER 注释附着模型。 |
| `QLATTACHSET` | 部分实现 | 具名拒绝（`qlattachset.unsupported`）：本构建无 QLEADER 注释附着模型。 |
| `QLDETACHSET` | 部分实现 | 具名拒绝（`qldetchset.unsupported`）：本构建无 QLEADER 注释附着模型。 |
| `QLEADER` | 部分实现 | 与 LEADER 同一实现：`CONTENT MTEXT\|BLOCK <name>\|TOLERANCE` 四种内容、`ARROW ON\|OFF`（逐线 `LEADER_LINE 40` + 覆盖位 16，DXF 往返）、`MAXPOINTS`（`2` 合法；`> 2` 按 `mleader.option_max_points`、`< 2` 按 `qleader.invalid_max_points` 拒绝且不写）；一条事务/一步撤销。仍缺：注释 `Copy an object`（MULTILEADER 无法表达）与设置对话框/箭头块选择/样条-直线提示/注释比例（全局范围）。 |
| `QNEW` | 部分实现 | 具名拒绝（`qnew.single_document`）：本构建只有一个文档；请用 NEW。 |
| `QQUIT` | 部分实现 | 具名拒绝（`qquit.unsupported`）：应用退出由宿主负责。 |
| `QSAVE` | 部分实现 | SAVE 别名：保存为原生 `.ymodel`（无损、可再次打开）；导出其它格式用 `EXPORT` |
| `QSELECT` | 部分实现 | `Equals`/`Not Equal`/`>`/`<`/`>=`/`<=`/通配符/`Select All`；整图（模型或活动图纸）或当前选择；`Include`/`Exclude`/`Append`；嵌套块成员按 `InstancePath` 参与（有效层/顶层空间/根块名）；100_000 候选预算；只读；**分类/自定义对象特性未建模**，属性集为基础子集 |
| `QTEXT` | 完整实现 | 会话令牌 `qtext` 真正到达派生批次：开启时每个文字图元替换为按其本应绘制几何 bbox 得到的闭合 `Lines` 矩形；无法推导范围的文字保留原绘制并报 `qtext.extent_unknown`（不编造宽度）；不写库/不入历史 |
| `QUICKCUI` | 部分实现 | 具名拒绝（`quickcui.unsupported: no CUI (menu-customization) model`）。 |
| `QUICKPROPERTIES` | 部分实现 | chrome 本地选择子：打开现有特性面板；紧凑布局像 PROPERTIES 一样拒绝。 |
| `QUIT` | 部分实现 | 具名拒绝（`quit.unsupported`）：应用退出由宿主负责。 |
| `RAY` | 部分实现 | 两点创建：显示/拾取几何为裁剪到模型包围盒（或默认 1000 盒）的有限线段，同时保存构造记录 `{base, 单位 direction, ray}`（`.ymodel` minor 132）；导出写回真实 DXF/DWG `RAY`；旧档无构造记录时写有限 `LINE` 并诊断 `export.ray_not_written` |
| `RECOVER` | 部分实现 | 只读：对当前文档逐实体跑 `validate_entity`（`recover.summary`/`recover.invalid_entity`）；文件级 DWG 修复/重新打开由宿主负责（`recover.file_level_not_modeled`）；不写库/不升修订/不入历史。 |
| `RECOVERALL` | 部分实现 | 只读：同一完整性扫描 + `recoverall.single_document`（本构建单文档，无多文档/外部参照批处理）；不写库。 |
| `RECTANG` | 已实现 | 两角→闭合四顶点 LWPOLYLINE；`payload_length` 守卫；`Fillet`/`Chamfer`/`Rotation`/`Area` 无输入通道（payload 仅两角），矩形可由 `PLINE` 表达 |
| `REDIR` | 部分实现 | 具名拒绝（`redir.unsupported: no xref/image path-redirection model`）。 |
| `REDIRMODE` | 部分实现 | 具名拒绝（`redirmode.unsupported: no xref/image path-redirection model`）。 |
| `REDO` | 已实现 | — |
| `REDRAW` | 部分实现 | 当前视口刷新（session generation）；不改相机、不写库、不进 `ZOOM PREVIOUS` |
| `REDRAWALL` | 部分实现 | 所有视口刷新；同 REDRAW 的只读边界 |
|  `REFCLOSE` | 完整实现 | 真实：`REFCLOSE SAVE|DISCARD`（裸命令 `refclose.needs_option`，交互式 Save/Discard 提示属全局范围）；SAVE 逆变换写回成员几何、图层、绘图次序与变更的渲染属性，新增宿主对象移入块、移出成员删除并从动态可见性描述符剪除其 id，克隆全部删除，一条事务/一步撤销；DISCARD 只删除克隆且块定义不变；无活动会话 `refedit.no_session`。外部参照编辑子系统未建模属构建级范围。 |
|  `REFEDIT` | 完整实现 | 真实：`REFEDIT`/`-REFEDIT` 仅接受一个直接可寻址的相似变换（均匀缩放 > 0 + 旋转 + 平移、非镜像）模型空间 INSERT，把可见块成员按 INSERT 变换克隆到模型空间（一条事务），源 INSERT 走会话隐藏；`REFSET ADD|REMOVE`（裸 = ADD）只改会话工作集；`REFCLOSE SAVE` 逆变换写回成员几何、**图层**（取克隆）与**绘图次序**（按克隆相对序在既有成员槽位上置换，未编辑成员不动）以及变更的渲染属性，新增宿主对象移入块、移出成员删除并把其 id 从动态可见性描述符剪除，一条事务/一步撤销；`DISCARD` 删除克隆、块定义不变。嵌套 INSERT 成员按引用保留（提取合成放置、写回合成逆变换），嵌套实例选择按 `refedit.nested` 拒绝；隐藏的动态可见性成员不提取、不改写且描述符保留。全局范围：参照淡显/锁定显示概念、交互拾取提示/对话框、外部参照编辑子系统（本构建无 xref 编辑会话）、会话状态不可撤销（撤销删光克隆会清理会话）；QSAVE 应用层拒绝（`refedit.save_blocked`）。 |
|  `REFSET` | 完整实现 | 真实：`REFSET ADD|REMOVE`（裸命令=ADD；无活动会话 `refedit.no_session`、空选择 `refedit.selection_empty`、嵌套实例 `refedit.nested`、自引用实例 `refedit.selection`）把当前选择加入/移出 in-place 块编辑工作集；会话状态，不写图/不升修订/不入历史；ADD 在 SAVE 时把宿主对象（同 id）**移入**块，REMOVE 在 SAVE 时删除原成员而模型空间副本保留；重复 ADD/REMOVE 是对应计数为 0 的空操作。交互拾取提示属全局范围。 |
| `REGEN` | 部分实现 | 推进当前视口 regeneration stamp，重建派生显示缓存；不写库 |
| `REGEN3` | 部分实现 | `REGEN` 的别名（同一 `CommandId`/路径），无第二套实现；不修复 3D 实体显示异常 |
| `REGENALL` | 部分实现 | 所有视口 regeneration；不写库 |
| `REGENAUTO` | 部分实现 | 会话令牌 `regenauto`；本构建无自动重生成开关，需显式 REGEN。 |
| `REGION` | 部分实现 | 具名拒绝（`region.unsupported`）：无面域几何模型。 |
| `REINIT` | 部分实现 | 具名拒绝（`reinit.unsupported`）：本构建无设备/数字化仪初始化模型。 |
| `RENAME` | 完整实现 | `RENAME <kind> <old> <new>`：`LAYER`/`STYLE`/`DIMSTYLE`/`MLEADERSTYLE`/`BLOCK`/`LINETYPE` 真实写；一条表补丁/一步撤销；`LINETYPE` 改名在 `cad-db` 的单次校验写入内把层属性与实体属性的线型引用一并级联到新名（一次 revision、一次 `ChangeSet`，撤销/重做对称）；`Continuous` 不可改名（`linetype.continuous_unrenameable`），未知/重复/非法/空名为稳定拒绝，改名为同名是 `rename.unchanged`（不升修订） |
| `RENDER` | 部分实现 | 具名拒绝（`render.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| `RENDERCROP` | 部分实现 | 具名拒绝（`rendercrop.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| `RENDERENVIRONMENT` | 部分实现 | 具名拒绝（`renderenvironment.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| `RENDERENVIRONMENTCLOSE` | 部分实现 | 具名拒绝（`renderenvironmentclose.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| `RENDEREXPOSURE` | 部分实现 | 具名拒绝（`renderexposure.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| `RENDEREXPOSURECLOSE` | 部分实现 | 具名拒绝（`renderexposureclose.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| `RENDERONLINE` | 部分实现 | 具名拒绝（`renderonline.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| `RENDERPRESETS` | 部分实现 | 具名拒绝（`renderpresets.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| `RENDERPRESETSCLOSE` | 部分实现 | 具名拒绝（`renderpresetsclose.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| `RENDERWIN` | 部分实现 | 具名拒绝（`renderwin.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| `RENDERWINDOW` | 部分实现 | 具名拒绝（`renderwindow.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| `RENDERWINDOWCLOSE` | 部分实现 | 具名拒绝（`renderwindowclose.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| `REPURLS` | 部分实现 | 具名拒绝（`repurls.unsupported: no hyperlink storage model`）。 |
| `RESETBLOCK` | 部分实现 | 具名拒绝（`resetblock.unsupported`）：本构建无动态块参数重置 API。 |
| `RESUME` | 部分实现 | 具名拒绝（`resume.unsupported: no script-file engine`）。 |
| `REVCLOUD` | 部分实现 | `REVCLOUD RECT|RECTANGULAR <x1,y1> <x2,y2> [ARC <n>]`、`POLY|POLYGONAL <x1,y1> ... [CLOSE] [ARC <n>]`、`FREEHAND <x1,y1> ... [CLOSE] [ARC <n>]` 直接用坐标构造且不读取选择；无坐标的 RECT/POLY/FREEHAND 与 `Object`/`Modify`/`Arc Length`/`Style` 保持原有选择派生路径；弧长按 payload → 会话 `REVCLOUDPROPERTIES` token → 5% 替代顺序；`Calligraphy` 未建模 |
| `REVCLOUDPROPERTIES` | 已实现 | `REVCLOUDPROPERTIES <arc-length>`（有限 > 0）写会话 token，`REVCLOUD` 真实消费并改变弧长；bare 为只读报告 |
| `REVERSE` | 部分实现 | 仅 LINE/LWPOLYLINE/SPLINE，当前选择为全部输入；无交互拾取提示，无螺旋/3D 变体 |
| `REVERT` | 部分实现 | 具名拒绝（`revert.unsupported`）：本构建无重新打开源文件的路径。 |
| `REVOLVE` | 部分实现 | 有界实现（2026-12-02）：选中一个闭合平面轮廓（LINE 闭环/闭合直线 LWPOLYLINE/CIRCLE，须平行 XY），绕世界 X/Y/Z 轴（过原点）按 `revolveAngle`（(0,360] 度）旋转成新的精确 `AcDb3dSolid`；轮廓保留、一条事务/一步撤销、入特征历史；内核 `sweep::revolve`，单位矩形绕 X 轴体积 16π。进程内 record sidecar 保留源 pcurve 以支持质量属性，但**不随 `.ymodel` 持久化**。无任意轴/扫掠/放样/孔；证据仅 Linux 真实内核 + CLI 命令，GPU/像素/非 Linux **NOT VERIFIED**。 |
| `REVSURF` | 部分实现 | 具名拒绝（`revsurf.unsupported: no 3D surface (NURBS) model`）。 |
| `RIBBON` | 已实现 | chrome 本地选择子：显示功能区（set，不 toggle）；不进入 `cad_command` |
| `RIBBONCLOSE` | 已实现 | chrome 本地选择子：隐藏功能区 |
| `ROTATE` | 已实现 | — |
| `ROTATE3D` | 部分实现 | `ROTATE3D X\|Y\|Z <deg>`：绕经过原点的世界轴旋转当前选择（payload 可带 API 基点），一次事务/一步撤销；类型化命令行无交互轴/基点拾取。 |
| `RPREF` | 部分实现 | 具名拒绝（`rpref.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| `RPREFCLOSE` | 部分实现 | 具名拒绝（`rprefclose.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| `RSCRIPT` | 部分实现 | 具名拒绝（`rscript.unsupported: no script-file engine`）。 |
| `RTEDIT` | 部分实现 | 具名拒绝（`rtedit.unsupported`）：远程文字未实现（无 RTEXT 模型）。 |
| `RTEXT` | 部分实现 | 具名拒绝（`rtext.unsupported`）：远程文字未实现（无 RTEXT 模型）。 |
| `RTUCS` | 部分实现 | 具名拒绝（`rtucs.unsupported: no dynamic UCS model`）。 |
| `RULESURF` | 部分实现 | 具名拒绝（`rulesurf.unsupported: no 3D surface (NURBS) model`）。 |
| `SAVE` | 部分实现 | **保存为原生 `.ymodel`**（无损、可再次打开，保留分片与导出报告）；导出其它格式用 `EXPORT`。DXF 导出（`EXPORT` 选 `.dxf`）仍逐条记录转换/丢弃，且**块参照与裁剪已可写出**：写 `BLOCK_RECORD`/`BLOCK`/`INSERT`（含嵌套、动态块的活动可见性、非均匀缩放）与 `ACAD_FILTER`/`SPATIAL_FILTER` 裁剪链 | 无法写成单条 `INSERT` 的参照（镜像/倾斜摆放、剪切、零或非有限缩放、非仿射、定义环、嵌套超限、xref、重名）在 DXF 导出中仍展开并逐条声明；inverted 裁剪与裁剪深度面无法写出；DWG 导出仍有损，vendor/AutoCAD **NOT VERIFIED** |
| `SAVEALL` | 部分实现 | 具名拒绝（`saveall.single_document`）：本构建只有一个文档；请用 SAVE。 |
| `SAVEAS` | 部分实现 | SAVE 别名：保存为原生 `.ymodel`（无损、可再次打开）；导出其它格式用 `EXPORT` |
| `SAVEIMG` | 部分实现 | 具名拒绝（`saveimg.unsupported: raster image export is host-owned; this command layer has no file handle (use PLOT PNG)`）。 |
| `SAVETOWEBMOBILE` | 部分实现 | 具名拒绝（`savetowebmobile.unsupported: no Autodesk Account (web/mobile) file-exchange model`）。 |
| `SCALE` | 已实现 | — |
| `SCALELISTEDIT` | 完整实现 | 真实 `ACAD_SCALELIST` 表：只读报告（行、活动 `CANNOSCALE`、首个图纸布局页面）+ `ADD`/`RENAME`/`DELETE` 写（各一条记录/一次修订，Viewer 拒绝写）；`RENAME` 级联 `CANNOSCALE` 与每个注释性覆盖；`DELETE` 按名字引用拒绝（`scalelistedit.in_use` 同时报两处计数，并明说视口/打印比例是变换而非名字引用）；导出回写 `ACAD_SCALELIST`（往返测试）；无撤销步（`scalelistedit.no_history`） |
| `SCALETEXT` | 已实现 | — |
| `SCRIPT` | 部分实现 | 具名拒绝（`script.unsupported: no script-file runner`）。 |
| `SCRIPTCALL` | 部分实现 | 具名拒绝（`scriptcall.unsupported: no script-file engine`）。 |
| `SECTION` | 部分实现 | 具名拒绝（`section.unsupported: no 3D section-plane model`）。 |
| `SECTIONPLANE` | 部分实现 | 一个文档级平面；`ON|OFF|TOGGLE|CLEAR|LIST|SET` 写 `tables/sections.json`（minor 32），模型空间真实裁剪网格/线/弧，简单闭合切面有 cap（带孔/非流形只画切边），图片几何裁剪并插值 UV，wipeout mask 不裁剪。 |
| `SECTIONPLANEJOG` | 部分实现 | 具名拒绝（`sectionplanejog.unsupported: no 3D section-plane model`）。 |
| `SECTIONPLANESETTINGS` | 部分实现 | 具名拒绝（`sectionplanesettings.unsupported: no 3D section-plane model`）。 |
| `SECTIONPLANETOBLOCK` | 部分实现 | 具名拒绝（`sectionplanetoblock.unsupported: no 3D section-plane model`）。 |
| `SECTIONSPINNERS` | 部分实现 | 具名拒绝（`sectionspinners.unsupported: no 3D section-plane model`）。 |
| `SECURITYOPTIONS` | 部分实现 | 具名拒绝（`securityoptions.unsupported: no security/executable-trust settings model`）。 |
| `SELECT` | 部分实现 | 以选择载荷设置会话选择；不是 AutoCAD 的交互式 SELECT |
| `SELECTCOUNT` | 完整实现 | 模型空间计数；图纸布局按 `selectcount.model_space_only` 具名拒绝，选择/revision/撤销均不变 |
| `SELECTSIMILAR` | 已实现 | 对象类型强制；默认**图层+类型**；Color/Linetype/Lineweight/Name/Object style 独立开关；透明**不**参与；`Name` 按**根块参照名**匹配展开成员；模型/图纸空间各自匹配；只读 |
| `SETBYLAYER` | 已实现 | 颜色/线型/线宽/透明度复位随层；Include blocks 递归块成员；锁定图层拒绝；材质/命名打印样式属未建模的全局范围（AutoCAD 的 SETBYLAYER 本就不含文字/标注/填充样式） |
| `SETVAR` | 完整实现 | 读/写闭集扩到 **64 个**（`MODELLED_SYSTEM_VARIABLES` 唯一列表；第 57 轮新增 `GRIDMODE/SNAPMODE/ORTHOMODE` 别名、`CLAYER`、`VIEWRES`、`POLYSIDES/FILLETRAD/CHAMFERA/CHAMFERB` 会话工具参数；原有 `PDMODE/PDSIZE/SNAPUNIT/LTSCALE/GRID/SNAP/ORTHO/TEXTSIZE/WIPEOUTFRAME/CVPORT/INSBASE/LIMMIN/LIMMAX` 与其它已建模会话令牌/偏好不变）；写全部复用各自命令（`CVPORT` 纯会话、不写库），另有三个只写主机外观设置；未知名 `setvar.unknown_variable`，**已建模但无值** `setvar.not_stored`（不编造默认值）；R59 新增 `DIMASSOC`（0/1/2，默认 2，根偏好 `dimAssoc` 持久化；0/1 创建不关联、2 允许创建时自动关联；非法值 `setvar.invalid_value`/`sysvdlg.invalid_value`）；R60 新增 `HPGAPTOL`（非负有限十进制、默认 0.0、根偏好 `hpgapTol` 持久化；0 不桥接，正值在 HATCH 创建时把 ≤ 容差的开放 LINE/ARC 端点用直线段桥接；非法值 `setvar.invalid_value`/`sysvdlg.invalid_value`；`MODELLED_SYSTEM_VARIABLES` 64） |
| `SHADEMODE` | 部分实现 | 具名拒绝（`shademode.unsupported: no 3D shaded display mode; VSCURRENT owns the 2D display token`）。 |
| `SHARE` | 部分实现 | 具名拒绝（`share.unsupported: no Autodesk cloud sharing/view model`）。 |
| `SHAREDVIEWS` | 部分实现 | 具名拒绝（`sharedviews.unsupported: no Autodesk cloud sharing/view model`）。 |
| `SHAREDVIEWSCLOSE` | 部分实现 | 具名拒绝（`sharedviewsclose.unsupported: no Autodesk cloud sharing/view model`）。 |
| `SHAREVIEW` | 部分实现 | 具名拒绝（`shareview.unsupported: no Autodesk cloud sharing/view model`）。 |
| `SHEETSET` | 部分实现 | 具名拒绝（`sheetset.unsupported: no sheet-set (DST) model`）。 |
| `SHEETSETHIDE` | 部分实现 | 具名拒绝（`sheetsethide.unsupported: no sheet-set (DST) model`）。 |
| `SHELL` | 部分实现 | 具名拒绝（`shell.unsupported: the host owns process spawning; this command layer has no OS shell`）。 |
| `SHOWPALETTES` | 已实现 | chrome 本地选择子：恢复功能区+选项板+文件标签 |
| `SHOWRENDERGALLERY` | 部分实现 | 具名拒绝（`showrendergallery.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| `SHOWURLS` | 部分实现 | 只读：本数据库不保留超链接/URL 数据（`showurls.not_retained`），不虚构 URL 行、不写库。 |
| `SIGVALIDATE` | 部分实现 | 具名拒绝（`sigvalidate.unsupported`）：无数字签名模型。 |
| `SKETCH` | 部分实现 | 仅 `CommandPayload::Points`：一条活动层开放 LWPOLYLINE；两点以上且有限；一条事务/一步撤销；交互式定时采样 NOT IMPLEMENTED |
| `SLICE` | 部分实现 | 选中恰一个精确闭合实体，用 3 个平面点（`CommandPayload::Points([p1,p2,p3])`，交互 `draw.slice` 三次拾取）定义的平面切成两块：半空间大盒（局部 +Z=平面法向，`Transform` 旋转平移）+ 精确布尔 `Intersect` 得两侧，`value`/质量属性保证两侧均为正体积（平面不相交/相切/切不出正体积按 `slice.plane_no_intersection` 零写入拒绝）；退化/共线点按 `slice.plane_degenerate` 拒绝；两半新 id、layer/space/显示属性沿用源实体并替换源实体，一条事务/一步撤销/redo。非实体按 `slice.not_body`、非闭合按 `slice.not_closed`、无精确 B-Rep 按 `slice.no_exact`、无 modeler 按 `unsupported-runtime: solid-modeler`、内核忙按 `slice.kernel_busy` 具名拒绝。交互 `draw.slice` 默认仍为三次点选（`DrawIntent::Slice`/`CommandPayload::Points` 逐字不变）；在第一个平面点之前输入 `XY`/`YZ`/`ZX`（过一点的世界轴平行平面，该点沿法向轴的坐标即 offset）、`Zaxis`（基点 + 法向轴上一点）、`View`（过一点且平行于当前视口视平面，法向取相机前向）可切换切割平面，`3points` 切回默认；选项经既有 `cad_tool_option` 键入（不新增 `ARGUMENT_COMMANDS`/`ToolParameter`），捕获点数 3/1/2/1，`DrawIntent::SlicePlane` 在宿主规范化为同一三点点集后复用上述切分/拒绝/事务/undo 路径；首点之后再选项/非 SLICE 捕获按 `slice.option`、Zaxis 基点与轴点重合按 `slice.plane_degenerate`、无可用视向按 `slice.view_unavailable` 具名拒绝；**第 61 轮**：`Object` 经实体拾取步选一个整实体平面 2D 对象（`CIRCLE`/`ARC`/`ELLIPSE`/顶点全部共面且不共线的 `POLYLINE`；`LINE` 单线/顶点不足或共线/非共面/其它几何/带子元素按 `slice.object_no_plane`/`slice.object_not_coplanar`/`slice.object_unsupported`/`slice.object_degenerate`/`slice.object_selection` 拒绝），`Surface` 拾取精确 `Body3d` 的平面 B-rep 面子元素（`brep:face:<shell>/<face>`，`BrepSurface::Plane`，原点/外法向按 `BrepPlacement` 映射并按 `face.reversed` 取反；整实体无面按 `slice.surface_no_face`、非 `brep:face:` 键/非实体/缺 shell 或 face 按 `slice.surface_not_face`、畸形键按 `slice.surface_invalid_key`、无精确 B-Rep 按 `slice.surface_no_exact`、非平面面按 `slice.surface_not_planar`、退化法向按 `slice.surface_degenerate` 拒绝），pick 引用跨文档/块成员/缺失按 `slice.pick_foreign_document`/`slice.pick_not_addressable`/`slice.pick_missing`；两者捕获计划为 1 个实体拾取（`DrawIntent::SlicePick { plane, pick }`），宿主在 pick 与 confirm 各解析一次为 `(origin, normal)` 再经 `slice_plane_pick_points` 规范化为与 `XY`/`Zaxis` 相同的三点 `Points`，复用同一半空间+`Intersect` 切分/属性/一层事务/undo/redo；`slice.option_unsupported` 不再由 `Object`/`Surface` 产生；`cad_status.tool.slicePlane` 扩展到 `object`/`surface`；前端 `tool-input.ts` 已有 `O`/`S` 关键字，新增分步提示键 `tool.prompt.slice.pick_object`/`pick_surface`（i18n 11545→11547，44 个 UI 计数断言同步）；证据为 `cad-app` 合成模型器契约，真实 `solidcore` 面平面切分 NOT RUN。证据仅 Linux 契约（`cad-app` 合成模型器 + `cad-cli-tools` 真实 `solidcore` 盒沿中面切两半体积和/层/undo/redo），GPU/像素/非 Linux **NOT VERIFIED**。 |
| `SNAP` | 已实现 | — |
| `SOLDRAW` | 部分实现 | 具名拒绝（`soldraw.unsupported: no 3D solid-to-2D drawing view model`）。 |
| `SOLID` | 完整实现 | 3-4 个 `x,y` 点 → 两三角 `Mesh`（`AcDbSolid`），一条事务/一步撤销；**创建与导入的 SOLID 都导出真 `SOLID` 记录**（`0/SOLID` + `100/AcDbTrace`，10/11/12/13，边界序与存储序末两位互换，三角重复 13），`TRACE` 单独写 `0/TRACE`（类溯源经 `Solid::is_trace` 保留，DXF 与 DWG 两条路径都有往返测试） | 声明式边界（不静默）：角点不在 `+Z` 共面（3D 旋转块内）、带逐点颜色、异三角化 → 保留 polyface 并在报告里注明想要的类；厚度/挤出无模型（导入侧已标 Partial） |
| `SOLIDEDIT` | 部分实现 | 具名拒绝（`solidedit.unsupported: no 3D solid-history/brep model`）。 |
| `SOLPROF` | 部分实现 | 具名拒绝（`solprof.unsupported: no 3D solid-to-2D drawing view model`）。 |
| `SOLVIEW` | 部分实现 | 具名拒绝（`solview.unsupported: no 3D solid-to-2D drawing view model`）。 |
| `SPACETRANS` | 已实现 | `SPACETRANS <distance>` 用活动视口 `model_to_paper` 因子做模型↔图纸换算并报告方向/因子；模型空间/无视口按名拒绝 |
| `SPELL` | 部分实现 | 具名拒绝（`spell.unsupported`）：无拼写检查词典/模型。 |
| `SPHERE` | 完整实现 | 显式两点 + typed Diameter/2P（2P 保留自身 z）→ `AcDb3dSolid`；一条事务/一步撤销；交互提示属 ADR 全局范围。 |
| `SPLINE` | 已实现 | fit 点法 + **CV 法**（degree 2/3，显式或简写 knots/weights）；`Close`/`Tangency`/`Knots` 参数化/`Object` 未建模 |
| `SPLINEDIT` | 部分实现 | typed 有界 NURBS 编辑：当前选择恰为一个可直接寻址的模型空间 `SPLINE`（纸面/块成员/子元素/多选/非 SPLINE 按名拒绝）；支持 `MOVE <index> <x> <y> [<z>]`（移动控制点，闭合样条的端点控制点按 `closed_endpoint` 拒绝）、`ADD <index> [<x> <y> [<z>]]`（Boehm 精确节点插入，曲线不变；给坐标时放入新控制点，形状随之改变）、`DELETE <index>`（移除控制点及其配对节点 `index+degree+1`，剩余点数 < degree+1 按 `too_few_control_points` 拒绝，闭合样条须先 `OPEN`）、`CLOSE`（末控制点移到首控制点并置 `closed`，需 clamped 且未闭合，否则 `already_closed`/`not_clamped`）、`OPEN`（clamped 且端点重合时删去末重复控制点与末节点以裁掉闭合跨；仅标志闭合时清标志；需 clamped 且已闭合）、`REVERSE`（反转控制点/权重/节点 `k'=k_min+k_max−k`，同一曲线反向）、`WEIGHT <index> <w>`（w 有限且 > 0；权重全 1 简写写为显式）、`ELEVATE [<new_degree>]`（精确 NURBS 升阶：clamped 样条按 Bézier 分段提取 → 齐次精确 Bézier 升阶 → 精确逆节点插入还原最小重数；无参=当前阶数+1，给出目标阶数须在 2..=8 且大于当前阶数；内部节点重数 += t、端部重数 = 新阶+1（满断裂保持 degree+1）、控制点数 = n + t·(distinct_knots−1)；权重同步升阶、全 1 简写保持空、闭合样条标志与重合端点保持、曲线逐点一致（评估容差 1e-9，测试夹具实测 < 1e-14）、z 不压平；非增目标 `splinedit.degree`、目标超 8 阶 `splinedit.max_degree`、非 clamped/退化域 `splinedit.not_clamped`、内部节点重数 > degree+1 或坏定义 `splinedit.invalid_definition`、升阶后控制点 > 1024 `splinedit.point_budget`，均零写入）。每条成功编辑一条事务/一步撤销/对称 redo，保持实体 id/layer/space/draw_order；拒绝或空操作零写入。裸 `SPLINEDIT` 按 `splinedit.argument` 拒绝（无交互提示）；`FIT`（fit data 编辑）仍为 `splinedit.unsupported`。 |
| `SPOTLIGHT` | 部分实现 | 具名拒绝（`spotlight.unsupported: no 3D light model`）。 |
| `SSX` | 部分实现 | Express **筛选表构建器**（不是 SELECTSIMILAR）：`BLOCK`/`COLOR`/`ENTITY`/`LAYER`/`LTYPE`/`STYLE`/`FLAG`/`PICK`/`CLEAR`，单值覆盖/移除；`FLAG` 是 DXF 组 66 attributes-follow（带属性值的 INSERT，含 `Compound` 递归，模板 seed 读取同一谓词）；模板来自当前选择；仅当前空间；替换选择；只读 | `THICKNESS`/`VECTOR` 仍未建模（实体厚度/挤出矢量）⇒ `ssx.thickness_not_modelled`/`ssx.vector_not_modelled` 具名拒绝；无 Previous 选择集，映射为替换当前选择 |
| `STANDARDS` | 部分实现 | 具名拒绝（`standards.unsupported: no CAD standards (DWS) model`）。 |
| `STATUS` | 完整实现 | base/limits 现在报告真实存储值（`status.limits_base`）或按名声明缺值（`status.not_stored`）；创建/编辑时间与内存仍 `status.not_tracked` |
| `STLOUT` | 部分实现 | 具名拒绝（`stlout.unsupported: STL export is not implemented`）。 |
| `STRETCH` | 完整实现 | 交叉矩形、交叉多边形（连续点击、`CONFIRM` 或点回首顶点闭合）与**自由手绘 lasso**（一次拖拽采样、释放闭合并用既有 transient CROSSING 预览）都经工具捕获进入同一条 `StretchPolygon` → `polygon_window` 规划（`stretchWindow` 参数 0/1/2，默认 0）；even-odd 包含、部分包围逐顶点、完全包围整移；圆按圆心、块/文字按插入点；**IMAGE/MASK/TABLE 移动型分类**；环顶点数<3/非有限/零面积/未闭合按名拒绝，取消不写；`MULTILEADER` 整命令拒绝；一条事务/一步撤销；**HATCH 部分拉伸**：非关联 HATCH 折线/直线边环按窗内顶点、整圆按圆心（否则 `hatch_circle_center_outside`）、非 LINE 解析边 `hatch_unsupported`、重建失败 `hatch_rebuild_failed`、关联 HATCH 由 R56 源重建（源未变 `hatch_associated`）、全包围仍整移 |
| `STYLE` | 已实现 | `NEW <name> [<base>]`/`RENAME <old> <new>`/`DELETE <name>`/`SET <name> <FONT/KEYS/ADDKEY/REMOVEKEY> <value>`/`?`；一条 style-table patch/一步撤销；域 `Style` 只有 name/resource_keys，故只可写这两类字段；无“当前文字样式”会话变量 |
| `STYLESMANAGER` | 部分实现 | 具名拒绝（`stylesmanager.unsupported`）：本构建无 CTB/STB 打印样式模型。 |
| `SUBTRACT` | 完整实现 | 后台布尔（C2）：选中 ≥2 个平面或曲面 `AcDb3dSolid` 实体，worker 折叠后一条事务/一步撤销替换为一个实体；曲面操作数参与内核布尔（`nurbs.faces`；无 box / 无精确 pcurve 仍按名拒绝）；无模型器按 `unsupported-runtime: solid-modeler` 拒绝；操作数被编辑则 `Stale`（状态 `solid.boolean_stale`，图纸不变）；布尔运行期间图元创建按 `solid.boolean_busy` 拒绝；布尔结果在提交前校验为单个连通非空壳，多壳/空壳按 `solid.boolean_result_not_single_shell` 拒绝且不写库/不升修订/不退操作数。（第一个实体减其余）。 |
| `SUNPROPERTIES` | 部分实现 | 具名拒绝（`sunproperties.unsupported: no sun/sky lighting model`）。 |
| `SUNPROPERTIESCLOSE` | 部分实现 | 具名拒绝（`sunpropertiesclose.unsupported: no sun/sky lighting model`）。 |
| `SUPERHATCH` | 部分实现 | 具名拒绝（`superhatch.unsupported`）：基于图像/块的超级填充未实现。 |
| `SURFBLEND` | 部分实现 | 具名拒绝（`surfblend.unsupported: surface blending is not implemented`）。 |
| `SURFEXTEND` | 部分实现 | 具名拒绝（`surfextend.unsupported: surface extension is not implemented`）。 |
| `SURFEXTRACTCURVE` | 部分实现 | 具名拒绝（`surfextractcurve.unsupported: surface curve extraction is not implemented`）。 |
| `SURFFILLET` | 部分实现 | 具名拒绝（`surffillet.unsupported: surface filleting is not implemented`）。 |
| `SURFNETWORK` | 部分实现 | 具名拒绝（`surfnetwork.unsupported: surface network creation is not implemented`）。 |
| `SURFOFFSET` | 部分实现 | 具名拒绝（`surfoffset.unsupported: surface offset is not implemented`）。 |
| `SURFPATCH` | 部分实现 | 具名拒绝（`surfpatch.unsupported: surface patching is not implemented`）。 |
| `SURFSCULPT` | 部分实现 | 具名拒绝（`surfsculpt.unsupported: surface sculpting is not implemented`）。 |
| `SURFTRIM` | 部分实现 | 具名拒绝（`surftrim.unsupported: surface trimming is not implemented`）。 |
| `SURFUNTRIM` | 部分实现 | 具名拒绝（`surfuntrim.unsupported: surface untrimming is not implemented`）。 |
| `SWEEP` | 部分实现 | 具名拒绝（`sweep.unsupported: 3D sweep is not implemented`）。 |
| `SYSVARMONITOR` | 部分实现 | `ADD/REMOVE <name>`、`LIST [<name>]`、bare=LIST；会话监视集 + 查询时快照变化检测；无后台通知、不持久化；仅 SETVAR 闭集变量（63 个，随 `MODELLED_SYSTEM_VARIABLES` 扩展） |
| `SYSVDLG` | 完整实现 | 裸命令报告所有已建模变量；`SYSVDLG <name>` 读取单值、`<name> <value>` 编辑、`SAVE|RESTORE <file.json>` 保存/恢复版本化 `yacr.sysvar` 文件（宿主 named-file 桥；不是 `.svf`）；未建模变量按名字拒绝，文件未知变量/重复名/非法值在写入前整体拒绝，多条 header 值一条 revision；已建模变量闭集 62（含 `DYNPIVIS`/`DYNPICOORDS`/`DYNPIFORMAT`/`DYNDIGRIP`/`DYNDIVIS`/`DYNTOOLTIPS`/`DYNINFOTIPS` 七个持久动态输入偏好，写经宿主设置路径，不改文档；第 57 轮新增 9 个别名/会话变量，单值编辑与 SAVE/RESTORE 同步覆盖）；无对话框（全局范围） |
| `SYSWINDOWS` | 部分实现 | 具名拒绝（`syswindows.unsupported`）：应用窗口布局由宿主负责。 |
| `TABLE` | 部分实现 | 创建 `TABLE <rows> <cols> <col_width> <row_height> <x> <y>`（Standard、+X/+Z，一条事务/一步撤销）；导入模型可 MOVE/ROTATE/SCALE、拾取/显示、FIND 逐格、真实 DXF 导出；逐格对齐/旋转/文字色/填充、逐边边框颜色与线宽、逐格边距、逐边双线间距、单元格数据格式（`format`：data_type/unit_type/format_string）与状态位（`state`：内容/格式锁、只读、关联，minor 65）都能存储、导出并可由 `TABLEDIT FORMAT`/`BORDERCOLOR`/`LINEWEIGHT`/`TABLESTYLE [ROW k]`/`MATCHCELL` 编辑；`cad_status.tableCell.state` 投影真实状态；**行/列增删（2026-12-20）**：`TABLEDIT INSERTROW ABOVE\|BELOW`、`DELETEROW`、`INSERTCOL LEFT\|RIGHT`、`DELETECOL` 真实（锚定当前 `tableCell`，经 `table_entity::ops` 重建 `TableGeometry`，保留 text/style/font/alignment/rotation/borders/colors/合并/边距/宽高，一条事务/一步撤销；无 cell `tabledit.no_cell`，越界/最后行列/空表/ragged/too_large 具名拒绝）；contextual-table 6 项在有 cell 时真实、无 cell 仍 pending；未设置时几何/显示不变；DXF 侧（acadrust 0.6.9）会额外写一个裸 `TABLECONTENT` 镜像。**按名拒绝**：逐边框线型（LTYPE 句柄/实体写入器不发/`expand.rs` 覆盖片段线型）、`TABLEDIT FORMAT BORDER <单边>`（FORMAT 无逐边作用域）。**仍未做**：边框线宽渲染器只画 1px、锁定状态的显示渲染、块单元格/`FIELD` 内容、表样式 `annotative`、逐行边距（该写器无组）、数据格式/样式对话框、per-table direction/format 写回；互操作注意：边距/间距挂在经扩展字典链接的 `TABLECONTENT` 对象上（名称/描述同时在实体记录上），忽略它的读者只看到旧网格 |
| `TABLEDIT` | 完整实现 | 文本编辑不变：`TABLEDIT <row> <col> [text]`（1-based 地址）+ `MERGE <row> <col> <height> <width>`、`UNMERGE <row> <col>`、`STYLE <name>`、`FORMAT <row> <col> [ALIGN <TL\|TC\|TR\|ML\|MC\|MR\|BL\|BC\|BR>] [ROTATION <deg>] [COLOR <aci\|BYLAYER>] [FILL <aci\|NONE>] [LINEWEIGHT <mm\|BYLAYER>] [BORDERCOLOR <aci\|BYLAYER>] [DATATYPE <name>] [UNIT <name>] [FMT <string>]` + `LOCK\|UNLOCK <row> <col> [CONTENT\|FORMAT\|ALL]`；合并保留被覆盖单元格自身文本（诊断明示，绝不拼接），越界/覆盖锚点/重叠/未合并/非法色号与线宽逐条具名拒绝；内容锁阻止文本写 `tabledit.content_locked`、格式锁阻止格式写 `tabledit.format_locked`；UNLOCK 只清锁位并保留只读/关联；无变化 `tabledit.unchanged` 不开事务；DATATYPE/UNIT 不兼容 `tabledit.format_conflict`；一条事务/一步撤销；**单元格地址由点击表格拾取（会话态 + `cad_status.tableCell`；合并回锚点、越界不夹取），上下文面板据此启用真实读写**；**行/列增删（2026-12-20）**：`TABLEDIT INSERTROW ABOVE\|BELOW`、`DELETEROW`、`INSERTCOL LEFT\|RIGHT`、`DELETECOL` 按选中表当前 `tableCell` 增删一行/列（纯 `table_entity::ops` 重建，保留既有单元全文与格式，一条事务/一步撤销；无 cell `tabledit.no_cell`，越界/最后行列/空表/ragged/too_large 具名拒绝）；`FORMAT BORDER <单边>` 与逐边框线型按名拒绝；块内容/字段单元格未建模。仍 pending：交互单元格对话框、数据格式/样式对话框、锁定状态的显示渲染、逐行边距、per-table direction/format 写回 |
| `TABLEEXPORT` | 完整实现 | `TABLEEXPORT <path.csv>` 经宿主文件通道（`HostResources::write_named_file`，`HATCHEDIT PATTERNFILE` 读通道的写镜像）写出已建模网格：RFC 4180、CRLF、合并区锚点文本+覆盖格留空、临时文件+rename、64 MiB 上限、不创建目录；浏览器/无文件系统宿主报稳定 `unsupported-runtime: table-export`；只读命令（无事务/无修订，Viewer 合法），裸 IPC 形式 `tableexport.needs_path`；未建模的单元格块/字段内容不导出（域无该内容） |
| `TABLESTYLE` | 完整实现 | 实体上的真样式记录（名称/说明/边距/**数据行、标题行、表头行三套**文字高与对齐/四条边框/标题与表头开关），经 `ACAD_TABLESTYLE` 字典对象 DXF 往返（三条行记录逐条读写）；单元格按**值相等**继承，样式写入只重解析仍等于旧样式的单元格；`TABLESTYLE [ROW DATA|TITLE|HEADER] …` 可只改一套行样式（无 `ROW` 则三套同改）；裸命令报告三套值；一条事务/一步撤销 |
| `TABLET` | 部分实现 | 具名拒绝（`tablet.unsupported`）：本构建无数字化仪模型。 |
| `TABSURF` | 部分实现 | 具名拒绝（`tabsurf.unsupported: no 3D surface (NURBS) model`）。 |
| `TARGETPOINT` | 部分实现 | 具名拒绝（`targetpoint.unsupported: no 3D light model`）。 |
| `TASKBAR` | 部分实现 | 具名拒绝（`taskbar.unsupported`）：应用窗口装饰由宿主负责。 |
| `TCASE` | 部分实现 | Express 工具、选择式：只改 Text/MText 的可见字符大小写；裸命令默认 Title，键入 `TCASE UPPER/LOWER/TITLE/SENTENCE/TOGGLE`（或 `U/L/T/S/G`）；MTEXT 格式转义逐字保留；属性定义/属性值/标注文字不在本命令支持域（`tcase.not_reset`）；MULTILEADER 走 `with_text` |
| `TCIRCLE` | 完整实现 | `TCIRCLE CIRCLE\|SLOT\|RECTANGLE [OFFSET <factor>] [VARIABLE\|CONSTANT [BOTH\|WIDTH\|HEIGHT]]`；估算文字外框 + 0.35 默认偏移因子；在文字图层建 Circle / 闭合 Polyline（slot 半圆端）；保留文字；无关联性 |
| `TCOUNT` | 部分实现 | `TCOUNT <start> <step> [prefix] [suffix]`；按上→下/左→右顺序把每个选中 Text/MText 替换为 `prefix+编号+suffix`；`step` 必须 >0；AutoCAD 的逐项前缀/后缀对话框模式未实现 |
| `TEXT` | 已实现 | — |
|  `TEXTALIGN` | 完整实现 | 15 个对齐拼写按并集包围盒两轴对齐；DISTRIBUTE [X|Y] 按阅读序等间隙（首尾固定、≥3）；SETSPACING <d> [X|Y] 固定间距（首固定）；CURRENTVERTICAL/CURRENTHORIZONTAL 按各自 justification 对齐；只移动参照点，不改内容/字高/旋转/对齐；一条事务/一步撤销；宽高仍为估算值 |
| `TEXTEDIT` | 部分实现 | 整串替换；无光标级编辑、不解析 MTEXT 标记 |
|  `TEXTFIT` | 部分实现 | 真实：改存储宽度因子（DXF group 41），字高/位置/justification/旋转/内容/样式不变；因子 = `target_width / 批量估算宽度`（`height × 字符数`，含对齐），逐实体输出 `textfit.estimated_width` 诊断；空字符串/非正目标具名拒绝；一条事务/一步撤销。MTEXT 导出无 group 41 通道（报告导出缺口）；ATTRIB/ATTDEF/RTEXT/表格/标注派生文字仍为 1.0。 |
| `TEXTMASK` | 部分实现 | 偏移（默认 0.35）/`Wipeout`（`Mask`）与 `SOLID`（`AcDbSolid` mesh）/`*TEXTMASK-*` 会话组/重跑替换/组上限/有限边界守卫；`TEXTUNMASK` 识别两种表示；`3dface` 遮罩类型无实体模型，按名拒绝 |
| `TEXTSCR` | 完整实现 | 置会话文本屏幕旗标（`cad_status.textScreen`）；共享 chrome 的文本屏幕窗口显示**同一**命令行历史（`commandWindowRows` + `commandWindowText`，无第二套历史模型）；无历史通道时显式说明而非空窗。 |
| `TEXTTOFRONT` | 完整实现 | 选择式；按 `SpaceId` 逐范围把 Text/MultiLeader/Dimension 上移到该范围所有非合格对象之前（保持相对顺序，`texttofront.unchanged` 不建事务，耗尽 `texttofront.order_exhausted`）；其它选中对象逐条 `texttofront.skipped` | 载荷无「全图文字」选项（声明）；无 Draw Order 对话框 |
| `TEXTUNMASK` | 部分实现 | 组优先删除 + 估计外框启发；清理已擦除文字留下的陈旧组；未分组遮罩来源不可证明（声明）；无匹配为具名无操作成功 |
| `TFRAMES` | 完整实现 | 会话令牌 `tframes`（默认 ON）经 `DisplaySettings::frames_visible` 到达派生批次：ON 显示光栅图像边框，并按 `WIPEOUTFRAME` 显示遮罩边框；OFF 同时隐藏两者（WIPEOUT 仍遮罩、图像仍绘制纹理）；外部参照边框未建模（xref 是展开的块几何），命令按名声明；无库写/修订/历史，出图不跟随（出图各自解析边框）。 |
| `THICKEN` | 部分实现 | 具名拒绝（`thicken.unsupported: no surface-to-solid model`）。 |
| `TIFOUT` | 部分实现 | 具名拒绝（`tifout.unsupported: raster TIFF export is not implemented; use PLOT for vector SVG/PDF`）。 |
| `TIME` | 部分实现 | 真实 UTC/文档/修订/计数 + 持久化的创建/最后更新时间（`time.creation`/`time.last_updated`；旧档/未保存 `time.not_stored`，不杜撰日期）+ 2 个显式 `time.not_tracked`（命令耗时、计时器） |
| `TINSERT` | 部分实现 | **无块进入单元格的创建**（`tinsert.unsupported`）；导入的单元格块内容未建模。
| `TJUST` | 部分实现 | `JUSTIFYTEXT` 的别名，同一语法与实现 |
| `TOLERANCE` | 部分实现 | `TOLERANCE <x> <y> <text>`（`|` 分格）→ 闭合边框 LWPOLYLINE + 分隔 LINE + 每格 TEXT，活动图层，一条事务；是独立实体而非单个 `AcDbFcf`；轴对齐、格宽/行高为声明估计、≤6 格。**单元格语法缺口**：未实现对话框的槽位语义（两个公差槽、三个基准槽、投影高度、基准标识）；`{\Fgdt;…}`/`\Fgdt;` 的 19 个 GDT 符号码以内置确定性矢量字形渲染（未定义字符仍 `tolerance.gdt_symbol` 具名拒绝）；`^J`/`%%v` 仍 `tolerance.multiline`/`tolerance.dxf_separator` 拒绝；仅命令路径，DXF 导入 TOLERANCE / MULTILEADER TOLERANCE 的 GDT 显示未接矢量映射 |
| `TOOLPALETTES` | 部分实现 | chrome 本地选择子：非模态工具选项板浮窗，仅 Blocks 页列出真实块定义并可启动既有 INSERT；无工具内容页，不进入 `cad_command`。 |
| `TOOLPALETTESCLOSE` | 已实现 | chrome 本地选择子：关闭工具选项板浮窗（幂等成功）。 |
| `TORIENT` | 已实现 | 裸命令 Most Readable、`TORIENT <角度>` 绝对旋转、`TORIENT REVERSE|R` 再加 180°（**本项目扩展**，AutoCAD 2026 无此选项）；只改 TEXT/MTEXT 的 rotation，位置不变；ATTDEF/ATTRIB 与带属性块的旋转不在本命令支持域（只处理 TEXT/MTEXT 的 rotation） |
| `TORUS` | 完整实现 | 显式三点 + typed plan ring Radius/Diameter/2P + tube Radius/Diameter/2P（plan 基面取会话 `ELEV`）→ `AcDb3dSolid`；次半径须小于主半径；一条事务/一步撤销。 |
| `TPNAVIGATE` | 部分实现 | chrome 本地选择子：`TPNAVIGATE Blocks` 打开/聚焦 Blocks 页；其它页名或裸词显式拒绝（`toolpalettes.refusal.*`），不转发 `cad_command`。 |
| `TRACEBACK` | 部分实现 | 具名拒绝（`traceback.unsupported: no collaboration trace model`）。 |
| `TRACEEDIT` | 部分实现 | 具名拒绝（`traceedit.unsupported: no collaboration trace model`）。 |
| `TRACEFRONT` | 部分实现 | 具名拒绝（`tracefront.unsupported: no collaboration trace model`）。 |
| `TRACEPALETTECLOSE` | 部分实现 | 具名拒绝（`tracepaletteclose.unsupported: no collaboration trace model`）。 |
| `TRACEPALETTEOPEN` | 部分实现 | 具名拒绝（`tracepaletteopen.unsupported: no collaboration trace model`）。 |
| `TRACEVIEW` | 部分实现 | 具名拒绝（`traceview.unsupported: no collaboration trace model`）。 |
| `TRANSPARENCY` | 部分实现 | 具名拒绝（`transparency.unsupported`）：未建模图像透明度。 |
| `TRAYSETTINGS` | 完整实现 | 翻转会话 `traysettings`（默认 ON）；状态栏托盘（右侧图标/通知簇）跟随该旗标显示/隐藏，托盘设置面的唯一开关即该旗标；紧凑布局无状态栏/托盘时键入按名拒绝；不模拟 AutoCAD 托盘图标清单。 |
| `TREESTAT` | 部分实现 | 显式 `treestat.not_tracked`；不造假计数 |
| `TREX` | 部分实现 | `TREX TRIM\ |
| `TRIM` | 部分实现 | 目标是 `LINE`/`ARC`/`CIRCLE`/`SPLINE`/`ELLIPSE`（含椭圆弧）/`LWPOLYLINE`（开放/闭合，bulge 保留为精确子弧）/**`HATCH`（单边界环，保留窗口沿直线切边闭合，保留 id/图层/空间/绘制顺序/显示状态/平面/样式/填充/种子/图案原点）**；拾取投影所在的段保留（本项目 TRIM 语义，见 `docs/drawing-edit.md` §3）；边界折线/样条采样。**按名拒绝**：`INSERT`（块参照只存摆放，成员是共享定义的行，切开等于改写所有实例 —— `trim.target_insert`）、`MESH`/`OPAQUE`/`COMPOUND`、HATCH 多环（`trim.hatch_nested_loops`）/曲线切边（`trim.hatch_cut_not_closable`）/倾斜含弧环（`trim.hatch_nonplanar_loop`） |
| `TSCALE` | 部分实现 | `TSCALE <factor>`；复用 SCALETEXT 的唯一 `scaled_text` 规则（height + MText `wrap_width`）；factor=1 为 `tscale.unchanged` 且不开事务 |
| `TXT2MTXT` | 完整实现 | COMBINE/SEPARATE/ORDER/word-wrap；**每个源文字高度以 `\H` 保留**、保留首个已存 wrap 宽度；**`UNIFORM <factor>` 已实现**：MTEXT 新增 `TextLineSpacing { factor, style }`（DXF 组 44/73 导入导出往返，`AtLeast`/`Exactly`），UNIFORM 写入该 factor 且样式置 `Exactly`，factor 非有限或不在 0.25–4.0 按 `txt2mtxt.uniform_line_spacing_factor` 拒绝且不写；表示层按 `1.2 × factor × 行高` 排布（默认 1.0 与旧行为逐位一致） |
| `TXTEXP` | 已实现 | 字体轮廓→每个轮廓一条 `LWPOLYLINE`（闭合 sfnt 环闭合、SHX 笔画开放），删除源 TEXT/MTEXT，一条事务/一步撤销；字体引擎由宿主安装；MTEXT 宽度换行未应用（声明） |
| `U` | 已实现 | — |
| `UCS` | 部分实现 | 真实活动 UCS（视口 `work_plane`）：`WORLD`、`ORIGIN <x> <y> [z]`、`X|Y|Z <deg>`（本地轴旋转）、`3POINT <9 数字>`、`SAVE/RESTORE/DELETE/LIST`、`PREVIOUS`；`cad_status.ucs` 向 UI 投影名称/原点/轴/图标开关；活动平面与视图状态属会话（不写库/不升修订/不入历史），**具名 UCS 表随 `.ymodel` 的 `variables.named_ucs` 持久化**（`UCS Previous` 栈仍只在会话内） |
| `UCSICON` | 部分实现 | 会话开关（默认关）：`ON|OFF|TOGGLE` 写入 `ucsicon`；`cad_status.ucs` 同时投影轴向与图标开关，桌面 UI 左下角绘制实时 UCS SVG 坐标轴叠加（2D 屏幕投影，无拖拽/定位交互）；不写库/不升修订 |
| `UCSMAN` | 部分实现 | 具名 UCS 管理：裸 `UCSMAN`/`LIST` 报告活动平面与保存名，`RESTORE <name>`/`DELETE <name>` 按名（大小写不敏感）恢复/删除；名称表随 `.ymodel` 的 `variables.named_ucs` 持久化（打开恢复），`UCS Previous` 栈仍只在会话内；对话框 Named UCSs 真实（含 Details），Orthographic UCSs 的六个标准预设 Set Current 真实（提交 `UCS WORLD`/`UCS 3POINT …`），Settings 页只接线 `UCSICON ON|OFF`，逐预设 Depth/`Relative to`/正交视图管理与其它图标设置仍是 disabled 占位 |
| `ULAYERS` | 部分实现 | 具名拒绝（`ulayers.unsupported: no DWF/PDF/DGN underlay layer-display model`）。 |
| `UNDO` | 已实现 | — |
| `UNGROUP` | 完整实现 | 移除一个持久编组行并保留全部实体；未知组名拒绝；一条事务/一步撤销；不写实体几何 |
| `UNION` | 完整实现 | 后台布尔（C2）：选中 ≥2 个平面或曲面 `AcDb3dSolid` 实体，worker 折叠后一条事务/一步撤销替换为一个实体；曲面操作数参与内核布尔（`nurbs.faces`；无 box / 无精确 pcurve 仍按名拒绝）；无模型器按 `unsupported-runtime: solid-modeler` 拒绝；操作数被编辑则 `Stale`（状态 `solid.boolean_stale`，图纸不变）；布尔运行期间图元创建按 `solid.boolean_busy` 拒绝；布尔结果在提交前校验为单个连通非空壳，多壳/空壳按 `solid.boolean_result_not_single_shell` 拒绝且不写库/不升修订/不退操作数。 |
| `UNISOLATEOBJECTS` | 部分实现 | 清空会话隐藏集；无数据库写/撤销 |
| `UNITS` | 完整实现 | 裸命令读取实时 `Document.units` 与 `units_display`；`UNITS <unit> <precision>` 写声明单位与线性小数位，`UNITS LENGTH <format>`、`UNITS ANGLE <format> <precision>`、`UNITS ANGLE DIRECTION <east\|north\|west\|south\|other> [<degrees>] [CW\|CCW]` 写长度/角度格式与基准方向（`document.json` → `variables.units_display`，仅非默认值写出；同命令仍是一条 header revision、无 undo patch）；空补丁/越界精度/非有限基准角按名拒绝。存储设置驱动状态栏坐标、命令窗口回显/日志与测量诊断的真实排版（长度/角度格式、精度、基准角、旋向）。**全局范围**：`$INSUNITS` 插入缩放与 UNITS 对话框。 |
| `UPDATEFIELD` | 部分实现 | 具名拒绝（`updatefield.unsupported`）：未建模字段。 |
| `VBAIDE` | 部分实现 | 具名拒绝（`vbaide.unsupported: no VBA IDE model`）。 |
| `VBALOAD` | 部分实现 | 具名拒绝（`vbaload.unsupported: no VBA loader model`）。 |
| `VBAMAN` | 部分实现 | 具名拒绝（`vbaman.unsupported: no VBA runtime/IDE`）。 |
| `VBAPREF` | 部分实现 | 具名拒绝（`vbapref.unsupported: no VBA runtime/IDE`）。 |
| `VBARUN` | 部分实现 | 具名拒绝（`vbarun.unsupported: no VBA runtime`）。 |
| `VBASTMT` | 部分实现 | 具名拒绝（`vbastmt.unsupported: no VBA runtime/IDE`）。 |
| `VBAUNLOAD` | 部分实现 | 具名拒绝（`vbaunload.unsupported: no VBA runtime`）。 |
| `VIEW` | 完整实现 | `SAVE/RESTORE/LIST/DELETE <name>`；命名视图持久化到文档 `tables/views.json`（minor 18：相机 + 2D/3D 模式 + 保存的 2D 相机 + 工作平面 + 活动空间），上限 32，第 33 个按 `view.cap_exceeded` 拒绝且不驱逐；`SAVE`/`DELETE` 一条事务/一步撤销；DXF/DWG `VIEW` 表经 acadrust 导入导出，世界高度↔像素比例转换按行报告 |
| `VIEWBACK` | 部分实现 | 从每视口后退栈弹出；pan/orbit 连续手势按一次手势记入（首个命令记录、后续合并；指针抬起/`cancel_tool` 结束）；**2026-12-06**：ViewCube 的 `cad_orbit` 带 `phase begin/update/end`，拖拽结束即收口一次历史段；**2027-01-01**：`probe_input` 的 `pinch` 可选 `phase begin/update/end`，一次带相位 pinch 手势（中点平移+增量缩放的任意组合）记入一段，`end`/取消收口且不丢已记录段；原生指针 drag pan/orbit 由 `pointer_down`/`pointer_up`/`pointer_cancel` 自括边界（抬起即收口）；空栈为 `view.back.empty` no-op | 剩余边界：无 `phase` 的 pinch（旧前端、Linux GTK 原生触控板 `NativePinch`）仍为连续导航不记历史；单次 wheel 刻度/轮滚突发不记历史（既有规则）；离散 `ZOOM <factor>` 仍各记一段 |
| `VIEWBASE` | 部分实现 | `VIEWBASE <FRONT\|BACK\|LEFT\|RIGHT\|TOP\|BOTTOM\|ISO\|DIMETRIC\|TRIMETRIC> [SCALE <factor>] [HIDDEN]`：从选中的模型空间顶层精确实体/可投影曲线在活动图纸创建**记录基础视图**——新复制层 `VIEW_BASE_<n>`（`HIDDEN` 另有 `VIEW_BASE_HIDDEN_<n>` + `DASHED` 线型）写派生 LINE/CIRCLE/ARC/… 行（非 HIDDEN 复用 `DRAWVIEW` 精确投影；`HIDDEN` 复用 MAKE2D HLR，仅所选源）、paper viewport（初始图纸视口留左带，记录视图在右列按带堆叠，最多 4 条/5 viewport）与纸面标签 `VIEWBASE <dir>`；一条事务/一步撤销；记录源实体 id/方向/缩放/隐藏/层/视口/父层存 `tables/drawing-view-records.json`（基础/投影行 minor 128；详图/剖视行 minor 129）。边界：源须 `Body3d` `BodyExact::Exact` 或 LINE/POLYLINE/POINT/CIRCLE/ARC/ELLIPSE/SPLINE（非精确体 `viewbase.not_exact`、其它 `viewbase.unsupported_source`）；模型空间/无图纸 `drawing.no_sheet`，空图纸 `drawing.no_view`，非 source-view 布局 `viewbase.layout`，>64 源或 >5000 派生行 `viewbase.budget`，HLR 超限 `drawing.view_hlr_budget`（均零写入）；静态，不自动更新、无精确 B-rep HLR（HLR 基于显示三角化）。`VIEWDETAIL`/`VIEWSECTION` 已同族实现（记录详图/剖视，见各自行）；R63：已接入命令目录行（`catalog-mechanical.ts`）、Drawing 选项卡 Model Views 面板（5 个 action 行经 `cad_command` 派发）、双语 `draw.kind.viewbase/.viewproj/.viewupdate/.viewdetail/.viewsection` 标签与 `.hint` 键、mechanical 专属域（`command-domains.ts`）与前端门禁（`VIEWBASE` 选择≥1；`VIEWPROJ`/`VIEWUPDATE`/`VIEWDETAIL`/`VIEWSECTION` 文档范围） |
| `VIEWCOMPONENT` | 部分实现 | 具名拒绝（`viewcomponent.unsupported: no 3D model-to-drawing base/detail/section view model`）。 |
| `VIEWDETAIL` | 部分实现 | `VIEWDETAIL <x> <y> <radius> [SCALE <factor>] [HIDDEN]`：从选中的记录基础/投影视图层实体（或活动图纸唯一基础/投影记录）的**记录源实体**按父方向重新投影（`HIDDEN` 走 MAKE2D HLR），在父视图投影平面圆盘内裁剪（复用 `DETAILVIEW` 的 `Copies`/圆边界：完全在内圆弧椭圆样条精确、线段/点裁剪、跨界曲线采样近似）并加圆边界行 → `VIEW_DETAIL_<n>`（`HIDDEN` 另有 `VIEW_DETAIL_HIDDEN_<n>` + `DASHED`）+ paper viewport（拟合圆盘、`SCALE` 乘自动适配）+ 标签 `DETAIL <L>`（每 sheet 活动记录详图数 A-Z）；父视图加 `VIEW_DETAILMARK_<n>` 静态边界圆 + 字母标记；一条事务/一步撤销；记录存 `tables/drawing-view-records.json`（**minor 129** `kind:"detail"`+`detail`）。边界：`viewdetail.parent`/`source`/`center`/`radius`/`scale`/`empty`/`budget`/`letter`/`layout`/`view_limit` 按名拒绝零写入；详图/剖视不可作父；无 3D 深度、无 RECT 边界；静态（`VIEWUPDATE` 才重建）；2D 圆盘裁剪为近似边界（跨界曲线采样）。；R63：已接入命令目录行（`catalog-mechanical.ts`）、Drawing 选项卡 Model Views 面板（5 个 action 行经 `cad_command` 派发）、双语 `draw.kind.viewbase/.viewproj/.viewupdate/.viewdetail/.viewsection` 标签与 `.hint` 键、mechanical 专属域（`command-domains.ts`）与前端门禁（`VIEWBASE` 选择≥1；`VIEWPROJ`/`VIEWUPDATE`/`VIEWDETAIL`/`VIEWSECTION` 文档范围） |
| `VIEWDETAILSTYLE` | 部分实现 | 具名拒绝（`viewdetailstyle.unsupported: no 3D model-to-drawing base/detail/section view model`）。 |
| `VIEWEDIT` | 部分实现 | 具名拒绝（`viewedit.unsupported: no 3D model-to-drawing base/detail/section view model`）。 |
| `VIEWFORWARD` | 部分实现 | 与 `ZOOM PREVIOUS`/`VIEWBACK` 共用同一后退/前进历史（前进栈上限 16）；空栈 no-op；ViewCube 拖拽由 `cad_orbit` phase 结束信号收口（2026-12-06）；带相位的 pinch 与指针 drag pan/orbit 由各自 end/抬起信号收口（2027-01-01） | 剩余边界同 `VIEWBACK`：无相位 pinch（旧前端、Linux GTK 原生触控板）不记录；wheel 不记录 |
| `VIEWGO` | 完整实现 | 与 `VIEW RESTORE` 同一持久化恢复路径；未知名称按 `view.unknown` 拒绝 |
| `VIEWPLAY` | 部分实现 | 具名拒绝（`viewplay.unsupported: no named-view animation model`）。 |
| `VIEWPLOTDETAILS` | 部分实现 | 具名拒绝（`viewplotdetails.unsupported`）：无打印详细信息模型。 |
| `VIEWPROJ` | 部分实现 | `VIEWPROJ <DIRECTION> [SCALE <factor>] [HIDDEN]`：从选中的记录视图层实体（或该图纸唯一记录视图）的**记录源实体**按新方向重新投影（非 2D 副本）创建 `VIEW_PROJ_<n>` 复制层 + paper viewport + 标签 `VIEWPROJ <dir>`，记录父视图层与方向；复用 `VIEWBASE` 的布局/上限/预算。拒绝：`viewproj.parent`（无/歧义选择）、`viewproj.source`（父源缺失或不再为精确体/可投影曲线，提示先跑 `VIEWUPDATE`）、`viewbase.layout`/`viewbase.view_limit`、`viewbase.budget`/`drawing.view_hlr_budget`，均零写入；R63：已接入命令目录行（`catalog-mechanical.ts`）、Drawing 选项卡 Model Views 面板（5 个 action 行经 `cad_command` 派发）、双语 `draw.kind.viewbase/.viewproj/.viewupdate/.viewdetail/.viewsection` 标签与 `.hint` 键、mechanical 专属域（`command-domains.ts`）与前端门禁（`VIEWBASE` 选择≥1；`VIEWPROJ`/`VIEWUPDATE`/`VIEWDETAIL`/`VIEWSECTION` 文档范围） |
| `VIEWRES` | 完整实现 | 整数 `1..=1000`（越界 `viewres.out_of_range`）经 `DisplaySettings.curve_segments` → `RepresentationContext::curve_segments` 成为**弦分段上限**：约束样条、折线 bulge 弧、非 SDF 圆锥的弦回退与宽折线带；`1..=2` 夹到 3 段下限以免闭合曲线消失。**声明**：圆/弧/椭圆是解析 SDF，无弦可限，故本变量不改变其平滑度；这是显示容差上限而非平滑度设置；像素效果 NOT VERIFIED |
| `VIEWSECTION` | 部分实现 | `VIEWSECTION <x1> <y1> <x2> <y2> [ANGLE <deg>] [SCALE <factor>] [HIDDEN]`：从选中的记录基础/投影视图层实体（或活动图纸唯一基础/投影记录）的**记录源实体**按父方向重新投影（`HIDDEN` 走 MAKE2D HLR），刚体旋入剖视平面 `p'=((p-A)·n, -(p-A)·t)`（`t` 为剖线单位方向、`n=(-t.y,t.x)` 左法向）并绕 A 逆时针旋转 `ANGLE`（归一化 `[0,360)`），裁剪到保留侧半平面 `x'>=0`（A→B 左侧）→ `SECTION_<layer id>` 精确/裁剪行 + paper viewport + 标签 `SECTION <L>-<L>`（复用 `SECTIONVIEW` 文档级 A-Z 视口归属字母规则）；父视图加 `CUTMARK_<layer id+1>` 静态剖线 + 两箭头 + 两端字母标签；一条事务/一步撤销；记录存 `tables/drawing-view-records.json`（**minor 129** `kind:"section"`+`section`）。边界：`ANGLE` 是剖视平面内旋转而非剖面线角，**无剖面线/hatch、无 3D 实体半空间/深度剖切面**；`viewsection.parent`/`source`/`cut`/`argument`/`scale`/`empty`/`budget`/`letter`/`layout`/`view_limit` 按名拒绝零写入；静态（`VIEWUPDATE` 才重建）。；R63：已接入命令目录行（`catalog-mechanical.ts`）、Drawing 选项卡 Model Views 面板（5 个 action 行经 `cad_command` 派发）、双语 `draw.kind.viewbase/.viewproj/.viewupdate/.viewdetail/.viewsection` 标签与 `.hint` 键、mechanical 专属域（`command-domains.ts`）与前端门禁（`VIEWBASE` 选择≥1；`VIEWPROJ`/`VIEWUPDATE`/`VIEWDETAIL`/`VIEWSECTION` 文档范围） |
| `VIEWSECTIONSTYLE` | 部分实现 | 具名拒绝（`viewsectionstyle.unsupported: no 3D model-to-drawing base/detail/section view model`）。 |
| `VIEWSETPROJ` | 部分实现 | 具名拒绝（`viewsetproj.unsupported: no 3D model-to-drawing base/detail/section view model`）。 |
| `VIEWSKETCHCLOSE` | 部分实现 | 具名拒绝（`viewsketchclose.unsupported: no 3D model-to-drawing base/detail/section view model`）。 |
| `VIEWSTD` | 部分实现 | 具名拒绝（`viewstd.unsupported: no 3D model-to-drawing base/detail/section view model`）。 |
| `VIEWSYMBOLSKETCH` | 部分实现 | 具名拒绝（`viewsymbolsketch.unsupported: no 3D model-to-drawing base/detail/section view model`）。 |
| `VIEWUPDATE` | 部分实现 | payload-free：按每条记录的源实体**当前**精确几何/HLR 重建该记录视图的派生行（替换其复制层既有派生实体），保留 layer/viewport/标签/布局与视图层 id；一条事务/一步撤销。源缺失/非精确体/位移到非顶层→按名诊断跳过（`viewupdate.source_missing`、`viewbase.not_exact`、`viewupdate.skipped`、`viewupdate.empty`、`viewupdate.layer_missing`），无可用源时视图不变且成功返回；预算超限（`viewbase.budget`/`drawing.view_hlr_budget`）拒绝零写入不截断；无记录 `viewupdate.no_views` 空操作；不自动触发（静态）；R63：已接入命令目录行（`catalog-mechanical.ts`）、Drawing 选项卡 Model Views 面板（5 个 action 行经 `cad_command` 派发）、双语 `draw.kind.viewbase/.viewproj/.viewupdate/.viewdetail/.viewsection` 标签与 `.hint` 键、mechanical 专属域（`command-domains.ts`）与前端门禁（`VIEWBASE` 选择≥1；`VIEWPROJ`/`VIEWUPDATE`/`VIEWDETAIL`/`VIEWSECTION` 文档范围） |
| `VISUALSTYLES` | 部分实现 | 具名拒绝（`visualstyles.unsupported: no visual-style/3D display model; VSCURRENT owns the 2D display token`）。 |
| `VISUALSTYLESCLOSE` | 部分实现 | 具名拒绝（`visualstylesclose.unsupported: no visual-style/3D display model; VSCURRENT owns the 2D display token`）。 |
| `VLISP` | 部分实现 | 具名拒绝（`vlisp.unsupported: no AutoLISP runtime/IDE`）。 |
| `VPCLIP` | 完整实现 | 矩形 + **多边形 clip**（N 点、共面/自交校验）写入后**真实渲染**：表示层按简单多边形裁剪（折线按交点分段、圆锥曲线按参数切分、网格/填充/图像按耳切凸窗求交），轴对齐矩形走原半平面裁剪器且输出逐字节不变；无索引时作用于 **`CVPORT` 当前视口**，显式索引优先；**第九十五轮**：`VPCLIP POLY` 接线，`VPCLIP OBJECT` 用选中的单个纸空间闭合直段 polyline 作 clip（开放/带 bulge/非纸空间/非 polyline/块成员/多选按 `vpclip.object_*` 拒绝，边界实体保留），`VPCLIP DELETE` 按名拒绝 `vpclip.delete_not_implemented`（无 pre-clip 字段）；clip 写入同批同步链接帧几何；退化/自交/非共面按 `viewport.polygon_*` 具名拒绝；一条事务/一步撤销 |
| `VPLAYER` | 已实现 | `VPLAYER FREEZE/THAW <layer,...> [<index>]` 写单视口 `layer_overrides`（全局层表不动），bare 为只读报告；命令行 grammar 已接；一条事务/一步撤销 |
| `VPMAX` | 完整实现 | 真实最大化编辑态：保存相机+视图模式+工作平面+空间的 `ViewSnapshot`，`VPMIN` 位级恢复；一次一个视口；无宿主差异化渲染（全局宿主/像素边界，不计命令缺口） |
| `VPMIN` | 完整实现 | 位级恢复 `VPMAX` 快照并清标记；空状态 `vpmin.nothing_to_restore` 是可重入 no-op，不是缺口 |
| `VPOINT` | 部分实现 | 向量或 `TOP/BOTTOM/FRONT/BACK/LEFT/RIGHT`；零/非有限向量拒绝；不改模型；向量形式进入 3D 透视 |
| `VPORTS` | 部分实现 | 在活动图纸布局创建等分格视口网格：显式 `rows×cols`（四角 clip、`model_per_paper=1`）或**对称标准配置** `SINGLE`/`2 VERTICAL 或 HORIZONTAL`/`3 VERTICAL 或 HORIZONTAL`/`4 [EQUAL]`（同一网格助手），同一 combined write 建配置视口及其 `AcDbViewport` 帧实体（minor 63），一条事务/一步撤销；模型空间按 `vports.paper_space_required` 拒绝（无模型空间视口配置模型）；命名配置（`SAVE`/`RESTORE`/`DELETE`/`JOIN`）按 `vports.named_configuration_not_implemented` 拒绝（无持久化命名视口表，新 `.ymodel` table/minor 不在本切片），非对称标准配置（`Three:Left` 等）按 `vports.asymmetric_configuration_not_implemented` 拒绝且不近似 |
| `VPSCALE` | 完整实现 | 设置 **`CVPORT` 当前视口**的比例（无索引），显式索引可指定视口；存储对角线 `1/factor` 并重算平移以保留模型锚点；越界索引 `vpscale.unknown_viewport`；一条事务/一步撤销 |
| `VPSYNC` | 完整实现 | `VPSYNC [<master>]`：把 **0 基** 主视口（默认 `0`）的 `model_to_paper` 复制到同布局其余视口；索引按视口数校验（越界 `vpsync.master_out_of_range`、不 clamp），主视口自身不改写；一条事务/一步撤销，已同步为 `vpsync.unchanged` 空操作 |
| `VSCURRENT` | 部分实现 | 会话级 **3D body 视觉样式**（**默认 SHADED**，与 AutoCAD 的 2D-wireframe 初始值**有意偏离**，以保留 token 前的填充网格显示）；接受 `WIREFRAME`/`2DWIREFRAME`/`2D` → wireframe（有存储 body 边线用边线，否则用去重三角形边段），`SHADED`/`SHADEDWITHEDGES` → 填充；其余样式 `vscurrent.style_not_implemented` | **仅 body**（只切 `RepresentationContext::body_wireframe`，其它几何不变）；无库写/无 revision/无历史；保存与矢量出图**不接收**该标志（出图仍为阴影/填充）；契约证据 only，像素/GPU NOT VERIFIED |
| `VSLIDE` | 部分实现 | 具名拒绝（`vslide.unsupported: no slide (.sld) format model`）。 |
| `VSSAVE` | 部分实现 | 具名拒绝（`vssave.unsupported: no slide (.sld) format model`）。 |
| `VTOPTIONS` | 部分实现 | 只读：视图过渡设置未建模（`vtoptions.not_tracked`），不杜撰平滑/时长数值。 |
| `WALKFLYSETTINGS` | 部分实现 | 具名拒绝（`walkflysettings.unsupported: no 3D walk/fly navigation model`）。 |
| `WBLOCK` | 部分实现 | typed 三种形态同 `-WBLOCK`：`WBLOCK <block-name> <path.dxf|dwg>` 写块定义、`WBLOCK * <path>` 写当前整图（等同整图导出/另存）、`WBLOCK SELECT <path>` 写当前选择集（均只读文档、经 connector 导出 DXF/DWG 与宿主 named-file 写通道；`wblock.*` 零写入；DWG 实验性）；裸 `WBLOCK` 仍为 `wblock.unsupported`；交互式提示未实现。 |
| `WEBLIGHT` | 部分实现 | 具名拒绝（`weblight.unsupported: no 3D light model`）。 |
| `WEBLOAD` | 部分实现 | 具名拒绝（`webload.unsupported: no JavaScript/web-load runtime`）。 |
| `WEDGE` | 完整实现 | 显式三点 + typed Cube/Center+corner/Center+Length/Length（plan 基面取会话 `ELEV`）→ `AcDb3dSolid`；高面固定在最小 x 一侧；一条事务/一步撤销。 |
| `WHOHAS` | 部分实现 | 只读：单文档构建，无网络查询，不列其他用户或文件锁。 |
| `WIPEOUT` | 完整实现 | `FRAME` / `FRAMES` `ON` / `OFF` / `DISPLAY` 与 `WIPEOUTFRAME 0|1|2`（同一会话令牌，显示/出图分离，可经 `SETVAR` 读写）；`Polyline`/`Erase`；遮罩几何与边框状态一条事务/一步撤销；矢量出图按页面背景 flood（含 `inverted` 的多环 even-odd 补集）；已有遮罩可拾取（沿边界）、`SELECTALL`/`QSELECT`/`ERASE`/`MOVE`/`HIDEOBJECTS` 可用 |
| `WMFIN` | 部分实现 | 具名拒绝（`wmfin.unsupported: Windows metafile import is not implemented`）。 |
| `WMFOPTS` | 部分实现 | 具名拒绝（`wmfopts.unsupported: no Windows metafile import model (WMFIN is not implemented)`）。 |
| `WMFOUT` | 部分实现 | 具名拒绝（`wmfout.unsupported: Windows metafile export is not implemented`）。 |
| `XATTACH` | 部分实现 | 具名拒绝（`xattach.unsupported`）：不把外部图纸作为外部参照附着。 |
| `XBIND` | 部分实现 | 具名拒绝（`xbind.unsupported`）：本构建无外部参照绑定/插入模型。 |
|  `XCLIP` | 完整实现 | 真实（display-only）：`XCLIP RECT|POLY|ON|OFF|DELETE| 真实（display-only）+ **导入真实**：`XCLIP RECT|POLY|ON|OFF|DELETE|?`；矩形/旋转矩形/任意简单多边形都真实裁剪（世界区域，嵌套取交集）；**导入**经 `INSERT → ACAD_XDICTIONARY → ACAD_FILTER → SPATIAL → SPATIAL_FILTER` 解析边界并映射进块局部空间（含 `display_enabled`、嵌套块），8 条测试含 ACAD 风格字面 DXF | 真实（display-only）+ **导入/导出双向**：`XCLIP RECT|POLY|ON|OFF|DELETE|?`；矩形/旋转矩形/任意简单多边形都真实裁剪（世界区域，嵌套取交集）；**裁剪深度**：`BlockClip` 存块局部 z 区间 `[front, back]`（`None` = 历史 2D-only，逐字节不变），DXF 组 `40`/`41` + 使能位 `72`/`73` 读写往返；显示**真过滤**——完全在外丢弃、完全在内照常、**跨区间整块保留并逐图元具名报告** `representation.xclip_depth_straddle`（2D 优先的声明近似：2D 图元 z 范围退化）；`XCLIP CLIPDEPTH <front> <back>|OFF` 一条事务/一步撤销；**导入**经 `INSERT → ACAD_XDICTIONARY → ACAD_FILTER → SPATIAL → SPATIAL_FILTER` 解析边界与深度并映射进块局部空间（含 `display_enabled`、嵌套块）；**导出**写出同一链（环在容器空间 + 逆块变换），导入→导出→再导入边界/`visible`/`inside`/深度相等 | **声明的边界**：`INVERT` 按名拒绝（源模型与 DXF 均无裁剪模式字段）；`40`/`41` 按 z 区间原样读写，**不镜像** AutoCAD 的「back 沿 −normal」约定（模块文档声明）；跨区间图元不按深度面切割（2D 优先，逐图元具名）；`CLIP POLY` 对块参照仍拒绝（属 `CLIP` 的边界） |
| `XCOMPARE` | 部分实现 | 具名拒绝（`xcompare.unsupported: no xref comparison/diff model`）。 |
| `XCOMPARECLOSE` | 部分实现 | 具名拒绝（`xcompareclose.unsupported: no xref comparison/diff model`）。 |
| `XCOMPARERCNEXT` | 部分实现 | 具名拒绝（`xcomparercnext.unsupported: no xref comparison/diff model`）。 |
| `XCOMPARERCPREV` | 部分实现 | 具名拒绝（`xcomparercprev.unsupported: no xref comparison/diff model`）。 |
| `XDATA` | 部分实现 | 具名拒绝（`xdata.unsupported`）：本数据库不保留实体 XDATA。 |
| `XDLIST` | 部分实现 | 只读；每个选中实体报告 `xdlist.not_retained`；不伪造 xdata |
| `XEDGES` | 完整实现 | 把存储的 `BodyDisplay.edges` 逐段复制为 `LINE` 实体（同层/同空间、源 body 保留、零长段跳过），一条事务/一步撤销；空选择/非 body/子元素/无显示边按名拒绝；不焊接、不去重、不删除源。 |
| `XLINE` | 部分实现 | 两点创建：显示/拾取几何为裁剪到模型包围盒（或默认 1000 盒）的有限线段，同时保存构造记录 `{base, 单位 direction, ray}`（`.ymodel` minor 132）；导出写回真实 DXF/DWG `XLINE`；旧档无构造记录时写有限 `LINE` 并诊断 `export.xline_not_written` |
| `XLIST` | 部分实现 | 只读：列出块定义及成员数；实体 XDATA 不保留，不列出。 |
| `XOPEN` | 部分实现 | 具名拒绝（`xopen.unsupported`）：本构建无外部参照编辑会话。 |
| `XPLODE` | 完整实现 | 块参照的一级 EXPLODE 分解 + `layer`/`color`/`linetype`/`lineweight`/`Inherit from parent block` 控制（共用 `plan_entity` 应用器）；`Inherit` 把 layer 0 与 `ByBlock` 按参照/参照图层解析；属性值丢弃、块定义 `ATTDEF` 作为普通实体产出（保值用 `BURST`）；一条事务/一步撤销；`transparency`/`ltscale`/未建模属性按名拒绝；非均匀放置/冻结层/XREF 按名拒绝 |
| `XREF` | 部分实现 | 只读：外部参照导入溯源报告（`xref.entry`/`xref.summary`）；附着/卸载/重载/绑定未实现。 |
| `ZOOM` | 部分实现 | OBJECT（当前选择包围盒，含块展开）/nX/图纸空间 nXP/WINDOW/PREVIOUS 已实现；仅 DYNAMIC（交互式指针跟随缩放）具名未实现（`zoom.dynamic_not_implemented`） |

| # | Command | 状态 | 官方说明 | 说明 / 本项目选择子 |
| ---: | --- | --- | --- | --- |
| `SHAPE` | 已实现 | 真实 `SemanticGeometry::Shape` 字形：`SHAPE <name-or-code> <x> <y> [size] [rotation_deg]`，字体取显式 key 或 `Standard` 样式，缺省 size/rotation 取会话值；一条事务/一步撤销；按 name 建行但本构建 SHX 仅保留编号，表示层保持既有 `Partial` |
| `SHP2BLK` | 已实现 | 选中 SHAPE → 按 `(font, code)` 建块（字形轮廓多段线）+ 每个源位置一个 INSERT（`T·R·S`），删除源，一条事务；需要宿主安装字体引擎，否则 `shp2blk.font_unavailable` |
| `QVDRAWING` | 已实现 | chrome 面板：Quick View Drawings，列出打开的图形（单文档）与预览卡；点击聚焦，Esc 关闭 |
| `QVDRAWINGCLOSE` | 已实现 | chrome 本地选择子：关闭 Quick View Drawings（幂等成功） |
| `QVLAYOUT` | 已实现 | chrome 面板：列出真实布局，点击派发 `SPACE #<id>`/`MODEL` 并关闭 |
| `QVLAYOUTCLOSE` | 已实现 | chrome 本地选择子：关闭 Quick View Layouts（幂等成功） |
| `QUICKCALC` | 已实现 | chrome 非模态可拖动浮窗计算器：+ − × ÷、括号、小数、正负号、清除/退格、M+/MR/MC、复制结果、键盘输入、Esc 关闭；科学模式含三角/反三角/`ln`/`log`/`sqrt`/`abs`/幂/平方/倒数/`π`/`e` 与 DEG/RAD；无伪工程键，域错误不编造数值 |
| `QCCLOSE` | 已实现 | 关闭 QUICKCALC 浮窗（幂等成功） |
| `UPDATETHUMBSNOW` | 已实现 | 立即刷新 Quick View 预览卡（重算预览状态并显示瞬时“已更新”；不做文件写） |
| `WORKSPACE` | 已实现 | chrome 工作空间选择器：功能区/选项板/文件标签可见性与面板宽度预设（内置 Drafting & Annotation） |
| `WSSAVE` | 已实现 | 把当前 UI 状态保存为命名工作空间（会话内存，不落盘） |
| `WSSETTINGS` | 已实现 | chrome 工作空间设置面：列出/重命名/删除/设为当前 |
| `TOOLBAR` | 已实现 | chrome 本地选择子：显示快速访问工具栏 |
| `-TOOLBAR` | 已实现 | chrome 本地选择子：`-TOOLBAR [SHOW|HIDE]` 设置快速访问工具栏可见性 |
| `PMTOGGLE` | 已实现 | chrome 本地选择子：切换与 HIDEPALETTES/SHOWPALETTES 相同的选项板可见性状态（幂等；关闭打开的选项板） |
| `REDEFINE` | 已实现 | `REDEFINE <name>` 重新启用被 `UNDEFINE` 禁用的内建命令；未知/从未定义按名拒绝；essential 命令双向拒绝；会话状态不写图 |
| `UNDEFINE` | 已实现 | `UNDEFINE <name>` 会话内禁用内建命令；被禁用名按 `command.undefined: <NAME>` 拒绝且不派发；静态/运行时别名指向禁用目标时同样禁用；不写图 |

| 1 | `3DALIGN` | 部分实现 | Aligns objects with other objects in 2D and 3D. | 三对点全 3D **刚性**对齐（旋转+平移，不缩放、不反射）：6 点交互捕获（与 ALIGN 同序）→ `Points`（三源点+三目标点）构造右手正交标架，`R = V·Uᵀ` + 平移原地变换，一步事务/撤销；`3dalign.*` 具名拒绝零写入，恒等 `3dalign.unchanged`，Work-only；1/2 对点、缩放、反射未实现（用 2D ALIGN）。 |
| 2 | `3DARRAY` | 部分实现 | Creates nonassociative, 3D rectangular or polar arrays. | 具名拒绝（`3darray.unsupported: 3D arrays are not modeled; use ARRAY/ARRAYRECT/ARRAYPOLAR`）。 |
| 3 | `3DCLIP` | 部分实现 | Opens the Adjust Clipping Planes window, where you can specify what portions of a 3D model to display. | 具名拒绝（`3dclip.unsupported: no 3D clipping-plane model`）。 |
| 4 | `3DCORBIT` | 部分实现 | Rotates the view in 3D space with continuous motion. | 具名拒绝（`3dcorbit.unsupported: no continuous 3D orbit controller`）。 |
| 5 | `3DDISTANCE` | 部分实现 | Starts the interactive 3D view and makes objects appear closer or farther away. | 具名拒绝（`3ddistance.unsupported: no interactive 3D distance navigation`）。 |
| 6 | `3DDWF` | 部分实现 | Creates a 3D DWF or 3D DWFx file of your 3D model and displays it in the DWF Viewer. | 具名拒绝（`3ddwf.unsupported: DWF/DWFx export is not implemented; use PLOT for SVG/PDF`）。 |
| 7 | `3DEDITBAR` | 部分实现 | Reshapes splines and NURBS surfaces, including their tangency properties. | 具名拒绝（`3deditbar.unsupported: no NURBS/spline edit bar`）。 |
| 8 | `3DFACE` | 部分实现 | Creates a three-sided or four-sided surface in 3D space. | 具名拒绝（`3dface.unsupported: no 3DFACE entity model`）。 |
| 9 | `3DFLY` | 部分实现 | Changes the 3D view in a drawing interactively to create the appearance of flying through the model. | 具名拒绝（`3dfly.unsupported: no 3D fly navigation`）。 |
| 10 | `3DFORBIT` | 部分实现 | Rotates the view in 3D space without constraining roll. | 具名拒绝（`3dforbit.unsupported: no free 3D orbit controller`）。 |
| 11 | `3DMESH` | 部分实现 | Creates a free-form polygon mesh. | 具名拒绝（`3dmesh.unsupported: no free-form mesh creation model`）。 |
| 12 | `3DMOVE` | 部分实现 | In a 3D view, displays the 3D Move gizmo to aid in moving 3D objects a specified distance in a specified direction. | 具名拒绝（`3dmove.unsupported: no 3D move gizmo`）。 |
| 13 | `3DORBIT` | 完整实现 | Provides interactive viewing in 3D with the mouse. Right-click to display viewing options. | `ORBIT` 的别名：同一相机/拖动处理与拒绝路径，无第二导航引擎；`3DORBITCTR` 仍是独立具名拒绝。 |
| 14 | `3DORBITCTR` | 部分实现 | Sets a specific center of rotation in 3D Orbit view. | 具名拒绝（`3dorbitctr.unsupported: no 3D orbit-center model`）。 |
| 15 | `-3DOSNAP` | 部分实现 | Uses command prompts to set running object snap modes for 3D objects. | 具名拒绝（`-3dosnap.unsupported: no 3D object-snap model`）。 |
| 16 | `3DOSNAP` | 部分实现 | Sets the object snap modes for 3D objects. | 具名拒绝（`3dosnap.unsupported: no 3D object-snap model`）。 |
| 17 | `3DPAN` | 完整实现 | Shifts the view without changing the viewing direction or magnification. | `PAN` 的别名：同一导航漏斗与拒绝路径，无第二导航引擎。 |
| 18 | `3DPOLY` | 部分实现 | Creates a 3D polyline. | 具名拒绝（`3dpoly.unsupported: no 3D polyline entity model`）。 |
| 19 | `3DPRINT` | 部分实现 | Specifies 3D Plot settings, and prepares your drawing for 3D printing. | 具名拒绝（`3dprint.unsupported: no 3D print model`）。 |
| 20 | `3DPRINTSERVICE` | 部分实现 | Creates an STL file that can be sent to a 3D printing service. | 具名拒绝（`3dprintservice.unsupported: no STL export or 3D print service`）。 |
| 21 | `3DROTATE` | 部分实现 | In a 3D view, displays the 3D Rotate gizmo to aid in revolving 3D objects around a base point. | 具名拒绝（`3drotate.unsupported: no 3D rotate gizmo`）。 |
| 22 | `3DSCALE` | 部分实现 | In a 3D view, displays the 3D Scale gizmo to aid in resizing 3D objects. | 具名拒绝（`3dscale.unsupported: no 3D scale gizmo`）。 |
| 23 | `3DSIN` | 部分实现 | Imports a 3ds Max (3DS) file. | 具名拒绝（`3dsin.unsupported: 3DS import is not implemented`）。 |
| 24 | `3DSWIVEL` | 部分实现 | Changes the target of the view in the direction that you drag. | 具名拒绝（`3dswivel.unsupported: no 3D swivel navigation`）。 |
| 25 | `3DWALK` | 部分实现 | Changes the 3D view in a drawing interactively to create the appearance of walking through the model. | 具名拒绝（`3dwalk.unsupported: no 3D walk navigation`）。 |
| 26 | `3DZOOM` | 部分实现 | Zooms in and out in a perspective view. | 具名拒绝（`3dzoom.unsupported: no perspective 3D zoom navigation`）。 |
| 27 | `ABOUT` | 已实现 | Displays information about your product. | chrome 本地选择子：打开 About 对话框（与 File > About 同一路径） |
| 28 | `ACADINFO` | 完整实现 | Creates a file that stores information about your AutoCAD installation and current setup. | 裸命令报告产品版本/构建 + 目标 OS/架构 + 文档修订/实体数/单位/精度/应用域；`ACADINFO <file.json>` 经宿主 named-file 桥写出版本化 `yacr.acadinfo` v1 JSON（`notCollected` 明列许可证/硬件/模块），非 `.json` 目标与无 sink 宿主按 `acadinfo.*` 拒绝。无对话框/许可证/硬件/模块枚举属全局范围。 |
| 29 | `ACISIN` | 部分实现 | Imports an ACIS (SAT) file and creates 3D solid, body, or region objects. | 具名拒绝（`acisin.unsupported: ACIS (SAT) import is not implemented`）。 |
| 30 | `ACISOUT` | 部分实现 | Exports 3D solid, region, or body objects to an ACIS file. | 具名拒绝（`acisout.unsupported: ACIS (SAT) export is not implemented`）。 |
| 31 | `ACTBASEPOINT` | 部分实现 | Inserts a base point or base point prompt in an action macro. | 具名拒绝（`actbasepoint.unsupported: action-recorder macros are not modeled (no recorder state, file, or playback)`）。 |
| 32 | `ACTIVITYINSIGHTSCLOSE` | 部分实现 | Closes the Activity Insights palette which displays activities for the current drawing. | 具名拒绝（`activityinsightsclose.unsupported: this build has no Activity Insights data model`）。 |
| 33 | `ACTIVITYINSIGHTSOPEN` | 部分实现 | Opens the Activity Insights palette to view activities for the current drawing. | 具名拒绝（`activityinsightsopen.unsupported: this build has no Activity Insights data model`）。 |
| 34 | `ACTMANAGER` | 完整实现 | Manages action macro files. | 完整实现：Manage→Action Recorder 面板 + `LIST/PLAY/DELETE/CONTINUE`；回放逐步经正常命令漏斗，失败报步骤号；`DELETE` 只删会话条目、不删磁盘文件。 |
| 35 | `ACTRECORD` | 完整实现 | Starts the recording an action macro. | 完整实现：开始会话宏录制，只捕获成功执行的非控制命令（规范化选择子 + 保留原拼写参数）；typed 目标路径经宿主文件桥；无文件桥按 `unsupported-runtime: action-recorder` 拒绝。 |
| 36 | `-ACTSTOP` | 完整实现 | Stops the Action Recorder and, from the command line, provides the option of saving the recorded actions to an action macro file | 完整实现：`ACTSTOP` 的命令行拼写，同一实现与文件桥拒绝。 |
| 37 | `ACTSTOP` | 完整实现 | Stops the Action Recorder and provides the option of saving the recorded actions to an action macro file. | 完整实现：停止录制并把版本化 JSON 宏写到目标路径；无文件桥/写失败按名拒绝；会话条目保留。 |
| 38 | `ACTUSERINPUT` | 完整实现 | Pauses for user input in an action macro. | 完整实现：记录一个“等待用户输入”步骤；回放在此暂停，等待 `ACTMANAGER CONTINUE`。 |
| 39 | `-ACTUSERMESSAGE` | 完整实现 | From the command line, inserts a user message into an action macro. | 完整实现：`ACTUSERMESSAGE` 的命令行拼写，同一实现。 |
| 40 | `ACTUSERMESSAGE` | 完整实现 | Inserts a user message into an action macro. | 完整实现：记录消息步骤；回放按步骤显示/暂停；不执行任意脚本。 |
| 41 | `ADCCLOSE` | 部分实现 | Closes DesignCenter. | 具名拒绝（`adcclose.unsupported: this build has no DesignCenter content palette`）。 |
| 42 | `ADCENTER` | 部分实现 | Manages and inserts content such as blocks, xrefs, and hatch patterns. | 具名拒绝（`adcenter.unsupported: this build has no DesignCenter content palette`）。 |
| 43 | `ADCNAVIGATE` | 部分实现 | Loads a specified drawing file, folder, or network path in the DesignCenter Folders tab. | 具名拒绝（`adcnavigate.unsupported: this build has no DesignCenter content palette`）。 |
| 44 | `ADDSELECTED` | 完整实现 | Creates a new object of the same type and general properties as a selected object, but with different geometric values. | `ADDSELECTED <x> <y>` 按选中类型/属性新建一个实体（LINE/CIRCLE/ARC/POLYLINE/INSERT/POINT/TEXT/MTEXT），保留图层/颜色/线型/线宽/透明度；其余种类按名拒绝 |
| 45 | `ADJUST` | 部分实现 | Adjusts the fade, contrast and monochrome settings of the selected underlay (DWF, DWFx, PDF, or DGN), or image. | 具名拒绝（`adjust.unsupported: this build has no underlay/image fade-contrast-monochrome model`）。 |
| 46 | `ALIASEDIT` | 完整实现 | Creates, modifies, and deletes AutoCAD command aliases. | `ADD <alias> <target>`/`REMOVE <alias>`/`LIST`/bare；运行时别名先于静态表解析（可遮蔽内建），仅删除运行时行；`ADD`/`REMOVE` 经宿主 `preference.json` 根键 `commandAliases` 持久化并在新会话恢复，写入失败按 `aliasedit.not_persisted` 回滚；目标失效/冲突的持久行在启动时按名丢弃并记诊断；无交互对话框（ADR 全局范围） |
| 47 | `ALIGN` | 已实现 | Aligns objects with other objects in 2D and 3D. | 1 对点移动、2 对点平移+旋转+可选均匀缩放、3 对点平面**刚性**（旋转+平移，不缩放）；退化/非共面/非全等/镜像按名拒绝；3 对点的 3D 平面旋转属全局范围 |
| 48 | `ALIGNSPACE` | 完整实现 | Adjusts the pan and zoom factor of a view in a layout viewport based on the alignment points specified in model space and paper space. | **八位小数**的键入形式 `ALIGNSPACE <model_ax> <model_ay> <paper_ax> <paper_ay> <model_bx> <model_by> <paper_bx> <paper_by>`（两对模型↔图纸点，处理器需要两对才能推出比例；编一个 1:1 是造假），构造与载荷相同的 `Points`；比例/平移写入 `model_to_paper`，一条事务/一步撤销；Work-only、需图纸空间、退化点对/无视口按名拒绝；旋转仍按 `alignspace.rotation_ignored` 声明（无字段可存） |
| 49 | `AMECONVERT` | 部分实现 | Converts AME solid models to AutoCAD solid objects. | 具名拒绝（`ameconvert.unsupported: this build has no AME solid model`）。 |
| 50 | `ANALYSISCURVATURE` | 部分实现 | Displays a color gradient onto a surface to evaluate different aspects of its curvature. | 具名拒绝（`analysiscurvature.unsupported: this build has no 3D curvature/draft/zebra analysis display`）。 |
| 51 | `ANALYSISDRAFT` | 部分实现 | Displays a color gradient onto a 3D model to evaluate whether there is adequate space between a part and its mold. | 具名拒绝（`analysisdraft.unsupported: this build has no 3D curvature/draft/zebra analysis display`）。 |
| 52 | `ANALYSISOPTIONS` | 部分实现 | Sets the display options for zebra, curvature, and draft analysis. | 具名拒绝（`analysisoptions.unsupported: this build has no 3D curvature/draft/zebra analysis display`）。 |
| 53 | `ANALYSISZEBRA` | 部分实现 | Projects stripes onto a 3D model to analyze surface continuity. | 具名拒绝（`analysiszebra.unsupported: this build has no 3D curvature/draft/zebra analysis display`）。 |
| 54 | `ANIPATH` | 部分实现 | Saves an animation of a camera moving or panning in a 3D model. | 具名拒绝（`anipath.unsupported: this build has no camera-animation model`）。 |
| 55 | `ANNORESET` | 部分实现 | Resets the locations of all alternate scale representations of the selected annotative objects. | 具名拒绝（`annoreset.unsupported`）：无注释性对象模型。 |
| 56 | `ANNOUPDATE` | 部分实现 | Updates existing annotative objects to match the current properties of their styles. | 具名拒绝（`annoupdate.unsupported`）：无注释性对象模型。 |
| 57 | `APERTURE` | 已实现 | Controls the size of the object snap target box. | `APERTURE <n>`（整像素 1..=50）写会话孔径并让 snap/候选拾取真实使用（overlay 于配置默认值；PICKBOX 保持独立）；bare 为只读报告 |
| 58 | `APPAUTOLOADER` | 部分实现 | Lists or reloads all plug-ins in the application plug-in folder. | 具名拒绝（`appautoloader.unsupported: this build has no plug-in autoloader registry`）。 |
| 59 | `APPLOAD` | 部分实现 | Loads and unloads applications and defines which applications to load at startup. | 具名拒绝（`appload.unsupported: no plug-in/application loader model`）。 |
| 60 | `APPSTORE` | 部分实现 | Opens the Autodesk App Store website. | 具名拒绝（`appstore.unsupported: the host owns this browser/store/chrome action`）。 |
| 61 | `ARC` | 已实现 | Creates an arc. | 三点弧；payload 可写 `(center,radius,start,sweep)`（负 sweep = CW），S-C-E/S-C-A/S-E-A 的几何都可表达；交互关键字 SCE/SCA/SEA/Continue 尚未接线 |
| 62 | `-ARCHIVE` | 部分实现 | From the command prompt, packages the current sheet set files for storage. | 具名拒绝（`-archive.unsupported`）：本构建无图纸集归档打包模型；命令行拼写。 |
| 63 | `ARCHIVE` | 部分实现 | Packages the current sheet set files for storage. | 具名拒绝（`archive.unsupported`）：本构建无图纸集归档打包模型。 |
| 64 | `ARCTEXT` | 已实现 | Places text along an arc. | 沿选中 ARC 等角步放置逐字符 `TEXT`（切线旋转、倒置翻转），保留高度/样式/字体/图层，源文字被消费；每字符一个 TEXT 是声明表示偏离；+Z、单行 |
| 65 | `AREA` | 已实现 | Calculates the area and perimeter of objects or of defined areas. | — |
| 66 | `-ARRAY` | 部分实现 | From the command line, creates copies of objects arranged in a pattern. | `ARRAY` 的命令行拼写，同一路由与边界。 |
| 67 | `ARRAY` | 部分实现 | Creates copies of objects arranged in a pattern. | 路由 + **键入形式**：`ARRAY RECT <rows> <cols> <row-spacing> <col-spacing>` 与 `ARRAY POLAR <items> <fill-angle> <center-x> <center-y>` 写入规划器已读的同一会话通道并重新派发既有载荷（份数/摆放/上限/撤销步仍是规划器的）；`-ARRAY` 与 `ARRAYCLASSIC` 证明是同一命令（`array_router`），共用该键入行；拒绝码 `array.count`/`array.spacing`/`array.angle`/`array.cap`（规划器自己的常量）/`array.selection` | **仍部分实现**：关联性、`Levels`、旋转网格（`ANGLE`）与 `Path` 无模型/无通道；`ARRAYCLASSIC` 的旧式对话框属 chrome/全局 |
| 68 | `ARRAYCLASSIC` | 部分实现 | Creates arrays using the legacy dialog box. | 路由 + **键入形式**：`ARRAY RECT <rows> <cols> <row-spacing> <col-spacing>` 与 `ARRAY POLAR <items> <fill-angle> <center-x> <center-y>` 写入规划器已读的同一会话通道并重新派发既有载荷（份数/摆放/上限/撤销步仍是规划器的）；`-ARRAY` 与 `ARRAYCLASSIC` 证明是同一命令（`array_router`），共用该键入行；拒绝码 `array.count`/`array.spacing`/`array.angle`/`array.cap`（规划器自己的常量）/`array.selection` | **仍部分实现**：关联性、`Levels`、旋转网格（`ANGLE`）与 `Path` 无模型/无通道；`ARRAYCLASSIC` 的旧式对话框属 chrome/全局 |
| 69 | `ARRAYCLOSE` | 部分实现 | Saves or discards changes made to an array's source objects and exits the array editing state. | 具名拒绝（`arrayclose.unsupported`）：无关联阵列编辑状态。 |
| 70 | `ARRAYEDIT` | 部分实现 | Edits associative array objects and their source objects. | 具名拒绝（`arrayedit.unsupported`）：无关联阵列编辑状态。 |
| 71 | `ARRAYPATH` | 部分实现 | Evenly distributes object copies along a path or a portion of a path. | 真实 v1：当前选择第一个实体为路径、其余为项目，等弧长分布，`ARRAYPATH <count> [ALIGN]`；一条事务/一步撤销；无关联性/持久路径参数。 |
| 72 | `ARRAYPOLAR` | 部分实现 | Evenly distributes object copies in a circular pattern around a center point or axis of rotation. | 独立、非关联副本；角度步长改为 AutoCAD 规则：半圈 `fill/(items−1)`、整圈 `fill/items`；负 fill 支持；关联编辑未建模 |
| 73 | `ARRAYRECT` | 部分实现 | Distributes object copies into any combination of rows, columns, and levels. | 独立、非关联副本；**有符号行/列间距**（负值向负方向阵列）；`Levels`/网格 `angle` 无工具参数通道；`Path`/关联编辑未建模 |
| 74 | `ARX` | 部分实现 | Loads, unloads, and provides information about ObjectARX applications. | 具名拒绝（`arx.unsupported: no ObjectARX loader model`）。 |
| 75 | `ASSISTANTCLOSE` | 部分实现 | Closes Autodesk Assistant. | 具名拒绝（`assistantclose.unsupported: this build has no Autodesk Assistant model`）。 |
| 76 | `ASSISTANTOPEN` | 部分实现 | Displays Autodesk Assistant. | 具名拒绝（`assistantopen.unsupported: this build has no Autodesk Assistant model`）。 |
| 77 | `-ATTACH` | 部分实现 | From the Command prompt, inserts references to external files such as other drawings, raster images, point clouds, coordination models, and underlays. | 具名拒绝（`-attach.unsupported`）：不附着外部参照或底图。 |
| 78 | `ATTACH` | 部分实现 | Inserts references to external files such as other drawings, raster images, point clouds, coordination models, and underlays. | 具名拒绝（`attach.unsupported`）：不附着外部参照或底图。 |
| 79 | `ATTACHURL` | 部分实现 | Attaches hyperlinks to objects or areas in a drawing. | 具名拒绝（`attachurl.unsupported: this build has no hyperlink storage model`）。 |
| 80 | `-ATTDEF` | 完整实现 | At the Command prompt, creates an attribute definition for storing data in a block. | 完整实现：`ATTDEF` 的命令行拼写，同一实现（含 `WIDTH`/`WRAP`/`OBLIQUE`/`LOCK`/`ANNOTATIVE` 语法）。 |
| 81 | `ATTDEF` | 完整实现 | Creates an attribute definition for storing data in a block. | 完整实现：定义作为块成员创建（tag/prompt/default/flags/order/text placement；语法含 `WIDTH`/`WRAP`/`OBLIQUE`/`LOCK`/`ANNOTATIVE`/`STYLE`/`JUSTIFY`）；裸 `ATTDEF` 打开 Attribute Definition 对话框（Lock/Annotative/Width/Oblique/Boundary width/Justification（`JUSTIFY`）/Text style（`STYLE`）真实；Multiple lines/Pick point/Help pending）；connector 分开读写 DXF 70/280 锁位并合并到域 `locked_position` |
| 82 | `ATTDISP` | 完整实现 | Controls the visibility overrides for all block attributes in a drawing. | 完整实现：Normal/On/Off 显示模式；值由实例展开绘制（constant 恒显），不写库/不升修订；出图用 Normal。 |
| 83 | `-ATTEDIT` | 完整实现 | At the Command prompt, changes attribute information in a block. | 完整实现：`ATTEDIT` 的命令行拼写，作用于该块全部 INSERT。 |
| 84 | `ATTEDIT` | 完整实现 | Changes attribute information in a block. | 完整实现：单选 INSERT 的属性值编辑；tag 大小写不敏感，constant/unknown/locked 按名拒绝；一条事务。 |
| 85 | `-ATTEXT` | 部分实现 | From the Command prompt, extracts attribute data, informational text associated with a block, into a file. | 具名拒绝（`-attext.unsupported`）：经典提取走 `ATTEXT`/`-EATTEXT`/`EATTEXT` typed 行；`-ATTEXT` 保持具名拒绝。 |
| 86 | `ATTEXT` | 部分实现 | Extracts attribute data, informational text associated with a block, into a file. | `ATTEXT <path> [CDF|SDF|DXF] [TEMPLATE <path>]`：预选顶层 INSERT 已存属性值→文件（宿主 `write_named_file`；模板 `read_named_file`）；无模板 CDF 复用 ATTOUT 值 CSV；带模板 CDF/SDF 按官方 `field_name Cwww000|Nwwwddd` 每 INSERT 一条记录（缺 tag 填空格/零，C 左对齐、N 右对齐）；DXF 为有界 ASCII 提取子集（INSERT/ATTRIB/SEQEND 记录，`AC1015` HEADER + ENTITIES；组 5/`BL:HANDLE` = 源句柄否则十进制实体 id；无模板全部已存属性，带模板按属性 tag 顺序选择/排序）；模板支持属性 tag、15 个官方 `BL:` 字段与 `C:QUOTE`/`C:DELIM` CDF 指令（覆盖引号/分隔符，SDF/DXF 忽略）；仅 BL:/未知/类型不符字段及非法/重复/未知 `C:` 指令按 `attext.template` 拒绝；只读、Viewer-legal；坏模板/缺值/超宽/坏路径/选择规则按名写前拒绝；无文件系统 `unsupported-runtime: attext`；无对话框。 |
| 87 | `ATTIN` | 部分实现 | Imports block attribute values from an external, tab-delimited ASCII file. | `ATTIN <path.csv>`：经宿主 `read_named_file` 读 RFC4180 CSV（表头 `block,entity,tag,value`），整文件校验后一个事务应用全部值；未知实体/块/tag、重复行、坏文件写前拒绝；只写已存在值 tag、不特判 constant、只接受 `.csv`；无文件系统 `unsupported-runtime: attin`；无对话框。 |
| 88 | `ATTIPEDIT` | 完整实现 | Changes the textual content of an attribute within a block. | 完整实现：单选 INSERT 的值编辑。 |
| 89 | `ATTOUT` | 部分实现 | Exports block attribute values to an external file in tab-delimited ASCII format. | `ATTOUT <path.csv>`：导出预选顶层 `INSERT` 的全部属性为 RFC4180 CSV（`block,entity,tag,value`）；经宿主 `write_named_file` 写盘，只读、Viewer-legal；无选择/非 INSERT/无属性/坏路径具名拒绝；只接受 `.csv`、不生成 AutoCAD 提取模板；无文件系统 `unsupported-runtime: attout`；无对话框。 |
| 90 | `ATTREDEF` | 完整实现 | Redefines a block and updates associated attributes. | 完整实现：重定义块属性并显式重写所有引用值；一条事务/一步撤销。 |
| 91 | `ATTSYNC` | 完整实现 | Applies attribute changes in a block definition to all block references. | 完整实现：把块定义属性同步到所有引用；已有 tag 保留值但 flags/text options/layer/appearance 重置为定义（清 EATTEDIT 覆盖，含 value-level annotative），`locked_position` 保留位置；缺 tag 物化默认值、constant 取默认、无效旧值丢弃并报告；一事务/一步撤销；裸命令报告/同步选择。 |
| 92 | `AUDIT` | 已实现 | Evaluates the integrity of a drawing and corrects some errors. | `Fix any errors detected? [Yes/No]`（默认 No）+ 分段报告（头变量/块定义/Pass 1/2/`Total errors found N fixed M`）；只修复 `validate_entity` 可证明可修复的行（ObjectId 归一、非法 TEXT wrap→None），一条事务；修复不可撤销（`audit.repairs_not_undoable`）；`AUDITCTL` 属宿主文件 I/O 全局 |
| 93 | `AUTOCONSTRAIN` | 部分实现 | Applies geometric constraints to a selection set of objects based on orientation of the objects relative to one another. | 具名拒绝（`autoconstrain.unsupported`）：本构建无几何约束模型。 |
| 94 | `AUTOPUBLISH` | 部分实现 | Publishes drawings to DWF, DWFx, or PDF files automatically to a specified location. | 具名拒绝（`autopublish.unsupported`）：本构建无自动发布模型。 |
| 95 | `BACTION` | 部分实现 | Adds an action to a dynamic block definition. | 具名拒绝（`baction.unsupported`）：本构建无动态块动作模型。 |
| 96 | `BACTIONBAR` | 部分实现 | Displays or hides action bars for a selection set of parameter objects. | 具名拒绝（`bactionbar.unsupported`）：本构建无动态块动作模型。 |
| 97 | `BACTIONSET` | 部分实现 | Specifies the selection set of objects associated with an action in a dynamic block definition. | 具名拒绝（`bactionset.unsupported`）：本构建无动态块动作模型。 |
| 98 | `BACTIONTOOL` | 部分实现 | Adds an action to a dynamic block definition. | 具名拒绝（`bactiontool.unsupported`）：本构建无动态块动作模型。 |
| 99 | `BASE` | 完整实现 | Sets the insertion base point for the current drawing. | `BASE` 报告已存基点，`BASE <x> <y> [<z>]` 写 `$INSBASE`（一条记录/一次修订）并导出回写；`SETVAR INSBASE` 可读；Work-only；无撤销步（`base.no_history`） |
| 100 | `BASSOCIATE` | 部分实现 | Associates an action with a parameter in a dynamic block definition. | 具名拒绝（`bassociate.unsupported`）：本构建无动态块动作模型。 |
| 101 | `BATTMAN` | 完整实现 | Manages the attributes for a selected block definition. | 完整实现：完整块属性管理器报告（定义/值/顺序/stale）；裸 `BATTMAN` 打开 Block Attribute Manager 对话框（Sync→`ATTSYNC`、Move Up/Down→整序 `BATTORDER`，constant 拒绝）；第九十五轮：`BATTMAN EDIT <block> <tag> [TAG/PROMPT/DEFAULT/MODES]`/`BATTMAN REMOVE <block> <tag>` 真实（定义级 patch 一条事务/一步撤销；tag 改名迁移所有引用值、未匹配报告；constant/`attribute.last_attribute`/未知/重复/空编辑拒绝），Manager `Edit...`/`Remove` 真实；Select block/Apply/Settings/Help 仍 pending |
| 102 | `BATTORDER` | 完整实现 | Specifies the order of attributes for a block. | 完整实现：写属性定义顺序并显式重写到引用；裸命令报告；constant 定义位置固定（`attribute.constant_order`）；一条事务/一步撤销。 |
| 103 | `BAUTHORPALETTE` | 部分实现 | Opens the Block Authoring Palettes window in the Block Editor. | 具名拒绝（`bauthorpalette.unsupported`）：本构建无块编辑器。 |
| 104 | `BAUTHORPALETTECLOSE` | 部分实现 | Closes the Block Authoring Palettes window in the Block Editor. | 具名拒绝（`bauthorpaletteclose.unsupported`）：本构建无块编辑器。 |
| 105 | `BCLOSE` | 部分实现 | Closes the Block Editor. | `BCLOSE SAVE|DISCARD`：关闭有界块定义编辑会话；`SAVE` 一条事务/一步撤销写回成员/并入新实体/删除工作副本/替换块行（动态可见性描述符裁剪、动态参数保留），实例经同一 `ChangeSet` 失效重建；`DISCARD` 删除副本且定义不变；`bclose.needs_option`/`no_session`/`block_changed`/`clone_failed`/`self_reference`/`order_exhausted` 按名拒绝零写入；Work-only。边界：无独立编辑空间/参照淡显。 |
| 106 | `BCONSTRUCTION` | 部分实现 | Converts block geometry into construction geometry, which may be hidden or displayed. | 具名拒绝（`bconstruction.unsupported`）：本构建无动态块构造几何。 |
| 107 | `BCOUNT` | 完整实现 | Creates a report of the number of instances of each block in a selection set or in the entire drawing. | 只读：统计**整图**（模型空间 + 各图纸布局）顶层块参照实例数，按块名分组；选择集非空时只统计所选块参照（非块对象按名忽略）；块定义内嵌套参照按名报告不计数（与 AutoCAD 的 BCOUNT 限制一致）；无 Select objects 交互提示（ADR 全局范围）；无事务/修订/历史。 |
| 108 | `-BCPARAMETER` | 部分实现 | Applies constraint parameters to selected objects, or converts dimensional constraints to parameter constraints. | 具名拒绝（`-bcparameter.unsupported`）：本构建无动态块参数模型；命令行拼写。 |
| 109 | `BCPARAMETER` | 部分实现 | Applies constraint parameters to selected objects, or converts dimensional constraints to parameter constraints. | 具名拒绝（`bcparameter.unsupported`）：本构建无动态块参数模型。 |
| 110 | `BCYCLEORDER` | 部分实现 | Changes the cycling order of grips for a dynamic block reference. | 具名拒绝（`bcycleorder.unsupported`）：无动态块夹点模型。 |
| 111 | `BDETECT` | 部分实现 | Displays the Detect palette where you can start object detection and manage the objects that are eligible for conversion. | 具名拒绝（`bdetect.unsupported: this build has no object-detection model`）。 |
| 112 | `-BEDIT` | 部分实现 | Opens the block definition in the Block Editor from the Command prompt. | `-BEDIT <块名>`：`BEDIT` 的命令行拼写，同一实现/会话与拒绝；裸 `-BEDIT` 按 `bedit.needs_block` 拒绝。 |
| 113 | `BEDIT` | 部分实现 | Opens the block definition in the Block Editor. | `BEDIT <块名>`：按名（精确→大小写不敏感唯一）打开块定义的有界编辑会话；成员全部克隆到模型空间（一条事务/一步撤销，保留图层/渲染属性，嵌套 INSERT 按引用），会话记录定义快照/副本→成员映射/打开前实体集；期间普通命令编辑副本，新画的模型空间实体在 `SAVE` 并入；动态块保留描述符与只读参数；`bedit.needs_block`/`unknown_block`/`ambiguous_block`/`invalid_name`/`self_reference`/`xref_block_unsupported`/`already_editing`/`refedit_active`/`clone_failed` 按名拒绝零写入；Work-only。边界：无对话框、无独立编辑空间/参照淡显；实例在 `SAVE` 前仍画旧定义。 |
| 114 | `BESETTINGS` | 部分实现 | Displays the Block Editor Settings dialog box. | 具名拒绝（`besettings.unsupported`）：无块编辑器。 |
| 115 | `BEXTEND` | 已实现 | Extends objects to blocks. | 首个选中 INSERT 成员为边界；其余目标走 `EXTEND` 同一条目标派发（LINE/ARC/椭圆弧/开放 SPLINE）；一条事务/一步撤销；无交互边界提示（全局范围）。 |
| 116 | `BGRIPSET` | 部分实现 | Creates, deletes, or resets grips associated with a parameter. | 具名拒绝（`bgripset.unsupported`）：无动态块参数模型。 |
| 117 | `BLEND` | 部分实现 | Creates a spline in the gap between two selected lines or curves. | 真实编辑：两条开放 `LINE`/`ARC`/`LWPOLYLINE` 最近端点之间一条三次 `SPLINE`；内部控制点沿源切线取间隙 1/3（声明规则）；无曲线连续性选项。 |
| 118 | `-BLOCK` | 已实现 | At the Command prompt, creates a block definition from selected objects. | `BLOCK` 的命令行拼写；同一实现/写入路径。 |
| 119 | `BLOCK` | 已实现 | Creates a block definition from selected objects. | — |
| 120 | `BLOCK?` | 部分实现 | Lists the objects in a block definition. | 只读列出块定义与成员数（`block.entry`/`block.summary`），复用 `drawing.blocks()`；不是块编辑器。 |
| 121 | `BLOCKICON` | 部分实现 | Generates preview images for blocks displayed in DesignCenter. | 具名拒绝（`blockicon.unsupported: this build has no block thumbnail/preview model`）。 |
| 122 | `BLOCKREPLACE` | 部分实现 | Replaces all instances of a specified block with a different block. | 具名拒绝（`blockreplace.unsupported`）：需要两个块定义；无块替换编辑器。 |
| 123 | `BLOCKSDATAOPTION` | 部分实现 | Displays the data collection consent dialog box. | 具名拒绝（`blocksdataoption.unsupported: this build has no data-collection consent dialog model`）。 |
| 124 | `BLOCKSPALETTE` | 部分实现 | Displays the Blocks palette, which you can use to insert blocks and drawings into the current drawing. | 具名拒绝（`blockspalette.unsupported: this build has no Blocks palette; block insertion is the INSERT path`）。 |
| 125 | `BLOCKSPALETTECLOSE` | 部分实现 | Closes the Blocks palette. | 具名拒绝（`blockspaletteclose.unsupported: this build has no Blocks palette; block insertion is the INSERT path`）。 |
| 126 | `BLOCKTOXREF` | 部分实现 | Replaces all instances of a specified block with an xref. | 具名拒绝（`blocktoxref.unsupported: block-to-xref replacement needs a writable block table and xref attachment, neither modeled`）。 |
| 127 | `BLOOKUPTABLE` | 部分实现 | Displays or creates a lookup table for a dynamic block definition. | 具名拒绝（`blookuptable.unsupported`）：本构建无动态块查找表。 |
| 128 | `BMPOUT` | 部分实现 | Saves selected objects to a file in device-independent bitmap format. | 具名拒绝（`bmpout.unsupported: raster BMP export is not implemented; use PLOT for vector SVG/PDF`）。 |
| 129 | `-BOUNDARY` | 完整实现 | At the Command prompt, creates regions or polylines from enclosed areas. | 一个内部点 → 每个发现的闭合环一条闭合非关联多段线（含嵌套岛）；边界仅整实体圆/完整椭圆/闭合多段线、同 `+Z` 平面；**选项（载荷携带）**：`Boundary set` 用命名实体子集替换全图自动发现（校验直取/模型空间/可见/闭合候选；空集 `boundary.set_empty`、非候选 `boundary.set_not_candidate`，**绝不悄悄放宽回全图**），`Island detection` 开启时外层与每个内层各写一条折线并用 `boundary.islands` 明说「闭合折线不能携带孔洞列表，外层/孔洞关系仅由该诊断表达」，关闭时只写外层并把每个被跳过的内层逐条具名（`boundary.island_detection_off`）；整组环一条事务/一步撤销，源实体保留 |
| 130 | `BOUNDARY` | 完整实现 | Creates regions or a polylines from enclosed areas. | 一个内部点 → 每个发现的闭合环一条闭合非关联多段线（含嵌套岛）；边界仅整实体圆/完整椭圆/闭合多段线、同 `+Z` 平面；**选项（载荷携带）**：`Boundary set` 用命名实体子集替换全图自动发现（校验直取/模型空间/可见/闭合候选；空集 `boundary.set_empty`、非候选 `boundary.set_not_candidate`，**绝不悄悄放宽回全图**），`Island detection` 开启时外层与每个内层各写一条折线并用 `boundary.islands` 明说「闭合折线不能携带孔洞列表，外层/孔洞关系仅由该诊断表达」，关闭时只写外层并把每个被跳过的内层逐条具名（`boundary.island_detection_off`）；整组环一条事务/一步撤销，源实体保留 |
| 131 | `BOX` | 完整实现 | Creates a 3D solid box. | 完整实现：显式两点 + typed Cube/Center+corner/Length（plan 基面取会话 `ELEV`）→ `AcDb3dSolid`；一条事务/一步撤销；交互提示属 ADR 全局范围。 |
| 132 | `BPARAMETER` | 部分实现 | Adds a parameter with grips to a dynamic block definition. | 具名拒绝（`bparameter.unsupported`）：本构建无动态块参数模型。 |
| 133 | `BREAK` | 已实现 | Breaks the selected object between two points. | 两断点 + `F` 首点覆盖；`LINE`/`ARC`/`CIRCLE`/`SPLINE`/整椭圆/**椭圆弧**/`LWPOLYLINE`；圆→弧；第二点可投影；**无多段打断**（AutoCAD 无此模式） |
| 134 | `BREAKATPOINT` | 完整实现 | Breaks the selected object into two objects at a specified point. | 交互工具：拾取对象后指定断点（断点可投影）；LINE/ARC/CIRCLE/整椭圆与椭圆弧/开放 SPLINE/开放或闭合 LWPOLYLINE；开放曲线拆两段，闭合环在断点开成单段整圈弧；闭合 SPLINE 与其它非曲线种类按名拒绝；一条事务/一步撤销 |
| 135 | `BREAKLINE` | 部分实现 | Creates a breakline, a polyline that includes the breakline symbol. | 真实编辑：两点之间一条带声明式锯齿折断符号的开放折线；符号宽 15%、深 5%（声明规则）；无块式折断符号。 |
| 136 | `BREP` | 部分实现 | Removes the history from 3D solids and composite solids, and associativity from surfaces. | 具名拒绝（`brep.unsupported: this build has no 3D solid history/brep model`）。 |
| 137 | `-BREPLACE` | 部分实现 | At the Command prompt, replaces specified block references with a different block. | 具名拒绝（`-breplace.unsupported`）：BREPLACE 的命令行拼写。 |
| 138 | `BREPLACE` | 部分实现 | Replaces specified block references with a different block. | 具名拒绝（`breplace.unsupported`）：需要两个块定义；无块替换编辑器。 |
| 139 | `BROWSER` | 部分实现 | Launches the default web browser defined in your system's registry. | 具名拒绝（`browser.unsupported: the host owns this browser/store/chrome action`）。 |
| 140 | `BSAVE` | 部分实现 | Saves the current block definition. | 块编辑保存（Work-only）：写回当前工作集到被编辑块定义并重建工作副本，会话保持打开；一条事务/一步撤销；无改动 `bsave.unchanged` 空操作；无会话 `bsave.no_session`；定义重定义 `bsave.block_changed`；撤销/重做丢弃派生会话。边界：无对话框。 |
| 141 | `BSAVEAS` | 部分实现 | Saves a copy of the current block definition under a new name. | `BSAVEAS <新块名>`（Work-only typed）：以当前工作集创建新块定义（新 id/新成员 id/名字+base point），原块不变，会话切换到新块；一条事务/一步撤销；`bsaveas.name_exists`/`invalid_name`/`no_session`/`block_changed`；新块为普通块（无动态可见性描述符）。边界：无对话框。 |
| 142 | `BSCALE` | 部分实现 | Scales a block reference relative to its insertion point. | 具名拒绝（`bscale.unsupported`）：需要比例因子与插入参照；请对选中块参照用 SCALE。 |
| 143 | `BSEARCH` | 部分实现 | Displays the Convert dialog box, which provides options to convert selected entities and identical instances into blocks. | 具名拒绝（`bsearch.unsupported: this build has no convert-to-block search model`）。 |
| 144 | `BTABLE` | 部分实现 | Stores variations of a block in the Block Properties Table. | 具名拒绝（`btable.unsupported`）：本构建无动态块查找表。 |
| 145 | `BTESTBLOCK` | 部分实现 | Displays a window within the Block Editor to test a dynamic block. | 具名拒绝（`btestblock.unsupported`）：无块编辑器。 |
| 146 | `BTRIM` | 已实现 | Trim objects to blocks. | 首个选中 INSERT 成员为边界；其余目标走 `TRIM` 同一条目标派发（含 LWPOLYLINE/SPLINE/HATCH/椭圆）；一条事务/一步撤销；无交互边界提示（全局范围）。 |
| 147 | `BURST` | 完整实现 | Explodes selected blocks, preserving the block layer and converting attribute values to text objects. | 完整实现：一级 EXPLODE + 值转 TEXT（含常量）；一条事务/一步撤销。 |
| 148 | `BVHIDE` | 部分实现 | Makes objects invisible in the current visibility state or all visibility states in a dynamic block definition. | 具名拒绝（`bvhide.unsupported`）：本构建无按可见性状态隐藏实体的 API。 |
| 149 | `BVSHOW` | 部分实现 | Makes objects visible in the current visibility state or all visibility states in a dynamic block definition. | 具名拒绝（`bvshow.unsupported`）：本构建无按可见性状态显示实体的 API。 |
| 150 | `-BVSTATE` | 部分实现 | At the command prompt, creates, sets, or deletes a visibility state in a dynamic block. | 只读：同 `BVSTATE`，使用 `-bvstate.*` 诊断码；无 INSERT 报 `-bvstate.no_selection`，无状态报 `-bvstate.not_set`；不设置状态。 |
| 151 | `BVSTATE` | 部分实现 | Creates, sets, or deletes a visibility state in a dynamic block. | 只读：每个选中 INSERT 的活动动态块可见性状态（`bvstate.report`）；无 INSERT 报 `bvstate.no_selection`，无状态报 `bvstate.not_set`；不设置状态/不写库/不升修订。 |
| 152 | `CAL` | 部分实现 | Evaluates mathematical and geometric expressions at the Command prompt or within a command. | 具名拒绝（`cal.unsupported`）：未实现表达式求值器；不写图。 |
| 153 | `CAMERA` | 部分实现 | Sets a camera and target location to create and save a 3D perspective view of objects. | 真实视图工具：两点捕获（眼睛、目标）设透视相机；`CAMERA TWO-POINT` 放平当前透视相机；只改视图、记 `ZOOM PREVIOUS`。Walk 具名拒绝。 |
| 154 | `CDORDER` | 已实现 | Arranges the drawing order of selected objects by their color number. | 按颜色索引升序、逐绘制顺序范围（模型空间/各图纸布局/各块定义）重排；空选择=全图；一条事务/一步撤销；无对话框（全局范围）。 |
| 155 | `CENTERDISASSOCIATE` | 部分实现 | Removes associativity of center marks or centerlines from objects they define. | 具名拒绝（`centerdisassociate.unsupported: center marks/centerlines are not modeled, so associativity/reset has nothing to edit`）。 |
| 156 | `CENTERLINE` | 完整实现 | Creates centerline geometry associated with selected lines and linear polyline segments. | 恰好两条平行直线之间创建一条中间直线，覆盖投影重叠；`EXTENSION <d>`/`GAP <d>` 可调；一条事务/一步撤销；产出普通 `LINE`（非关联，声明边界）。 |
| 157 | `CENTERMARK` | 完整实现 | Creates an associative, cross-shaped mark at the center of a selected circle or arc. | 每个选中圆/圆弧圆心两条交叉直线；默认臂长=半径 10%，`ARM <d>`/`<factor>x` 可配；一条事务/一步撤销；产出普通 `LINE`（非关联，声明边界）。 |
| 158 | `CENTERREASSOCIATE` | 部分实现 | Associates or reassociates a center mark or centerline object to selected objects. | 具名拒绝（`centerreassociate.unsupported: center marks/centerlines are not modeled, so associativity/reset has nothing to edit`）。 |
| 159 | `CENTERRESET` | 部分实现 | Resets the centerlines to the current value specified in the CENTEREXE system variable. | 具名拒绝（`centerreset.unsupported: center marks/centerlines are not modeled, so associativity/reset has nothing to edit`）。 |
| 160 | `CHAMFER` | 已实现 | Bevels or chamfers the edges of two 2D objects or the adjacent faces of a 3D solid. | `Distance`/`Angle`/`Method`/`Trim`/No-Trim/`Polyline` 全顶点；双零距离/角度=仅延伸相交；`Angle=0` 且距离>0 按名拒绝；`Multiple`/命令内 `Undo` 属逐选项提示全局范围；负距离按名拒绝 |
| 161 | `CHAMFEREDGE` | 部分实现 | Bevels the edges of 3D solids and surfaces. | 一次 **一条或多条边** 拾取的真实编辑（Round 61）：当前选择须为恰好一个精确 `AcDb3dSolid`（面引用折叠到所属 body；实例/块引用、非模型空间、非精确 payload 按 `chamferedge.*` 拒绝）；命令启动后**循环拾取边**，每次拾取把像素命中点 `PickHit.point` 存为一个边种子（**不是**工作平面投影，命中必须是所选 body），`Enter`（或右键）完成并按拾取顺序把种子依次应用到**演化中的 B-rep**（每次内核按自身容差选最近共享直线边），全部成功才提交为**一条事务**的原地替换（同一实体 id/type key/layer/space/显示属性，一次 revision、一步撤销/redo 对称）；**任一条边失败/不匹配则整条命令零写入**（先在局部副本上模拟，拒绝原因按名透传，无部分应用）；一次命令最多 32 条边，超过按 `chamferedge.edge_budget` 拒绝（捕获层拒绝第 33 次拾取：`draw kind 'chamferedge' has reached its maximum of 32 edge picks`）；两个种子坐标相同按 `chamferedge.duplicate_seed` 拒绝；倒角距离仍取 `chamferDistanceA/B`（两者须 `> 0`；`0/0` 默认按 `chamferedge.distance_invalid` 拒绝）；每条边一个 `chamferedge.applied` 诊断（单次拾取的旧 `SolidEdgeSeed` payload 与单边诊断逐字不变）。无子边身份/边高亮/预览、无逐边距离/变半径、无 NURBS 圆角；曲面体现在能 lift；合成 seam 被跳过（rim 拾取 `solid.edge_not_found`；两个不同面共享的光滑 seam 仍 `solid.chamfer_failed`，谓词级钉住）。证据仅 Linux 契约（合成 `cad-app`/`cad-host` + 真实内核 `solid_command`），GPU/像素/非 Linux **NOT VERIFIED**。 |
| 162 | `CHANGE` | 部分实现 | Changes the properties of existing objects. | 真实编辑：与 `CHPROP` 相同的 typed 属性列表（layer/color/linetype/lineweight/transparency）；一条事务/一步撤销；AutoCAD 的 change-point 分支与交互提示未实现。 |
| 163 | `CHECKSTANDARDS` | 部分实现 | Checks the current drawing for standards violations. | 具名拒绝（`checkstandards.unsupported: this build has no CAD standards (DWS) model`）。 |
| 164 | `CHPROP` | 完整实现 | Changes the properties of an object. | typed 属性列表（layer/color/linetype/lineweight/transparency），与 `SETENTITYPROPERTY` 同一语法/应用器；模型与图纸空间直取实体；未建模属性（text/thickness/material/plot style/linetype scale）按名拒绝；一条事务/一步撤销；无交互提示（全局交互范围）。 |
| 165 | `CHSPACE` | 完整实现 | On a layout, transfers selected objects between model space and paper space. | 模型↔图纸按**活动视口已解析变换**（`to_paper`/`to_model`，与显示同一解析）改写几何并重指 space，一条事务/一步撤销；无选择/无图纸/无可用视口/视口实体/跨空间混合选择/块内成员/无法精确变换的种类（`MULTILEADER`/`SHAPE`/`OPAQUE`/`COMPOUND`）/标注（本构建无关联模型，无法排除跨空间依赖）逐条具名拒绝且不写 |
| 166 | `CHURLS` | 部分实现 | Provides a method to edit a previously attached URL for selected objects. | 具名拒绝（`churls.unsupported: this build has no hyperlink storage model`）。 |
| 167 | `CIRCLE` | 已实现 | Creates a circle. | — |
| 168 | `CLASSICGROUP` | 部分实现 | Opens the legacy Object Grouping dialog box. | chrome 面板：列出文档持久编组（`tables/groups.json`）与成员实体 id，行聚焦/展开/关闭；面板无 create/delete/rename/add/remove 控件，“按组选择成员”因无宿主替换选择路径仍禁用 |
| 169 | `CLASSICIMAGE` | 部分实现 | Manages referenced image files in the current drawing. | chrome 面板：只读列出 IMAGE 实体（id/空间/file key/pixels/可见/clip 摘要），行聚焦/关闭；attach/clip/adjust 仍是独立命令 |
| 170 | `CLASSICINSERT` | 已实现 | Inserts a block or drawing into the current drawing using the classic version of the INSERT command. | chrome 面板：列出真实块定义（名称/成员数/基点），插入动作走既有 `INSERT` 点位+名称流程（面板在宿主确认文字步后提交块名）；无块元数据的定义不可插入（不伪造基点） |
| 171 | `CLASSICLAYER` | 部分实现 | Opens the legacy Layer Properties Manager. | chrome 本地选择子：打开现有图层面板；紧凑布局像 LAYER 一样拒绝。 |
| 172 | `CLASSICXREF` | 部分实现 | Manages referenced drawing files in the current drawing. | 真实只读外部参照报告 + chrome 面板（`cad_status.references` 的 name/status/reason），行聚焦/关闭/Esc；attach/detach/reload 仍按名拒绝 |
| 173 | `CLEANSCREENOFF` | 部分实现 | Restores the state of the display before CLEANSCREENON was used. | chrome 本地选择子：显式退出 clean-screen；只恢复 chrome 可见性，不重开各面板 |
| 174 | `CLEANSCREENON` | 部分实现 | Clears the screen of toolbars and dockable windows, excluding the command window. | chrome 本地选择子：显式进入 clean-screen；只隐藏 chrome，不记录各面板的独立开关 |
| 175 | `CLIP` | 完整实现 | Crops selected objects such as blocks, external references, images, viewports, and underlays to a specified boundary. | `RECT`/`POLY`/`ON`/`OFF`/`DELETE`，分派到既有 `IMAGECLIP`/`XCLIP` 写路径，一条事务/一步撤销；块多边形裁剪按名拒绝（表示层只画矩形）；旋转/倾斜参照沿用 XCLIP 的具名拒绝；底图裁剪未建模。 |
| 176 | `CLIPIT` | 完整实现 | Clips xrefs or images with lines and curves. | 预选择 1 个图像目标 + 闭合边界（LINE/ARC/LWPOLYLINE，复用 JOIN 链 + VPCLIP 多边形校验），一条事务/一步撤销；开放/自交/退化/非凸/多目标/无边界具名拒绝；块参照目标按名拒绝（用 `CLIP RECT`）。 |
| 177 | `CLOSE` | 部分实现 | Closes the current drawing. | 只关闭当前唯一文档并回到开始页；无未保存修改提示/保存确认（项目没有 dirty 模型），无多文档/CLOSEALL。 |
| 178 | `CLOSEALL` | 部分实现 | Closes all currently open drawings. | 具名拒绝（`closeall.single_document`）：本构建只有一个文档；请用 CLOSE。 |
| 179 | `CLOSEALLOTHER` | 部分实现 | Closes all other open drawings, except the current drawing. | 具名拒绝（`closeallother.single_document`）：只存在一个文档。 |
| 180 | `-COLOR` | 完整实现 | Sets the color for new objects from the Command prompt. | 与 `COLOR` 同一解析器/同一 dispatch：`<0..=256>`/`BYLAYER`/`BYNAME`/`BYBLOCK` 写会话令牌，裸形式报告；拒绝码相同 |
| 181 | `COLOR` | 完整实现 | Sets the color for new objects. | `<0..=256>` 或 `BYLAYER`/`BYNAME`/`BYBLOCK` 写会话令牌（`color.set`，无库写/无撤销），裸命令报告（`color.report`）；新实体经创建漏斗写入该 ACI（`256` = ByLayer 保持原样）；越界/非颜色词分别 `color.invalid_value`/`color.invalid_argument`；React 命令行同样放行（域判定留在宿主） |
| 182 | `COMMANDLINE` | 部分实现 | Displays the Command window. | chrome 本地选择子：显示并聚焦命令行。 |
| 183 | `COMMANDLINEHIDE` | 部分实现 | Hides the Command window. | chrome 本地选择子：隐藏命令行（与状态栏开关同一状态）。 |
| 184 | `COMMANDMACROS` | 部分实现 | Opens the Command Macros palette from which you can manage and use command macro recommendations. | 具名拒绝（`commandmacros.unsupported: this build has no command-macro palette model`）。 |
| 185 | `COMMANDMACROSCLOSE` | 部分实现 | Closes the Command Macros palette. | 具名拒绝（`commandmacrosclose.unsupported: this build has no command-macro palette model`）。 |
| 186 | `-COMPARE` | 部分实现 | At the Command prompt, compares a specified drawing to the current drawing. | 具名拒绝（`-compare.unsupported: this build has no drawing-compare/diff model`）。 |
| 187 | `COMPARE` | 部分实现 | Compares a specified drawing file with the current drawing file, highlighting the differences with color within revision clouds. | 具名拒绝（`compare.unsupported: this build has no drawing-compare/diff model`）。 |
| 188 | `COMPARECLOSE` | 部分实现 | Closes the DWG Compare toolbar and ends the comparison. | 具名拒绝（`compareclose.unsupported: this build has no drawing-compare/diff model`）。 |
| 189 | `COMPAREEXPORT` | 部分实现 | Exports the results of the comparison into a new drawing file, called a snapshot drawing. | 具名拒绝（`compareexport.unsupported: this build has no drawing-compare/diff model`）。 |
| 190 | `COMPAREIMPORT` | 部分实现 | Imports objects from the compared drawing into the current drawing. | 具名拒绝（`compareimport.unsupported: this build has no drawing-compare/diff model`）。 |
| 191 | `COMPAREINFO` | 部分实现 | Provides a way to insert or copy the property information about the two compared drawing files. | 具名拒绝（`compareinfo.unsupported: this build has no drawing-compare/diff model`）。 |
| 192 | `COMPILE` | 部分实现 | Compiles shape files and PostScript font files into SHX files. | 具名拒绝（`compile.unsupported: this build has no SHX shape/font compiler or loader`）。 |
| 193 | `CONE` | 完整实现 | Creates a 3D solid cone. | 完整实现：显式三点 + typed 底面 Radius/Diameter/2P + Top radius（plan 基面取会话 `ELEV`）→ `AcDb3dSolid`；上下半径相等按 `cone.equal_radii` 拒绝；一条事务/一步撤销。 |
| 194 | `CONSTRAINTBAR` | 部分实现 | Displays or hides the geometric constraints on an object. | 具名拒绝（`constraintbar.unsupported`）：无约束模型。 |
| 195 | `CONSTRAINTSETTINGS` | 部分实现 | Controls the display of geometric constraints on constraint bars. | 具名拒绝（`constraintsettings.unsupported`）：无约束模型。 |
| 196 | `CONVERT` | 部分实现 | Converts "legacy" 2D polylines and hatches for use with later product releases. | 具名拒绝（`convert.unsupported`）：通用对象转换未实现。 |
| 197 | `CONVERTCTB` | 部分实现 | Converts a color-dependent plot style table (CTB) to a named plot style table (STB). | 具名拒绝（`convertctb.unsupported`）：CTB 转换未实现（无 CTB/STB 模型）。 |
| 198 | `CONVERTOLDLIGHTS` | 部分实现 | Converts lights created in previous drawing file formats to the current format. | 具名拒绝（`convertoldlights.unsupported: this build has no legacy light/material conversion model`）。 |
| 199 | `CONVERTOLDMATERIALS` | 部分实现 | Converts older materials to use the current materials format. | 具名拒绝（`convertoldmaterials.unsupported: this build has no legacy light/material conversion model`）。 |
| 200 | `CONVERTPOLY` | 部分实现 | Converts 2D polylines between the "legacy" heavy and optimized lightweight formats. | 只读报告（`convertpoly.single_representation`）：本构建只存一种 `LWPOLYLINE` 表示，无旧式多段线可转换。 |
| 201 | `CONVERTPSTYLES` | 部分实现 | Converts the current drawing to either named or color-dependent plot styles. | 具名拒绝（`convertpstyles.unsupported`）：打印样式转换未实现（无 CTB/STB 模型）。 |
| 202 | `CONVTOMESH` | 部分实现 | Converts 3D objects such as polygon meshes, surfaces, and solids to mesh objects. | 有界转换（Round 62）：选中模型空间整 3D 实体 → 新 `AcDbSubDMesh` 行（显示三角网格优先，空显示缓存由共享 tessellator 从精确 B-Rep 三角化）；删除源实体并保留 layer/space/显示属性/draw_order，一条事务/一步撤销；纯网格 `convtomesh.already_mesh` 空操作；无网格/不完整三角化 `convtomesh.no_tessellation`、线体 `convtomesh.wire_body`、超 200000 三角/600000 顶点 `convtomesh.budget`（零写入不截断）、非实体/块成员/子元素/纸面/foreign 按名拒绝零写入；结果永不写回精确 B-Rep；`CONVTONURBS`/`CONVTOSOLID` 仍具名拒绝。 |
| 203 | `CONVTONURBS` | 部分实现 | Converts 3D solids and surfaces into NURBS surfaces. | 具名拒绝（`convtonurbs.unsupported: 3D solids, surfaces and meshes are not modeled`）。 |
| 204 | `CONVTOSOLID` | 部分实现 | Converts eligible 3D objects to 3D solids. | 具名拒绝（`convtosolid.unsupported: 3D solids, surfaces and meshes are not modeled`）。 |
| 205 | `CONVTOSURFACE` | 部分实现 | Converts objects to 3D surfaces. | 具名拒绝（`convtosurface.unsupported: 3D solids, surfaces and meshes are not modeled`）。 |
| 206 | `COORDINATIONMODELATTACH` | 部分实现 | Inserts references to coordination models such as NWD and NWC Navisworks files. | 具名拒绝（`coordinationmodelattach.unsupported: this build has no Navisworks coordination-model attachment model`）。 |
| 207 | `COPY` | 已实现 | Copies objects a specified distance in a specified direction. | — |
| 208 | `COPYBASE` | 部分实现 | Copies selected objects to the Clipboard along with a specified base point. | 应用内剪贴板 + 基点；不是 OS 剪贴板，不跨应用 |
| 209 | `COPYCLIP` | 部分实现 | Copies selected objects to the Clipboard. | 应用内剪贴板；不是 OS 剪贴板，不跨应用 |
| 210 | `COPYFROMTRACE` | 部分实现 | Copies objects from a trace into the drawing. | 具名拒绝（`copyfromtrace.unsupported: this build has no collaboration trace model`）。 |
| 211 | `COPYHIST` | 部分实现 | Copies the text in the command line history to the Clipboard. | 界面 chrome 本地复制（R63）：有文档时复制 F2 命令历史窗口的同一文本到系统剪贴板（写入被拒/不可用/空历史均不假成功）；宿主直连仍报告 `copyhist.not_tracked`（会话不存历史文本）。 |
| 212 | `COPYLINK` | 部分实现 | Copies the current view to the Clipboard for linking to other OLE applications. | 具名拒绝（`copylink.unsupported: OLE/clipboard linking is owned by the host`）。 |
| 213 | `COPYM` | 部分实现 | Copies multiple objects with Repeat, Array, Divide and Measure options. | 具名拒绝（`copym.unsupported: this build has no multi-copy (Repeat/Array/Divide/Measure) session model`）。 |
| 214 | `-COPYTOLAYER` | 部分实现 | Copies one or more objects to another layer from the Command prompt. | 真实编辑：同 COPYTOLAYER，命令行拼写；一条事务/一步撤销。 |
| 215 | `COPYTOLAYER` | 部分实现 | Copies one or more objects to another layer. | 真实编辑：首个选中实体图层为目标，其余实体以新 id 复制到该层；原实体不变；一条事务/一步撤销；无图层提示。 |
| 216 | `COUNT` | 完整实现 | Counts and highlights the instances of the selected object in the drawing. | 模型空间**顶层**对象计数（含块成员排除），读取当前选择但不改动它、不升 revision、不入撤销；既有两条测试已逐句钉住该边界 |
| 217 | `COUNTAREA` | 部分实现 | Defines the area to count the instances of an object or block. | 具名拒绝（`countarea.unsupported: this build has no object-count session model`）。 |
| 218 | `COUNTAREACLOSE` | 部分实现 | Cancels the count selection area. | 具名拒绝（`countareaclose.unsupported: this build has no object-count session model`）。 |
| 219 | `COUNTCLOSE` | 部分实现 | Closes the Count toolbar and exits the count. | 具名拒绝（`countclose.unsupported: this build has no object-count session model`）。 |
| 220 | `COUNTFIELD` | 部分实现 | Creates a field that's set to the value of the current count. | 具名拒绝（`countfield.unsupported: this build has no object-count session model`）。 |
| 221 | `COUNTLIST` | 部分实现 | Opens the Count palette to display and manage the counted blocks. | 具名拒绝（`countlist.unsupported: this build has no object-count session model`）。 |
| 222 | `COUNTLISTCLOSE` | 部分实现 | Closes the Count palette. | 具名拒绝（`countlistclose.unsupported: this build has no object-count session model`）。 |
| 223 | `COUNTNAVNEXT` | 部分实现 | Zooms to the next object in the count result. | 具名拒绝（`countnavnext.unsupported: this build has no object-count session model`）。 |
| 224 | `COUNTNAVPREV` | 部分实现 | Zooms to the previous object in the count result. | 具名拒绝（`countnavprev.unsupported: this build has no object-count session model`）。 |
| 225 | `COUNTTABLE` | 部分实现 | Inserts a table containing the block names and the corresponding count of each block in the drawing. | 具名拒绝（`counttable.unsupported: this build has no object-count session model`）。 |
| 226 | `CUI` | 部分实现 | Manages the customized user interface elements in the product. | 具名拒绝（`cui.unsupported: this build has no CUIx customization model`）。 |
| 227 | `CUIEXPORT` | 部分实现 | Exports customized settings from the main CUIx file to an enterprise or partial CUIx file. | 具名拒绝（`cuiexport.unsupported: this build has no CUIx customization model`）。 |
| 228 | `CUIIMPORT` | 部分实现 | Imports customized settings from an enterprise or partial CUIx file to the main CUIx file. | 具名拒绝（`cuiimport.unsupported: this build has no CUIx customization model`）。 |
| 229 | `CUILOAD` | 部分实现 | Loads a customization file (CUIx). | 具名拒绝（`cuiload.unsupported: this build has no CUIx customization model`）。 |
| 230 | `CUIUNLOAD` | 部分实现 | Unloads a CUIx file. | 具名拒绝（`cuiunload.unsupported: this build has no CUIx customization model`）。 |
| 231 | `CUSTOMIZE` | 部分实现 | Customizes tool palettes and tool palette groups. | 具名拒绝（`customize.unsupported: this build has no tool-palette customization model`）。 |
| 232 | `CUTBASE` | 部分实现 | Copies selected objects to the Clipboard, along with a specified base point, and removes them from the drawing. | 应用内剪贴板 + 基点；不是 OS 剪贴板，不跨应用 |
| 233 | `CUTCLIP` | 部分实现 | Copies selected objects to the Clipboard and removes them from the drawing. | 应用内剪贴板；不是 OS 剪贴板，不跨应用 |
| 234 | `CVADD` | 部分实现 | Adds control vertices to NURBS surfaces and splines. | 具名拒绝（`cvadd.unsupported: NURBS control-vertex editing is not modeled`）。 |
| 235 | `CVHIDE` | 部分实现 | Turns off the display of control vertices for all NURBS surfaces and curves. | 具名拒绝（`cvhide.unsupported: NURBS control-vertex editing is not modeled`）。 |
| 236 | `CVREBUILD` | 部分实现 | Rebuilds the shape of NURBS surfaces and curves. | 具名拒绝（`cvrebuild.unsupported: NURBS control-vertex editing is not modeled`）。 |
| 237 | `CVREMOVE` | 部分实现 | Removes control vertices from NURBS surfaces and curves. | 具名拒绝（`cvremove.unsupported: NURBS control-vertex editing is not modeled`）。 |
| 238 | `CVSHOW` | 部分实现 | Displays the control vertices for specified NURBS surfaces or curves. | 具名拒绝（`cvshow.unsupported: NURBS control-vertex editing is not modeled`）。 |
| 239 | `CYLINDER` | 完整实现 | Creates a 3D solid cylinder. | 完整实现：显式三点 + typed 底面 Radius/Diameter/2P（plan 基面取会话 `ELEV`）→ `AcDb3dSolid`；一条事务/一步撤销；交互提示属 ADR 全局范围。 |
| 240 | `-DATAEXTRACTION` | 部分实现 | Extracts data as specified in an existing attribute extraction template (BLK) file or data extraction (DXE or DXEX) file. | 具名拒绝（`-dataextraction.unsupported: this build has no data-extraction/attribute-template model`）。 |
| 241 | `DATAEXTRACTION` | 部分实现 | Extracts drawing data and merges data from an external source to a data extraction table or external file. | 具名拒绝（`dataextraction.unsupported: this build has no data-extraction/attribute-template model`）。 |
| 242 | `DATALINK` | 部分实现 | Displays the Data Link dialog box. | 具名拒绝（`datalink.unsupported: this build has no external data-link model`）。 |
| 243 | `DATALINKUPDATE` | 部分实现 | Updates data to or from an established external data link. | 具名拒绝（`datalinkupdate.unsupported: this build has no external data-link model`）。 |
| 244 | `DBCCLOSE` | 部分实现 | Closes the Select Data Object dialog box (dbConnect Manager). | 具名拒绝（`dbcclose.unsupported: this build has no dbConnect/external database model`）。 |
| 245 | `DBCCONFIGURE` | 部分实现 | Opens the Configure a Data Source dialog box (dbConnect Manager) | 具名拒绝（`dbcconfigure.unsupported: this build has no dbConnect/external database model`）。 |
| 246 | `DBCDEFINELLT` | 部分实现 | Opens the Select a Database Object dialog box. | 具名拒绝（`dbcdefinellt.unsupported: this build has no dbConnect/external database model`）。 |
| 247 | `DBCDEFINELT` | 部分实现 | Opens the Select Data Object Dialog Box (dbConnect Manager) | 具名拒绝（`dbcdefinelt.unsupported: this build has no dbConnect/external database model`）。 |
| 248 | `DBCONNECT` | 部分实现 | Provides an interface to external database tables. | 具名拒绝（`dbconnect.unsupported: this build has no dbConnect/external database model`）。 |
| 249 | `DBLIST` | 完整实现 | Lists database information for each object in the drawing. | 只读列出模型空间、各图纸布局与各块定义内的全部实体（id/handle/type/layer/space/draw order）；块成员单独成行并标注 `Block(<name>)`；XDATA/扩展字典/字典/代理对象不保留并按名报告；无事务/修订/历史。 |
| 250 | `DCALIGNED` | 部分实现 | Constrains the distance between two points on different objects. | 具名拒绝（`dcaligned.unsupported`）：本构建无尺寸约束模型。 |
| 251 | `DCANGULAR` | 部分实现 | Constrains the angle between line or polyline segments, the angle swept out by an arc or a polyline arc segment, or the angle between three points on objects. | 具名拒绝（`dcangular.unsupported`）：本构建无尺寸约束模型。 |
| 252 | `DCCONVERT` | 部分实现 | Converts associative dimensions to dimensional constraints. | 具名拒绝（`dcconvert.unsupported`）：本构建无尺寸约束模型。 |
| 253 | `DCDIAMETER` | 部分实现 | Constrains the diameter of a circle or an arc. | 具名拒绝（`dcdiameter.unsupported`）：本构建无尺寸约束模型。 |
| 254 | `DCDISPLAY` | 部分实现 | Displays or hides the dynamic constraints associated with a selection set of objects. | 具名拒绝（`dcdisplay.unsupported`）：本构建无尺寸约束模型。 |
| 255 | `DCFORM` | 部分实现 | Specifies whether the dimensional constraint being created is dynamic or annotational. | 具名拒绝（`dcform.unsupported`）：本构建无尺寸约束模型。 |
| 256 | `DCHORIZONTAL` | 部分实现 | Constrains the X distance between points on an object, or between two points on different objects. | 具名拒绝（`dchorizontal.unsupported`）：本构建无尺寸约束模型。 |
| 257 | `DCLINEAR` | 部分实现 | Creates a horizontal, vertical, or rotated constraint based on the locations of the extension line origins and the dimension line. | 具名拒绝（`dclinear.unsupported`）：本构建无尺寸约束模型。 |
| 258 | `DCRADIUS` | 部分实现 | Constrains the radius of a circle or an arc. | 具名拒绝（`dcradius.unsupported: this build has no dimensional-constraint model`）。 |
| 259 | `DCVERTICAL` | 部分实现 | Constrains the Y distance between points on an object, or between two points on different objects. | 具名拒绝（`dcvertical.unsupported: this build has no dimensional-constraint model`）。 |
| 260 | `DELAY` | 部分实现 | Provides a timed pause within a script. | 具名拒绝（`delay.unsupported: this build has no script runner, so a timed pause has no effect`）。 |
| 261 | `DELCONSTRAINT` | 部分实现 | Removes all geometric and dimensional constraints from a selection set of objects. | 删除当前选择引用的会话关系；几何不变、无 revision/撤销步，下一次保存写入更短的关系表。 |
| 262 | `DETACHURL` | 部分实现 | Removes hyperlinks in a drawing. | 具名拒绝（`detachurl.unsupported: this build has no hyperlink storage model`）。 |
| 263 | `DETECTCLOSE` | 部分实现 | Ends the detection review. | 具名拒绝（`detectclose.unsupported: this build has no object-detection model`）。 |
| 264 | `DETECTCONVERT` | 部分实现 | Displays the Convert dialog box, which provides options to convert the detected objects and instances into blocks. | 具名拒绝（`detectconvert.unsupported: this build has no object-detection model`）。 |
| 265 | `DETECTPRIMARY` | 部分实现 | Specifies the detected instance from which a new block definition is created. | 具名拒绝（`detectprimary.unsupported: this build has no object-detection model`）。 |
| 266 | `DETECTREMOVE` | 部分实现 | Removes selected instances from the set. | 具名拒绝（`detectremove.unsupported: this build has no object-detection model`）。 |
| 267 | `DETECTREVIEWNEXT` | 部分实现 | Displays the next set of detected objects. | 具名拒绝（`detectreviewnext.unsupported: this build has no object-detection model`）。 |
| 268 | `DETECTREVIEWPREV` | 部分实现 | Displays the previous set of detected objects. | 具名拒绝（`detectreviewprev.unsupported: this build has no object-detection model`）。 |
| 269 | `DGNADJUST` | 部分实现 | Adjust the fade, contrast, and monochrome settings of a DGN underlay. | 具名拒绝（`dgnadjust.unsupported: no DGN underlay adjustment model`）。 |
| 270 | `-DGNATTACH` | 部分实现 | Attach a DGN underlay from the command line. | 具名拒绝（`-dgnattach.unsupported: DGN underlays are not implemented`）。 |
| 271 | `DGNATTACH` | 部分实现 | Inserts a DGN file as an underlay into the current drawing. | 具名拒绝（`dgnattach.unsupported: DGN underlays are not implemented`）。 |
| 272 | `DGNCLIP` | 部分实现 | Crops the display of a selected DGN underlay to a specified boundary. | 具名拒绝（`dgnclip.unsupported: no DGN underlay clip model`）。 |
| 273 | `-DGNEXPORT` | 部分实现 | At the Command prompt, creates one or more DGN files from the current drawing. | 具名拒绝（`-dgnexport.unsupported: this build has no DGN exporter`）。 |
| 274 | `DGNEXPORT` | 部分实现 | Creates one or more DGN files from the current drawing. | 具名拒绝（`dgnexport.unsupported: this build has no DGN exporter`）。 |
| 275 | `-DGNIMPORT` | 部分实现 | At the Command prompt, imports data from DGN files. | 具名拒绝（`-dgnimport.unsupported: this build has no DGN importer/exporter or mapping model`）。 |
| 276 | `DGNIMPORT` | 部分实现 | Imports the data from a DGN file into a new DWG file or the current DWG file, depending on the DGNIMPORTMODE system variable. | 具名拒绝（`dgnimport.unsupported: this build has no DGN importer/exporter or mapping model`）。 |
| 277 | `DGNLAYERS` | 部分实现 | Controls the display of layers in a DGN underlay. | 具名拒绝（`dgnlayers.unsupported: no DGN underlay layer model`）。 |
| 278 | `DGNMAPPING` | 部分实现 | Allows users to create and edit user-defined DGN mapping setups. | 具名拒绝（`dgnmapping.unsupported: this build has no DGN importer/exporter or mapping model`）。 |
| 279 | `DIGITALSIGN` | 部分实现 | Attaches a digital signature to a drawing, which is removed if an unauthorized change is made. | 具名拒绝（`digitalsign.unsupported: this build has no digital-signature model`）。 |
| 280 | `DIM` | 部分实现 | Creates multiple dimensions and types of dimensions with a single command. | 只读路由报告（`dim.available`/`dim.router_only`）：列出已实现的 `DIM*` 创建选择子；不创建标注，无交互式类型提示。 |
| 281 | `DIMALIGNED` | 已实现 | Creates an aligned linear dimension. | — |
| 282 | `DIMANGULAR` | 完整实现 | Creates an angular dimension. | 两线形式、三点形式与 **+Z 平面 Arc/Circle** 方法都由同一交互工具捕获：首步为混合步（拾弧/圆/线**或**给顶点），首次捕获决定形式，另一种捕获按 `dimangular.capture.mixed` 拒绝；Arc/Circle 由主机派生三点形式的点（Arc 圆心/起/终，Circle 圆心/首端点）；弧位置拾取选择被测扇区；折线、离面弧/圆、退化/共线/顶点位置/缺当前层按名拒绝；一条事务/一步撤销 |
| 283 | `DIMARC` | 部分实现 | Creates an arc length dimension. | 真实弧长 `Dimension`（`ArcLength`）：选中单个 ARC 或 typed `DIMARC <cx> <cy> <radius> <start_angle_deg> <end_angle_deg>`；一条事务/一步撤销；DXF/DWG `ARC_DIMENSION` 往返；具名拒绝零写入；交互拾取提示未实现；R58 选中 ARC 形式有界关联（minor 124 `assoc`，源编辑同事务重建 `dim.rebuilt`，ERASE/失效 `dim.association_lost`；导出丢弃关联并具名） |
| 284 | `DIMBASELINE` | 已实现 | Creates a linear, angular, or ordinate dimension from the baseline of the previous or selected dimension. | — |
| 285 | `DIMBREAK` | 部分实现 | Breaks or restores dimension and extension lines where they cross other objects. | **R60（Work-only）+ R62 关联断口**：恰一个线性/对齐标注 + 0/多个同空间交叉 LINE/POLYLINE/ARC/CIRCLE；XY 交点 → 固定宽 1.0 断口记录（`cad:Dimension.breaks`，`.ymodel` minor 127），显示行在断口处真实断开；R62 记录交叉来源 `sources`（minor 131）并在源 MOVE/STRETCH/GRIP/ROTATE/SCALE/参数/约束改变时同事务重算（`dimbreak.rebuilt`；ERASE/不相交/不支持类型 → 移除 + `dimbreak.source_lost`/`source_no_intersection`/`source_unsupported`；静态断口不重算；锁/冻结层跳过）；一条事务/一步撤销（`dimbreak.applied`）；仅选标注移除全部断口（`dimbreak.removed`/`dimbreak.unchanged`）；无交点/不支持对象/跨空间/非线对齐/图片显示（`dimbreak.no_intersection`/`unsupported_object`/`space`/`unsupported_kind`/`picture`）零写入；测量/文字不变；DXF/DWG 导出 `export.dimension.break_dropped` |
| 286 | `DIMCENTER` | 已实现 | Creates the non-associative center mark or the centerlines of circles and arcs. | — |
| 287 | `DIMCONSTRAINT` | 部分实现 | Applies dimensional constraints to selected objects or points on objects, or converts associative dimensions to dimensional constraints. | `[<length>]`/`ANGULAR`/`RADIUS|DIAMETER`/`HDIST|VDIST`/`COORDX|COORDY` 驱动对应尺寸；轴/坐标行持久化于 `tables/constraints.json`（minor 34），机械视图显示标签；其它尺寸类型具名拒绝。 |
| 288 | `DIMCONTINUE` | 已实现 | Creates a dimension that starts from an extension line of the previous or selected dimension. | — |
| 289 | `DIMDIAMETER` | 已实现 | Creates a diameter dimension for a circle or an arc. | R58 实体拾取 CIRCLE/ARC 形式有界关联（minor 124 `assoc`，源编辑同事务重建 `dim.rebuilt`，ERASE/失效清关联 `dim.association_lost`；DXF/DWG 导出丢弃关联并具名） |
| 290 | `DIMDISASSOCIATE` | 完整实现 | Removes associativity from selected dimensions. | **R59 真实写（Work-only）**：payload-free，当前选择为输入；对带 `assoc` 的选中维度仅清关联记录（几何/文字/样式/图层不变），非关联维度跳过并具名 `dimdisassociate.not_associative`；一条事务/一步撤销（`dimdisassociate.applied`/`cleared`）；空选择 `dimdisassociate.selection` 拒绝，无可清 `dimdisassociate.unchanged` 不建事务；Viewer 拒绝 |
| 291 | `DIMEDIT` | 部分实现 | Edits dimension text and extension lines. | 对所有选中标注 `TEXT <override>`（组 1，`<>` 占位，≤1024）或 `RESET`；一条事务/一步撤销；延伸线编辑未实现 |
| 292 | `DIMEX` | 部分实现 | Exports named dimension styles and their settings to an external file. | 具名拒绝（`dimex.unsupported`）：未建模标注样式导出文件。 |
| 293 | `DIMIM` | 部分实现 | Imports named dimension styles and their settings from an external file. | 具名拒绝（`dimim.unsupported`）：未建模标注样式导入文件。 |
| 294 | `-DIMINSPECT` | 部分实现 | From the Command prompt, adds or removes inspection information from a selected dimension. | 具名拒绝（`-diminspect.unsupported`）：同一拒绝的命令行拼写。 |
| 295 | `DIMINSPECT` | 部分实现 | Adds or removes inspection information for a selected dimension. | 具名拒绝（`diminspect.unsupported`）：标注域无检验数据。 |
| 296 | `DIMJOGGED` | 部分实现 | Creates jogged dimensions for circles and arcs. | 真实折弯大半径 `Dimension`（`LargeRadial`）：选中 CIRCLE/ARC + typed 折弯参数或显式点；一条事务/一步撤销；DXF/DWG `LARGE_RADIAL_DIMENSION` 往返；具名拒绝零写入；交互提示未实现；R58 选中 CIRCLE/ARC 形式有界关联（minor 124 `assoc`，源编辑同事务重建；导出丢弃关联并具名） |
| 297 | `DIMJOGLINE` | 部分实现 | Adds or removes a jog line on a linear or aligned dimension. | **R60（Work-only）**：恰一个线性/对齐标注；`ADD <x> <y>` 投影到尺寸线（超出 `dimjogline.outside`）并记录 `cad:Dimension.jog`（位置+高度=DIMASZ，非正回退 1.0），显示加抬高折弯符号；`REMOVE` 清除；重复 ADD 覆盖/相同 `dimjogline.unchanged`；一条事务/一步撤销（`dimjogline.applied`）；测量/文字不变；图片显示 `dimjogline.picture`；`.ymodel` minor 127；DXF/DWG 导出 `export.dimension.jog_dropped` |
| 298 | `DIMLINEAR` | 已实现 | Creates a linear dimension. | — |
| 299 | `DIMORDINATE` | 已实现 | Creates ordinate dimensions. | — |
| 300 | `DIMOVERRIDE` | 部分实现 | Controls overrides of system variables used in selected dimensions. | 闭集的实体快照变量（含 `DimensionTextFormat` 的容差/极限、换算单位、角度与单位/分数格式变量）；未知变量/仅表变量/坏值/越域值分别具名拒绝；覆盖重新合成显示文本；一条事务/一步撤销；不改样式表 |
| 301 | `DIMRADIUS` | 已实现 | Creates a radius dimension for a circle or an arc. | R58 实体拾取 CIRCLE/ARC 形式有界关联（minor 124 `assoc`，源编辑同事务重建 `dim.rebuilt`，ERASE/失效清关联 `dim.association_lost`；DXF/DWG 导出丢弃关联并具名） |
| 302 | `DIMREASSOC` | 完整实现 | Restores the measured value to overridden or modified dimension text. | 真实写：预选中带文字覆盖的标注清除覆盖（`DIMEDIT` 组 1 同一字段）恢复测量值，`dimreassoc.restored` 逐实体报告；无覆盖者 `dimreassoc.no_override` 不写；非标注 `dimreassoc.not_dimension` 写入前拒绝整批；一条事务/一步撤销，无可写时不建事务；Work-only；R58 保持既有行为并保留已有有界关联记录 |
| 303 | `DIMREASSOCIATE` | 完整实现 | Associates or reassociates selected dimensions to objects or points on objects. | R58 真实写：payload-free，预选恰好一个标注 + 一个模型空间 CIRCLE/ARC；按子类型锚点挂载有界关联并重建定义/显示/测量（保留样式/图层/文字覆盖/对齐）；`dimreassociate.applied`+`associated`，已一致 `dimreassociate.unchanged` 不写；数量/类型/不可关联/源帧失败写前拒绝；一条事务/一步撤销；Work-only；完整对象关联图属全局范围 |
| 304 | `DIMREGEN` | 完整实现 | Updates the locations of all associative dimensions. | **R59 真实写（Work-only）**：payload-free；对当前文档所有带 `assoc` 的维度按当前源 CIRCLE/ARC 重建定义/显示/测量（一条事务/一步撤销），逐维度 `dim.rebuilt` + 汇总 `dim.regen`；源缺失/失效仅清关联、保留旧几何/文字（`dim.association_lost`）；无关联 `dimregen.none`、已最新 `dimregen.unchanged`；Viewer 拒绝 |
| 305 | `DIMROTATED` | 已实现 | Creates a rotated linear dimension. | 三点拾取或对象选择 + 会话 `dimRotation` 角度 + 可选文字覆盖；非关联；一条事务/一步撤销；交互角度/对象提示属全局范围 |
| 306 | `DIMSPACE` | 已实现 | Adjusts the spacing between linear dimensions or angular dimensions. | 首个线性/对齐/角度标注为基准；显式间距（`0` = 对齐）或 Auto = **2 × 基准样式文字高度**；角度标注按同心弧半径步进；模型空间；关联重排属全局范围 |
| 307 | `-DIMSTYLE` | 完整实现 | At the Command prompt, creates and modifies dimension styles. | `DIMSTYLE` 的命令行拼写：同一解析器与同一处理器，七个选项（`LIST`/`CURRENT`/`SET`/`NEW`/`MODIFY`/`RENAME`/`DELETE`）逐项测试证明无第二条路径 |
| 308 | `DIMSTYLE` | 完整实现 | Creates and modifies dimension styles. | `LIST`/`CURRENT` 报告存储行；`SET <name>` 写会话当前样式（只影响**新**建标注）、`NEW <name>`（以**存储的** `Standard` 或指定基准为模板）、`RENAME`、`DELETE`、`MODIFY <var> <value>` 都真写样式表（`apply_dim_style_change`，一条记录/一次修订；重拼写为权威空操作；`Standard` 不可删）；被已存标注快照引用的行不可改名（`dimstyle.in_use`）；**非追溯**（ADR-0017）：既有标注保留解析快照并在诊断中说明；行内没有的字段按名拒绝；SAVE→OPEN 往返有测试 |
| 309 | `DIMTEDIT` | 部分实现 | Moves and rotates dimension text and relocates the dimension line. | `MOVE`/`LEFT`/`RIGHT`/`CENTER`/`HOME`/`ANGLE`；Left/Right/Center 同时移动锚点并设置字形级 `h_align`（仅线性/对齐/半径/直径）；Angle 固定文字中心，`0` 复位；一条事务/一步撤销；角/坐标标注 justify 与 Oblique 未实现 |
| 310 | `DIST` | 已实现 | Measures the distance and angle between two points. | — |
| 311 | `DISTANTLIGHT` | 部分实现 | Creates a distant light. | 具名拒绝（`distantlight.unsupported: 3D light objects are not modeled`）。 |
| 312 | `DIVIDE` | 已实现 | Creates evenly spaced point objects or blocks along the length or perimeter of an object. | `LINE`/`ARC`/`CIRCLE`/`SPLINE`/`ELLIPSE`（含椭圆弧）/含 bulge 折线，按**等弧长**；开放 `N−1`、闭合 `N`；块对齐 Yes/No |
| 313 | `DONUT` | 完整实现 | Creates a filled circle or a wide ring. | 类型化 `DONUT <cx> <cy> <inner> <outer>`；用 SOLID 三角网格路径建填充圆盘（inner=0）或环（inner>0）；一条事务/一步撤销；无中心拾取提示 |
| 314 | `DOWNLOADMANAGER` | 部分实现 | Reports the status of the of the current download. | 具名拒绝（`downloadmanager.unsupported: this build has no download-manager model`）。 |
| 315 | `DRAGMODE` | 部分实现 | Controls the way dragged objects are displayed. | 会话令牌 `dragmode`（默认 ON）；渲染器不消费，无拖动预览。 |
| 316 | `DRAWINGRECOVERY` | 部分实现 | Displays a list of drawing files that can be recovered after a program or system failure. | 具名拒绝（`drawingrecovery.unsupported: this build has no drawing-recovery manager model`）。 |
| 317 | `DRAWINGRECOVERYHIDE` | 部分实现 | Closes the Drawing Recovery Manager. | 具名拒绝（`drawingrecoveryhide.unsupported: this build has no drawing-recovery manager model`）。 |
| 318 | `DRAWORDER` | 完整实现 | Changes the draw order of images and other objects. | `FRONT`/`BACK`/`ABOVE`/`BELOW`；按 `SpaceId` 逐范围先规划后写入，范围内保持相对顺序，耗尽 `draworder.order_exhausted` 整批拒绝；跨范围参照 `draworder.reference_scope`；一条事务/一步撤销 |
| 319 | `DSETTINGS` | 部分实现 | Sets grid and snap, polar and object snap tracking, object snap modes, Dynamic Input, and Quick Properties. | chrome 本地选择子：打开现有 Options 对话框（Drafting 页），不读写图纸。 |
| 320 | `DVIEW` | 部分实现 | Defines parallel projection or perspective views by using a camera and target. | 具名拒绝（`dview.unsupported: this build has no 3D camera/target view model`）。 |
| 321 | `DWFADJUST` | 部分实现 | Adjust the fade, contrast, and monochrome settings of a DWF or DWFx underlay. | 具名拒绝（`dwfadjust.unsupported: this build has no DWF/DWFx underlay or export model`）。 |
| 322 | `-DWFATTACH` | 部分实现 | From the Command prompt, attach a DWF underlay. | 具名拒绝（`-dwfattach.unsupported: this build has no DWF/DWFx underlay or export model`）。 |
| 323 | `DWFATTACH` | 部分实现 | Inserts a DWF or DWFx file as an underlay into the current drawing. | 具名拒绝（`dwfattach.unsupported: this build has no DWF/DWFx underlay or export model`）。 |
| 324 | `DWFCLIP` | 部分实现 | Crops the display of a selected DWF or DWFx underlay to a specified boundary. | 具名拒绝（`dwfclip.unsupported: this build has no DWF/DWFx underlay or export model`）。 |
| 325 | `DWFFORMAT` | 部分实现 | Sets the default format to DWF or DWFx for output in specific commands. | 只读能力报告（`dwfformat.not_supported`）：本构建不导出 DWF/DWFx；请用 PLOT 输出 SVG/PDF。 |
| 326 | `DWFLAYERS` | 部分实现 | Controls the display of layers in a DWF or DWFx underlay. | 具名拒绝（`dwflayers.unsupported: this build has no DWF/DWFx underlay or export model`）。 |
| 327 | `DWGCONVERT` | 部分实现 | Converts drawing format version for selected drawing files. | 具名拒绝（`dwgconvert.unsupported: batch DWG conversion is not implemented`）。 |
| 328 | `DWGLOG` | 部分实现 | Creates and maintains an individual log file for each drawing file as it is accessed. | 会话令牌（默认关）：翻转 `dwglog`；无日志文件、不写图/不升修订。 |
| 329 | `DWGPROPS` | 完整实现 | Sets and displays the file properties of the current drawing. | 报告文档 id/修订/实体数 + 标题/作者/主题/关键字/注释/自定义属性；`DWGPROPS <field> <text>` / `CUSTOM <name> <text>` 写 `document.json` → `variables.metadata`，空值清除，一条 revision / header-only `ChangeSet` / 无 undo patch；`.ymodel` 快照往返有契约；无对话框（全局范围），DXF/DWG 导出器不携带摘要信息。 |
| 330 | `DXBIN` | 部分实现 | Imports an AutoCAD DXB (drawing interchange binary) file. | 具名拒绝（`dxbin.unsupported: DXB import is not implemented`）。 |
| 331 | `EATTEDIT` | 完整实现 | Edits attributes in a block reference. | 完整实现：多选 INSERT 的值 + 位置/字高/旋转/样式/对正/宽度因子/倾斜/换行/注释性/图层/颜色/线型/线宽编辑；`locked_position` 只拒绝位置覆盖；一条事务/一步撤销；Enhanced Attribute Editor 的 Attribute/Text Options/Properties 三页签真实（第九十六轮）；pending：Select block/Backwards/Upside down/Plot style/Help。 |
| 332 | `-EATTEXT` | 部分实现 | From the Command line, extracts data as specified in an existing attribute extraction template (BLK) file or data extraction (DXE or DXEX) file. | `-EATTEXT <path> [CDF|SDF|DXF] [TEMPLATE <path>]`：`ATTEXT` 命令行拼写，同一实现/拒绝码（含 DXF 有界 ASCII 提取子集、15 个 `BL:` 字段与 `C:QUOTE`/`C:DELIM` CDF 指令）；只读、Viewer-legal；裸命令 `-eatttext.needs_path`。 |
| 333 | `EATTEXT` | 部分实现 | Exports block attribute information to a table or to an external file. | `EATTEXT <path> [CDF|SDF|DXF] [TEMPLATE <path>]`：与 ATTEXT 同一实现（CDF/SDF/DXF 均真实；DXF 为有界 ASCII 提取子集；模板支持属性 tag、15 个 `BL:` 字段与 `C:QUOTE`/`C:DELIM` CDF 指令）；只读、Viewer-legal；无提取向导/表输出；裸命令 `eatttext.needs_path`。 |
| 334 | `EDGE` | 部分实现 | Changes the visibility of 3D face edges. | 具名拒绝（`edge.unsupported: no 3D face-edge visibility model`）。 |
| 335 | `EDGESURF` | 部分实现 | Creates a mesh between four contiguous edges or curves. | 具名拒绝（`edgesurf.unsupported: 3D mesh surfaces are not modeled`）。 |
| 336 | `EDITSHOT` | 部分实现 | Edits a saved named view with or without motion. | 具名拒绝（`editshot.unsupported: this build has no ShowMotion named-view/motion model`）。 |
| 337 | `EDITTIME` | 部分实现 | Tracks the amount of active editing time for a drawing. | 只读：当前 UTC 时钟 + 文档修订/实体数 + 持久化的创建/最后更新时间（`edittime.creation`/`edittime.last_updated`，旧档/未保存 `edittime.not_stored`）；活跃编辑时长/uptime 仍 `edittime.not_tracked`。 |
| 338 | `ELEV` | 完整实现 | Sets elevation and extrusion thickness of new objects. | `ELEV <height>`（有限小数，可负）写会话标高，裸形式报告；`SETVAR ELEV` 可读写；**令牌有真实消费者**：创建漏斗三个入口在事务开启前按该标高做纯 z 平移（经唯一的变换权威），`ELEV 0.0` 与旧构建逐字节相同；复制/编辑路径保留源自身 z（逐条列在 `app_drawing/elevation.rs`）；拒绝 `elev.invalid_value`/`.unsupported_kind`/`.invalid_geometry` 且不开事务 |
| 339 | `ELLIPSE` | 已实现 | Creates an ellipse or an elliptical arc. | 轴端点整椭圆；payload 新增 **弧模式**（`start`/`sweep`，≤一圈）与**绕长轴旋转**（`normal` + `ratio·cos R` 的 DXF 投影规则）；点击臂仍只产整椭圆 |
| 340 | `ERASE` | 已实现 | Removes objects from a drawing. | — |
| 341 | `-ETRANSMIT` | 部分实现 | From the Command line, packages a set of files for internet transmission. | 具名拒绝（`-etransmit.unsupported`）：本构建无 eTransmit/zip 打包模型；命令行拼写。 |
| 342 | `ETRANSMIT` | 部分实现 | Packages a set of files for Internet transmission. | 具名拒绝（`etransmit.unsupported`）：本构建无 eTransmit/zip 打包模型。 |
| 343 | `EXOFFSET` | 完整实现 | Offsets selected objects. | `OFFSET` 独立思考拼写，同一规划器：`LINE`/`CIRCLE`/`ARC`/`LWPOLYLINE`（含弧段）/`ELLIPSE`→样条/`SPLINE`→样条，`Through`/`Distance`/`Multiple`/`Erase`/`Layer`/`OFFSETGAPTYPE` 全部继承，一条事务/一步撤销（逐类 + `Multiple` + 拒绝均有契约） |
| 344 | `EXPLAN` | 部分实现 | Displays an orthographic view of the XY plane of a specified UCS without changing the view magnification. | 具名拒绝（`explan.unsupported: this build has no UCS model; the world +Z plan path is PLAN`）。 |
| 345 | `EXPLODE` | 完整实现 | Breaks a compound object into its component objects. | 一层分解；标注→线/弧/箭头网格/文字、多重引线→引线/样条/箭头网格/MTEXT、非均匀块可表示子集；`EXPLMODE`/`EXPMODE` 会话开关真实门控；其余种类按名拒绝 |
| 346 | `-EXPORT` | 部分实现 | Creates a DWF, DWFx, or PDF file from the command line. | 具名拒绝（`-export.unsupported`）：请用 PLOT/EXPORT；本构建只有一条矢量导出路径；命令行拼写。 |
| 347 | `EXPORT` | 部分实现 | Saves the objects in a drawing to a different file format. | 导出为其它格式，目标扩展名决定写出器；DWG/SKP 写出为实验性，vendor **NOT VERIFIED** |
| 348 | `EXPORTDWF` | 部分实现 | Creates a DWF file and allows you to set individual page setup overrides on a sheet-by-sheet basis. | 具名拒绝（`exportdwf.unsupported: this build has no DWF/DWFx exporter`）。 |
| 349 | `EXPORTDWFX` | 部分实现 | Creates a DWFx file where you can set individual page setup overrides on a sheet-by-sheet basis. | 具名拒绝（`exportdwfx.unsupported: this build has no DWF/DWFx exporter`）。 |
| 350 | `EXPORTLAYOUT` | 部分实现 | Creates a visual representation of the current layout in the model space of a new drawing. | 具名拒绝（`exportlayout.unsupported`）：请用 PLOT（单一布局，SVG/PDF）。 |
| 351 | `EXPORTPDF` | 部分实现 | Generates a PDF file from a single layout, all layouts, or a specified area in model space. | 只读能力报告（`exportpdf.use_plot`）：PDF 导出由宿主经 PLOT 负责，本命令自身不写文件。 |
| 352 | `EXPORTSETTINGS` | 部分实现 | Adjusts the page setup and drawing selection when exporting to a DWF, DWFx, or PDF file. | 具名拒绝（`exportsettings.unsupported`）：本构建无导出设置模型。 |
| 353 | `EXPORTTOAUTOCAD` | 部分实现 | Creates a version of a drawing file that can be opened in products such as AutoCAD and previous releases of a toolset. | 具名拒绝（`exporttoautocad.unsupported: exporting to another AutoCAD version is not implemented`）。 |
| 354 | `EXPRESSMENU` | 部分实现 | Loads the AutoCAD Express Tools menu and displays the Express menu on the menu bar. | 具名拒绝（`expressmenu.unsupported: this build has no Express Tools menu/library loader`）。 |
| 355 | `EXPRESSTOOLS` | 部分实现 | Loads the AutoCAD Express Tools libraries, places the Express folder in the search path, and loads and places the Express menu on the menu bar. | 具名拒绝（`expresstools.unsupported: this build has no Express Tools menu/library loader`）。 |
|  356 | `EXTEND` | 部分实现 | Extends objects to meet the edges of other objects. | 目标 LINE/ARC/**ELLIPSE（含椭圆弧）**/**开放 SPLINE（沿端点切线直线延伸：追加 degree+1 共线控制点与新端节点，C0/G1，不重拟合、不改源参数化）**；弧可超过半圈（至整圈前）；闭合样条/非钳制端点/无前方交点/非共面边界具名拒绝；CIRCLE/整椭圆/折线/INSERT/HATCH 目标按名拒绝 |
| 357 | `EXTERNALREFERENCES` | 部分实现 | Opens the External References palette. | 只读：外部参照导入溯源报告（`externalreferences.entry`/`externalreferences.summary`）；本构建无选项板（`externalreferences.palette_not_implemented`）。 |
| 358 | `EXTERNALREFERENCESCLOSE` | 部分实现 | Closes the External References palette. | 具名 no-op（`externalreferences.close_not_implemented`）：本构建无外部参照选项板，无窗口可关闭。 |
| 359 | `EXTRIM` | 完整实现 | Trims all objects at the cutting edge specified by a selected polyline, line, circle, arc, ellipse, text, mtext, or attribute definition. | 目标集 = TRIM 可裁集（含 `ELLIPSE`/椭圆弧/`LWPOLYLINE`）；不可裁目标逐对象具名跳过而不中止整次裁剪；近似切点明示；一条事务/一步撤销 |
| 360 | `EXTRUDE` | 部分实现 | Creates a 3D solid from an object that encloses an area, or a 3D surface from an object with open ends. | 具名拒绝（`extrude.unsupported: 3D extrusion is not implemented`）。 |
| 361 | `FADEMARKUP` | 部分实现 | Fade individual markups so they are less visible on a trace. | 具名拒绝（`fademarkup.unsupported: this build has no collaboration markup/trace model`）。 |
| 362 | `FIELD` | 部分实现 | Creates a multiline text object with a field that can be updated automatically as the field value changes. | 具名拒绝（`field.unsupported`）：字段未实现（无字段模型）。 |
| 363 | `FILETAB` | 已实现 | Displays the file tabs at the top of the drawing area. | chrome 本地选择子：显示文件/图形标签栏（单文档构建仍有该标签） |
| 364 | `FILETABCLOSE` | 已实现 | Hides the file tabs at the top of the drawing area. | chrome 本地选择子：隐藏文件/图形标签栏 |
| 365 | `FILL` | 完整实现 | Controls the display of filled objects such as hatches, 2D solids, and wide polylines. | `FILL OFF` 经 `RepresentationContext::fill` 生效：HATCH 边界环、`AcDbSolid` 奇偶边界边、宽折线偏移轮廓；显示与矢量出图都跟随；会话状态无库写/无撤销 |
| 366 | `FILLET` | 完整实现 | Rounds or fillets the edges of two 2D objects or the adjacent faces of a 3D solid. | `R>0`：LINE/ARC/CIRCLE/ELLIPSE/SPLINE 任意两两组合（SPLINE 精确子曲线修剪），插入一段相切 ARC；`R=0`：全部平面对（含 CIRCLE↔CIRCLE 双圆→拾取侧弧）只修剪不插入；一条事务/一步撤销；`Multiple`/`Undo`/多解循环属全局交互范围。 |
| 367 | `FILLETEDGE` | 部分实现 | Rounds and fillets the edges of solid objects. | 一次 **一条或多条边** 拾取的真实圆角（Round 61）：选中恰好一个精确 `AcDb3dSolid`（面引用折叠到 body；实例路径/非模型空间/非精确体按 `filletedge.*` 拒绝）；命令启动后**循环拾取边**（种子 = 像素命中点 `PickHit.point`，非工作平面投影），`Enter`（或右键）完成并按拾取顺序把种子依次应用到**演化中的 B-rep**（内核按自身容差选最近共享直线边），全部成功才提交为**一条事务**的原地替换（同一实体 id/type key、一次 revision、一步撤销/redo 对称）；**任一条边失败则整条命令零写入**；一次命令最多 32 条边，超过按 `filletedge.edge_budget` 拒绝（捕获层拒绝第 33 次拾取：`draw kind 'filletedge' has reached its maximum of 32 edge picks`）；两个种子坐标相同按 `filletedge.duplicate_seed` 拒绝；半径取 `filletRadius`（须 `> 0`；二维 `FILLET` 的默认 `0` 按 `filletedge.radius_invalid` 拒绝）；每条边一个 `filletedge.applied` 诊断（单次拾取的旧 `SolidEdgeSeed` payload 与单边诊断逐字不变）。无子边身份/高亮/预览、无逐边半径/变半径；圆角角部与 `Blend::Curvature` 未承载；曲面 rim 仍答 `solid.edge_not_found`；几何拒绝 `solid.fillet_failed`。证据仅 Linux 真实内核契约 + 合成 `cad-app`/`cad-host` 契约，GPU/像素/非 Linux **NOT VERIFIED**。 |
| 368 | `FILTER` | 部分实现 | Creates a list of requirements that an object must meet to be included in a selection set. | `AND`/`OR`/`XOR`/`NOT` 递归逻辑树（括号、元数校验）、相对运算符、已建模属性集；只读；**分类/自定义特性未建模**；**命名 `.nfl` 过滤器未实现** |
| 369 | `-FIND` | 完整实现 | Searches for the text that you specify in the entire drawing, the current space or layout, or selected objects. | `-FIND <needle>`：与 `FIND` 同一实现（整图：模型空间 + 全部图纸布局；按画出来的文本匹配）；比较方式读取会话 `FINDMATCH`（默认 OFF = ASCII 不区分大小写，ON = 区分大小写）；只报告不写库 |
| 370 | `FIND` | 完整实现 | Finds the text that you specify, and can optionally replace it with other text. | `FIND <needle> [=> <replacement>]`；遍历模型空间与全部图纸布局并分组报告；跨空间替换一条事务/一步撤销，拒绝时任何空间都不写；MTEXT/`AcDbText`/表格单元格均按投影（画出来的文本）匹配与替换，含 `\P`/`%%d`/`\S`/`^I` 语义；块定义命中只读具名；比较方式读取会话 `FINDMATCH`（OFF 默认 ASCII 不区分大小写 / ON 区分大小写） |
| 371 | `FINDINCLUDE` | 完整实现 | Controls the types of text objects included in a search when using the -FIND command. | 会话令牌 `find_include`（默认 ON）决定 `-FIND`/`FIND` 的块通道：ON 搜索块定义与已加载外部参照物化块（按名标注 external reference），OFF 只搜模型空间/图纸布局并在报告写明排除；未加载/无块参照按名与状态列为未搜索来源；无库写/修订/历史。 |
| 372 | `FINDMATCH` | 完整实现 | Controls how the entered text string is compared with text in objects when using the -FIND command. | 切换会话 `find_match_case`（默认 OFF）；`-FIND`/`FIND` 的报告与替换共用该标志：ON 精确字节（区分大小写），OFF ASCII 不区分大小写；覆盖 MTEXT/单行 TEXT/MULTILEADER/表格单元格。 |
| 373 | `FLATSHOT` | 部分实现 | Creates a 2D representation of all 3D objects based on the current view. | 有界实现（Round 62，`CommandId::FlatShot`，Work-only，裸命令/当前选择即输入，`FLATSHOT <arg>` 不在 `ARGUMENT_SELECTORS` 中）：选中顶层模型空间 `Body3d`（solid/sheet/wire）与 `Mesh`，取活动视口相机 `view_basis()` 的 `right`/`up` 为纸面轴、`-forward` 为模型→观察者视向，复用 `MAKE2D`/`DRAWVIEW HIDDEN` 的 `collect_filtered` + `hlr::classify` 对所选源做可见/隐藏线分类；固定预算 `MAX_HIDDEN_EDGES=2000`/`MAX_HIDDEN_TRIANGLES=4000`/`MAX_HIDDEN_PAIRS=1000000`/`MAX_HIDDEN_SEGMENTS=5000`，超限 `drawing.view_hlr_budget`、空投影 `drawing.view_empty` 零写入不截断；输出新块定义 `FLATSHOT`（重名 `FLATSHOT_2..FLATSHOT_10000`，`flatshot.name_exhausted`）与一个模型空间 `INSERT`（块基/插入点=投影包围盒中心、单位变换，2D 几何为视图平面坐标 `z=0`，与投影源重叠）：隐藏 `LINE` 先写入 `FLATSHOT_HIDDEN` 层（引用/同事务创建 `DASHED` 线型行，复用/创建规则与撤销同 `DRAWVIEW HIDDEN`）、可见 `LINE` 写入 `FLATSHOT_VISIBLE` 层（层名重名用 `_2.._10000` 后缀）；块、成员、INSERT、两层与线型行同一事务/一步撤销/redo；源对象不修改；拒绝零写入：`flatshot.selection`/`foreign_document`/`not_addressable`/`missing`/`not_model_space`/`unsupported_source`/`view_unavailable`/`name_exhausted` 与 `layer.locked`/Viewer（`PermissionDenied`）；无相机或退化视向按 `flatshot.view_unavailable` 拒绝（不静默回退世界顶视）；2D 普通实体/文本/INSERT 不支持，混合选择整命令拒绝；输出只有 `LINE` 段（显示三角化/边缓存 HLR，不保留精确 `ARC`/`CIRCLE`）；静态、无关联更新；无 `REPLACE`（删源）/`EXPORT`（文件）选项、无对话框、无按图层/分块拆分；成功诊断 `flatshot.created` 并选中新 `INSERT`。 |
| 374 | `FLATTEN` | 部分实现 | Converts 3D geometry to a projected 2D representation. | 真实编辑：LINE/POLYLINE/CIRCLE/ARC/ELLIPSE/POINT/SPLINE、TEXT/SHAPE/MASK/XY 平面 IMAGE/COMPOUND，以及竖直 INSERT（只改插入点 z 与属性文字 z，不编辑块定义；成员非平/放置倾斜按名拒绝）的 z 置 0；一条事务/一步撤销；MESH/Body3d/派生显示的 DIMENSION/HATCH/MULTILEADER/TABLE 按名拒绝（Express 投影行为简化为 z=0）。 |
| 375 | `FREESPOT` | 部分实现 | Creates a free spotlight which is a spotlight without a specified target. | 具名拒绝（`freespot.unsupported: 3D light objects are not modeled`）。 |
| 376 | `FREEWEB` | 部分实现 | Creates a free web light which is a web light without a specified target. | 具名拒绝（`freeweb.unsupported: 3D light objects are not modeled`）。 |
| 377 | `FS` | 完整实现 | Creates a selection set of all objects that touch the selected object. | Express 工具、仅命令行（无功能区按钮）；取当前唯一选择为种子，把接触的可见模型空间对象并入选择。**`FSMODE=ON` 走传递相切链**（每类几何解析切线，样条用精确 NURBS 导数），`OFF` 与旧直接接触逐字节一致；`fs.chain_nontangent`/`fs.chain_ambiguous`/`fs.chain_bound`（上限 64，不截断）全部在选择变更**之前**拒绝；成功时 `fs.mode` 报告模式/实体数/接触数 | **仍部分实现**：`FSMODE ON| Express 工具、仅命令行；取当前唯一选择为种子并入接触的可见模型空间对象。**`FSMODE=ON` 走传递相切链**（解析切线，样条用精确 NURBS 导数），`OFF` 与旧直接接触逐字节一致；`fs.chain_nontangent`/`.chain_ambiguous`/`.chain_bound`（上限 64，不截断）全部在选择变更前拒绝；**`FSMODE` 是真实命令**（`ON|OFF|1|0`，裸形式报告）且 `SETVAR FSMODE` 可读写；`fs.mode` 报告模式/实体数/接触数 |
| 378 | `GATTE` | 完整实现 | Globally changes attribute values for all instances of a specified block. | 完整实现：按块名全局改所有引用值。 |
| 379 | `GCCOINCIDENT` | 部分实现 | Constrains two points together or a point to a curve (or an extension of a curve). | 具名拒绝（`gccoincident.unsupported: this build has no geometric-constraint model`）。 |
| 380 | `GCCOLLINEAR` | 部分实现 | Causes two or more line segments to lie along the same line. | 具名拒绝（`gccollinear.unsupported: this build has no geometric-constraint model`）。 |
| 381 | `GCCONCENTRIC` | 部分实现 | Constrains two arcs, circles, or ellipses to the same center point. | 具名拒绝（`gcconcentric.unsupported: this build has no geometric-constraint model`）。 |
| 382 | `GCEQUAL` | 部分实现 | Resizes selected arcs and circles to the same radius, or selected lines to the same length. | 具名拒绝（`gcequal.unsupported: this build has no geometric-constraint model`）。 |
| 383 | `GCFIX` | 部分实现 | Locks points and curves in position. | 具名拒绝（`gcfix.unsupported: this build has no geometric-constraint model`）。 |
| 384 | `GCHORIZONTAL` | 部分实现 | Causes lines or pairs of points to lie parallel to the X axis of the current coordinate system. | 具名拒绝（`gchorizontal.unsupported: this build has no geometric-constraint model`）。 |
| 385 | `GCPARALLEL` | 部分实现 | Causes selected lines to lie parallel to each other. | 具名拒绝（`gcparallel.unsupported: this build has no geometric-constraint model`）。 |
| 386 | `GCPERPENDICULAR` | 部分实现 | Causes selected lines to lie 90 degrees to one another. | 具名拒绝（`gcperpendicular.unsupported: this build has no geometric-constraint model`）。 |
| 387 | `GCSMOOTH` | 部分实现 | Constrains a spline to be contiguous and maintain G2 continuity with another spline, line, arc, or polyline. | 具名拒绝（`gcsmooth.unsupported: this build has no geometric-constraint model`）。 |
| 388 | `GCSYMMETRIC` | 部分实现 | Causes selected objects to become symmetrically constrained about a selected line. | 具名拒绝（`gcsymmetric.unsupported: this build has no geometric-constraint model`）。 |
| 389 | `GCTANGENT` | 部分实现 | Constrains two curves to maintain a point of tangency to each other or their extensions. | 具名拒绝（`gctangent.unsupported: this build has no geometric-constraint model`）。 |
| 390 | `GCVERTICAL` | 部分实现 | Causes lines or pairs of points to lie parallel to the Y axis of the current coordinate system. | 具名拒绝（`gcvertical.unsupported: this build has no geometric-constraint model`）。 |
| 391 | `GEOGRAPHICLOCATION` | 部分实现 | Assigns geographic location information to a drawing file. | 有界 typed 命令：裸/`REPORT` 只读报告已存地理参考记录（Viewer 可读）；`SET <crs_name> [EPSG <code>] [KIND PROJECTED 或 GEOGRAPHIC] [UNIT <unit>] [AXES <a1> <a2>] [NORTH <deg>] [UP <x> <y> <z>] [DESIGN <x> <y> <z>] [REFERENCE <x> <y> <z>] [SCALE <factor>]` 整槽替换（Work-only，一修订/一撤销步）；`RESET`/`CLEAR` 清除；只存取文档记录，不做投影/重投影/在线地图/大地测量。 |
| 392 | `GEOMAP` | 部分实现 | Displays a map from an online maps service, in the current viewport. | 具名拒绝（`geomap.unsupported: this build has no geographic/GIS or online-map model`）。 |
| 393 | `GEOMAPIMAGE` | 部分实现 | Captures a portion of the online map to an object known as a map image, and embeds it in the drawing area. | 具名拒绝（`geomapimage.unsupported: this build has no geographic/GIS or online-map model`）。 |
| 394 | `GEOMAPIMAGEUPDATE` | 部分实现 | Updates map images from the online maps service and optionally resets their resolution for optimal on-screen viewing. | 具名拒绝（`geomapimageupdate.unsupported: this build has no geographic/GIS or online-map model`）。 |
| 395 | `GEOMARKLATLONG` | 部分实现 | Places a position marker at a location defined by latitude and longitude. | 具名拒绝（`geomarklatlong.unsupported: this build has no geographic/GIS or online-map model`）。 |
| 396 | `GEOMARKME` | 部分实现 | Places a position marker in the drawing area at the coordinates corresponding to your current position. | 具名拒绝（`geomarkme.unsupported: this build has no geographic/GIS or online-map model`）。 |
| 397 | `GEOMARKPOINT` | 部分实现 | Places a position marker at a specified point in model space. | 具名拒绝（`geomarkpoint.unsupported: this build has no geographic/GIS or online-map model`）。 |
| 398 | `GEOMARKPOSITION` | 部分实现 | Places a position marker at a location you specify. | 具名拒绝（`geomarkposition.unsupported: this build has no geographic/GIS or online-map model`）。 |
| 399 | `GEOMCONSTRAINT` | 部分实现 | Applies or persists geometric relationships between objects or points on objects. | `GEOMCONSTRAINT <kind>` 支持 LINE 上的重合/水平/竖直/平行/垂直/等长与锁定长度；关系集写入 `tables/constraints.json`（minor 33），打开时重解并装回会话，机械视图渲染徽标。 |
| 400 | `GEOREMOVE` | 部分实现 | Removes all geographic location information from the drawing file. | 具名拒绝（`georemove.unsupported: this build has no geographic/GIS or online-map model`）。 |
| 401 | `GEOREORIENTMARKER` | 部分实现 | Changes the north direction and position of the geographic marker in model space, without changing its latitude and longitude. | 具名拒绝（`georeorientmarker.unsupported: this build has no geographic/GIS or online-map model`）。 |
| 402 | `GETSEL` | 完整实现 | Creates a selection set of objects based on layer and object type filters. | `GETSEL LAYER\|TYPE\|COLOR\|LINETYPE\|SPACE <value>`；替换选择；只读（不写库/不升修订/不入历史） |
| 403 | `GOTOSTART` | 部分实现 | Switches from the current drawing to the Start tab. | 具名拒绝（`gotostart.unsupported`）：切换到开始页由宿主负责。 |
| 404 | `GOTOURL` | 部分实现 | Opens the file or web page associated with the hyperlink attached to an object. | 具名拒绝（`gotourl.unsupported: this build has no hyperlink storage model`）。 |
| 405 | `GRADIENT` | 完整实现 | Fills an enclosed area or selected objects with a gradient fill. | 渐变填充取自会话渐变通道（形状/角度/两色 ACI→sRGB），创建时写入 `AcDbHatch` 渐变参数并保留边界，一条事务/一步撤销 |
| 406 | `-GRAPHICSCONFIG` | 部分实现 | Sets hardware acceleration on or off and provides access to display performance options on the command line. | 具名拒绝（`-graphicsconfig.unsupported: renderer/graphics configuration is owned by the host`）。 |
| 407 | `GRAPHICSCONFIG` | 部分实现 | Sets hardware acceleration on or off and provides access to display performance options. | 具名拒绝（`graphicsconfig.unsupported: renderer/graphics configuration is owned by the host`）。 |
| 408 | `GRAPHSCR` | 完整实现 | Causes the text window to display behind the application window. | 清除会话文本屏幕旗标（`cad_status.textScreen`）；共享 chrome 的文本屏幕窗口随即关闭并返回图形。 |
| 409 | `GRID` | 已实现 | Displays a grid pattern in the current viewport. | — |
| 410 | `-GROUP` | 完整实现 | Creates and manages saved sets of objects called groups. | `GROUP` 的别名（同一 `CommandId`/持久编组表路径）；建组/改名/增删成员各一条事务一步撤销，DXF/DWG 导入导出 `AcDbGroup` |
| 411 | `GROUP` | 完整实现 | Creates and manages saved sets of objects called groups. | 持久编组表（`tables/groups.json`，minor 17，上限 64、名字大小写不敏感）；裸命令/`LIST` 只读、`CREATE` 从选择集建组、`DELETE` 只移除名字；一条事务/一步撤销；DXF/DWG 按 `AcDbGroup` 导入导出（名字经 `ACAD_GROUP` 字典） |
| 412 | `GROUPEDIT` | 完整实现 | Adds and removes objects from the selected group, or renames a selected group. | `ADD`/`REMOVE` 从选择集或键入实体 id 增删、`RENAME`（允许仅改大小写）；持久编组表一条事务/一步撤销；不写实体几何 |
| 413 | `-HATCH` | 完整实现 | Uses command prompts to fill an enclosed area or selected objects with a hatch pattern, solid fill, or gradient fill. | `HATCH` 的命令行拼写；同一解析器/处理器与同一支持域（整实体闭合边界 + LINE/ARC 边链；solid/user/predefined/gradient 与 `PATTERN`/`PATTERNFILE`）；hatch 写入边界所在空间（模型空间或同一图纸布局，`hatch.block_space`/`hatch.mixed_space` 按名拒绝）；创建期关联性 P0（第九十五轮，minor 64）与 S5 自动重建/退化（2026-12-21）见 `HATCH` 行（边界经 MOVE/STRETCH/GRIPSTRETCH/ERASE/TRIM/EXPLODE/参数与约束更新后同事务重建，`hatch.rebuilt`/`hatch.association_lost`；`HATCHEDIT ASSOCIATE`/`DISASSOCIATE` 第九十六轮真实，`HPASSOC` 亦真实），实时预览仍 pending；**2026-12-20 第九十四轮**：Pick points 载荷与前端捕获/会话选择子/Ribbon 三行均接 `HatchPickOptions`（边界集/Remove/Add 从当前真实选择取 refs；`cad_status.tool.hatchPick` 计数摘要） |
| 414 | `HATCH` | 完整实现 | Fills an enclosed area or selected objects with a hatch pattern, solid fill, or gradient fill. | 整实体闭合边界（`Circle`/完整 `Ellipse`/闭合 `Polyline`）+ `LINE`/`ARC` 边链；**`HATCH PATTERN <name>` 与 `HATCH PATTERNFILE <path.pat> [<name>]`**（文件优先→内置回退；无名的文件须恰好一个图案；组 76 = 2/1）；solid/user/predefined/gradient 四种会话填充与角度/比例/`HPDOUBLE`/样式；hatch 写入边界所在空间（模型空间走共享漏斗、图纸布局走布局自身 draw-order；块定义/混合空间按名拒绝）；空边界 `hatch.selection`、未知/缺名/文件读失败逐条具名拒绝；**裸 `HATCH` 现按 Pick points 捕获**（内部点 ≥1、Enter 应用；多种子合并、重复环折叠；实时预览未实现；创建期关联性记录已实现 minor 64；2026-12-21 S5 已补齐边界编辑自动重建/退化，见本行后文），而 `HATCH PATTERN`/`PATTERNFILE` 的 typed 形式仍以当前选择为边界。**创建期边界选项（2026-12-20）**：Pick points 载荷 `HatchPickOptions { boundary_set, excluded, additions }` 已接管线（边界集/Remove/Add 行为与拒绝码同 `HATCH` 行）；**2026-12-20 第九十四轮**：前端捕获与 Ribbon 三行已发送真实选项并投影 `tool.hatchPick` 摘要。**关联性 P0（第九十五轮，minor 64）** 与 **S5 自动重建（2026-12-21）**：见 `HATCH` 行（边界编辑同事务重建/退化，`hatch.rebuilt`/`hatch.association_lost`）；**关联编辑（第九十六轮）**：`HPASSOC` 根偏好/系统变量、`HATCHEDIT ASSOCIATE`/`DISASSOCIATE` 真实；**第 60 轮**：`HPGAPTOL` 间隙容差与边界缺口桥接真实（同一选对象/内部点管线，见 `HATCH` 行）；**R63**：间隙公差 UI 已接（Hatch Creation Options > Gap Tolerance 行、Hatch Options 面板、Hatch Edit 对话框 More Options 同字段，见 `HATCH` 行）；**全局范围**：GUI 反应器/实时联动、实时预览与图案选择对话框 |
| 415 | `-HATCHEDIT` | 完整实现 | From the Command prompt, modifies existing hatches or fills. | `HATCHEDIT` 的命令行拼写：同一解析器与同一处理器（含 `ORIGIN` 与 `PATTERNFILE`；`ASSOCIATE`/`DISASSOCIATE` 同 `HATCHEDIT`（第九十六轮真实），`Annotative`/`DRAWORDER BOUNDARY` 仍按名拒绝） |
|  416 | `HATCHEDIT` | 完整实现 | Modifies an existing hatch or fill. | 多目标；`Style`/`PatternType`/`PATTERN <内置图案名>`/`PATTERNFILE <path.pat> [<name>]`（经宿主文件桥读取用户 `.pat`，单图案/文件优先/内置回退，组 76 = 2 Custom；读取失败逐条具名拒绝）/`ORIGIN <x> <y>`（图案相位原点，导入导出按 pattern 行往返）/`Angle`/`Scale`/`Solid`/`Gradient`/`Color`/`Transparency`/`Layer`/`DrawOrder`/`Recreate Boundary`/`Separate Hatches`/`Add**/**Remove Boundaries`，一条事务/一步撤销；边界增删/分离保留或重排既有 `assoc.paths`（第九十五轮；S5 边界自动重建由共享写入路径负责，HATCHEDIT 自身不触发）；`ASSOCIATE`/`DISASSOCIATE` 第九十六轮真实（不重写几何、仅记录）。**全局范围**：`Annotative`、`DRAWORDER BOUNDARY`（无逐环 draw-order 块）、逐 loop 原点。**交互对话框自 2026-12-19 起已实现**（裸 `HATCHEDIT`，字段由 `cad_status.hatchEdit` 播种；渐变 ramp/边界增删/预览/继承仍 pending）；**R63**：More Options 的 Gap Tolerance 行真实（`SETVAR HPGAPTOL`，与 OK 的 HATCHEDIT 行相互独立） |
| 417 | `HATCHGENERATEBOUNDARY` | 完整实现 | Creates a non-associated polyline around a selected hatch. | 预选择 hatch（模型空间或图纸布局）；每个 loop 一条非关联闭合多段线（同层同空间、保留 bulge、含内岛）；源 hatch 保留；无关联性 |
| 418 | `HATCHSETBOUNDARY` | 完整实现 | Redefines a selected hatch or fill to conform to a different closed boundary. | 恰好一个 hatch + 一条闭合 Polyline/Circle/**完整 Ellipse**（整椭圆采样为单个 64 点环、无 bulge），共面性校验；部分椭圆按 `hatchsetboundary.open_ellipse` 拒绝且不开事务；用 `HatchGeometry::new` 重建、丢弃旧种子 |
| 419 | `HATCHSETORIGIN` | 完整实现 | Controls the starting location of hatch pattern generation for a selected hatch. | 绝对原点：`d = P − families()[0].base`（行列经角度/比例合成后参与），一条事务/一步撤销；无定义行的图案按 `hatchsetorigin.missing_field` 拒绝，非有限位移 `unrepresentable` |
| 420 | `HATCHTOBACK` | 完整实现 | Sets the draw order for all hatches in the drawing to be behind all other objects. | 逐 `SpaceId` 范围（模型空间、各图纸布局、各块定义）：连续放到该范围最低非 hatch draw order 之下并保持相对次序，i64 下溢按范围拒绝，拒绝时不写任何范围；一次事务/一步撤销 |
| 421 | `HELIX` | 部分实现 | Creates a 2D spiral or 3D spring. | 平面螺旋 `Polyline`；`height>0` 按 `helix.3d_not_implemented` 拒绝 |
| 422 | `HELP` | 部分实现 | Displays the online or offline Help system. | 具名拒绝（`help.unsupported`）：帮助系统由宿主负责，未实现。 |
| 423 | `HIDE` | 部分实现 | Displays a 3D model with hidden lines suppressed for the 2D Wireframe visual style. | 具名拒绝（`hide.unsupported: the renderer has no 3D hidden-line removal`）。 |
| 424 | `HIDEOBJECTS` | 部分实现 | Temporarily suppresses the display of selected objects. | 会话隐藏集；经共享可见性谓词影响拾取/渲染（FLAG_HIDDEN）；无数据库写/撤销；隐藏点标记 overlay 仍可能绘制（声明） |
| 425 | `HIDEPALETTES` | 已实现 | Hides all displayed palettes, along with the ribbon and the drawing tabs. | chrome 本地选择子：隐藏功能区+选项板+文件标签（同一 clean-screen 形态状态） |
| 426 | `HIGHLIGHTNEW` | 部分实现 | Controls whether new and changed features in product updates are highlighted in the user interface with an orange dot. | 会话令牌（默认 ON）；不渲染新功能高亮。 |
| 427 | `HLSETTINGS` | 部分实现 | Sets the display of such properties as hidden lines. | 具名拒绝（`hlsettings.unsupported: this build has no hidden-line display settings model`）。 |
| 428 | `-HYPERLINK` | 部分实现 | From the Command prompt, inserts and removes hyperlinks from areas or to selected objects. | 具名拒绝（`-hyperlink.unsupported: this build has no hyperlink storage model`）。 |
| 429 | `HYPERLINK` | 部分实现 | Attaches a hyperlink to an object or modifies an existing hyperlink. | 具名拒绝（`hyperlink.unsupported: this build has no hyperlink storage model`）。 |
| 430 | `HYPERLINKOPTIONS` | 部分实现 | Controls the display of the hyperlink cursor, tooltips, and shortcut menu. | 具名拒绝（`hyperlinkoptions.unsupported`）：无超链接存储模型。 |
| 431 | `ID` | 已实现 | Displays the UCS coordinate values of a specified location. | — |
| 432 | `IGESEXPORT` | 部分实现 | Saves selected objects in the current drawing to a new IGES (*.igs, *.iges) file. | 具名拒绝（`igesexport.unsupported: IGES export is not implemented`）。 |
| 433 | `IGESIMPORT` | 部分实现 | Imports data from an IGES (*.igs or *.iges) file into the current drawing. | 具名拒绝（`igesimport.unsupported: IGES import is not implemented`）。 |
| 434 | `-IMAGE` | 部分实现 | Attaches a raster image to the drawing. | 只读报告所有 IMAGE 实体（id/空间/file key/pixels/visible/clip/origin，`-image.*` 诊断码）；Viewer-legal，不写库。 |
| 435 | `IMAGE` | 部分实现 | Displays the External References palette. | 只读报告所有 IMAGE 实体（id/空间/file key/pixels/visible/clip/origin，`image.*` 诊断码）；Viewer-legal，不写库；无 External References 面板。 |
| 436 | `-IMAGEADJUST` | 部分实现 | Controls the brightness, contrast, and fade values of images. | 真实：选中一个 IMAGE，`IMAGEADJUST <brightness> <contrast> <fade> [MONO|COLOR]` 或 `RESET`（各 0..=100，50/50/0 中性）；一条事务/一步撤销；渲染顺序 mono→contrast→brightness→fade-to-background（声明近似）。
| 437 | `IMAGEADJUST` | 部分实现 | Controls the brightness, contrast, and fade values of images. | 真实：选中一个 IMAGE，`IMAGEADJUST <brightness> <contrast> <fade> [MONO|COLOR]` 或 `RESET`（各 0..=100，50/50/0 中性）；一条事务/一步撤销；渲染顺序 mono→contrast→brightness→fade-to-background（声明近似）。
| 438 | `IMAGEAPP` | 部分实现 | Specifies the image editing program for IMAGEEDIT. | 具名拒绝（`imageapp.unsupported: no external image-editor association model`）。 |
| 439 | `IMAGEASYNCWAIT` | 部分实现 | Ensures that raster images being loaded in the background during file opening are complete before proceeding. | 具名拒绝（`imageasyncwait.unsupported: no asynchronous image loading model`）。 |
| 440 | `IMAGEATTACH` | 完整实现 | Inserts a reference to an image file. | `IMAGEATTACH <file> <x> <y> <w_px> <h_px> <units_per_pixel> [<rotation_deg>]`：逻辑 key 经 `image_resource_key` 规范化（拒绝绝对路径/`..`/URL）；可选绕 `+Z` 逆时针旋转烘进 `u`/`v` 基（0° 逐字节不变）；目标为会话活动空间（模型空间共享创建漏斗、图纸布局走布局自身 draw-order 的实体写入路径；`imageattach.block_space`/`.unknown_layout`/`.invalid_rotation` 按名拒绝）；一条事务/一步撤销；宿主在提交后按 key 集变化重载纹理，未解析 key 进入宿主图像报告 |
| 441 | `IMAGECLIP` | 完整实现 | Crops the display of a selected image to a specified boundary. | `IMAGECLIP <minx> <miny> <maxx> <maxy>` / `IMAGECLIP POLY <x1> <y1> …` / `IMAGECLIP OFF`；clip 存 `Vec<[f64;2]>` 并经 u/v 映射到世界坐标；非凸环耳切成凸片段逐个绘制（面积精确、凹口为空、`Complete` 且无诊断），凸环字节不变；自交/点数不足/零面积按名拒绝 |
| 442 | `IMAGEEDIT` | 部分实现 | Launches the image editing program specified by IMAGEAPP for the selected image. | 具名拒绝（`imageedit.unsupported: no external image-editor model`）。 |
| 443 | `IMAGEQUALITY` | 部分实现 | Controls the display quality of images. | 具名拒绝（`imagequality.unsupported: no image display-quality model`）。 |
| 444 | `IMPORT` | 部分实现 | Imports files of different formats into the current drawing. | 具名拒绝（`import.unsupported: the generic IMPORT picker is not implemented`）。 |
| 445 | `IMPRINT` | 部分实现 | Imprints 2D geometry on a 3D solid or surface, creating additional edges on planar faces. | 具名拒绝（`imprint.unsupported: no 3D imprint model`）。 |
| 446 | `-INPUTSEARCHOPTIONS` | 部分实现 | From the command line, controls settings for display of the command line suggestion list for commands, system variables, and named objects. | 具名拒绝（`-inputsearchoptions.unsupported`）：同一具名拒绝的命令行拼写。 |
| 447 | `INPUTSEARCHOPTIONS` | 部分实现 | Opens a dialog box that controls settings for display of the command line suggestion list for commands, system variables, and named objects. | 具名拒绝（`inputsearchoptions.unsupported`）：输入搜索设置未建模。 |
| 448 | `-INSERT` | 已实现 | Inserts a block or drawing into the current drawing. | `INSERT` 的命令行拼写；同一实现/写入路径。 |
| 449 | `INSERT` | 已实现 | Displays the Blocks palette, which you can use to insert blocks and drawings into the current drawing. | — |
| 450 | `-INSERTCONTENT` | 部分实现 | Inserts a drawing or block into the current drawing. | 具名拒绝（`-insertcontent.unsupported: this build has no content-palette insertion model`）。 |
| 451 | `INSERTOBJ` | 部分实现 | Inserts a linked or embedded object. | 具名拒绝（`insertobj.unsupported: this build has no OLE object storage model`）。 |
| 452 | `-INTERFERE` | 部分实现 | At the Command prompt, creates a temporary 3D solid from the interferences between two sets of selected 3D solids | 具名拒绝（`-interfere.unsupported: the command-line INTERFERE prompt is not modeled; use INTERFERE with the current selection`）。 |
| 453 | `INTERFERE` | 部分实现 | Creates a temporary 3D solid from the interferences between two sets of selected 3D solids. | 当前选择 2–8 个整实体/网格的精确两两干涉报告（复用 `INTERFERENCECHECK` 引擎/4 对预算/`interference.*` 具名原因）；默认只报告，会话工具参数 `interfereCreate=true` 时每个重叠对创建一个精确交集 `AcDb3dSolid`（layer/space/显示属性沿用该对第一个实体），全部新体一条事务/一步撤销；非重叠/接触不建体，mesh/无 modeler/忙/内核拒绝按名候选报告；`-INTERFERE` 仍具名拒绝。证据仅 Linux 契约，GPU/像素/非 Linux **NOT VERIFIED**。 |
| 454 | `INTERSECT` | 完整实现 | Creates a 3D solid, surface, or 2D region from overlapping solids, surfaces, or regions. | 后台布尔（C2）：选中 ≥2 个平面或曲面 `AcDb3dSolid` 实体，worker 折叠后一条事务/一步撤销替换为一个实体；曲面操作数参与内核布尔（`nurbs.faces`；无 box / 无精确 pcurve 仍按名拒绝）；无模型器按 `unsupported-runtime: solid-modeler` 拒绝；操作数被编辑则 `Stale`（状态 `solid.boolean_stale`，图纸不变）；布尔运行期间图元创建按 `solid.boolean_busy` 拒绝；布尔结果在提交前校验为单个连通非空壳，多壳/空壳按 `solid.boolean_result_not_single_shell` 拒绝且不写库/不升修订/不退操作数。 |
| 455 | `ISODRAFT` | 部分实现 | Turns isometric drafting settings on or off, and specifies the current 2D isometric drafting plane. | 会话令牌 `isodraft`；不切换等轴测平面/光标，无视觉变化。 |
| 456 | `ISOLATEOBJECTS` | 部分实现 | Temporarily suppresses the display of all objects except those you select. | 会话隐藏集：隐藏除当前选择外的模型空间对象；无数据库写/撤销 |
| 457 | `ISOPLANE` | 部分实现 | Specifies the current plane for 2D isometric drawing. | 循环会话令牌 LEFT→TOP→RIGHT；无等轴测光标/捕捉变化。 |
| 458 | `JOIN` | 完整实现 | Joins the endpoints of linear and curved objects to create a single object. | 混合 LINE/ARC/多段线/SPLINE/椭圆弧精确焊接为有理 B 样条；`JOIN CLOSE` 的混合 SPLINE 置 `closed` 标志（DXF 70 bit 1 往返）；链端不重合/有间隙按名拒绝，不桥接；一条事务/一步撤销。 |
| 459 | `JPGOUT` | 部分实现 | Saves selected objects to a file in JPEG file format. | 具名拒绝（`jpgout.unsupported: raster JPEG export is not implemented; use PLOT for vector SVG/PDF`）。 |
| 460 | `JULIAN` | 完整实现 | Contains the DATE tool and several AutoCAD Julian date and calendar date conversion routines. | 只读：当前 UTC 时刻的儒略日（整数日 + 小数）；`JULIAN <YYYY-MM-DD>`（也接受 `YYYY/MM/DD`，可跟 `[T ]HH:MM[:SS]`）把日历时刻（UTC）转换为儒略日；非法/不存在的日期按 `julian.invalid_date` 拒绝，不 clamp。 |
| 461 | `JUSTIFYTEXT` | 部分实现 | Changes the justification point of selected text objects without changing their locations. | `JUSTIFYTEXT <H> <V>`（H∈LEFT/CENTER/RIGHT，V∈BASELINE/BOTTOM/MIDDLE/TOP）；只改 `h_align`/`v_align`，位置不动；非文字目标逐条 `justifytext.not_text` 跳过；空选择拒绝；`TJUST` 为同一实现 |
| 462 | `LAYCUR` | 完整实现 | Changes the layer property of selected objects to the current layer. | 预选择输入（不弹 Select objects）；把每个选中顶层对象（模型空间或任一图纸布局，含顶层 INSERT）移到当前层；嵌套块成员/块定义成员/子图元按名拒绝；当前层缺失/目标层锁定显式拒绝；一条事务/一步撤销 |
| 463 | `-LAYDEL` | 完整实现 | At the Command prompt, deletes all objects on a layer and purges the layer. | `LAYDEL` 的命令行拼写，同一实现：模型空间/图纸布局/块定义内实体、各图纸视口 `layer_overrides` 键与层行，一条事务/一步撤销。 |
| 464 | `LAYDEL` | 完整实现 | Deletes all objects on a layer and purges the layer. | 选择式（模型空间或任一图纸布局的顶层实体均可作为输入；块内成员/子元素按 `laydel.block_space` 拒绝）：删除选中对象所在层在模型空间、每个图纸布局与每个块定义内的全部实体（单一 `entities` 表按 `layer` 过滤；块成员删除走 ERASE 同一路径），并剪除各图纸视口的该层 `layer_overrides` 键；当前层/`0` 层拒绝，锁定层由数据库以 `layer.locked` 拒绝且不发布；实体补丁、布局补丁与层行一条事务/一步撤销，重做再次删除。会话层状态不重写。 |
| 465 | `-LAYER` | 已实现 | Manages layers and layer properties. | 裸命令/`? [pattern]` 为只读图层表报告（名称/可见/off/frozen/locked/当前层，`layer.entry`；`*`/`?` 通配符过滤，无匹配报 `layer.no_match`）；写形式一行一个选项（大小写不敏感）：`NEW/N`、`MAKE/M`、`SET/S`、`RENAME/R`、`DELETE/D`、`ON`/`OFF`、`FREEZE/F`/`THAW/T`、`LOCK/LO`/`UNLOCK/U`、`COLOR/C`（ACI 数字/七个标准色名/`aci:N`/`#RRGGBB`/`rgb:…`）、`LTYPE/L`、`LWEIGHT/LW`、`PLOT/P Y/N`；名单逗号分隔，含空格的值/名称可用双引号；整行原子、一条事务/一步撤销；`MAKE`/`SET` 与 `OFF`/`FREEZE` 复用当前层可见性规则；写形式经 Work-only `SetLayerProperty` 载体，Viewer 拒绝。逐选项交互重提示属全局范围。 |
| 466 | `LAYER` | 已实现 | Manages layers and layer properties. | chrome 本地选择子：打开图层面板 |
| 467 | `LAYERCLOSE` | 已实现 | Closes the Layer Properties Manager. | chrome 本地选择子：关闭图层面板（面板关闭按钮走同一命令） |
| 468 | `LAYERP` | 完整实现 | Undoes the last change or set of changes made to layer settings. | 有界 16 步快照环（仅真实改动前压栈）：会话覆盖 + 层表属性（off/frozen/locked/colour/linetype/lineweight/transparency/plottable）；属性经 `LayerPatch` 一条事务/一步撤销恢复，纯覆盖步不写库；重命名/删除/新增层不恢复（与官方一致）；不持久化（会话级，与 AutoCAD 一致） |
| 469 | `LAYERPALETTE` | 部分实现 | Opens the modeless Layer Properties Manager. | 具名拒绝（`layerpalette.unsupported`）：无独立图层调色板，请用 `LAYER`。 |
| 470 | `LAYERPMODE` | 完整实现 | Turns on and off the tracking of changes made to layer settings for use by the LAYERP command. | `ON\|OFF`；文档头设置（AutoCAD 亦存入图纸），关闭后 `LAYERP` 不记录快照但变更仍应用；默认 ON、只有 OFF 写入 `document.json` → `variables.layer_pmode`（旧档逐字节不变）；一条 header-only revision、无撤销；裸命令报告当前值 |
| 471 | `LAYERSTATE` | 部分实现 | Saves, restores, and manages sets of layer settings that are called layer states. | `LAYERSTATE SAVE\|RESTORE\|LIST\|DELETE <name>`；最多 32 个命名快照（层属性+当前层+覆盖）；RESTORE 的多行图层属性写入经 `LayerPatch` 一条事务/一步撤销；命名表随 `.ymodel` 的 `variables.layer_states` 持久化；仍无 DWG 命名层状态表；`.las` 导入/导出已按 R60 接线（见 compatibility LAYERSTATE 行）；**2027-01-01**：新增 `cad_status.layerStates` 投影与管理器每行层数/恢复掩码摘要、上限提示（见上增补；不改变命令状态） |
| 472 | `LAYERSTATESAVE` | 部分实现 | Displays the New Layer State to Save dialog box, where you can provide a name and a description for a new layer state. | `LAYERSTATESAVE <name>` / `?` 经同一 `LayerStateSave` 路由落到同一层状态存储（与 `LAYERSTATE SAVE`/`LIST` 相同的 32 上限、同名替换与空名语法拒绝；无库写/修订/历史）；裸命令仍报告缺少对话框（`layerstatesave.needs_name`），`RESTORE`/`DELETE` 载荷按 `layerstatesave.option` 拒绝。仍缺：对话框与 DWG 命名层状态表（表已随 `.ymodel` 头部持久化）；`.las` 导入/导出仅调研 35，未实现。 |
| 473 | `LAYFRZ` | 完整实现 | Freezes the layer of selected objects. | 完整实现：跨模型空间/图纸空间/块成员选择；bare 冻结绘图级 `frozen`，`LAYFRZ VP [idx,…]`（或 `VIEWPORTS`）写每视口 `layer_overrides`（Vpfreeze）；当前层在目标视口包含 `CVPORT` 时拒绝；一条事务/一步撤销；交互对话框属 ADR 全局范围。 |
| 474 | `LAYISO` | 已实现 | Hides or locks all layers except those of the selected objects. | — |
| 475 | `LAYLCK` | 完整实现 | Locks the layer of a selected object. | 完整实现：跨模型空间/图纸空间/块成员选择（嵌套按有效层解析，含当前层）；只改 `locked`；一条事务/一步撤销；交互对话框属 ADR 全局范围。 |
| 476 | `-LAYMCH` | 完整实现 | Changes the layer of a selected object to match the layer of a selected object. | `LAYMCH` 的别名，同一实现：第一个选中对象的层为目标，其余顶层对象（模型/图纸空间，含顶层 INSERT）移入；一条事务/一步撤销 |
| 477 | `LAYMCH` | 完整实现 | Changes the layer of a selected object to match the destination layer. | 选择式：第一个选中对象的图层为目标，其余顶层对象（模型空间/图纸布局，含顶层 INSERT）移入（一条事务/一步撤销）；空选择/<2 对象/嵌套块成员/块定义成员/子图元按名拒绝；无交互 Select objects |
| 478 | `LAYMCUR` | 完整实现 | Sets the current layer to that of a selected object. | 预选择输入（不弹 Select objects）；取第一个选中对象的层（模型/图纸空间、块定义成员或嵌套拾取的有效层）并用既有的锁定/冻结/关闭当前层拒绝；仅会话状态 |
| 479 | `-LAYMRG` | 完整实现 | At the Command prompt, merges selected layers into a target layer. | `LAYMRG` 的命令行拼写，同一实现：实体重写 + 源层行删除 + 各图纸视口该层覆盖键剪除，一条事务/一步撤销。 |
| 480 | `LAYMRG` | 完整实现 | Merges selected layers into a target layer, removing them from the drawing. | 选择式：选中对象的层合并到当前层（重写模型/图纸/块内实体 + 删除源层行 + 剪除各图纸视口该层覆盖键），实体/布局/层行一条事务/一步撤销；当前层与 `0` 层不能作源；目标固定为当前层（声明的偏离）。 |
| 481 | `LAYOFF` | 已实现 | Turns off the layer of a selected object. | — |
| 482 | `LAYON` | 已实现 | Turns on all layers in the drawing. | — |
| 483 | `LAYOUT` | 完整实现 | Creates and modifies drawing layouts. | `NEW`/`SET`/`DELETE`/`RENAME` 不变；`COPY <source> <new-name>` 在一个校验批次里复制布局行、其全部视口（clip 含旧 3 点形、`model_to_paper` 比例、`layer_overrides`）、图纸空间实体（新 id）与存储的页面设置（标 Authored）；`AcDbViewport` 帧实体随视口以新 id 克隆并重指（无别名，诊断 `layout.copy.viewport_frames`；2026-12-20 第九十四轮）；`TEMPLATE` 为解析期具名拒绝（本构建无跨图纸模板导入，绝不映射成 `COPY`） |
| 484 | `LAYOUTMERGE` | 已实现 | Combines specified layouts into a single layout. | 把源布局的图纸空间实体移入目标并删除源布局（plot settings 级联），同一事务/一步撤销；同一布局拒绝 |
| 485 | `LAYOUTWIZARD` | 完整实现 | Creates a new layout tab and specifies page and plot settings. | 创建布局 + Authored 纸张 + 等分格视口排列（复用 `VPORTS` 网格助手），一条 `LayoutPatch`/一步撤销；未知排列/键具名拒绝；打印设备/打印样式/标题栏按请求逐条明说未实现，交互提示属全局范围。 |
| 486 | `LAYTHW` | 完整实现 | Thaws all layers in the drawing. | 无选择输入（载荷即拒绝）；解冻全部图层：绘图级 `frozen` 标志 + 每个图纸布局/视口的冻结覆盖（保留显式 `false` 覆盖、视口裁剪/矩阵与 `frozen_in_new_viewport`）；层补丁 + 布局补丁一条事务/一步撤销。 |
| 487 | `LAYTRANS` | 部分实现 | Translates the layers in the current drawing to specified layer standards. | 具名拒绝（`laytrans.unsupported`）：图层转换标准未实现。 |
| 488 | `LAYULK` | 完整实现 | Unlocks the layer of a selected object. | 完整实现：跨模型空间/图纸空间/块成员选择（嵌套按有效层解析）；只改 `locked`；一条事务/一步撤销；交互对话框属 ADR 全局范围。 |
| 489 | `LAYUNISO` | 已实现 | Restores all layers that were hidden or locked with the LAYISO command. | — |
| 490 | `LAYVPI` | 完整实现 | Freezes selected layers in all layout viewports except the current viewport. | 无索引 = 除 `CVPORT` 当前视口外的全部视口；显式索引优先；唯一视口即当前视口时 `layvpi.no_other_viewport`；一条事务/一步撤销 |
| 491 | `LAYWALK` | 完整实现 | Displays objects on selected layers and hides objects on all other layers. | 逗号分隔层名或层名通配过滤（`*`/`?`，与 `-LAYER ?` 同一规则、大小写不敏感）；保持命名/匹配层 + 当前层（会话覆盖，同 LAYISO 原子路径）；未知名/空/零匹配拒绝；对话框与逐对象 walk 属交互 chrome |
| 492 | `LEADER` | 部分实现 | Creates a line that connects annotation to a feature. | 同一共享引线计划（创建一个 MULTILEADER）；typed `CONTENT MTEXT\|BLOCK <name>\|TOLERANCE`（含空文本无内容，DXF 往返）；一条事务/一步撤销。仍缺：注释 `Copy an object`（内容类型无法表达）与设置对话框/箭头块选择/引线类型提示/注释比例（全局范围）。 |
| 493 | `LENGTHEN` | 完整实现 | Changes the length of objects and the included angle of arcs. | `DE`/`PER`/`TOT`/`DY`；`LINE`/`ARC`/开放多段线/椭圆弧/开放样条；开放样条缩短精确、延长为声明的端点切线直尾（增量精确，接缝 C0/G1，曲率不延续）；闭合/未钳制/退化/非正增量具名拒绝；一条事务/一步撤销。 |
| 494 | `LIGHT` | 部分实现 | Creates a light. | 具名拒绝（`light.unsupported: 3D light objects are not modeled`）。 |
| 495 | `LIGHTLIST` | 部分实现 | Displays the Lights in Model palette that lists all lights in the model. | 具名拒绝（`lightlist.unsupported: 3D light objects are not modeled`）。 |
| 496 | `LIGHTLISTCLOSE` | 部分实现 | Closes the Lights in Model palette. | 具名拒绝（`lightlistclose.unsupported: 3D light objects are not modeled`）。 |
| 497 | `LIMITS` | 完整实现 | Sets an invisible rectangular boundary in the drawing area that can limit the grid display and limit clicking or entering point locations. | `LIMITS <minx> <miny> <maxx> <maxy>` 一次修订写两角；`SETVAR LIMMIN|LIMMAX` 保留另一角（缺角 `limits.other_corner_unset`，不编造）；导出回写两个头变量（半存状态 `export.note.limits_half_stored`）；`LIMITS ON|OFF`（LIMCHECK）具名拒绝（本构建无点钳制路径）；无撤销步（`limits.no_history`） |
| 498 | `LINE` | 已实现 | Create a series of contiguous line segments. Each segment is a line object that can be edited separately. | — |
| 499 | `-LINETYPE` | 完整实现 | At the Command prompt, loads, sets, and modifies linetypes. | `LIST`/`SET <name>`；**`CREATE <name> <dash>,<gap>,… [DESCRIPTION <text>]`**（名称按共享命名语法、重复大小写不敏感 `linetype.exists`、`Continuous` 保留、图案按 DXF 组 49 元素校验：正=划、负=空、有限、至少一段可见划 `linetype.bad_pattern`）与 **`DELETE <name>`**（在用 `linetype.in_use` 报出引用者、`linetype.continuous_undeletable`）真写线型表，一条事务/一步撤销；导出写全部行、导入可重建，创建行有往返测试；`-LINETYPE` 同选择子/同解析器/同处理器；`DESCRIPTION` 带文本按 `linetype.description_not_modelled` 拒绝（行无描述列） |
| 500 | `LINETYPE` | 完整实现 | Loads, sets, and modifies linetypes. | `LIST`/`SET <name>`；**`CREATE <name> <dash>,<gap>,… [DESCRIPTION <text>]`**（名称按共享命名语法、重复大小写不敏感 `linetype.exists`、`Continuous` 保留、图案按 DXF 组 49 元素校验：正=划、负=空、有限、至少一段可见划 `linetype.bad_pattern`）与 **`DELETE <name>`**（在用 `linetype.in_use` 报出引用者、`linetype.continuous_undeletable`）真写线型表，一条事务/一步撤销；导出写全部行、导入可重建，创建行有往返测试；`-LINETYPE` 同选择子/同解析器/同处理器；`DESCRIPTION` 带文本按 `linetype.description_not_modelled` 拒绝（行无描述列） |
| 501 | `LIST` | 已实现 | Displays property data for selected objects. | 读取当前选择；报告模型/图纸/块空间、图层、draw order、颜色/线型/线宽/透明度/线型比例/可见性、文字样式/标注样式/块名与几何摘要；厚度/拉伸方向属未建模的全局范围 |
| 502 | `LIVESECTION` | 部分实现 | Turns on live sectioning for a selected section object. | 具名拒绝（`livesection.unsupported: this build has no section-object model`）。 |
| 503 | `LOAD` | 部分实现 | Makes the symbols in compiled shape (SHX) files available for use by the SHAPE command. | 具名拒绝（`load.unsupported: this build has no SHX shape-file loader`）。 |
| 504 | `LOFT` | 部分实现 | Creates a 3D solid or surface in the space between several cross sections. | 具名拒绝（`loft.unsupported: 3D loft is not implemented`）。 |
| 505 | `LOGFILEOFF` | 部分实现 | Closes the command history log file opened by LOGFILEON. | 会话令牌置关（`logfileoff.toggled`）；无日志文件。 |
| 506 | `LOGFILEON` | 部分实现 | Writes the contents of the command history to a file. | 会话令牌置开（`logfileon.toggled`）；无日志文件。 |
| 507 | `LSP` | 部分实现 | Displays a list of all available AutoLISP commands, functions, and variables. | 具名拒绝（`lsp.unsupported: this build has no AutoLISP runtime or compiler`）。 |
| 508 | `LSPSURF` | 部分实现 | Displays the contents of an AutoLISP file by individual functions. | 具名拒绝（`lspsurf.unsupported: this build has no AutoLISP runtime or compiler`）。 |
| 509 | `LTSCALE` | 完整实现 | Sets the global linetype scale factor. | 一个正有限小数；写数据库 `$LTSCALE`（一次 revision，无撤销）；DXF 导出写 `9/$LTSCALE` + `40`（不转换），SAVE→OPEN 往返；不可表示值声明 `export.note.linetype_scale` 并保留默认 1.0 |
| 510 | `-LWEIGHT` | 部分实现 | Sets the current lineweight, lineweight display options, and lineweight units. | 同一线宽显示报告的命令行拼写。 |
| 511 | `LWEIGHT` | 部分实现 | Sets the current lineweight, lineweight display options, and lineweight units. | 只读报告会话线宽显示令牌（默认 ON，`lweight.report`）；渲染器不消费该标志，LWEIGHT 对话框未实现。 |
| 512 | `MAKELISPAPP` | 部分实现 | Compiles one or more AutoLISP (LSP) source files into an application (VLX) file that can be distributed to users and protect your code. | 具名拒绝（`makelispapp.unsupported: this build has no AutoLISP runtime or compiler`）。 |
| 513 | `MARKUP` | 部分实现 | Opens the Markup Set Manager. | 具名拒绝（`markup.unsupported: this build has no collaboration markup/trace model`）。 |
| 514 | `-MARKUPASSIST` | 部分实现 | At the Command prompt, analyzes an imported markup and can help place text callouts and revision clouds faster and with less manual effort. | 具名拒绝（`-markupassist.unsupported: this build has no collaboration markup/trace model`）。 |
| 515 | `MARKUPASSIST` | 部分实现 | Analyzes an imported markup and can help place text callouts and revision clouds faster and with less manual effort. | 具名拒绝（`markupassist.unsupported: this build has no collaboration markup/trace model`）。 |
| 516 | `MARKUPCLOSE` | 部分实现 | Closes the Markup Set Manager. | 具名拒绝（`markupclose.unsupported: this build has no collaboration markup/trace model`）。 |
| 517 | `-MARKUPIMPORT` | 部分实现 | At the command prompt, imports a marked up drawing (image/pdf) in-place into your DWG as a new trace. | 具名拒绝（`-markupimport.unsupported: this build has no collaboration markup/trace model`）。 |
| 518 | `MARKUPIMPORT` | 部分实现 | Imports a marked up drawing (image/pdf) in-place into your DWG as a new trace. | 具名拒绝（`markupimport.unsupported: this build has no collaboration markup/trace model`）。 |
| 519 | `MASSPROP` | 完整实现 | Calculates the mass properties of selected 2D regions or 3D solids. | 闭合圆/整椭圆/闭合折线 + **闭合 SPLINE（采样）** + **HATCH 环嵌套净面积**；**二阶矩 `Ix/Iy/Ixy`（绕形心）、`J`、`kx/ky`，汇总另给主惯性矩 `I1/I2`、主轴 `axis1/axis2`、主角与坐标系**；圆/椭圆/折线（含 bulge 圆缺）/解析填充环为精确值，样条与导入被拉直的填充边为采样并标注 `exact=false`；**3D body（C3a，2026-11-17）**：精确 `Body3d{Solid, Exact}` 经注入模型器**同步**报体积/表面积/质心/`Ixx`/`Iyy`/`Izz`/`Iyz`/`Izx`/`Ixy`（density 1.0、请求相对精度 1e-6、**显示网格不参与**），稳定拒绝 `massprop.body_modeler_unavailable`/`body_not_liftable`（模型器拒绝该 B-Rep：曲面已可 lift，剩下的是无 `(u,v)` box / 无精确 pcurve / 多壳·空腔等结构性原因）/`body_kernel_failed`/`body_not_exact`/`body_not_solid`/`mixed_selection`；区域的体积/质量/密度/3D 惯性矩仍按名拒绝（`massprop.solid_unsupported`），`Add`/`Subtract`、`.mpr` 仍未建模；证据仅 Linux 契约/单元（body 含 `cad-cli-tools` 真实内核的 BOX/CYLINDER 用例），无 GPU/像素 |
| 520 | `MATBROWSERCLOSE` | 部分实现 | Closes the Materials Browser. | 具名拒绝（`matbrowserclose.unsupported: this build has no material/texture model`）。 |
| 521 | `MATBROWSEROPEN` | 部分实现 | Opens the Materials Browser. | 具名拒绝（`matbrowseropen.unsupported: this build has no material/texture model`）。 |
| 522 | `MATCHCELL` | 完整实现 | `MATCHCELL <src_r> <src_c> <dst_r> <dst_c> […]` 复制源单元格的**完整逐格格式**：文字高、文字样式（名/id/字体）、四条边框、**对齐（1–9）与文字旋转**、文字色/填充/单元格边距/数据格式三元组；**目标 cell 的 `state` 不复制**；文本、合并跨度与位置不动；目标格式锁/只读 `matchcell.format_locked`、无目标 `matchcell.no_targets`、无变化 `matchcell.unchanged`；一次重建/一条事务/一步撤销 |
| 523 | `MATCHPROP` | 已实现 | Applies the properties of a selected object to other objects. | Basic 六项 + Settings 子集；Text 组复制文字样式与字体、Dimension 组复制标注样式、Hatch 组复制填充样式/图案/渐变；**不**复制字高、标注覆盖值与填充原点（与 AutoCAD 一致）；异类目标跳过该组并报告 |
| 524 | `MATEDITORCLOSE` | 部分实现 | Closes the Materials Editor. | 具名拒绝（`mateditorclose.unsupported: this build has no material/texture model`）。 |
| 525 | `MATEDITOROPEN` | 部分实现 | Opens the Materials Editor. | 具名拒绝（`mateditoropen.unsupported: this build has no material/texture model`）。 |
| 526 | `MATERIALASSIGN` | 部分实现 | Assigns the material defined in the CMATERIAL system variable to the objects you select. | 具名拒绝（`materialassign.unsupported: this build has no material/texture model`）。 |
| 527 | `MATERIALATTACH` | 部分实现 | Associates materials with layers. | 具名拒绝（`materialattach.unsupported: this build has no material/texture model`）。 |
| 528 | `MATERIALMAP` | 部分实现 | Adjusts how a texture is mapped to a face or an object. | 具名拒绝（`materialmap.unsupported: this build has no material/texture model`）。 |
| 529 | `MATERIALS` | 部分实现 | Opens the Materials Browser. | 只读报告：文档材质（名称/颜色/涂刷数量）+ 内置调色板名称；涂刷用 `PAINT <名称>`（ADR-0062），没有浏览器面板/纹理/面级材质 |
| 530 | `MATERIALSCLOSE` | 部分实现 | Closes the Materials Browser. | 具名拒绝（`materialsclose.unsupported: this build has no material/texture model`）。 |
| 531 | `MEASURE` | 部分实现（2026-12-19 起） | Creates point objects or blocks at measured intervals along the length or perimeter of an object. | `MEASURE <interval>`：在**当前选择的一条**曲线上按固定**弧长**间距放 `POINT`（`LINE`/`ARC`/开放 `LWPOLYLINE`/`SPLINE`/椭圆弧；`CIRCLE`/整圈 `ARC`/完整 `ELLIPSE`/周期闭合折线含起点 mark）；开放曲线**不在端点之外**放点、余量如实保留；每个 mark 是活动层模型空间的新 `POINT`，源曲线保留，一条事务/一步撤销。裸 `MEASURE` 为 `measure.needs_interval`；`MEASURE B …`/`MEASURE BLOCK …` 不在文法内（句子指向 `DIVIDE` 的块选项），**块放置未实现**；测量入口的真实名字是 `DIST`/`AREA`/`MEASUREGEOM` |
| 532 | `MEASUREGEOM` | 完整实现 | Measures the distance, radius, angle, area, and volume of selected objects, a sequence of points, or dynamically. | `MEASUREGEOM DISTANCE\|ANGLE\|AREA\|POLYLINE` 复用既有工具；`RADIUS` 报告单个 ARC/CIRCLE；`VOLUME` 走单一体精确 MASSPROP body 路径（多体/非实体按名拒绝）；裸名/未知选项按名拒绝；只读 |
| 533 | `MENU` | 部分实现 | Obsolete. Loads a customization file. | 具名拒绝（`menu.unsupported`）：本构建无菜单文件模型，界面固定。 |
| 534 | `MESH` | 部分实现 | Creates a 3D mesh primitive object such as a box, cone, cylinder, pyramid, sphere, wedge, or torus. | 具名拒绝（`mesh.unsupported: free-form mesh creation is not implemented`）。 |
| 535 | `MESHCAP` | 部分实现 | Creates a mesh face that connects open edges. | 具名拒绝（`meshcap.unsupported: mesh capping is not implemented`）。 |
| 536 | `MESHCOLLAPSE` | 部分实现 | Merges the vertices of selected mesh faces or edges. | 具名拒绝（`meshcollapse.unsupported: mesh collapse is not implemented`）。 |
| 537 | `MESHCREASE` | 部分实现 | Sharpens the edges of selected mesh subobjects. | 具名拒绝（`meshcrease.unsupported: mesh creasing is not implemented`）。 |
| 538 | `MESHEXTRUDE` | 部分实现 | Extends a mesh face into 3D space. | 具名拒绝（`meshextrude.unsupported: mesh extrusion is not implemented`）。 |
| 539 | `MESHMERGE` | 部分实现 | Merges adjacent faces into a single face. | 具名拒绝（`meshmerge.unsupported: mesh merge is not implemented`）。 |
| 540 | `MESHOPTIONS` | 部分实现 | Displays the Mesh Tessellation Options dialog box, which controls default settings for converting existing objects to mesh objects. | 具名拒绝（`meshoptions.unsupported: no mesh tessellation options model`）。 |
| 541 | `MESHPRIMITIVEOPTIONS` | 部分实现 | Displays the Mesh Primitive Options dialog box, which sets the tessellation defaults for primitive mesh objects. | 具名拒绝（`meshprimitiveoptions.unsupported: no mesh primitive options model`）。 |
| 542 | `MESHREFINE` | 部分实现 | Multiplies the number of faces in selected mesh objects or faces. | 具名拒绝（`meshrefine.unsupported: mesh refinement is not implemented`）。 |
| 543 | `MESHSMOOTH` | 部分实现 | Converts 3D objects such as polygon meshes, surfaces, and solids to mesh objects. | 具名拒绝（`meshsmooth.unsupported: mesh smoothing conversion is not implemented`）。 |
| 544 | `MESHSMOOTHLESS` | 部分实现 | Decreases the level of smoothness for mesh objects by one level. | 具名拒绝（`meshsmoothless.unsupported: no mesh smoothness level model`）。 |
| 545 | `MESHSMOOTHMORE` | 部分实现 | Increases the level of smoothness for mesh objects by one level. | 具名拒绝（`meshsmoothmore.unsupported: no mesh smoothness level model`）。 |
| 546 | `MESHSPIN` | 部分实现 | Spins the adjoining edge of two triangular mesh faces. | 具名拒绝（`meshspin.unsupported: mesh edge spin is not implemented`）。 |
| 547 | `MESHSPLIT` | 部分实现 | Splits a mesh face into two faces. | 具名拒绝（`meshsplit.unsupported: mesh face split is not implemented`）。 |
| 548 | `MESHUNCREASE` | 部分实现 | Removes the crease from selected mesh faces, edges, or vertices. | 具名拒绝（`meshuncrease.unsupported: mesh uncreasing is not implemented`）。 |
| 549 | `MIGRATEMATERIALS` | 部分实现 | Finds any legacy materials in Tool Palettes and converts them to generic type. | 具名拒绝（`migratematerials.unsupported: this build has no material/texture model`）。 |
| 550 | `MINSERT` | 已实现 | Inserts multiple instances of a block in a rectangular array. | `MINSERT <block> <rows> <cols> <row_spacing> <col_spacing> <x> <y>`：矩形 INSERT 阵列，ARRAYRECT 单元规则 + INSERT `T(i)·T(-base)`，一条事务；独立副本（域无 MINSERT 实体，非关联） |
| 551 | `MIRROR` | 完整实现 | Creates a mirrored copy of selected objects. | `MIRRTEXT=0`/`1` 可读镜像与真反射（字形镜像位 + 半转）、`MIRROR ERASE YES/NO`、标注重合成；文字镜像位随 `.ymodel` minor 15 与 DXF/DWG 往返；无镜像表示的种类按名拒绝 |
| 552 | `MIRROR3D` | 部分实现 | Creates a mirrored copy of selected 3D objects across a mirroring plane. | `MIRROR3D X\|Y\|Z` 关于世界坐标平面镜像复制并保留源对象（复用既有 MIRROR 写路径），一次事务/一步撤销；无三点自定义平面/无交互平面拾取。 |
| 553 | `MKLTYPE` | 部分实现 | Creates a linetype definition based on selected objects and stores them in a specified linetype definition (LIN) file. | 具名拒绝（`mkltype.unsupported: this build has no .lin definition-file writer`）。 |
| 554 | `MKSHAPE` | 部分实现 | Creates a shape definition based on selected objects. | 具名拒绝（`mkshape.unsupported: this build has no SHX shape compiler`）。 |
| 555 | `MLEADER` | 完整实现 | Creates a multileader object. | 单簇/单线；旧 4 坐标创建 = 2 顶点，typed `PATH <count> …` 创建 = 2..=64 顶点（首点 arrow、末点 landing、中间 bends；`LINE` 折线 / `SPLINE` 真 NURBS 曲线（4 顶点三次 B-spline），`INVISIBLE` 不绘制；超界 `mleader.point_budget`、连续重合 `mleader.leader_degenerate`、非有限/离面拒绝零写入；旧 4 坐标输出逐字不变；`mleader.vertices` 报告实际顶点数，`mleader.spline_two_vertices` 仅 2 顶点样条保留）；**创建选项 `PATHTYPE LINE|SPLINE`（省略时按解析样式的路径，Standard 默认直线；显式选项写逐线 `170`+覆盖位 1）、`DOGLEG <len>`、`DOGLEGANGLE <deg>`、`ATTACH <1-3> <0-10>` 已实现**（落库到组 `40`/`11`/`179`/`173`/`171`/`174`，经唯一派生规则 `created_with_options`，DXF 往返）；狗腿/箭头/字高默认取 `Standard` 样式表 | 单簇/单线；旧 4 坐标 = 2 顶点输入，`PATH <count> …` = 2..=64 顶点输入（路径类型按 `PATHTYPE` 或样式）；**创建选项** `PATHTYPE LINE|SPLINE`/`DOGLEG`/`DOGLEGANGLE`/`ATTACH`/`STYLE <name>`/`TEXTANGLE HORIZONTAL|PARALLEL|OPTIMIZED`（`174` 实体覆盖 + `175` 样式继承，掩码 `0x2000`）**与无内容创建**（`172 = 0`）全部实现并 DXF 往返；默认值与旧写入器逐字节相同（`174/175 = 1`、掩码 0）| 单簇/单线；旧 4 坐标 2 点输入或 `PATH` 2..=64 点输入；创建选项 `DOGLEG`/`DOGLEGANGLE`/`ATTACH`/`STYLE <name>`/`TEXTANGLE HORIZONTAL|PARALLEL|OPTIMIZED`（实体 `174` + 样式 `175` + 掩码 `0x2000`）与**四种内容类型** `CONTENT MTEXT\|BLOCK <name>\|TOLERANCE`（含无内容，实体 `172`、样式 `170`）全部实现并 DXF 往返；块内容写真实 `BLOCK_RECORD` 且**按块基点摆放**（`T(loc)·R·S·T(−base)`，基点创建时从 `BlockMetadata` 解析并存入载荷，显示与导出都不再回读定义；无基点按 `mleader.block_metadata_missing` 拒绝）；公差框与 `TOLERANCE` 共用同一域规则；默认 MText/无内容的输出逐字节不变 | **声明的边界（非静默丢失）**：块属性（`330/177/44/302`）不应用/不绘制（导入具名原因，块属性属全局范围）；`CONTEXT_DATA 47/14/93` 无模型归属（写默认值，颜色归入「每实体一色」）；**供方**公差识别受限（acadrust 0.6.8 的实体读取器把 `172 = 3` 折成 none，源码若样式 `170` 非 Tolerance 仍读作文本，上游限制，具名）；`MLEADERALIGN`/`MLEADERCOLLECT`/`TEXTEDIT` 对非文本内容按名拒绝（其语义是字符串合并）；无交互 `Options` 子提示；`CONTENT_DATA 15` 与块基点的配对关系按 INSERT 一致的读法实现，**未**用供方非零基点块核对 |
| 556 | `MLEADERALIGN` | 部分实现 | Aligns and spaces selected multileader objects. | `LEFT/RIGHT/CENTER [spacing]` 对齐多条 MULTILEADER 的文字 X 或等距纵排；`DISTRIBUTE [spacing]` 在首尾文字 X 之间等距分布（给定间距时从最左文字 X 起按该间距）；`COLUMN <count> <spacing>` 按列数/统一网格间距排成多列（声明扩展，见上表行；官方 2026 列排属于 MLEADERCOLLECT）；箭头锚定，其余顶点/根落点/文字整体平移；一条事务/一步撤销；无变化 `mleaderalign.unchanged` 空操作；四种模式互斥；无交互式参考点拾取/选项子提示 |
| 557 | `MLEADERCOLLECT` | 完整实现 | Organizes selected multileaders that contain blocks into rows or columns, and displays the result with a single leader. | 合并 ≥2 MULTILEADER 为一条（根/线拼接、文本以 `\P` 连接、根落点重定向）并删除源，一条事务/一步撤销；**样式/覆盖掩码/平面不一致的源现在接受**：逐线路径类型（`170`，覆盖字 `93` bit1）与箭头大小（`40`，bit16）按逐线覆盖保留，各根保留自身狗腿（`40`/`11`），无逐线组的字段（文本高 `41`、landing gap `145`、文字样式 `343`、实体缩放 `45`、使能位 `290/291`）与唯一的平面框（`110/111/112/297`）取自首条并逐项报告（`mleadercollect.style_adopted`/`.plane_adopted`）；带 `reserved` 源数据仍按名拒绝；DXF 往返测试覆盖 |
| 558 | `MLEADEREDIT` | 完整实现 | Adds leader lines to, or removes leader lines from, a multileader object. | `ADD <x> <y>` / `REMOVE <index>`（可清空一个根，整条最后一条 `mleaderedit.last_line`）+ **`PATHTYPE <i> LINE|SPLINE|INVISIBLE`**（组 `170` + 覆盖字 `93` bit1；`SPLINE` 由当前顶点重建 NURBS 曲线显示，切回 `LINE` 保留顶点并回到折线，`INVISIBLE` 继续不绘制路径/箭头；>1024 顶点按 `mleaderedit.spline_budget`、全重合顶点/不足按 `mleaderedit.spline_degenerate`/`spline_vertices` 按名拒绝且零写入）、**`ARROWSIZE <i> <size>`**（组 `40` + bit16）、**`BYSTYLE <i> PATH|ARROW`**（清位并从样式重盖）；全部经唯一 MULTILEADER 写入器往返；一条事务/一步撤销，索引越界/不可用尺寸按名拒绝；多顶点线（创建 `PATH` 或导入）`ADD` 保留原折点、`PATHTYPE` 按全部当前顶点重建（4 顶点三次样条）、`REMOVE` 按 0-based 线索引；`ADD` 语义仍是追加一条**引线**（不是加点）；`ADDVERTEX <line> <index> <x> <y>` / `REMOVEVERTEX <line> <index>`（R61）逐顶点编辑单条线的 bends：插入 index 1..=len-1、只删内部顶点（arrow 与派生 dogleg_start 结构顶点按 `mleaderedit.vertex_endpoint` 拒绝；删除内部顶点重连邻点并把上一折点直连 dogleg_start，root landing/text 不动），顶点数 2..=1024（`mleaderedit.vertex_budget`）、非有限/离面/连续重合/索引按 `mleaderedit.vertex`/`.plane`/`.vertex_degenerate`/`.vertex_index` 拒绝零写入，LINE/SPLINE 按当前顶点经唯一 `MultiLeaderGeometry::new` 重建（SPLINE degree `min(3, n-1)`，与创建一致） |
| 559 | `MLEADERSTYLE` | 已实现 | Creates and modifies multileader styles. | `?`/`LIST`/`SET`/`NEW`/`RENAME`/`DELETE`/`MODIFY`；一条 mleader-style patch/一步撤销；`Standard` 不可删；新 MLEADER 解析当前样式；既有引线保留烘焙快照 |
| 560 | `-MLEDIT` | 部分实现 | Edits multiline intersections, breaks, and vertices. | `MLEDIT` 的命令行拼写，同一实现与边界 |
| 561 | `MLEDIT` | 部分实现 | Edits multiline intersections, breaks, and vertices. | 两独立 LINE 的可表示子集：`MERGE/CLOSED/CROSS/TEE` 清理（把各自最近端点 trim/extend 到交点）、`OPEN` 在交点断开、`BREAK` 移除两条平行线之间的带；一条事务；导入的 `AcDbMline` 复合体按名拒绝；无 join/cap/fill/顶点模型（`mledit.residual`） |
| 562 | `MLINE` | 部分实现 | Creates multiple parallel lines. | 2..=1024 点基线，每段每元素一条 `LINE`，拐点按**斜接（miter）**偏移对齐（默认 MLINE 接头）；180° 反向按 `mline.join_degenerate` 拒绝；无 cap/fill、无 `AcDbMline` 实体 |
| 563 | `MLSTYLE` | 部分实现 | Creates, modifies, and manages multiline styles. | 最多 16 个命名样式，喂 MLINE；名称/间距/当前行随 `.ymodel` 的 `variables.multiline_styles` 持久化；不写 DWG |
| 564 | `MOCORO` | 部分实现 | Moves, copies, rotates, and scales selected objects with a single command. | `MOVE|COPY dx dy`、`ROTATE bx by degrees`、`SCALE bx by factor` 作用于当前选择；委托既有 MOVE/COPY/ROTATE/SCALE 路径；COPY 一条事务/一步撤销，其余原地变换；无交互 gizmo |
| 565 | `MODEL` | 已实现 | Switches from a named layout tab to the Model tab. | payload-free 选择子，复用 SPACE MODEL 的校验 + 自动取景；Model 标签页走同一命令 |
| 566 | `MOVE` | 已实现 | Moves objects a specified distance in a specified direction. | — |
| 567 | `MOVEBAK` | 部分实现 | Changes the destination folder for drawing backup (BAK) files. | 具名拒绝（`movebak.unsupported: the backup-folder location is owned by the host filesystem`）。 |
| 568 | `MPEDIT` | 部分实现 | Edits multiple polylines; also converts multiple line and arc objects to polyline objects. | 对每个选中 LWPOLYLINE 应用 `CLOSE\|OPEN\|REVERSE`；`WIDTH <w>` 经共享 PEDIT 写整批统一宽度；其余选项委托 PEDIT（`LTYPE GEN` 共享 `plinegen` 具名拒绝）；异质批按 PEDIT 规则整批拒绝；一条事务 |
| 569 | `MREDO` | 部分实现 | Reverses the effects of several previous UNDO or U commands. | 重做 N 步（默认 1），每步一条历史移动；空栈拒绝；不足时 `mredo.partial` |
| 570 | `MSLIDE` | 部分实现 | Creates a slide file of the current model viewport or the current layout. | 具名拒绝（`mslide.unsupported: this build has no slide (SLD) writer`）。 |
| 571 | `MSPACE` | 部分实现 | In a layout, switches from paper space to model space in a layout viewport. | 复用 `MODEL`/`SPACE` 会话路径切到模型空间；仅会话状态，已在该空间为 `mspace.noop`，不写库。 |
| 572 | `MSTRETCH` | 完整实现 | Stretches objects with multiple crossing windows and crossing polygons. | `MSTRETCH <base_x> <base_y> <delta_x> <delta_y> <x1> <y1> <x2> <y2> [<x1> <y1> <x2> <y2> …]` 与载荷一一对应（窗口是逻辑像素，base/delta 是世界点）；奇数 token 按 `mstretch.argument_odd` 拒绝（绝不截断半个窗口）；退化窗口/零位移由规划器在事务前拒绝；一个包络计划、一条事务/一步撤销 |
| 573 | `MTEDIT` | 部分实现 | Edits multiline text. | `TEXTEDIT` 的别名（同一 `CommandId`/路径）；编辑当前单选的 Text/MText/MULTILEADER 字符串；无第二编辑路径 |
| 574 | `-MTEXT` | 部分实现 | Creates a multiline text object. | `MTEXT` 创建工具的别名（同一两角 + 终端文本捕获）；无第二实现 |
| 575 | `MTEXT` | 部分实现 | Creates a multiline text object. | 两角宽度模型；无行距/分栏/背景填充；第九十五/九十六轮：格式写回 UI（raw/plain 源映射、真实选区 B/I/U/Overline/Strike/Color Chooser（ACI/ByLayer/ByBlock/真彩）/Clear 6 属性，本地 Undo/Redo 100 步，Ribbon 仍 pending） |
| 576 | `MULTIPLE` | 完整实现 | Repeats the next command until canceled. | 裸命令/`MULTIPLE <捕获命令>` 武装捕获重复：每次成功确认后经唯一确认漏斗重开同一捕获（`multiple.repeated`），`Esc`/`CANCEL` 停止，重开失败 `multiple.repeat_failed`，512 次守卫 `multiple.repeat_limit`；一次性/测量命令按名 `multiple.not_repeatable` 拒绝且不武装；无库写/修订/历史。 |
| 577 | `MVIEW` | 完整实现 | Creates and controls layout viewports. | 矩形（2 点）与多边形（≥3 点）视口创建并真实渲染；导入的多边形边界（DXF 组 340 → 边界实体）解析为真多边形；退化/自交/非共面按 `mview.*`/`viewport.polygon_*` 拒绝；同一次写入链接一个 `AcDbViewport` 帧实体（minor 63；几何编辑 `viewport.not_a_polyline`）；**第九十五轮（P1）**：`MVIEW LOCK\|UNLOCK [<index>]`、`HIDEPLOT ON\|OFF [<index>]`、`MVIEW POLY <x> <y> ...` 真实（目标 = 显式 0 基索引或 `CVPORT` 当前视口；一条事务/一步撤销；值不变 `mview.unchanged`；`ON/OFF`/`SHADEPLOT`/`FIT`/`RESTORE`/`LAyer`/`OBJECT` 按名拒绝 `mview.*_not_implemented`）；属性行 `viewport_locked`/`viewport_hide_plot` 可写（另两行只读 `viewport.read_only`）；`hide_plot`/图层 Plot 列走打印窄规则，`locked` 令 `VPSCALE`/`ALIGNSPACE`/`VPSYNC` 拒绝 |
| 578 | `MVSETUP` | 部分实现 | Sets up the specifications of a drawing. | `MVSETUP <rows> <cols> <scale>` 在活动图纸布局建等分视口网格并设比例（第九十五轮同批为每个视口建链接 `AcDbViewport` 帧实体）；非 AutoCAD Standard 配置；无 Align/Create/Options/title-block 提示 |
| 579 | `NAVBAR` | 部分实现 | Provides access to viewing tools from a unified interface. | 真实设置写入 `NAVBAR [ON\|OFF]`（持久化导航栏可见性）；无 SteeringWheels/ShowMotion/3Dconnexion。 |
| 580 | `NAVSMOTION` | 部分实现 | Provides an on-screen display for creating and playing back cinematic camera animations for design review, presentation, and bookmark-style navigation. | 具名拒绝（`navsmotion.unsupported: this build has no 3D navigation/ViewCube model`）。 |
| 581 | `NAVSMOTIONCLOSE` | 部分实现 | Closes the ShowMotion interface where you can navigate within a drawing by selecting a named view. | 具名拒绝（`navsmotionclose.unsupported: this build has no 3D navigation/ViewCube model`）。 |
| 582 | `NAVSWHEEL` | 部分实现 | Provides access to enhanced navigation tools that are quickly accessible from the cursor. | 具名拒绝（`navswheel.unsupported: this build has no 3D navigation/ViewCube model`）。 |
| 583 | `NAVVCUBE` | 部分实现 | Indicates the current viewing direction. Dragging or clicking the ViewCube rotates the scene. | 真实设置写入 `NAVVCUBE [ON\|OFF]`（按当前 2D/3D 视图类别切显示位）；`PROPERTIES` 具名拒绝；无罗盘/边角目标/动画。 |
| 584 | `NCOPY` | 部分实现 | Copies objects that are contained in an xref, block, or DGN underlay. | 真实编辑：选中块参照成员按世界变换复制到模型空间；一条事务/一步撤销；无嵌套选择界面。 |
| 585 | `NETLOAD` | 部分实现 | Loads a .NET application. | 具名拒绝（`netload.unsupported: no .NET application loader model`）。 |
| 586 | `NEW` | 已实现 | Starts a new drawing. | — |
| 587 | `NEWSHEETSET` | 部分实现 | Creates a new sheet set data file that manages drawing layouts, file paths, and project data. | 具名拒绝（`newsheetset.unsupported: this build has no sheet-set model`）。 |
| 588 | `NEWSHOT` | 部分实现 | Creates a named view with motion that is played back when viewed with ShowMotion. | 具名拒绝（`newshot.unsupported: this build has no ShowMotion named-view/motion model`）。 |
| 589 | `NEWVIEW` | 完整实现 | Saves a new, named view from the display in the current viewport, or by defining a rectangular window. | typed `NEWVIEW <name>` / `NEWVIEW WINDOW <name> <x1> <y1> <x2> <y2>`；写入 `tables/views.json`，一条事务/一步撤销；窗口仅 2D 正交；无对话框/缩略图（全局范围）。 |
| 590 | `-OBJECTSCALE` | 部分实现 | From the Command prompt, adds or deletes supported scales for annotative objects. | 具名拒绝（`-objectscale.unsupported`）：同一拒绝的命令行拼写。 |
| 591 | `OBJECTSCALE` | 部分实现 | Adds or deletes supported scales for annotative objects. | 具名拒绝（`objectscale.unsupported`）：无注释性对象模型。 |
| 592 | `OFFSET` | 已实现 | Creates concentric circles, parallel lines, and parallel curves. | `Through`/`Erase`/`Layer`/`Multiple`(单步)/固定距离；椭圆与椭圆弧→**样条**；`OFFSETGAPTYPE` Sharp/Fillet/Chamfer（含闭合环全部 wrap 角）；闭合环自交拒绝；开放折线远端自交未检查（AutoCAD 未文档化） |
| 593 | `OFFSETEDGE` | 部分实现 | Creates a closed polyline or spline object that is offset at a specified distance from the edges of a selected planar face on a 3D solid or surface. | 具名拒绝（`offsetedge.unsupported: no 3D face/edge offset model`）。 |
| 594 | `OLECONVERT` | 部分实现 | Specifies a different source application for an embedded OLE object, and controls whether the OLE object is represented by an icon. | 具名拒绝（`oleconvert.unsupported: this build has no OLE object storage model`）。 |
| 595 | `OLELINKS` | 部分实现 | Updates, changes, and cancels a selected linked OLE object. | 具名拒绝（`olelinks.unsupported: this build has no OLE object storage model`）。 |
| 596 | `OLEOPEN` | 部分实现 | Opens the selected OLE object in its source application. | 具名拒绝（`oleopen.unsupported: this build has no OLE object storage model`）。 |
| 597 | `OLERESET` | 部分实现 | Restores the selected OLE object to its original size and shape. | 具名拒绝（`olereset.unsupported: this build has no OLE object storage model`）。 |
| 598 | `OLESCALE` | 部分实现 | Controls the size, scale, and other properties of a selected OLE object. | 具名拒绝（`olescale.unsupported: this build has no OLE object storage model`）。 |
| 599 | `OOPS` | 完整实现 | Restores erased objects. | 恢复最近一次 ERASE 整批 + `BLOCK` 移出的整批；新 id；重复为 `oops.already_restored`，撤销恢复后快照重新可用 | `WBLOCK` 无删除路径（声明） |
| 600 | `OPEN` | 已实现 | Opens an existing drawing file. | — |
| 601 | `OPENDWFMARKUP` | 部分实现 | Opens a DWF or DWFx file that contains markups. | 具名拒绝（`opendwfmarkup.unsupported: this build has no DWF markup model`）。 |
| 602 | `OPENFROMWEBMOBILE` | 部分实现 | Opens a drawing file from your online Autodesk Account. | 具名拒绝（`openfromwebmobile.unsupported: no Autodesk Account (web/mobile) file-exchange model`）。 |
| 603 | `OPENSHEETSET` | 部分实现 | Opens a selected sheet set. | 具名拒绝（`opensheetset.unsupported: no sheet-set (DST) model`）。 |
| 604 | `OPTIONS` | 已实现 | Customizes the program settings. | chrome 本地选择子：打开选项对话框 |
| 605 | `ORTHO` | 已实现 | Constrains cursor movement to the horizontal or vertical direction. | — |
| 606 | `OSNAP` | 已实现 | Sets running object snap modes. | — |
| 607 | `-OVERKILL` | 完整实现 | Removes duplicate or overlapping lines, arcs, and polylines. Also, combines partially overlapping or contiguous ones. | `OVERKILL` 的命令行拼写：同一语法、同一去重实现，同输入产出字节级相同结果；非法参数由共享语法拒绝且不记录 |
| 608 | `OVERKILL` | 已实现 | Removes duplicate or overlapping lines, arcs, and polylines. Also, combines those that are partially overlapping or contiguous. | 容差（`0`=精确）、忽略 Color/Layer/Linetype/LTScale/Lineweight/Transparency、段优化与 `NOBREAK`、共线部分重叠/端到端合并、弧覆盖圆、重复段删除；保留最低 `(draw_order,id)`；一条事务/一步撤销 |
| 609 | `-PAGESETUP` | 完整实现 | Modifies the current page layout settings for the plotting device, paper size, plot scale, and several other settings in the command line. | 裸命令只读报告；typed 形式写入 Authored PLOTSETTINGS（纸张/比例/旋转），未知布局/空纸名/非正尺寸/非正比例在写前按名拒绝；一条事务/一步撤销；同一解析器也接受 `SAVE`/`RENAME`/`DELETE` 三个命名页面设置库首词形式；绘图仪/CTB/STB 属 ADR 全局范围。 |
| 610 | `PAGESETUP` | 完整实现 | Controls the page layout, plotting device, paper size, and other settings for each new layout. | 裸命令只读报告每个布局的入库 `PLOTSETTINGS`；`PAGESETUP <layout> <paper> <width> <height> [<num>:<den>] [0|90|180|270]` 写入 Authored 记录，未知布局/空纸名/非正尺寸/非正比例在写前按名拒绝；一条事务/一步撤销；命名页面设置库 `SAVE`/`RENAME`/`DELETE`（`variables.page_setups`，不升 minor）；Plot 下拉/Add 已真实接线；Page Setup Manager `Import...` 已真实（跨文件仅源 `.ymodel`，路径输入 + 名称勾选 + Redefine/Cancel；无原生文件选择器/进度分包）；绘图仪/CTB/STB 属 ADR 全局范围。 |
| 611 | `-PAN` | 完整实现 | Shifts the view by specifying up to two points to determine a distance and direction. | `PAN` 的命令行拼写：同一相机移动实现，只改视图、不写库/不入撤销（按设计，非缺口） |
| 612 | `PAN` | 已实现 | Shifts the view without changing the viewing direction or magnification. | — |
| 613 | `-PARAMETERS` | 完整实现 | Opens the Parameters Manager palette that includes all dimensional constraint parameters, reference parameters, and user variables in the current drawing. | 完整实现：命令行列/编辑器 `NEW|SET|RENAME|DELETE` 与表达式语法；读形式输出参数表；名字/引用/循环等错误按名拒绝；一条事务/一步撤销。 |
| 614 | `PARAMETERS` | 完整实现 | Opens the Parameters Manager palette that includes all dimensional constraint parameters, reference parameters, and user variables in the current drawing. | 完整实现：chrome-local Parameters Manager 面板：列出用户参数，创建/重命名/删除、值/表达式编辑；一条事务/一步撤销；求解器驱动的二维约束参数未建模。 |
| 615 | `PARAMETERSCLOSE` | 完整实现 | Closes the Parameters Manager palette. | 完整实现：幂等关闭 Parameters Manager 面板；再次关闭仍成功。 |
| 616 | `-PARTIALOAD` | 部分实现 | Loads additional geometry into a partially opened drawing from the command line. | 具名拒绝（`-partiaload.unsupported: no partial layer-index open/load model`）。 |
| 617 | `PARTIALOAD` | 部分实现 | Loads additional geometry into a partially opened drawing. | 具名拒绝（`partiaload.unsupported: no partial layer-index open/load model`）。 |
| 618 | `PARTIALOPEN` | 部分实现 | Loads geometry and named objects from a selected view or layer into a drawing. | 具名拒绝（`partialopen.unsupported: no partial layer-index open/load model`）。 |
| 619 | `PASTEASHYPERLINK` | 部分实现 | Creates a hyperlink to a file, and associates it with a selected object. | 具名拒绝（`pasteashyperlink.unsupported: no hyperlink storage model`）。 |
| 620 | `PASTEBLOCK` | 部分实现 | Pastes objects from the Clipboard into the current drawing as a block. | 应用内剪贴板 → 自动命名块；不是 OS 剪贴板 |
| 621 | `PASTECLIP` | 部分实现 | Pastes objects from the Clipboard into the current drawing. | 应用内剪贴板；不是 OS 剪贴板，不跨应用 |
| 622 | `PASTEORIG` | 部分实现 | Pastes objects from the Clipboard into the current drawing using the original coordinates. | 应用内剪贴板；不是 OS 剪贴板，不跨应用 |
| 623 | `PASTESPEC` | 部分实现 | Pastes objects from the Clipboard into the current drawing and controls the format of the data. | 具名拒绝（`pastespec.unsupported: clipboard special-paste (OLE/format selection) is not modeled; use PASTECLIP or PASTEBLOCK`）。 |
| 624 | `PCEXTRACTCENTERLINE` | 部分实现 | Creates a line through the center axis of a cylindrical segment in a point cloud. | 具名拒绝（`pcextractcenterline.unsupported: no point-cloud extraction model`）。 |
| 625 | `PCEXTRACTCORNER` | 部分实现 | Creates a point object at the intersection of three planar segments in a point cloud. | 具名拒绝（`pcextractcorner.unsupported: no point-cloud extraction model`）。 |
| 626 | `PCEXTRACTEDGE` | 部分实现 | Infers the intersection between two adjacent planar segments, and creates a line along the edge. | 具名拒绝（`pcextractedge.unsupported: no point-cloud extraction model`）。 |
| 627 | `PCEXTRACTSECTION` | 部分实现 | Generates 2D geometry from a section through a point cloud. | 具名拒绝（`pcextractsection.unsupported: no point-cloud extraction model`）。 |
| 628 | `PDFADJUST` | 部分实现 | Adjust the fade, contrast, and monochrome settings of a PDF underlay. | 具名拒绝（`pdfadjust.unsupported: no PDF underlay adjustment model`）。 |
| 629 | `-PDFATTACH` | 部分实现 | Attach a PDF underlay from the command line. | 具名拒绝（`-pdfattach.unsupported: PDF underlays are not implemented`）。 |
| 630 | `PDFATTACH` | 部分实现 | Inserts a PDF file as an underlay into the current drawing. | 具名拒绝（`pdfattach.unsupported: PDF underlays are not implemented`）。 |
| 631 | `PDFCLIP` | 部分实现 | Crops the display of a selected PDF underlay to a specified boundary. | 具名拒绝（`pdfclip.unsupported: no PDF underlay clip model`）。 |
| 632 | `-PDFIMPORT` | 部分实现 | Imports the objects in a PDF file or an attached PDF underlay from the command line. | 具名拒绝（`-pdfimport.unsupported: PDF geometry import is not implemented`）。 |
| 633 | `PDFIMPORT` | 部分实现 | Imports the geometry, fills, raster images, and TrueType text objects from a specified PDF file. | 具名拒绝（`pdfimport.unsupported: PDF geometry import is not implemented`）。 |
| 634 | `PDFLAYERS` | 部分实现 | Controls the display of layers in a PDF underlay. | 具名拒绝（`pdflayers.unsupported: no PDF underlay layer model`）。 |
| 635 | `-PDFSHXTEXT` | 部分实现 | Converts the SHX geometry imported from PDF files into individual multiline text objects from the command line. | 具名拒绝（`-pdfshxtext.unsupported: PDF SHX text conversion is not implemented`）。 |
| 636 | `PDFSHXTEXT` | 部分实现 | Converts the SHX geometry imported from PDF files into individual multiline text objects. | 具名拒绝（`pdfshxtext.unsupported: PDF SHX text conversion is not implemented`）。 |
|  637 | `PEDIT` | 部分实现 | Edits polylines, objects to be joined to polylines, and related objects. | `Close`/`Open`/`Join`/`Fit`/`Spline`/`Decurve`/`Reverse`/`Undo` + LINE/ARC/SPLINE 转换；Edit vertex 子菜单（NEXT/PREVIOUS/INSERT/MOVE/STRAIGHTEN）；**`WIDTH <w>` 真实**：对多选多段线写统一宽度（0=细线）；`EDIT WIDTH <seg> <start> <end>` 只写可表示的单段 `start==end`；一条事务/一步撤销；逐段锥形宽度（DXF 40/41）与 `Ltype gen` 未建模，按名拒绝 |
| 638 | `PERFANALYZER` | 部分实现 | Opens the Performance Analyzer palette from which you can diagnose operations in AutoCAD that seem slow or unresponsive. | chrome 本地选择子：非模态性能面板，只读显示宿主 `cad_status.performance` 与文档/会话计数；缺失指标显示 N/A（不伪造 0），无命令录制/采样。 |
| 639 | `PERFANALYZERCLOSE` | 已实现 | Closes the Performance Analyzer palette. | chrome 本地选择子：关闭性能分析浮窗（幂等成功）。 |
| 640 | `PFACE` | 部分实现 | Creates a 3D polyface mesh, vertex by vertex. | 具名拒绝（`pface.unsupported: no 3DFACE/mesh entity model`）。 |
| 641 | `PLAN` | 部分实现 | Displays an orthographic view of the XY plane of a specified user coordinate system. | `PLAN`/`PLAN CURRENT|UCS`/`PLAN WORLD`；世界朝向保留 2D top/plan，倾斜 UCS 用对齐法向的透视相机并报告 `plan.perspective_fallback`（非正交像素承诺）；不写库 |
| 642 | `PLANESURF` | 部分实现 | Creates a planar surface. | 具名拒绝（`planesurf.unsupported: no planar-surface entity model`）。 |
|  643 | `PLINE` | 已实现 | Creates a 2D polyline, a single object that is composed of line and arc segments. | `Geometry(Polyline)` 接受 bulge 弧段与 Close；**统一宽度**由 `polylineWidth` 工具参数或 `Geometry(Polyline)` 自带 `width` 写入（0=细线），表示层按 ±w/2 实心带宽绘制；逐段 start/end 锥形宽度未建模；交互逐顶点 Undo 未建模 |
| 644 | `-PLOT` | 部分实现 | Plots a drawing to a plotter, printer, or file in the command line. | 具名拒绝（`-plot.unsupported`）：请用 PLOT；本构建只有一条矢量出图路径；命令行拼写。 |
| 645 | `PLOT` | 部分实现 | Plots a drawing to a plotter, printer, or file. | 仅矢量 SVG/PDF；无 CTB/STB、无批量多布局；第九十六轮：Plot Options 只读真值/pending、Printer 只读无 PC3、PDF Options 9 项只读对话框、DWF/DWFx 明确拒绝 |
| 646 | `-PLOTSTAMP` | 部分实现 | Places a plot stamp on a specified corner of each drawing and logs it to a file. | 具名拒绝（`-plotstamp.unsupported`）：本构建无打印戳记模型；命令行拼写。 |
| 647 | `PLOTSTAMP` | 部分实现 | Places a plot stamp with information such as date, time, and scale on a specified corner of each drawing and logs it to a file. | 具名拒绝（`plotstamp.unsupported`）：本构建无打印戳记模型。 |
| 648 | `-PLOTSTYLE` | 部分实现 | Lists all available plotstyles in the current drawing and to set a plotstyle current. | 具名拒绝（`-plotstyle.unsupported`）：打印样式列表的命令行拼写。 |
| 649 | `PLOTSTYLE` | 部分实现 | Controls the named plot styles that are attached to the current layout and can be assigned to objects. | 具名拒绝（`plotstyle.unsupported`）：命名打印样式未实现（无 CTB/STB 表）。 |
| 650 | `PLOTTERMANAGER` | 部分实现 | Displays the Plotter Manager, where you can add or edit a plotter configuration. | 具名拒绝（`plottermanager.unsupported`）：本构建无绘图仪配置模型。 |
| 651 | `PLT2DWG` | 部分实现 | Imports legacy HPGL files into the current drawing, retaining all colors. | 具名拒绝（`plt2dwg.unsupported: HPGL (PLT) import is not implemented`）。 |
| 652 | `PMTOGGLE` | 已实现 | Controls whether the Performance Recorder is turned on or off. | chrome 本地选择子：切换与 HIDEPALETTES/SHOWPALETTES 相同的选项板可见性状态（幂等；关闭打开的选项板） |
| 653 | `PNGOUT` | 部分实现 | Saves selected objects to a file in a Portable Network Graphics format. | 具名拒绝（`pngout.unsupported: raster PNG export is not implemented; use PLOT for vector SVG/PDF`）。 |
| 654 | `POINT` | 已实现 | Creates a point object. | 单点 + **payload 多点 `Multiple`**（n 个 `AcDbPoint`，一条事务/一步撤销）；交互重复捕获（Exact(1)）未接线 |
| 655 | `-POINTCLOUDATTACH` | 部分实现 | Inserts a point cloud file into the current drawing from the Command prompt. | 真实后台附件：`POINTCLOUDATTACH <path> [<x> <y> <z>] [<scale>]`（`-POINTCLOUDATTACH` 同实现）；经宿主 named-file 桥读文件，原生载体后台线程解码（phase `decode`/`finalize`，`cad_status.pointCloudAttachProgress` 投影，终态 done/stale/cancelled/failed 状态行），按活动 UCS `WorkPlane` 的基点/旋转及可选 UCS 局部原点/缩放生成一个 `AcDbPointCloud` 并内嵌内容寻址 `pointcloud` 资源；创建走共享 create 漏斗一条事务/一步撤销。`dom-canvas`/无文件桥按 `unsupported-runtime: pointcloudattach` 拒绝；坏扩展名/无文档/Viewer 在宿主读取前按名拒绝；解码错误保留 `pointcloud.*` 标记。裁剪/样式/颜色映射/管理器/提取未实现（其余 `POINTCLOUD*` 仍具名拒绝）；仅 Linux Rust 契约/后台 worker 测试；真实 GUI/GPU/大文件性能/其它载体运行时 NOT VERIFIED。 |
| 656 | `POINTCLOUDATTACH` | 部分实现 | Inserts a point cloud scan (RCS) or project file (RCP) into the current drawing. | 真实后台附件：`POINTCLOUDATTACH <path> [<x> <y> <z>] [<scale>]`（`-POINTCLOUDATTACH` 同实现）；经宿主 named-file 桥读文件，原生载体后台线程解码（phase `decode`/`finalize`，`cad_status.pointCloudAttachProgress` 投影，终态 done/stale/cancelled/failed 状态行），按活动 UCS `WorkPlane` 的基点/旋转及可选 UCS 局部原点/缩放生成一个 `AcDbPointCloud` 并内嵌内容寻址 `pointcloud` 资源；创建走共享 create 漏斗一条事务/一步撤销。`dom-canvas`/无文件桥按 `unsupported-runtime: pointcloudattach` 拒绝；坏扩展名/无文档/Viewer 在宿主读取前按名拒绝；解码错误保留 `pointcloud.*` 标记。裁剪/样式/颜色映射/管理器/提取未实现（其余 `POINTCLOUD*` 仍具名拒绝）；仅 Linux Rust 契约/后台 worker 测试；真实 GUI/GPU/大文件性能/其它载体运行时 NOT VERIFIED。 |
| 657 | `POINTCLOUDCOLORMAP` | 部分实现 | Displays the Point Cloud Color Map dialog box, used to define settings for Intensity, Elevation, and Classification point cloud stylizations. | 具名拒绝（`pointcloudcolormap.unsupported: no point-cloud attachment/crop/style model`）。 |
| 658 | `POINTCLOUDCROP` | 部分实现 | Crops a selected point cloud to a specified polygonal, rectangular, or circular boundary. | 具名拒绝（`pointcloudcrop.unsupported: no point-cloud attachment/crop/style model`）。 |
| 659 | `POINTCLOUDCROPSTATE` | 部分实现 | Saves, restores, and deletes point cloud crop states. | 具名拒绝（`pointcloudcropstate.unsupported: no point-cloud attachment/crop/style model`）。 |
| 660 | `-POINTCLOUDMANAGER` | 部分实现 | Allows use of automation to control display of regions and scans in point cloud objects. | 具名拒绝（`-pointcloudmanager.unsupported: no point-cloud attachment/crop/style model`）。 |
| 661 | `POINTCLOUDMANAGER` | 部分实现 | Displays the Point Cloud Manager palette, used to control display of point cloud projects, regions, and scans. | 具名拒绝（`pointcloudmanager.unsupported: no point-cloud attachment/crop/style model`）。 |
| 662 | `POINTCLOUDMANAGERCLOSE` | 部分实现 | Closes the Point Cloud Manager. | 具名拒绝（`pointcloudmanagerclose.unsupported: no point-cloud attachment/crop/style model`）。 |
| 663 | `POINTCLOUDSTYLIZE` | 部分实现 | Controls the coloration of point clouds. | 具名拒绝（`pointcloudstylize.unsupported: no point-cloud attachment/crop/style model`）。 |
| 664 | `POINTCLOUDUNCROP` | 部分实现 | Removes all cropped areas from selected point clouds. | 具名拒绝（`pointclouduncrop.unsupported: no point-cloud attachment/crop/style model`）。 |
| 665 | `POINTLIGHT` | 部分实现 | Creates a point light that radiates light in all directions from its location. | 具名拒绝（`pointlight.unsupported: no 3D light model`）。 |
| 666 | `POLYGON` | 已实现 | Creates an equilateral closed polyline. | 默认内接 + 外切多词选择子；`Edge` 法与数字半径无输入通道；边数取会话 `POLYSIDES` |
| 667 | `POLYSOLID` | 部分实现 | Creates 3D solid in the shape of a wall or series of walls. | 具名拒绝（`polysolid.unsupported: 3D solid primitives are not implemented`）。 |
| 668 | `PRESSPULL` | 部分实现 | Dynamically modifies objects by extrusion and offset. | 具名拒绝（`presspull.unsupported: no press/pull model`）。 |
| 669 | `PREVIEW` | 部分实现 | Displays the drawing as it will be plotted. | 具名拒绝（`preview.unsupported`）：本构建无打印预览窗口。 |
| 670 | `PROJECTGEOMETRY` | 部分实现 | Projects points, lines, or curves onto a 3D solid or surface from different directions. | 具名拒绝（`projectgeometry.unsupported: no 3D solid edge/geometry projection model`）。 |
| 671 | `PROPERTIES` | 已实现 | Controls properties of existing objects. | chrome 本地选择子：打开特性面板 |
| 672 | `PROPERTIESCLOSE` | 已实现 | Closes the Properties palette. | chrome 本地选择子：关闭特性面板（面板关闭按钮走同一命令） |
| 673 | `PROPULATE` | 部分实现 | Update, list, or clear Drawing Properties data. | 具名拒绝（`propulate.unsupported`）：本构建无特性传播模型。 |
| 674 | `PSBSCALE` | 完整实现 | Specifies or updates the scale of block objects relative to paper space. | 同一 paper/model 因子作用于块参照与 **`MULTILEADER`/`TABLE` 文本**（标注文字高 + 宽度边界 + 样式快照高度，使蒙版/非蒙版读法不分歧；根/引线/箭头/平面与列宽/行高/合并/边框不动）；独立 `TEXT` 按 `psbscale.not_block` 拒绝；一条事务/一步撤销 |
| 675 | `-PSETUPIN` | 部分实现 | Imports a user-defined page setup into a new drawing layout using the command line. | `PSETUPIN` 的命令行拼写，共用同一解析器：保留同一图纸布局复制，并同样支持跨文件 `LIST <path>` / `FROM <path> <name>... [REDEFINE]`（源仅 `.ymodel`、无原生文件选择器） |
| 676 | `PSETUPIN` | 部分实现 | Imports a user-defined page setup into a new drawing layout. | 保留同一图纸布局复制；跨文件导入仅源 `.ymodel`：`LIST <path>` 只读源命名库、`FROM <path> <name>... [REDEFINE]` 原子导入（`*` 选全部、同名冲突需 REDEFINE），只改头部 `variables.page_setups`、不升 minor；缺：仅 `.ymodel`、无原生文件选择器、无进度分包/增量解码。 |
| 677 | `PSOUT` | 部分实现 | Creates a PostScript file from DWG file. | 具名拒绝（`psout.unsupported: PostScript output is not implemented; use PLOT for SVG/PDF`）。 |
| 678 | `PSPACE` | 完整实现 | In a layout, switches from model space in a layout viewport to paper space. | 复用同一 `switch_space_command` 路径，不写库/不升修订/不入历史、不动 `CVPORT` 标记；无图纸布局 `pspace.no_layout`；**已在图纸空间时是 `pspace.noop`**（保留活动布局与相机，位级不变） |
| 679 | `PSTSCALE` | 完整实现 | Specifies or updates the scale of text objects relative to paper space. | 同一因子作用于 `TEXT`/`MTEXT`（高度 + MTEXT wrap 宽度）与 **`MULTILEADER`/`TABLE` 文本**（含样式快照高度）；块参照按 `pstscale.not_text` 拒绝；退化存储长度 `*.degenerate`、非法结果 `*.invalid_result`；一条事务/一步撤销 |
| 680 | `PTYPE` | 已实现 | Specifies the display style and size of point objects. | `PTYPE <code> [size]` 委托既有 `PDMODE`/`PDSIZE` 头部写入（两次 header 写、无 header undo 补丁）；bare 为只读报告 |
| 681 | `-PUBLISH` | 部分实现 | Publishes drawings to DWF, DWFx, and PDF files, or to printers or plotters using the command line. | 具名拒绝（`-publish.unsupported`）：本构建无批量发布模型；命令行拼写。 |
| 682 | `PUBLISH` | 部分实现 | Publishes drawings to DWF, DWFx, and PDF files, or to printers or plotters. | **PDF/DSD 子集（R62）**：`PUBLISH PDF <path.pdf> [layout...]` 与 `PUBLISH DSD <path.dsd> PDF <path.pdf>` 生成一个多页 PDF（每页按布局 PLOTSETTINGS；Model 排除、空布局跳过；DSD 仅当前 `.dwg` 且 Setup 为空），经宿主 named-file 写盘，只读/Viewer-legal，≤64 页同步上限（`publish.page_budget`）；裸 `PUBLISH` 宿主为只读报告 `publish.needs_payload`。仍缺 DWF/DWFx/BP3/多文档/图纸集/后台/日志/绘图仪与进度/取消。 |
| 683 | `-PURGE` | 完整实现 | Removes unused named objects, such as block definitions and layers, from the current drawing using the command line. | `PURGE` 的命令行拼写：别名规范化到同一 `CommandId::Purge` 与同一处理器（裸命令/`Layer`/`Block`/`Style`/`Linetype`），无别名独有缺口 |
| 684 | `PURGE` | 完整实现 | Removes unused items, such as block definitions and layers, from the drawing. | 图层 + 块 + 文字样式 + 线型；各表在用引用按名拒绝；块/样式/线型一条事务/一步撤销 | 图层删除不记历史（刻意保留的既有行为） |
| 685 | `PURGEAECDATA` | 部分实现 | Removes the invisible AEC data (AutoCAD Architecture and AutoCAD Civil 3D custom objects) in the drawing at the Command prompt. | 只读能力报告：本构建不导入/建模 AEC 对象，无 AEC 数据可清理（`purgeaecdata.no_aec_model`）；不写库。 |
| 686 | `PUSHTODOCSCLOSE` | 部分实现 | Closes the Push to Autodesk Docs palette. | 具名拒绝（`pushtodocsclose.unsupported: no Autodesk Docs connector model`）。 |
| 687 | `PUSHTODOCSOPEN` | 部分实现 | Opens the Push to Autodesk Docs palette where you can select AutoCAD layouts to upload as PDFs to Autodesk Docs. | 具名拒绝（`pushtodocsopen.unsupported: no Autodesk Docs connector model`）。 |
| 688 | `PYRAMID` | 完整实现 | Creates a 3D solid pyramid. | 显式三点与 typed 正则 n 边形底（`PYRAMID [INSCRIBED\|CIRCUMSCRIBED] <sides> <cx> <cy> <radius> <height> [<top_radius>]`，复用 `POLYGON` 顶点数学）→ 同一 `AcDb3dSolid`；`ELEV` 定底面 z；`top_radius` 截断经 `PyramidNgonFrustum` 走出同一 authored 平面 B-rep（两环同一构造，侧面梯形），`0`=顶点、等于底半径 `pyramid.equal_radii`、越界/负/非有限 `pyramid.top_radius`；一条事务/一步撤销。`Edge`/已有多边形作底是交互提示（ADR 全局范围）；布尔是其它命令。 |
| 689 | `QCCLOSE` | 已实现 | Closes the QuickCalc calculator. | 关闭 QUICKCALC 浮窗（幂等成功） |
| 690 | `QDIM` | 已实现 | Creates a series of dimensions quickly from selected objects. | `Continuous`/`Staggered`/`Baseline`/`Ordinate`/`Radius`/`Diameter` + `Datum Point`/`Edit`/`Settings`；Staggered 步长 = `DIMDLI`（声明）；Ordinate 基准默认 `(0,0,0)`；不支持项逐条 `qdim.skipped`；一条事务/一步撤销；角度不是 QDIM 模式 |
| 691 | `QLATTACH` | 部分实现 | Attaches a leader line to an mtext, tolerance, or block reference object. | 具名拒绝（`qlattach.unsupported`）：无 QLEADER 注释附着模型。 |
| 692 | `QLATTACHSET` | 部分实现 | Globally attaches leader lines to mtext, tolerance, or block reference objects. | 具名拒绝（`qlattachset.unsupported`）：无 QLEADER 注释附着模型。 |
| 693 | `QLDETACHSET` | 部分实现 | Detaches a leader line from an mtext, tolerance, or block reference object. | 具名拒绝（`qldetchset.unsupported`）：无 QLEADER 注释附着模型。 |
| 694 | `QLEADER` | 部分实现 | Creates a leader and leader annotation. | 与 LEADER 同一实现：`CONTENT MTEXT\|BLOCK <name>\|TOLERANCE`、`ARROW ON\|OFF`（逐线覆盖位 16，DXF 往返）、`MAXPOINTS`（`2` 合法；`> 2` 按 `mleader.option_max_points`、`< 2` 按 `qleader.invalid_max_points` 拒绝且不写）；一条事务/一步撤销。仍缺：注释 `Copy an object` 与设置对话框/箭头块选择/引线类型提示/注释比例（全局范围）。 |
| 695 | `QNEW` | 部分实现 | Starts a new drawing from a specified drawing template file. | 具名拒绝（`qnew.single_document`）：本构建只有一个文档；请用 NEW。 |
| 696 | `QQUIT` | 部分实现 | Closes all open drawings and exit. | 具名拒绝（`qquit.unsupported`）：应用退出由宿主负责。 |
| 697 | `QSAVE` | 部分实现 | Saves the current drawing using the specified default file format. | SAVE 别名：保存为原生 `.ymodel`（无损、可再次打开）；导出其它格式用 `EXPORT` |
| 698 | `QSELECT` | 部分实现 | Creates a selection set based on filtering criteria. | `Equals`/`Not Equal`/`>`/`<`/`>=`/`<=`/通配符/`Select All`；整图（当前空间）或当前选择；`Include`/`Exclude`/`Append`；嵌套块不参与；只读；**分类/自定义对象特性未建模**，属性集为基础子集 |
| 699 | `QTEXT` | 完整实现 | Controls the display and plotting of text and attribute objects. | `QTEXT ON` 把字形片段替换为 bbox 闭合矩形（`apply_qtext`）；无 extent 时报 `qtext.extent_unknown` 并保留原绘制；显示与出图同一上下文 |
| 700 | `QUICKCALC` | 已实现 | Opens the QuickCalc calculator. | chrome 非模态可拖动浮窗计算器：四则 + 括号/小数/正负号/清除/退格/M+/MR/MC/复制/键盘输入/Esc；科学模式含三角/反三角/对数/开方/幂/平方/倒数/π/e 与 DEG/RAD；无伪工程键，域错误不编造数值 |
| 701 | `QUICKCUI` | 部分实现 | Displays the Customize User Interface Editor in a collapsed state. | 具名拒绝（`quickcui.unsupported: no CUI (menu-customization) model`）。 |
| 702 | `QUICKPROPERTIES` | 部分实现 | Displays quick property data for selected objects. | chrome 本地选择子：打开现有特性面板；紧凑布局像 PROPERTIES 一样拒绝。 |
| 703 | `QUIT` | 部分实现 | Exits the program. | 具名拒绝（`quit.unsupported`）：应用退出由宿主负责。 |
| 704 | `QVDRAWING` | 已实现 | Displays open drawings and layouts in a drawing using preview images. | chrome 面板：Quick View Drawings，列出打开的图形（单文档）与预览卡；点击聚焦，Esc 关闭 |
| 705 | `QVDRAWINGCLOSE` | 已实现 | Closes preview images of open drawings and their layouts. | chrome 本地选择子：关闭 Quick View Drawings（幂等成功） |
| 706 | `QVLAYOUT` | 已实现 | Displays preview images of model space and layouts for the current drawing. | chrome 面板：列出真实布局，点击派发 `SPACE #<id>`/`MODEL` 并关闭 |
| 707 | `QVLAYOUTCLOSE` | 已实现 | Closes preview images of model space and layouts in the current drawing | chrome 本地选择子：关闭 Quick View Layouts（幂等成功） |
| 708 | `RAY` | 部分实现 | Creates a linear object that starts at a point and continues to infinity. | 两点创建，但落库为裁剪到模型包围盒的有限线段 |
| 709 | `RECOVER` | 部分实现 | Repairs and then opens a damaged drawing file. | 只读：对当前文档逐实体跑 `validate_entity`（`recover.summary`/`recover.invalid_entity`）；文件级 DWG 修复/重新打开由宿主负责（`recover.file_level_not_modeled`）；不写库/不升修订/不入历史。 |
| 710 | `RECOVERALL` | 部分实现 | Repairs a damaged drawing file along with all attached xrefs. | 只读：同一完整性扫描 + `recoverall.single_document`（本构建单文档，无多文档/外部参照批处理）；不写库。 |
| 711 | `RECTANG` | 已实现 | Creates a rectangular polyline. | 两角→闭合四顶点 LWPOLYLINE；`payload_length` 守卫；`Fillet`/`Chamfer`/`Rotation`/`Area` 无输入通道（payload 仅两角），矩形可由 `PLINE` 表达 |
| 712 | `REDEFINE` | 已实现 | Restores AutoCAD internal commands overridden by UNDEFINE. | `REDEFINE <name>` 重新启用被 `UNDEFINE` 禁用的内建命令；未知/从未定义按名拒绝；essential 命令双向拒绝；会话状态不写图 |
| 713 | `REDIR` | 部分实现 | Redefines hard-coded paths in xrefs, images, shapes, styles, and rtext. | 具名拒绝（`redir.unsupported: no xref/image path-redirection model`）。 |
| 714 | `REDIRMODE` | 部分实现 | Sets options for the REDIR Express Tool by specifying which object types are included. | 具名拒绝（`redirmode.unsupported: no xref/image path-redirection model`）。 |
| 715 | `REDO` | 已实现 | Reverses the effects of previous UNDO or U command. | — |
| 716 | `REDRAW` | 部分实现 | Refreshes the display in the current viewport. | 当前视口刷新（session generation）；不改相机、不写库、不进 `ZOOM PREVIOUS` |
| 717 | `REDRAWALL` | 部分实现 | Refreshes the display in all viewports. | 所有视口刷新；同 REDRAW 的只读边界 |
|  718 | `REFCLOSE` | 完整实现 | Saves back or discards changes made during in-place editing of a reference, either an xref or a block definition. | 真实：`REFCLOSE SAVE|DISCARD`（裸命令 `refclose.needs_option`，交互式 Save/Discard 提示属全局范围）；SAVE 逆变换写回成员几何、图层、绘图次序与变更的渲染属性，新增宿主对象移入块、移出成员删除并从动态可见性描述符剪除其 id，克隆全部删除，一条事务/一步撤销；DISCARD 只删除克隆且块定义不变；无活动会话 `refedit.no_session`。外部参照编辑子系统未建模属构建级范围。 |
|  719 | `-REFEDIT` | 完整实现 | Edits an xref or a block definition directly within the current drawing. | 真实：`REFEDIT`/`-REFEDIT` 仅接受一个直接可寻址的相似变换（均匀缩放 > 0 + 旋转 + 平移、非镜像）模型空间 INSERT，把可见块成员按 INSERT 变换克隆到模型空间（一条事务），源 INSERT 走会话隐藏；`REFSET ADD|REMOVE`（裸 = ADD）只改会话工作集；`REFCLOSE SAVE` 逆变换写回成员几何、**图层**（取克隆）与**绘图次序**（按克隆相对序在既有成员槽位上置换，未编辑成员不动）以及变更的渲染属性，新增宿主对象移入块、移出成员删除并把其 id 从动态可见性描述符剪除，一条事务/一步撤销；`DISCARD` 删除克隆、块定义不变。嵌套 INSERT 成员按引用保留（提取合成放置、写回合成逆变换），嵌套实例选择按 `refedit.nested` 拒绝；隐藏的动态可见性成员不提取、不改写且描述符保留。全局范围：参照淡显/锁定显示概念、交互拾取提示/对话框、外部参照编辑子系统（本构建无 xref 编辑会话）、会话状态不可撤销（撤销删光克隆会清理会话）；QSAVE 应用层拒绝（`refedit.save_blocked`）。 |
|  720 | `REFEDIT` | 完整实现 | Edits an xref or a block definition directly within the current drawing. | 真实：`REFEDIT`/`-REFEDIT` 仅接受一个直接可寻址的相似变换（均匀缩放 > 0 + 旋转 + 平移、非镜像）模型空间 INSERT，把可见块成员按 INSERT 变换克隆到模型空间（一条事务），源 INSERT 走会话隐藏；`REFSET ADD|REMOVE`（裸 = ADD）只改会话工作集；`REFCLOSE SAVE` 逆变换写回成员几何、**图层**（取克隆）与**绘图次序**（按克隆相对序在既有成员槽位上置换，未编辑成员不动）以及变更的渲染属性，新增宿主对象移入块、移出成员删除并把其 id 从动态可见性描述符剪除，一条事务/一步撤销；`DISCARD` 删除克隆、块定义不变。嵌套 INSERT 成员按引用保留（提取合成放置、写回合成逆变换），嵌套实例选择按 `refedit.nested` 拒绝；隐藏的动态可见性成员不提取、不改写且描述符保留。全局范围：参照淡显/锁定显示概念、交互拾取提示/对话框、外部参照编辑子系统（本构建无 xref 编辑会话）、会话状态不可撤销（撤销删光克隆会清理会话）；QSAVE 应用层拒绝（`refedit.save_blocked`）。 |
|  721 | `REFSET` | 完整实现 | Adds or removes objects from a working set during in-place editing of a reference, either an xref or a block definition. | 真实：`REFSET ADD|REMOVE`（裸命令=ADD；无活动会话 `refedit.no_session`、空选择 `refedit.selection_empty`、嵌套实例 `refedit.nested`、自引用实例 `refedit.selection`）把当前选择加入/移出 in-place 块编辑工作集；会话状态，不写图/不升修订/不入历史；ADD 在 SAVE 时把宿主对象（同 id）**移入**块，REMOVE 在 SAVE 时删除原成员而模型空间副本保留；重复 ADD/REMOVE 是对应计数为 0 的空操作。交互拾取提示属全局范围。 |
| 722 | `REGEN` | 部分实现 | Regenerates the drawing from within the current viewport. | 推进当前视口 regeneration stamp，重建派生显示缓存；不写库 |
| 723 | `REGEN3` | 部分实现 | Regenerates the views in a drawing to repair anomalies in the display of 3D solids and surfaces. | `REGEN` 的别名（同一 `CommandId`/路径），无第二套实现；不修复 3D 实体显示异常 |
| 724 | `REGENALL` | 部分实现 | Regenerates the entire drawing and refreshes all viewports. | 所有视口 regeneration；不写库 |
| 725 | `REGENAUTO` | 部分实现 | Obsolete. Controls automatic regeneration of a drawing. | 会话令牌 `regenauto`；本构建无自动重生成开关，需显式 REGEN。 |
| 726 | `REGION` | 部分实现 | Converts objects that enclose an area into a 2D region object. | 具名拒绝（`region.unsupported`）：无面域几何模型。 |
| 727 | `REINIT` | 部分实现 | Reinitializes the digitizer, digitizer input/output port, and program parameters file. | 具名拒绝（`reinit.unsupported`）：本构建无设备/数字化仪初始化模型。 |
| 728 | `-RENAME` | 完整实现 | Changes the names assigned to named objects from the Command prompt. | `RENAME` 的命令行拼写，同一实现：六种 kind 真实重命名，含 `LINETYPE` 与其引用级联，一条表补丁/一步撤销。 |
| 729 | `RENAME` | 完整实现 | Changes the names assigned to items such as layers and dimension styles. | `RENAME <kind> <old> <new>`：`LAYER`/`STYLE`/`DIMSTYLE`/`MLEADERSTYLE`/`BLOCK`/`LINETYPE` 真实写；一条表补丁/一步撤销；`LINETYPE` 改名与引用级联在同一 `cad-db` 校验写入内完成（一次 revision、一次 `ChangeSet`），撤销/重做对称。 |
| 730 | `-RENDER` | 部分实现 | Creates a photorealistic or realistically shaded image of a 3D solid or surface model from the Command prompt. | 具名拒绝（`-render.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| 731 | `RENDER` | 部分实现 | Creates a photorealistic or realistically shaded image of a 3D solid or surface model. | 具名拒绝（`render.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| 732 | `RENDERCROP` | 部分实现 | Renders a specified rectangular area, called a crop window, within a viewport. | 具名拒绝（`rendercrop.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| 733 | `RENDERENVIRONMENT` | 部分实现 | Controls the settings related to the rendering environment. | 具名拒绝（`renderenvironment.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| 734 | `RENDERENVIRONMENTCLOSE` | 部分实现 | Closes the Render Environment & Exposure palette. | 具名拒绝（`renderenvironmentclose.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| 735 | `RENDEREXPOSURE` | 部分实现 | Controls the settings related to the rendering environment. | 具名拒绝（`renderexposure.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| 736 | `RENDEREXPOSURECLOSE` | 部分实现 | Closes the Render Environment & Exposure palette. | 具名拒绝（`renderexposureclose.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| 737 | `RENDERONLINE` | 部分实现 | Uses the Autodesk online resources to create an image of a 3D solid or surface model. | 具名拒绝（`renderonline.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| 738 | `RENDERPRESETS` | 部分实现 | Specifies render presets, reusable rendering parameters, for rendering an image. | 具名拒绝（`renderpresets.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| 739 | `RENDERPRESETSCLOSE` | 部分实现 | Closes the Render Presets Manager palette. | 具名拒绝（`renderpresetsclose.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| 740 | `RENDERWIN` | 部分实现 | Obsolete. Displays the Render window without starting a rendering operation. | 具名拒绝（`renderwin.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| 741 | `RENDERWINDOW` | 部分实现 | Displays the Render window without starting a rendering operation. | 具名拒绝（`renderwindow.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| 742 | `RENDERWINDOWCLOSE` | 部分实现 | Closes the Render window. | 具名拒绝（`renderwindowclose.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| 743 | `REPURLS` | 部分实现 | Finds and replaces a specified text string in a URL used in hyperlinks that are attached to all selected objects. | 具名拒绝（`repurls.unsupported: no hyperlink storage model`）。 |
| 744 | `RESETBLOCK` | 部分实现 | Resets one or more dynamic block references to the default values of the block definition. | 具名拒绝（`resetblock.unsupported`）：本构建无动态块参数重置 API。 |
| 745 | `RESUME` | 部分实现 | Continues an interrupted script. | 具名拒绝（`resume.unsupported: no script-file engine`）。 |
| 746 | `REVCLOUD` | 部分实现 | Creates or modifies a revision cloud. | `Object`/`Rectangular`/`Polygonal`/`Freehand`/`Arc Length`/`Style`/`Modify`；弧长按 payload → 会话 `REVCLOUDPROPERTIES` token → 5% 替代顺序；`Calligraphy` 未建模 |
| 747 | `REVCLOUDPROPERTIES` | 已实现 | Controls the approximate chord length for the arcs in a selected revision cloud. | `REVCLOUDPROPERTIES <arc-length>`（有限 > 0）写会话 token，`REVCLOUD` 真实消费并改变弧长；bare 为只读报告 |
| 748 | `REVERSE` | 部分实现 | Reverses the vertices of selected lines, polylines, splines, and helixes, which is useful for linetypes with included text, or wide polylines with differing beginning and ending widths. | 仅 LINE/LWPOLYLINE/SPLINE，当前选择为全部输入；无交互拾取提示，无螺旋/3D 变体 |
| 749 | `REVERT` | 部分实现 | Closes and then reopens the current drawing. | 具名拒绝（`revert.unsupported`）：本构建无重新打开源文件的路径。 |
| 750 | `REVOLVE` | 部分实现 | Creates a 3D solid or surface by sweeping an object around an axis. | 具名拒绝（`revolve.unsupported: 3D revolution is not implemented`）。 |
| 751 | `REVSURF` | 部分实现 | Creates a mesh by revolving a profile about an axis. | 具名拒绝（`revsurf.unsupported: no 3D surface (NURBS) model`）。 |
| 752 | `RIBBON` | 已实现 | Displays the ribbon. | chrome 本地选择子：显示功能区（set，不 toggle）；不进入 `cad_command` |
| 753 | `RIBBONCLOSE` | 已实现 | Hides the ribbon. | chrome 本地选择子：隐藏功能区 |
| 754 | `ROTATE` | 已实现 | Rotates objects around a base point. | — |
| 755 | `ROTATE3D` | 部分实现 | Moves objects about a 3D axis. | `ROTATE3D X\|Y\|Z <deg>` 绕经过原点的世界轴旋转当前选择，一次事务/一步撤销；无交互轴/基点拾取。 |
| 756 | `RPREF` | 部分实现 | Displays the Render Presets Manager palette used to configure rendering settings. | 具名拒绝（`rpref.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| 757 | `RPREFCLOSE` | 部分实现 | Closes the Render Settings Manager palette. | 具名拒绝（`rprefclose.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| 758 | `RSCRIPT` | 部分实现 | Repeats a script file. | 具名拒绝（`rscript.unsupported: no script-file engine`）。 |
| 759 | `RTEDIT` | 部分实现 | Edits existing remote text (rtext) objects. | 具名拒绝（`rtedit.unsupported`）：远程文字未实现（无 RTEXT 模型）。 |
| 760 | `RTEXT` | 部分实现 | Creates remote text (rtext) objects. | 具名拒绝（`rtext.unsupported`）：远程文字未实现（无 RTEXT 模型）。 |
| 761 | `RTUCS` | 部分实现 | Rotates the UCS dynamically with your pointing device. | 具名拒绝（`rtucs.unsupported: no dynamic UCS model`）。 |
| 762 | `RULESURF` | 部分实现 | Creates a mesh that represents the surface between two lines or curves. | 具名拒绝（`rulesurf.unsupported: no 3D surface (NURBS) model`）。 |
| 763 | `SAVE` | 部分实现 | Saves the current drawing under a different file name or location without changing which drawing file is the current one. | 保存为原生 `.ymodel`；不回写源格式 |
| 764 | `SAVEALL` | 部分实现 | Save all open drawings. | 具名拒绝（`saveall.single_document`）：本构建只有一个文档；请用 SAVE。 |
| 765 | `SAVEAS` | 部分实现 | Saves a copy of the current drawing under a new file name or location. | SAVE 别名：保存为原生 `.ymodel`（无损、可再次打开）；导出其它格式用 `EXPORT` |
| 766 | `SAVEIMG` | 部分实现 | Saves a rendered image to a file. | 具名拒绝（`saveimg.unsupported: raster image export is host-owned; this command layer has no file handle (use PLOT PNG)`）。 |
| 767 | `SAVETOWEBMOBILE` | 部分实现 | Saves a copy of the current drawing to your Autodesk Account. | 具名拒绝（`savetowebmobile.unsupported: no Autodesk Account (web/mobile) file-exchange model`）。 |
| 768 | `SCALE` | 已实现 | Enlarges or reduces selected objects, keeping the proportions of the object the same after scaling. | — |
| 769 | `-SCALELISTEDIT` | 完整实现 | Controls the list of scales available for layout viewports, page layouts, and plotting. | `SCALELISTEDIT` 的命令行拼写：同一解析器与同一处理器（读写同一 `ACAD_SCALELIST` 表，旧 `write_unsupported` 已移除） |
| 770 | `SCALELISTEDIT` | 完整实现 | Controls the list of scales available for layout viewports, page layouts, and plotting. | 真实 `ACAD_SCALELIST` 表：只读报告（行、活动 `CANNOSCALE`、首个图纸布局页面）+ `ADD`/`RENAME`/`DELETE` 写（各一条记录/一次修订，Viewer 拒绝写）；`RENAME` 级联 `CANNOSCALE` 与每个注释性覆盖；`DELETE` 按名字引用拒绝（`scalelistedit.in_use` 同时报两处计数，并明说视口/打印比例是变换而非名字引用）；导出回写 `ACAD_SCALELIST`（往返测试）；无撤销步（`scalelistedit.no_history`） |
| 771 | `SCALETEXT` | 已实现 | Enlarges or reduces selected text objects without changing their locations. | — |
| 772 | `SCRIPT` | 部分实现 | Executes a sequence of commands from a script file. | 具名拒绝（`script.unsupported: no script-file runner`）。 |
| 773 | `SCRIPTCALL` | 部分实现 | Executes a sequence of commands and nested scripts from a script file. | 具名拒绝（`scriptcall.unsupported: no script-file engine`）。 |
| 774 | `SECTION` | 部分实现 | Uses the intersection of a plane with 3D solids, surfaces, or meshes to create a 2D region object. | 具名拒绝（`section.unsupported: no 3D section-plane model`）。 |
| 775 | `SECTIONPLANE` | 部分实现 | Creates a section object that acts as a cutting plane through 3D objects, and point clouds. | 一个文档级平面；`ON|OFF|TOGGLE|CLEAR|LIST|SET` 写 `tables/sections.json`（minor 32），模型空间真实裁剪网格/线/弧，简单闭合切面有 cap（带孔/非流形只画切边），图片几何裁剪并插值 UV，wipeout mask 不裁剪。 |
| 776 | `SECTIONPLANEJOG` | 部分实现 | Adds a jogged segment to a section object. | 具名拒绝（`sectionplanejog.unsupported: no 3D section-plane model`）。 |
| 777 | `SECTIONPLANESETTINGS` | 部分实现 | Sets display options for a selected section plane. | 具名拒绝（`sectionplanesettings.unsupported: no 3D section-plane model`）。 |
| 778 | `SECTIONPLANETOBLOCK` | 部分实现 | Saves selected section planes as 2D or 3D blocks. | 具名拒绝（`sectionplanetoblock.unsupported: no 3D section-plane model`）。 |
| 779 | `SECTIONSPINNERS` | 部分实现 | Displays the dialog box to set the increment value for the Section Object Offset and Slice Thickness controls in the Section Plane ribbon contextual tab. | 具名拒绝（`sectionspinners.unsupported: no 3D section-plane model`）。 |
| 780 | `SECURITYOPTIONS` | 部分实现 | Controls the security restrictions for running executable files in the product. | 具名拒绝（`securityoptions.unsupported: no security/executable-trust settings model`）。 |
| 781 | `SELECT` | 部分实现 | Places selected objects in the Previous selection set. | 以选择载荷设置会话选择；不是 AutoCAD 的交互式 SELECT |
| 782 | `SELECTCOUNT` | 完整实现 | Finds all objects within the current count that match the properties of the selected objects, and then adds them to the selection set. | 模型空间计数；图纸布局按 `selectcount.model_space_only` 具名拒绝，选择/revision/撤销均不变 |
| 783 | `SELECTSIMILAR` | 已实现 | Finds all objects within the current drawing that match the properties of selected objects, and then adds them to the selection set. | 对象类型强制；默认**图层+类型**；Color/Linetype/Lineweight/Name/Object style 独立开关；透明**不**参与；`Name` 按**根块参照名**匹配展开成员；模型/图纸空间各自匹配；只读 |
| 784 | `SETBYLAYER` | 已实现 | Changes the property overrides of selected objects to ByLayer. | 颜色/线型/线宽/透明度复位随层；Include blocks 递归块成员；锁定图层拒绝；材质/命名打印样式属未建模的全局范围（AutoCAD 的 SETBYLAYER 本就不含文字/标注/填充样式） |
| 785 | `SETVAR` | 完整实现 | Lists or changes the values of system variables. | 读/写闭集扩到 **13 个**：`PDMODE/PDSIZE/SNAPUNIT/LTSCALE/GRID/SNAP/ORTHO/TEXTSIZE/WIPEOUTFRAME/CVPORT/INSBASE/LIMMIN/LIMMAX`；写全部复用各自命令（`CVPORT` 纯会话、不写库），另有三个只写主机外观设置；未知名 `setvar.unknown_variable`，**已建模但无值** `setvar.not_stored`（不编造默认值） |
| 786 | `-SHADEMODE` | 部分实现 | Provides simple shading for 3D solids and surfaces. | 具名拒绝（`-shademode.unsupported: no 3D shaded display mode; VSCURRENT owns the 2D display token`）。 |
| 787 | `SHADEMODE` | 部分实现 | Controls the display of 3D objects. | 具名拒绝（`shademode.unsupported: no 3D shaded display mode; VSCURRENT owns the 2D display token`）。 |
| 788 | `SHAPE` | 已实现 | Inserts a shape from a shape file (SHX file) that has been loaded using LOAD. | 真实 `SemanticGeometry::Shape` 字形：`SHAPE <name-or-code> <x> <y> [size] [rotation_deg]`，字体取显式 key 或 `Standard` 样式，缺省 size/rotation 取会话值；一条事务/一步撤销；按 name 建行但本构建 SHX 仅保留编号，表示层保持既有 `Partial` |
| 789 | `SHARE` | 部分实现 | Share a link to a copy of the current drawing to view or edit in AutoCAD on the web (web.autocad.com) or AutoCAD on mobile. The drawing copy includes all external references and images. | 具名拒绝（`share.unsupported: no Autodesk cloud sharing/view model`）。 |
| 790 | `SHAREDVIEWS` | 部分实现 | Opens the Shared Views palette. | 具名拒绝（`sharedviews.unsupported: no Autodesk cloud sharing/view model`）。 |
| 791 | `SHAREDVIEWSCLOSE` | 部分实现 | Closes the Shared Views palette. | 具名拒绝（`sharedviewsclose.unsupported: no Autodesk cloud sharing/view model`）。 |
| 792 | `-SHAREVIEW` | 部分实现 | Publishes a representation of the current space or the entire drawing for online viewing and sharing. | 具名拒绝（`-shareview.unsupported: no Autodesk cloud sharing/view model`）。 |
| 793 | `SHAREVIEW` | 部分实现 | Publishes a representation of the current space or the entire drawing for online viewing and sharing. | 具名拒绝（`shareview.unsupported: no Autodesk cloud sharing/view model`）。 |
| 794 | `SHEETSET` | 部分实现 | Opens the Sheet Set Manager. | 具名拒绝（`sheetset.unsupported: no sheet-set (DST) model`）。 |
| 795 | `SHEETSETHIDE` | 部分实现 | Closes the Sheet Set Manager. | 具名拒绝（`sheetsethide.unsupported: no sheet-set (DST) model`）。 |
| 796 | `SHELL` | 部分实现 | Accesses operating system commands. | 具名拒绝（`shell.unsupported: the host owns process spawning; this command layer has no OS shell`）。 |
| 797 | `SHOWPALETTES` | 已实现 | Restores the display of hidden palettes, the ribbon, and the drawing tabs. | chrome 本地选择子：恢复功能区+选项板+文件标签 |
| 798 | `SHOWRENDERGALLERY` | 部分实现 | Displays the images that were rendered and stored in your Autodesk account. | 具名拒绝（`showrendergallery.unsupported: no render engine; only the 2D viewport renderer exists`）。 |
| 799 | `SHOWURLS` | 部分实现 | Displays all attached URLs contained in a drawing, and allows them to edited. | 只读：本数据库不保留超链接/URL 数据（`showurls.not_retained`），不虚构 URL 行、不写库。 |
| 800 | `SHP2BLK` | 已实现 | Converts all instances of a selected shape object with an equivalent block. | 选中 SHAPE → 按 `(font, code)` 建块（字形轮廓多段线）+ 每个源位置一个 INSERT（`T·R·S`），删除源，一条事务；需要宿主安装字体引擎，否则 `shp2blk.font_unavailable` |
| 801 | `SIGVALIDATE` | 部分实现 | Displays information about the digital signature attached to a drawing file. | 具名拒绝（`sigvalidate.unsupported`）：无数字签名模型。 |
| 802 | `SKETCH` | 部分实现 | Creates a series of freehand line segments. | 仅 `CommandPayload::Points`：一条活动层开放 LWPOLYLINE；两点以上且有限；一条事务/一步撤销；交互式定时采样 NOT IMPLEMENTED |
| 803 | `SLICE` | 部分实现 | Creates new 3D solids and surfaces by slicing, or dividing, existing objects. | 选中恰一个精确闭合实体，按 3 个平面点切分：半空间大盒 + 精确布尔求两侧正体积两块；两半新 id、属性沿用源实体并替换源实体，一条事务/一步撤销/redo；平面相交/相切/退化、非实体/非闭合/无精确 B-Rep/无 modeler/忙均具名拒绝零写入；仅 3 点平面，无 Faces/Surface 等选项。证据仅 Linux 契约，GPU/像素/非 Linux **NOT VERIFIED**。 |
| 804 | `SNAP` | 已实现 | Restricts cursor movement to specified intervals. | — |
| 805 | `SOLDRAW` | 部分实现 | Generates profiles and sections in layout viewports created with SOLVIEW. | 具名拒绝（`soldraw.unsupported: no 3D solid-to-2D drawing view model`）。 |
| 806 | `SOLID` | 完整实现 | Creates solid-filled triangles and quadrilaterals. | 3-4 个 `x,y` 点 → 两三角 `Mesh`（`AcDbSolid`），一条事务/一步撤销；导出写**真类记录**：`SOLID`→`0/SOLID`、`TRACE`→`0/TRACE`（均 `100/AcDbTrace`，10/11/12/13 边界序、三角重复 13），类溯源由导入器 `Solid::is_trace` 给出并有导入→导出→再导入（DXF/DWG 双路径）往返测试 | 5+ 点/逐点颜色/不在 `+Z` 共面/异三角化 → 保留 polyface 并在 `export.converted.mesh` 里注明类；无厚度/挤出 |
| 807 | `SOLIDEDIT` | 部分实现 | Edits faces and edges of 3D solid objects. | 具名拒绝（`solidedit.unsupported: no 3D solid-history/brep model`）。 |
| 808 | `SOLPROF` | 部分实现 | Creates 2D profile images of 3D solids for display in a layout viewport. | 具名拒绝（`solprof.unsupported: no 3D solid-to-2D drawing view model`）。 |
| 809 | `SOLVIEW` | 部分实现 | Creates orthographic views, layers, and layout viewports automatically for 3D solids. | 具名拒绝（`solview.unsupported: no 3D solid-to-2D drawing view model`）。 |
| 810 | `SPACETRANS` | 已实现 | Calculates equivalent model space and paper space distances in a layout. | `SPACETRANS <distance>` 用活动视口 `model_to_paper` 因子做模型↔图纸换算并报告方向/因子；模型空间/无视口按名拒绝 |
| 811 | `SPELL` | 部分实现 | Checks spelling in a drawing. | 具名拒绝（`spell.unsupported`）：无拼写检查词典/模型。 |
| 812 | `SPHERE` | 完整实现 | Creates a 3D solid sphere. | 完整实现：显式两点 + typed Diameter/2P（2P 保留自身 z）→ `AcDb3dSolid`；一条事务/一步撤销；交互提示属 ADR 全局范围。 |
| 813 | `SPLINE` | 已实现 | Creates a smooth curve that passes through or near a set of fit points, or that is defined by the vertices in a control frame. | fit 点法 + **CV 法**（degree 2/3，显式或简写 knots/weights）；`Close`/`Tangency`/`Knots` 参数化/`Object` 未建模 |
| 814 | `SPLINEDIT` | 部分实现 | Modifies the parameters of a spline or converts a spline-fit polyline to a spline. | typed 有界 NURBS 编辑（同上方命令索引 `SPLINEDIT` 行）：`MOVE`/`ADD`/`DELETE`/`CLOSE`/`OPEN`/`REVERSE`/`WEIGHT`/`ELEVATE [<new_degree>]`（精确升阶，阶数上限 8、升阶后控制点预算 1024），一条事务/一步撤销，保持实体身份；裸命令 `splinedit.argument`，`FIT` 仍 `splinedit.unsupported`；仅模型空间顶层 SPLINE，无交互提示与样条拟合多段线转换。 |
| 815 | `SPOTLIGHT` | 部分实现 | Creates a spotlight that emits a directional cone of light. | 具名拒绝（`spotlight.unsupported: no 3D light model`）。 |
| 816 | `SSX` | 部分实现 | Creates a selection set based on a selected object. | Express **筛选表构建器**（不是 SELECTSIMILAR）：`BLOCK`/`COLOR`/`ENTITY`/`LAYER`/`LTYPE`/`STYLE`/`PICK`/`CLEAR`，单值覆盖/移除；模板来自当前选择；仅当前空间；替换选择；只读；**`FLAG`/`THICKNESS`/`VECTOR` 未建模**（实体标志位/厚度/挤出）⇒ 具名拒绝 |
| 817 | `STANDARDS` | 部分实现 | Manages the association of standards files with drawings. | 具名拒绝（`standards.unsupported: no CAD standards (DWS) model`）。 |
| 818 | `STATUS` | 完整实现 | Displays drawing statistics, modes, and extents. | base/limits 现在报告真实存储值（`status.limits_base`）或按名声明缺值（`status.not_stored`）；创建/编辑时间与内存仍 `status.not_tracked` |
| 819 | `STLOUT` | 部分实现 | Stores 3D solids and watertight meshes in a format that can be used with stereolithography apparatus. | 具名拒绝（`stlout.unsupported: STL export is not implemented`）。 |
| 820 | `STRETCH` | 完整实现 | Stretches objects crossed by a selection window or polygon. | 交叉矩形/多边形/自由手绘 lasso 的**交互捕获**都接线到同一 planner（`stretchWindow` 0/1/2）；even-odd 包含；退化/未闭合环具名拒绝；一条事务/一步撤销；`MULTILEADER` 整命令拒绝；**HATCH 部分拉伸**（非关联折线/直线边环按窗内顶点、整圆按圆心、非 LINE 解析边 `hatch_unsupported`、重建失败 `hatch_rebuild_failed`、关联 HATCH 由 R56 源重建/源未变 `hatch_associated`、全包围仍整移）。 |
| 821 | `-STYLE` | 已实现 | Creates, modifies, or specifies text styles. | `STYLE` 的命令行拼写，同一 grammar/写入路径与边界 |
| 822 | `STYLE` | 已实现 | Creates, modifies, or specifies text styles. | `NEW <name> [<base>]`/`RENAME <old> <new>`/`DELETE <name>`/`SET <name> <FONT/KEYS/ADDKEY/REMOVEKEY> <value>`/`?`；一条 style-table patch/一步撤销；域 `Style` 只有 name/resource_keys，故只可写这两类字段；无“当前文字样式”会话变量 |
| 823 | `STYLESMANAGER` | 部分实现 | Displays the Plot Style Manager, where you can revise plot style tables. | 具名拒绝（`stylesmanager.unsupported`）：本构建无 CTB/STB 打印样式模型。 |
| 824 | `SUBTRACT` | 完整实现 | Creates as a new object by subtracting one overlapping region or 3D solid from another. | 后台布尔（C2）：选中 ≥2 个平面或曲面 `AcDb3dSolid` 实体，worker 折叠后一条事务/一步撤销替换为一个实体；曲面操作数参与内核布尔（`nurbs.faces`；无 box / 无精确 pcurve 仍按名拒绝）；无模型器按 `unsupported-runtime: solid-modeler` 拒绝；操作数被编辑则 `Stale`（状态 `solid.boolean_stale`，图纸不变）；布尔运行期间图元创建按 `solid.boolean_busy` 拒绝；布尔结果在提交前校验为单个连通非空壳，多壳/空壳按 `solid.boolean_result_not_single_shell` 拒绝且不写库/不升修订/不退操作数。（第一个实体减其余）。 |
| 825 | `SUNPROPERTIES` | 部分实现 | Displays the Sun Properties palette. | 具名拒绝（`sunproperties.unsupported: no sun/sky lighting model`）。 |
| 826 | `SUNPROPERTIESCLOSE` | 部分实现 | Closes the Sun Properties palette | 具名拒绝（`sunpropertiesclose.unsupported: no sun/sky lighting model`）。 |
| 827 | `SUPERHATCH` | 部分实现 | Hatches an area using a selected image, block, xref, or wipeout object. | 具名拒绝（`superhatch.unsupported`）：基于图像/块的超级填充未实现。 |
| 828 | `SURFBLEND` | 部分实现 | Creates a continuous blend surface between two existing surfaces. | 具名拒绝（`surfblend.unsupported: surface blending is not implemented`）。 |
| 829 | `SURFEXTEND` | 部分实现 | Lengthens a surface by a specified distance. | 具名拒绝（`surfextend.unsupported: surface extension is not implemented`）。 |
| 830 | `SURFEXTRACTCURVE` | 部分实现 | Creates curves on surfaces and 3D solids. | 具名拒绝（`surfextractcurve.unsupported: surface curve extraction is not implemented`）。 |
| 831 | `SURFFILLET` | 部分实现 | Creates a filleted surface between two other surfaces. | 具名拒绝（`surffillet.unsupported: surface filleting is not implemented`）。 |
| 832 | `SURFNETWORK` | 部分实现 | Creates a surface in the space between several curves in the U and V directions, including surface and solid edge subobjects. | 具名拒绝（`surfnetwork.unsupported: surface network creation is not implemented`）。 |
| 833 | `SURFOFFSET` | 部分实现 | Creates a parallel surface a specified distance from the original surface. | 具名拒绝（`surfoffset.unsupported: surface offset is not implemented`）。 |
| 834 | `SURFPATCH` | 部分实现 | Creates a new surface by fitting a cap over a surface edge that forms a closed loop. | 具名拒绝（`surfpatch.unsupported: surface patching is not implemented`）。 |
| 835 | `SURFSCULPT` | 部分实现 | Trims and combines a set of surfaces or meshes that completely enclose a volume to create a 3D solid. | 具名拒绝（`surfsculpt.unsupported: surface sculpting is not implemented`）。 |
| 836 | `SURFTRIM` | 部分实现 | Trims portions of a surface where it meets another surface or type of geometry. | 具名拒绝（`surftrim.unsupported: surface trimming is not implemented`）。 |
| 837 | `SURFUNTRIM` | 部分实现 | Replaces surface areas removed by the SURFTRIM command. | 具名拒绝（`surfuntrim.unsupported: surface untrimming is not implemented`）。 |
| 838 | `SWEEP` | 部分实现 | Creates a 3D solid or 3D surface by sweeping a 2D object or subobject along an open or closed path. | 具名拒绝（`sweep.unsupported: 3D sweep is not implemented`）。 |
| 839 | `SYSVARMONITOR` | 部分实现 | Monitors a list of system variables and sends notifications when there are changes to any one in the list. | `ADD/REMOVE <name>`、`LIST [<name>]`、bare=LIST；会话监视集 + 查询时快照变化检测；无后台通知、不持久化；仅 SETVAR 闭集变量（63 个，随 `MODELLED_SYSTEM_VARIABLES` 扩展） |
| 840 | `SYSVDLG` | 完整实现 | Allows you to view, edit, save, and restore system variable settings. | 裸命令报告所有已建模变量；`SYSVDLG <name>` 读取单值、`<name> <value>` 编辑、`SAVE|RESTORE <file.json>` 保存/恢复版本化 `yacr.sysvar` 文件（宿主 named-file 桥；不是 `.svf`）；未建模变量按名字拒绝，文件未知变量/重复名/非法值在写入前整体拒绝，多条 header 值一条 revision；已建模变量闭集 62（含 `DYNPIVIS`/`DYNPICOORDS`/`DYNPIFORMAT`/`DYNDIGRIP`/`DYNDIVIS`/`DYNTOOLTIPS`/`DYNINFOTIPS` 七个持久动态输入偏好，写经宿主设置路径，不改文档；第 57 轮新增 9 个别名/会话变量，单值编辑与 SAVE/RESTORE 同步覆盖）；无对话框（全局范围） |
| 841 | `SYSWINDOWS` | 部分实现 | Arranges windows and icons when the application window is shared with external applications. | 具名拒绝（`syswindows.unsupported`）：应用窗口布局由宿主负责。 |
| 842 | `-TABLE` | 部分实现 | Creates an empty table object. | `TABLE` 的命令行拼写；同一真实创建实现。
| 843 | `TABLE` | 部分实现 | Creates an empty table object. | 创建 `TABLE <rows> <cols> <col_width> <row_height> <x> <y>`（Standard、+X/+Z，一条事务/一步撤销）；导入模型可 MOVE/ROTATE/SCALE、拾取/显示、FIND 逐格、真实 DXF 导出；逐格对齐/旋转/文字色/填充/边框颜色与线宽/边距/双线间距可存储、绘制、导出与 `TABLEDIT FORMAT`/`TABLESTYLE`/`MATCHCELL` 编辑；**行/列增删（2026-12-20）**：`TABLEDIT INSERTROW ABOVE\|BELOW`、`DELETEROW`、`INSERTCOL LEFT\|RIGHT`、`DELETECOL` 真实（当前 `tableCell` 锚定，`table_entity::ops` 重建，保留既有单元内容/格式/合并/边距/宽高，一条事务/一步撤销；无 cell/越界/最后行列/空表/ragged/too_large 具名拒绝）；contextual-table 6 项在有 cell 时真实、无 cell 仍 pending。仍未做：边框线宽渲染只画 1px、锁定状态的显示渲染、块/FIELD 单元格、`annotative`、逐行边距、数据格式/样式对话框、per-table direction/format 写回；边框线型与 `FORMAT BORDER <单边>` 按名拒绝；第九十六轮：数据格式（`format`）/状态位（`state`）落 cell（minor 65）并可编辑，`cad_status.tableCell.state` 真实 |
| 844 | `TABLEDIT` | 完整实现 | Edits a table cell's text. | 文本编辑：`TABLEDIT <row> <col> [text]`（1-based）+ `MERGE`/`UNMERGE`/`STYLE`/`FORMAT`；**行/列增删（2026-12-20）**：`INSERTROW ABOVE\|BELOW`、`DELETEROW`、`INSERTCOL LEFT\|RIGHT`、`DELETECOL` 按选中表当前 `tableCell` 增删（纯 `table_entity::ops` 重建，保留既有单元全文与格式，一条事务/一步撤销；无 cell `tabledit.no_cell`，越界/最后行列/空表/ragged/too_large 具名拒绝）；单元格地址由点击表格拾取（`cad_status.tableCell`，合并回锚点、越界不夹取），上下文面板据此启用真实读写；`FORMAT BORDER <单边>` 与逐边框线型按名拒绝；块/字段单元格未建模；第九十六轮：`FORMAT DATATYPE/UNIT/FMT` 与 `LOCK\|UNLOCK [CONTENT\|FORMAT\|ALL]` 真实（内容/格式锁保护、UNLOCK 保留只读/关联、无变化不开事务）；交互单元格对话框、数据格式/样式对话框、锁定状态的显示渲染、逐行边距、per-table direction/format 写回仍 pending |
| 845 | `TABLEEXPORT` | 完整实现 | `TABLEEXPORT <path.csv>` 经宿主文件通道（`HostResources::write_named_file`，`HATCHEDIT PATTERNFILE` 读通道的写镜像）写出已建模网格：RFC 4180、CRLF、合并区锚点文本+覆盖格留空、临时文件+rename、64 MiB 上限、不创建目录；浏览器/无文件系统宿主报稳定 `unsupported-runtime: table-export`；只读命令（无事务/无修订，Viewer 合法），裸 IPC 形式 `tableexport.needs_path`；未建模的单元格块/字段内容不导出（域无该内容） |
| 846 | `TABLESTYLE` | 完整实现 | 实体上的真样式记录（名称/说明/边距/**数据行、标题行、表头行三套**文字高与对齐/四条边框/标题与表头开关），经 `ACAD_TABLESTYLE` 字典对象 DXF 往返（三条行记录逐条读写）；单元格按**值相等**继承，样式写入只重解析仍等于旧样式的单元格；`TABLESTYLE [ROW DATA|TITLE|HEADER] …` 可只改一套行样式（无 `ROW` 则三套同改）；裸命令报告三套值；一条事务/一步撤销 |
| 847 | `TABLET` | 部分实现 | Calibrates, configures, and turns on and off an attached digitizing tablet. | 具名拒绝（`tablet.unsupported`）：本构建无数字化仪模型。 |
| 848 | `TABSURF` | 部分实现 | Creates a mesh from a line or curve that is swept along a straight path. | 具名拒绝（`tabsurf.unsupported: no 3D surface (NURBS) model`）。 |
| 849 | `TARGETPOINT` | 部分实现 | Creates a target point light. | 具名拒绝（`targetpoint.unsupported: no 3D light model`）。 |
| 850 | `TASKBAR` | 部分实现 | Controls the Peek/Preview behavior of the application's button in the Windows taskbar when multiple drawings are open. | 具名拒绝（`taskbar.unsupported`）：应用窗口装饰由宿主负责。 |
| 851 | `TCASE` | 部分实现 | Changes the case of selected text, mtext, attributes, and dimension text. | 选择式；只处理 Text/MText（MULTILEADER 走 with_text）；裸命令默认 Title，键入 `TCASE UPPER/LOWER/TITLE/SENTENCE/TOGGLE` 或 `U/L/T/S/G`；MTEXT 格式转义逐字保留；属性定义/属性值/标注文字不在本命令支持域（`tcase.not_reset`） |
| 852 | `TCIRCLE` | 完整实现 | Creates a circle, a slot, or a rectangle around each selected text or mtext object. | `TCIRCLE CIRCLE\|SLOT\|RECTANGLE [OFFSET <factor>] [VARIABLE\|CONSTANT [BOTH\|WIDTH\|HEIGHT]]`；估算文字外框 + 0.35 默认偏移因子；在文字所在图层建 Circle / 闭合 Polyline（slot 半圆端）；保留文字；无关联性 |
| 853 | `TCOUNT` | 部分实现 | Adds sequential numbering to text and mtext objects as a prefix, suffix, or replacement text. | `TCOUNT <start> <step> [prefix] [suffix]`；按上→下/左→右顺序把每个选中 Text/MText 替换为 `prefix+编号+suffix`；`step` 必须 >0；AutoCAD 的逐项前缀/后缀对话框模式未实现 |
| 854 | `TEXT` | 已实现 | Creates a single-line text object. | — |
|  855 | `TEXTALIGN` | 完整实现 | Aligns multiple text objects vertically, horizontally, or obliquely. | 15 个对齐拼写按并集包围盒两轴对齐；`DISTRIBUTE [X\|Y]` 按阅读序等间隙（首尾固定、≥3）；`SETSPACING <d> [X\|Y]` 固定间距（首固定）；`CURRENTVERTICAL`/`CURRENTHORIZONTAL` 按各自 justification 对齐；只移动参照点；一条事务/一步撤销；宽高仍为估算值 |
| 856 | `TEXTEDIT` | 部分实现 | Edits a selected multiline or single-line text object, or the text in a dimension object. | 整串替换；无光标级编辑、不解析 MTEXT 标记 |
|  857 | `TEXTFIT` | 部分实现 | Expands or compresses the width of text objects based on new starting and ending points. | 真实：改存储宽度因子（DXF group 41），字高/位置/justification/旋转/内容/样式不变；因子 = `target_width / 批量估算宽度`（`height × 字符数`，含对齐），逐实体输出 `textfit.estimated_width` 诊断；空字符串/非正目标具名拒绝；一条事务/一步撤销。MTEXT 导出无 group 41 通道（报告导出缺口）；ATTRIB/ATTDEF/RTEXT/表格/标注派生文字仍为 1.0。 |
| 858 | `TEXTMASK` | 部分实现 | Creates a blank area behind selected text or mtext objects. | 偏移（默认 0.35）/Wipeout 遮罩/`*TEXTMASK-*` 会话组/重跑替换/组上限/有限边界守卫；`3dface`/`solid` 遮罩类型无实体模型，按名拒绝 |
| 859 | `TEXTSCR` | 完整实现 | Opens a text window that displays a history of prompts and command line entries for the current session. | 置会话文本屏幕旗标（`cad_status.textScreen`）；共享 chrome 的文本屏幕窗口显示同一命令行历史（`commandWindowRows` + `commandWindowText`，无第二套历史模型），关闭经 `GRAPHSCR` 回写旗标。 |
| 860 | `TEXTTOFRONT` | 完整实现 | Brings text, leaders, and dimensions in front of all other objects in the drawing. | 以**当前选择**为输入；按 `SpaceId` 逐范围（模型空间、各图纸布局、各块定义）上移到该范围非合格对象之前，范围内相对顺序保持，`texttofront.unchanged` 不建事务；其它选中对象 `texttofront.skipped` | 载荷无「全图文字」选项；无 Draw Order 对话框 |
| 861 | `TEXTUNMASK` | 部分实现 | Removes the mask from selected text or mtext that were masked with TEXTMASK. | 组优先删除 + 估计外框启发；清理已擦除文字留下的陈旧组；未分组遮罩来源不可证明（声明）；无匹配为具名无操作成功 |
| 862 | `TFRAMES` | 完整实现 | Toggles the display of frames for all wipeout and image objects. | 会话令牌 `tframes`（默认 ON）经 `DisplaySettings::frames_visible` 到达派生批次：ON 显示图像边框与 `WIPEOUTFRAME` 允许的遮罩边框，OFF 同时隐藏（遮罩/纹理仍在）；外部参照边框未建模按名声明；无库写/修订/历史。 |
| 863 | `THICKEN` | 部分实现 | Converts a surface into a 3D solid with a specified thickness. | 具名拒绝（`thicken.unsupported: no surface-to-solid model`）。 |
| 864 | `TIFOUT` | 部分实现 | Saves selected objects to a file in TIFF file format. | 具名拒绝（`tifout.unsupported: raster TIFF export is not implemented; use PLOT for vector SVG/PDF`）。 |
| 865 | `TIME` | 部分实现 | Displays the date and time statistics of a drawing. | 真实 UTC/文档/修订/计数 + 持久化创建/最后更新时间（`time.creation`/`time.last_updated`，旧档/未保存 `time.not_stored`）+ 2 个显式 `time.not_tracked`（命令耗时、计时器） |
| 866 | `TINSERT` | 部分实现 | Inserts a block in a table cell. | **无块进入单元格的创建**（`tinsert.unsupported`）；导入的单元格块内容未建模。
| 867 | `TJUST` | 部分实现 | Changes the justification point of a text object without moving the text. Works with text, mtext, and attribute definition objects. | `JUSTIFYTEXT` 的别名，同一语法与实现 |
| 868 | `TOLERANCE` | 部分实现 | Creates geometric tolerances contained in a feature control frame. | `TOLERANCE <x> <y> <text>`（`|` 分格）→ 闭合边框 LWPOLYLINE + 分隔 LINE + 每格 TEXT，活动图层，一条事务；是独立实体而非单个 `AcDbFcf`；轴对齐、格宽/行高为声明估计、≤6 格。**单元格语法缺口**：未实现对话框的槽位语义（两个公差槽、三个基准槽、投影高度、基准标识）；`{\Fgdt;…}`/`\Fgdt;` 的 19 个 GDT 符号码以内置确定性矢量字形渲染（未定义字符仍 `tolerance.gdt_symbol` 具名拒绝）；`^J`/`%%v` 仍 `tolerance.multiline`/`tolerance.dxf_separator` 拒绝；仅命令路径，DXF 导入 TOLERANCE / MULTILEADER TOLERANCE 的 GDT 显示未接矢量映射 |
| 869 | `-TOOLBAR` | 已实现 | Displays, hides, and customizes toolbars from the Command prompt. | chrome 本地选择子：`-TOOLBAR [SHOW|HIDE]` 设置快速访问工具栏可见性 |
| 870 | `TOOLBAR` | 已实现 | Displays, hides, and customizes toolbars. | chrome 本地选择子：显示快速访问工具栏 |
| 871 | `TOOLPALETTES` | 部分实现 | Opens the Tool Palettes window. | chrome 本地选择子：非模态工具选项板浮窗，仅 Blocks 页列出真实块定义并可启动既有 INSERT；无工具内容页，不进入 `cad_command`。 |
| 872 | `TOOLPALETTESCLOSE` | 已实现 | Closes the Tool Palettes window. | chrome 本地选择子：关闭工具选项板浮窗（幂等成功）。 |
| 873 | `TORIENT` | 已实现 | Rotates text, mtext, attribute definitions, and blocks with attributes for readability. | 裸命令 Most Readable、`TORIENT <角度>` 绝对旋转、`TORIENT REVERSE|R` 再加 180°（**本项目扩展**，AutoCAD 2026 无此选项）；只改 TEXT/MTEXT 的 rotation，位置不变；ATTDEF/ATTRIB 与带属性块的旋转不在本命令支持域（只处理 TEXT/MTEXT 的 rotation） |
| 874 | `TORUS` | 完整实现 | Creates a donut-shaped 3D solid. | 完整实现：显式三点 + typed plan ring Radius/Diameter/2P + tube Radius/Diameter/2P（plan 基面取会话 `ELEV`）→ `AcDb3dSolid`；次半径须小于主半径；一条事务/一步撤销。 |
| 875 | `TPNAVIGATE` | 部分实现 | Displays a specified tool palette or palette group. | chrome 本地选择子：`TPNAVIGATE Blocks` 打开/聚焦 Blocks 页；其它页名或裸词显式拒绝（`toolpalettes.refusal.*`），不转发 `cad_command`。 |
| 876 | `TRACE` | 未实现（同名不同义） | Opens and manages traces from the command prompt. | AutoCAD 2026 的 `TRACE` 是协作追踪；本构建同名命令是**旧式宽线带**（闭合 4 顶点 LWPOLYLINE），语义不同，**不计入覆盖** |
| 877 | `TRACEBACK` | 部分实现 | Changes the active trace to view mode so you can edit the parent drawing while the trace is still visible. | 具名拒绝（`traceback.unsupported: no collaboration trace model`）。 |
| 878 | `TRACEEDIT` | 部分实现 | Changes the active trace to edit mode so you can contribute to the trace. | 具名拒绝（`traceedit.unsupported: no collaboration trace model`）。 |
| 879 | `TRACEFRONT` | 部分实现 | Changes the active trace to edit mode so you can contribute to the trace. | 具名拒绝（`tracefront.unsupported: no collaboration trace model`）。 |
| 880 | `TRACEPALETTECLOSE` | 部分实现 | Closes the Trace palette where you view and manage traces in the current drawing. | 具名拒绝（`tracepaletteclose.unsupported: no collaboration trace model`）。 |
| 881 | `TRACEPALETTEOPEN` | 部分实现 | Opens the Trace palette where you can view and manage traces in the current drawing. | 具名拒绝（`tracepaletteopen.unsupported: no collaboration trace model`）。 |
| 882 | `TRACEVIEW` | 部分实现 | Changes the active trace to view mode so you can edit the parent drawing while the trace is still visible. | 具名拒绝（`traceview.unsupported: no collaboration trace model`）。 |
| 883 | `TRANSPARENCY` | 部分实现 | Controls whether background pixels in an image are transparent or opaque. | 具名拒绝（`transparency.unsupported`）：未建模图像透明度。 |
| 884 | `TRAYSETTINGS` | 完整实现 | Controls the display of icons and notifications in the status bar tray. | 翻转会话 `traysettings`（默认 ON）；状态栏托盘（本构建的右侧图标/通知簇）跟随该旗标显示/隐藏，托盘设置面的唯一开关即该旗标；紧凑布局无状态栏/托盘时键入按名拒绝；不模拟 AutoCAD 托盘图标清单。 |
| 885 | `TREESTAT` | 部分实现 | Displays information about the drawing's current spatial index. | 显式 `treestat.not_tracked`；不造假计数 |
| 886 | `TREX` | 部分实现 | Combines the TRIM and EXTEND commands. | `TREX TRIM\|EXTEND`；选择集为边界，复用 `plan_trim`/`plan_extend`；无边界提示 |
| 887 | `TRIM` | 部分实现 | Trims objects to meet the edges of other objects. | 目标是 `LINE`/`ARC`/`CIRCLE`/`SPLINE`/`ELLIPSE`（含椭圆弧）/`LWPOLYLINE`（开放/闭合，bulge 保留为精确子弧）/**`HATCH`（单边界环，保留窗口沿直线切边闭合，保留 id/图层/空间/绘制顺序/显示状态/平面/样式/填充/种子/图案原点）**；拾取投影所在的段保留（本项目 TRIM 语义，见 `docs/drawing-edit.md` §3）；边界折线/样条采样。**按名拒绝**：`INSERT`（块参照只存摆放，成员是共享定义的行，切开等于改写所有实例 —— `trim.target_insert`）、`MESH`/`OPAQUE`/`COMPOUND`、HATCH 多环（`trim.hatch_nested_loops`）/曲线切边（`trim.hatch_cut_not_closable`）/倾斜含弧环（`trim.hatch_nonplanar_loop`） |
| 888 | `TSCALE` | 部分实现 | Scales text, mtext, attributes, and attribute definitions. | `TSCALE <factor>`；复用 SCALETEXT 的唯一 `scaled_text` 规则（height + MText `wrap_width`）；factor=1 为 `tscale.unchanged` 且不开事务 |
| 889 | `TXT2MTXT` | 完整实现 | Converts or combines single-line or multiline text objects into one or more multiline text objects. | COMBINE/SEPARATE/ORDER/word-wrap；`UNIFORM <factor>` 写入 `TextLineSpacing`（DXF 44/73 往返，样式 `Exactly`），越界按名拒绝；表示层按 1.2×factor×行高排布，默认值与旧行为一致。 |
| 890 | `TXTEXP` | 已实现 | Explodes text or mtext objects into polyline objects. | 字体轮廓→每个轮廓一条 `LWPOLYLINE`（闭合 sfnt 环闭合、SHX 笔画开放），删除源 TEXT/MTEXT，一条事务/一步撤销；字体引擎由宿主安装；MTEXT 宽度换行未应用（声明） |
| 891 | `U` | 已实现 | Reverses the most recent operation. | — |
| 892 | `UCS` | 部分实现 | Sets the origin and orientation of the current user coordinate system (UCS). | `WORLD`/`ORIGIN`/`X|Y|Z`/`3POINT`/`SAVE|RESTORE|DELETE|LIST`/`PREVIOUS` 驱动活动视口的 `WorkPlane`；键入坐标与指针拾取经 UCS 转换；具名 UCS 表随 `.ymodel` 的 `variables.named_ucs` 持久化（`UCS Previous` 栈仍只在会话内），无 `ucs.*` 矩形/对象 UCS 子选项 |
| 893 | `UCSICON` | 部分实现 | Controls the visibility, placement, appearance, and selectability of the UCS icon. | `ON|OFF|TOGGLE` 开关会话图标旗标；UI 由 `cad_status.ucs` 绘制左下角轴叠加；图标仅显示开关，无位置/外观/可选性编辑；不写库 |
| 894 | `UCSMAN` | 部分实现 | Manages UCS definitions. | `LIST`/`RESTORE|R <name>`/`DELETE|D|DEL <name>`；`UCSMAN` 不接受 `SAVE`（走 `UCS SAVE`），名称表随 `.ymodel` 的 `variables.named_ucs` 持久化（`UCS Previous` 栈仍只在会话内）；对话框 Named UCSs 页真实、Orthographic UCSs 的六个标准预设 Set Current 真实、Settings 页只接线 `UCSICON On`，其余正交深度/相对基准与图标设置是 disabled 占位 |
| 895 | `ULAYERS` | 部分实现 | Controls the display of layers in a DWF, DWFx, PDF, or DGN underlay. | 具名拒绝（`ulayers.unsupported: no DWF/PDF/DGN underlay layer-display model`）。 |
| 896 | `UNDEFINE` | 已实现 | Allows an application-defined command to override an internal command. | `UNDEFINE <name>` 会话内禁用内建命令；被禁用名按 `command.undefined: <NAME>` 拒绝且不派发；静态/运行时别名指向禁用目标时同样禁用；不写图 |
| 897 | `UNDO` | 已实现 | Reverses the effect of commands. | — |
| 898 | `UNGROUP` | 完整实现 | Disassociates the objects from a group. | 移除一个持久编组行并保留全部实体；未知组名拒绝；一条事务/一步撤销；不写实体几何 |
| 899 | `UNION` | 完整实现 | Combines two or more 3D solids, surfaces, or 2D regions into a single, composite 3D solid, surface, or region. | 后台布尔（C2）：选中 ≥2 个平面或曲面 `AcDb3dSolid` 实体，worker 折叠后一条事务/一步撤销替换为一个实体；曲面操作数参与内核布尔（`nurbs.faces`；无 box / 无精确 pcurve 仍按名拒绝）；无模型器按 `unsupported-runtime: solid-modeler` 拒绝；操作数被编辑则 `Stale`（状态 `solid.boolean_stale`，图纸不变）；布尔运行期间图元创建按 `solid.boolean_busy` 拒绝；布尔结果在提交前校验为单个连通非空壳，多壳/空壳按 `solid.boolean_result_not_single_shell` 拒绝且不写库/不升修订/不退操作数。 |
| 900 | `UNISOLATEOBJECTS` | 部分实现 | Displays objects previously hidden with the ISOLATEOBJECTS or HIDEOBJECTS command. | 清空会话隐藏集；无数据库写/撤销 |
| 901 | `-UNITS` | 完整实现 | Controls the precision and display formats for coordinates, distances, and angles. | 与 `UNITS` 同一实现臂：裸命令报告实时单位/精度/长度格式/角度设置；`<unit> <precision>`、`LENGTH <format>`、`ANGLE <format> <precision>`、`ANGLE DIRECTION ...` 写同一 `document.json` 头部（一条 revision、无 undo patch）；存储设置驱动坐标/命令日志/测量诊断排版；全局范围：`$INSUNITS` 与 UNITS 对话框。 |
| 902 | `UNITS` | 完整实现 | Controls the precision and display formats for coordinates, distances, and angles. | 裸命令读取实时 `Document.units` 与 `units_display`；`<unit> <precision>` 写声明单位与线性小数位，`LENGTH <format>`/`ANGLE <format> <precision>`/`ANGLE DIRECTION ...` 写长度/角度格式与基准方向（`variables.units_display`，仅非默认值；同一命令仍一条 header revision、无 undo patch）；存储设置驱动坐标/命令日志/测量诊断排版；全局范围：`$INSUNITS` 插入缩放与 UNITS 对话框。 |
| 903 | `UPDATEFIELD` | 部分实现 | Updates fields in selected objects. | 具名拒绝（`updatefield.unsupported`）：未建模字段。 |
| 904 | `UPDATETHUMBSNOW` | 已实现 | Manually updates thumbnail previews for named views, drawings, and layouts. | 立即刷新 Quick View 预览卡（重算预览状态并显示瞬时“已更新”；不做文件写） |
| 905 | `VBAIDE` | 部分实现 | Displays the Visual Basic Editor. | 具名拒绝（`vbaide.unsupported: no VBA IDE model`）。 |
| 906 | `VBALOAD` | 部分实现 | Loads a global VBA project into the current work session. | 具名拒绝（`vbaload.unsupported: no VBA loader model`）。 |
| 907 | `VBAMAN` | 部分实现 | Manages VBA project operations using a dialog box. | 具名拒绝（`vbaman.unsupported: no VBA runtime/IDE`）。 |
| 908 | `VBAPREF` | 部分实现 | Provides access to some of the VBA environment settings. | 具名拒绝（`vbapref.unsupported: no VBA runtime/IDE`）。 |
| 909 | `VBARUN` | 部分实现 | Runs a VBA macro. | 具名拒绝（`vbarun.unsupported: no VBA runtime`）。 |
| 910 | `VBASTMT` | 部分实现 | Executes a VBA statement at the AutoCAD Command prompt. | 具名拒绝（`vbastmt.unsupported: no VBA runtime/IDE`）。 |
| 911 | `VBAUNLOAD` | 部分实现 | Unloads a global VBA project. | 具名拒绝（`vbaunload.unsupported: no VBA runtime`）。 |
| 912 | `-VIEW` | 完整实现 | Saves and restores named model space views, layout views, and preset views from the Command prompt. | `VIEW` 的别名，同一实现与同一持久化表 |
| 913 | `VIEW` | 完整实现 | Saves and restores named model space views, layout views, and preset views. | `SAVE/RESTORE/LIST/DELETE <name>`；持久化 `tables/views.json`（minor 18：相机+模式+保存的 2D 相机+工作平面+空间），上限 32（第 33 个按 `view.cap_exceeded` 拒绝）；SAVE/DELETE 一条事务/一步撤销；DXF/DWG 表达有损且逐行报告 |
| 914 | `VIEWBACK` | 部分实现 | Restores sequential views backward after changing the view. | 复用每视口后退栈；pan/orbit 连续手势按一次手势记入（首个命令记录、后续合并；指针抬起/`cancel_tool` 结束）；ViewCube 的 `cad_orbit` phase `begin/update/end` 收口；`probe_input` 的 pinch 带 `phase begin/update/end` 时一次手势记入一段（空/无变化不记，取消保留已记录段）；空栈为 `view.back.empty` no-op；剩余边界：无相位 pinch（旧前端/Linux GTK 原生触控板）与 wheel 不记历史 |
| 915 | `VIEWBASE` | 部分实现 | Creates a base view from model space or Autodesk Inventor models. | `VIEWBASE <FRONT\|BACK\|LEFT\|RIGHT\|TOP\|BOTTOM\|ISO\|DIMETRIC\|TRIMETRIC> [SCALE <factor>] [HIDDEN]`：选中精确实体/曲线→活动图纸记录基础视图（`VIEW_BASE_<n>`/隐藏层/视口/标签），一条事务/撤销；记录 `tables/drawing-view-records.json`（minor 128，详图/剖视行 minor 129）；有界（64 源/5000 行/4 视图/5 视口）；静态。Boundary: exact/curve sources only, source-view layouts only; `VIEWDETAIL`/`VIEWSECTION` are the recorded detail/section views in the same family.；R63：已接入命令目录行（`catalog-mechanical.ts`）、Drawing 选项卡 Model Views 面板（5 个 action 行经 `cad_command` 派发）、双语 `draw.kind.viewbase/.viewproj/.viewupdate/.viewdetail/.viewsection` 标签与 `.hint` 键、mechanical 专属域（`command-domains.ts`）与前端门禁（`VIEWBASE` 选择≥1；`VIEWPROJ`/`VIEWUPDATE`/`VIEWDETAIL`/`VIEWSECTION` 文档范围） |
| 916 | `VIEWCOMPONENT` | 部分实现 | Selects components from a model documentation drawing view for editing. | 具名拒绝（`viewcomponent.unsupported: no 3D model-to-drawing base/detail/section view model`）。 |
| 917 | `VIEWDETAIL` | 部分实现 | Creates a detail view of a portion of a model documentation drawing view. | `VIEWDETAIL <x> <y> <radius> [SCALE <factor>] [HIDDEN]`：记录基础/投影父视图的记录源实体按父方向重投影 → 圆盘裁剪副本 + 圆边界写 `VIEW_DETAIL_<n>` + viewport + `DETAIL <L>` 标签 + 父视图 `VIEW_DETAILMARK_<n>` 边界圆/字母标记；记录 `tables/drawing-view-records.json`（minor 129 `kind:"detail"`）；一条事务/撤销；有界（64 源/5000 行/4 视图/5 视口）；静态（`VIEWUPDATE` 重建）。Boundary: 2D 圆盘裁剪（无 3D 深度）、无 RECT、详图/剖视不可作父。；R63：已接入命令目录行（`catalog-mechanical.ts`）、Drawing 选项卡 Model Views 面板（5 个 action 行经 `cad_command` 派发）、双语 `draw.kind.viewbase/.viewproj/.viewupdate/.viewdetail/.viewsection` 标签与 `.hint` 键、mechanical 专属域（`command-domains.ts`）与前端门禁（`VIEWBASE` 选择≥1；`VIEWPROJ`/`VIEWUPDATE`/`VIEWDETAIL`/`VIEWSECTION` 文档范围） |
| 918 | `VIEWDETAILSTYLE` | 部分实现 | Creates and modifies detail view styles. | 具名拒绝（`viewdetailstyle.unsupported: no 3D model-to-drawing base/detail/section view model`）。 |
| 919 | `VIEWEDIT` | 部分实现 | Edits an existing model documentation drawing view. | 具名拒绝（`viewedit.unsupported: no 3D model-to-drawing base/detail/section view model`）。 |
| 920 | `VIEWFORWARD` | 部分实现 | Restores sequential views forward after displaying a previous view with VIEWBACK or Zoom Previous. | 与 `ZOOM PREVIOUS`/`VIEWBACK` 共用同一后退/前进历史（前进栈上限 16）；空栈 no-op；不再有独立引擎偏离；ViewCube `cad_orbit` phase 与带相位 pinch / 指针 drag 的结束信号收口；剩余边界同 `VIEWBACK` |
| 921 | `VIEWGO` | 完整实现 | Restores a named view. | 与 `VIEW RESTORE` 同一持久化路径；未知名称按 `view.unknown` 拒绝 |
| 922 | `VIEWPLAY` | 部分实现 | Plays the animation associated to a named view. | 具名拒绝（`viewplay.unsupported: no named-view animation model`）。 |
| 923 | `VIEWPLOTDETAILS` | 部分实现 | Displays information about completed plot and publish jobs. | 具名拒绝（`viewplotdetails.unsupported`）：无打印详细信息模型。 |
| 924 | `VIEWPROJ` | 部分实现 | Creates one or more projected views from an existing model documentation drawing view. | `VIEWPROJ <DIRECTION> [SCALE <factor>] [HIDDEN]`：从记录源实体按新方向重投影（非 2D 副本）→ `VIEW_PROJ_<n>`/视口/标签 + 父层记录；`viewproj.parent`/`viewproj.source`/布局上限/预算按名拒绝零写入；R63：已接入命令目录行（`catalog-mechanical.ts`）、Drawing 选项卡 Model Views 面板（5 个 action 行经 `cad_command` 派发）、双语 `draw.kind.viewbase/.viewproj/.viewupdate/.viewdetail/.viewsection` 标签与 `.hint` 键、mechanical 专属域（`command-domains.ts`）与前端门禁（`VIEWBASE` 选择≥1；`VIEWPROJ`/`VIEWUPDATE`/`VIEWDETAIL`/`VIEWSECTION` 文档范围） |
| 925 | `VIEWRES` | 完整实现 | Sets the tessellation for objects in the current viewport when WHIPARC is turned off. | 会话值成为弦分段上限（样条/bulge 弧/弦回退/宽折线带），`1..=2` 夹到 3 段；解析圆锥（圆/弧/椭圆）不受影响（声明）；越界 `viewres.out_of_range`；无库写 |
| 926 | `VIEWSECTION` | 部分实现 | Creates a section view of a 3D model that was created in AutoCAD or in Autodesk Inventor. | `VIEWSECTION <x1> <y1> <x2> <y2> [ANGLE <deg>] [SCALE <factor>] [HIDDEN]`：父记录源实体按父方向重投影 → 刚体旋入剖视平面（`p'=((p-A)·n, -(p-A)·t)`，再绕 A 旋转 ANGLE）→ 裁到 A→B 左侧半平面 → `SECTION_<layer id>` + viewport + `SECTION <L>-<L>`（共享 `SECTIONVIEW` 文档级字母规则）+ 父视图 `CUTMARK_<layer id+1>` 剖线/箭头/字母标记；记录 minor 129 `kind:"section"`；一条事务/撤销；有界；静态。Boundary: 2D 剖切（无 3D 实体半空间/剖面线，ANGLE 为剖视平面内旋转而非剖面线角）。；R63：已接入命令目录行（`catalog-mechanical.ts`）、Drawing 选项卡 Model Views 面板（5 个 action 行经 `cad_command` 派发）、双语 `draw.kind.viewbase/.viewproj/.viewupdate/.viewdetail/.viewsection` 标签与 `.hint` 键、mechanical 专属域（`command-domains.ts`）与前端门禁（`VIEWBASE` 选择≥1；`VIEWPROJ`/`VIEWUPDATE`/`VIEWDETAIL`/`VIEWSECTION` 文档范围） |
| 927 | `VIEWSECTIONSTYLE` | 部分实现 | Creates and modifies section view styles. | 具名拒绝（`viewsectionstyle.unsupported: no 3D model-to-drawing base/detail/section view model`）。 |
| 928 | `VIEWSETPROJ` | 部分实现 | Specifies the active project file for drawings containing model documentation drawing views from Inventor models. | 具名拒绝（`viewsetproj.unsupported: no 3D model-to-drawing base/detail/section view model`）。 |
| 929 | `VIEWSKETCHCLOSE` | 部分实现 | Exits the symbol sketch mode. | 具名拒绝（`viewsketchclose.unsupported: no 3D model-to-drawing base/detail/section view model`）。 |
| 930 | `VIEWSTD` | 部分实现 | Defines the default settings for model documentation drawing views. | 具名拒绝（`viewstd.unsupported: no 3D model-to-drawing base/detail/section view model`）。 |
| 931 | `VIEWSYMBOLSKETCH` | 部分实现 | Opens an editing environment so you can constrain section lines or detail boundaries to drawing view geometry. | 具名拒绝（`viewsymbolsketch.unsupported: no 3D model-to-drawing base/detail/section view model`）。 |
| 932 | `VIEWUPDATE` | 部分实现 | Updates drawing views that have become out-of-date because the source model has changed. | payload-free 重建全部记录视图（源当前几何/HLR，保留层/视口/标签/位置），一条事务/撤销；源缺失/非精确→诊断跳过，预算→按名拒绝零写入，无记录→`viewupdate.no_views`；不自动触发；R63：已接入命令目录行（`catalog-mechanical.ts`）、Drawing 选项卡 Model Views 面板（5 个 action 行经 `cad_command` 派发）、双语 `draw.kind.viewbase/.viewproj/.viewupdate/.viewdetail/.viewsection` 标签与 `.hint` 键、mechanical 专属域（`command-domains.ts`）与前端门禁（`VIEWBASE` 选择≥1；`VIEWPROJ`/`VIEWUPDATE`/`VIEWDETAIL`/`VIEWSECTION` 文档范围） |
| 933 | `-VISUALSTYLES` | 部分实现 | Creates and modifies visual styles from the command line. | 具名拒绝（`-visualstyles.unsupported: no visual-style/3D display model; VSCURRENT owns the 2D display token`）。 |
| 934 | `VISUALSTYLES` | 部分实现 | Creates and modifies visual styles and applies a visual style to a viewport. | 具名拒绝（`visualstyles.unsupported: no visual-style/3D display model; VSCURRENT owns the 2D display token`）。 |
| 935 | `VISUALSTYLESCLOSE` | 部分实现 | Closes the Visual Styles Manager. | 具名拒绝（`visualstylesclose.unsupported: no visual-style/3D display model; VSCURRENT owns the 2D display token`）。 |
| 936 | `VLISP` | 部分实现 | Displays the AutoLISP development environment. | 具名拒绝（`vlisp.unsupported: no AutoLISP runtime/IDE`）。 |
| 937 | `VPCLIP` | 完整实现 | Redefines a layout viewport object while retaining its properties. | 矩形与多边形 clip 都真实写入并渲染（多边形按交点分段/耳切凸窗裁剪，矩形逐字节不变）；无索引作用于 `CVPORT` 当前视口，显式索引优先；第九十五轮：`VPCLIP POLY`/`OBJECT`（单个闭合直段纸空间 polyline；其余 `vpclip.object_*` 拒绝）、`VPCLIP DELETE` 按名拒绝 `vpclip.delete_not_implemented`；退化/自交/非共面按名拒绝；一条事务/一步撤销 |
| 938 | `VPLAYER` | 已实现 | Sets layer visibility within viewports. | `VPLAYER FREEZE/THAW <layer,...> [<index>]` 写单视口 `layer_overrides`（全局层表不动），bare 为只读报告；命令行 grammar 已接；一条事务/一步撤销 |
| 939 | `VPMAX` | 已实现 | Expands the current layout viewport for editing. | 真实最大化编辑态：保存相机+视图模式+工作平面+空间的 `ViewSnapshot`，`VPMIN` 位级恢复；一次一个视口；无宿主差异化渲染（无像素证据） |
| 940 | `VPMIN` | 部分实现 | Restores the current layout viewport. | 恢复会话标记；空状态 `vpmin.nothing_to_restore` |
| 941 | `VPOINT` | 部分实现 | Sets the viewing direction for a 3D visualization of the drawing. | 向量或 `TOP/BOTTOM/FRONT/BACK/LEFT/RIGHT`；零/非有限向量拒绝；不改模型；向量形式进入 3D 透视 |
| 942 | `-VPORTS` | 部分实现 | Creates multiple viewports in model space or paper space. | `VPORTS` 的别名，同一实现；同一边界（显式网格 + 对称标准配置；命名/非对称配置具名拒绝） |
| 943 | `VPORTS` | 部分实现 | Creates multiple viewports in model space or in a layout (paper space). | 在活动图纸布局创建等分格视口网格：显式 `rows×cols` 或对称标准配置 `SINGLE`/`2`/`3`/`4`（同一网格助手），同一 combined write 建配置视口及其 `AcDbViewport` 帧实体（minor 63），一条事务/一步撤销；模型空间按 `vports.paper_space_required` 拒绝（无模型空间视口配置模型）；命名配置按 `vports.named_configuration_not_implemented` 拒绝（无持久化命名视口表，新 `.ymodel` table/minor 不在本切片），非对称标准配置按 `vports.asymmetric_configuration_not_implemented` 拒绝且不近似 |
| 944 | `VPSCALE` | 完整实现 | On a layout, displays the scale of the current viewport or of a selected layout viewport. | 目标为 `CVPORT` 当前视口（无索引）或显式索引；写对角线 `1/factor` 并保留模型锚点；越界 `vpscale.unknown_viewport`；一条事务/一步撤销 |
| 945 | `VPSYNC` | 完整实现 | Aligns the views in one or more adjacent layout viewports with a master layout viewport. | `VPSYNC [<master>]`：把**0 基**主视口（默认 `0`）的 `model_to_paper` 复制到同布局其余视口；索引按视口数校验（越界 `vpsync.master_out_of_range`、不 clamp），主视口自身不改写；一条事务/一步撤销，已同步为 `vpsync.unchanged` 空操作 |
| 946 | `VSCURRENT` | 部分实现 | Sets the visual style in the current viewport. | 会话级 **3D body 视觉样式**（**默认 SHADED**，与 AutoCAD 的 2D-wireframe 初始值**有意偏离**，以保留 token 前的填充网格显示）；接受 `WIREFRAME`/`2DWIREFRAME`/`2D` → wireframe（有存储 body 边线用边线，否则用去重三角形边段），`SHADED`/`SHADEDWITHEDGES` → 填充，其余样式 `vscurrent.style_not_implemented`；**仅 body**（只切 `RepresentationContext::body_wireframe`，其它几何不变），无库写/无 revision/无历史，保存与矢量出图不接收该标志；契约证据 only，像素/GPU NOT VERIFIED |
| 947 | `VSLIDE` | 部分实现 | Displays an image slide file in the current viewport. | 具名拒绝（`vslide.unsupported: no slide (.sld) format model`）。 |
| 948 | `VSSAVE` | 部分实现 | Saves the current visual style under a new name. | 具名拒绝（`vssave.unsupported: no slide (.sld) format model`）。 |
| 949 | `VTOPTIONS` | 部分实现 | Displays a change in view as a smooth transition. | 只读：视图过渡设置未建模（`vtoptions.not_tracked`），不杜撰平滑/时长数值。 |
| 950 | `WALKFLYSETTINGS` | 部分实现 | Controls the walk and fly navigation settings. | 具名拒绝（`walkflysettings.unsupported: no 3D walk/fly navigation model`）。 |
| 951 | `-WBLOCK` | 部分实现 | Saves selected objects or converts a block to a specified drawing file. | typed `-WBLOCK <block-name> <path>`（块定义+嵌套块/依赖表/基点 INSERT）、`-WBLOCK * <path>`（整图，等同另存）、`-WBLOCK SELECT <path>`（当前选择集+依赖，拒绝纸面/块成员/子元素/空选择）三种形态；经 connector 导出 DXF/DWG 与宿主 named-file 写通道，不修改文档；DWG 实验性；无文件系统 `unsupported-runtime: wblock`；裸形式仍拒；交互式 Insertion base 未实现。 |
| 952 | `WBLOCK` | 部分实现 | Saves selected objects or converts a block to a specified drawing file. | typed `WBLOCK <block-name> <path>` / `WBLOCK * <path>` / `WBLOCK SELECT <path>` 同 `-WBLOCK`；裸形式仍拒；交互式选项未实现。 |
| 953 | `WEBLIGHT` | 部分实现 | Creates a precise 3D representation of the light intensity distribution of a light source. | 具名拒绝（`weblight.unsupported: no 3D light model`）。 |
| 954 | `WEBLOAD` | 部分实现 | Loads a JavaScript file from a URL, and then executes the JavaScript code contained in the file. | 具名拒绝（`webload.unsupported: no JavaScript/web-load runtime`）。 |
| 955 | `WEDGE` | 完整实现 | Creates a 3D solid wedge. | 完整实现：显式三点 + typed Cube/Center+corner/Center+Length/Length（plan 基面取会话 `ELEV`）→ `AcDb3dSolid`；高面固定在最小 x 一侧；一条事务/一步撤销。 |
| 956 | `WHOHAS` | 部分实现 | Displays information about an open drawing file. | 只读：单文档构建，无网络查询，不列其他用户或文件锁。 |
| 957 | `WIPEOUT` | 完整实现 | Creates a wipeout object, and controls whether wipeout frames are displayed in the drawing. | `Frames ON|OFF|DISPLAY` 与系统变量拼写 `WIPEOUTFRAME 0|1|2`（同一 setter；`SETVAR WIPEOUTFRAME` 读写；越界 `wipeoutframe.out_of_range`）；`Polyline`/`Erase Polyline`；边框在 mask fill 之后以 Always-depth 绘制；**矢量出图按页面背景 flood**：普通遮罩在几何之后按 draw order 填充，`inverted` 用「页面环 + 边界环」的多环 even-odd 补集（SVG `fill-rule="evenodd"`、PDF `f*`）；已有遮罩沿边界可拾取并可 `ERASE`/`MOVE`；一条事务/一步撤销 | **全局范围**：`FRAME` 本身（图像/xref/PDF 边框显示模型不存在，`WIPEOUTFRAME` 是本构建的建模拼写）；遮罩的选择/悬停高亮（渲染器 flag 表只解析 GPU pick key，遮罩是 `MaskBatch`，引擎如实报 `flags.unresolved`）；遮罩顶点 grip 拖拽；`inverted` 只能导入/显示/出图，创建路径不产出；遮罩跨图纸视口窗口时不按窗口裁剪（`representation.viewport_clip_partial`） |
| 958 | `WMFIN` | 部分实现 | Imports a Windows metafile. | 具名拒绝（`wmfin.unsupported: Windows metafile import is not implemented`）。 |
| 959 | `WMFOPTS` | 部分实现 | Sets options for WMFIN. | 具名拒绝（`wmfopts.unsupported: no Windows metafile import model (WMFIN is not implemented)`）。 |
| 960 | `WMFOUT` | 部分实现 | Saves objects to a Windows metafile. | 具名拒绝（`wmfout.unsupported: Windows metafile export is not implemented`）。 |
| 961 | `WORKSPACE` | 已实现 | Creates, modifies, and saves workspaces and makes a workspace current. | chrome 工作空间选择器：功能区/选项板/文件标签可见性与面板宽度预设（内置 Drafting & Annotation） |
| 962 | `WSSAVE` | 已实现 | Saves a workspace. | 把当前 UI 状态保存为命名工作空间（会话内存，不落盘） |
| 963 | `WSSETTINGS` | 已实现 | Sets options for workspaces. | chrome 工作空间设置面：列出/重命名/删除/设为当前 |
| 964 | `XATTACH` | 部分实现 | Attaches selected DWG files as external references (xrefs). | 具名拒绝（`xattach.unsupported`）：本构建不把外部图纸作为外部参照附着。 |
| 965 | `-XBIND` | 部分实现 | Binds one or more definitions of named objects in an xref to the current drawing. | 具名拒绝（`-xbind.unsupported`）：本构建无外部参照绑定/插入模型。 |
| 966 | `XBIND` | 部分实现 | Binds one or more definitions of named objects in an xref to the current drawing. | 具名拒绝（`xbind.unsupported`）：本构建无外部参照绑定/插入模型。 |
|  967 | `XCLIP` | 完整实现 | Crops the display of a selected external reference or block reference to a specified boundary. | 真实（display-only）：`XCLIP RECT|POLY|ON|OFF|DELETE| 真实（display-only）：`XCLIP RECT|POLY|ON|OFF|DELETE|?`（一个直接可寻址的模型空间 INSERT）；**矩形、旋转矩形与任意简单多边形都真实裁剪**——边界是"一个矩形或若干不相交简单多边形"的世界区域，折线按交点分段、圆锥曲线解析切分、网格/填充经耳切凸窗、图像经 `visible_image`；轴对齐矩形仍走原半平面裁剪器且输出与旧路径**相等**（有断言），嵌套参照的有效裁剪为交集（矩形∩矩形仍矩形，矩形∩多边形细化为真实碎片）；自交/点数不足/零面积按 `representation.xclip_boundary_arity`/`.xclip_self_intersecting` 具名拒绝且整块不裁（绝不部分裁剪） | 真实（display-only）+ **导入真实**：`XCLIP RECT|POLY|ON|OFF|DELETE|?`；矩形/旋转矩形/任意简单多边形都真实裁剪（世界区域，嵌套取交集）；**导入**经 `INSERT → ACAD_XDICTIONARY → ACAD_FILTER → SPATIAL → SPATIAL_FILTER` 解析边界并映射进块局部空间（含 `display_enabled`、嵌套块），8 条测试含 ACAD 风格字面 DXF | 真实（display-only）+ **导入/导出双向**：`XCLIP RECT|POLY|ON|OFF|DELETE|?`；矩形/旋转矩形/任意简单多边形都真实裁剪（世界区域，嵌套取交集）；**裁剪深度**：`BlockClip` 存块局部 z 区间 `[front, back]`（`None` = 历史 2D-only，逐字节不变），DXF 组 `40`/`41` + 使能位 `72`/`73` 读写往返；显示**真过滤**——完全在外丢弃、完全在内照常、**跨区间整块保留并逐图元具名报告** `representation.xclip_depth_straddle`（2D 优先的声明近似：2D 图元 z 范围退化）；`XCLIP CLIPDEPTH <front> <back>|OFF` 一条事务/一步撤销；**导入**经 `INSERT → ACAD_XDICTIONARY → ACAD_FILTER → SPATIAL → SPATIAL_FILTER` 解析边界与深度并映射进块局部空间（含 `display_enabled`、嵌套块）；**导出**写出同一链（环在容器空间 + 逆块变换），导入→导出→再导入边界/`visible`/`inside`/深度相等 | **声明的边界**：`INVERT` 按名拒绝（源模型与 DXF 均无裁剪模式字段）；`40`/`41` 按 z 区间原样读写，**不镜像** AutoCAD 的「back 沿 −normal」约定（模块文档声明）；跨区间图元不按深度面切割（2D 优先，逐图元具名）；`CLIP POLY` 对块参照仍拒绝（属 `CLIP` 的边界） |
| 968 | `XCOMPARE` | 部分实现 | Compares an attached xref with the latest state of the referenced drawing file, highlighting the differences with color within revision clouds. | 具名拒绝（`xcompare.unsupported: no xref comparison/diff model`）。 |
| 969 | `XCOMPARECLOSE` | 部分实现 | Closes the Xref Compare toolbar and ends the comparison. | 具名拒绝（`xcompareclose.unsupported: no xref comparison/diff model`）。 |
| 970 | `XCOMPARERCNEXT` | 部分实现 | Zooms to the next change set of the xref comparison result. | 具名拒绝（`xcomparercnext.unsupported: no xref comparison/diff model`）。 |
| 971 | `XCOMPARERCPREV` | 部分实现 | Zooms to the previous change set of the xref comparison result. | 具名拒绝（`xcomparercprev.unsupported: no xref comparison/diff model`）。 |
| 972 | `XDATA` | 部分实现 | Attaches extended object data (xdata) to a selected object. | 具名拒绝（`xdata.unsupported`）：本数据库不保留实体 XDATA。 |
| 973 | `XDLIST` | 部分实现 | Lists the xdata attached to an object. | 只读；每个选中实体报告 `xdlist.not_retained`；不伪造 xdata |
| 974 | `XEDGES` | 完整实现 | Creates wireframe geometry from the edges of a 3D solid, surface, mesh, region, or subobject. | 把存储的 `BodyDisplay.edges` 逐段复制为 `LINE` 实体（同层/同空间、源 body 保留、零长段跳过），一条事务/一步撤销；空选择/非 body/子元素/无显示边按名拒绝；不焊接、不去重、不删除源。 |
| 975 | `XLINE` | 部分实现 | Creates a construction line of infinite length. | 两点创建，但落库为裁剪到模型包围盒的有限线段 |
| 976 | `XLIST` | 部分实现 | Lists the type, block name, layer name, color and linetype of a nested object in a block or an xref. | 只读：列出块定义及成员数；实体 XDATA 不保留，不列出。 |
| 977 | `XOPEN` | 部分实现 | Opens a selected drawing reference (xref) in a new window. | 具名拒绝（`xopen.unsupported`）：本构建无外部参照编辑会话。 |
| 978 | `XPLODE` | 完整实现 | Breaks a compound object into its component objects, with specified properties for the resulting objects. | 块参照的一级 EXPLODE 分解 + `layer`/`color`/`linetype`/`lineweight`/`Inherit from parent block` 控制（共用 `plan_entity` 应用器）；`Inherit` 把 layer 0 与 `ByBlock` 按参照/参照图层解析；属性值丢弃、块定义 `ATTDEF` 作为普通实体产出（保值用 `BURST`）；一条事务/一步撤销；`transparency`/`ltscale`/未建模属性按名拒绝；非均匀放置/冻结层/XREF 按名拒绝 |
| 979 | `-XREF` | 部分实现 | From the Command prompt, manages drawings inserted as external references (xrefs). | 只读：外部参照导入溯源报告（`-xref.entry`/`-xref.summary`）；附着/卸载/重载/绑定未实现。 |
| 980 | `XREF` | 部分实现 | Starts the EXTERNALREFERENCES command. | 只读：外部参照导入溯源报告（`xref.entry`/`xref.summary`）；附着/卸载/重载/绑定/编辑未实现；本构建无选项板。 |
| 981 | `ZOOM` | 部分实现 | Increases or decreases the magnification of the view in the current viewport. | OBJECT（当前选择包围盒，含块展开）/nX/图纸空间 nXP/WINDOW/PREVIOUS 已实现；仅 DYNAMIC（交互式指针跟随缩放）具名未实现（`zoom.dynamic_not_implemented`） |

## 项目词表审计（合并自 `docs/autocad-command-coverage.md`）

> 本节是原「AutoCAD 命令覆盖审计」的内容，已并入本文；**状态以本文件上方总表为准**，
> 逐条能力边界以 `docs/compatibility.md` 为权威。原文件的 115 选择子 / 179 拼写是旧快照，
> 下列数字已更新到当前源码表（复核 2026-11-07）。

### 1. 「total」是什么，不是什么

仓库里**没有**任何**权威、可枚举的「AutoCAD 命令全集」**：没有 `acad.pgp` 解析器，没有
命令清单数据文件，也没有从 Autodesk 文档导入的表。本文把「total」拆成两个**可辩护**的量：

1. **我们的词表**（可精确计数，源码是唯一权威）：选择子表、测量选择子表、缩放步进表、
   带参数表、别名表。这些数**可以**说「全部通过契约测试」。
2. **官方 AutoCAD 2026 命令索引**（981 条，见上方全量清单）：这是本文的覆盖基准；
   状态逐条写入，但**不是**行为等价或验收。

> **禁止的读法**：不得把 `229`、`309` 或本文任何数字读成「已实现 AutoCAD 的 X%」。
> AutoCAD 的命令总数取决于版本、产品（完整版/LT/工具集）、是否含扩展与第三方；任何
> `222/981` 形式的百分比都只是**本清单的逐条计数**，不是兼容率。多少条名字有命令路径
> 与这些路径是否与 AutoCAD 等价，是两个问题。

### 2. 词表总量（每项都有 source of truth）

| 表 | 数量 | 源码位置 | 断言 / 说明 |
|---|---:|---|---|
| `COMMAND_TABLE` | **229** 个选择子 | `crates/cad-ui-core/src/session/commands.rs` | 与 `CommandId` 变体一一对应；`EXPECTED_COMMAND_COUNT = 229` 钉在 `crates/cad-ui-core/src/session/tests/tests_commands/command_vocabulary.rs`（并断言每变体在表中**恰好一次**、表长相等） |
| `MEASUREMENT_SELECTORS` | **5** | 同文件 | `DIST`/`MEASUREPOLYLINE`/`MEASUREANGLE`/`AREA`/`ID`；交互专用，没有自己的 `CommandId` |
| `ZOOM_STEP_SELECTORS` | **2** | 同文件 | `ZOOMIN`/`ZOOMOUT`（固定步进因子 `1.25` 与倒数） |
| `ARGUMENT_SELECTORS` | **65**（含通用 `ARGUMENT_SELECTOR`） | 同文件 | 接受命令行参数的基选择子；`ARGUMENT_SELECTOR` 是通用分发入口，其余按批分组 |
| `COMMAND_ALIASES` | **73** 行 | 同文件 | 别名 + 全词同义词；只收录**目标选择子真实存在**的拼写 |
| `admissible_names()` | **309** 个可输入拼写 | 同文件 | 229 + 5 + 2 + 73 = 309（无重名）。这是**拼写**数，**不是**命令数 |

> 这些数字是**当前源码表的长度**（复核 **2026-11-07**）。命令的**行为**数上限是
> `CommandId` 变体数（= 229），其中还有若干是**本项目自己的**名字（不是 AutoCAD 命令）。
> 表一变，本文的 `总计` 与本节都要跟着改；**权威是源码表与 `check-command-docs.py` 的实跑输出**，
> 不是手抄值。

**为什么不把 309 当命令数**：别名只是把输入**归一化**到同一个选择子（`normalize_command`），
不改变行为；`ZOOMIN`/`ZOOMOUT` 与各测量选择子不携带 `CommandId`。

### 3. 本项目自己的名字 / 同名不同义

**本项目自己的名字**（AutoCAD 无同名，或同名不同义），不计入 AutoCAD 覆盖：
`RESETVIEW`、`SWITCHBACKEND`、`SWITCH2D3D`、`STANDARDVIEW`（AutoCAD 的 `VIEW` 是命名的视图管理）、
`MODE`（Viewer/Work）、`RESOURCES`、`DIAGNOSTICS`、`SPACE`（模型/图纸空间切换）、
`SELECTINBOX`、`SELECTSIMILAR`（v1 仅按几何类型）、`CONFIRM`/`CANCELMEASURE`、`GRIPSTRETCH`、
`HOVERPREVIEW`、`HATCHPOINT`（AutoCAD 的 `HATCH` 走内部点提示；本仓库把它拆成独立选择子）、
`TOGGLELAYER`/`SETLAYERS`/`RESTORELAYERS`/`SETACTIVELAYER`/`CREATELAYER`/`RENAMELAYER`/
`DELETELAYER`/`SETLAYERPROPERTY`（AutoCAD 的对应物是 `-LAYER`/`LAYER` 子选项，语义不同）、
`SETENTITYPROPERTY`、`MEASUREPOLYLINE`/`MEASUREANGLE`（AutoCAD 的 `PLINE` 现在是绘制命令，
`ANGLE` 不是 AutoCAD 命令）、`AREA OBJECT`（AutoCAD 的 `AREA`→`Object` 提示的**选择式**变体）、
`POLYGON CIRCUMSCRIBED`（`POLYGON` 的外切构造，独立多词选择子）。

**同名不同义**（不计覆盖）：
- `TRACE`：AutoCAD 2026 是**协作追踪**（打开/管理 trace）；本仓库同名命令是**旧式宽线带**。
  （`MEASURE` 已于 2026-12-19 按官方语义真实化，从本清单移出：`MEASURE <interval>` 沿当前选择的
  一条曲线按弧长间距放 `POINT`；块放置仍未实现，故为部分实现。）

### 4. 命令边界审计（旧表迁移）

> 下表保留旧审计的逐条边界，状态已按当前主表更新；新增批次的完整边界见上方索引与
> `docs/compatibility.md`。

#### 4.1 绘制

| AutoCAD 名 | 状态 | 界 |
|---|---|---|
| `LINE` | 实现 | 连续直线链（至少 2 点，可继续加点，Enter 结束）；两点开口仍产一个 `LINE`，更长或 `C` 闭合的捕获按段各产一个 `LINE`，整批一条事务/一步撤销；`C`/`U` 在下一个点提示路由到活动捕获；typed `#x,y`/`@x,y` 精确落点；退化/共线/非有限拒绝；预览为红色 |
| `CIRCLE` | 实现 | 圆心 + 半径点；**`2P`/`3P`/`D`/`Ttr` 已实现（多词 canonical）**：`CIRCLE 2P` 直径两端点、`CIRCLE 3P` 三点外接圆（复用 `arc_parameters`）、`CIRCLE D` 圆心 + **直径距离**（半径 = 距离/2）；`CIRCLE TTR` 两个拾取对象 + typed 半径，目前只解两个 `+Z` `LINE` 的相切圆，其它对象/平行/缺半径按名拒绝；typed 半径在圆心拾取后直接完成圆 |
| `ARC` | 实现 | **三点弧**；无 起点-圆心-端点 / 起点-圆心-角 / 连续弧 |
|  `PLINE` | 实现 | `Geometry(Polyline)` 接受 bulge 弧段与 Close；**统一宽度**由 `polylineWidth` 工具参数或 `Geometry(Polyline)` 自带 `width` 写入（0=细线），表示层按 ±w/2 实心带宽绘制；逐段 start/end 锥形宽度未建模；交互逐顶点 Undo 未建模 |
| `RECTANG` | 实现 | 两对角点 → 闭合 4 顶点 LWPOLYLINE；无 `Chamfer`/`Fillet`/`Width`/`Elevation`/`Rotation`/`Area` |
| `POLYGON` | 实现 | **内接于圆**、边数 3–1024；无 `Edge` 分支、**无外切模式** |
| `ELLIPSE` | 实现 | 轴端点法**整椭圆**；无 `Arc`/`Center` 法/`Rotation`/`Isocircle` |
| `POINT` | 实现 | **单次放置**；显示走 `$PDMODE`/`$PDSIZE`（基础 `0`–`4`，周边 `32` 圆/`64` 方/`96` 两者，线段近似）；无 `Multiple` 重复放置 |
| `SPLINE` | 实现 | fit 点法（≥4 点）→ 三次/clamped/chord 插值 NURBS；无 `CV`/`Knots`/`Degree`/`Close`/`Tangency`/`Object` |
| `POLYLINE` | **未实现** | 旧式 heavy 2D 折线实体（`AcDb2dPolyline` + 顶点子实体）。我们**只创建 LWPOLYLINE**；别名到 `PLINE` 会**凭空发明语义**，故不做；不在官方 981 索引，故不影响总计 |
| `XLINE`（含 `RAY`） | **实现（有界创建，2026-11-01；导入有有界降级）** | **命令**：两点（base/through）经 `clip_segment_to_xy_rect` 裁到模型包围盒（外扩 5%、至少 1.0）或默认 1000 单位盒，生成一条有限 `Line`、type-key `AcDbXline`/`AcDbRay`，同时在同一步保存构造记录 `{base, 单位 direction, ray}`（`.ymodel` minor 132）；**不是无限几何**（显示/拾取/测量仍按有限段），导出按构造记录写回真实 DXF/DWG `XLINE`/`RAY`（`Exact`），只有无记录的旧档/未携带记录的复制路径回退写 `LINE` 并报 `export.xline_not_written`/`export.ray_not_written`。库里**没有无限直线几何**：导入期把 XLINE/RAY 压成**有限 `SemanticGeometry::Line`**，裁到**运行中的模型包围盒**（盒每边外扩对角线 5%、至少 1.0）⇒ 裁多长**取决于导入顺序**（先出现什么几何，盒就是什么）；还没有任何几何时用**默认 1000 单位盒**。判定：方向退化 → `Opaque` + `Partial`；裁不到盒内 → `Opaque` + `Partial`；否则 `Line` + **`Partial`**（原因是具名常量 `support::XLINE_SEGMENT_REASON` / `XLINE_DEFAULT_BOX_REASON`，并额外记一次 `import.construct_line`）。**导出**在带构造记录时写真实 DXF/DWG `XLINE`/`RAY`（base/direction 从记录恢复，`Exact`）；无记录时写有限 `LINE` 并报 `export.xline_not_written`/`export.ray_not_written`（`Converted`）；显示仍是裁剪后的有限段，真正无限几何仍不存储。**规模**：命令 **M**（建在既有有界切片上）；真正的无限几何 **L / ADR 级**（见 §5） |
| `HATCH` | 部分 | **两个入口（2026-11-01）**：`HATCH` **先选闭合边界实体**（2026-12-13 起启动后仍可点击/框选追加边界，Enter 创建）；`HATCHPOINT` **按内部点**（本项目选择子；在可见的**整实体闭合** `Circle` / 完整 `Ellipse` / 闭合 `Polyline` **以及可见 `LINE`/`ARC` 边链**中取**最小包含边界**，嵌套环作岛屿；`LINE`/`ARC` 用平面半边面行走、弧存**精确 bulge**；不用当前选择、只认 `+Z` 同标高、仅模型空间；种子存 `seeds`/组 98）。填充类型 `0` 实体 / `1` 用户自定义 / `2` 预定义 / **`3` 渐变（2026-10-27）**；预定义图案**恰好** `ANSI31`/`ANSI32`/`ANSI37`（工具选项面板**按名**选，线上传 1 基索引）。**渐变创建**：双色两站（`stop 0.0` = `hatchGradientColorA`、`stop 1.0` = B），kind 只有 `LINEAR`/`SPHERICAL`（**从不**写 `CYLINDER`），角度**通道给度、实体存弧度**（一次 `.to_radians()`），颜色是 **ACI 整数 `1..=255`**（`0` 是 ByBlock 占位、无 sRGB，按名拒绝），默认 1 红 / 5 蓝；实体写 `HatchGradient::TwoColor { reserved: 0, shift: 0.0 }` + `pattern_type = Predefined`（`76=1`，**未查证的 vendor 约定**）。**界**：`SPHERICAL` 在矩形/圆这类「边界顶点同半径」的形状上**烘焙成平色/椭圆感、不是径向**（按三角化顶点取值）；只有 ACI 调色板（无真彩、无名/色簿）；stop 颜色下游还会被实体/图层 tint 乘；**无单色/tint 变体、无逐站命名**。内部点求边界已实现（`HATCHPOINT` v1，见上）；`.pat`/`76=2` 已实现（见主表）；关联性（第九十五轮 min64 记录 + 2026-12-21 S5 边界编辑自动重建/退化，见主表 `HATCH` 行）；无实时预览 |
| `MLEADER` | 部分 | 单簇/单线；旧 4 坐标 2 顶点或 `PATH` 2..=64 顶点；`PATHTYPE LINE|SPLINE`（显式选项写逐线 `170`+覆盖位 1，省略按样式，Standard 默认直线；`SPLINE` 由顶点生成 NURBS，`INVISIBLE` 仅样式导入不绘制）；**交互工具（R61）为开放捕获**：arrow → 若干折点 → 最后一点为 landing（最少 2 点，普通两击与旧 2 顶点路径一致；创建预算 2..=64、连续重合/离面按既有名拒绝零写入），提交注释文字完成；`LINE`/`SPLINE` 按解析样式（交互无 `PATHTYPE` 选项）；无交互 `Options`；狗腿/箭头/字高取 `Standard` 样式表（常量为债务） |
| `TEXT` | 实现 | **单行**、1024 字符上限、**拒绝换行**；不解释 MTEXT 控制码（逐字存储）；**旋转取会话参数 `textRotation`**（通道**度**、任意有限、**不 wrap**、默认 `0`，创建时**一次** `.to_radians()` 存弧度；载荷本身没有旋转字段） |
| `MTEXT` | 部分 | **两角宽度模型** + 终端文本；**旋转取 `textRotation`**（同上，度→弧度一次）、**附着取 `mtextAttachment`**（闭集 `1..=9` 的 3×3 网格：`1..=3` top / `4..=6` middle / `7..=9` bottom，每行左/中/右——`h = (code−1) % 3`、`row = (code−1)/3`，**永不产出 `TextAlignV::Baseline`**；默认 `1` 左上），越界 code 与非有限旋转**按名拒绝**、不钳制；**仍未实现**：行距、分栏、背景填充、绘制方向、绘制流程内 MTEXT 对话框 |
| `TEXTEDIT` | 部分 | 拾取一个文本 → **预填当前串** → 整串替换；无光标级编辑、不解析 MTEXT 标记（MLEADER 三条入口已接） |

| `REVCLOUD` | 部分 | **2026-12-06 更新**：新增 typed 坐标构造 `RECT|RECTANGULAR <x1,y1> <x2,y2> [ARC <n>]`、`POLY|POLYGONAL <x1,y1> ... [CLOSE] [ARC <n>]`、`FREEHAND <x1,y1> ... [CLOSE] [ARC <n>]`（见主表）。既有 Object 模式接受开放/闭合 LWPOLYLINE、CIRCLE、整/部分 ELLIPSE 与 SPLINE，bulge 路径按段采样；`ARC <n>` 与 `REVCLOUDPROPERTIES` token 均被消费。**未实现**：`Calligraphy`（多段线无样式字段，架构级）；交互绘制/对象拾取提示属全局交互范围。 |

| `TRACE` | **同名不同义（不计入）** | AutoCAD 2026 的 `TRACE` 是**协作追踪**（打开/管理 trace）；本构建同名命令是**旧式宽线带**（闭合 4 顶点 LWPOLYLINE），语义不同，**不计入覆盖** |

#### 4.2 标注

| AutoCAD 名 | 状态 | 界 |
|---|---|---|
| `DIMLINEAR` / `DIMALIGNED` | 实现 | **三点流程**（两原点 + 尺寸线位置）；**非关联**；无文字覆盖；当前样式恒为 `Standard` |
| `DIMRADIUS` / `DIMDIAMETER` | 实现 | **实体拾取圆弧/圆** + 位置；组 40 写 `0.0`（引线延长未建模）；弧的引线点落在**整圆**上、不钳到扫掠范围；R58 起记录有界源关联（`.ymodel` minor 124），源编辑同事务重建，DXF/DWG 导出丢弃关联 |
| `DIMANGULAR` | 完整实现 | 两线形式、**三点形式**与 **+Z `Arc`/`Circle` 方法**都由同一交互工具捕获（首步「选弧/圆/线或给顶点」的混合步决定形式；另一种捕获按 `dimangular.capture.mixed` 拒绝）；Arc/Circle 从曲线派生三点形式的点；拾取范围 `Line`/`Arc`/`Circle`，折线与离面弧/圆按名拒绝；退化/共线/弧位置在顶点按名拒绝；一条事务/一步撤销 |
| `DIMORDINATE` | 实现 | 特征点 + 引线端点；自动 X/Y 规则为**我们的规则**（`\|Δy\| > \|Δx\|` ⇒ X） |
| `DIMCENTER` | 实现 | 产出**普通 `LINE` 几何**，**不是** DIMENSION 实体；`DIMCEN = 0` ⇒ 0 实体 + 具名诊断 |
| `DIMBASELINE` / `DIMCONTINUE` | 实现 | **显式拾取基准线性标注**（零跨命令状态）、N 点 + Enter、**一条事务/一步撤销**、`DIMDLI` 行距；**仅线性基准**、**不写 `DIMCONTINUEMODE`**、非关联、无文字覆盖 |
| `DIMSTYLE` | 完整实现 | `LIST`/`CURRENT` 报告存储行；`SET <name>` 写会话当前样式（只影响**新**建标注）、`NEW <name>`（以**存储的** `Standard` 或指定基准为模板）、`RENAME`、`DELETE`、`MODIFY <var> <value>` 都真写样式表（`apply_dim_style_change`，一条记录/一次修订；重拼写为权威空操作；`Standard` 不可删）；被已存标注快照引用的行不可改名（`dimstyle.in_use`）；**非追溯**（ADR-0017）：既有标注保留解析快照并在诊断中说明；行内没有的字段按名拒绝；SAVE→OPEN 往返有测试 |
| `DIMEDIT` / `DIMTEDIT` / `DIMOVERRIDE` / `DIMBREAK` / `QDIM` / `DIMSPACE` | **部分** | `DIMEDIT` 文字覆盖/复位、`DIMTEDIT` 文字移动/旋转/复位、`DIMOVERRIDE` 实体快照变量、`QDIM` 直线 v1、`DIMSPACE` 等距重排是真实写路径（一条事务/一步撤销）；`DIMBREAK`（R60）在 `cad:Dimension.breaks` 记录固定宽断口并真实断开尺寸线/尺寸界线（minor 127；R62 起断口记录交叉源 `sources`（minor 131），源移动/编辑时同事务重算，静态断口不重算）。逐条见上方索引 |
| `DIMJOGLINE` | **部分** | `ADD <x> <y>`/`REMOVE` 在 `cad:Dimension.jog` 记录折弯位置与高度并进入合成几何（R60，minor 127）；仅线性/对齐标注；测量/文字不变 |
| `DIMARC` / `DIMJOGGED` | **已部分关闭（R56/R58）** | `DimensionKind::ArcLength`/`LargeRadial` 域字段 + 创建/测量/合成显示 + acadrust `ARC_DIMENSION`/`LARGE_RADIAL_DIMENSION` DXF/DWG 往返（见上）；R58 选中来源形式为有界关联（`.ymodel` minor 124 `assoc`，源编辑同事务重建）；仍缺交互式拾取/提示 |
| `DIMDISASSOCIATE` / `DIMREGEN` / `DIMREASSOCIATE` | **完整实现** | R59：三条都是真实写（`DIMREGEN` 重建全部关联维度/源失效仅清关联、`DIMDISASSOCIATE` 清所选关联记录、`DIMREASSOCIATE` 挂载并重建），各一条事务/一步撤销、Work-only；完整关联对象图/反应器仍属 ADR 全局范围 |
| 关联性（`DIMASSOC`） | **有界实现** | `DIMASSOC` 0/1/2 系统变量（默认 2，根偏好 `dimAssoc` 持久化；`SETVAR`/`SYSVDLG` 读写）：2 允许创建时记录有界 CIRCLE/ARC 关联（R58），0/1 创建不关联（0 的“分解为图元”未实现，具名 `dimassoc.unsupported`；1 报 `dimassoc.non_associative`）；已有记录、源编辑自动重建/降级与显式 `DIMREASSOCIATE` 不变；导出不写 `ACAD_DIMASSOC`（`export.dimension.association_dropped`） |

#### 4.3 修改

| AutoCAD 名 | 状态 | 界 |
|---|---|---|
| `MOVE` | 实现 | 平移选择；不可变换几何（`Shape`/`Opaque`/`Compound`…）整条拒绝；`SPLINE` 可平移（NURBS 仿射不变） |
| `COPY` | 实现 | 按位移复制、新 id；样式覆盖无法复制时记 `drawing.copy.style` |
| `ROTATE` | 实现 | 绕基点旋转（相似变换）；选择含 `MultiLeader` 时**仍可旋转**（缩放则整命令失败，见 `SCALE`） |
| `SCALE` | 实现 | **均匀**缩放；非均匀拒绝；`MultiLeader`/`TEXT` 等按类拒绝 |
| `MIRROR` | 完整 | 镜像并**新增副本**（保留原件）；含 `Arc`/`Ellipse`（含椭圆弧）、`Text`/`MTEXT`（`MIRRTEXT=0` 可读 / `=1` 字形镜像位 + 半转）、`Dimension`（`MIRRTEXT=1` 同时标记测量文字）；`Shape`/`Opaque`/`MultiLeader` 与块定义成员按名拒绝（无镜像表示） |
| `TRIM` | 部分 | 目标 LINE/ARC/CIRCLE/SPLINE/**ELLIPSE（含椭圆弧）**/**LWPOLYLINE（开放/闭合，bulge 保留为精确子弧）**；拾取投影所在的段保留（本项目 TRIM 语义，见 `docs/drawing-edit.md` §3）；边界折线/样条采样；**INSERT/HATCH/MESH/OPAQUE/COMPOUND 目标与 EXTEND 的 POLYLINE 目标按名拒绝** |
|  `EXTEND` | 部分 | 目标 LINE/ARC/**ELLIPSE（含椭圆弧）**/**开放 SPLINE（沿端点切线直线延伸：追加 degree+1 共线控制点与新端节点，C0/G1，不重拟合、不改源参数化）**；弧可超过半圈（至整圈前）；闭合样条/非钳制端点/无前方交点/非共面边界具名拒绝；CIRCLE/整椭圆/折线/INSERT/HATCH 目标按名拒绝 |
| `BREAK` | 部分 | 两点打断：**第一次拾取实体同时是第一断点**，第二点确定移除区间；`LINE`/`ARC`/`CIRCLE`/`SPLINE` 走同一 `TargetCurve` 精确子曲线；`CIRCLE` 变 `ARC`（补集），源实体保留为第一段、第二段新 id，一条事务/一步撤销。**按名拒绝**：`LWPOLYLINE`/其它种类、两点同参数（`break.zero_span`）、整条曲线（`break.whole_curve`）、拾取投影出界（`break.pick_outside_span`）、块成员/子元素、非模型空间。**无 `F` 第一点覆盖、无多段打断** |
| `DIVIDE` | 部分 | **选择式**：恰好 1 条 `LINE`/`ARC`/`CIRCLE`/**直线段** `LWPOLYLINE`，按**等弧长**放置 `POINT`；开放曲线 `N−1` 个、闭合曲线 `N` 个（含起始参数）；`divideSegments` 2–1024；源保留、一条事务/一步撤销。**按名拒绝**：`SPLINE`/椭圆/含 bulge 折线（`divide.bulged_segment`）/非有限或零长/选择数≠1 |
| `LENGTHEN` | 部分 | **选择式**：恰好 1 条 `LINE`/`ARC`；`lengthenMode` `0` Delta / `1` Percent / `2` Total + `lengthenValue`，改**末端**长度（`LINE` 的 end、`ARC` 的 sweep），实体 id/图层/空间/draw order/`type_key` 保留；一条事务/一步撤销。**按名拒绝**：`CIRCLE`/`LWPOLYLINE`/`SPLINE`/其它、非正新长度、ARC 超过一整圈、选择数≠1。**只改末端、无逐端拾取**（声明的 v1 偏离） |
| `SCALETEXT` | 实现 | **选择式**：一个或多个 `TEXT`/`MTEXT`；`scaleTextFactor` 有限 **> 0**，字高乘该值，MTEXT 的 `wrap_width: Some(w)` 同步乘；位置/旋转/对齐/样式逐位保留；混合/非文本整命令拒绝；`1.0` 为具名 no-op；一条事务/一步撤销 |
| `OFFSET` | 部分 | `LINE` / `CIRCLE` / `ARC` / `LWPOLYLINE`（直线段**与含弧段**，后者 2026-10-28）；`ARC` 与 `CIRCLE` 共用 `\|p−c\|` 半径模型。**弧段同心**（`R' = R − s·sign(sweep)`；`R' <= tol` ⇒ `offset.arc_collapsed`，不删除不混合）；接点 = miter（line/line）/ 最近解析交点（line-circle、circle-circle；0 或两个等距 ⇒ `offset.join_failed`），相切闭式；弧 start/sweep 由接点重导并过 `bulge_arc_geometry`（`offset.arc_mismatch`）；闭合环含 wrap 角、开口弧端不封口。**按名拒绝**：`arc_collapsed`/`join_failed`/`ambiguous_plane`/`arc_mismatch`/`bulge_segment`（只剩非有限或不可构造）/`collapsed`/`non_planar` 与 `ELLIPSE`；**不做**弧段删除与邻居混合；**无全局自交修剪**；弧增长上限 `\|new\| <= \|old\| + π` |
| `ARRAYRECT` / `ARRAYPOLAR` | 部分 | **独立副本**（非关联，有意偏离）；无 `Path`/`Levels`/`Total`/角度间隔输入/关联编辑；极坐标角度步长 `i·fill/items` 是**我们的规则**（与 AutoCAD 的 `fill/(items−1)` 不同，已测试） |
| `STRETCH` | 部分 | 恒**交叉窗口**；逐顶点（折线）/控制点（样条）；`TEXT` 与 `MultiLeader` **整命令拒绝**；`HATCH` 部分拉伸（折线/直线边环按窗内顶点、整圆按圆心、非 LINE 解析边具名拒绝；关联 HATCH 由 R56 源重建，不双重移动）；块参照只**刚性平移插入点**、不逐成员拉伸 |
| `ALIGN` | 部分 | **两对点**（平移 + 旋转 + 可选均匀缩放）；无 3 对点 3D 对齐、无非均匀缩放、无「1 对点移动」 |
| `EXPLODE` | 完整 | **一次一层**；`LWPOLYLINE`→线段+`ARC`、`INSERT`→直接成员（嵌套保持引用）且非均匀放置走可精确表示子集、`Dimension`/`MultiLeader`/`Hatch`/`Compound`→派生显示子项；`EXPLMODE`/`EXPMODE` 会话开关（默认 1）真实门控非均匀 `INSERT`（0 时按 `explode.expmode_off` 写前拒绝）；一条事务/一步撤销 | `TEXT`/`SPLINE`/`SHAPE`/`OPAQUE`/`IMAGE`/`MASK`/`MINSERT`/`XREF`/`Table` 与遗留 `Compound` 键按名拒绝；箭头是 `MESH`；非均匀块中不可精确表示的成员按名拒绝 |
| `JOIN` | 部分 | **仅**共线首尾相接 `LINE` 或同心相续 `ARC`；折线/样条/圆、需桥接空隙、跨图层/空间 ⇒ 按名拒绝 |
| `ERASE` | 实现 | 空选择拒绝；撤销恢复渲染属性与动态可见性 |
| `CHAMFER` | 部分 | **两线形式**：两条独立直线、两距离按拾取顺序施加；无 `Angle` 方法/`Multiple`/`Trim` 开关。**Polyline 模式是独立选择子** `CHAMFER POLYLINE`（2026-10-28，选择式、恰好 1 条开放直线段 `+Z` LWPOLYLINE；`chamferDistanceA` 沿**入边**、`B` 沿**出边**——**我们的规则**） |
| `FILLET` | 部分 | **两线形式**：两条独立直线 + 半径（`R=0` 只修角点）；平行线**显式拒绝**（不自动调半径）；无 `Multiple`/`Trim` 开关。**Polyline 模式是独立选择子** `FILLET POLYLINE`（2026-10-28，选择式、同上形状；半径取 `filletRadius`、每个内顶点加圆弧；`R ≤ 0` 按名拒绝、**不做** AutoCAD 的自动缩半径） |
| `MATCHPROP` | 部分 | **选择式**（AutoCAD 特性刷的文档化变体：首个选中为源）；只转移 `layer`/`color`/`linetype`/`lineweight`/`transparency` 五项；**无 Settings 子集**；文字样式/标注样式/填充图案一律**不**转移 |

| `SELECTSIMILAR` | 部分 | **v1 仅按几何类型（2026-11-07）**：把可见模型空间中与当前选择**同 `SemanticGeometry` 变体**的拾取项**并入**现有选择（保留顺序，不替换）；复用 `SELECTALL` 的可见目录与预检。**未实现**：layer/颜色/线型/线宽/透明度等属性匹配、图纸空间/块内选择、`SELECTSIMILAR` 的 Settings 子集 |

#### 4.4 块 / 外部参照 / 发布

| AutoCAD 名 | 状态 | 界 |
|---|---|---|
| `INSERT`（**读取**侧） | 实现 | 块定义与实例分离、实例展开几何（嵌套有界，保留 instance path）、可拾取、插入点夹点可拖（仅 `native-below` 宿主） |
| `INSERT`（**创建**侧） | **实现（v1，2026-11-01）** | **点-后-名**：先拾取插入点，再输入**本图已有块**的名称（终端文本通道）；`T(插入点)·T(−块基点)`，type-key `AcDbBlockReference`，活动图层/模型空间，一条事务/一步撤销。**无块表写入**（只读块定义 + 名称/基点元数据）；**无**块选择器/palette、比例/旋转/属性值/动态块参数；未知名称/缺元数据/空名/换行/非有限点按名拒绝。`BLOCK`/`PASTEBLOCK` 已实现 v1；`WBLOCK` 已实现 typed 写块/整图/选择集导出（见 WBLOCK 行） |
| `BLOCK` | **实现（v1，2026-11-01）** | **选择 → 基点 → 名称**（终端文本）：选中模型空间顶层实体写入新块定义并移入 `SpaceId::Block`，几何**逐位保留**、只改空间；元数据存基点；参照为 identity `T(基点)·T(−基点)`，后续 `INSERT` 仍按 `T(I)·T(−基点)`；**一条事务/一步撤销**，块级 undo 补丁；参照 draw_order = 成员最大 draw_order、参照在活动图层。**v1 上限**：无 ATTDEF/ATTRIB、动态块参数、retain/delete 选择、块选择器；重名（精确/ASCII 大小写不敏感）拒绝；实例路径/子元素/图纸空间/块成员拒绝；名称非法字符/空/换行拒绝 |
| `WBLOCK` | **部分实现（typed 三种形态；裸形式仍拒）** | `WBLOCK`/`-WBLOCK` typed：`<block-name> <path>` 写独立块文件（闭合块定义+嵌套块+成员实体/渲染属性/ATTDEF+用到的图层/样式/线型/标注/引线/比例行+块基点 INSERT）；`* <path>` 把当前整图经 connector 导出管线（`ExportRequest`/`ConnectorRegistry`、宿主 `ExportOptions`、`ExportSpace::Model`）写成独立 DXF/DWG；`SELECT <path>` 把当前选择集（模型空间顶层整实体）连同渲染属性/ATTDEF、依赖图层/样式表与选中 INSERT 可达块定义（含嵌套）写成独立 DXF/DWG。三者均不修改文档/不升修订/不入历史；未知块/嵌套块/非法块名/空选择/纸面/块成员/子元素/跨文档/坏路径/扩展名按名 `wblock.*` 零写入；无文件系统 `unsupported-runtime: wblock`；DWG 为实验性有损 writer；均经宿主 named-file 写通道。裸 `WBLOCK`/`-WBLOCK` 保留原 `wblock.unsupported`/`-wblock.unsupported`；交互式 Insertion base 与对话框未实现 |
| `XREF` | **部分实现（只读报告）；只读导入期合并 v1** | `XREF`/`-XREF`/`EXTERNALREFERENCES` 只读报告 `drawing.external_references()` 中的导入期溯源行（`xref.entry`/`xref.summary` 等），`EXTERNALREFERENCESCLOSE` 是具名 no-op（无选项板）。**仍无**附着/卸载/重载（RELOAD）/绑定（BIND）/编辑/xref 编写，也无 External References 选项板。打开图纸时按路径策略读取并合并被参照图纸的模型空间到宿主 xref 块，图层 `xref\|layer`、块 `xref$0$name` 命名空间，状态见 `docs/xref.md`。浏览器无文件系统 ⇒ 显式 `browser-unavailable` 提示，**不 fetch/不猜**；另存为原生 xref 导出（`docs/xref.md`）：写 xref `BLOCK_RECORD`（路径/未加载/overlay 标志）、`<xref>|name` 依赖线型与图层、放置 INSERT 不展开参照内容；无法表达的放置/缺路径/块名冲突按名报告（`export.xref_path_missing`/`export.xref_block_unavailable`/`export.xref_block_name_conflict`/`export.xref_insert_not_written`/`export.xref_insert_not_representable`/`export.xref_insert_missing`），不再整段丢弃（旧 `export.xref_content_dropped`/`export.xref_definition_not_written` 已移除） |
| `IMPORT` | **未实现** | 打开 DWG/DXF 是**打开管线**，不是 `IMPORT` 命令（无 `IMPORT` 选择子） |
| `PUBLISH` | **部分实现（R62 PDF/DSD 子集）** | `PUBLISH PDF`/`PUBLISH DSD` 当前文档子集已落地（≤64 页同步、每页 PLOTSETTINGS、只读、Viewer-legal）；缺 DWF/DWFx/BP3/多文档/图纸集/后台/日志/绘图仪与进度/取消 |

#### 4.5 图层 / 显示 / 开关

| AutoCAD 名 | 状态 | 界 |
|---|---|---|
| `LAYISO` | 实现 | 会话级显隐覆盖；keep = **所选实体图层 ∪ 当前层**（**我们的规则**）；**不写 DWG、不升 revision、不进历史** |
| `LAYOFF` | 实现 | 关闭选择所在图层，当前层除外；同样只是会话覆盖 |
| `LAYON` | 实现 | `RESTORELAYERS` 的**别名**（清空全部会话覆盖），不新增 `CommandId` |
| `LAYERP` | 实现 | 会话内**有界 16 步**快照环（仅真实改动前压栈）：**会话覆盖 + 层表属性**（off/frozen/locked/colour/linetype/lineweight/transparency/plottable）；属性经 `LayerPatch` 一条事务/一步撤销恢复，纯覆盖步不写库；重命名/删除/新增层不恢复（与官方一致）；**不持久化**（会话级） |
| `GRID` | 实现 | **仅显示栅格**开关（另需 `view.overlays.grid` 偏好为真才绘制）；不移动任何点 |
| `SNAP` | 实现 | 会话级**栅格捕捉**（F9，二维：X/Y 量化，`z` 原样）；默认间距 **10.0 图形单位**是**我们的选择** |
| `OSNAP` | 实现 | 对象捕捉开关；候选生成/最佳候选规则见 `crates/cad-host`（不在本文范围） |
| `ORTHO` | 实现 | 仅 XY 约束；约束顺序 **OSNAP → 栅格捕捉 → 正交**，与 AutoCAD 内部顺序不同（已记录的刻意偏差） |
| `PDMODE` | 部分 | `0`/`1`/`2`/`3`/`4` 已画；`32`/`64`/`96` 周边圆/方**已实现（2026-10-28）**：圆 = 16 段弦环、方 = 4 段，半径 = 标记半幅（比例是我们的选择，**未经 AutoCAD 核对**）；写图纸头、**不可撤销** |
| `PDSIZE` | 实现 | `>0` 绝对尺寸 / `0` 视口比例 / `<0` 视口高度百分比；非有限/超限回退 `0` 行为 + 诊断 |

| `MODEL` | 实现 | **payload-free（2026-11-07）**：等价于 `SPACE MODEL`，复用同一校验 + 自动取景；会话状态 only，无数据库写/历史/revision。Model 标签页现在直接派发 `MODEL`（图纸标签仍派发 `SPACE #<id>`） |
| `PLAN` | 部分 | **UCS 平面视图（2026-12-17）**：`PLAN`/`PLAN CURRENT|UCS` 按活动 UCS 对齐视图，`PLAN WORLD` 回到世界 XY；世界朝向走既有 `StandardView::Top` 2D 路径（已在 2D 时具名 no-op，不记 `ZOOM PREVIOUS`），倾斜/旋转 UCS 用与平面法向对齐的 3D 透视相机并报告 `plan.perspective_fallback`（无正交投影路径）；不写库 |

#### 4.6 剪贴板 / 视图 / 文件

| AutoCAD 名 | 状态 | 界 |
|---|---|---|
| `COPYCLIP` / `CUTCLIP` / `COPYBASE` / `CUTBASE` / `PASTECLIP` / `PASTEORIG` / `PASTEBLOCK` | 实现（**集群已实现**，`PASTEBLOCK` v1 于 2026-11-01 增补；仍非 OS 剪贴板） | **应用内**剪贴板：**不是** OS 剪贴板、不跨应用、替换文档即清空。**两个捕获形状**：`COPYCLIP`/`CUTCLIP`（`Ctrl+C`/`Ctrl+X`，**不记基点**；`COPYCLIP` 只读、Viewer 可用；`CUTCLIP` work-only）与 `COPYBASE`/`CUTBASE`（`Ctrl+Shift+C`/`Ctrl+Shift+X`，在预选择之上**再抓一个基点**存进剪贴板元数据；`COPYBASE` 只读、Viewer 可用；`CUTBASE` work-only，**先删除成功再提交剪贴板（含基点）**，失败的剪切不毁旧剪贴板）。**两个粘贴形状**：`PASTECLIP`（`Ctrl+V`，**单点插入点工具**，平移 `插入点 − 基点`，`base = clipboard_base.unwrap_or(世界原点)`，复用 COPY 的同一个 `cad_db` 变换——**不再是原坐标粘贴**）与 `PASTEORIG`（原坐标，忽略基点，等价改动前的 `PASTECLIP`）。所有权重走 `commands/accelerators.ts` → `admitCommandText` 的同一准入。**`PASTEBLOCK` 已实现 v1**（2026-11-01，`Ctrl+Shift+V`）：应用内剪贴板 → 自动命名 `PasteBlockN` 块 + 插入点参照；沿用剪贴板基点/世界原点；一条事务/一步撤销；块成员/图纸空间条目按名拒绝。`WBLOCK` 已实现 typed 写块/整图/选择集导出（见 WBLOCK 行）。 |
| `ZOOM` | 部分 | `ZOOM <factor>`（正十进制，锚定视口中心）、`ZOOM ALL`/`EXTENTS`（⇒ `FIT`）、`ZOOMIN`/`ZOOMOUT`、**`ZOOM WINDOW`（2026-10-28）**、**`ZOOM PREVIOUS`（2026-10-28）**；**`OBJECT`（2026-11-11）**：当前选择为输入；模型空间用 `drawing_pick_items` + `pick_world_bounds`（块成员/选中 INSERT 展开），图纸空间只接受可直接寻址的布局实体；空选择/无界/3D 视图/跨文档/不可寻址逐条具名拒绝（`zoom.object.*`），成功时用 FIT margin `1.05` 与同一条 rect→camera 规则，记一步 `ZOOM PREVIOUS`。**`nX`（2026-11-11）**：相对倍率，等价于同一 `ZoomAt`（视口中心）。**`nXP`（2026-11-11）**：图纸空间视口比例，`2XP` ⇒ `VPSCALE 1:2`、`1/50XP` ⇒ `VPSCALE 1:50`，实际写入走已有 Work-only `VPSCALE` 路径（一条事务/一步撤销），模型空间按 `zoom.xp.requires_paper` 拒绝。**`DYNAMIC` 仍具名未实现**（`zoom.dynamic_not_implemented`，不伪装）。**`WINDOW`**：两角框选经宿主 box-gesture 路径（逻辑像素、实心带、点击不选择），矩形退化/非有限**不派发**；**仅 2D 正交**（3D 按名拒绝 `zoom.window.requires_2d`），另有 `zoom.window.capture_busy`（其它捕获/模态 pan 占着指针）；拟合用 **margin `1.0`**（FIT 是 `1.05`，**我们的选择**）、同一条「较紧轴」规则，`view_mode` 保持 2D，**不进历史、不 bump `session.generation`**。**`PREVIOUS`**：**每视口**一条上限 **16** 的快照栈（最旧丢弃），在每个**离散**视图变化**之前**记录（FIT/`ALL`/`EXTENTS`（真的取景时）、`ZOOM <factor>`/`ZOOMIN`/`ZOOMOUT`/旧 `Points` 载荷缩放、`ZOOM WINDOW`、`STANDARDVIEW`（2D 下的 plan 视图是 no-op、不记）、`SWITCH2D3D`、`PROJECTION`、`RESETVIEW`）；**pan/滚轮缩放/orbit 拖动不记录**（**声明的偏离**）；空栈 ⇒ 非错误诊断 `zoom.previous.empty`。快照 = camera + view_mode + work_plane。语法只认**全词**（`ZOOM W`/`ZOOM PREV`/`ZOOM O` 拒绝），拒绝文案点名 「positive factor, ALL, EXTENTS, WINDOW, PREVIOUS, OBJECT, nX or nXP；DYNAMIC 未实现」 |
| `PAN` | 实现 | 视图平移（实时） |
| `VIEW` | 完整 | 命名视图 `SAVE/RESTORE/LIST/DELETE <name>`：持久化 `tables/views.json`（minor 18，相机 + 2D/3D 模式 + 保存的 2D 相机 + 工作平面 + 活动空间），上限 32（第 33 个按 `view.cap_exceeded` 拒绝）；SAVE/DELETE 一条事务/一步撤销；DXF/DWG `VIEW` 表经 acadrust 导入导出（高度↔比例有损但逐行报告）；无视图对话框/缩略图 |
| `ORBIT` | 部分 | `{yaw, pitch}` 载荷，**仅三维视图**；无连续/受约束 orbit 交互 |
| `PROJECTION` | 实现 | 透视/正交切换 |
| `OPEN` | 实现 | 打开 DWG/DXF（宿主提供能力时） |
| `NEW` | 实现 | 新建空图纸；宿主缺能力时显式 `command.unsupported` |
| `SAVE` | 部分 | **保存为原生 `.ymodel`**（无损、可再次打开）；导出其它格式用 `EXPORT`（扩展名决定写出器，DWG/SKP 为实验性，vendor **NOT VERIFIED**） |
| `PLOT` | 部分 | `PLOT` 是**矢量 SVG/PDF 导出**；无 CTB/STB 打印样式、无批量、无多布局发布；实体能力表里另记的「光栅 PNG（host readback）」是**既有出图通道**，不在本命令的默认路径里 |

| `AUDIT` | 部分 | **只检测（2026-11-07）**：逐实体调用 `cad_db::validate_entity`，输出 `audit.clean` 或 `audit.summary` + 每个 `audit.invalid_entity`；只读，无事务/历史/revision。**未实现**：AutoCAD 的「corrects some errors」修复半部；不修复、不删除、不改写任何实体 |

### 测量选择子（5 个；`MEASURE` 已改作官方放点命令）

| 选择子 | 状态 | 界 |
|---|---|---|
| `DIST` | 实现 | 2 点：距离 + 角度 + Δx/Δy/Δz；单点不足即拒绝。**没有** `DI` 别名，也不是 `MEASURE DISTANCE` 这种多词名字（那个名字不存在） |
| `AREA` | 实现 | **用户选点**闭合多边形面积；自交/非共面/少于 3 点拒绝；**无** `Add`/`Subtract`。**没有** `AA` 别名，也不是 `MEASURE AREA` |
| `ID` | 实现 | 单点拾取 → X/Y/Z + 空间 + 捕捉来源 + 精度；**故意跳过**栅格捕捉与 `ORTHO`（**我们的规则**）；不写库、无撤销步 |
| `MEASUREPOLYLINE` | 实现（**本项目选择器**） | N 点开放链长度，需 `CONFIRM` 收尾 |
| `MEASUREANGLE` | 实现（**本项目选择器**） | 3 点顶点角；纸空间 `ANGLE` 显式拒绝（`ANGLE` 只是**拒绝文案里提到的 AutoCAD 名**，不是本仓库的选择子，也不是别名） |
| `MEASURE` | 绘制（2026-12-19 起，官方语义） | `MEASURE <interval>` 沿**当前选择的一条**曲线按固定**弧长**间距放 `POINT`（弧长优先：`LINE`/`ARC`/`CIRCLE` 走共享 `TargetCurve`，`SPLINE`/`ELLIPSE` 反查弦长表，`LWPOLYLINE` 走逐段精确表）；开放曲线不在端点之外放点、余量保留，环形目标含起点 mark；每个 mark 是活动层模型空间新 `POINT`，源曲线保留，一条事务/一步撤销；裸命令 `measure.needs_interval`；`MEASURE B …` 不在文法内（块放置走 `DIVIDE`），**无块放置**。测量入口是 `DIST`（`CommandId::Measure`），与上表五个交互选择子不是别名关系 |

> **这张表没有 `（别名 …）` 单元是有意的**：`COMMAND_ALIASES` 里没有任何指向这五个交互选择子或
> `MEASURE` 的别名——`DI`/`AA`/`ANGLE` 都不存在。`scripts/check-command-docs.py` 的自检做两件事：① 本表第一列必须是准入名字；
> ② 全文里每一个被写成别名的反引号 token 都必须真在 `COMMAND_ALIASES` 里。两条都只防「再造名字」，
> 其余语义仍是**人工核对**。

---

### 5. 缺口清单与规模

规模口径（**粗估，不含验证成本**）：**S** ≈ 一个有界补丁（单模块、无新契约面）；
**M** ≈ 一个模块（新命令 + 载荷 + 测试 + i18n + 文档）；**L** ≈ 子系统 / 需要 ADR 决策。

| 缺口 | 规模 | 说明 |
|---|---|---|
| 协作 `TRACE`（trace/标记/评审模型） | **L** | 2026 的 `TRACE` 是协作追踪；本构建同名命令是旧式宽线带，**不计覆盖**，无 trace 模型 |
| `POLYLINE`（旧式 heavy 2D 折线实体）创建 | **M** | 需要写 `AcDb2dPolyline` + 顶点子实体；**不得**把 `POLYLINE` 别名到 `PLINE`（不在官方 981 索引） |
| `XLINE`/`RAY` 真正的无限几何 | **L** | 命令已实现（有界线段）；真正无限表示要新增几何变体，影响 validate/bounds/transform/渲染/选择/导出等约 14 处强制点 + 约 12 处兜底 |
| `WBLOCK` | **已部分关闭（R55）** | typed `WBLOCK`/`-WBLOCK <block> <path.dxf|dwg>` 写独立块文件（见上）；仍缺交互式 Select objects/Whole drawing/Insertion base 与对话框 |
| `XREF` 命令面 | **L** | 只读导入期合并 v1 + Wave 5 的 `XREF`/`-XREF`/`EXTERNALREFERENCES` 溯源报告已落地；仍缺附着/卸载/重载/绑定、xref 记录与路径往返、`XCLIP`/完整 `VISRETAIN` 与选项板 |
| `IMPORT` | **L** | 依赖 acadrust 格式能力与迁移策略；打开 DWG/DXF 走 `OPEN`，不是 `IMPORT` |
| `PUBLISH` | **已部分关闭（R62）** | `PUBLISH PDF`/`PUBLISH DSD` 当前文档 PDF/DSD 子集已落地（≤64 页同步、每页 PLOTSETTINGS、只读、Viewer-legal）；仍缺 DWF/DWFx/BP3/多文档/图纸集/后台/日志/绘图仪设备、DSD 外部 DWG 与 `[Target]`/选项应用、进度/取消 |
| `DIMSTYLE` 样式表写入与追溯语义 | **已关闭（2026-11-16）** | `apply_dim_style_change` 提供 post-import 单行写；`SET`/`NEW`/`RENAME`/`DELETE`/`MODIFY` 真写，被引用的行不可改名，`Standard` 不可删；ADR-0017 的「不追溯」写进每条诊断并有快照不变测试 |
| 标注 jog / break / 弧长 / 折弯 / 关联 | **M–L** | `DIMJOGLINE`/`DIMBREAK` 自 R60 为有界真实写（`cad:Dimension.jog`/`breaks`，minor 127）；R62 起 `DIMBREAK` 断口记录交叉源（`sources`，minor 131）并随源 MOVE/STRETCH/GRIP/ROTATE/SCALE/参数/约束编辑同事务重算（源 ERASE/不相交/不支持类型 → 移除 + 具名诊断；旧无源断口保持静态）；DXF/DWG 导出具名丢弃记录（不写 sources/ACAD_DIMASSOC）；`DIMARC`/`DIMJOGGED` 已由域字段 + 创建/往返关闭（R56）；`DIMREGEN`/`DIMDISASSOCIATE` 自 R59 为真实写；`DIMASSOC` 为有界实现（0/1 创建不关联、2 允许自动关联、显式 `DIMREASSOCIATE` 任意取值可关联）；完整对象关联图/反应器仍属全局范围 |
| HATCH 自定义 `76=2` / `.pat` 加载 | **M** | 需要 `.pat` 解析器 + 名称解析 + 缺失图案的显式拒绝；当前只有三项内置图案 |
| HATCH 关联性自动重建 | **已实现（S5，2026-12-21）** | 来源记录（第九十五轮，minor 64）之外，共享写入路径（MOVE/STRETCH/GRIPSTRETCH/ERASE/TRIM/EXPLODE、参数/约束更新、受控 API 编辑）在边界实体编辑后按后批边界自动重建关联 hatch 的 loop/plane/display，与源编辑同事务/一步撤销、redo 对称（`hatch.rebuilt`）；不可重建（缺失/不闭合/不支持类型/自交/退化）仅清 `assoc`、留旧几何与显示并报 `hatch.association_lost`；两边界弧环按创建路径精确拆分。仍无 GUI 反应器/实时联动（`HPGAPTOL` 已于第 60 轮实现） |
| OFFSET `ELLIPSE` | **已实现（2026-11-16）** | 等距偏移曲线不是椭圆，需要新偏移曲线类型或显式折线近似 |
| 布局/视口 post-import 写 API | **L** | `LAYOUT` 写形式、`VPORTS`/`VPCLIP`/`VPSCALE`/`LAYVPI` 目前是稳定具名拒绝；`VPMAX`/`VPMIN` 只是会话标记 |
| xdata 模型 | **L** | `XDLIST` 只读并报告 `xdlist.not_retained`；域不保留 xdata |
| 命名视图持久化 | **已实现（2026-11-24，minor 18）** | `VIEW`/`-VIEW`/`VIEWGO`/`NEWVIEW`（含 `WINDOW` 形式）写入 `tables/views.json`（相机/模式/保存的 2D 相机/工作平面/空间），跨保存/打开保留；DXF/DWG 表达有损并逐行报告。`VIEWBACK`/`VIEWFORWARD` 仍 partial（ViewCube、带相位 pinch、指针 drag 均已收口；无相位 pinch 与 wheel 不记历史） |
| 系统剪贴板 | **L** | 现为应用内剪贴板；不跨应用、替换文档即清空 |
| DWG 精确往返 | **L** | `EXPORT` 选 `.dwg` 的实验性导出有损/不完整（上游 `DwgWriter`），仅合成 self-roundtrip 证据 |
| `VIEWRES`/`VSCURRENT` 渲染器接线 | **S** | 目前只写会话 token；tessellation/visual-style 效果 NOT IMPLEMENTED / NOT pixel-verified |
| `SKETCH` 定时采样、`MSTRETCH` 多边形窗口、`MOCORO` 交互 gizmo | **S** | 当前只有 payload/窗口并集/单次变换路径 |

> 其它已知缺口：`MATCHPROP` Settings 子集、`ARRAY` 的 Path/关联编辑、非均匀缩放与镜像的文字/`MULTILEADER`（域限制，非命令层缺失）。
> 3D/实体/约束/表格/点云/渲染/发布类命令整体不在本清单的 2D 优先范围内。

### 6. 如何复跑这次审计

```bash
# 本项目词表 / 拼写 / 别名的真实数量（源码是唯一权威）
python3 - <<'PY'
import re
src = open('crates/cad-ui-core/src/session/commands.rs').read()
def rows(pat):
    m = re.search(pat, src, re.S)
    return re.findall(r'\("([^"]+)"', m.group(1))
table = rows(r'pub const COMMAND_TABLE: &\[\(&str, CommandId\)\] = &\[(.*?)\n\];')
meas  = rows(r'pub const MEASUREMENT_SELECTORS: &\[\(&str, MeasurementToolKind\)\] = &\[(.*?)\n\];')
zoom  = rows(r'pub const ZOOM_STEP_SELECTORS: &\[\(&str, f64\)\] =\s*&\[(.*?)\];')
args  = re.findall(r'^\s{4}([A-Z_]+_SELECTOR),$',
                   re.search(r'pub const ARGUMENT_SELECTORS: &\[&str\] = &\[(.*?)\n\];', src, re.S).group(1), re.M)
aliases = [a for a, _ in re.findall(r'\("([^"]+)",\s*"([^"]+)"\)',
           re.search(r'pub const COMMAND_ALIASES: &\[\(&str, &str\)\] = &\[(.*?)\n\];', src, re.S).group(1))]
names = list(dict.fromkeys(table + meas + zoom + aliases))
print(len(table), len(meas), len(zoom), len(args), len(aliases), "admissible:", len(names))
PY
# 期望：229 5 2 65 73 admissible: 309

# 钉住选择子数量的契约
cargo test -p cad-ui-core --locked command_normalization_covers_every_variant
cargo test -p cad-ui-core --locked admissible_names_cover_the_vocabulary_exactly_once

# 名字门禁：本文「测量选择子」一节 + docs/shortcuts.md §2/§2b
python3 scripts/check-command-docs.py        # 一致 → 0 / mismatch → 1 / 读不出结构 → 2
python3 scripts/test-check-command-docs.py   # 自测：注入伪造 canonical/别名必须退出 1
```

复跑时**必须**同时读 `docs/compatibility.md` 的「绘制/编辑命令」「创建命令」「编辑命令」
「DIMENSION 族」四节：本节的边界表只是索引，不重述全部拒绝码。

**守门范围**：`check-command-docs.py` 只守**名字**（`shortcuts.md` §2/§2b 与本文测量选择子
一节的准入名/别名提法）。本文边界表的语义（部分/实现的界）仍是**人工按源码核对**，没有机器守卫。

### 7. 本审计**不**主张的事

1. **不**主张任何「AutoCAD 兼容率」或百分比（见 §1）。
2. **不**主张同名命令行为等价：多处已标「我们的规则」「未查证」「有意偏离」
   （极坐标阵列角度步长、`MIRROR` 保留原件、`ARRAYPOLAR` 独立副本、`DIMORDINATE` 自动 X/Y、
   HATCH 预定义图案值为**我们的转录**）。
3. **不**主张真实图纸/真实窗口/真实 GPU 验证；除个别历史有界运行（见各 ADR 的实施补充）外，
   证据是**契约测试与源码结构**。
4. **不**把「未实现」读成「永远不做」：缺口规模只是工作量分类，不是排期承诺。
