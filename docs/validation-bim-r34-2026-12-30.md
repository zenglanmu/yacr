# 工程图/UI 域 R34：标题栏 8 字段、BIM 域状态栏审计（2026-12-30，总第 341 轮）

本轮 3 个子代理并行（`r34-titlemore`、`r34-titlemoreui`、`r34-domainstatus`），`r34-registry` 补 3 个 i18n 键与计数（共 4 个）。本轮无新命令/新表/新 minor。用户可见文案不出现产品名/开发说明。

## 1. 本轮新增/改进

| 范围 | 行为摘要 |
|---|---|
| 标题栏 8 字段 | `DrawingTitleField` 在既有 5 字段基础上增加 `ProjectNumber`、`Client`、`IssueDate`；`ALL=[Title,Sheet,Scale,Project,Author,ProjectNumber,Client,IssueDate]`；token `project_number`/`client`/`issue_date`（大小写不敏感）；锚点：ProjectNumber `(left+3,42)`（左上第二行）、Client `(left+3,24)`（左下第二行）、IssueDate `(left+66,42)`（右上第二行）；既有 5 锚点不变；4 个标题栏单元格各两行（baseline 33/42 与 15/24，4mm 文字，不重叠）；`default_text` ProjectNumber `"PROJECT NO."`、Client `"CLIENT"`、IssueDate `"ISSUE DATE"`；`MAKEDRAWING`/`NEWSHEET` 写 8 TEXT，ProjectNumber/Client/IssueDate 优先取 `ProjectInfo.number/client/issue_date` 非空，否则默认（与既有 Project name/author 一致）；`DRAWTITLE` 支持 8 token（未知字段错误含新 token），旧表缺新锚点不补写、DRAWTITLE 返回 `drawing.title_missing`；`title_fields` 按 ALL 返回存在字段；renumber 只 Sheet；SHEETFORMAT/ALL 迁移/干净表判定遍历 ALL；实体数 19→22 等测试同步。 |
| 标题栏与尺寸面板 8 字段 | `DrawingFields` `FIELDS=['title','sheet','scale','project','author','project_number','client','issue_date']`；`LABEL_KEYS` 新增 `drawing.fields.project_number`（项目编号/Project Number）、`drawing.fields.client`（客户名称/Client Name）、`drawing.fields.issue_date`（发布日期/Issue Date）；状态/useEffect/fieldKey（sheet id + 8 titleFields 内容）扩展至 8；Apply 发送 `DRAWTITLE PROJECT_NUMBER|CLIENT|ISSUE_DATE <raw>`（不加引号、保留空格/空值）；旧文档缺字段空串可编辑、切表清 error/notice/failedField、失败字段清 aria-invalid、空坐标本地拒绝等既有审计行为保持；`title`/`aria-label`/Apply 按钮 title 含字段名；无隐式 Enter；唯一 `cad_command`。 |
| BIM 域状态栏审计 | ① 错误横幅按钮 `aria-label` 改为 `${t('error.status.open')}: ${bannerText}`（保留 title 全文）；② 3 个背景进度 chip 加 `role="status"`、`aria-live="polite"`、完整 title，内层 span 支持省略；③ 禁用命令项 `title` 复用共享 `unavailableReasonKey`/`NO_DOCUMENT_KEY`/`DOCUMENT_SCOPED_COMMANDS` 显示真实拒绝原因（无文档/忙碌/跨域/不支持），启用项才用 hintKey，pending 用 pendingText/pendingKey；④ toolStep/selection/space/静态 workset/designOption 读数补 title 全文；命令按钮/读数 min-width:0/flex:0 1 auto/nowrap/overflow hidden/ellipsis；进度/错误/notice 内层文本省略；⑤ workset select 18→22px，命令按钮/错误触发按钮 `min-height:22px`；三个 CSS 文件严格 `.domain-statusbar` 作用域；无新键/无 status/I/O。 |

## 2. 计数与一致性

- 本轮无新命令（`CommandId` 保持 **462**、`ARGUMENT_COMMANDS` **425**、`EXPECTED_COMMAND_COUNT` 462）；无新表（`.ymodel` minor 保持 **114**）；`pendingTools` 为空；插件镜像无变更（无新命令，未推送插件）。
- i18n 新增 3 键（`drawing.fields.project_number/client/issue_date`），**11503→11506**；35 个测试文件 82 处计数断言/标题同步；`drawing-fields-audit` 移除 pending 跳过逻辑，强制全部 drawing.fields 键双语存在。
- 修复：titlemore 新测试 `number` 传 `&str` 给 `Option<&str>` E0308 → `Some(number)`；titlemore 漏更新 `layout_delete.rs` 纸面实体计数 19→22 导致 sheet_numbers 2 个测试失败 → 更新；domainstatus/titlemoreui 无需修复。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6311 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1858 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **710 passed** |
| `cargo test -p cad-store-zip --locked` | 集成 6/4 等通过（lib 49，未改 store） |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7759 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11506 keys** |
| `check-file-size.py` | OK，**9105 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r34-2026-12-30/`：`01-titlefields8.png` + log + README；探针 `scripts/lib/linux-bim/r34-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-titlefields8.png`：执行 `PROJECTINFO SET name Pump Station 2`、`number PS-2026-001`、`client Acme Engineering`、`issue_date 2026-12-30`、`author Jane Q. Public`、`MAKEDRAWING` 后打开管理 > 标题栏与尺寸：面板 8 个字段（标题/图号/比例/项目名称/作者/项目编号/客户名称/发布日期），值为 `YACR DRAWING`/`SHEET 2/2`/`SCALE 1:0.01`/`Pump Station 2`/`Jane Q. Public`/`PS-2026-001`/`Acme Engineering`/`2026-12-30`；`titleFields` 投影含 8 项；图纸右下标题栏 2×2 单元格显示 `PS-2026-001` 与 `2026-12-30`（上行）、`Acme Engineering` 与 `YACR DRAWING`/`SHEET 2/2`、`Jane Q. Public` 与 `Pump Station 2`、`SCALE 1:0.01`（4 单元格各两行，不重叠）。
- 日志 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 标题栏：8 字段成品（4 单元格各两行），未含 Project Address/Status；旧表不自动补写（DRAWTITLE 新字段 `drawing.title_missing`）；`PROJECTINFO SET` 后续不自动回写已有标题栏（仅新表创建时取默认）；旧文档 `titleFields` 只返回存在字段；长文本（如长项目名/客户名）可能超出单元格未截断；未做多格式 A3/A2/ANSI 真实截图（测试覆盖锚点/迁移）；DrawingFields 8 行面板在窄托盘需滚动未目视；旧表空值仍可编辑依赖宿主报错；标题栏文本不引号不转义。
- BIM 域状态栏：错误 aria-label/进度 live/禁用原因/长文本省略/22px 为源码契约测试，未读屏/未目视；workset select 18→22px 与行内 24px 对齐、极窄宽度左右组/横幅截断、native select text-overflow、多个 role=status 播报节奏未验证。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
