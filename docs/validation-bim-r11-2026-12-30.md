# BIM 域 R11：非矩形楼板洞口、独立明细表/图例、视图比例、项目浏览器单树、工作集状态栏（2026-12-30，总第 318 轮）

本轮 6 个子代理并行（`r11-slabprofile`、`r11-schedule`、`r11-legend`、`r11-viewbar`、`r11-projectbrowser`、`r11-worksetbar`），`r11-registry` 统一接线。用户可见文案不出现产品名/开发说明；UI 参考官方 2026 帮助页截图（仅下载 `/tmp` 对照）。

## 1. 本轮新增能力

| 能力 | 语法/入口 | 行为与边界 |
|---|---|---|
| 非矩形楼板/屋顶洞口 `OPENINGPROFILESLAB` | `OPENINGPROFILESLAB <FLOOR|ROOF> <x> <y> <width> <depth> <CIRCLE|ELLIPSE>` | 选中恰一个匹配 host_kind 的 floor/roof slab（沿用 OPENING FLOOR/ROOF 宿主 psets 契约：Dimensions.Thickness/Area 与精确 B-rep 范围）；CIRCLE 要求 width==depth，单个精确圆曲线→圆柱 cutter；ELLIPSE 64 段内接 Line 多边形→棱柱 cutter（Approximation=polygonal-64，Volume 按实际多边形面积×厚度）；cutter 位于 slab 底面上方 0.05 沿 +Z 挤出 thickness+0.1，贯穿 slab；一次 Boolean Subtract 替换 slab 几何；顶面写闭合 Polyline 边界（CIRCLE 32 点/ELLIPSE 64 点）；新 opening BIM 带 Dimensions（Width/Depth/Volume/Shape/Approximation/SlabKind）、Opening Data（Center/SlabKind/Shape/HostId）、Identity Data（HostEntityId/HostName）、可选 Level；一步事务/undo/redo；诊断 `openingslabprofile.applied`（含 approximate）；markers `openingslabprofile.selection/host/payload/host_kind/width/depth/offset/shape/kernel_busy`；无 modeler `unsupported-runtime: solid-modeler`。 |
| 独立明细表对象 `SCHEDULE` | `SCHEDULE <x> <y> [title]` | 模型空间静态表格（z=0，左上角原点）：读取文档 `bim_elements()`，按类别（trim、小写键）BTreeMap 升序分组计数；空/None 类别跳过并计入 skipped（数据库不允许空白字符串 category，防御性分支保留）；输出标题 TEXT（默认 "Schedule"）、表头 Category/Count、每类一行类别名+纯十进制计数、横/竖分隔 LINE；实体总数 9+3n；首个标题 TEXT 承载 BIM 类别 `schedule`（自动名 Schedule N），psets Identity Data（Category/Name/Title）+ Dimensions（OriginX/OriginY/RowCount/CategoryCount/TableWidth/TableHeight）；无 BIM 或全未分类 → `schedule.empty`；x/y 非有限/超 ±1e6 → `schedule.origin`；显式空白/超 64/控制字符 title → `schedule.title`；坏 payload `schedule.payload`；一事务/一步 undo/redo；诊断 `schedule.created`；静态不随后续 BIM 变化更新。 |
| 图例数据对象 `LEGEND` | `LEGEND <x> <y> [title]` | 模型空间静态图例表：读取 `bim_definitions()` 中 `BimDefinition::Type`，提取 Family pset Name（缺失回退 "Family"）与 type 名（空回退 "Type"），按 (family.lower, type.lower, id) 排序；每行色块 Mesh 0.9×0.9（固定 8 色调色板循环，显式顶点色）+ TEXT `family: type`（高 0.6），可选标题 TEXT（默认 "Legend"）；BIM 类别 `legend`（自动名 Legend N）挂在标题 TEXT，psets Dimensions OriginX/OriginY/EntryCount + Identity Data Category/Name/Title；无 Type 定义 → `legend.empty`；非法 origin/title/payload 拒绝；一事务/一步 undo/redo；诊断 `legend.created`；静态。 |
| 视图控制栏实时比例（UI） | View Control Bar 比例控件 | 复用 `cad_status.scales`/`activeScale` 与 `CANNOSCALE <name>`；scale 行在无数据时显示既有 pending 句子，有列表时渲染 `<select>`（选项来自 host scale 列表、选中 active、名称含空格加引号、active 不在列表时只显示名称不伪造 ratio、无法拼写名称禁用），选择后经 `shell.runCommand('CANNOSCALE <name>')` 派发；不本地镜像/不写 shell.status；保留 visual style/shadows/hide-isolate/ViewRange；`viewbar.css` 全部规则限定 `:root[data-domain="bim"]`，按钮 22×22/图标 16px/间距 2px/条带 `#f2f2f2`/边框 `#d9d9d9`（参考官方 2026 Help View Control Bar 截图）。 |
| 项目浏览器单树（UI） | BIM 项目浏览器 | 去掉文本分类页签条，改为官方风格的 7 个根分组单树：Views、Legends、Schedules、Sheets、Families、Groups、Links/References（顺序固定）；分组行带 chevron/图标/计数/aria-expanded/aria-level/role=treeitem，节点以嵌套 `role=group` 呈现；搜索框保留在顶部，跨全部分组过滤并强制展开、清空恢复会话展开；保留搜索高亮、键盘 Home/End/Enter、右键菜单、Ctrl+滚轮缩放、无文档/错误/无匹配状态；不新增 i18n 键；`dock.css` 仅改项目浏览器选择器（分组 22px/节点 20px/缩进/计数对齐）；官方 2026 文本仍描述 8 个固定选项卡，本轮按“单树”方向改造（非逐像素）。 |
| 活动工作集状态栏（UI + 状态投影） | BIM 状态栏动态读数 | `CadStatus` 新增可选 `activeWorkset`（camelCase，`skip_serializing_if none`，旧负载形状不变），从 `drawing.worksets().active` 投影；前端 `CadStatus`/`parseCadStatus` 兼容缺失/null/字符串并拒绝其它类型；`StatusBarReadout` 新增 `'workset'`，`BIM_STATUS_BAR.readouts` 变为 `[toolStep, selection, viewMode, space, workset]`；`DomainStatusBar` 仅当 activeWorkset 非空字符串时显示 `t('bim.item.worksets'): name`（复用现有键，无新增 i18n/IPC）；`WORKSETS Main Model` 后状态栏显示“工作集: Main Model”。 |

## 2. 注册、计数与文案

- `CommandId` 新增 `OpeningProfileSlab`、`Schedule`、`Legend`（基础计数 **428→431**，均 Work-only）；`ArchCommand` 3 变体 + `OpeningProfileSlabInput{host_kind,x,y,width,depth,shape}`、`ScheduleInput{x,y,title}`、`LegendInput{x,y,title}`；`app_arch.rs` 注册 `opening_profile_slab`/`schedule_object`/`legend_object`；`tests/drawing/mod.rs` 注册 3 个 R11 测试模块。
- cad-ui-core：`command_table/r11.rs` 3 行（`OPENINGPROFILESLAB/SCHEDULE/LEGEND`）；`ARGUMENT_SELECTORS` +3（`FAMILYTYPEEDIT` 后）；新 `bim_r11_arguments.rs`（OPENINGPROFILESLAB 6 token、host_kind/shape 大小写不敏感规范大写；SCHEDULE/LEGEND 前 2 个数字 + 余下整段 title）；tests_commands/bim_r11_arguments.rs；`command_vocabulary` +3；`EXPECTED_COMMAND_COUNT` **428→431**；snap_grid selector 列表 +3。
- 前端：`argument-architecture-grammar.ts` 3 语法；`argument-commands.ts` 末尾 `FAMILYTYPEEDIT, OPENINGPROFILESLAB, SCHEDULE, LEGEND`，`ARGUMENT_COMMANDS` **390→393**（末项 LEGEND）；`command-text.ts` SCHEDULE/LEGEND 保留 title 大小写；`catalog-extended.ts` 3 行（`bim.item.opening`/`bimOpening`、`bim.item.schedule`/`bimSchedule`、`bim.item.color_fill_legend`/`bimColorFillLegend`）；`command-domains.ts` BIM 域 +3；helper host names +3；`command-suggestions.test.ts` 的 `open` 前 8 更新为 `OPEN, OPENDWFMARKUP, OPENING, OPENINGFREE, OPENINGPROFILE, OPENINGPROFILESLAB, ACTIVITYINSIGHTSOPEN, ASSISTANTOPEN`；计数/精确列表测试同步。
- i18n 键数保持 **11332**（未新增键）；`bim.pending.kernel`（zh/en）改为仅“族几何加载暂不可用 / Family geometry loading is not available yet.”；`bim.item.opening.hint` 补充 OPENINGPROFILESLAB（保留旧兼容短语）；同步 `domain-pending-copy`/`ui-copy-clean-batch9` 并在英文 pending 断言改为单数。
- 插件镜像：`plugins/ai-agent/src/domains/command-ownership.ts` 加入 `OPENINGPROFILESLAB/SCHEDULE/LEGEND`（子模块提交 + gitlink）。
- `pendingTools` 仍为空数组；无新表/format minor（保持 105）；fixture 总数 51；无新 Cargo 依赖/patch。
- 修复：slabprofile 测试 `*profile.len()` E0614；schedule 测试用数据库不允许的空白 category 夹具（改为合法 `"  Wall  "` 与 `None` 类别）；schedule clippy `doc_lazy_continuation`（`+` 列表标记）/`for_kv_map`；官方 pending 英文复数断言改单数。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6053 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1735 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **633 passed** |
| `cargo test -p cad-store-zip --locked` | lib **49 passed**；集成测试 **6+5+8+6+4** 通过 |
| `cargo test -p cad-history --lib --locked` | **44 passed** |
| `cargo test -p cad-domain --lib --locked` | **403 passed** |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7045 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11332 keys** |
| `check-file-size.py` | OK，**8811 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r11-2026-12-30/`：`01-ui.png`、`02-objects.png` + 2 log + README；探针 `scripts/lib/linux-bim/r11-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-ui.png`：项目浏览器显示单树根分组（视图/图例/明细表/图纸/族/组/链接，无文本页签条，`treeItemCount=11`）；视图控制栏比例从 pending 变为真实 `1:1` 下拉控件；执行 `WORKSETS Main Model` 后 `activeWorkset="Main Model"`，状态栏显示“工作集: Main Model”；`cad command rejected=0`、`done:true`。
- `02-objects.png`：依次执行 `LEVEL 0 "Level 1"`、`LOADFAMILY fixtures/rvt/synthetic-family.rfa`、`SCHEDULE 0 0`、`LEGEND 20 0`、`FIT` 全部 `accepted:true`；实体数 23、bimFamilies 1；画面左中显示明细表网格与图例表（标题/色块/条目）及 Level 文本；`cad command rejected=0`、`done:true`。
- 证据仅 UI 入口/命令链路证据，不做像素 diff、性能或真实族几何验收。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- `OPENINGPROFILESLAB` 几何仅在 fake modeler 上验证命令/轮廓契约；真实 SolidCore 圆/椭圆多边形 cutter 的 Boolean 与曲面 tessellation 未运行；ELLIPSE 64 段近似、边界 Polyline 近似；仅平面矩形楼板/屋顶宿主；通用锚定仍留待实现。
- `SCHEDULE`/`LEGEND` 为静态模型空间表格（Text/Line/Mesh），不随 BIM/定义变化更新；SCHEDULE 跳过 None/未分类，LEGEND 缺失 Family pset 回退 "Family"/空 type 名回退 "Type"；两者无功能区入口（命令行）。
- 视图比例控件：activeScale 不在 scale 列表时仅显示名称不伪造比例；无 scales/activeScale 时保留既有 pending 句子；未实现 detail level/crop 等其余视图控制栏 pending 控件；原生 `<select>` 外观随平台；未做完整焦点/键盘回归。
- 项目浏览器改为单树根分组（官方 2026 文本仍描述 8 个固定选项卡，结构非逐像素；未实现 2025.2 顶部图标过滤行）；搜索/键盘/右键/缩放/无文档/错误保留，仅合成宿主截图验证。
- 活动工作集状态栏为只读证据；未做可点击下拉切换；无 activeWorkset 时隐藏；Rust 状态字段省略时旧前端兼容。
- `bim.pending.kernel` 仅剩族几何加载；其它边界（通用锚定、族几何等）未实现；其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
