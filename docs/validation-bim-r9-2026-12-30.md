# BIM 域 R9：链接模型、工作集/本地同步/重载最新（2026-12-30，总第 316 轮）

本轮 6 个子代理并行（`r9-linkifc`、`r9-linkrvt`、`r9-linksession`、`r9-linkui`、`r9-worksharing`、`r9-worksharingui`），`r9-registry` 统一接线。BIM 功能区剩余 7 个 pending 官方工具全部落地，`pendingTools` **7 → 0**。用户可见文案不出现产品名或开发说明（同时把 `bim.item.link_revit`/`bim.item.link_revit_model`/`connector.rvt.name`/`open.notice.detail.rvt` 的 Revit 字样改为 RVT/IFC 格式名）。

## 1. 本轮新增能力

| 能力 | 语法/入口 | 行为与边界 |
|---|---|---|
| 链接 IFC `LINKIFC` / `LINKIFCMODEL` | `LINKIFC <path.ifc>`、`LINKIFCMODEL <path.ifc>`；插入 > 链接 IFC / 协作 > 链接 IFC 模型 action 打开 `BimLink` 面板 | 会话层经 `HostResources::read_named_file` 读文件（宿主 1 MiB 上限；`link.path`/`link.read`/`unsupported-runtime: link`）；`IfcImporter` 导入为 `ImportedDrawing`；经 `cad_connector_acadrust::plan_xref_attach` 作为 **xref 链接参考**合并进当前文档：唯一链接名 `LINK_<stem>`（冲突 `_2`…），xref 行（loaded、raw/resolved path）、xref 块、命名空间图层 `<name>|0`、成员 Mesh 与 placement INSERT；一 revision/一步 undo/redo；诊断 `linkifc.applied`（含 source/merge 诊断；BIM 侧表/纹理/约束/供应商记录不合并，报 `linkifc.side_tables_not_merged`）；slim 构建无 `formats-ifc` 时 `linkifc.import` 明确拒绝。 |
| 链接 RVT `LINKREVIT` / `LINKREVITMODEL` | `LINKREVIT <path.rvt|rte>`、`LINKREVITMODEL <path.rvt|rte>`；插入 > 链接 RVT 模型 / 协作 > 链接 RVT 模型 action 打开 `BimLink` 面板 | 会话层同上；`RvtImporter` 导入（无几何/元数据/损坏/超限 → 稳定 `linkrevit.import: ...`，保留上游 `NO_GEOMETRY`/`NOT_A_REVIT_FILE` 等；无 `formats-rvt` 时 `unsupported-runtime: linkrevit`）；导入成功且有实体时走与 IFC 相同的 xref 块合并（唯一名 `LINK_<stem>`、xref 行/块/层/INSERT、一 revision/一步 undo）；成功诊断 `linkrevit.applied`；零实体但 Ok 的族元数据结果也按 NO_GEOMETRY 拒绝，不伪装空链接。**rvt 0.31 对典型 RVT 仅给元数据/预览体，通常按名拒绝**；真实 RVT 几何预览未验证。 |
| 工作集 `WORKSETS` | `WORKSETS <name> [ASSIGN]`；协作 > 工作集 action 打开 `BimWorksets` 面板 | 新文档表 `tables/worksets.json` 单行 `[{active, worksets, assignments, synced_revision}]`（worksets 1..=256 唯一规范名，active 属于列表，assignments key 十进制 EntityId→workset，synced_revision u64；无表=未配置）；命令创建/追加工作集并设为 active；`ASSIGN` 对当前选择 1..=64 个整顶层实体写入/覆盖 assignments（不改几何/BIM）；同内容 no-op；一 revision，不记录 undo（patch/inverse 备好）；诊断 `worksets.applied`。`.ymodel` 写 minor **104→105**，低 minor 带表 `unsupported_minor`，旧档无表可开。 |
| 同步 `SYNC` | `SYNC`（裸命令；协作 > 同步直接执行） | 无参数；要求工作集表存在（`worksets.not_configured`）；记录 `synced_revision = 写前 revision` 并写表（该写使 revision+1，稳定同步 revision = `synced_revision+1`）；诊断 `worksets.synced`；写表一 revision、不记录 undo。no-op 判定：存储 `synced_revision == 写前 revision`。 |
| 重新载入最新 `RELOADLATEST` | `RELOADLATEST`（裸命令；协作 > 重新载入最新直接执行） | 无参数；目标修订 = `synced_revision + 1`；当前 <= 目标 → `worksets.up_to_date`；否则需要回退 `current-target` 步：检查撤销历史 `undo_depth` 足够（不足在撤销前 `worksets.cannot_reload` 零变化）；循环调用现有 `undo_drawing`（回退步骤进 redo 栈），再用 `rewind_revision_for_reload(target)` 把 revision 置回目标；`worksets.reloaded`；不重写 worksets 表。已知边界：同步后若混入不记录 undo 的写入但旧 undo 步骤足够，计数检查可能错配（cad-history 步骤不带 revision），已文档化。 |
| 链接面板 `BimLink` + 工作集面板 `BimWorksets` | 托盘 `bim.link`（kind `bimLink`）、`bim.worksets`（kind `bimWorksets`） | `BimLinkBody`：路径输入 + “链接 IFC”/“链接 RVT”按钮，校验路径非空/无控制字符/扩展名（`.ifc`、`.rvt|.rte`），构造 `LINKIFC <path>`/`LINKREVIT <path>` 经 `shell.runCommand`；不本地读文件/不伪造成功。`BimWorksetsBody`：名称输入 + “分配给所选”复选框 + 应用（`WORKSETS <name> [ASSIGN]`）/同步（`SYNC`）/重新载入最新（`RELOADLATEST`）。 |

## 2. 注册、计数、i18n 与文案

- 链接命令：`ExtendedCommandId` 新增 `LinkIfc`/`LinkIfcModel`/`LinkRevit`/`LinkRevitModel`（Work-only；`ExtendedCommandId::ALL` +4）；`CommandPayload` 新增 `LinkIfc(LinkIfcCommand)`/`LinkRevit(LinkRevitCommand)`（`path:String, bytes:Vec<u8>`）；会话层 `session/link_model.rs` 读文件并派发；app `app_arch/link_ifc.rs`/`link_revit.rs` 各自做 importer + xref 合并；4 条命令加入 `COMMAND_TABLE`/`ARGUMENT_SELECTORS`（在 `LOADFAMILYTYPE` 后：`LINKIFC,LINKIFCMODEL,LINKREVIT,LINKREVITMODEL`）；前端 `ARGUMENT_COMMANDS` 末尾追加 4 项（**380→384**）；catalog/domain/grammar/command-text/helpers 同步。
- 工作集命令：`CommandId` 新增 `Worksets`/`Sync`/`ReloadLatest`（基础计数 **422→425**，均 Work-only）；`ArchCommand::Worksets(WorksetsInput { name, assign })`、单元变体 `Sync`/`ReloadLatest`；`command_table/r9.rs` 3 行；`ARGUMENT_SELECTORS` 在 `LINKREVITMODEL` 后追加 `WORKSETS,SYNC,RELOADLATEST`；`bim_r9_arguments.rs` 解析（WORKSETS 末尾 ASSIGN、name 含空格；SYNC/RELOADLATEST 仅空参数），裸 SYNC/RELOADLATEST 经 `bare_typed_argument` 构造 `ArchCommand` 单元变体；前端 `ARGUMENT_COMMANDS` **384→387**，末项 `RELOADLATEST`。
- 前端：`bim-tabs.ts` 链接 4 行 → action `linkModel`；`bim.worksets` → action `worksets`；`bim.sync` → `SYNC`；`bim.reload_latest` → `RELOADLATEST`；托盘 `bim.link`/`bim.worksets`、actions/panel-actions/slots/registry/tray-body/tray 同步；catalog 增加 WORKSETS/SYNC/RELOADLATEST；grammar 增加 3 条；`command-text.ts` WORKSETS 保留大小写；helpers 增加 3 名（链接 4 名由 linksession 加）。
- i18n：新增 13 键（`bim.link.{hint,path,ifc,rvt,invalid,title}` 6 个 + `bim.worksets.{hint,name,assign,apply,sync,reload,invalid}` 7 个），**11319→11332**；19 个计数测试同步；产品名清理 4 处（见首段）。
- fixture：`pendingTools` **7→0**（空数组）；tray 增加 `bim.link`、`bim.worksets`；fixture 总数 51。`bim.pending.kernel` 移除“链接/工作共享”不可用表述，仅保留非功能区缺口（非矩形/独立洞口与锚定洞口、族类型编辑/族几何加载、图例数据、独立明细表对象）。
- 插件镜像：`plugins/ai-agent/src/domains/command-ownership.ts` 加入 `LINKIFC/LINKIFCMODEL/LINKREVIT/LINKREVITMODEL/WORKSETS/SYNC/RELOADLATEST`（子模块提交 + gitlink）。
- 无新 Cargo 依赖/patch；工作集新表使 `.ymodel` 写 minor **105**（`FORMAT_MINOR=105`，`FORMAT_MINOR_WORKSETS=105`；cad-store-zip 表条目 51→52、新增 `worksets_gate`、低 minor 带表拒绝）。
- 实现过程中修复：linksession 4 个公开解析函数 dead_code（改为按 selector 调用）；cad-db worksets rewind 测试 revision 推进（原测试误把 2 当旧值）；worksets 面板重复文件合并取 UI 分支版本；`cargo fmt` 对 commands.rs 重排。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6012 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1716 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **633 passed** |
| `cargo test -p cad-store-zip --locked` | lib **49 passed**；集成测试 **6+5+8+6+4** 通过（含 `worksets_minor`） |
| `cargo test -p cad-history --lib --locked` | **44 passed** |
| `cargo test -p cad-domain --lib --locked` | **403 passed** |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **6988 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11332 keys** |
| `check-file-size.py` | OK，**8779 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r9-2026-12-30/`：`01-link.png`、`02-worksets.png` + 2 log + README；探针 `scripts/lib/linux-bim/r9-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-link.png`：插入选项卡显示“链接 RVT 模型”“链接 IFC”；点击“链接 IFC”打开左侧托盘“链接模型”面板（路径输入 + 链接 IFC / 链接 RVT 按钮），填入 `fixtures/ifc/synthetic-wall.ifc` 并点击“链接 IFC”：`entitiesBefore=4`、`entitiesAfter=6`，状态栏 `LINKIFC: linked model from /home/zenglanmu/...`，`linkPanelPresent=true`、`clickedLink=true`、`cad command rejected=0`、`done:true`。
- `02-worksets.png`：协作选项卡显示“工作集/同步/重新载入最新/链接 RVT 模型/链接 IFC 模型”；点击“工作集”打开面板（工作集名称、分配给所选、应用/同步/重新载入最新），填入 `Main Model` 点击应用与同步：commit log 记录 `WORKSETS`、`SYNC`，`worksetsPanelPresent=true`、`clickedApply=true`、`clickedSync=true`、`cad command rejected=0`、`done:true`。
- 证据仅 UI 入口/命令链路证据，不做像素 diff、性能或真实模型几何验收。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- `LINKIFC` 仅用仓库合成 IFC 验证；`LINKREVIT` 典型 RVT 仅元数据/预览体，按 NO_GEOMETRY 拒绝（未用真实带几何 RVT 验证成功链接）；两者通过 acadust xref planner 合并且不合并 BIM 侧表/纹理/约束/供应商记录；链接源文件 >1 MiB 会被宿主 named-file 读取上限拒绝（当前 1 MiB）；`LINKIFC`/`LINKIFCMODEL` 与 `LINKREVIT`/`LINKREVITMODEL` 语义为别名（同样链接合并）。
- `WORKSETS` 为文档级本地工作共享（无中央服务器/签出/权限）；`ASSIGN` 只写 worksets 表映射，不修改实体 BIM/几何；`SYNC` 不写外部中央文件，仅记录同步修订检查点；`RELOADLATEST` 通过撤销历史回退到同步后 revision 并用 `rewind_revision_for_reload` 回拨 revision，历史不足/混入不记录 undo 的写入时可能 `worksets.cannot_reload`（已知计数边界）；不记录 undo 的表写入不随撤销回退。
- `LINK` 面板使用文本路径输入，未接系统文件选择器；`BimLink`/`BimWorksets` 仅合成宿主截图验证，未做完整键盘/焦点回归。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
