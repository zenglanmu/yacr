# 工程图/UI 域 R32：标题栏项目名称与作者字段、项目信息/装配/竖梃面板审计（2026-12-30，总第 339 轮）

本轮 3 个子代理并行（`r32-titlefields`、`r32-titlefieldsui`、`r32-newtoolsaudit`），`r32-registry` 补齐 2 个 i18n 键与计数（共 4 个）。本轮无新命令/新表/新 minor。用户可见文案不出现产品名/开发说明。

## 1. 本轮新增/改进

| 范围 | 行为摘要 |
|---|---|
| 标题栏项目名称/作者字段 | `DrawingTitleField` 新增 `Project`、`Author`；`ALL=[Title,Sheet,Scale,Project,Author]`；token `project`/`author`；锚点 `Project=(left+66,15)`、`Author=(left+66,24)`（标题栏右下单元格 x left+63..right、y10..29；文字高 4，Project 顶 19、Author 顶 28 不重叠；原三锚点不变）；`default_text` Project `"PROJECT"`、Author `"AUTHOR"`；`MAKEDRAWING`/`NEWSHEET` 写 5 个标题 TEXT，Project/Author 优先取文档 `ProjectInfo.name/author` 非空值，否则默认；`DRAWTITLE PROJECT|AUTHOR <raw>` 通过 ALL/field_entity 自动编辑，undo/redo 走既有路径，未知字段错误文案含 5 token；旧表无新锚点不自动补写（`title_fields` 只返回存在字段，DRAWTITLE 新字段返回 `drawing.title_missing`）；`title_fields` 自动多出两个字段；`renumber_sheet_titles` 仍只处理 Sheet；`SHEETFORMAT`/ALL 迁移按 ALL 匹配旧锚点并迁移新锚点（旧表缺字段无操作）；干净表判定遍历 ALL；实体数 17→19 等全部测试同步。 |
| 标题栏面板 5 字段 | `DrawingFields` `FIELDS=['title','sheet','scale','project','author']`，`sheet.titleFields` 读取 project/author（旧文档缺字段保持空串可编辑、Apply 交宿主判定）；Apply 发送 `DRAWTITLE PROJECT <raw>`/`DRAWTITLE AUTHOR <raw>`（不加引号、保留内部/首尾空格）；新增输入 `title`/`aria-label`/字段级 `aria-invalid`、Apply 按钮 `title=应用+字段名`、添加尺寸按钮 title；新增 2 键 `drawing.fields.project`（项目名称/Project Name）、`drawing.fields.author`（作者/Author）。 |
| 项目信息/装配/竖梃面板审计 | ① ProjectInfo SET 值空白折叠对齐宿主（trim/拒 C0+C1/内部空白折叠单空格/码点 1..=256）；② Assembly 创建按宿主 token 折叠；ASSEMBLYDELETE 仅当名称经 trim/collapse 不变时才发送（避免删除 `"A  B"` 误命中 `"A B"`；该行删除禁用，可用带引号 ASSEMBLYRENAME 先改名）；ASSEMBLYRENAME 引号/反斜杠转义、引号字段保留内部空白；状态行保留宿主空白；memberCount 要求 `Number.isSafeInteger`，超界回退 0；列表 key 改稳定 `序号:名称`（重复名也唯一、无无关行删除 index 漂移），行内重命名目标改用稳定 row key；③ 空状态误报 invalid 修正：ProjectInfo 初始空值、Assembly 初始空输入、打开重命名编辑器（草稿=原名）不再显示 alert（仅 draft≠current / name≠'' / renameDraft.trim()≠row.name 时提示，禁用门保留）；④ 三面板输入/选择/按钮补 title/aria-label/aria-invalid，错误 role=alert，取消复用 `tool.cancel`；ProjectInfo 字段/输入 21→22px、Assembly 名称输入 22px、删除/重命名 ≥22px；⑤ ProjectInfo/Assembly 窄托盘 min-width:0/max-width:100%/字段换行/错误 overflow-wrap/Assembly 列表 wrap/重命名输入限宽；Mullion CSS 已达标；无新键。 |

## 2. 计数与一致性

- 本轮无新命令（`CommandId` 保持 **462**、`ARGUMENT_COMMANDS` **425**、`EXPECTED_COMMAND_COUNT` 462）；无新表（`.ymodel` minor 保持 **114**）；`pendingTools` 为空；插件镜像无变更（未推送插件）。
- i18n 新增 2 键（`drawing.fields.project/author`），**11501→11503**；35 个测试文件 84 处计数断言/标题同步。
- 修复：newtoolsaudit 新测试期望 `ASSEMBLYRENAME "Tower  A" Tower A` 漏引号 → 改 `"Tower A"`（实际实现正确）；cargo fmt 标题项目测试；无其它。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6306 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1858 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **710 passed** |
| `cargo test -p cad-store-zip --locked` | 集成 6/4 等通过（lib 49，未改 store） |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7716 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11503 keys** |
| `check-file-size.py` | OK，**9097 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r32-2026-12-30/`：`01-titlefields.png` + log + README；探针 `scripts/lib/linux-bim/r32-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-titlefields.png`：执行 `PROJECTINFO SET name Pump Station 2`、`PROJECTINFO SET author Jane Q. Public`、`MAKEDRAWING` 后打开管理 > 标题栏与尺寸面板；面板 5 个字段（标题/图号/比例/项目名称/作者），值分别为 `YACR DRAWING`/`SHEET 2/2`/`SCALE 1:0.01`/`Pump Station 2`/`Jane Q. Public`；`titleFields` 投影含 `project=Pump Station 2`、`author=Jane Q. Public`；图纸右下标题栏可见 `Jane Q. Public`（作者）与 `Pump Station 2`（项目名称）。
- 日志 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 标题栏：仅新增 Project/Author 两字段（无 Project Number/Client/Status/Issue Date 等标题栏字段）；旧表不自动补写（DRAWTITLE 新字段拒绝 `drawing.title_missing`）；`PROJECTINFO SET` 后续不自动回写已有标题栏（仅创建新表时取默认）；旧文档 `titleFields` 仍只返回存在字段；`Pump Station 2` 在右下单元格，长名称可能超出单元格（未截断）；未做多格式 A3/A2/ANSI 真实截图（测试覆盖锚点/迁移）。
- 标题栏面板：5 行拉长面板，窄托盘滚动/换行未目视；旧表空值仍可编辑并依赖宿主报错；字段级 aria-invalid 切换 sheet 不清旧错误；标题栏文字内容不带引号/不转义。
- 新工具面板审计：ProjectInfo 值内部多空格折叠（与宿主存储一致）；Assembly 删除名称含连续空格时禁用（需先带引号重命名）；`memberCount` 超安全整数回退 0；列表 key 变更（序号:名称）；空态静默为 UI 行为；窄托盘 Assembly 列表 wrap 未目视；Mullion 未改。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
