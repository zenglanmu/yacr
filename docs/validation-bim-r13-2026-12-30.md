# BIM 域 R13：视图样板、放置/洞口工具面板、项目浏览器图标过滤、全彩图标与 ViewCube/导航栏（2026-12-30，总第 320 轮）

本轮 6 个子代理并行（`r13-viewtemplates`、`r13-viewtemplatesui`、`r13-placementui`、`r13-projectbrowserfilter`、`r13-icons4`、`r13-navcube`），`r13-registry` 统一接线。用户可见文案不出现产品名/开发说明；UI 参考官方 2026 帮助页截图（仅 `/tmp` 对照，不复制资源）。

## 1. 本轮新增能力

| 能力 | 行为摘要 |
|---|---|
| 视图样板 `VIEWTEMPLATE SAVE|APPLY|DELETE|LIST <name>` | 新文档表 `tables/view-templates.json` 单行数组（按 name 排序、1..=256 行、严格 codec），记录 name、视觉样式 `SHADED|WIREFRAME|XRAY`、阴影 `shadows_enabled/cast`、可选比例名、可选 2D `view_range`（top/cut/bottom/depth/crop）。`.ymodel` 写 minor **105→106**（`FORMAT_MINOR=106`、`FORMAT_MINOR_VIEW_TEMPLATES=106`、表条目 52→53、view templates read gate、低 minor 带表 `unsupported_minor`）。SAVE 捕获当前 `session.view_extras.visual_style`、display shadows、活动视口 `view_range`（含 crop）、`drawing.active_annotation_scale()`；同名覆盖/相同 no-op；一 revision、不记 undo。APPLY 先完整校验（模板字段、view_range、scale 必须在当前 drawing scale 列表可解析，否则 `viewtemplate.scale` 零变化）；应用 shadows（`write_display` 一 revision+undo）、scale（header setter 一 revision 无 undo）、再应用不可失败的 visual style 与 view_range（模板 null 表示未记录不改变；无活动视口有 view_range 时报 `viewtemplate.view_range_skipped`）；两者都变时最多 2 个 revision，仅 session 变化不抬 revision；诊断 `viewtemplate.applied`。DELETE/ LIST 语义、markers `viewtemplate.payload/action/name/not_found/scale/template`。状态投影 `cad_status.viewTemplates`（camelCase，无表省略，按 name 排序）。 |
| 视图样板面板 `BimViewTemplates` | 管理 > 项目设置 > 视图样板 action 打开左托盘面板：名称输入、模板列表（来自 `cad_status.viewTemplates`，点击填充）、保存/应用/删除三个按钮分别发 `VIEWTEMPLATE SAVE/APPLY/DELETE <name>`；名称 1..=64 无控制字符；不本地写入/不乐观更新；7 个新 `bim.viewtemplates.*` 键 + `bim.viewtemplates.title`。 |
| 洞口工具面板 `BimOpeningTools` | 建筑 > 模型面板“洞口工具” action 打开：三组字段/按钮——非矩形墙面洞口（offset/width/height/sill + CIRCLE|ELLIPSE|ARCH → `OPENINGPROFILE ...`）、楼板/屋顶洞口（FLOOR|ROOF + x/y/width/depth + CIRCLE|ELLIPSE → `OPENINGPROFILESLAB ...`）、自由洞口（x/y/z/width/depth/height → `OPENINGFREE ...`）；本地 signed-decimal 校验、形状/宿主规范化大写；字段不全/非法禁用按钮；17 个 `bim.openingtools.*` 键。 |
| 放置表格面板 `BimPlacementTables` | 分析 > 明细表面板“放置表格” action 打开：x/y 数字 + 可选标题；两个按钮分别构造 `SCHEDULE <x> <y> [title]` 与 `LEGEND <x> <y> [title]`；标题空白省略、含控制字符拒绝（独立 `title_invalid` 提示）；9 个 `bim.placement.tables.*` 键。 |
| 项目浏览器顶部图标过滤行 | 搜索框下方新增 `role="toolbar"` 的 8 个图标按钮：全部/视图/图例/明细表/图纸/族/组/链接；单激活态（再次点击回全部）、`aria-pressed`、复用现有 `bim.dock.tree.*` 标签与 `bim.dock.tabs.all`、复用现有图标；过滤与搜索叠加（先分组再匹配；Legends 空组保留；无匹配沿用 no_match）；切换过滤重置 `activeKey`，展开/键盘/右键/缩放不变；无新 i18n 键；`dock.css` 仅新增 BIM 作用域过滤行样式。 |
| 彩色图标补齐至 166 个 | 最后 18 个通用单色行切换为原创彩色：`bimModelLine`、`bimWorkPlaneSet`、`bimWorkPlaneShow`、`bimImportImage`、`bimAttachDgn`、`bimBrowse`、`bimMaterialTakeoff`、`bimLinkRevitModel`、`bimLinkIfcModel`、`bimWalkthrough`、`bimDuplicateView`、`bimViewports`、`bimDomainTray`、`bimVisibility`、`bimIsolateSelection`、`bimUnhideAll`、`bimParameters`、`bimBlockList`；BIM 功能区 166 行图标全部为 `bim*` 彩色且唯一、全部可解析；通用单色图标本身不变。 |
| ViewCube 与导航栏视觉保真 | 参考官方 2026 Help ViewCube/Navigation Bar 截图：ViewCube 面/顶/侧色板（`#d8dbe0`/`#e2e4e8`/`#f1f3f6`/`#f5f6f7`/`#b6bcc5`/`#c3c8d0`、hover `#c4cad2`、边 `#3a424d`/`#6a737f`）、更克制阴影、静止 opacity .9/hover 1、Home 移到画布左上角透明 24px 按钮（移动端仍 44px 静态）；罗盘半径 0.44→0.40、罗盘字母字号比例/字重提高、面圆角与标签字号微调；导航栏新增半透明圆角卡片 `navigation-dock.css`（`rgba(34,41,52,.82)`、10px 圆角、backdrop blur、34×34 按钮、20px 图标、间距 3px、分隔线 22px）；DOM/aria/交互不变。 |

## 2. 注册、计数、i18n 与文案

- `CommandId` 新增 `ViewTemplate`（基础计数 **431→432**，Work-only）；`ArchCommand::ViewTemplate(ViewTemplateInput{action,name})`；`ViewTemplate` selector `VIEWTEMPLATE`（SAVE/APPLY/DELETE + name，LIST/裸；解析在 `bim_r12_arguments.rs`，裸/ LIST → LIST）；`command_table/r12.rs`、`command_vocabulary`、`snap_grid` 同步；前端 `ARGUMENT_COMMANDS` **394→395**（末项 `VIEWTEMPLATE`），3 个长度/末项测试与 3 个精确列表测试同步；catalog（复用 `bim.panel.views` + icon `settings`）、domain、grammar、command-text、helpers 同步。
- 新文档表使 `.ymodel` 写 minor **106**；`cad-db` 新增 TableKind/字段/apply/patch/builder/codec，`cad-store-zip` gate/tier/表条目/minor 断言同步；`cad-status` 新增 `viewTemplates` 投影（Rust + 前端解析，缺失或字符串数组，拒 null/非字符串元素）。
- 面板/功能区接线：`BIM_TRAY` 新增 `bim.view_templates`（kind `bimViewTemplates`）、`bim.opening_tools`（kind `bimOpeningTools`）、`bim.placement_tables`（kind `bimPlacementTables`），slots/registry/tray-body 同步；`SHELL_ACTIONS` 新增 `viewTemplates`/`openingTools`/`placementTables`，`PANEL_ACTIONS` 聚焦对应面板；ribbon 新增 3 行：管理 > 项目设置 `bim.view_templates`（icon `bimVisualStyle`）、建筑 > 模型 `bim.opening_tools`（icon `bimOpening`，位于 `bim.opening` 后）、分析 > 明细表 `bim.placement_tables`（icon `bimSchedule`）；fixture tray 加三项、`pendingTools` 仍 `[]`。
- i18n 新增 34 键（viewtemplates 8 + openingtools 17 + placement.tables 9），**11339→11373**；19 个计数测试同步；`bim.pending.kernel` 未变（已无不可用列表）。
- 插件镜像：`plugins/ai-agent/src/domains/command-ownership.ts` 加入 `VIEWTEMPLATE`（子模块提交 + gitlink）。
- 修复：viewtemplates 的 cad-db patch 测试序列（forward→inverse 后再 patch 是合法 redo，需补一次 redo 后再验 stale；原实现 stale 校验正确）与 `view_templates()` 断言 clone（E0382）；store-zip top-tier 断言链加入 VIEW_TEMPLATES=106；registry 测试把 `bim.opening_tools` 期望面板从 `bim.build` 改为实际 `bim.model`（tab architecture）。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6078 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1748 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **641 passed** |
| `cargo test -p cad-store-zip --locked` | lib **49 passed**；例如 `view_templates_minor` 等集成测试通过（全量集成一致通过） |
| `cargo test -p cad-history --lib --locked` | **44 passed** |
| `cargo test -p cad-domain --lib --locked` | **403 passed** |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7133 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11373 keys** |
| `check-file-size.py` | OK，**8850 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r13-2026-12-30/`：`01-main.png`、`02-templates.png`、`03-openingtools.png`、`04-placement.png` + 4 log + README；探针 `scripts/lib/linux-bim/r13-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-main.png`：建筑选项卡全部彩色图标（`coloredInline=100`）；项目浏览器搜索框下 8 个图标过滤按钮（全部 active，视图/图例/明细表/图纸/族/组/链接，`aria-pressed` 正确）；ViewCube 与右侧导航栏新样式（`viewcube=true`、`navdock=true`）；`cad command rejected=0`。
- `02-templates.png`：执行 `VIEWTEMPLATE SAVE Plan` 后管理选项卡点击“视图样板”打开面板，列表显示 `Plan`（`viewTemplates=["Plan"]`、`panelPresent=true`），含名称、保存/应用/删除按钮与提示。
- `03-openingtools.png`：建筑 > 模型点击“洞口工具”打开面板，显示墙面洞口/楼板屋顶洞口/自由洞口三组字段与形状/宿主下拉、应用按钮（`panelPresent=true`、13 个数字输入）。
- `04-placement.png`：分析选项卡点击“放置表格”打开面板，显示 X/Y/标题（可选）与“放置明细表”“放置图例”按钮（`panelPresent=true`）。
- 所有日志 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- VIEWTEMPLATE：SAVE/APPLY 的捕获字段受当前构建支持范围限制（不含详图级别、过滤器、可见性等未建模项）；APPLY 的 shadows 写 `write_display`（一 revision+undo）与 scale header（一 revision 无 undo）在两个都变化时是两个连续 revision（先 display 后 header，全部预校验后才写），非单事务；template `view_range: null`/`scale: null` 表示未记录不改变当前值；3D 视图/无活动视口适用性按诊断跳过；模板表不记录 undo。
- 视口/视图样板面板/洞口工具面板/放置表格面板仅合成 DOM 截图验证，未做窄托盘/键盘焦点/长标题视觉回归；洞口工具三组按钮视觉均显示“应用”（靠分组标题/aria-label 区分）。
- 项目浏览器顶部过滤行以 8 个图标按钮呈现（官方 2026 文本仍列 8 个固定选项卡，2025.2 图标行未逐像素验证）；过滤与搜索叠加/空组保留已测；窄托盘下按钮自适应未目视。
- 166 个彩色图标未一一 16px 栅格化目视验证；新 18 个手绘图标（`bimPan`/`bimWorkPlaneShow`/`bimVisibility` 等）可能需微调。
- ViewCube/导航栏基于官方截图采样调整，未做逐像素 diff；`backdrop-filter` 在旧 WebKitGTK 可能不支持（回落到半透明背景）；ViewCube 仍为正交投影（无真实透视）；罗盘缩小后拾取热区仍为 circle(47%) 未实机确认。
- 通用锚定仍留待实现；目标整体尚未完成，保持 active；其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
