# BIM 域 R21：属性可编辑行、明细表刷新、图纸/标题栏面板、面积/空间标记面板（2026-12-30，总第 328 轮）

本轮 5 个子代理并行（`r21-schedulerefresh`、`r21-schedulerefreshui`、`r21-propedit`、`r21-bimsheets`、`r21-annotationtagui`），`r21-registry` 统一接线（共 6 个）。用户可见文案不出现产品名/开发说明；UI 参考官方 2026 帮助页截图（仅 `/tmp` 对照，不复制资源）。

## 1. 本轮新增能力

| 能力 | 行为摘要 |
|---|---|
| 明细表刷新 `SCHEDULEREFRESH <name...>` | 新 `SCHEDULE` 的 BIM 身份新增 `Schedule Data` pset（`EntityCount` + `Entities` 逗号分隔实体 id，超 4 KiB 溢出 `Entities 2`…）；按 category `schedule` 查找：先精确匹配 BIM name（如 `Schedule 1`），再精确匹配 `Identity Data.Title`，多候选取最小 EntityId（诊断注明）。按当前文档 BIM 类别重新计数（排除目标自身、其它 schedule 计入；无类别 → `schedule.empty`），在原 `OriginX/OriginY` 用旧 Title/旧自动名重建同布局新表，旧实体/旧 BIM 全部移除，新实体新 id，一次 `apply_entity_changes_with_bim` + `publish_candidate_with_bim`（一 revision/一步 undo/redo）；新旧计数一致仍重建；诊断 `schedulerefresh.applied`。拒绝：`schedulerefresh.payload/name/not_found/legacy/table`、`schedule.empty`（旧表无 `Schedule Data` 按 legacy，不猜测重叠实体）。 |
| 放置表格面板刷新组 | `BimPlacementTables` 新增“明细表名称”输入 + “刷新明细表”按钮，派发 `SCHEDULEREFRESH <name>`；名称 1..=64 无控制可空格；3 个新键 `bim.placement.tables.refresh_name/refresh/refresh_invalid`。 |
| 属性面板可编辑行 | `BimPropertiesBody` 对 `selection.rows` 中 `editable:true && !mixed` 行渲染内联编辑控件（bool/options `<select>`、text/number `<input>`，未知 kind/只读/混合保持 span）：本地草稿按 row.key + scope（documentLabel/selectionKey/count/row keys）；Enter/blur 提交、Escape 取消；经 `propertyCommit`/`validatePropertyValue` 与 `setSelectedProperty(invoke,key,value)`（现有唯一属性写入通道 `cad_set_selected_property`）提交；accepted 清 draft 等下一次 status，refusal 保留输入并用 `propertyEditMessage` 显示（复用现有 `properties.edit.*`/`property.*` 键）；不写 shell.status/无新 IPC。 |
| BIM 图纸/标题栏面板 | `BIM_TRAY` 新增 `bim.sheets`（kind `drawingSheets`，复用 `drawing.panel.sheets`）与 `bim.title_fields`（kind `drawingFields`，复用 `drawing.panel.fields`）；管理 > 项目设置新增两行（action `SHELL_ACTIONS.sheets`/`titleFields` 聚焦面板，icon `bimViewports`/`bimBlockList`）；复用共享 `SheetList`/`DrawingFields`（新建/切换/重命名/复制/删除图纸、改格式、编辑标题栏字段）；无新命令/IPC/i18n 键。 |
| 注释工具面板面积/空间标记 | `BimAnnotationTools` 新增 AREATAG/SPACETAG 两组（X/Y/名称 + 应用），共享 `annotationTagCommand`（x/y signed decimal、name trim 1..=64 码点无控制、内部空白折叠单空格），`disabled` 门控，`bim.annotationtools.name` 新键；面板共 8 组。 |

## 2. 注册、计数、i18n 与文案

- 基础 `CommandId` 新增 `ScheduleRefresh`（**453→454**，Work-only）；`ArchCommand::ScheduleRefresh(ScheduleRefreshInput{name})`；`app_arch.rs` 注册 `schedule_refresh`；`tests/drawing/mod.rs` 注册 `bim_r21_schedule_refresh`。
- cad-ui-core：`command_table/r19.rs`（SCHEDULEREFRESH）；`ARGUMENT_SELECTORS` 在 SPACETAG 后 +1；新 `bim_r19_arguments.rs`（name 余下整段 trim，校验交给 app）；`command_vocabulary` +1；`EXPECTED_COMMAND_COUNT` **453→454**；snap_grid selector 列表 +1；旧尾片断言同步（round18 `len-7..len-4`、round19 `len-4..len-3`、round20 `len-3..len-1`、round21 `len-1..`）。
- 前端：`ARGUMENT_COMMANDS` **416→417**（末项 `SCHEDULEREFRESH`）；grammar 1..=64 无控制 + requiresArgument；catalog（labelKey `bim.placement.tables.refresh`+`bimSchedule`）；command-domains BIM_COMMANDS/command-text（保留 name 大小写）/helpers 同步；精确列表/长度/registry/command-suggestions 同步。
- i18n 新增 4 键（`bim.placement.tables.refresh_name/refresh/refresh_invalid`、`bim.annotationtools.name`），**11455→11459**；26 个计数测试同步；`bim-r13-ui-registry` NEW_KEYS 34→37；`bim-r16-registry` NEW_KEYS 31→32、panel keys 29。
- 托盘/fixture：`BIM_TRAY` 新增 `bim.sheets`/`bim.title_fields`；fixture tray 同步；`pendingTools` 仍 `[]`。
- 插件镜像：`plugins/ai-agent/src/domains/command-ownership.ts` 加入 `SCHEDULEREFRESH`（子模块提交 + gitlink）。
- 修复：schedulerefresh test 导入 `DatabaseId` 从 cad_db 改由 `super::*`（cad_domain）提供、`FnMut` fixture；clippy 移除未使用 `EntityRecordError` enum、`zip(old_entities)` 去 `.into_iter()`；propedit `bimPropertyCommit` `row.mixed === true` 收窄 TS2367 → `mixed: row.mixed`；propedit 测试 `propertyErrorCode(Error('something odd'))` 按既有 `String(error)` 期望 `'Error: something odd'`；cargo fmt 重排。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6232 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1807 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **693 passed** |
| `cargo test -p cad-store-zip --locked` | lib **49 passed**；全量集成测试通过 |
| `cargo test -p cad-history --lib --locked` | **44 passed** |
| `cargo test -p cad-domain --lib --locked` | **403 passed** |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7394 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11459 keys** |
| `check-file-size.py` | OK，**8991 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r21-2026-12-30/`：`01-propedit.png`、`02-schedule.png`、`03-sheets.png`、`04-tags.png` + 4 log + README；探针 `scripts/lib/linux-bim/r21-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-propedit.png`：清空图元 + `KEYNOTE 1 2 A1` + `SELECTALL` 后属性面板出现 8 个可编辑输入；将 `Identity Data.Key` 由 A1 改为 A2（Enter/blur 提交）后宿主 selection 行 `bim.pset.0.2` 值变为 A2（`afterRows` 含 `{key:"bim.pset.0.2",value:"A2",editable:true}`），界面显示 Identity Data.Key = A2、Identity Data.Text = A1。
- `02-schedule.png`：执行 `SCOPEBOX … ZoneA`、`SCHEDULE 5 5 Counts`、`SCOPEBOX … ZoneB`、`SCHEDULEREFRESH Schedule 1`、`FIT` 全部 accepted；实体数 28；画面明细表刷新为 `scope_box = 2`；分析 > 放置表格面板显示“明细表名称/刷新明细表”组与提示。
- `03-sheets.png`：管理 > 项目设置 > 图纸打开 BIM 托盘图纸面板（`drawing-sheets`），显示 1 张图纸、A4 格式选择、图纸格式按钮与 Layout1 行；同一面板列表还有“标题栏与尺寸”。
- `04-tags.png`：注释 > 注释工具面板显示 8 组（含面积标记/空间标记 X/Y/名称 + 应用）。
- 四份日志均 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- `SCHEDULEREFRESH`：仅刷新新格式（带 `Schedule Data` pset）的静态 `SCHEDULE` 表；旧表无记录按 `schedulerefresh.legacy` 拒绝；不刷新 `LEGEND`；刷新后旧表实体 id 全替换（非原地改文本）；新旧计数一致仍重建；`Schedule Data` pset 会显示在属性面板（未过滤）；按 Title 匹配时多候选取最小 id。
- 属性可编辑行：仅支持 `editable:true && !mixed` 及 bool/enum/text/number；未知 kind 保持只读；提交依赖 `cad_set_selected_property` 现有通道与 status 推送；窄托盘控件/错误换行未目视；`Identity Data` 等 pset 标量可编辑，几何/材质等行是否可编辑由宿主 `editable` 决定。
- BIM 图纸/标题栏面板：复用共享 `SheetList`/`DrawingFields`，但 `NEWSHEET`/`SHEETFORMAT`/`DRAWTITLE`/`DRAWDIM` 在前端仍归 `MECHANICAL_COMMANDS`（面板直接 `invoke('cad_command')` 可用，命令行在 BIM 域仍被前端按 mechanical 专属拦截）；`.drawing-sheet-format*` 样式仍限 mechanical 域，BIM 下格式条可能缺少专用布局样式（功能不受影响）。
- 注释工具面板新增两组仅合成 DOM 截图；名称字段 10rem 窄托盘换行/对齐未目视；前端 name 控制字符校验比后端 tokenizer 更严。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
