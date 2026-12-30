# BIM 域 R18：注释标记库、类型切换与类型选择器、坐标符号（2026-12-30，总第 325 轮）

本轮 5 个子代理并行（`r18-keynotelib`、`r18-keynotelibui`、`r18-settype`、`r18-typeselectorui`、`r18-spotcoordinate`），`r18-registry` 统一接线（共 6 个）。用户可见文案不出现产品名/开发说明；UI 参考官方 2026 帮助页截图（仅 `/tmp` 对照，不复制资源）。

## 1. 本轮新增能力

| 能力 | 行为摘要 |
|---|---|
| 注释标记库 `KEYNOTEKEY ADD|DELETE|LIST` | 新文档表 `tables/keynote-library.json`（`[{key,text}]`，按 key 排序、1..=256 行、严格 codec；key 单 token trim 1..=64 无控制/无空白；text trim 1..=128 无控制、可含空格）；`.ymodel` 写 minor **110→111**（表条目 56→57、gate、低 minor 带表拒绝、top-tier 链 KEYNOTE_LIBRARY=111→VIEW_FILTER_PARAMS=110→…）。`ADD <key> <text...>` upsert/相同内容 no-op；`DELETE <key>` 删空移除表槽位；`LIST`/裸只读按 key 排序列 `key = text`；一 revision、不记 undo；诊断 `keynotekey.added/deleted/listed`。状态投影 `cad_status.keynoteLibrary`（`"key = text"` 排序，前端解析）。`KEYNOTE`/`KEYNOTELEADER` 在 key 命中库项时显示库 text（TEXT 内容与 pset `Text`=库文本、`Key` 仍 key；诊断追加 `text=...`），未命中/无库保持原行为。 |
| 注释标记库面板 `BimKeynoteLibrary` | 注释 > 标记“注释标记库”打开左托盘面板：键/文本输入、列表（`Key = Text`，点击同时回填键与文本）、按钮“添加/更新”“删除”；8 个 `bim.keynotelib.*` 键。 |
| 类型切换 `SETTYPE <family> <type>` | 两字段引号/转义规则与 `FAMILYTYPEEDIT` 相同（含空白/`"`/`\` 用双引号并转义）；按 family 名与 type 名精确匹配 `BimDefinition::Type`（family 名在 Family/Name 文本属性），解析到 `type:rvt-family:<family>:<type>` 引用；选择 1..=64 个整顶层实体、同文档、必须已有 BIM element；仅修改 `element_type`（保留其它 BIM 字段），一 revision/一步 undo/redo；同类型 no-op 不写；错误 `settype.payload/family/type/not_found/selection/not_bim`；诊断 `settype.applied`。 |
| 属性调色板类型选择器下拉 | `properties-body.tsx` TypeSelector 改为真实 `<select>`：从 `cad_status.bimFamilies` 提取 `Family: Type` 选项（按 status 顺序、去重、过滤空/控制字符）；JSON 数组编码值（避免冒号歧义）；当前类型按 type 名/label/`family:type` 匹配；选项真实命令 `SETTYPE` 经 `shell.canCommand` 判定准入（不再用裸 `canCommand('SETTYPE')`）；无选择/无类型/无命令 disabled；选择后经 `shell.runCommand` 派发带引号命令；不本地写 status；更新 `bim.dock.properties.type_selector_pending` 文案（不再声明不支持切换）；新增 `type-selector-model.ts`。 |
| 坐标符号 `SPOTCOORDINATE <x> <y>` | 2 个带符号小数；x/y 有限 ≤1e6；Model `AcDbText`（内容 `X: {x:.2}, Y: {y:.2}`，-0.0 归一 0.00，锚点 (x,y,0)，左/下，字高 2.5）；BIM category `spot_coordinate`、自动名 `Spot Coordinate N`、psets Identity Data（Category/Name/Text/X/Y）；一 revision/一步 undo/redo；诊断 `spotcoordinate.applied`；每次新建。 |

## 2. 注册、计数、i18n 与文案

- 基础 `CommandId` 新增 `KeynoteKey`、`SetType`、`SpotCoordinate`（**447→450**，均 Work-only）；`ArchCommand` 3 变体 + `KeynoteKeyInput{action,key,text}`、`SetTypeInput{family,type_name}`、`SpotCoordinateInput{x,y}`；`app_arch.rs` 注册 `keynote_key`/`set_type`/`spot_coordinate`；`tests/drawing/mod.rs` 注册 3 个 R18 测试模块。
- cad-ui-core：`command_table/r17.rs` 3 行；`ARGUMENT_SELECTORS` 在 SPOTELEVATION 后 +3；新 `bim_r17_arguments.rs`（KEYNOTEKEY 裸/LIST/ADD/DELETE；SETTYPE 复用 `cad_app::parse_set_type_argument`（cad-ui-core 已依赖 cad-app）；SPOTCOORDINATE 2 decimals）；`point_style/argument_command.rs` 3 臂；裸 KEYNOTEKEY → LIST；`command_vocabulary` +3；`EXPECTED_COMMAND_COUNT` **447→450**；snap_grid selector 列表 +3；旧 selector 尾片断言同步（round14 `len-18..-14`、round15 `len-14..-9`、round16 `len-9..-5`、round17 `len-5..-3`、round18 `len-3..`）。
- 前端：`ARGUMENT_COMMANDS` **410→413**（末项 `SPOTCOORDINATE`）；SETTYPE/SPOTCOORDINATE grammar `requiresArgument: true`；KEYNOTEKEY 裸/LIST 合法；SETTYPE 使用新 `isSetTypeArgument`（与 FAMILYTYPEEDIT 共用抽取的引号字段解析）；catalog 3 行（KEYNOTEKEY `bim.keynotelib.title`+`bimTag`；SETTYPE `bim.item.set_type`+`bimBlock`；SPOTCOORDINATE `bim.item.spot_coordinate`+`bimMeasureDistance`）；command-domains/command-text（KEYNOTEKEY、SETTYPE 保留大小写）/helpers 同步；精确列表/长度测试同步；`command-suggestions` 前缀查询同步。
- i18n 新增 10 键（8 个 `bim.keynotelib.*` + `bim.item.set_type/spot_coordinate`），**11430→11440**；24 个计数测试同步；`bim.dock.properties.type_selector_pending` 仅改值（zh/en，说明选择已载入族类型及无可用时仅显示类型），键数不变；`bim.dock.properties.type_pending` 仍写“类型属性切换暂不支持”（未改，限制保留）。
- 面板/功能区：`BIM_TRAY` 新增 `bim.keynote_library`（kind `bimKeynoteLibrary`），slots/registry/tray-body 同步；`SHELL_ACTIONS.keynoteLibrary`/`PANEL_ACTIONS.keynoteLibrary` 聚焦；注释 > 标记新增行 `bim.keynote_library`（icon `bimTag`）；fixture tray 同步；`pendingTools` 仍 `[]`。
- 插件镜像：`plugins/ai-agent/src/domains/command-ownership.ts` 加入 `KEYNOTEKEY/SETTYPE/SPOTCOORDINATE`（子模块提交 + gitlink）。
- 修复：settype 测试局部 `text` 遮蔽 helper（E0618）与 clippy `manual_contains`；keynotelib 测试 helper 固定用 KeynoteKey 派发 KEYNOTE/KEYNOTELEADER（改专 helper）、U+0085 先 trim 的用例改为内部含控制字符；类型选择器 `canCommand('SETTYPE')` 裸命令 false 导致整下拉禁用 → 改为按真实 option 命令 `canCommand(command)` 判定；cargo fmt 重排。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6207 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1793 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **690 passed** |
| `cargo test -p cad-store-zip --locked` | lib **49 passed**；全量集成测试通过 |
| `cargo test -p cad-history --lib --locked` | **44 passed** |
| `cargo test -p cad-domain --lib --locked` | **403 passed** |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7292 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11440 keys** |
| `check-file-size.py` | OK，**8960 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r18-2026-12-30/`：`01-keynotelib.png`、`02-typeselector.png`、`03-spotcoordinate.png` + 3 log + README；探针 `scripts/lib/linux-bim/r18-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-keynotelib.png`：执行 `KEYNOTEKEY ADD A1 Wall`、`KEYNOTEKEY ADD A2 Load Bearing Wall`、`KEYNOTE 1 2 A1` 全部 accepted 后注释 > 注释标记库打开面板，列表显示 `A1 = Wall`、`A2 = Load Bearing Wall`（`keynoteLibrary=["A1 = Wall","A2 = Load Bearing Wall"]`、`panelPresent=true`）。
- `02-typeselector.png`：清空图元后 `LOADFAMILY synthetic-family.rfa` + `KEYNOTE 1 2 A1` + `SELECTALL`，属性调色板类型下拉启用（`disabled=false`，选项 无族类型/Family A: Type A/Family A: Type B）；选择 Family A: Type A 后 `changedTo="Family A: Type A"`、属性 `bim_type` 行变为 `Type A`（SETTYPE 成功）。
- `03-spotcoordinate.png`：执行 `SPOTCOORDINATE 1 2`、`FIT` 全部 accepted；实体数 5；画面可见 `X: 1.00, Y: 2.00` 标注文本。
- 三份日志均 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 注释标记库：仅单 token key（不支持空格/层级键如 `A.1` 可含标点但无空白）；text 单行无控制；无外部 keynote 文件导入/导出、无层级/自动编号；库表无 undo；命中库文本后仅 TEXT/Text pset 使用，几何/Key 不变；现有 `KEYNOTE`/`KEYNOTELEADER` 无库时不变。
- SETTYPE：仅按已载入 `BimDefinition::Type` 精确 family/type 名切换 `element_type`，不重算几何/参数/实例关系；选择必须全部已有 BIM element；不创建新类型定义；`type_pending` 文案仍写“类型属性切换暂不支持”（属性类型参数编辑走族面板）。
- 类型选择器：当前类型按 type 名/label 匹配取首个；重复 type 名跨 family 可能首项；options 仅在 host `bimFamilies` 推送后出现（探针观察到延迟）；`<select>` 原生下拉样式/窄托盘未目视回归。
- SPOTCOORDINATE：静态文本 `X: .., Y: ..`（无 X/Y 前缀单位/真实坐标基准/引线）；每次新建；无关联更新。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
