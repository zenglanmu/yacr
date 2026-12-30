# BIM 域 R23：族类型重命名/删除、属性 PSet 分组、刷新图例 UI、视图样板未登记比例修复（2026-12-30，总第 330 轮）

本轮 5 个子代理并行（`r23-vtscale`、`r23-placementlegendui`、`r23-familytypemgmt`、`r23-familytypeui`、`r23-propsgroups`），`r23-registry` 统一接线（共 6 个）。用户可见文案不出现产品名/开发说明；UI 参考官方 2026 帮助页截图（仅 `/tmp` 对照，不复制资源）。

## 1. 本轮新增能力

| 能力 | 行为摘要 |
|---|---|
| 族类型重命名/删除 `FAMILYTYPE RENAME\|DELETE` | `FAMILYTYPE DELETE <family> <type>` / `FAMILYTYPE RENAME <family> <type> <new-type>`（字段引号/转义同 `FAMILYTYPEEDIT`，1..=64 无控制；action 大小写不敏感）。按 `BimDefinition::Type` 的 `Family/Name` 文本属性 + 定义 `name` 精确查找（family/type 区分大小写）；RENAME 只改定义 `name`（保持 id 稳定，元素 `element_type` 引用继续有效并解析新名；`Family/Name`/psets/class/category/source/evidence 不变），同 family 重名 `familytype.duplicate`；DELETE 若任一 `bim_element.element_type` 引用该类型则 `familytype.in_use` 拒绝（不自动清引用），否则移除定义行；均经 `apply_bim_definitions` + `BimDefinitionsPatch` + 一步 undo/redo（一 revision）。拒绝 `familytype.payload/action/family/type/name/not_found/in_use/type/duplicate/definitions`；诊断 `familytype.renamed/deleted`（no-op 含 nothing written）。 |
| 族面板类型管理控件 | `BimFamilies` 新增 `.bim-families__manage` 区：新类型名称输入 + “重命名类型”/“删除类型”按钮；复用现有 family/type 输入，按 `familyTypeRenameCommand`/`familyTypeDeleteCommand` 构造命令（引号/转义与 FAMILYTYPEEDIT 一致）；NewName 与 TypeName 相同禁用重命名；`shell.runCommand` 派发，不本地写 status/无 I/O。3 新键 `bim.families.new_type_name/rename_type/delete_type`。 |
| 放置表格面板刷新图例 | `BimPlacementTables` 在刷新明细表组后新增“图例名称”输入 + “刷新图例”按钮，派发 `LEGENDREFRESH <name>`（1..=64 无控制可空格）；3 新键 `bim.placement.tables.legend_refresh_name/legend_refresh/legend_refresh_invalid`。 |
| 属性面板按参数集分组 | 新增 `properties-groups.ts` 纯模型：pset 行（`key` 以 `bim.pset.` 或 `label` 含 `.`）按 `label` 第一个 `.` 前前缀分组（保留 host 组/顺序；同 pset 连续；无 label 行归原组；非同组同名不合并）；`BimPropertiesBody` 在每个 pset 子组前渲染 `<h5 class="bim-dock__pset-title">Identity Data</h5>` 纯数据标题；参数行保留完整 `Pset.Prop` 标签、行内编辑/类型选择器/类型属性编辑/错误样式不变；无新 i18n 键。 |
| 视图样板未登记比例修复 | 根因：默认图 active annotation scale 为 `"1:1"` 但 `ACAD_SCALELIST` 无 `1:1` 行，SAVE 无条件捕获后 APPLY 以 `viewtemplate.scale` 拒绝。修复：SAVE 仅当 active scale 可被 `scale_by_name` 解析时捕获，否则存 `scale: null` 并附诊断 `viewtemplate.scale_unlisted`；APPLY 对表内查不到但等于当前 active scale 的已存值视为 unchanged/skip（不写 header/不抬 revision/不报错），真正未知且不等于 active 的比例仍拒绝零状态变化。`DETAIL`/`VSCURRENT`/filters/view range 等其它字段照常应用。 |

## 2. 注册、计数、i18n 与文案

- 基础 `CommandId` 新增 `FamilyType`（**455→456**，Work-only）；`ArchCommand::FamilyType(FamilyTypeInput{action,family,type_name,new_name})`；`FamilyTypeInput` 拆到 `command_payload/payload_extra/family_type.rs`（`payload_extra` 重导出，arch.rs 保持 1000 行）；`app_arch.rs` 注册 `family_type_manage`；`tests/drawing/mod.rs` 注册 `bim_r23_family_type_manage`；`lib_reexports` 导出 `parse_family_type_argument`/`FamilyTypeArgumentError`/`FamilyTypeInput`。
- cad-ui-core：`command_table/r21.rs`（FAMILYTYPE）；`ARGUMENT_SELECTORS` 在 LEGENDREFRESH 后 +1；新 `bim_r21_arguments.rs` 调用 `cad_app::parse_family_type_argument`（错误 `familytype.argument: ...`）；`command_vocabulary` +1；`EXPECTED_COMMAND_COUNT` **455→456**；snap_grid +1；旧尾片断言同步（round18 `len-9..len-6`、round19 `len-6..len-5`、round20 `len-5..len-3`、round21 `len-3..len-2`、round22 `len-2..len-1`、round23 `len-1..`）。
- 前端：`ARGUMENT_COMMANDS` **418→419**（末项 `FAMILYTYPE`）；grammar `isFamilyTypeArgument`（复用 `quotedFields`；action 大小写不敏感仅 DELETE/RENAME，DELETE 3 字段/RENAME 4 字段，名字 trim 1..=64；空/未知 action 本地拒绝，与 Rust parser 透传由 app 校验不同，已文档化）；catalog `bim.dock.tabs.families`+`bimLoadFamilyType`；BIM_COMMANDS/command-text/helpers 同步；精确列表/长度/registry/suggestions 同步。
- i18n 新增 6 键（`bim.placement.tables.legend_refresh_name/legend_refresh/legend_refresh_invalid`、`bim.families.new_type_name/rename_type/delete_type`），**11459→11465**；29 个计数测试同步；`bim-r13-ui-registry` NEW_KEYS 37→40；r23 registry 新测试覆盖 6 键。
- 插件镜像：`plugins/ai-agent/src/domains/command-ownership.ts` BIM 集合加 `FAMILYTYPE`（子模块提交 + gitlink）。
- 修复：r23 grammar `familiytype` 空参数 `fields[0]` undefined → 加 `fields.length===0` 守卫；`bim_r21_arguments` 测试 `.expect_err` 要求 `CommandPayload: Debug` E0277 → 改 `.err().expect(...)`；cargo fmt 重排。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6264 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1821 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **696 passed** |
| `cargo test -p cad-store-zip --locked` | lib **49 passed**；全量集成测试通过 |
| `cargo test -p cad-history --lib --locked` | **44 passed** |
| `cargo test -p cad-domain --lib --locked` | **403 passed** |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7447 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11465 keys** |
| `check-file-size.py` | OK，**9016 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r23-2026-12-30/`：`01-legendui.png`、`02-familymanage.png`、`03-propsgroups.png`、`04-viewtemplate.png` + 4 log + README；探针 `scripts/lib/linux-bim/r23-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-legendui.png`：`LOADFAMILY synthetic-family.rfa`、`LEGEND 0 0 Types`、`FIT` 后分析 > 放置表格面板显示“图例名称 / 刷新图例”组（`legendGroupPresent=true`）。
- `02-familymanage.png`：通过 BIM 托盘“族”面板的“重命名类型”把 Family A Type A 改为 Type C（新类型名输入 `Type C`、点击重命名），宿主 `bimFamilies` 类型为 `["Type B","Type C"]`（`managePresent=true`，无拒绝）；面板显示新类型名输入、重命名/删除按钮及 Family A 两个类型。
- `03-propsgroups.png`：清空 + `KEYNOTE 1 2 A1` + `SELECTALL` 后属性面板在 BIM 组下显示 `Identity Data` pset 小标题（`psetTitles=["Identity Data"]`），其下 Category/Name/Key/Text 行。
- `04-viewtemplate.png`：`SCOPEBOX` + `VIEWFILTER ADD/APPLY Boxes` + `DETAIL FINE` + `VSCURRENT WIREFRAME` + `VIEWTEMPLATE SAVE FinePlan`；随后 `DETAIL COARSE` + `VSCURRENT SHADED` + `VIEWFILTER CLEAR`；`VIEWTEMPLATE APPLY FinePlan` **accepted**（修复前因未登记 1:1 被拒），恢复 `detailLevel=fine`、`visualStyle=WIREFRAME`、`activeViewFilters=["Boxes"]`，画面视图控制栏显示 精细/线框。
- 四份日志均 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- `FAMILYTYPE RENAME` 保持定义 id 不变、只改显示 `name`（元素引用继续有效；id 仍含原 type 名后缀，属内部键）；仅在**未被任何元素引用**时可 DELETE；RENAME 允许 in-use；不提供批处理/类型参数复制；前端 grammar 对未知 action/字段数本地拒绝，与 host parser 的透传语义略不同；族面板重命名后参数计数由宿主 status 推送，非乐观更新。
- 属性 PSet 分组：参数行标签仍显示完整 `Pset.Prop`（可能与小标题重复）；pset 标题为纯数据文本不做 i18n；仅 `bim.pset.` 或含点 label 的行参与分组；跨 host 组同名 pset 不合并；DOM 为 `ul > li > h5` 结构（语义可后续调整）。
- 视图样板未登记比例：SAVE 对未登记 active scale 存 null 并告警（旧模板仍可能存旧值，APPLY 仅放行“等于当前 active”的未登记值）；不等于 active 的未知 scale 仍拒绝；未做多种子 scale 表组合截图。
- 图例刷新 UI 仅合成 DOM 截图，窄托盘下新组换行/高度未目视；不刷新明细表/图例以外的表。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
