# BIM 域 R16：全局参数、剖面框、范围框裁剪、房间标记、注释工具面板（2026-12-30，总第 323 轮）

本轮 6 个子代理并行（`r16-globalparams`、`r16-globalparamsui`、`r16-annotationtoolsui`、`r16-sectionbox`、`r16-scopecrop`、`r16-roomtag`），`r16-registry` 统一接线。用户可见文案不出现产品名/开发说明；UI 参考官方 2026 帮助页截图（仅 `/tmp` 对照，不复制资源）。

## 1. 本轮新增能力

| 能力 | 行为摘要 |
|---|---|
| 全局参数 `GLOBALPARAM ADD|SET|DELETE|LIST` | 新文档表 `tables/global-parameters.json`（单行 `[{name,formula,value}]`，按 name 排序、1..=128 行、严格 codec；name 标识符 `[A-Za-z_][A-Za-z0-9_]*` 1..=64；formula 1..=256 无控制；value 有限且加载时按公式重算校验容差 1e-9）；`.ymodel` 写 minor **108→109**（表条目 55→56、gate、低 minor 带表拒绝、top-tier 链 GLOBAL_PARAMETERS=109→VIEW_FILTERS=108→…）。公式语言：十进制数（可 `.5`/`42.`，无科学计数/函数/单位/字符串）、`+ - * /`、括号、一元 `+`/`-`、按精确名字引用其它全局参数；f64 计算，中间/最终值有限且 `|v|<=1e12`；语法/未知引用/循环（含自引用）/除零/超界分别报错。命令：ADD 已存在拒绝、SET 不存在拒绝、DELETE 被引用时拒绝、LIST/裸只读；每次变更全量重算，任何失败零写入；相同 SET no-op；一 revision、不记 undo；诊断 `globalparam.added/updated/deleted/listed`。状态投影 `cad_status.globalParameters`（每项 `"name = value"`，排序、无表省略；前端解析）。 |
| 全局参数面板 `BimGlobalParameters` | 管理 > 项目设置“全局参数”打开左托盘面板：名称、公式输入；参数列表（`name = value`，点击取 `=` 前名称填充）；按钮“添加参数”“更新公式”“删除”；名称标识符/公式校验；9 个 `bim.globalparams.*` 键。 |
| 注释工具面板 `BimAnnotationTools` | 注释选项卡“注释工具”打开左托盘面板：房间分隔线/面积边界（x1 y1 x2 y2）、地界线（x y width height，宽高>0）、注释标记（x y key，单 token 1..=64 无空白/控制）四组字段与按钮；本地 signed-decimal 与 key 校验；17 个 `bim.annotationtools.*` 键。 |
| 剖面框 `SECTIONBOX <x1> <y1> <z1> <x2> <y2> <z2>` | 6 坐标有限 ≤1e6、归一化后三轴 extent>0；Model 空间 active_layer 创建 12 条 `AcDbLine` 边（底/顶矩形各 4 + 4 竖向边，确定性顺序）；BIM 挂首边：category `section_box`、自动名 `Section Box N`、psets Identity Data + Dimensions（MinX/MaxX/MinY/MaxY/MinZ/MaxZ/Width/Height/Depth）；一 revision/一步 undo/redo；诊断 `sectionbox.applied`；静态参考框，不做剖切裁剪联动（已文档化）；每次创建新框。 |
| 范围框裁剪 `SCOPECROP <name...>` | 2D 活动视口才可用（3D 拒绝 `scopecrop.requires_2d`）；按 Identity Data Name 在文档 BIM 元素中查 `scope_box`（同名取最小 entity id，诊断注明）；读 Dimensions pset MinX/MaxX/MinY/MaxY（缺失/非法/非正宽高报 `scopecrop.scope_bounds`）；调用 `ensure_plan_view_range` 后把 crop 写入活动视口 `view_range.crop`（保留 top/cut/bottom/depth，替换旧 crop）；**仅 view state**（不写文档/不抬 revision/不记 undo，不影响其它视口/命名视图）；诊断 `scopecrop.applied`。 |
| 房间标记 `ROOMTAG <x> <y> <name...>` | x/y 带符号小数有限 ≤1e6；name 余下 join 空格 trim 1..=64 无控制（可含空格）；Model 空间 `AcDbText`（内容=name，锚点 (x,y,0)，左/下，字高 2.5）；BIM category `room_tag`、自动名 `Room Tag N`、psets Identity Data（Category/Name/Room/X/Y）；一 revision/一步 undo/redo；诊断 `roomtag.applied`；无 leader/圆框（限制）。 |

## 2. 注册、计数、i18n 与文案

- 基础 `CommandId` 新增 `GlobalParam`、`SectionBox`、`ScopeCrop`、`RoomTag`（**441→445**；GlobalParam/SectionBox/RoomTag Work-only；ScopeCrop 与 ViewRange 同属 view dispatch、非 Work-only）；`ArchCommand` 4 变体 + `GlobalParamInput{action,name,formula}`、`SectionBoxInput{x1..z2}`、`ScopeCropInput{name}`、`RoomTagInput{x,y,name}`；`app_arch.rs` 注册 `global_parameters`/`room_tag`/`section_box`；`app_view.rs` 已有 `mod scope_crop`；`tests/drawing/mod.rs` 注册 4 个 R16 测试模块。
- cad-ui-core：`command_table/r15.rs` 4 行；`ARGUMENT_SELECTORS` 在 KEYNOTE 后 +4；新 `bim_r15_arguments.rs`（GLOBALPARAM 裸/LIST、ADD/SET name+formula join、DELETE 恰2；SECTIONBOX 6 decimals；SCOPECROP name 整段 1..=64；ROOMTAG ≥3 tokens、x/y decimals、name join 1..=64）；`point_style/argument_command.rs` 4 臂；`GLOBALPARAM` 裸走 bare_typed_argument → LIST；`command_vocabulary` +4；`EXPECTED_COMMAND_COUNT` **441→445**；snap_grid selector 列表 +4；新 tests_commands/bim_r15_arguments.rs；旧 r13/r14 selector 尾片断言改为按索引（round14 `len-13..len-9`、round15 `len-9..len-4`、round16 `len-4..`）。
- 前端：`ARGUMENT_COMMANDS` **404→408**（末项 `ROOMTAG`）；catalog 4 行（GLOBALPARAM 用 `bim.globalparams.title`+`bimParameters`；SECTIONBOX `bim.item.section_box`+`bimSection`；SCOPECROP `bim.item.scope_crop`+`bimViewports`；ROOMTAG `bim.item.room_tag`+`bimTag`）；command-domains/grammar/command-text（GLOBALPARAM/SCOPECROP/ROOMTAG 保留大小写）/helpers 同步；3 个精确列表测试与 3 个长度/末项测试同步；`command-suggestions` 前缀查询同步。
- i18n 新增 29 键（9 个 `bim.globalparams.*` + 17 个 `bim.annotationtools.*` + `bim.item.section_box/scope_crop/room_tag`），**11397→11426**；21 个计数测试同步。
- 面板/功能区：`BIM_TRAY` 新增 `bim.global_parameters`（kind `bimGlobalParameters`）与 `bim.annotation_tools`（kind `bimAnnotationTools`），slots/registry/tray-body 同步；`SHELL_ACTIONS`/`PANEL_ACTIONS` 新增 `globalParameters`/`annotationTools`；Manage > 项目设置新增行 `bim.global_parameters`（icon `bimParameters`），注释 > 标记新增行 `bim.annotation_tools`（icon `bimTag`）；fixture tray 同步；`pendingTools` 仍 `[]`。
- 插件镜像：`plugins/ai-agent/src/domains/command-ownership.ts` 加入 `GLOBALPARAM/SECTIONBOX/SCOPECROP/ROOMTAG`（子模块提交 + gitlink）。
- 修复：scopecrop 测试 `doc_snapshot` 误含运行时 `view_range`（改为只比较持久文档状态，拒绝用例仍用含 plan_range 的快照）；r13/r14 selector 尾片切片差一；ROOMTAG 解析测试把单 token 65 字串误期望 `roomtag.name`（改 `1 2 <long>`）与 tab 输入按解析器空白切分语义接受为 `Room 101`；cargo fmt 重排。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6162 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1777 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **670 passed** |
| `cargo test -p cad-store-zip --locked` | lib **49 passed**；全量集成测试通过（含 global_parameters_minor 等） |
| `cargo test -p cad-history --lib --locked` | **44 passed** |
| `cargo test -p cad-domain --lib --locked` | **403 passed** |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7242 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11426 keys** |
| `check-file-size.py` | OK，**8924 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r16-2026-12-30/`：`01-globalparams.png`、`02-annotationtools.png`、`03-geometry.png` + 3 log + README；探针 `scripts/lib/linux-bim/r16-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-globalparams.png`：执行 `GLOBALPARAM ADD Width 2+3`、`GLOBALPARAM ADD Half Width/2` 后管理 > 项目设置 > 全局参数打开面板，列表显示 `Half = 2.5`、`Width = 5`（`globalParameters=["Half = 2.5","Width = 5"]`、`panelPresent=true`）。
- `02-annotationtools.png`：注释选项卡点击“注释工具”打开面板，显示房间分隔线/面积边界/地界线/注释标记字段（`panelPresent=true`）。
- `03-geometry.png`：执行 `SCOPEBOX 0 0 4 3 Zone`、`SECTIONBOX 1 1 0 4 4 3`、`SCOPECROP Zone`、`ROOMTAG 2 2 Office 101`、`KEYNOTE 3 3 A1`、`FIT` 全部 accepted；实体数 24；`viewRangeCrop={minX:0,minY:0,maxX:4,maxY:3}`；画面显示裁剪后的 2D 视图与注释标记。
- 三份日志均 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 全局参数：公式仅算术 `+ - * /`、括号、一元、参数引用（无函数/单位/条件/字符串/科学计数）；仅 PLC 类型（数值）；参数名限标识符（不支持空格）；表无 undo；不驱动模型尺寸/约束（无参数绑定集成）；LIST/status 显示格式由 f64 Display 而定。
- 剖面框：静态 3D 线框参考（12 条边），不做剖切/裁剪联动、无更新/删除/重命名；每次创建新框；无外部参考。
- 范围框裁剪：只写当前 2D 活动视口的 `view_range.crop`（不联动其它视图/命名视图/图纸视口）；同名多框取最小 entity id；范围框后续移动不自动更新 crop；3D 视图拒绝；无清除/更新命令（可用 VIEWRANGE CROP OFF 清除）。
- 房间标记：静态 `AcDbText` 标记（无 leader/圆框/房间关联/面积计算）；名称可含空格；不参与房间边界/面积；每次新建。
- 注释工具面板仅合成 DOM 截图；四组按钮在窄托盘/输入不完整/错误提示未做真实鼠标视觉回归；全局参数面板公式错误提示仅在宿主拒绝后无（面板只做本地校验，宿主错误在命令行诊断）。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
