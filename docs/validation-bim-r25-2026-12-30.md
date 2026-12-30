# BIM 域 R25：项目信息表/面板、全页签 fit 审计、视图栏与托盘可访问性（2026-12-30，总第 332 轮）

本轮 5 个子代理并行（`r25-projectinfo`、`r25-projectinfoui`、`r25-ribbonfit`、`r25-viewbaraudit`、`r25-dockaudit`），`r25-registry` 统一接线（共 6 个）。用户可见文案不出现产品名/开发说明。

## 1. 本轮新增/改进能力

| 能力 | 行为摘要 |
|---|---|
| 项目信息表与命令 | 新增 `tables/project-info.json`（单个 JSON 对象，7 个可选字段 `name/number/client/address/status/issue_date/author`，trim 1..=256 无控制；缺省/空不存、未知键/非字符串拒绝；空表视为无表）；`.ymodel` 新档位 **114**（`FORMAT_MINOR_PROJECT_INFO=114`、`FORMAT_MINOR=114`；与 109/110/111/112/113 共存 114；<114 带表 `unsupported_minor` 消息含 `tables/project-info.json`/114；旧档无表可开）。命令 `PROJECTINFO LIST` / `SET <field> <value...>` / `CLEAR <field>`（field/action 大小写不敏感；value 余下 tokens join 单空格 trim 1..=256 无控制可空格；引号按普通字符）；一次 SET/CLEAR = 一 revision + 仅 ProjectInfo dirty，无 undo（同 keynote/view_filters 表族）；相同值/未设置字段 no-op 零写零 revision；全部拒绝零写入；错误 `projectinfo.payload/action/field/value`；诊断 `projectinfo.listed/updated/cleared`。状态投影 `cad_status.projectInfo`（camelCase，`issueDate`；无字段时 None；Rust+TS parse）。 |
| 项目信息面板与 Manage 入口 | 新增 `BimProjectInfo` 面板（字段 select 7 项、值输入、应用/清除、当前 7 字段值列表、空值显示“尚未设置”、非法 `role=alert`）；BIM_TRAY 新增 `bim.project_info`；Manage > 项目设置第 10 行“项目信息”（`bimParameters` 图标）经 `SHELL_ACTIONS.projectInfo` 聚焦；fixture tray 同步、`pendingTools` 仍空；15 个新 i18n 键 `bim.projectinfo.*`。 |
| 全 BIM 页签 fit 审计 | `bim-ribbon-all-tabs-fit.test.ts` 覆盖 14 个页签：除 Manage 外各页签 zh/en 总宽精确断言 + ≤1920 + ≥100px 余量 + 无溢出 cue + 图标/标签/id 唯一；Architecture 页签 large tile min-width 60→**50px**（仅该页签 CSS），zh 总宽 1874→**1764px**，en 1898→**1808px**；Manage 由项目信息代理更新为 10 行/1047.5px；精简既有 `draw.kind.*`/`bim.item.curtain_by_face` 等 11 个标签去命令名括号（键数不变，draw.kind digest 同步）。 |
| 视图控制栏状态/可访问性加固 | shadows 错误态 `role=alert`（loading 仍 status），loading/error/ready-null 时按钮 `is-pending`/`data-pending` 且不出现 `aria-pressed`；visualStyle pending tooltip/readout 用 `bim.viewbar.visual_style.unreadable`；cut 输入补 `title`（cut.hint/cut.pending）；scale 行增加 `select:'scale'` 与 `optionCommands`（真实 `CANNOSCALE <name>`，至少一个选项/active 命令 accepted 才 live；不可拼写行不参与准入）；CSS `.bim-viewbar` 可换行、group 不挤压、select `min-width:0`（detail/style max-width 10ch→16ch 防截断）、cut 输入高 22px、文本可省略；无新键。 |
| BIM 托盘 More 面板滚动/可读性 | `.bim-dock.concept-tray` 补 `min-height:0`；`.bim-dock__more` `flex:0 1 auto; min-height:0; max-height:38%; overflow-x:hidden; overflow-y:auto; overscroll-behavior:contain`；summary `min-height:24px`、`nowrap/ellipsis`、`aria-expanded` + `title`，chevron 流内 `flex:0 0 auto`、标题 `.bim-dock__more-title` 可省略；展开后 `scrollIntoView({block:'nearest'})`；面板顺序/aria-label/聚焦清除保持。 |

## 2. 注册、计数、i18n

- 基础 `CommandId` 新增 `ProjectInfo`（**456→457**，Work-only）；`ArchCommand::ProjectInfo(ProjectInfoInput{action,field,value})`（Input 拆 `payload_extra/project_info.rs`，arch.rs 保持 1000 行）；`app_arch.rs` 注册 `project_info`；`tests/drawing/mod.rs` 注册 `bim_r25_project_info`。
- cad-ui-core：`command_table/r22.rs`（PROJECTINFO）；`ARGUMENT_SELECTORS` 在 FAMILYTYPE 后 +1；新 `bim_r22_arguments.rs`（空白 token 切分、引号普通字符、action 规范大写、field 7 字段校验保留拼写、SET value 余下 join trim 1..=256、控制整行拒绝、错误 `projectinfo.argument:`）；`command_vocabulary` +1；`EXPECTED_COMMAND_COUNT` **456→457**；snap_grid +1；旧尾片断言同步（round18 `len-10..len-7`、round19 `len-7..len-6`、round20 `len-6..len-4`、round21 `len-4..len-3`、round22 `len-3..len-2`、round23 `len-2..len-1`、round24 `len-1..`）。
- 前端：`ARGUMENT_COMMANDS` **419→420**（末项 PROJECTINFO）；grammar `isProjectInfoArgument`（LIST 1 token/ SET ≥3 字段7个/ CLEAR 2 token、value 1..=256 无控制、requiresArgument）；catalog `bim.projectinfo.title`+`bimParameters`；BIM_COMMANDS/command-text/helpers 同步；精确列表/registry/suggestions 同步。
- i18n 新增 15 键（`bim.projectinfo.title/hint/field/value/apply/clear/invalid/empty` + 7 字段标签），**11465→11480**；30 个计数测试同步；插件镜像 BIM 集合加 `PROJECTINFO`。
- 修复：cad-db project_info 测试局部 `snapshot` 遮蔽 fixture 函数 E0618 → 改 `decoded`；dockaudit 测试 `readModule` 拼接 split 兄弟导致 literal 键集合断言 → 改读原始 `BimDock.tsx`；registry 测试字段键动态模板未识别 → 允许 `bim.projectinfo.field.${...}` 动态模板 + 字段表/catalog 双重校验；family 先前无。cargo fmt 重排。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6271 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1830 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **710 passed** |
| `cargo test -p cad-store-zip --locked` | 集成 6/5/8/6/4 等通过（含 project_info_minor；lib 49） |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7508 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11480 keys** |
| `check-file-size.py` | OK，**9040 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r25-2026-12-30/`：`01-projectinfo.png`、`02-architecture.png`、`03-viewbar.png`、`04-dock.png` + 4 log + README；探针 `scripts/lib/linux-bim/r25-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-projectinfo.png`：管理 > 项目设置出现“项目信息”行；点击打开面板，选择字段 name 输入 `Demo Project`、number 输入 `A-101`、issue_date 输入 `2026-12-30` 并逐次应用后，宿主 `projectInfo={"name":"Demo Project","number":"A-101","issueDate":"2026-12-30"}`；面板当前值列表显示 项目名称 Demo Project / 项目编号 A-101 / 发布日期 2026-12-30，其余“尚未设置”。
- `02-architecture.png`：建筑页签全部按钮可见，DOM `truncated=[]`（无 `scrollWidth > clientWidth` 标签），large tile 50px 调整后布局紧凑无溢出。
- `03-viewbar.png`：`SCOPEBOX … Zone`、`VSCURRENT WIREFRAME` 后视图控制栏存在，select/输入/按钮 aria-label/title/disabled 采集成功（无拒绝）。
- `04-dock.png`：管理 > 基准与范围聚焦后，托盘 More 区 `scrollTop=575/scrollHeight=1306/clientHeight=273`，仅“基准与范围”展开（`openSummaries=["基准与范围"]`），展开 body 可见且未撑出托盘。
- 四份日志均 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 项目信息：`tables/project-info.json` 沿用全库统一行数组信封；表设置类一 revision 无 undo（同 keynote/view_filters）；SET value 不解析引号（引号按普通字符），不支持的字段/空值拒绝；未写入标题栏字段（`DRAWTITLE` 仍只 title/sheet/scale）；状态投影无字段时省略；面板切换字段用当前值初始化本地 draft（useEffect 同步），窄托盘换行未目视。
- 全页签 fit：宽度为 zh/en 1em/0.55em 估算模型；Architecture 50px tile 内容宽约 38px，英文 Select/Window 估算 37.95px 接近贴边，真实字体可能换行/轻微省略；zh `domain.tray_toggle` 75.3px > 72px label 框轻微截断；en 仍有 64 个 small 标签估算超 72px、4 个 large 超两行；仅中文界面截图，Architecture 截图 `truncated=[]`。
- 视图栏：shadows pending 文案/aria 通过源码测试，无真实失败态截图；select 16ch 宽在真实字体下的省略情况未目视；scale 行改为 `select:'scale'` + optionCommands 的行为仅模型/契约测试。
- 托盘：More 区 `max-height:38%` 在 1853×1011 截图生效（clientHeight 273/scrollHeight 1306）；展开面板高于滚动区时贴边行为依赖 WebView；`overflow-x:hidden` 可能裁掉有意横向内容（未发现）。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
