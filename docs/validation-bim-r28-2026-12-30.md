# BIM 域 R28：装配重命名、视图/信息类面板审计加固（2026-12-30，总第 335 轮）

本轮 4 个子代理并行（`r28-assemblyrename`、`r28-assemblyrenameui`、`r28-viewpanelsaudit`、`r28-infopanelsaudit`），`r28-registry` 统一接线（共 5 个）。用户可见文案不出现产品名/开发说明。

## 1. 本轮新增/改进能力

| 能力 | 行为摘要 |
|---|---|
| 装配重命名 `ASSEMBLYRENAME <old> <new>` | 恰两个空白分隔字段，字段引号/转义规则同 `FAMILYTYPE`（未引号 token 中 `"` 字面量；双引号字段 `\"`/`\\`；闭合引号后空白/结尾；控制字符/未闭合/尾随/字段数错误 → `assemblyrename.payload`）；旧/新 name trim 1..=64 无控制（`assemblyrename.name`）；按 category `assembly` BIM name 或 `Identity Data/Name` 精确查找（大小写敏感；多候选取最小 EntityId）；`old==new` no-op 不写不抬 revision；新名被其它 assembly 占用 → `assemblyrename.duplicate`；找不到 `assemblyrename.not_found`；更新 marker TEXT 内容、BIM name、Identity Data Name/Title、Assembly Data Name，保留 MemberCount/Members/Origin 与成员；一 revision/一步 undo/redo；诊断 `assembly.renamed`（含 nothing written）；拒绝零写入。 |
| 装配面板行内重命名 | `BimAssemblyTools` 每行新增“重命名装配”按钮 → 行内输入（预填当前名）+ 确定/取消；`quoteAssemblyRenameField`/`assemblyRenameCommand` 对含空白/`"`/`\` 的名字加双引号并转义，生成 `ASSEMBLYRENAME <old> <new>`；新名 trim 1..=64 无控制、同名/非法禁用并显示 `bim.assembly.invalid`；Enter 确认/Escape 取消；不乐观更新/不写 status/无 I/O；取消复用 `tool.cancel`；新增 2 键 `bim.assembly.rename/rename_apply`。 |
| 视图类 BIM 面板审计加固 | `BimViewRange`/`BimViewTemplates`/`BimViewFilters`/`BimDesignOptions`/`BimGlobalParameters`：输入框 21→22px、列表行/选行按钮 18→22px、设计选项标签 min-height 22px；固定宽输入补 `max-width:100%`/`min-width:0`/`overflow-wrap:anywhere`、ViewRange 按钮行 flex-wrap；输入补 `title`/`aria-invalid`，禁用按钮 `title` 用既有 invalid 键；设计选项/全局参数行补 `aria-pressed` + 轻高亮；ViewRange 根改 `<section aria-label>`、两个 Apply 用 aria-label/title 区分、crop 输入补 title、字段非法用 `role=alert` 显示首个阻塞字段（复用 `status.tool_parameter.invalid`）；空列表 `role=status`；无新键/无假成功。 |
| 信息类 BIM 面板审计加固 | 修复真实缺陷：Worksets 名称尾部 `ASSIGN` 未勾选时会被宿主当标志 → 未勾选尾部 ASSIGN（大小写不敏感）本地拒绝 invalid，勾选时发 `WORKSETS <name> ASSIGN`；phasing/color-scheme/cover 控制字符补拒 C1 0x80–0x9f；Cover 名称改按 Unicode 码点计数（emoji 33–64 不再误拒）；Link 路径 `width:18rem` 补 `max-width:100%`/`min-width:0` 防窄托盘截断；worksets assign checkbox 22px+aria-label；Levels 无文档显示 no_document、行按钮 title/aria 带 level 名、保留宿主字段 key；SystemBrowser 行 title/Select aria 含组件名；Addins 新增 `addins.css` 作用域样式/换行/省略；其余 Phasing/ColorScheme/Cover/Link/Query/Browse 锁定现状。 |
| 装配重命名 UI/后端口径 | 前端 grammar 本地拒绝空/65/控制/字段数≠2/未闭合/尾随；Rust parser 空/超长解析后由 app 报 `assemblyrename.name`，控制由 parser→payload；合法行两端一致；`old==new` no-op 由宿主。 |

## 2. 注册、计数、i18n

- 基础 `CommandId` 新增 `AssemblyRename`（**460→461**，Work-only）；`ArchCommand::AssemblyRename(AssemblyRenameInput{old_name,new_name})`（`payload_extra/assembly.rs`；arch.rs 保持 1000 行）；`app_arch.rs` `assembly` 改 `pub(crate)`；`tests/drawing/mod.rs` 注册 `bim_r28_assembly_rename`。
- cad-ui-core：`command_table/r23.rs` 追加 ASSEMBLYRENAME；`ARGUMENT_SELECTORS` 在 ASSEMBLYLIST 后 +1；新 `bim_r25_arguments.rs` 调用 `cad_app::parse_assembly_rename_argument`（错误 `assemblyrename.payload: {error}`）；`command_vocabulary` +1；`EXPECTED_COMMAND_COUNT` **460→461**；snap_grid +1；旧尾片断言同步（round18 `len-14..len-11` … ASSEMBLYRENAME `len-1..`）。
- 前端：`ARGUMENT_COMMANDS` **423→424**（末项 ASSEMBLYRENAME）；grammar `isAssemblyRenameArgument`（quotedFields，2 字段，trim 1..=64 无控制，requiresArgument）；catalog `bim.assembly.rename`+`bimBedit`；BIM_COMMANDS/command-text（保留大小写）/helpers 同步；精确列表/registry/suggestions 同步。
- i18n 新增 2 键（`bim.assembly.rename/rename_apply`），**11488→11490**；33 个计数测试同步；插件镜像 BIM 集合加 `ASSEMBLYRENAME`。
- 修复：assemblyrename 测试 Harness 缺 `depths()` E0599 → 补回；r28-registry 测试 typed line 尾随空白期望多两个空格 → 按实际 trim 语义更新；r26-registry 旧 8 assembly 键测试→10 键（加 rename/rename_apply）；cargo fmt 重排。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6296 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1852 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **710 passed** |
| `cargo test -p cad-store-zip --locked` | 集成 6/4 等通过（lib 49，未改 store） |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7600 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11490 keys** |
| `check-file-size.py` | OK，**9071 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r28-2026-12-30/`：`01-rename.png`、`02-worksets.png` + 2 log + README；探针 `scripts/lib/linux-bim/r28-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-rename.png`：清空 + KEYNOTE + SELECTALL，装配面板创建 Tower A 后点击行内“重命名装配”，输入预填 `Tower A`，改为 `Tower B` 后确定（`applyDisabled=false`）；宿主 `assemblies=[{"name":"Tower B","memberCount":1}]`；面板行显示 `Tower B` + `1 个成员` + `重命名装配`/`删除装配`；无拒绝。
- `02-worksets.png`：协作 > 工作集面板；名称输入 `Team ASSIGN`、未勾选“分配所选对象”：应用按钮 disabled，`role=alert` 显示“请输入 1–64 个字符且不含控制字符的工作集名称。”；无拒绝。
- 两份日志均 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 装配重命名：无批量重命名；同文档唯一/大小写敏感；`old==new` no-op；重命名后旧名 not_found；TEXT 非 TEXT seeded 行仅改 BIM/psets；打开编辑器立即因同名显示 invalid 偏吵（已知）；中文输入法回车未处理 IME；窄托盘输入+确定/取消/错误换行未目视。
- 视图面板：ViewRange 2D 且 viewRange 空瞬态会立即显示 invalid alert（复用 `status.tool_parameter.invalid`）；未做 @media coarse pointer 40px（统一 22px 基准）；无真实窄托盘截图；aria-pressed 浅蓝底色未目视。
- 信息面板：Worksets 尾部 ASSIGN 修复仅前后端规则；Cover 码点计数；Addins 新 CSS 视觉未目视；Levels/SystemBrowser 行 aria 未读屏；22px 基准 vs 共享 dock 既有 21px 输入/20px 树行未统一（另范围）。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
