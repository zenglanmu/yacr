# Round 57：WBLOCK 模式、Fields 导出与公式、Web 图片、页面设置往返、动态块实例参数（minor 122）、Sysvar 62、绘图区右键菜单（2027-01-01）

> 主控合并 8 条 worktree lane、解冲突、修复、统一构建/测试/wasm 检查并推送。全部能力结论为**合成/契约级**，非 AutoCAD/ODA/vendor 验收；WebGL2 实际绘制未验证。

## 8 条并行 lane

| lane | 提交 | 交付 |
|---|---|---|
| wblock-modes | `f8ef77f1a` | `WBLOCK`/`-WBLOCK <block-name>`（旧）、`* <path>`（整图）、`SELECT <path>`（当前选择集+块闭包+依赖）；新增 `wblock.selection_empty`/`foreign_document`/`not_addressable`/`missing`/`selection_space`；`WBlockCommand.mode`/`WBlockOutput.mode,entity_count`；语法/测试/前端镜像；i18n 仅 2 条 hint |
| fields-export | `b8133e077` | ATTDEF/ATTRIB/TABLE cell 字段行导出真实 FIELD 对象与宿主句柄（`set_text_field`/`set_table_cell_field`、`ACAD_XDICTIONARY→ACAD_FIELD` 链）；`export.field_*` 7 新诊断；无字段实体不写 FIELD/FIELDLIST；DXF/DWG 往返；`export.note.fields_written` 覆盖四类宿主 |
| fields-formula | `a82bdc762` | AcExpr 有界子集（数字/`pi`/`+ - * / ^`/一元±/括号/`abs`/`sqrt`/`round`/`%<\_FldIdx N>%`/内联字段码递归/仅表格 A1 引用/范围/`sum`/`average`/`mean`/`count`/`min`/`max`/`product`）；TABLE 公式按依赖递归+环检测；`UPDATEFIELD` 所有 host 同一求值；格式图依赖图纸头具名拒绝 |
| geomapimage-web | `c504c5656` | 共享 `load_document_image_cache`（dataset textures + `BundledKind::Image` 解码，无文件系统）；Web `viewer` wasm 会话 `build_scene_with_images` + `upload_scene` 调 `upload_images`/`upload_mesh_textures`；`Session.images`/`image_issue`；失败/未解析 `image.unresolved` 进 `cad_status.error`；pure-Rust 解码 wasm 可用 |
| page-setup-io | `9e4a9bd44` | 布局 `PlotSettingsRecord` → `LAYOUT` 内嵌 `AcDbPlotSettings`（纸张/边距/单位/旋转/类型/自定义比例/设备/样式表/页名）；命名页面设置库 `ACAD_PLOTSETTINGS` 字典 + 独立 `PLOTSETTINGS` 对象往返；默认文档不写不报；`export.plot_settings_not_written`/`page_setup_not_written`；导入诊断收窄 `import.plot_scale_unsupported`/`plot_offset_unsupported`/`plot_window_unsupported`/`plot_view_unsupported`/`plot_flags_unsupported`；`docs/plot.md` 更新 |
| dynamic-block-instance | `c09e18d52` | 每 INSERT 实例参数（上游 `dynamic_block_properties(def, Some(insert))` 读保存的求值缓存）；`DrawingDatabase::entity_dynamic_parameters` 旁表 + 元素 payload `dynamic_parameters`（**minor 122** + 读门）；`cad_status.blockAttributes.selectedInsert.dynamicParameters[]`；非统一缩放无值 + `dynamic_block_instance_scale_nonuniform` Partial；`cad-db` 元素 `encode` 签名 +1 |
| ui-canvas-context-menu | `4637a10d0` | 补 `recent`（最近输入=命令行历史同规则/上限 10/扁平区）、`visibility`（隔离/隐藏/取消隔离）、`cancel`、`selection.quickproperties`、禁用项 `pendingKey` 原因、根 `aria-label`；新 `cad/right-click-gesture.ts` 4px 拖拽阈值（右键拖拽不误弹菜单、不阻断 pan/orbit、迟到 contextmenu 吞掉、blur/pointercancel 清理）；无文档不弹菜单 |
| sysvar-expand | `66c6250a4` | 闭集 53→62：`GRIDMODE`/`SNAPMODE`/`ORTHOMODE`（与 GRID/SNAP/ORTHO 共享会话开关）、`CLAYER`、`VIEWRES`、`POLYSIDES`、`FILLETRAD`、`CHAMFERA`、`CHAMFERB`；SETVAR/SYSVDLG/SYSVARMONITOR 全覆盖；i18n +9 描述键（11526→11535）；前端 `sysvar-control.ts` 62 条镜像 + 44 个 UI 计数断言同步 |

## 主控修复（合并/编译/测试阶段）

- `crates/cad-connector-acadrust/src/page_setup_library.rs` 是 `plot.rs` 的 `include!` 片段但带 `//!` 内层文档 → 25 行改为 `//`（E0753）。
- `dynamic_instance_parameters.rs` 测试 `cad_db::SemanticGeometry` → `cad_domain::SemanticGeometry`。
- `crates/cad-app/src/app_update_field_formula.rs`：表格公式 host 行 map 以 `(row,column)` 索引、A1 引用按 `(column,row)` 传递 → `cell_value` 内统一 `key=(row,column)`（修复 `field_expr_table` 2 失败：依赖顺序、环检测）。
- `cad-ui-core setvar_reads.rs`：`WALLS` 图层已在 fixture → 去掉重复创建；`VIEWRES -1` 解析拒绝文案非 `viewres.` → 断言接受 `VIEWRES argument` 文案。
- i18n 新 sysvar 描述含 “Session-only/consumed as” 等开发措辞 → 9 条 en/zh 改为用户可见文案（`system-variables.test.ts`）。
- 合并冲突：`tests/mod.rs`（`mod field_expr;` + `mod fields_export;`）。
- 环境：一次并发跑 app 测试 + npm 的 job 被 SIGKILL（资源），拆分单跑通过；Vite/磁盘状态正常。

## 实际执行（Linux）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-connector-acadrust` | **859 passed / 1 ignored**；集成 1+1+1+3 passed（2 ignored 夹具生成） |
| `cargo test -p cad-domain` | **424 passed** + 集成 2/9/14/3/3/9/3 |
| `cargo test -p cad-db` | **722 passed** + 集成 13 + 5 |
| `cargo test -p cad-store-zip` | **49 passed** + 全部集成套件 passed（含 archive 18、`dynamic_block_instance_parameters_minor`） |
| `cargo test -p cad-ui-core -- --test-threads=1` | **1909 passed / 1 ignored** + 1 + 6 |
| `cargo test -p cad-app -- --test-threads=1` | **6442 passed / 3 ignored** + 全部集成套件 passed |
| `cargo test -p cad-platform` | **101 passed** + 集成 1 |
| `cargo test -p app-web`（默认）与 `--no-default-features --features viewer` | passed |
| `cargo test -p cad-host -- --test-threads=1` | **750 passed** |
| `cargo check --workspace --all-targets --locked --offline` | 通过 |
| `cargo check -p app-web --target wasm32-unknown-unknown --locked --offline` | 通过（仅既有 warnings） |
| `cargo check -p app-web --target wasm32-unknown-unknown --no-default-features --features viewer --locked --offline` | 通过（仅既有 warnings） |
| `(cd apps/desktop-ui && npm test)` | **8212 passed / 0 failed**（含 `tsc --noEmit` + 插件 tsconfig） |
| clippy（connector `--all-targets`；domain/db/store-zip/app/ui-core/platform/representation/app-web `--lib`） | 通过（见下修复） |
| `cargo fmt --all -- --check` | 通过 |
| 静态门禁：file-size / i18n（11535 keys）/ command-docs（0 mismatches）/ file-naming / architecture（42）/ fixture-manifest（51） | 通过 |

## 边界 / NOT RUN

- **NOT RUN**：全量 `cargo test --workspace`（未触及 crate 沿用上轮证据）、Android/iOS/Windows/macOS 构建、真实 vendor 样本、AutoCAD/ODA 对照、真实 GPU 性能、WebGL2 纹理/贴图实际绘制与浏览器打开 `.ymodel`（wasm 只做编译检查+host 测试；运行时 NOT VERIFIED）、真实宿主截图（本轮无 UI 截图）。
- WBLOCK 整图未同步会话实时 file settings（与既有块导出路径一致）；SELECT 块依赖仅 INSERT 闭包（MLEADER 块内容里的块引用未收集）；DWG 实验性。
- Fields 导出：paper-space 宿主/被爆炸 INSERT/未引用块 → `export.field_host_not_written`；数组 Compound 仅首条记录承接属性字段；不可表达行保持静态文本+诊断。
- AcExpr：不含字符串/比较/连接/`sin`/`cos`/`if`/`log`（上游语法没有）；依赖图纸头的格式图具名拒绝；跨表 `table(%<\_ObjIdx n>%)` 不支持；导入侧不建模 AcExpr 自身嵌套子字段（`\_FldIdx` 只读已建模扁平 FieldRow 槽位）。
- 页面设置：fit/标准 scale、偏移/居中、窗口、打印视图、flags、shade plot 不建模不导出（导入看到非缺省仍具名 Partial）；多布局无同名 LAYOUT 的页面设置 dropped 报告；单布局异名落默认页签丢显示名（note）；DWG 命名库路径仅上游自回读。
- 动态块实例参数：只读（无动作求值/编辑）；非统一缩放无值；status 仅选中单个顶层 INSERT 时暴露；嵌套 INSERT 仅 db 读取；实例 visibility 态依赖图的 visibility 节点；未引用死文件 `snapshot/build/build_from_snapshot.rs`/`from_snapshot.rs` 仍是 5 参数 encode 未改。
- Sysvar：`CLAYER`/`VIEWRES`/工具参数为会话状态不持久化（`SYSVDLG SAVE` 含它们但重开不恢复，同既有会话令牌）；`GRIDMODE/SNAPMODE/ORTHOMODE` 与基础名共享持久化开关。
- 右键菜单：剪贴板空禁用未在生产接线（`cad_status` 无剪贴板长度；模型支持 `clipboardHasContent=false`）；“最近输入”为扁平区块（共享 ContextMenu 契约禁 submenu）；真实 WebKitGTK 下 `contextmenu`/`pointerup` 顺序仅 fake env 覆盖。
