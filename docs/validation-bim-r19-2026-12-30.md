# BIM 域 R19：详细程度、类型属性显示、注释工具扩展、Backstage 最近文件（2026-12-30，总第 326 轮）

本轮 5 个子代理并行（`r19-detaillevel`、`r19-viewbardetail`、`r19-propertiestype`、`r19-annotationtoolsext`、`r19-backstagerecent`），`r19-registry` 补齐 i18n 键与文案（共 6 个）。用户可见文案不出现产品名/开发说明；UI 参考官方 2026 帮助页截图（仅 `/tmp` 对照，不复制资源）。

## 1. 本轮新增能力

| 能力 | 行为摘要 |
|---|---|
| 详细程度 `DETAIL <COARSE|MEDIUM|FINE>` | `ViewExtras.detail_level: DetailLevel{Coarse,Medium,Fine}` 默认 Medium；`set_detail_level` 大小写不敏感接受三种 token，其它 `detaillevel.value` 拒绝。共享 base 命令（Viewer-legal，session-only，不写文档/不抬 revision/不记 undo，诊断 `detaillevel.set`）。真实显示效果：`DisplaySettings.detail_level` 参与 `Eq`/`SceneVersion`；`effective_curve_segments` 把 VIEWRES ceiling（无则默认 4096）乘 0.5/1.0/2.0 并 clamp 2..=4096；Medium 与既有输出逐字一致；解析圆/弧/椭圆不受影响（文档化为近似）。状态投影 `cad_status.detailLevel`（`coarse|medium|fine`，默认 `medium`；前端解析校验）。 |
| 视图控制栏详细程度下拉 | `viewbar-model.ts` 新增 `DetailLevel`/`DETAIL_LEVELS`/`detailLevelToken`/`detailCommand`/`detailOptions`/`detailReadout`；detail 行在 status 有合法 detailLevel 时为 live `<select>`（无 command/action/pendingKey；`select:'detail'`），缺失/非法回退 pending 行；组件渲染 `<select class="bim-viewbar__detail-select">`，选项“粗略/中等/精细”（`bim.viewbar.detail.coarse/medium/fine`），`disabled` 按真实 `DETAIL COARSE/MEDIUM/FINE` 命令 `canCommand` 判定（裸 DETAIL 不用于准入），选择后派发 `DETAIL <TOKEN>`，不本地写 status。 |
| 类型属性区显示真实参数 | 新增 `properties-type-model.ts`：从 `cad_status.bimFamilies` 与当前 `bim_type` 匹配当前类型（精确 type 名/Family: Type/Family:Type，按 status 顺序首项），过滤 `Family`/`Revit Type Parameter Metadata` 组、空白/控制字符/malformed 名并按名去重；匹配但无可见参数返回空列表。`properties-body.tsx` 在“类型属性”区显示 `Family: Type` 与参数行（label/value，title 完整值，22px 行高/52% 列），保留“编辑属性”按钮；无类型/混合/无参数回退显示更新后的 `type_pending` 文案。 |
| 注释工具面板扩展 | `BimAnnotationTools` 新增“带引线注释标记”（x/y/偏移X/偏移Y/键 + 应用，`KEYNOTELEADER`，dx=dy=0 拒绝）与“坐标符号”（x/y + 应用，`SPOTCOORDINATE`）两组；复用现有面板键 + 新增 `bim.annotationtools.dx/dy`；2 个新分区标题复用 `bim.item.keynote_leader/spot_coordinate`；6 组字段/按钮均本地校验、非法禁用、`role=alert` 提示。 |
| Backstage 最近文件页 | 导航 10 项：信息/最近文件/新建/打开/保存/另存为/导出/打印/关闭/选项；`信息`与`最近文件`为页切换（不关闭、不派发），动作项保持执行后关闭。最近页使用真实 `useRecentFiles` hook，仅进入页面时读取；列表显示 `displayName`/类型/上次打开时间（title 为 location/displayName；不伪造路径/条目）；打开准入与 StartPanel 一致（`shell.loading || !canOpen` 禁用，refusal 复用 `file.open`），点击 `recent.open(entry)` 后保持 backstage 以显示 `openError`；loading/unsupported/failed/empty 复用 `start.*` 键。 |

## 2. 注册、计数、i18n 与文案

- 基础 `CommandId` 新增 `DetailLevel`（**450→451**）；`CommandPayload::DetailLevel(DetailLevel)`；`Application::detail_level`（`app_view_extras.rs`）；`app_extras` 分派；命令表 `("DETAIL", CommandId::DetailLevel)`；`parse_detail_level_argument`；`EXPECTED_COMMAND_COUNT` 450→451；snap_grid selector +DETAIL；`command_vocabulary` + DetailLevel。`DETAIL` 为共享 base 命令（未加入 `BIM_COMMANDS`；未加入插件 BIM ownership 镜像）。
- 前端：`ARGUMENT_COMMANDS` **413→414**（末项 DETAIL）；`argument-architecture-grammar.ts` DETAIL 1 token（COARSE|MEDIUM|FINE，大小写不敏感，`requiresArgument: true`）；catalog（`catalog-view-file.ts`）新增 DETAIL（labelKey `bim.viewbar.detail`、icon `bimVisualStyle`、group view）；helpers WEB 命令表 +DETAIL；精确列表/长度测试同步（3 长度测试 414/末项 DETAIL；3 精确列表末尾 +DETAIL；registry 测试/command-suggestions 同步）。
- i18n 新增 5 键（`bim.viewbar.detail.coarse/medium/fine` + `bim.annotationtools.dx/dy`），**11440→11445**；25 个计数测试同步；`bim.dock.properties.type_pending` 仅改值（zh/en：选择单个已有族类型的图元以查看类型参数；类型切换使用上方类型选择器。/Select a single element with a loaded family type to view its type parameters; use the Type Selector above to switch types.），键数不变；`bim-r16-registry.test.ts` 的 NEW_KEYS 加 dx/dy（29→31）、panel key 集合 28 项。
- 插件镜像：本轮 `DETAIL` 为共享 base 命令，不加插件 BIM ownership（初加后按测试回退，主仓无插件变更）。
- 修复：detaillevel 测试导入 `cad_app` 在自身测试 crate 改为 `crate::render_scene`（E0433 与 cherry-pick 冲突按新 import 解决）；`bim-r16-registry` panel key 集合缺 dx/dy 导致 deepEqual 失败（NEW_KEYS 补 dx/dy）；`cargo fmt` 重排。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6213 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1797 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **690 passed** |
| `cargo test -p cad-store-zip --locked` | lib **49 passed**；全量集成测试通过 |
| `cargo test -p cad-history --lib --locked` | **44 passed** |
| `cargo test -p cad-domain --lib --locked` | **403 passed** |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7329 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11445 keys** |
| `check-file-size.py` | OK，**8969 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r19-2026-12-30/`：`01-detail.png`、`02-propertiestype.png`、`03-annotationtools.png`、`04-backstagerecent.png` + 4 log + README；探针 `scripts/lib/linux-bim/r19-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-detail.png`：执行 `DETAIL COARSE` 后视图控制栏详细程度下拉显示“粗略”（`detailSelect={value:"coarse", disabled:false, options:["粗略","中等","精细"]}`），`cad_status.detailLevel="coarse"`；属性类型区显示更新后的类型提示文案。
- `02-propertiestype.png`：清空图元后 `LOADFAMILY synthetic-family.rfa` + `KEYNOTE 1 2 A1` + `SELECTALL` + `SETTYPE "Family A" "Type A"`，属性“类型属性”区显示 `Family A: Type A` 与参数行 `W = 800.00`（`typeParamsPresent=true`，`typeParamsText="W800.00"`）。
- `03-annotationtools.png`：注释选项卡点击“注释工具”打开面板，共 6 组（含“带引线注释标记”的 X/Y/偏移 X/偏移 Y/键 与“坐标符号”的 X/Y）；`groups=6`。
- `04-backstagerecent.png`：文件 > 最近打开页显示真实最近文件列表（名称/文件类型/上次打开时间，含 fixture 与本机样本路径）；导航 10 项（文件信息/最近打开/新建/打开图纸/保存/另存为.../导出…/出图/关闭图纸/选项）。
- 四份日志均 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- DETAIL：详细程度以**曲线弦段密度**近似（乘 VIEWRES ceiling 0.5/1.0/2.0，clamp 2..=4096；解析圆/弧/椭圆不受影响），不等于官方完整模型详图级别；session-only 无持久化；`cad_status.detailLevel` 默认 medium，旧 host 无字段时 viewbar 回退 pending；视图控制栏下拉宽度 10ch 在长本地化文案可能截断，未做真实鼠标/窄窗回归。
- 类型属性区：只读显示选定类型参数（不在此处编辑；编辑走族面板 `FAMILYTYPEEDIT`）；同名 type 跨 family 取首个；Mixed/无类型/无参数回退提示；参数列表过滤 metadata 组/重复名按首个；窄托盘长值依赖 ellipsis/title。
- 注释工具面板新增两组仅合成 DOM 截图，窄托盘五字段换行/错误态未目视；零偏移 `KEYNOTELEADER` 前端禁用、后端拒绝。
- Backstage 最近页：点击最近项不自动关闭 backstage（等待宿主切换/用户关闭；失败显示 openError）；pinned 只参与排序无 pin 切换；列表显示的是 hook 提供字段（路径可能为相对/fixture 路径）；Backstage 打开后无完整焦点陷阱；最近页列表/加载/失败态未做真实鼠标/窄窗回归。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
