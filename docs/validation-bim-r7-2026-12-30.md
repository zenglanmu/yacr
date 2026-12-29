# BIM 域 R7：阶段、按面建幕墙、钢构件缩短/斜接、族载入（2026-12-30，总第 314 轮）

本轮 4 个 worktree 子代理并行实现（`r7-phasing`、`r7-curtain`、`r7-steelcut`、`r7-loadfamily`），1 个注册子代理（`r7-registry`）接入 phasing/curtain/steelcut，1 个 UI 子代理（`r7-loadfamily-ui`）补族载入面板；主控合并、解决共享文件冲突、测试、派发修复、截图验收。用户可见文案不出现参考产品名或开发说明。

## 1. 本轮新增能力

| 能力 | 语法/入口 | 行为与边界 |
|---|---|---|
| 阶段设置 `PHASING` | `PHASING <name>`；管理 > 项目设置 > 阶段 action 打开 `BimPhasing` 面板 | 新文档表 `tables/phases.json`（单行 `[{active, phases}]`；`phases` 1..=256、无重复、规范名、active 属于列表）；无表=未设置；名称未在列表则追加末尾并设为 active；相同状态 no-op 不抬 revision；一次 revision；不记录 undo（与 rebar-cover 一致，提供 patch/inverse）；`.ymodel` 写 minor **102→103**，低 minor 带表 `unsupported_minor`，旧档无表可开；诊断 `phasing.applied`；错误 `phasing.payload`/`phasing.name`。Viewer 拒绝。 |
| 按面建幕墙系统 `CURTAINBYFACE` | `CURTAINBYFACE <spacing> <mullion> <depth> [name]` | 选中恰好一个 `brep:face:<shell>/<face>` 平面面，单外环 4 条直线边形成平行四边形/矩形（对边相等、对角线中点重合、非退化、u×v 与面外法向一致）；以 origin/u/v 建局部坐标；沿 u、v 在 `0, spacing, ...` 且必含精确端点布置竖框/横框中心线；每根框为独立 `exact_solid` 长方体（竖框宽=mullion 沿 u、深=depth 沿法向、高=face height；横框同构），总框数上限 256 超出 `curtainbyface.count` 拒绝不截断；全部一次事务/一步 undo；仅首根竖框承载 BIM identity，类别 `curtain_system`，psets Dimensions Spacing/Mullion/Depth/Width/Height/VerticalMullions/HorizontalMullions/Count/Volume、Identity Data Category/Name/FaceKey/Origin*/U*/V*、可选 Level；自动名 `Curtain N`；拒绝 markers `curtainbyface.payload/spacing/mullion/depth/name/selection/foreign/not_face/not_body/no_exact/not_planar/unsupported_face/count`。不支持非四边形面、非平行四边形、多环/孔、曲线边、幕墙嵌板/门/自定义竖梃。 |
| 钢构件缩短 `SHORTEN` | `SHORTEN <START|END> <distance>` | 选中恰好一个整实体 `Body3d` 精确体，BIM 类别 `beam`/`brace`，带 Identity Data Start/End + Dimensions Width/Height；`0<distance<length`；构造覆盖新端平面以外到原端之外的切割盒并做一次精确 Boolean Subtract（无 modeler `unsupported-runtime: solid-modeler`）；写回几何与 psets（Length=L-d、Volume=Width*Height*(L-d)、ShortenDistance、移动端 Start/End 坐标）；一 revision/一步 undo；诊断 `shorten.applied`；markers `shorten.payload/end/selection/not_member/identity/geometry/distance/kernel_busy/unexpected_mass`。 |
| 钢构件斜接 `MITER` | `MITER <START|END> <angle_deg>` | 同选择/类别契约；`0<angle<90`；切割平面过所选端基线点，法向 `n = cos(angle)·o + sin(angle)·(side × o)`（0°=垂直端面，方向约定见 `steel_modifiers.rs` 模块文档），切割盒覆盖移除半空间，精确 Subtract；剩余体积按闭式解析公式校验 >0；Length/Start/End 保留（切割面过声明端中心线点），写 Volume 与 MiterAngle；一步 undo；诊断 `miter.applied`；markers `miter.payload/end/selection/not_member/identity/geometry/angle/kernel_busy/unexpected_mass`。仅 `beam`/`brace`（不含柱/板/连接），不替代完整钢节点连接制作图元；真实 SolidCore 上的手构切割盒 B-rep 行为未验证（fake modeler 契约）。 |
| 族载入 `LOADFAMILY` / `LOADFAMILYTYPE` | `LOADFAMILY <path.rfa|rft>`、`LOADFAMILYTYPE <path.rfa|rft> <type-name>`；插入 > 从库中载入 > 载入族/载入族类型 action 打开 `BimLoadFamily` 面板 | 会话层用 `HostResources::read_named_file` 读取文件（宿主上限 **1 MiB**，真实大族会按 `loadfamily.read: ... over ...` 拒绝）；`cad_connector_rvt::read_family_bytes` 读 CFB PartAtom（族名/类别/OmniClass/类型参数）；将每个命名类型写入/合并为文档 `BimDefinition::Type` 行（id `type:rvt-family:<family>:<type>`，class `FamilyType`，psets `Family`（Name/Categories/OmniClass/Taxonomies）、`Revit Type Parameters`、`Revit Type Parameter Metadata`，source connector `rvt`，evidence `Declared`）；新增可逆 definitions 整表写入路径（`apply_bim_definitions`，一 revision、一步 undo/redo，独占 history lane）；幂等/更新/跳过计数，诊断 `loadfamily.applied`；错误 `loadfamily.path/read/parse/empty/type_missing/payload`、无宿主文件系统 `unsupported-runtime: loadfamily`；Viewer 拒绝。边界：只导入族元数据/类型参数，不导入族几何/族编辑器；无 PartAtom 的族按 `loadfamily.parse` 拒绝；`.rfa` 需 ≤1 MiB。 |
| 族载入面板 | 托盘 `bim.load_family`（kind `bimLoadFamily`） | `BimLoadFamilyBody`：族文件路径 + 可选类型名两个输入；按钮“载入族”派发 `LOADFAMILY <path>`、“仅载入类型”派发 `LOADFAMILYTYPE <path> <type>`（空类型禁用）；路径校验（非空、无控制字符、`.rfa/.rft` 扩展名大小写不敏感）与后端一致；不本地读文件/不伪造成功；使用 6 个新 `bim.loadfamily.*` i18n 键。 |

## 2. 共享注册、文案与测试同步

- cad-app：`CommandId` 新增 `Phasing`、`CurtainByFace`、`Shorten`、`Miter`（Work-only）；`ArchCommand` 新增 4 变体与 Input 类型；`app_arch` 注册 `curtain_by_face`/`phasing`/`steel_modifiers`；`drawing_command_set`/`application_edit_dispatch`/`capabilities`/`lib_reexports` 同步；`tests/drawing/mod.rs` 注册 `bim_r7_curtain`/`bim_r7_phasing`/`bim_r7_steelcut`；`bim_r7_loadfamily` 由族载入提交注册。
- cad-ui-core：`command_table/r7.rs` 新增 `PHASING`/`CURTAINBYFACE`/`SHORTEN`/`MITER`；`ARGUMENT_SELECTORS` +4 并新增 r7 selector 常量；新 `bim_r7_arguments.rs` 解析器/测试（`PHASING <name>`、`CURTAINBYFACE` 3 数值+可选名、`SHORTEN/MITER <START|END> <数值>`）；`EXPECTED_COMMAND_COUNT` 409→**413**；前端 `ARGUMENT_COMMANDS` 合并后 365+2+4=**371**（LOADFAMILY/LOADFAMILYTYPE 在末尾）；`snap_grid` 精确 selector 列表同步。族载入新增 `session/load_family.rs`、`argument-extras-grammar` 路径/类型语法等。
- desktop-ui：`catalog-extended.ts`/`command-domains.ts`/`argument-architecture-grammar.ts`/`helpers-host-names-b.ts` 接入 4 命令；`bim-tabs.ts`：`bim.phasing` 改 action（阶段面板）、`bim.curtain_by_face` 改 `CURTAINBYFACE`、`bim.shorten`/`bim.miter` 改 `SHORTEN`/`MITER`、`bim.load_family`/`bim.load_family_type` 改 action `loadFamily`（同一面板）；新增托盘 kind `bimPhasing`/`bimLoadFamily` 与面板 `bim.phasing`/`bim.load_family`；`actions.ts`/`panel-actions.ts`/`tray.ts`/`slots.ts`/`registry.ts`/`tray-body.tsx` 同步；`command-text.ts` 把 `PHASING` 加入保留大小写参数（阶段名精确匹配）。
- i18n：新增 phasing 4 键（`bim.phasing.hint/name/apply/invalid`）与 loadfamily 6 键（`bim.loadfamily.hint/path/type/load/load_type/invalid`），**11302→11312**；19 个键数测试文件同步。
- 文案：`bim.pending.kernel` 移除“按面建幕墙/阶段”，将“族加载/类型编辑”改为“族类型编辑/族几何加载”，并补“独立明细表对象”；`bim.pending.steel` 改为连接/角切割/切割暂不支持，钢板/螺栓/焊缝/缩短/斜接/工作平面工具可用；同步 `domain-pending-copy`/`ui-copy-clean-batch9`。
- fixture：`pendingTools` 18→**16**（移除 phasing/curtain_by_face/shorten/miter/load_family/load_family_type 共 6 项）；tray 新增 `bim.phasing`、`bim.load_family`；fixture 总数 **51**（新增合成 `fixtures/rvt/synthetic-family.rfa`）。
- 插件镜像：`plugins/ai-agent/src/domains/command-ownership.ts` 加入 `PHASING/CURTAINBYFACE/SHORTEN/MITER/LOADFAMILY/LOADFAMILYTYPE`（子模块提交 + 父仓库 gitlink）。
- 无新 Cargo 依赖（`cad-ui-core` 仅测试 dev-dependency 启用 `cad-app/formats-rvt`，`Cargo.lock` 无变更）；无新 patch。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **5931 passed，0 failed，3 ignored**（并行时既有 mesh 任务时序用例偶发；串行通过） |
| `cargo test -p cad-ui-core --lib --locked` | **1701 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **616 passed** |
| `cargo test -p cad-store-zip --lib --locked` | **49 passed**（另含 `phasing_minor` 集成测试；以实际运行结果为准） |
| `cargo test -p cad-history --lib --locked` | **44 passed** |
| `cargo test -p cad-domain --lib --locked` | **403 passed** |
| `cargo test -p cad-connector-rvt --lib --locked` | **55 passed** |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **6945 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS（修复后） |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS（修复 steel_modifiers neg-cmp、load_family needless_return、LOADFAMILY_SELECTOR dead_code） |
| `check-i18n.py` | OK，**11312 keys** |
| `check-file-size.py` | OK（修整 `bim_r7_curtain.rs` 后；全仓文件数见提交时报告） |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` | PASS（0 mismatches / 42 packages / 51 fixture） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r7-2026-12-30/`：`01-phasing.png`、`02-loadfamily.png` + 2 log + README；探针 `scripts/lib/linux-bim/r7-evidence.js`；`scripts/capture-full.sh --no-build`；Linux Wayland + Vulkan Quadro P620；打开 `fixtures/dwg/synthetic-four-lines.dwg`，应用域 `bim`。
- `01-phasing.png`：管理选项卡显示阶段行；点击“阶段”打开左侧托盘阶段面板（提示/阶段名称/应用）；`cad_command PHASING New Construction` 返回 `accepted:true`，`phasingPanelPresent=true`，`cad command rejected=0`。
- `02-loadfamily.png`：插入选项卡显示载入族/载入族类型行；点击“载入族”打开 `BimLoadFamily` 面板，填入 `fixtures/rvt/synthetic-family.rfa` 路径并点击“载入族”；`familiesBefore=0`、`familiesAfter=1`、`familyNames=["Family A"]`，状态栏出现 `LOADFAMILY: loaded family metadata from /h...`，`loadFamilyPanelPresent=true`，`cad command rejected=0`。
- 证据仅面板/命令链路证据，不做像素 diff、性能或真实族几何验收。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 真实 `SolidCoreModeler` 对 `steel_modifiers` 手构切割盒 B-rep 的 Boolean Subtract 未运行（fake modeler 契约）；`MITER` 实际几何/体积仅闭式 + fake 覆盖。
- `PHASING` 表不进撤销（与 cover 一致）；阶段过滤/图形替换/元素阶段分配/删除合并重排未实现。
- `CURTAINBYFACE` 仅平面平行四边形面、直线框、无嵌板/幕墙门/自定义竖梃；未在真实 solidcore 上逐根验证非轴对齐轮廓。
- 族载入仅 CFB PartAtom 元数据、宿主文件上限 1 MiB、无族几何/族编辑器/内置族库搜索；真实 Autodesk 族样本未验证；无 PartAtom 族按名拒绝。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
