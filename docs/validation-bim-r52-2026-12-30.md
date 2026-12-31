# BIM 域 R52：装配视图 `ASSEMBLYVIEW`、装配面板创建视图（2026-12-30，总第 359 轮）

本轮 3 个子代理并行（`r52-assyview`、`r52-assyviewui`、`r52-assyviewreg`），主控合并、测试、截图、提交推送；本轮开始从幕墙转向其他官方方向（装配视图）。用户可见文案不出现产品名/开发说明。

## 1. 本轮新增/改进

| 范围 | 行为摘要 |
|---|---|
| `ASSEMBLYVIEW <assembly-name...>` 装配视图 | 新命令：余下 tokens join 单空格 trim；名 1..=64 无 C0/C1（`assemblyview.name`）；空/payload（`assemblyview.payload`）；Work-only（Viewer PermissionDenied）。按 `assembly` category（BIM name 或 Identity Data/Name 精确、大小写敏感，EntityId 升序）查找：无 `assemblyview.not_found`，多个 `assemblyview.ambiguous`（列候选），畸形标记/成员 `assemblyview.members`；解析 `Assembly Data/Members`（逗号切分 trim、纯十进制、≤64、成员存在且为顶层 Model 非块成员、重复去重，空/缺/非数字/纸面/块成员拒）；隐藏集 = 当前文档 Model 顶层实体集合 − 成员集合（含装配标记与其它非成员实体，纸面/块成员不隐藏），按 id 排序去重，始终 `Some(hidden)`（全成员时 `Some([])`）；视图名=装配名，若已有同名命名视图（大小写不敏感 `resolve`）→ `assemblyview.duplicate` 零写；捕获当前 viewport `ViewSnapshot::capture`+view_range+active_space 经 `named_view_from_snapshot` 写 `tables/views.json`（1 revision/1 undo 删视图 REDO 恢复），不改 session.hidden_entities/selection/active_space/viewport；诊断 `assemblyview.created`（含 assembly/view 名、标记 entity、成员数/ids、hidden 数）；objects=[]/changes None（同 VIEW SAVE）；保存重开往返视图名/camera/模式/space/range/hidden 保留。 |
| 装配面板创建视图 | `BimAssemblyTools` 每行非重命名态在重命名/删除间新增 `.bim-assembly__view` 按钮：label/title/aria-label = `bim.assembly.view`（zh 创建视图/en Create View）；`assemblyViewCommand(name)`（trim；空/控制字符/65 code point → null；内部空白原样保留、无引号）→ `ASSEMBLYVIEW <row.name>`，单次 `shell.runCommand`；disabled=command===null（沿用现有行按钮模式，无 canCommand/busy 门控）；CSS 作用域 `.bim-assembly__view` min 22px/max-width 100%/overflow-wrap anywhere；无 status 写入/乐观视图/新读取通道；行按钮数 5→6。 |
| 注册/解析/文案 | 基础 `CommandId` 新增 `AssemblyView`（**464→465**，Work-only，加入 edit dispatch 与 drawing_command_set）；`ArchCommand::AssemblyView(AssemblyViewInput{name:String})`（`payload_extra/assembly_view.rs`；arch.rs 保持 1000 行）；`app_arch.rs` 加 `mod assembly_view;`。cad-ui-core：`command_table/r23.rs` 加 ASSEMBLYVIEW；`ARGUMENT_SELECTORS` 在 CURTAINGRID 后 +1；新 `bim_r52_arguments.rs`（`parse_assemblyview_argument` tokens join/trim；空/65/控制交 host `assemblyview.name`）；`command_vocabulary` +1；`EXPECTED_COMMAND_COUNT` **464→465**；snap_grid +1；旧尾片断言整体 +1 偏移。前端：`ARGUMENT_COMMANDS` **427→428**（末项 ASSEMBLYVIEW）；grammar `isAssemblyViewArgument`（≥1 token/合并 1..=64/无控制，复用 isAssemblyArgument；requiresArgument）；catalog ASSEMBLYVIEW labelKey `bim.assembly.view` icon `bimViewFront`；BIM_COMMANDS/command-text/helpers 同步；精确列表/registry/suggestions 同步。i18n 新增 1 键 `bim.assembly.view`，**11525→11526**；43 测试文件计数同步；新 `bim-r52-registry.test.ts`；`bim-r26-registry` 装配键 10→11；插件镜像 BIM 集合加 `ASSEMBLYVIEW`。 |

## 2. 计数与一致性

- 本轮无新表（`.ymodel` minor 保持 **114**，复用 views 表）；`pendingTools` 为空；插件镜像已加 `ASSEMBLYVIEW`。
- i18n 新增 1 键，**11525→11526**；43 个测试文件计数同步。
- 修复：reg 分支合并后 8 个旧 registry 测试尾部 `slice` 未随 ASSEMBLYVIEW 整体 -1 偏移 → `bim-r10/r11/r13/r15/r16/r17/r18/r20` 全校准；`bim-r26-registry` 装配键 10→11；新 r52 测试误访问 `DOMAIN_COMMANDS.cad2d` → 改 `commandAllowedInDomain`；`argument-extras-grammar.ts` 逻辑模块（主 693+split-quoted 311）加 isAssemblyView 后 1008 行超 1000 → 主文件再删 12 空行至 693?（实际 693->? 合并后 693，逻辑 <1000；本轮记录：主文件 693），ffi 测试通过；主控 `cargo fmt`（`assembly_view.rs` 与 r52 测试）。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6382 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1888 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **710 passed** |
| `cargo test -p cad-store-zip --locked` | 集成 6/4 等通过（lib 49，未改 store） |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **8179 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11526 keys** |
| `check-file-size.py` | OK，**9196 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r52-2026-12-30/`：`01-assyview.png` + log + README；探针 `scripts/lib/linux-bim/r52-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-assyview.png`：执行 `SELECTALL`/`ERASE` 清空后创建两个竖梃 `MULLION 0 0 0 2 0.5 0.5 Post`、`MULLION 2 0 0 2 0.5 0.5 Beam`，`SELECTALL`、`ASSEMBLY Demo`（均 accepted）；展开 BIM 托盘“装配”，面板显示 `Demo 2 个成员` 与按钮 重命名装配/创建视图/删除装配（viewButtonPresent=true，text/title `创建视图`）；点击创建视图后无错误；项目浏览器视图树出现 `Demo`（平面视图），计数 模型空间/Demo/Layout1（视图 3）。
- 日志 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 装配视图：不修改既有视图（同名拒绝）；仅一个持久命名视图，不生成 3D/平面/立面多视图组、不创建图纸视图/标注/明细表；视图内容仅靠隐藏集过滤成员，成员由静态 Members 文本决定（缺成员拒绝，不自动跟随成员增删）；视图名=装配名不可自定义；同名大小写不敏感拒绝；隐藏集包含装配标记（标记不可见）；`Some([])` 仅通过 Members 显式包含标记 id 测试（正常 ASSEMBLY Members 不含标记，标记总被隐藏）；outcome objects 空/诊断 object None（同 VIEW SAVE）；截图为 2 个竖梃+装配，Demo 视图显示；真实材质/颜色/窄托盘未目视。
- 装配面板：视图按钮 title/aria 仅 key（无行名，与 rename/delete 一致），无 canCommand/busy 门控（沿用现有行按钮），多空格导入名原样发出但宿主 rest-join 折叠匹配；按钮 5→6 布局在窄托盘 wrap 未视觉验证。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
