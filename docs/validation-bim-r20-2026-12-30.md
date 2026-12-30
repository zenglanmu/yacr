# BIM 域 R20：视觉样式下拉、类型参数内联编辑、基准与范围面板、面积/空间标记、视图样板详细程度（2026-12-30，总第 327 轮）

本轮 5 个子代理并行（`r20-viewtemplatedetail`、`r20-viewbarstyle`、`r20-datumtools`、`r20-propertiestypeedit`、`r20-areatag`），`r20-registry` 统一接线（共 6 个）。用户可见文案不出现产品名/开发说明；UI 参考官方 2026 帮助页截图（仅 `/tmp` 对照，不复制资源）。

## 1. 本轮新增能力

| 能力 | 行为摘要 |
|---|---|
| 视图样板捕获/应用详细程度 | `tables/view-templates.json` 行新增可选 `detail_level: "coarse"|"medium"|"fine"`；旧行无字段保持原档位；任一行带该字段写 minor **112**（`FORMAT_MINOR_VIEW_TEMPLATE_DETAIL=112`；`FORMAT_MINOR=112`；<112 带字段拒绝 `unsupported_minor`，旧档无字段可开；与 global params 109/view-filter params 110/keynote library 111 共存 112）。SAVE 捕获当前 `session.view_extras.detail_level.as_token()` 并总写字段；APPLY detail_level Some → `set_detail_level`（session-only，不写文档/不抬 revision）；旧行无字段不改变当前 detail；no-op/诊断/事务语义保留。 |
| 视图控制栏视觉样式下拉 | 视觉样式行从点击循环改为真实 `<select class="bim-viewbar__style-select">`（有合法 `cad_status.visualStyle` token 时）；选项 线框/着色/X 射线（复用 `view.gallery.visual_styles.wireframe/shaded/xray`）；命令 `VSCURRENT WIREFRAME|SHADED|XRAY`；`disabled` 按真实命令 `canCommand` 判定（不探测裸 VSCURRENT）；选择派发命令、不本地写 status；缺失/未知回退 pending（`bim.viewbar.visual_style.unreadable`）；移除旧 `nextStyleToken`/`visualStyleToggleCommand` 循环逻辑。 |
| 属性类型参数内联编辑 | 属性“类型属性”区参数行由只读改为可编辑：每个参数行输入值（初始=host status 当前值；draft 仅在用户输入时覆盖；按 `[family,type]` 作用域隔离）+“更新参数”按钮；用 `familyTypeEditCommand` 引号/转义规则构造 `FAMILYTYPEEDIT <family> <type> <parameter> <value>`，值未变化/非法禁用；点击 `shell.runCommand` 后清除该参数 draft（不乐观更新）；非法变化显示新键 `bim.dock.properties.type_value_invalid`；保留 fallback/编辑属性按钮。 |
| 基准与范围面板 `BimDatumTools` | 管理 > 项目设置“基准与范围”打开左托盘面板：五组（项目基点 x/y/z、测量点 x/y/z、范围框 x1/y1/x2/y2 + 可选名称、剖面框 x1/y1/z1/x2/y2/z2、范围框裁剪名称）；本地 signed-decimal/零宽零高/零厚/名称 1..=64 无控制校验；分别派发 `PROJECTBASEPOINT`/`SURVEYPOINT`/`SCOPEBOX`/`SECTIONBOX`/`SCOPECROP`；新增 7 个 `bim.datumtools.*` 键（含 z1/z2），复用 `bim.openingtools.x/y/z`、`bim.annotationtools.apply/x1/y1/x2/y2` 与现有 item 标题键。 |
| 面积标记/空间标记 `AREATAG` / `SPACETAG` | `<x> <y> <name...>`（≥3 tokens；x/y 有限 ≤1e6；name join 空格 trim 1..=64 无控制可含空格）；Model `AcDbText`（内容=name，左/下，字高 2.5）；BIM category `area_tag`/`space_tag`，自动名 `Area Tag N`/`Space Tag N`，psets Identity Data（Category/Name/Area 或 Space/X/Y）；一 revision/一步 undo/redo；诊断 `areatag.applied`/`spacetag.applied`；每次新建。 |

## 2. 注册、计数、i18n 与文案

- 基础 `CommandId` 新增 `AreaTag`、`SpaceTag`（**451→453**，Work-only）；`ArchCommand` 2 变体 + `AreaTagInput{x,y,name}`/`SpaceTagInput{x,y,name}`；`app_arch.rs` 注册 `area_tag`；`tests/drawing/mod.rs` 注册 `bim_r20_area_tag`。
- cad-ui-core：`command_table/r18.rs` 2 行；`ARGUMENT_SELECTORS` 在 DETAIL 后 +2（AREATAG/SPACETAG）；新 `bim_r18_arguments.rs`（≥3 tokens、x/y decimals、name join 1..=64 无控制；错误 `<marker>.payload/name`）；`command_vocabulary` +2；`EXPECTED_COMMAND_COUNT` **451→453**；snap_grid selector 列表 +2；旧尾片断言同步（round18 `len-6..len-3`、round19 `len-3..len-2`、round20 `len-2..`；`bim_r19_detail_level` DETAIL 断言改按索引）。
- 前端：`ARGUMENT_COMMANDS` **414→416**（末项 `SPACETAG`）；AREATAG/SPACETAG grammar `requiresArgument: true`（≥3 tokens/前2 decimals/name 非空无控制）；catalog 2 行（`bim.item.area_tag`+`bimArea`、`bim.item.space_tag`+`bimSpace`）；command-domains/command-text（保留 name 大小写）/helpers 同步；精确列表/长度/registry/command-suggestions 测试同步。
- i18n 新增 10 键（`bim.datumtools.title/hint/name/crop_name/z1/z2/invalid`、`bim.dock.properties.type_value_invalid`、`bim.item.area_tag/space_tag`），**11445→11455**；26 个计数测试同步。
- 面板/功能区：`BIM_TRAY` 新增 `bim.datum_tools`（kind `bimDatumTools`），slots/registry/tray-body 同步；`SHELL_ACTIONS.datumTools`/`PANEL_ACTIONS.datumTools` 聚焦；管理 > 项目设置新增行 `bim.datum_tools`（icon `bimReferencePlane`）；fixture tray 同步；`pendingTools` 仍 `[]`。
- 插件镜像：`plugins/ai-agent/src/domains/command-ownership.ts` 加入 `AREATAG/SPACETAG`（子模块提交 + gitlink）。
- 修复：viewbarstyle `ViewControlBar` 仍从 viewbar-model 导入已移出的 `visualStyleCommand/visualStyleToken`（tsc 失败）→ 改从 `ribbon/visual-styles-gallery.ts` 导入；其测试 `assert.equal` 比较对象 → 改 `assert.deepEqual`；viewtemplatedetail 测试 helper `session` 未使用 → `_session`；cad-db view_templates 测试局部 `snapshot` 遮蔽函数 E0618 → 改名 decoded；`bim_r19_detail_level` DETAIL 尾项断言按索引；cargo fmt 重排。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6226 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1803 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **693 passed** |
| `cargo test -p cad-store-zip --locked` | lib **49 passed**；全量集成测试通过 |
| `cargo test -p cad-history --lib --locked` | **44 passed** |
| `cargo test -p cad-domain --lib --locked` | **403 passed** |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7361 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11455 keys** |
| `check-file-size.py` | OK，**8981 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r20-2026-12-30/`：`01-style.png`、`02-typeedit.png`、`03-datum.png`、`04-areatag.png` + 4 log + README；探针 `scripts/lib/linux-bim/r20-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-style.png`：执行 `DETAIL FINE`、`VSCURRENT WIREFRAME` 后视图控制栏视觉样式下拉显示“线框”（选项 线框/着色/X 射线，`styleSelect={value:"WIREFRAME",disabled:false,...}`），详细程度下拉显示“精细”（`detailSelect.value="fine"`），`visualStyle="WIREFRAME"`、`detailLevel="fine"`。
- `02-typeedit.png`：清空图元后 `LOADFAMILY synthetic-family.rfa` + `KEYNOTE 1 2 A1` + `SELECTALL` + `SETTYPE "Family A" "Type A"`，属性类型参数行输入由 800.00 改为 900.00，点击“更新参数”后输入与宿主 `bimFamilies` 的 W 值均为 `900.00`（`afterApplyValue="900.00"`、`hostW="900.00"`）。
- `03-datum.png`：管理 > 项目设置 > 基准与范围打开面板（`groups=5`），可见测量点/范围框/剖面框等分组与字段。
- `04-areatag.png`：执行 `AREATAG 2 2 Office`、`SPACETAG 4 2 Lobby`、`FIT` 全部 accepted；实体数 6；画面显示 Office/Lobby 标注文本（字高 2.5 相对小模型偏大，文字视觉重叠，属已知限制）。
- 四份日志均 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 视图样板详细程度：仅捕获/应用 detail level（session-only），不改样板其它字段语义；旧行无字段不改变 detail；样例文档 `VIEWTEMPLATE APPLY` 曾因模板 scale 不在 drawing ACAD_SCALELIST 被拒（既有 scale 校验行为；探针最终未用该路径截图）；未做多种子组合的真实宿主截图。
- 视觉样式下拉：token 仅 WIREFRAME/SHADED/XRAY（别名规范化为三 token）；未知/缺失回退 pending；下拉 10ch 长本地化文案可能截断；未做真实鼠标/窄窗回归。
- 类型参数内联编辑：仅编辑 `Identity Data` 可编辑参数（metadata 组已过滤）；值未变化/非法禁用；派发后清 draft 等待 status 推送（无乐观更新）；窄托盘两行布局/按钮换行未目视；只改类型定义参数值，不重算几何/实例。
- 基准与范围面板：五组仅合成 DOM 截图，面板纵向较长需滚动；复用 `bim.openingtools.x/y/z`、`bim.annotationtools.apply/x1/y1/x2/y2` 文案（范围框/剖面框角点沿用“起点/终点”语义）；窄托盘字段换行未目视。
- AREATAG/SPACETAG：静态 TEXT 标记无 leader/圆框/面积空间关联；字高 2.5 相对小模型偏大；每次新建。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
