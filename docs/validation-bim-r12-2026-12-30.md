# BIM 域 R12：族几何加载、族类型编辑 UI、工作集状态栏切换、裁剪入口、状态/选项栏与彩色图标（2026-12-30，总第 319 轮）

本轮 6 个子代理并行（`r12-familygeom`、`r12-familyui`、`r12-worksetselect`、`r12-viewbarcrop`、`r12-uistatus`、`r12-icons3`），主控合并/测试/派发修复/截图/提交。用户可见文案不出现产品名/开发说明；UI 参考官方 2026 帮助页截图（仅 `/tmp` 对照，不复制资源）。

## 1. 本轮新增能力

| 能力 | 语法/入口 | 行为与边界 |
|---|---|---|
| 族几何加载 `LOADFAMILYGEOM` | `LOADFAMILYGEOM <path.rfa|.rvt>`（命令行；catalog/grammar 已接入） | ExtendedCommandId `LoadFamilyGeom`（Work-only）；会话层经 HostResources::read_named_file 读文件（1 MiB 上限；`loadfamilygeom.path/read/unsupported-runtime`），app `RvtImporter` 导入；无几何/仅 PartAtom 元数据（synthetic-family.rfa、metadata scaffold rvt）按 `loadfamilygeom.no_geometry`/`loadfamilygeom.import` 明确拒绝，不建空块；有几何时生成**本地块** `FAMILY_<stem>`（重名 `_2`…，非法字符清洗），块成员以新 id 进入 `SpaceId::Block`，保留 render attributes；按名复用/创建本地非 xref 图层（非法名回退 0 并报 `loadfamilygeom.layer_fallback`）；模型空间 layer 0 插入 identity placement INSERT；不写 `tables/xrefs.json`、不登记外部链接；整个合并一次 `apply_drawing_changes_with_blocks_display_and_layers`（一 revision/一步 undo/redo）；导入诊断转发，源 BIM 侧表/纹理/约束/供应商记录报 `loadfamilygeom.side_tables_not_merged`，paper 空间报 `loadfamilygeom.paper_skipped`，隐藏标志丢失报 `loadfamilygeom.hidden_dropped`，嵌套块内容按 `loadfamilygeom.blocks_unsupported` 拒绝。真实带几何 RVT/族导入未验证（fake ImportedDrawing 覆盖合并逻辑）。 |
| 族类型编辑图形界面 | 族面板（`BimFamilies`） | 在家族/类型浏览面板内新增“编辑类型参数”区域：点击类型名预填族/类型/第一个可编辑参数与当前值；族/类型/参数/值四字段可覆盖，参数输入带 datalist 候选；四字段按 `FAMILYTYPEEDIT` 语法加引号/转义 `\"`/`\\` 后经 `shell.runCommand` 派发；字段校验（family/type/parameter trim 非空无控制字符；value 可空拒控制字符）；不本地写状态/不乐观更新，值未编辑时取 `cad_status.bimFamilies` 当前值，派发后清空草稿等 status push；新增 7 个 `bim.family.edit.*` 键（11332→11339）。 |
| 状态栏活动工作集下拉 | BIM 状态栏 | `cad_status` 新增 `worksets` 列表（camelCase，`skip_serializing_if none`，来自 worksets 表顺序，与 activeWorkset 同源）；前端 `CadStatus.worksets?: string[]` 解析；`workset` readout 在 active 非空且有非空列表时渲染 `<select>`（host 顺序、原样显示含空格名称、受控于宿主 activeWorkset），选择派发 `WORKSETS <name>`；末 token 为 `ASSIGN`（忽略大小写）的名称原样显示但禁用（与后端 `WORKSETS <name> [ASSIGN]` 语法冲突）；无列表/空列表回退静态文本；无 active 隐藏；无新 i18n/IPC。 |
| 视图控制栏裁剪入口 | View Control Bar crop 行 | `ViewBarItem` 增加 `action`/`hintKey`；crop 行在有文档时为 live action `viewRange`（`SHELL_ACTIONS.viewRange` + `PANEL_ACTIONS.viewRange` 聚焦 `bim.view_range` 面板，面板已有 `VIEWRANGE CROP ...`/`CROP OFF` 真实操作）；无文档/未报告时保持 disabled pending 行；detail 行仍 pending；不新增 IPC/命令/i18n 键。 |
| 状态栏与选项栏视觉保真 | `domain-statusbar.css` / `options-bar.css` | 参考官方 2026 Help Status Bar（24px/#f5f5f5/#3c3c3c 12px/16×16 图标）与 Options Bar（26px/#f5f5f5/20px 控件/淡绿上下文）截图：状态栏字号 11→12px、主文字 #3c3c3c/readout #666、右侧条目 18→20px、图标 16px、hover #ddeef6/按下 #d3e2ef、error/notice/progress 统一 20px chip；新增 workset 下拉 22px/11px 样式；选项栏全部 42 条规则加 `:root[data-domain="bim"]` 作用域、标题/按钮 12px、按钮 20px/白底/淡蓝 hover、参数 chip 统一；无 `!important`。新测试 `bim-status-options-style.test.ts`。 |
| 彩色图标继续扩充 | BIM 功能区 icon | 新增 30 个原创彩色 SVG（合计 **148 个**）：选择/编辑 6、文本/标注 4、测量 3、视图/导航 13、管理/插入 4；切换 30 行 BIM 按钮（选择工具/属性/快速选择/隐藏/文字/多行文字/引线/标注样式/距离/面积/角度/前后左右视图/环绕/平移/缩放/适合/上一视图/2D3D/网格/清洁屏幕/PURGE/图层/系统变量/导入PDF）；通用单色图标本身不变；`bim-color-icons.test.ts` 扩为 148 行并新增 `bim-color-icons-remaining.test.ts`。 |

## 2. 注册、计数与文案

- `LOADFAMILYGEOM`：ExtendedCommandId `LoadFamilyGeom`（`ExtendedCommandId::ALL` +1；基础 `CommandId` 计数不变 431），Work-only；`CommandPayload::LoadFamilyGeom`、会话 `session/load_family_geom.rs`、app `app_arch/load_family_geom.rs`；前端 `ARGUMENT_COMMANDS` **393→394**（末项 `LOADFAMILYGEOM`）；catalog/domain/grammar/command-text/helpers 同步；前端测试 `bim-loadfamilygeom-command.test.ts`、Rust `bim_r12_family_geom`（cad-app + cad-ui-core）。
- 状态投影：`cad_status` 增加 `worksets: Option<Vec<String>>`（camelCase，`skip_serializing_if none`）；Rust 状态测试 `workset_projection` 覆盖无表/无文档省略、WORKSETS 切换后 active/list 顺序与序列化；前端 `cad-status-parse` 接受缺失/字符串数组、拒绝 null/非字符串元素。
- i18n：familyui 新增 7 个 `bim.family.edit.*` 键（**11332→11339**，19 个计数测试同步）；`bim.pending.kernel` 中“族几何加载暂不可用”整句删除（中文/英文），`domain-pending-copy`/`ui-copy-clean-batch9` 改为负向断言不再声明族几何加载不可用、通用开头收窄，并保留已实现能力不得说不可用检查；键数保持 11339。无新表/minor（保持 105）；`pendingTools` 仍为空。
- 插件镜像：`plugins/ai-agent/src/domains/command-ownership.ts` 加入 `LOADFAMILYGEOM`（子模块提交 + gitlink）。
- 修复：views 修复 familygeom 的 `unused_assignments`（删除 placement 后多余 alloc 递增）；uistatus 修复测试 `rule()` 未合并分组选择器声明（CSS 不改）；familygeom 的 cargo fmt 重排。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6062 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1741 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **633 passed** |
| `cargo test -p cad-store-zip --locked` | lib **49 passed**；集成测试 **6+5+8+6+4** 通过 |
| `cargo test -p cad-history --lib --locked` | **44 passed** |
| `cargo test -p cad-domain --lib --locked` | **403 passed** |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7087 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11339 keys** |
| `check-file-size.py` | OK，**8824 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r12-2026-12-30/`：`01-ui.png`、`02-family.png` + 2 log + README；探针 `scripts/lib/linux-bim/r12-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-ui.png`：建筑选项卡 148 彩色图标集合中的选择/文字/测量/视图导航等彩色按钮（`coloredInline=93`）；执行 `WORKSETS Main Model` 再 `WORKSETS Architecture` 后 `activeWorkset="Architecture"`、`worksets=["Main Model","Architecture"]`；状态栏出现 `<select>`（`worksetSelect={value:"Architecture", options:["Main Model","Architecture"]}`），显示“Architecture”工作集；`cad command rejected=0`、`done:true`。
- `02-family.png`：插入/族面板（“族库” more-panel 展开）显示“编辑类型参数”区域；点击 Type A/Type A 预填后四字段为 `Family A`、`Type A`、`W`、`800.00`（`familyEditPresent=true`、`familyEditText="编辑类型参数族类型参数值更新参数"`、`familySelect` 四输入）；`LOADFAMILY …synthetic-family.rfa` accepted、`cad command rejected=0`、`done:true`。
- 证据仅 UI 入口/命令链路证据，不做像素 diff、性能或真实族几何验收。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- `LOADFAMILYGEOM` 成功路径仅用 fake `ImportedDrawing` 验证块/成员/插入/图层/一步 undo/redo；仓库无可分发带几何 RVT/族 fixture，真实 RVT 族几何导入 NOT VERIFIED；`.rfa`/`.rvt` 路径（不含 `.rft`）、1 MiB 读取上限；BIM 侧表/纹理/约束/供应商记录不合并，paper 空间跳过，嵌套块内容拒绝。
- 族类型编辑 UI 仅源码/合成 DOM 验证，未做窄托盘/datalist 跨平台视觉验证；只更新 `BimDefinition::Type` psets 文本值，不重算几何/实例。
- 状态栏工作集下拉中末 token 为 `ASSIGN` 的名称被禁用（无法通过 `WORKSETS <name>` 切换）；无列表/空列表回退静态文本；未做可点击新建/管理。
- 视图控制栏仅把 crop 行接到 ViewRange 面板；detail 行仍 pending；无文档时 pending 禁用；未做真实 WebView 焦点/tooltip 验证。
- 状态/选项栏样式为按官方截图采样调整，未做逐像素 diff；窄窗口下 12px/16px/20px 可能更早触发 overflow 裁切。
- 30 个新彩色图标未做 16px 栅格化目视验证（`bimPan` 手形、`bimViewBack`、`bimImportPdf` 等可能需微调）。
- `bim.pending.kernel` 已无不可用能力列表（仅保留“此工具暂不可用…/不会创建或修改任何对象”通用句）；通用锚定仍留待实现；目标整体仍未完成，保持 active；其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
