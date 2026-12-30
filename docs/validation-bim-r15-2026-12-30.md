# BIM 域 R15：视图过滤器、边界线、注释标记、设计选项状态栏与属性调色板（2026-12-30，总第 322 轮）

本轮 6 个子代理并行（`r15-viewfilters`、`r15-viewfiltersui`、`r15-annotationlines`、`r15-keynote`、`r15-designoptionbar`、`r15-propertiesui`），`r15-registry` 统一接线。用户可见文案不出现产品名/开发说明；UI 参考官方 2026 帮助页截图（仅 `/tmp` 对照，不复制资源）。

## 1. 本轮新增能力

| 能力 | 行为摘要 |
|---|---|
| 视图过滤器 `VIEWFILTER ADD|DELETE|APPLY|CLEAR|LIST` | 新文档表 `tables/view-filters.json`（单行 `[{name, category}]`，按 name 排序、1..=256 行、严格 codec；name 1..=64，category 1..=64 可为 `*`）；`.ymodel` 写 minor **107→108**（表条目 54→55、gate、低 minor 带表拒绝、top-tier 链 VIEW_FILTERS=108→DESIGN_OPTIONS=107→VIEW_TEMPLATES=106→WORKSETS=105…）。语法：`VIEWFILTER ADD <name> <category>`（至少 3 token，最后 token=category、其余 join 空格为 name）/ `DELETE <name>` / `APPLY <name>` / `CLEAR` / `LIST`（裸 `VIEWFILTER` 等价 LIST）；action 大小写不敏感。ADD 同名 upsert/相同 no-op；DELETE 删空删表槽；APPLY 遍历 drawn BIM 元素按 category 大小写不敏感或 `*` 匹配，把匹配实体加入会话 `hidden_entities`（与 HIDEOBJECTS/ISOLATEOBJECTS 同一集合，不写文档/不抬 revision；无匹配成功 0；`outcome.objects` 为匹配 id 升序全量）；CLEAR 清空整个会话隐藏集（无法区分其他隐藏，诊断说明）；LIST 只读。诊断 `viewfilter.added/deleted/applied/cleared/listed`。状态投影 `cad_status.viewFilters`（camelCase，无表省略；前端解析）。 |
| 视图过滤器面板 `BimViewFilters` | 管理 > 项目设置“视图过滤器”action 打开左托盘面板：名称、类别（占位 `*`）、过滤器列表（点击填充）、按钮“添加/更新”“应用”“删除”“清除隐藏”；分别派发对应命令；10 个 `bim.viewfilters.*` 键。 |
| 房间分隔线/面积边界 `ROOMSEPARATOR` / `AREABOUNDARY` | 各 `x1 y1 x2 y2` 4 个带符号小数；Model 空间 z=0 `AcDbLine` 保留端点顺序，active_layer、draw_order=模型最大+1；BIM category `room_separator`/`area_boundary`，自动名 `Room Separator N`/`Area Boundary N`，psets Identity Data（Category/Name）+ Dimensions（StartX/StartY/EndX/EndY/Length）；一 revision/一步 undo/redo；诊断 `roomseparator.applied`/`areaboundary.applied`；坐标有限 ≤1e6、零长度拒绝。 |
| 地界线 `PROPERTYLINE <x> <y> <width> <height>` | x/y 有限 ≤1e6，width/height 有限、>0、≤1e6；Model 空间 z=0 闭合不填充 Polyline（4 顶点，无 bulge）；BIM category `property_line`，自动名 `Property Line N`，psets Identity Data + Dimensions（MinX/MaxX/MinY/MaxY/Width/Height）；一 revision/一步 undo/redo；诊断 `propertyline.applied`。 |
| 注释标记 `KEYNOTE <x> <y> <key>` | 恰 3 token：x/y 带符号小数有限 ≤1e6，key 单 token trim 1..=64 无控制字符（无空格）；Model 空间 `AcDbText`（内容=key，锚点 (x,y,0)，左/下对齐，字高 2.5）；BIM category `keynote`，自动名 `Keynote N`，psets Identity Data（Category/Name/Key/Text/X/Y）；一 revision/一步 undo/redo；诊断 `keynote.applied`；无 leader LINE（文档化限制）。 |
| 状态栏设计选项切换 | `BIM_STATUS_BAR.readouts` 增 `designOption`（workset 后）；`activeDesignOption` 非空时：有非空 `designOptions` 列表 → `<select class="domain-statusbar__designoption-select">`（host 顺序、原样名、selected=active，末 token `ASSIGN` 的名称禁用，`shell.canCommand('DESIGNOPTIONS')`+可选 option 决定 disabled，选择派发 `DESIGNOPTIONS <name>`，不本地写 status）；无列表/空列表回退静态文本；无 active 隐藏；复用 `bim.designoptions.title/hint`，无新 i18n/IPC；新增 `design-option-select.ts`/css，readouts 类型/白名单同步。 |
| 属性调色板视觉保真 | 参考官方 2026 Properties Palette 截图：白色描边类型选择器框、26px 白底禁用字段、分组标题条 `#f0f0f0` 上下 `#d9d9d9` 边框 + 右对齐箭头、白色行列表、`minmax(84px,52%) minmax(0,1fr)` 网格、22px 行高、标签列 `#ececec` 右分隔线、行悬停 `#f0f0f0`、底部右对齐 24px 按钮；保留全部现有 key/aria/交互；新 `bim-properties-style.test.ts` 并更新 `bim-dock-style.test.ts`。 |

## 2. 注册、计数、i18n 与文案

- 基础 `CommandId` 新增 `ViewFilter`、`RoomSeparator`、`AreaBoundary`、`PropertyLine`、`Keynote`（**436→441**，均 Work-only）；`ArchCommand` 5 变体 + `ViewFilterInput{action,name,category}`、`LineInput{x1,y1,x2,y2}`、`RectInput{x,y,width,height}`、`KeynoteInput{x,y,key}`；`app_arch.rs` 注册 `view_filters`/`annotation_lines`/`keynote`；`tests/drawing/mod.rs` 注册 3 个 R15 测试模块。
- cad-ui-core：`command_table/r14.rs` 5 行；`ARGUMENT_SELECTORS` 在 SCOPEBOX 后 +5；新 `bim_r14_arguments.rs`（VIEWFILTER action/ADD/裸 LIST/DELETE/APPLY/CLEAR 校验；ROOMSEPARATOR/AREABOUNDARY/PROPERTYLINE 4 decimals；KEYNOTE 3 token + key 1..=64 无控制；错误前缀）；`point_style/argument_command.rs` 5 臂、`bim_r2_arguments.rs` 裸 VIEWFILTER → LIST；`command_vocabulary` +5；`EXPECTED_COMMAND_COUNT` **436→441**；snap_grid selector 列表 +5；tests_commands/bim_r14_arguments.rs；修复 `bim_r13_arguments.rs` 旧尾切片断言（按索引取 round14 4 项 + 断言 round15 末尾 5 项）。
- 前端：`ARGUMENT_COMMANDS` **399→404**（末项 `KEYNOTE`）；catalog 5 行（VIEWFILTER 用 `bim.viewfilters.title`+`bimVisualStyle`；ROOMSEPARATOR/AREABOUNDARY/PROPERTYLINE/KEYNOTE 用新增 `bim.item.*` 键 + 现有 `bimRoom`/`bimArea`/`bimSection`/`bimTag`）；command-domains/grammar/command-text（VIEWFILTER、KEYNOTE 保留大小写）/helpers 同步；3 个精确列表测试与 3 个长度/末项测试同步。
- i18n 新增 14 键（10 个 `bim.viewfilters.*` + 4 个 `bim.item.room_separator/area_boundary/property_line/keynote`），**11383→11397**；21 个计数测试同步。
- 面板/功能区：`BIM_TRAY` 新增 `bim.view_filters`（kind `bimViewFilters`），slots/registry/tray-body 同步；`SHELL_ACTIONS.viewFilters`/`PANEL_ACTIONS.viewFilters` 聚焦；管理 > 项目设置新增行 `bim.view_filters`（icon `bimVisualStyle`）；fixture tray 加该项，`pendingTools` 仍 `[]`。
- 插件镜像：`plugins/ai-agent/src/domains/command-ownership.ts` 加入 5 条命令（子模块提交 + gitlink）。
- 修复：keynote 往返测试误断言 `draw_order`（仓库语义：draw_order 是运行时状态，snapshot 解码重置为 0；改为验证重开后仍可重放/自动名续号）；`bim_r13_arguments.rs` selector 尾片断言按索引；cargo fmt 重排。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6129 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1767 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **657 passed** |
| `cargo test -p cad-store-zip --locked` | lib **49 passed**；全量集成测试通过（含 view_filters_minor 等） |
| `cargo test -p cad-history --lib --locked` | **44 passed** |
| `cargo test -p cad-domain --lib --locked` | **403 passed** |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7211 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11397 keys** |
| `check-file-size.py` | OK，**8898 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r15-2026-12-30/`：`01-main.png`、`02-viewfilters.png`、`03-annotations.png` + 3 log + README；探针 `scripts/lib/linux-bim/r15-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-main.png`：执行 `DESIGNOPTIONS Main Model`、`DESIGNOPTIONS Architecture` 后状态栏出现设计选项下拉（`designOptionSelect={value:"Architecture", options:["Main Model","Architecture"]}`）；属性调色板新样式（`propertiesPalette=true`，类型选择器白框/分组标题条/22px 行）。
- `02-viewfilters.png`：执行 `VIEWFILTER ADD Walls wall`、`VIEWFILTER APPLY Walls` 后管理 > 项目设置 > 视图过滤器打开面板，列表显示 `Walls`（`viewFilters=["Walls"]`、`panelPresent=true`）。
- `03-annotations.png`：执行 `ROOMSEPARATOR 0 0 3 2`、`AREABOUNDARY 1 1 4 1`、`PROPERTYLINE 5 5 4 3`、`KEYNOTE 2 2 A1`、`FIT` 全部 accepted；实体数 8；画面可见注释文本 A1、地界线矩形与边界线。
- 三份日志均 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 视图过滤器：仅按 BIM category 过滤并隐藏匹配元素（不支持参数/多条件规则、不过滤非 BIM 实体、不实现“显示/覆盖样式”）；APPLY 把 id 加入会话隐藏集合，CLEAR 清空整个会话隐藏集（无法只清过滤器隐藏，可能同时显示用户隐藏的元素）；过滤器表无 undo；apply 后具体场景隐藏视觉未在含 BIM 构件的真机样本中验收（synthetic-four-lines 无 BIM 实体）。
- 房间分隔线/面积边界/地界线：静态参考/边界实体，不参与房间面积计算/房间边界检测；PROPERTYLINE 为轴对齐矩形闭合 Polyline（width/height 必须 >0，不支持斜线地界）；每次新建无更新/删除。
- `KEYNOTE`：仅单 token key、无 leader、无 keynote 库/自动编号映射/关键字文本库；文本字高 2.5 在模型单位下相对小几何偏大（截图 A1 明显）；不支持多行/引线。
- 设计选项状态栏：下拉只切 active（无法通过状态栏分配选择）；无列表回退静态；ASSIGN 尾名禁用；未做真实鼠标交互/窄窗验证。
- 属性调色板：视觉采样为官方截图（分组标题实际采样 `#e6e6e6`，按任务采用 `#f0f0f0`）；未做逐像素 diff；类型选择器仍含“类型选择器”caption 与 pending 提示（比参考图高/密）；分组箭头为静态展开态，无折叠交互；窄托盘/长中文截断未目视。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
