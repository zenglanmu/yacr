# BIM 域 R8：钢连接/修改器/自动化、复制监视、颜色方案、状态栏过滤（2026-12-30，总第 315 轮）

本轮 6 个子代理并行（`r8-cornercope`、`r8-connection`、`r8-steelauto`、`r8-copymonitor`、`r8-colorscheme`、`r8-ui`），`r8-registry` 统一接线；主控合并、派发修复、测试、截图验收。用户可见文案不出现参考产品名或开发说明。

## 1. 本轮新增能力

| 能力 | 语法/入口 | 行为与边界 |
|---|---|---|
| 角切割 `CORNERCUT` | `CORNERCUT <START|END> <leg>` | 选中单个 beam/brace 整实体（同 SHORTEN/MITER 成员契约）；在所选端移除 (+side,+vertical) 角上的三角棱柱（端截面直角边 leg，沿轴从端面向内 leg，含端面外 margin），一次精确 Boolean Subtract；`leg` 有限且 0<leg<=min(Width,Height)，且 leg<=Length；写 `Dimensions.Volume = W·H·L - 0.5·leg³`、`CornerCutLeg`，Length/Start/End 保留；一步事务/一步 undo；诊断 `cornercut.applied`。 |
| 切口 `COPE` | `COPE <START|END> <depth> <length>` | 同成员契约；移除所选端 +vertical（顶部）矩形缺口：沿 side 全宽、vertical [H/2-depth,H/2]、轴向端面向内 length（带 margin）；`0<depth<Height`、`0<length<Length`；写 `Volume = W·H·L - W·depth·length`、`CopeDepth`、`CopeLength`；一步 undo；诊断 `cope.applied`。 |
| 钢连接 `CONNECTION` | `CONNECTION <type> <width> <height> <thickness> [name]` | 选中恰 2 个 beam/brace 整实体；取两轴线线段最近点对中点为中心；世界轴对齐矩形板盒（XY 矩形、+Z 挤出 thickness，exact_solid）；类别 `structural_connection`，psets Dimensions Width/Height/Thickness/Volume + Identity Data Category/Name/ConnectionType/MemberAId/MemberAName/MemberBId/MemberBName/CenterX/Y/Z + 可选 Level；自动名 `Connection N`；一步事务/一步 undo；诊断 `connection.created`。 |
| 修改连接 `MODIFYCONNECTION` | `MODIFYCONNECTION <width> <height> <thickness>` | 选中恰 1 个 `structural_connection` 整实体；读取 psets CenterX/Y/Z，在原中心重建新尺寸板盒，同事务替换几何并只更新 Dimensions Width/Height/Thickness/Volume，保留 Type/Name/Member/Center/其它 psets 与属性；一步 undo；诊断 `modifyconnection.applied`。 |
| 结构连接 `STRUCTURALCONNECTION` | `STRUCTURALCONNECTION <type> [name]` | 同 CONNECTION 的两成员选择；默认板尺寸 = 2·max(WidthA,WidthB) × 2·max(HeightA,HeightB)、thickness 0.05（常量）；其余同 CONNECTION；诊断 `structuralconnection.created`。 |
| 钢自动化 `STEELAUTOMATION` | `STEELAUTOMATION <width> <height> <thickness> <tolerance>` | 扫描模型空间所有顶层 beam/brace 整实体，按 entity id 升序两两计算轴线线段最近点距离；`distance <= tolerance`（tolerance=0 时接受 <=1e-9 的相交/端点接触/重合）生成连接板：中心=两最近点中点、世界轴对齐板盒、类别 `structural_connection`、ConnectionType=`auto`、MemberA/B id+name、同 psets、自动名 `Connection N`；已有同无序成员对连接则跳过（幂等）；待创建对 >64 按 `steelautomation.cap` 拒绝（不截断）、0 对按 `steelautomation.none` 拒绝；所有 modeler 调用先于提交，一次事务/一步 undo；诊断 `steelautomation.applied`。 |
| 复制监视 `COPYMONITOR` | `COPYMONITOR <dx> <dy> <dz>` | 选中 1..=16 个带 BIM 身份的整顶层实体；复制实体并按 offset 平移几何（使用共享 `transform_geometry`，不支持类型整命令 `copymonitor.unsupported` 零写入），复制 BIM 行并追加唯一 `Monitor Data` pset（SourceEntityId/SourceName/SourceCategory/SourceFingerprint/MonitorId）；副本名称追加 ` (Monitored)`（截断至 64）；一次事务/一步 undo；诊断 `copymonitor.applied`。**未复制** per-entity render 属性（颜色/线型/线宽/透明度），副本按图层样式解析（已文档化）。 |
| 协调审查 `COORDINATIONREVIEW` | `COORDINATIONREVIEW`（裸命令，只读；Viewer-legal） | 扫描所有带 `Monitor Data` 的 BIM 元素：源实体/BIM 缺失 → `coordinationreview.source_missing`；重算 FNV-1a 64 指纹与存储 `SourceFingerprint` 不同 → `coordinationreview.changed`；残缺/非法 Monitor Data → `coordinationreview.invalid`；按监视元素 id 升序输出诊断；`changes: None`、无 revision/undo/写入；无监视元素空成功。Fingerprint 输入为 `format!("{:?}|{:?}", entity.geometry, element)`。 |
| 颜色方案 `COLORSCHEME` + 图例着色 | `COLORSCHEME <label> <min> <max> <color>`；建筑 > 颜色方案 action 打开 `BimColorScheme` 面板 | 新文档表 `tables/color-schemes.json`（单行 `[{name:"Area", rules:[{label,min,max,color}]}]`；rules 1..=256、label 唯一、`0<=min<max<=1e9`、规范大写 `#RRGGBB`、按 `(min,label)` 排序；允许重叠，半开 `[min,max)`，第一条命中优先）；`.ymodel` 写 minor **103→104**，低 minor 带表 `unsupported_minor`，旧档无表可开；命令 upsert 同名 label，相同内容 no-op 不抬 revision，一次 revision，不记录 undo（保留 patch/inverse）；诊断 `colorscheme.applied`；`COLORFILLLEGEND` 有 `"Area"` 方案且命中时 swatch 使用规则色，否则回退原 8 色 palette（旧行为不变）；仅图例 swatch 着色，不重绘房间实体几何。 |
| 状态栏选择过滤入口 + 禁用图标降级（UI） | BIM 状态栏 funnel 项 | `BIM_STATUS_BAR.items` 新增 `bim.status.filter`（labelKey `selection_filter.group.select`、icon `filter`、command `FILTER`、hintKey `selection_filter.title`），复用既有键/命令，无新 IPC/i18n；点击进入既有对象选择过滤器对话框；`ribbon.css` 给禁用/`aria-disabled`/`.is-disabled` ribbon 按钮内的彩色图标（`.icon:has([fill^="#"],[stroke^="#"])`）加 `filter: grayscale(1); opacity:.45`，大按钮图标 26px、小行 16px 与共享 `Icon size` 对齐。 |

## 2. 注册、计数与文案

- cad-app：`CommandId` 新增 9 个（CornerCut/Cope/Connection/ModifyConnection/StructuralConnection/SteelAutomation/CopyMonitor/CoordinationReview/ColorScheme）；`ArchCommand` 9 变体 + 8 个 Input（CoordinationReview 单元变体）；除 `CoordinationReview` 外均 Work-only，`CoordinationReview` 走 view dispatch（Viewer-legal）；`app_arch` 注册 `color_scheme`/`copy_monitor`/`steel_automation`/`steel_connection`（`steel_modifiers` 已有，新增子模块 `corner_cope`）；`tests/drawing/mod.rs` 注册 5 个 R8 测试模块（connection 测试拆子模块 fixtures）。
- cad-ui-core：`command_table/r8.rs` 新增 9 行；`ARGUMENT_SELECTORS` +9（R7 后、UCS 前）；新 `bim_r8_arguments.rs`（CORNERCUT/COPE/CONNECTION/MODIFYCONNECTION/STRUCTURALCONNECTION/STEELAUTOMATION/COPYMONITOR/COORDINATIONREVIEW/COLORSCHEME 解析器与 CadSession 方法）；裸 `COORDINATIONREVIEW` 经 `bare_typed_argument` 构造 `ArchCommand::CoordinationReview`；`EXPECTED_COMMAND_COUNT` **413→422**；前端 `ARGUMENT_COMMANDS` **371→380**（末尾仍 `LOADFAMILYTYPE`）。
- desktop-ui：catalog/domain/grammar/helpers 接入 9 命令；`bim-tabs.ts` 9 行 pending 改 live（`bim.color_scheme` 为 action `colorScheme`；其余为对应命令）；新增托盘面板 `bim.color_scheme`（kind `bimColorScheme`，`BimColorSchemeBody`）；`actions.ts`/`panel-actions.ts`/`tray.ts`/`slots.ts`/`registry.ts`/`tray-body.tsx` 同步；`command-text.ts` 为 COLORSCHEME/CONNECTION/STRUCTURALCONNECTION 保留参数大小写。
- i18n：新增 7 个 `bim.colorscheme.*` 键（hint/label/min/max/color/apply/invalid），键数 **11312→11319**；19 个计数测试文件同步。
- 文案：`bim.pending.kernel` 移除已实现的颜色方案/连接/复制监视/协调审查，保留链接/族类型编辑与族几何加载/图例数据与独立明细表对象/工作共享等；`bim.pending.steel` 改为全 live 说明（键保留）；同步 `domain-pending-copy`/`ui-copy-clean-batch9`。
- fixture：`pendingTools` **16→7**（剩 `link_ifc/link_ifc_model/link_revit/link_revit_model/reload_latest/sync/worksets`）；tray 新增 `bim.color_scheme`；fixture 总数 51。
- 插件镜像：`plugins/ai-agent/src/domains/command-ownership.ts` 加入 9 个命令（`COLORSCHEME/CONNECTION/MODIFYCONNECTION/STRUCTURALCONNECTION/STEELAUTOMATION/CORNERCUT/COPE/COPYMONITOR/COORDINATIONREVIEW`），子模块提交 + gitlink。
- 无新 Cargo 依赖/patch；颜色方案新表使 `.ymodel` 写 minor **104**（`FORMAT_MINOR=104`，`FORMAT_MINOR_COLOR_SCHEME=104`；`cad-store-zip` 表条目 50→51、新增 `color_scheme_gate`、低 minor 带表拒绝）。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **5989 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1706 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **625 passed** |
| `cargo test -p cad-store-zip --locked` | lib **49 passed**；集成测试 6+5+8+4 通过（含 `color_scheme_minor`） |
| `cargo test -p cad-history --lib --locked` | **44 passed** |
| `cargo test -p cad-domain --lib --locked` | **403 passed** |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **6961 passed / 0 failed** |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS（修复 copy_monitor doc/zip、color_scheme doc_lazy_continuation、steelauto 未用变量） |
| `check-i18n.py` | OK，**11319 keys** |
| `check-file-size.py` | OK，**8752 files / limit 1000**（connection 测试拆子模块 fixtures） |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r8-2026-12-30/`：`01-filter.png`、`02-colorscheme.png` + 2 log + README；探针 `scripts/lib/linux-bim/r8-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-filter.png`：BIM 状态栏出现“选择过滤器”按钮（右下）；点击后弹出“对象选择过滤器”对话框；`clickedStatusItem=true`、`filterDialogPresent=true`、`cad command rejected=0`、`done:true`。
- `02-colorscheme.png`：建筑选项卡“颜色方案”打开左侧托盘中颜色方案面板（规则名称/最小面积/最大面积/颜色（#RRGGBB）/应用，填 Small/0/10/#3C6E9A）；`COLORSCHEME Small 0 10 #3C6E9A` 直接命令返回 `accepted:true`；`clickedButton=颜色方案`、`colorPanelPresent=true`、`clickedApply=true`、`cad command rejected=0`、`done:true`。
- 证据仅 UI 入口/命令链路证据，不做像素 diff、性能或完整钢连接三维外观验收。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 所有连接板/自动化/角切割/切口几何仅在 fake extrude/Boolean modeler 上验证命令契约；真实 `SolidCoreModeler` 对矩形板挤出与手构切割盒的布尔未运行验证。
- `CONNECTION` 连接板为世界轴对齐矩形板，不包含螺栓/焊缝/真实节点板形状；最近点平行重叠 tie-break 取重叠中点；不连接柱/板等其他类别。
- `COPYMONITOR` 不支持 per-entity render 属性和 Shape/Opaque/Compound 几何；指纹为 Debug 文本 FNV-1a；名称截断规则已文档化；ERASE 只删实体不删 BIM 行，review 以实体缺失判 source_missing。
- `COORDINATIONREVIEW` 不清除/接受问题，仅只读报告。
- `COLORSCHEME` 仅单 `"Area"` 方案、仅图例 swatch 着色（房间实体几何不重绘），不记录 undo；规则重叠按顺序第一条命中。
- 彩色图标禁用态使用 CSS `:has()`，需 WebView 支持（项目其它样式已使用）；26px 大图标/禁用灰度仅截图与源码断言，未做全量尺寸/暗色主题回归。
- 剩余 7 个 pending 工具（4 个链接模型、`WORKSETS`/`SYNC`/`RELOAD_LATEST`）未在本轮实现；Design Library 等联网内容按指示不实现，插件体系沿用既有设计。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
