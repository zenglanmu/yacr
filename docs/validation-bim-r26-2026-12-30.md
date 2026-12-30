# BIM 域 R26：装配创建、属性 PSet 折叠、文件后台加固（2026-12-30，总第 333 轮）

本轮 4 个子代理并行（`r26-assembly`、`r26-assemblyui`、`r26-propscollapse`、`r26-backstageaudit`），`r26-registry` 统一接线（共 5 个）。用户可见文案不出现产品名/开发说明。

## 1. 本轮新增/改进能力

| 能力 | 行为摘要 |
|---|---|
| 装配创建 `ASSEMBLY <name...>` | 选择 1..=64 个整实体且均有 BIM block（空/非 BIM/混合/子元素/块成员/foreign/missing → `assembly.selection`；>64 `assembly.count`）；名称 trim 1..=64 无控制可空格（`assembly.name`）；同文档 category `assembly` 同名（BIM name 或 Identity Data/Name，大小写敏感）→ `assembly.duplicate`；在所选实体 3D 包围盒并集中心创建 Model 空间 TEXT（内容=装配名，左/下，字高 2.5，active layer，draw_order 最大+1）；BIM identity category `assembly`、name=用户 name；psets `Identity Data`（Category/Name/Title）与 `Assembly Data`（Name/MemberCount/Members 逗号+空格分隔选择顺序 EntityId/OriginX/Y/Z）；一 revision/一步 undo/redo；诊断 `assembly.created`；Opaque/无有限 bounds → `assembly.bounds`；全部拒绝零写入。 |
| 装配面板与托盘入口 | 新增 `BimAssemblyTools`（`.bim-assembly`）：名称输入 + “创建装配”按钮，名称 trim 1..=64 无控制可空格，派发 `ASSEMBLY <name>`；非法 `role=alert` `bim.assembly.invalid`；不写 shell.status/无 I/O/无新状态逻辑；BIM_TRAY 在 `bim.load_family` 后新增 `bim.assembly`（kind `bimAssembly`），slots/registry/tray-body/fixture tray 同步；无 ribbon 行（仅托盘 More 面板）；5 个新键 `bim.assembly.title/hint/name/create/invalid`。 |
| 属性 PSet 分组可折叠 | `properties-groups.ts` 新增 `bimPsetCollapseKey`/`bimPsetIsCollapsed`/`bimPsetSetCollapsed`/`bimPsetToggleCollapsed`/`bimPsetSectionId`；`BimPropertiesBody` 本地 `collapsedPsets` state（默认展开），PSet 标题 `h5` 内 `<button class="bim-dock__pset-toggle" aria-expanded aria-controls>` + chevron + 标题文本；折叠时不渲染该 pset 参数行（展开恢复）；按 `group + NUL + pset` 隔离；不持久化/不写 status/无新键；非 pset 行、行内编辑/类型选择器/类型属性编辑保持。 |
| 文件后台加固 | 审计 10 项导航全部真实（信息/最近打开为页面，新建/打开/保存/另存为/导出/出图/关闭为真实命令，选项为真实 shell action；PLOT 本地打开 PlotDialog、Options/About popup 消费链核对）；最近文件页真实 `useRecentFiles`（loading/unsupported/failed/open error/empty 复用既有键）；修复：aria-modal 对话框 Tab/Shift+Tab 焦点陷阱（首尾循环、可聚焦元素过滤、遮罩 tabIndex=-1 仅指针关闭）；最近文件 loading 的 sr-only 由页面标题改为 `fileinfo.row.loading`（加载中/Loading）；移除内容区重复 h3 标题及死 CSS（保留 header h2 与 section aria-label）；无布局溢出缺陷；无新键。 |

## 2. 注册、计数、i18n

- 基础 `CommandId` 新增 `Assembly`（**457→458**，Work-only）；`ArchCommand::Assembly(AssemblyInput{name})`（Input 拆 `payload_extra/assembly.rs`，arch.rs 保持 1000 行）；`app_arch.rs` 注册 `assembly`；`tests/drawing/mod.rs` 注册 `bim_r26_assembly`。
- cad-ui-core：`command_table/r23.rs`（ASSEMBLY）；`ARGUMENT_SELECTORS` 在 PROJECTINFO 后 +1；新 `bim_r23_arguments.rs`（`split_whitespace` join 单空格 trim、保留大小写/引号普通字符、空/超长/控制透传由 app 报 `assembly.name`）；`command_vocabulary` +1；`EXPECTED_COMMAND_COUNT` **457→458**；snap_grid +1；旧尾片断言同步（round18 `len-11..len-8`、round19 `len-8..len-7`、round20 `len-7..len-5`、round21 `len-5..len-4`、round22 `len-4..len-3`、round23 `len-3..len-2`、round24 `len-2..len-1`、round25 `len-1..`）。
- 前端：`ARGUMENT_COMMANDS` **420→421**（末项 ASSEMBLY）；grammar `isAssemblyArgument`（≥1 token、trim 1..=64 无控制、requiresArgument）；catalog `bim.assembly.title`+`bimBlock`；BIM_COMMANDS/command-text/helpers 同步；精确列表/registry/suggestions 同步。
- i18n 新增 5 键（`bim.assembly.title/hint/name/create/invalid`），**11480→11485**；31 个计数测试同步；插件镜像 BIM 集合加 `ASSEMBLY`。
- 修复：无需派发修复（装配后端/UI/折叠/后台审计合并后一次通过编译；registry 无需修补）；cargo fmt 重排。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6280 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1835 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **710 passed** |
| `cargo test -p cad-store-zip --locked` | 集成 8/6/4 等通过（lib 49，未改 store） |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7537 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11485 keys** |
| `check-file-size.py` | OK，**9052 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r26-2026-12-30/`：`01-assembly.png`、`02-psetcollapse.png`、`03-backstage.png` + 3 log + README；探针 `scripts/lib/linux-bim/r26-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-assembly.png`：清空 + `KEYNOTE 1 2 A1` + `SELECTALL` 后打开 BIM 托盘“装配”面板（`panelPresent=true`），输入名称 `Tower A` 后“创建装配”可用（`createDisabled=false`）并点击创建；实体数 2（原 KEYNOTE + 装配标记 TEXT），画面可见装配标记文本 Tower A（与 A1 文字重叠）；无命令拒绝。
- `02-psetcollapse.png`：选中 KEYNOTE 图元属性面板 `Identity Data` PSet 标题；点击切换后 `expandedBefore=["true"]` → `expandedAfter=["false"]`，Identity Data 下参数行不再渲染（可见行数 23，仅余其他组/类型属性等）；标题仍显示 `Identity Data`。
- `03-backstage.png`：文件 > 最近打开：backstage 存在，导航 10 项，标题“最近打开”（信息页标题为“文件信息”），真实最近文件列表 10 条（DWG/YMODEL/GLB/SKP 路径/类型/上次打开时间）；无拒绝。
- 三份日志均 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 装配：仅创建标记与成员记录（无装配视图/编辑/删除专用命令；删除标记用普通 ERASE）；BIM name=用户 name（非自动名），同文档唯一、大小写敏感、不跨打开文档检查；选择必须是有 BIM block 的整实体（多实体墙体只选首实体）；标记文本内容为装配名、字高 2.5，可与作注文字重叠；`Assembly Data/Members` 分隔为逗号+空格；`OriginZ` 为包围盒中心；未投影装配列表到状态/UI。
- 装配面板：仅托盘 More 面板（无 ribbon 行）；仅合成 DOM 截图，窄托盘换行未目视；选择数量提示未实现。
- 属性 PSet 折叠：仅本地 state 不持久化；折叠时卸载行导致 aria-controls 指向的节点暂时不存在（真实浏览器/读屏未验证）；标题行高由约 19→22px；未做多 PSet 折叠/窄托盘截图。
- 文件后台：仅源码契约测试；focus trap 实际浏览器 Tab/Shift+Tab 未实测；标题栏 30px 与 backstage inset 31px 的 1px 缝隙保留未改；未做真实键盘 Esc/读屏测试。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
