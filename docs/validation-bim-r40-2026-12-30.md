# UI 域 R40：共享属性、图层状态、文字样式、查找替换审计加固（2026-12-30，总第 347 轮）

本轮 4 个子代理并行（`r40-properties`、`r40-layerstates`、`r40-textstyle`、`r40-findreplace`），主控合并、验收测试、截图、提交推送；本轮无新命令/新表/新 i18n 键（无需 registry）。用户可见文案不出现产品名/开发说明。

## 1. 本轮审计发现与修复

| 范围 | 真实缺陷与最小修复 |
|---|---|
| 共享属性面板 | ① `param.*` 拒绝被误报 unconfirmed（只认 property/popup）→ `isPropertyErrorCode` 含 `param.*` 并复用；② 拒绝后重新输入被下一次 status 轮询吞掉（错误条目 base=null，change 取 base）→ base 空时回退 `row.rawValue`；③ 草稿跨选择泄漏 → `selectionScope = selectionKey + documentLabel`，选择/文档切换清所有停靠/排队编辑；④ 当前属性 LTSCALE 输入补 IME（isComposing/229）与 Escape（preventDefault+stopPropagation，防 blur 提交）守卫；⑤ 行标签 title 由机器 key 改完整 `row.label`；只读值/输入/选择框/当前属性选择框/LTSCALE 补完整值 title，分组标签 title；⑥ 编辑中 select 补 aria-invalid+无效边框（focus-visible 优先）；⑦ 输入/select 20→22、颜色触发器 20→22、头部/顶栏图标 18→22，行内 dd padding 0 保持 22 行高，touch-action；⑧ 窄托盘 groups/group/rows/multi/hint min-width 0，hint/mixed overflow-wrap anywhere。 |
| 图层状态对话框 | ① 保存 busy 时头部关闭/Close/遮罩/Escape/删除确认 Cancel 可关闭 → `requestClose` busy 拒绝，关闭按钮 disabled，Escape preventDefault/stopPropagation 后检查 busy，删除 Cancel 禁用，busy title 复用既有 `layers.states.busy`；② 无文档只显示 read_failed、首读失败同时称“没有已保存状态” → 用真实 `shell.documentLabel` 判 noDocument 显示 `concept.tags.no_document`，禁用新建/更新/编辑/重命名/删除/恢复/导入导出/行选择/属性面板控件；error 且无状态不再称空；Delete/Restore loading 禁用+防御守卫；③ 四个对话框统一 FOCUSABLE+trapTabKey（容器自身焦点也收束 Shift+Tab），主对话框焦点落容器、子对话框落输入框、Edit 落 OK（移 autoFocus 竞态），关闭恢复 opener；子对话框打开时主对话框 aria-hidden 且让出 Escape/Tab；Escape 增 keyCode 229 防护；④ 状态名称/Edit 元数据名称/Naming Update 主题名/Rename 标签补 title，列表行名 title；`.layer-states__name-label` 省略；⑤ 共享 xs 按钮/图标按钮 min-height/min-width 22、checkbox 行 22；子对话框 body flex/overflow-y auto/overscroll contain；footer/confirm/sub-actions 换行，head/sub/body min-width/min-height 0；⑥ 92 条选择器全部以 `.layer-states` 作用域（含 danger 按钮）。 |
| 文字样式对话框 | ① busy 时 Escape/遮罩/关闭/取消可关闭 → `requestClose` 拦截，头部关闭/取消 disabled+`linux.busy` title，section aria-busy；② loading 误报无文档 → 增 loading 用既有 `field.loading`；③ 模态无 Tab 陷阱 → `trapTabKey`、section tabIndex -1、恢复前 isConnected；④ `plan.errorKey` 原在折叠 `<details>` 内不可见 → 移到正文 role=alert；⑤ inUse 筛选后无选中行字段仍可编辑但 editField 忽略 → 无选中禁用；资源键空回退由“没有存储文字样式”改 `text_style.set_current.no_selection`；⑥ 按钮/图标 ≥22、summary/复选框标签 ≥22、字体下拉省略+title、文本输入 title 带值、current/删除确认/复选标签 overflow-wrap、inline/filter min-width 0；⑦ Apply/Set Current/New/Delete/Rename/inline 提交取消/删除确认/添加重置移除键补 busy/未就绪/无选中 title，Apply title 含校验原因；命令语义不变（仍 2 处 shell.submitCommand：run/setCurrent）。 |
| 查找替换 | ① 表单 Enter 在“查找内容”直接触发**全部替换** → 逐字段 Enter：needle→submit('find')、replacement→submit('replace')，拦 IME（isComposing/229）与 repeat；② 无 Tab 焦点陷阱/无初始焦点/恢复/失败回退，Escape 未判 keyCode 229 → FOCUSABLE+Tab/Shift+Tab 环绕、初始回退 dialog 卡片、卸载恢复 opener、IME Escape 守卫、aria-busy；③ 控制字符补 C1（\u007f-\u009f）与 \u2028/\u2029；`findReplaceReplacementErrorKey`，替换框独立 aria-invalid，两输入 aria-describedby=find-replace-error，错误段落 id；Find/Replace All 禁用 title 给校验原因（既有键）；④ 重复提交竞态 → busyRef 同步闸门（submit/toggleMatchCase/toggleSearchBlocks）+ aria-busy；⑤ 标题 h2 title+`.find-replace__title` 省略，标签/复选/legend/错误 overflow-wrap，form/body flex 滚动链+overflow-x hidden，≤520px top/groups 单列，按钮行 wrap；⑥ 关闭/操作按钮/展开/选择对象/输入/复选行 ≥22px；仍真实 `FIND <needle>`、`FIND <needle> => <replacement>`、`FINDMATCH`/`FINDINCLUDE`，List results 禁用占位不伪造。 |

## 2. 计数与一致性

- 本轮无新命令（`CommandId` 保持 **463**、`ARGUMENT_COMMANDS` **426**、`EXPECTED_COMMAND_COUNT` 463）；无新表（`.ymodel` minor 保持 **114**）；`pendingTools` 为空；插件镜像无变更（未推送插件）。
- 本轮无新/删 i18n 键（**11511** 不变）；复用现有键；`check-i18n.py` 通过。
- 修复：properties audit 把 `properties.ts` 既有必需 `invoke(PROPERTY_WRITE_COMMAND)` 误判为直接 I/O → 审计限定仅允许该唯一写适配器调用（其它组件仍禁直接 I/O/invoke/status 写入）；同测试把既有只读行标签 `properties.row.vendor_derived/primitives/revision` 误当新增 vendor 编辑命名空间 → 明确 allowlist 这三个只读标签并仍禁止新增 `.vendor.`/`.autodesk.` 编辑键。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | **7949 passed / 0 failed**；`npm run typecheck` PASS |
| `python3 scripts/check-i18n.py` | OK，**11511 keys** |
| `python3 scripts/check-file-size.py` | OK，**9137 files / limit 1000** |
| `python3 scripts/check-command-docs.py` / `check-architecture.py` | PASS（0 mismatches / 42 packages） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |
| Rust tests | 本轮无 Rust 源码改动，未重跑；沿用 R38：cad-app **6330/3 ignored**、cad-ui-core **1863/1 ignored**、cad-db **710**、cad-host **750** |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r40-2026-12-30/`：`01-properties.png` + log + README；探针 `scripts/lib/linux-bim/r40-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`（cad2d profile，属性面板为共享调色板）。
- `01-properties.png`：执行 `SELECTALL` 选中 4 条线，点击功能区“属性”打开共享属性面板（palettePresent=true，rowCount=10）；行与 title：颜色/图层/线型/线宽/透明度/对象 ID/句柄/类型/空间/绘制顺序；值含多值占位（对象 ID/句柄/绘制顺序 多值）、类型 AcDbLine、空间 model、长度 1.000000；输入/选择 title 含 ByLayer/0 (0) 等；画面显示左侧属性面板“已选 4”、分组常规/几何与多值行。
- 日志 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 共享属性：param.* 错误/草稿作用域/IME/aria/22px 为源码/模型测试；头部/输入 22px 可能略增高度、实际像素/焦点/invalid 边框未目视；selectionScope 清空依赖宿主持续提供 selectionKey（旧宿主缺省不误清）；截图仅多选 4 线只读/可编辑行，未测错误/编辑/单飞。
- 图层状态：busy/无文档/加载/焦点陷阱/嵌套 aria-hidden/22px 为源码契约；真实 WebView 焦点顺序、窄窗换行/22px 视觉/长名称截断未目视；既有 layer-states-ui 测试未运行但主控已跑全套通过。
- 文字样式：busy/loading/焦点/错误移出折叠/无选中禁用/22px 为源码测试；真实浏览器布局/读屏/焦点循环未验证；命令/通道未变。
- 查找替换：Enter 语义/IME/校验/焦点/busyRef/单列/22px 为源码/模型测试；520px 实际换行/滚动、getClientRects 焦点过滤未目视；宿主拒绝后 funnel resolved promise 仍关闭对话框为既有接口限制未改；List results 仍禁用占位不伪造。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
