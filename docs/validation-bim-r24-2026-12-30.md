# BIM 域 R24：属性参数标签去前缀、Manage 标签精简、房间标记面板、图纸格式条布局（2026-12-30，总第 331 轮）

本轮 4 个子代理并行（`r24-propslabels`、`r24-ribbonlabels`、`r24-roomtagui`、`r24-sheetlayout`），主控合并、验收测试、截图、提交推送（本轮无新命令/新表/新 i18n 键，不需要 registry 接线）。用户可见文案不出现产品名/开发说明。

## 1. 本轮新增/改进能力

| 能力 | 行为摘要 |
|---|---|
| 属性参数标签去 PSet 前缀 | 新增 `psetParameterLabel(row, pset)` 纯 helper（`row: unknown` 安全读 label）：在 PSet 子组下把 `label` 形如 `${pset}.${rest}` 的显示名剥为 `rest`（只剥第一个前缀，`Pset.A.B`→`A.B`、`A.B.C` 在 `A.B` 下→`C`；空 rest/无点/其他 pset/无 label 原样）；完整原名保留在行 `title`、可编辑输入 `aria-label` 与 `placeholder` 使用去前缀显示名；row.key/row 数据/顺序/混合/只读/可编辑/类型选择器/类型属性编辑/错误行为不变；PSet 小标题仍纯数据 `<h5>`。 |
| 族类型管理（上轮已交付）面板文案/宽度回归 | 见 R23；本轮不改。 |
| Manage 小按钮标签精简 | 修改 4 个共享 `draw.kind.*` 文案（键数不变，11465）：`draw.kind.purge` 清理未使用项/Purge Unused；`draw.kind.sysvdlg` 系统变量/System Variables；`draw.kind.block_list` 块定义列表/Block List；`draw.kind.dimstyle` 标注样式/Dimension Style；去掉括号内命令名（命令提示保留在 hint）。`bim.settings` 面板宽度 197→185px，zh-CN Manage 总宽 1059.5→**1047.5px**（英文 1098px），1920 下仍无截断（DOM `scrollWidth > clientWidth` 的 ribbon 按钮为空）；`bim-ribbon-manage-fit` 精确期望同步、未放宽 ≤1920/无溢出断言；`ui-copy-clean-batch10` 的 draw.kind LABEL_DIGEST 同步。 |
| 注释工具面板房间标记组 | `BimAnnotationTools` 新增第 9 组 `room_tag`：X/Y/名称 + 应用，派发 `ROOMTAG <x> <y> <name...>`（x/y signed decimal、name trim/内部空白折叠单空格/1..=64 码点无控制、可空格；空组安静、部分非法 `bim.annotationtools.invalid`）；复用现有 `bim.item.room_tag`、`bim.annotationtools.x/y/name/apply/invalid`，**无新 i18n 键**。 |
| 图纸格式条布局优化 | 共享 `SheetList`（BIM + mechanical）：工具栏追加 `drawing-sheets__toolbar` 类并把“当前格式”句移到按钮前，10 个格式按钮包入 `drawing-sheet-format__grid`；CSS 全在 mechanical/BIM 双作用域内：`drawing-sheet-format__label` `white-space:nowrap; flex:0 0 auto`（不再竖排），格式条 `flex-wrap:wrap`，按钮网格 `repeat(5, minmax(0,1fr))` 两行五列、按钮 min-height 24px/不溢出，工具栏不换行、计数可省略、新建/行操作按钮 22px 且不收缩。 |

## 2. 计数与 i18n

- 本轮无新命令（`CommandId` 保持 **456**、`ARGUMENT_COMMANDS` **419**、`EXPECTED_COMMAND_COUNT` 456）。
- 本轮无新/删 i18n 键（**11465** 不变）；仅改 4 个 `draw.kind.*` 文案值；`check-i18n.py` 通过；`bim-ribbon-labels.test.ts` 固定新文案/无命令名/旧文案不再存在/宽度变短。
- `.ymodel` 写 minor 保持 **113**；`pendingTools` 仍为空数组；插件镜像无变更（本轮无新命令）。
- 修复：propslabels `psetParameterLabel` 参数弱类型导致 TS2559（CadSelectionRow 无 label 字段）→ 改 `row: unknown` 安全读取；ribbonlabels 新测试 `OLD[key][locale]` 用 `'zh-CN'`/`'en'` 而 OLD 键为 `zh`/`en` → 改 `oldKey` 映射；`ui-copy-clean-batch10` 的 draw.kind LABEL_DIGEST 更新为 `zh 13dc310d…`/`en 473a7602…`；cargo fmt 无需（无 Rust 源码改动）。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6264 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1821 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **696 passed** |
| `cargo test -p cad-store-zip --locked` | lib 49 + 全量集成通过（本轮无 cad-store 改动） |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7457 passed / 0 failed**；包含 `tsc --noEmit` PASS |
| `check-i18n.py` | OK，**11465 keys** |
| `check-file-size.py` | OK，**9018 files / limit 1000** |
| `check-command-docs.py` | OK，0 mismatches |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

（本轮未改 Rust 源码/cad-store；cad-history/cad-domain/clippy 未重跑，沿用 R23 结果：44/403/PASS。）

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r24-2026-12-30/`：`01-props.png`、`02-manage.png`、`03-roomtag.png`、`04-sheet.png` + 4 log + README；探针 `scripts/lib/linux-bim/r24-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-props.png`：清空 + `KEYNOTE 1 2 A1` + `SELECTALL` 后属性面板 `Identity Data` pset 小标题下参数行显示 `Category`/`Name`/`Key`/`Text`（`rowLabels` 含这 4 项，无 `Identity Data.` 前缀），其前为 BIM 构件类别/名称/来源行。
- `02-manage.png`：Manage 页签按钮文本为 参数管理器/属性/清理未使用项/项目单位/阶段/视图样板/视图过滤器/全局参数/设计选项/基准与范围/图纸/标题栏与尺寸/标注样式/系统变量/图层/块定义列表；`truncated=[]`（无 `scrollWidth > clientWidth` 按钮）；画面显示完整标签。
- `03-roomtag.png`：注释 > 注释工具面板 9 组，最后一组文本“房间标记XY名称应用”。
- `04-sheet.png`：管理 > 图纸面板格式标签 `white-space:nowrap`，格式网格 10 个子按钮、5 列两行（52.19px×5），行操作按钮高度 22px；标签“图纸格式”横向不换行。
- 四份日志均 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 属性标签：仅显示层去前缀，`row.label` 数据/键不变；跨组同名 pset/无 label/带点 pset 名有 helper 测试；title 悬停表现未目视；长标签仍受既有 ellipsis。
- Manage 标签：英文小按钮 `Purge Unused`/`System Variables` 按估算仍可能超出 104px 小列可见宽度显示省略号（旧文案更长，不加重）；未改 CSS 列宽；仅中文界面截图；`draw.kind.*` 文案是共享键，其它域/菜单同步显示新文案。
- 房间标记：仅面板新增组（复用 `ROOMTAG` 既有后端行为）；仅合成 DOM 截图，窄托盘换行未目视。
- 图纸格式条：布局为 CSS 断言 + 1853px 窗口截图；约 250px 窄托盘实际内宽/更窄 <200px 可能出现省略号；mechanical 域未单独截图；`style.css` 6116+ 行（CSS 不计 file-size 扩展名），新作用域解析测试通过。
- 其余门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
