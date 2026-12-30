# BIM 域 R27：装配删除/列表、状态栏与选择过滤器、图纸行操作加固（2026-12-30，总第 334 轮）

本轮 4 个子代理并行（`r27-assemblymanage`、`r27-assemblymanageui`、`r27-statusbaraudit`、`r27-sheetaudit`），`r27-registry` 统一接线（共 5 个）。用户可见文案不出现产品名/开发说明。

## 1. 本轮新增/改进能力

| 能力 | 行为摘要 |
|---|---|
| 装配删除 `ASSEMBLYDELETE <name...>` | 余下 tokens 单空格 join trim 1..=64 无控制可空格；按当前文档 category `assembly` 的 BIM name 或 `Identity Data/Name` 精确查找（大小写敏感；多候选取最小 EntityId 并在诊断注明）；删除 marker TEXT 与其 BIM block（成员实体不动）；`apply_entity_changes_with_bim` + `publish_candidate_with_bim` 一 revision/一步 undo/redo；诊断 `assembly.deleted`；拒绝 `assemblydelete.payload/name/not_found` 零写入；删除后同名可重建。 |
| 装配列表 `ASSEMBLYLIST` + 状态投影 | 无参只读（unit `ArchCommand::AssemblyList` 或 `CommandPayload::None`；其它 payload `assemblylist.payload`；多余参数在 parser 报 `assemblylist.payload`）；按 EntityId 升序输出 name/MemberCount/Members fallback/origin；诊断 `assembly.listed`（有行/无行/malformed skipped/safe default 计数）；零写入不抬 revision。`cad_status.assemblies` 始终数组 `[{name, memberCount}]`（camelCase；EntityId 升序；name 取 Identity Data/Name→BIM name；memberCount 取非负 Integer→Members 逗号项数→0）；Rust 构造器/unsupported/snapshot 补字段；TS parse 校验可选数组/元素严格形状。 |
| 装配面板列表与删除 | `BimAssemblyTools` 读取 `shell.status?.assemblies`（缺失/非法→空），显示装配名 + `{count} 个成员` + 删除按钮（`ASSEMBLYDELETE <name>`，不加引号）；空列表“暂无装配”；保留名称输入/创建装配；不写 status/不乐观删除/无 I/O；新增 3 键 `bim.assembly.delete/empty/members`。 |
| 状态栏与选择过滤器对话框加固 | 状态栏 `space`/`grip` 输出 `aria-label` 改为含实际值、注释比例 chip 加 `role=group`、错误横幅按钮 `aria-label` 含消息文本；选择过滤器两个 `role=listbox` 增加 ArrowUp/Down/Home/End + roving tabindex、对话框 `aria-describedby` 关联 pending note、`aria-busy`、busy 时 Apply title 提示、空列表 `role=presentation`；CSS 错误/提示 `overflow-wrap:anywhere`、option focus-visible 内缩、coarse pointer 控件 ≥40px；无新键。 |
| 图纸行操作与确认加固 | rename/copy 确认按钮在输入非法时 `disabled`（复用 `renameSheetCommand/copySheetCommand` 判定）；编辑器关闭（叉/Escape/成功/行消失）焦点回本行/邻行/新建按钮；删除确认支持 Escape 且 title/aria 带目标图纸名；`sheetLabel` `#id` 回退；CSS 行操作 `:focus-visible`/`:disabled`/`:hover:not(:disabled)`、行选择区 `overflow:hidden`、确认 hint `overflow-wrap:anywhere`、控件 22px；无新键。 |

## 2. 注册、计数、i18n

- 基础 `CommandId` 新增 `AssemblyDelete`、`AssemblyList`（**458→460**；Delete Work-only，List 只读 Viewer-legal）；`ArchCommand::AssemblyDelete(AssemblyDeleteInput{name})` 与 unit `ArchCommand::AssemblyList`（`AssemblyDeleteInput` 在 `payload_extra/assembly.rs`；arch.rs 保持 1000 行）；`tests/drawing/mod.rs` 注册 `bim_r27_assembly_manage`。
- cad-ui-core：`command_table/r23.rs` 追加两行；`ARGUMENT_SELECTORS` 在 ASSEMBLY 后 +2（ASSEMBLYDELETE、ASSEMBLYLIST）；新 `bim_r24_arguments.rs`（DELETE name join trim 空/超长/控制透传 app；LIST 空→unit，非空本地 `assemblylist.payload`）；`command_vocabulary` +2；`EXPECTED_COMMAND_COUNT` **458→460**；snap_grid +2；旧尾片断言同步（round18 `len-13..len-10` … ASSEMBLYDELETE `len-2..len-1`、ASSEMBLYLIST `len-1..`）。
- 前端：`ARGUMENT_COMMANDS` **421→423**（末项 ASSEMBLYLIST）；grammar `isAssemblyDeleteArgument`（同 ASSEMBLY 名称规则）与 `isAssemblyListArgument`（仅空参数）；catalog ASSEMBLYDELETE `bim.assembly.delete`+`bimErase`、ASSEMBLYLIST `bim.assembly.title`+`bimBlock`；BIM_COMMANDS/command-text（ASSEMBLYDELETE 保留大小写）/helpers 同步；精确列表/registry/suggestions 同步。
- i18n 新增 3 键（`bim.assembly.delete/empty/members`），**11485→11488**；32 个计数测试同步；插件镜像 BIM 集合加 `ASSEMBLYDELETE`/`ASSEMBLYLIST`。
- 修复：assemblymanage 测试 fixture 预置 SEEDED 装配导致 3 个 LIST 测试失败 → 新增 `new_empty()`/`add_fixture(...,false)`、调整期望、nameless 行改合法 BIM name=None；assembly test dead_code ORIGIN → 移除；r26-registry 旧测试 5 键→8 键（加 3 新键）；statusbaraudit 旧 hover-preview 测试 aria-label 断言同步为含实际值模板；cargo fmt 调整 assembly/status 模块与测试。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6288 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1846 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **710 passed** |
| `cargo test -p cad-store-zip --locked` | 集成 6/4 等通过（lib 49，未改 store） |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7571 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11488 keys** |
| `check-file-size.py` | OK，**9063 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --bin yacr --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r27-2026-12-30/`：`01-assembly.png`、`02-filters.png`、`03-sheets.png` + 3 log + README；探针 `scripts/lib/linux-bim/r27-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-assembly.png`：清空 + `KEYNOTE 1 2 A1` + `SELECTALL` 后打开“装配”面板，创建 `Tower A`；面板列表行显示 `Tower A` + `1 个成员` + `删除装配`（`deleteButtons=1`）；宿主 `assemblies=[{"name":"Tower A","memberCount":1}]`；无拒绝。
- `02-filters.png`：点击状态栏“选择过滤器”打开对象选择过滤器对话框（`dialogPresent=true`，2 个 listbox，18 个 option）；画面显示过滤项列表/属性列表/命名过滤器/表达式等真实控件；无拒绝。
- `03-sheets.png`：管理 > 图纸，行操作按钮 title 为 重命名图纸/复制图纸/删除图纸；点删除后进入确认（`confirmPresent=true`，确认文案“点勾删除该图纸及其图纸几何，点叉取消。”），确认按钮 title 为 `删除图纸 Layout1` / `取消`；无拒绝。
- 三份日志均 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 装配：ASSEMBLYLIST 只读无 undo；ASSEMBLYDELETE 删除 marker TEXT + BIM block，成员实体保留；删除无专用确认 UI（面板按钮直接派发；宿主接受后列表刷新）；`ASSEMBLYDELETE` 同名多候选取最小 EntityId；无装配重命名/装配视图/编辑成员；`assemblies` 投影对 malformed 行跳过（线上不计数）；BIM name 缺失行在 builder 校验下实际难构造（测试用 name=None 的合法行）。
- 状态栏/选择过滤器：方向键 roving tabindex、aria-busy、coarse pointer 40px、focus-visible 未做真实浏览器/触屏验证；BIM 状态栏禁用命令 title 仍是 hint、背景进度无 live region、错误按钮 aria-label 未含消息（另范围）；`statusbar__coords`/`view-mode` aria-label 因既有测试锁定未改。
- 图纸行操作：焦点回移可能触发滚动，`overflow-wrap:anywhere` 中文换行行数未目视；共享 `.drawing-sheets__select` 被 ViewPalette 复用，仅对行后代加 overflow hidden；未做真实键盘/窄托盘验证。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
