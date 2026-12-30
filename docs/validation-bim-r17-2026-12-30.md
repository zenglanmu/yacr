# BIM 域 R17：视图过滤器参数条件、带引线注释标记、标高符号、文件后台视图（2026-12-30，总第 324 轮）

本轮 5 个子代理并行（`r17-viewfilterparam`、`r17-viewfilterparamui`、`r17-keynoteleader`、`r17-spotelevation`、`r17-backstage`），`r17-registry` 统一接线（共 6 个）。用户可见文案不出现产品名/开发说明；UI 参考官方 2026 帮助页截图（仅 `/tmp` 对照，不复制资源）。

## 1. 本轮新增能力

| 能力 | 行为摘要 |
|---|---|
| 视图过滤器参数条件 | `tables/view-filters.json` 行扩展可选成对 `parameter`（1..=64 无控制、单 token 语义）/`value`（1..=128 无控制、可含空格）；严格 codec 拒绝半对/空/未知字段/非法值；category-only 表仍写 minor **108**，任一行带条件写 **110**（`FORMAT_MINOR=110`、`FORMAT_MINOR_VIEW_FILTER_PARAMS=110`；108/109 category-only 可开，<110 带参数表按 `unsupported_minor` 拒绝；表条目/档位/全部 minor 断言同步）。语法 `VIEWFILTER ADD <name> <category> [PARAM <parameter> <value...>]`（PARAM 大小写不敏感、最多一个；PARAM 前最后 token=category、其余 join 为 name；PARAM 后首 token=parameter、其余 join 为 value；无 PARAM 行为逐字不变）。匹配 `cad_db::ViewFilter::matches`：category（`*` 或 ASCII 忽略大小写）AND 可选参数条件——遍历全部 psets，`property.name == parameter`（精确、大小写敏感）且值文本 trim 后等于 value（Text 原值、Integer/Real 用 Display、Bool true/false、Null 不匹配）；无 psets/无 key 不匹配；`*`+条件仍要求属性满足。APPLY/CLEAR/LIST、会话隐藏写入、不写文档语义不变；LIST/诊断在带条件时追加 parameter/value 信息。 |
| 视图过滤器面板条件输入 | `BimViewFilters` 新增“参数（可选）”“值（可选）”两输入；两者都空 → 旧 category-only 命令；都非空且合法 → `VIEWFILTER ADD <name> <category> PARAM <parameter> <value>`；只填一个/非法 → 禁用添加并提示；新增 2 个 `bim.viewfilters.parameter/value` 键。 |
| 带引线注释标记 `KEYNOTELEADER <x> <y> <dx> <dy> <key>` | 5 token（前 4 带符号小数；key 单 token 1..=64 无控制/无空白）；x/y/dx/dy 有限 ≤1e6，标签位置 `(x+dx,y+dy)` 仅需有限（可达 ±2e6）；`dx==0 && dy==0`（含 -0.0）按 `keynoteleader.offset` 拒绝零写入；创建 Model `AcDbText`（内容=key，标签位置，左/下，字高 2.5）+ leader `AcDbLine`（锚点 `(x,y,0)`→标签），固定 TEXT 先/LINE 后、active_layer、draw_order 递增；BIM 挂 TEXT：category `keynote`、自动名 `Keynote N`（与 KEYNOTE 共用计数）、psets Identity Data（Category/Name/Key/Text/X/Y/LeaderX/LeaderY）；一 revision/一步 undo/redo；诊断 `keynoteleader.applied`（锚点/标签/两实体 id）。 |
| 标高符号 `SPOTELEVATION <x> <y>` | 2 个带符号小数；x/y 有限 ≤1e6；标高值来自活动视口 `work_plane.origin.z`（不是命令参数），文本 `format!("{:.2}")`（-0.0 归一为 0.00，正数不带 +）；未知视口 `spotelevation.viewport`；Model `AcDbText`（内容=格式化标高，锚点 (x,y,0)，左/下，字高 2.5）；BIM category `spot_elevation`、自动名 `Spot Elevation N`、psets Identity Data（Category/Name/Text/X/Y/Elevation Real=z）；一 revision/一步 undo/redo；诊断 `spotelevation.applied`；每次新建。 |
| BIM 域文件后台视图 Backstage | 点击 BIM 蓝色“文件”选项卡打开全屏后台页（`role="dialog"`/`aria-modal`，覆盖 ribbon+canvas，保留标题栏/状态栏）；左侧导航 9 项：信息（`SHELL_ACTIONS.fileinfo`）/新建（`NEW`）/打开（`OPEN`）/保存（`SAVE`）/另存为（`SAVEAS`）/导出（`EXPORT`）/打印（`PLOT`）/关闭（`CLOSE`）/选项（`SHELL_ACTIONS.options`），全部真实 token + `itemEnabled`/`runItem` 准入，禁用不派发，点击后执行并关闭；右侧仅显示真实 status 字段（documentLabel、域名称、entityCount、importCount、backend、adapter、canOpen、canFit 或 `fileinfo.empty`），不伪造路径/最近文件。Esc/遮罩/关闭按钮/右上文件按钮关闭并回到先前非 File 页签；仅 `bim.file` 触发，其它域不拦截；`DomainRibbonBand` 用 `onClickCapture`+`stopPropagation` 最小集成（不改 File tab 原 listener/ribbonTab 语义）；无新 i18n 键（另存为复用 `selection_filter.save_as`）。 |

## 2. 注册、计数、i18n 与文案

- 基础 `CommandId` 新增 `KeynoteLeader`、`SpotElevation`（**445→447**，均 Work-only）；`ArchCommand` 2 变体 + `KeynoteLeaderInput{x,y,dx,dy,key}`、`SpotElevationInput{x,y}`；`app_arch.rs` 注册 `keynote_leader`/`spot_elevation`；`tests/drawing/mod.rs` 注册 2 个 R17 测试模块。
- cad-ui-core：`command_table/r16.rs` 2 行；`ARGUMENT_SELECTORS` 在 ROOMTAG 后 +2；新 `bim_r16_arguments.rs`（KEYNOTELEADER 5 token/key 校验；SPOTELEVATION 2 decimals）；`point_style/argument_command.rs` 2 臂；`command_vocabulary` +2；`EXPECTED_COMMAND_COUNT` **445→447**；snap_grid selector +2；旧 selector 尾片断言更新（round14 `len-15..-11`、round15 `len-11..-6`、round16 `len-6..-2`、round17 `len-2..`）。
- 前端：`ARGUMENT_COMMANDS` **408→410**（末项 `SPOTELEVATION`）；KEYNOTELEADER/SPOTELEVATION grammar 带 `requiresArgument: true`（无裸命令形式）；catalog 2 行（`bim.item.keynote_leader`+`bimLeader`；`bim.item.spot_elevation`+`bimElevation`）；command-domains/command-text（KEYNOTELEADER 保留大小写）/helpers 同步；3 个精确列表测试与 3 个长度/末项测试同步；`command-suggestions` 前缀查询同步；`bim-r15-registry.test.ts` 面板键检查更新（viewfilters body 9→11、NEW_KEYS 14→16）。
- i18n 新增 4 键（`bim.viewfilters.parameter/value` + `bim.item.keynote_leader/spot_elevation`），**11426→11430**；21 个计数测试同步。
- 插件镜像：`plugins/ai-agent/src/domains/command-ownership.ts` 加入 `KEYNOTELEADER/SPOTELEVATION`（子模块提交 + gitlink）。
- 修复：viewfilters cad-db 测试局部变量 `snapshot` 遮蔽函数（E0618，重命名 roundtrip）；KEYNOTELEADER 零偏移创建零长度 LINE 被 DB 拒绝 → 前置拒绝 `keynoteleader.offset` 并更新测试；两个新 grammar 加 `requiresArgument: true`（裸命令本地拒绝）；keynote leader cherry-pick 测试冲突按新语义解决；cargo fmt 重排。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6184 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1784 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **678 passed** |
| `cargo test -p cad-store-zip --locked` | lib **49 passed**；全量集成测试通过 |
| `cargo test -p cad-history --lib --locked` | **44 passed** |
| `cargo test -p cad-domain --lib --locked` | **403 passed** |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7262 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11430 keys** |
| `check-file-size.py` | OK，**8937 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r17-2026-12-30/`：`01-backstage.png`、`02-viewfilterparam.png`、`03-annotations.png` + 3 log + README；探针 `scripts/lib/linux-bim/r17-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-backstage.png`：点击“文件”打开 Backstage（`backstagePresent=true`）；左侧导航按钮为 `文件信息/新建/打开图纸/保存/另存为.../导出…/出图/关闭图纸/选项`；右侧信息页显示真实图纸/实体数/渲染后端/设备等字段。
- `02-viewfilterparam.png`：执行 `SCOPEBOX 0 0 4 3 Zone`、`VIEWFILTER ADD Boxes scope_box PARAM Name Zone`、`VIEWFILTER APPLY Boxes` 全部 accepted，管理 > 视图过滤器面板显示 4 个输入（名称/类别/参数/值）与列表 `Boxes`（`viewFilters=["Boxes"]`）。
- `03-annotations.png`：执行 `KEYNOTELEADER 1 1 2 1 A1`、`SPOTELEVATION 5 2`、`FIT` 全部 accepted；实体数 7；画面可见带引线文本 A1 与标高 0.00（字高 2.5 在模型单位下偏大导致两行文字视觉重叠，属已知限制）。
- 三份日志均 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 视图过滤器参数条件：仅匹配 BIM psets 中单个属性 key/value（不支持嵌套/多条件 AND/OR、不覆盖显示样式、不按参数值规则如 >、<、包含）；parameter 大小写敏感；Real 匹配依赖 Display 文本；表无 undo；APPLY 隐藏视觉未在含 BIM 构件样本中逐项验收。
- KEYNOTELEADER：零偏移拒绝（无零长度 leader）；文本字高 2.5 相对小模型偏大；无 keynote 库/自动编号映射/多行；每次新建。
- SPOTELEVATION：标高值取当前活动视口 work_plane.origin.z（不关联 Level 表/楼层标高自动更新）；文本两位小数无单位/符号；无 leader/标高符号图形；每次新建。
- Backstage：仅 BIM 域 File tab 拦截；无完整 Tab 焦点陷阱（仅初始聚焦/关闭恢复）；覆盖层 31px/26px/z-index 46 为硬编码；遮罩外圈 16px 可点击；另存为复用 `selection_filter.save_as` 文案；未做真实鼠标/键盘/窄窗视觉回归。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
