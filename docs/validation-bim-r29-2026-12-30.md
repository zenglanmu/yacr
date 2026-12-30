# BIM 域 R29：工具/放置/族/单位对话框四组面板审计加固（2026-12-30，总第 336 轮）

本轮 4 个子代理并行（`r29-toolsaudit`、`r29-placementaudit`、`r29-familiesaudit`、`r29-unitsdialogaudit`），主控合并、验收测试、截图、提交推送；本轮无新命令/新表/新 i18n 键（无需 registry）。用户可见文案不出现产品名/开发说明。

## 1. 本轮审计发现与修复

| 面板/对话框 | 真实缺陷与最小修复 |
|---|---|
| 注释/洞口/基准工具面板（`BimAnnotationTools`/`BimOpeningTools`/`BimDatumTools`） | ① 坐标缺宿主统一 `±1_000_000` 上限 → 注释/基准/OPENINGFREE 坐标与尺寸补齐范围校验；② ROOMSEPARATOR/AREABOUNDARY 零长度、PROPERTYLINE 宽高超界未拦截 → 对齐宿主；③ OPENING 系列校验弱：OPENINGPROFILE width/height 正数/上限、sill 非负、offset ≥ width/2；CIRCLE 等宽高；ARCH height > width/2；OPENINGPROFILESLAB 正数/上限与 CIRCLE；OPENINGFREE width/depth/height 正数/上限；④ Scope Box 名称 SCOPEBOX parser 折叠空白而前端/ SCOPECROP 不折叠 → `datumName` 统一空白折叠单空格（保留 C0/C1 拒绝、1..=64 码点、引号原样）；⑤ 输入补 `title`/`aria-invalid`、按钮补 `title`、22px 触控与窄托盘宽度约束；无新键。 |
| 放置表格与注释标记库（`BimPlacementTables`/`BimKeynoteLibrary`） | ① 可选标题未限制 1..=64 码点、内部空白未折叠（宿主 `split_whitespace` join）→ 前端先 trim/拒 C0+C1/折叠单空格/码点校验；② KEYNOTEKEY 文本同样按宿主折叠空白后校验 1..=128 码点（列表回填保留存储原文）；③ 含 `=` 的键列表回填被首个 `=` 截错 → 优先按宿主分隔符 `" = "` 分割再回退首个 `=`；④ 输入/按钮补 title/aria-invalid、放置按钮禁用提示区分坐标/标题、注释标记库空态 `role=status`；⑤ 输入与列表项/pick 22px、宽度 `max-width:100%`/`min-width:0`、错误换行与 `--danger`。 |
| 族与载入族面板（`BimFamilies`/`BimLoadFamily`） | ① 参数当前值可能在不可编辑 `Family`/`Revit Type Parameter Metadata` 组取到同名值 → 抽出共享 `editableFamilyParameters`（跳组/空白/控制/去重），参数名与当前值共用同一范围；② 裸 `.rfa`/`.rft` 文件名前端曾放行但宿主 `Path::extension` 拒绝 → `isFamilyPath` 增加非空 stem；③ 四个编辑输入/管理输入/路径/类型输入补 `title`/`aria-invalid`，重复 Select instances 按钮 aria 带类型名，无文档/空族列表区分并 `role=status`；④ CSS 根/列表/行 `min-width:0`、长文本 `overflow-wrap:anywhere`、pick/参数 summary 22px、字段 `max-width:100%`；保留既有 21px 紧凑输入/18px 参数行共享契约。 |
| 单位/方向/图形属性对话框（`UnitsDialog`/`UnitsDirectionDialog`/`DrawingPropertiesDialog`） | ① 三对话框缺焦点陷阱/初始焦点/恢复 opener → capture Tab 循环、Escape、tabIndex=-1 回退、首字段聚焦、卸载恢复（Direction/Add Custom Property 嵌套让权与焦点回退，Escape 先关子级）；② busy 提交中可按 Esc/遮罩/Cancel 关闭导致命令仍落盘 → busy 期间禁用遮罩/关闭/Cancel、忽略 Escape，失败保留并 alert；③ UnitsDialog OK 语义不一致（有变更成功写入后仍留对话框）→ 成功后 `setDraft(null)` 关闭；④ 补 aria-describedby/错误 id；⑤ 头部关闭、Add/Delete、行选择/复选标签 ≥22px；Units 底部 ≤360px 两列省略、正文 flex 滚动、DrawingProperties tabs 横向滚动、textarea 作用域修正。 |

## 2. 计数与一致性

- 本轮无新命令（`CommandId` 保持 **461**、`ARGUMENT_COMMANDS` **424**、`EXPECTED_COMMAND_COUNT` 461）。
- 本轮无新/删 i18n 键（**11490** 不变）；所有修复复用现有 `invalid`/`status`/`alert` 键；`check-i18n.py` 通过。
- `.ymodel` 写 minor 保持 **114**；`pendingTools` 为空；插件镜像无变更（本轮无新命令，未推送插件）。
- 修复：toolsaudit 合并时漏合一次导致首轮验收仍见 21px/无 title → 补 merge 后发现 `keynoteKey` 状态遮蔽模型函数 TS2349 → 别名校验；datum 审计测试把合法 `y2:'1.0'` 当作零高 → 改为真正零高用例 `y1:'1',y2:'1.0'`；r29 证据探针初始点击管理找不到工作集（实际在协作）后续修正；cargo fmt 无 Rust 源码变更。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6296 passed，0 failed，3 ignored**（无 Rust 改动，沿用 R28 结果） |
| `cargo test -p cad-ui-core --lib --locked` | **1852 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **710 passed** |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7628 passed / 0 failed**；`npm run typecheck` PASS |
| `check-i18n.py` | OK，**11490 keys** |
| `check-file-size.py` | OK，**9075 files / limit 1000** |
| `check-command-docs.py` | OK，0 mismatches |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

（本轮未改 Rust 源码/cad-store；cad-history/cad-domain/clippy 未重跑，沿用 R28：44/403/PASS。）

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r29-2026-12-30/`：`01-units.png`、`02-tools.png`、`03-families.png` + 3 log + README；探针 `scripts/lib/linux-bim/r29-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-units.png`：管理 > 项目单位打开图形单位对话框（`dialogPresent=true`，`role=dialog`、`aria-modal=true`、`activeInside=true`），画面显示长度/角度/插入比例/样例输出/照明与确定/取消/方向/帮助，初始焦点在对话框内。
- `02-tools.png`：注释 > 注释工具面板（`panelPresent=true`，9 组，31 个输入）；修复后输入高度全部 22px，`title` 属性为真实字段标签（起点 X/起点 Y/终点 X/终点 Y 等），画面可见房间分隔线/面积边界/地界线/注释标记/带引线注释标记/坐标符号等组。
- `03-families.png`：载入 synthetic-family.rfa 后打开 BIM 托盘“族”面板；输入 `title` 为 族/类型/参数/值/新类型名称，画面显示 Family A 类型列表与参数编辑/类型管理区。
- 三份日志均 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 工具面板：±1e6/零宽高/洞口形状校验为前端与宿主 parser 静态对齐，未做真实宿主拒绝路径截图；SCOPEBOX/SCOPECROP 名称折叠改动不改变存储名；22px 与窄托盘换行未目视。
- 放置/注释标记库：标题/文本空白折叠会改变用户输入的多空格（与宿主最终存储一致）；含 `=` 键回填按 `" = "` 优先；未做真实列表长键/多空格截图。
- 族面板：`editableFamilyParameters` 与宿主 `locate_parameter` 仍存理论差异（同名参数同时在 Revit Type Parameters 与另一非跳过组且顺序靠前时前端取首个可编辑行，宿主优先 Revit Type Parameters；正常 RVT 键名带 `.suffix` 不触发）；共享准入谓词 `isLoadFamilyPathArgument` 手输裸 `.rfa` 仍放行（面板已本地禁用），未改共享；families 输入 `aria-invalid` 仅错误态出现（DOM 采样 null 为正常态）。
- 对话框：焦点/Esc/嵌套/busy 阻断为源码契约测试，未做真实键盘/读屏；`units-dialog.css` 保留既有跨组件 `.scale-list__footer .ui-button` 规则（ScaleList 不在范围）；Direction OK 仍立即写入角度、父 Cancel 不回滚（既有语义）；AddCustomPropertyDialog 组件未改（父级承担陷阱）；窄窗 ≤360px 实际换行未目视。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
