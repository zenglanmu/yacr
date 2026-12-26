# 机械设计域 UI / 能力复刻第 126 轮验收（2026-12-27）

本轮 2 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复并验收。本轮交付：

1. **`DESIGNTABLEIMPORT <path.csv>` 新命令**（设计表 CSV 导入，配置/覆盖原子应用；新命令 ID
   32→**33/100**）（`c40204d46`）。
2. **设计表面板导入 CSV 行**（路径输入 + 按钮 → `DESIGNTABLEIMPORT <path>`）（`6d08d76d3`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `c40204d46` | **DESIGNTABLEIMPORT**（lane `designtableimport`，35 文件 = 7 新 + 28 改）：`ExtendedCommandId::DesignTableImport`（ALL 429→430，Work-only；`requires_work_mode` 列表、selector、`selectors_all.rs`、`command_table/io.rs`、`ARGUMENT_SELECTORS`、`argument_command.rs` 分支、`session/mod.rs`、`extended.rs` 999 行）；payload `CommandPayload::DesignTableImport(DesignTableImportCommand)`（新 `payload_extra/design_table_import.rs`；`command_payload.rs` 997→999 行）；**session**：新 `session/design_table_import.rs`（路径整段 trim/需 `.csv`/无控制字符 → `design-table-import.path`；`authorize`；`read_named_file` → 失败 `design-table-import.read: cannot read {path}: {error}` / 无文件系统 `unsupported-runtime: design-table-import`；CSV → payload；`record_command("DESIGNTABLEIMPORT")`；成功错误清空 + 状态行 `DESIGNTABLEIMPORT: imported {rows} parameter row(s), {created} new configuration(s), across {configs} configuration column(s) from {path}`）+ 新 `session/design_table_csv.rs`（RFC 4180：BOM/CRLF/LF/CR/引号 `""`/字段内逗号换行/尾部空行；字段数/未闭引号/未引号引号/非有限数 → `design-table-import.csv`；表头首字段 `PARAMETER`/末字段 `BASE`/重名配置 → `design-table-import.header`）；**app**：新 `app_design_table_import.rs` + `app_dispatch.rs` 臂：语义校验在克隆 `ParamConfigTable` 上：未知参数 `design-table-import.unknown_parameter`、重复 `design-table-import.duplicate_parameter`、基值 `|csv−current|≤1e-9` 否则 `design-table-import.base`（基值不改）、新配置 `ParamConfig::new` + `PARAM_MAX_CONFIGS`（`design-table-import.config_name`/`config_cap`）；单元 = 基值 → 清除覆盖，否则覆盖 = `Expr::Num(v)`；不改 suppression/parent/description；全部通过才 `apply_param_config_table_with_rederive(next, active, tx, "design table import")`（与 CONFIGSET 同路径：活动配置有效表变化时同 revision 重导；无 undo step/history patch；no-op 无 revision/changes；诊断 `design-table-import.applied` 含 rows/configs/created/overrides）；**原子**任一错误零写入；**新配置顺序**：`ParamConfigTable` 为 `BTreeMap<String, ParamConfig>` → `param_list.configurations` 按名称序（`large, medium, small`），无法按表头顺序追加（按实际名称序实现/测试/文档化）；**边界**：`DESIGNTABLEEXPORT` 的 BASE 列来自 `param_list().rows[].value`（活动配置有效值）、配置列为有效值 → 有活动配置/有 parent 继承时导出→导入可能不严格保真（无活动配置无 parent 的主 fixture 往返精确）；只接受数字单元（无表达式）；不删除已有配置；**前端**：`argument-commands.ts` 981 行（`ARGUMENT_COMMANDS` 244→245；共享 `isDesignTablePathArgument` 提到 `argument-extras-grammar.ts`）、`command-text.ts` CASE_PRESERVING、`command-domains.ts` mechanical、`catalog.ts` 行（`draw.kind.designtableimport`, icon table, group modify）、`helpers-host-names-a.ts`、三份快照追加；`extended_vocabulary.rs` expected_work 补、`snap_grid` golden 补；i18n 两目录 `draw.kind.designtableimport`=导入设计表（CSV）/ Import design table (CSV)（draw.kind 标签 886→887；`ui-copy-clean-batch5` 887、`batch10` `LABEL_COUNT` 887 + digest 重算 zh `9e27f775…c521ed`、en `820716af…41d6956`；HINT_COUNT 752 不变）；测试 `design_table_csv.rs` 内 5 项、`tests_commands/design_table_import.rs` 11 项（导入应用/新配置/已有配置 parent 保留/活动配置重导+no-op/导出往返+再导出顺序/语义错误原子零写入/合法+非法行原子/缺失文件+无文件系统/1024 配置上限→config_cap/Viewer 拒绝）+ 前端 `design-table-import-command.test.ts`。 |
| `6d08d76d3` | **设计表导入 UI**（lane `designtableimportui`，8 文件，仅前端）：`design-table.ts`（100 行）`designTableImportCommand(path)`（trim 空/含空白控制字符 → null；否则 `DESIGNTABLEIMPORT ${path}`，保留大小写，不强制 `.csv`）；`DesignTable.tsx`（466 行）state `importPath`（成功后不清空）+ `.design-table__import` 行（在 export 行后、`role="alert"` 前）：label `import_label`（导入文件/Import file）+ 输入（占位 `import_placeholder`（文件名.csv/file.csv）/`spellCheck=false`）+ 按钮 `import_button`（导入设计表（CSV））→ `run(designTableImportCommand(importPath), 'configurations.design_table.import_invalid')`；`disabled={disabled || busy}`；单 invoke、不乐观状态；CSS `.design-table__export, .design-table__import` 共享规则；i18n `configurations.design_table.*` 27→31 键（`import_label`/`import_placeholder`/`import_button`/`import_invalid`）+ hint 追加导入说明（两目录总键 11000→11005）；`design-table.test.ts` 788→796 行（`<input` 3→4、disabled 8→10、apply-button 5→6、键 27→31 等同步）；新 `design-table-import.test.ts` 238 行（helper 纯测试 + 组件源码断言 + i18n 精确文案 + 无 CJK）。 |
| `55110a816` | 主控：clippy `while_let_loop`（`design_table_csv.rs` 未引号字段循环 → `while let`）；`plugins/ai-agent` 本地提交 `b70ad82`（机械所有权加 `DESIGNTABLEIMPORT`）→ gitlink；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + 2 份 lane 验证文档 + `docs/evidence/mechanical-ui-r126-2026-12-27/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r126-designtableimport.md`、
`docs/validation-mechanical-ui-r126-designtableimportui.md`。

## 2. 本轮用户可见变化

- 新命令 `DESIGNTABLEIMPORT <文件名.csv>` 把导出的设计表 CSV 导回文档：按配置列设置/清除参数覆盖，
  表中新配置名会建新配置；参数基值必须与文档一致（不合法则整体拒绝、不改文档）；表头/数值/参数
  名有错时给明确英文原因。
- 设计表面板多了“导入文件”输入与“导入设计表（CSV）”按钮（与上一轮导出按钮相邻），CSV 路径不含
  空格；成功后表格与几何按活动配置刷新。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core -p cad-host --all-targets --locked PASS
cargo test -p cad-app --lib --locked                              PASS 4981 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1549 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 740 passed
cargo test -p cad-ui-core design_table_import --locked            PASS 11 passed
cargo test -p cad-ui-core design_table_csv --locked               PASS 5 passed
cargo test -p cad-ui-core extended_vocabulary --locked            PASS 2 passed
cargo test -p cad-ui-core command_vocabulary --locked             PASS 28 passed
cargo test -p cad-ui-core design_table_export --locked            PASS 7 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && node --test test/design-table-import-command.test.ts test/ui-copy-clean-batch5.test.ts test/ui-copy-clean-batch10.test.ts test/zoom-argument.test.ts test/point-display-sysvar.test.ts test/zoom-window-previous.test.ts test/design-table-import.test.ts test/design-table.test.ts) PASS 54 passed
(cd apps/desktop-ui && npm test)                                  PASS 6540 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 11005 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7326 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-tauri-capabilities.py                       PASS（静态文本检查）
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；Windows/macOS/
Android/iOS 交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 项目自带截图基础设施 + 真实宿主探针

只用 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback + WebKitGTK snapshot），未用系统
截图工具。Weston headless 1600×1000 + lavapipe（软件 Vulkan），内容区 1600×931；页面内合成
DOM 事件由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动（非 OS 键鼠）；独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r126-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r126-2026-12-27/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`）+ 输出文件 |
|---|---|---|
| `r126-design-table-import.png/.log`（probe `probe-r126-design-table-import.js`，`/tmp/sw26-r94-a.ymodel`） | typed：`-PARAMETERS NEW r length 20` → `CONFIGNEW small` → `CONFIGSET small r 12` → `CONFIGNEW large` → `CONFIGSET large r 30` → `DESIGNTABLEEXPORT /tmp/r126-export.csv` → `CONFIGSET small r 99` → 导出 modified → 打开配置管理器 → 在 `.design-table__import` 行填 `/tmp/r126-export.csv` 并点“导入设计表（CSV）” → 读状态 → 再导出 after → 读状态 → typed `DESIGNTABLEIMPORT /tmp/r126-missing.csv` → 读状态；随后 cat/diff 三个文件 | `exportStatus="DESIGNTABLEEXPORT: wrote 40 bytes of CSV to /tmp/r126-export.csv; the document was not modified"`；`modifiedStatus=… /tmp/r126-modified.csv …`（`PARAMETER,large,small,BASE` / `r,30,99,20`）；`importRow=true`、`rowText="导入文件导入设计表（CSV）"`；UI 导入 → `importStatus="DESIGNTABLEIMPORT: imported 1 parameter row(s), 0 new configuration(s), across 2 configuration column(s) from /tmp/r126-export.csv"`；再次导出 `/tmp/r126-after.csv` = `PARAMETER,large,small,BASE` / `r,30,12,20`；`diff` 原始导出 vs after：**IDENTICAL**（覆盖 small 99 被 CSV 恢复为 12）；`missingStatus="design-table-import.read: cannot read /tmp/r126-missing.csv: no such file: /tmp/r126-missing.csv"`。 |

未能验证：
- 导入含**新配置列**/清覆盖/非法 CSV/原子拒绝/Viewer（无编辑权限）拒绝/无文件系统载体拒绝的
  真实 UI/宿主路径（Rust：`design_table_import` 11、`design_table_csv` 5；UI 探针只覆盖“恢复已有
  覆盖”与缺失文件；未做新配置 UI 探针）。
- 有活动配置或配置父子继承时的导出→导入保真（已知边界，lane 文档写明；主 fixture 无活动配置）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager Decals 仅为显式未提供页；Lights 仍仅两真实光源；装配 MATE TANGENT 圆锥相切未做；
   镜像零部件无派生零件/镜像实例标记。
2. 草图：圆角/倒角仅两条 LINE；构造线不能作 LOFT 轴；FIX 以当前几何为准；MIDPOINT 仅点-线/点-弧
   （非圆）；SYMMETRIC 仅 3 种形式；TANGENT 椭圆固定、仅直线可动。
3. 孔：THREAD 仅装饰构造圆；15 个公制粗牙/细牙规格；`HOLE POINT` 的 z 规则只在严格体内生效；
   FACE 的环分类/简单性仍采样（面积/形心/边界距离/中心材料归属已精确）。
4. 图纸：`SHEETFORMAT` 仅活动图纸、只换模板线与文本锚点，视图/视口坐标不迁移、多标准框并存取
   首匹配；设计表导入/导出已接通但：配置按名称序（`BTreeMap`）而非表头顺序、单元仅数字（无表达式）、
   不改基值/不删配置、有活动配置或 parent 继承时导出→导入不严格保真（边界已文档化）；`DRAWTITLE`
   依赖底边图框；EXTRUDECUT 无 UI 参数栏；Design Table、Markup/Layout 页签未实现；树选项仅“滚动
   到选中项”一个选项；`DETAILVIEW` 边界仅圆/轴对齐矩形/简单多边形；BOMROLLUP 只汇总“所有来源行
   一致”的额外列；旧读取器往返丢 rollup 行 values；闭合放样 ribbon 入口受既有 `LOFT {count:2}`
   门槛。
5. 真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮新增一个命令名 **`DESIGNTABLEIMPORT`**
（新命令 ID 计数 32 → **33/100**；能力计数 139 → **141**）；`.ymodel` minor 保持 **97**。
行为变更：新增设计表 CSV 导入命令与设计表面板导出行（Work-only）；`plugins/ai-agent` 本地提交
新增 `b70ad82`（机械所有权含 `DESIGNTABLEIMPORT`），与此前 `7972997`/`b8de27e`/`948b5d3`/
`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7` 一样仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
