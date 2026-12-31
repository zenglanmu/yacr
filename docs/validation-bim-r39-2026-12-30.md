# UI 域 R39：快速特性、快速视图、快速计算器、输入搜索选项审计加固（2026-12-30，总第 346 轮）

本轮 4 个子代理并行（`r39-quickprops`、`r39-quickview`、`r39-quickcalc`、`r39-inputsearch`），主控合并、验收测试、截图、提交推送；本轮无新命令/新表/新 i18n 键（无需 registry）。用户可见文案不出现产品名/开发说明。

## 1. 本轮审计发现与修复

| 范围 | 真实缺陷与最小修复 |
|---|---|
| 快速特性窗口/自定义 | ① 自定义对话框把 `cad_waiting` 当失败 → 保持 loading，用可清理定时器 `LOAD_RETRY_MS` 重试，卸载清 timer；② 引入 `useConfirmDialogFocus`：Escape 按“对象类型列表→恢复默认确认→主对话框”分层关闭，子层聚焦/回触发按钮，主关闭恢复 opener；头部关闭原错标 `dialog.options.cancel` → `dialog.options.close`；③ 保存 busyRef 同步守卫，close/cancel/backdrop/Escape/重入 Save 均拒绝，按钮 disabled+`linux.busy` title、主体/Save aria-busy、编辑控件禁用；④ 自定义类型列表/属性标题/属性标签/对象类型标签 ellipsis+title，快速窗口 Object Type/分组/Open Properties title+截断；⑤ 快速窗口定制/关闭 18→22、Open Properties 16→22、分组折叠 20→22、行编辑 input/select 20→22、颜色 swatch 18→22；自定义按钮/图标/复选行/类型选择/恢复选项 ≥22，coarse 40，resize grip 加宽；⑥ 自定义对话框 ≤560px 单列/100dvh 回退/body flex+overflow auto；快速窗口 body min-width 0/overflow auto；⑦ `sameQuickPropertiesCustomizationConfig` 改按键集合（排序后）比较（原按数组下标，与文档 order-independent 不符）；未虚构添加/移除/上移/下移属性命令。 |
| 快速视图面板 | ① 关闭按钮 `onClick={onClose}` 把 MouseEvent 当 kind 传入导致无法关闭 → `onClick={() => onClose()}`；② 重开面板误报 Updated（rev>0 时 effect 触发）→ `quickViewRevisionChanged` + 挂载基线 `useRef(revision)`；③ 初始焦点在刷新按钮而非首卡 → 共享 hook 后 effect 聚焦首个启用 `.quick-view__card:not(:disabled)`，空列表保留 hook 焦点；④ 卡片 button 的 `role=listitem` 覆盖 button 语义 → `<div role=listitem className=quick-view__item>` 包裹，CSS flex/min-width；⑤ 绘图卡片无 title、禁用 title 丢弃 reasonCode → 模型加 reasonCode + `quickViewLayoutLabel/Title`（复用既有键），绘图 title=label，两处当前卡片 aria-current；⑥ loading 显示 `field.loading`+role=status（原显示无图形）；⑦ 头部刷新/关闭 18→22；⑧ 网格 `minmax(min(150px,100%),1fr)`、名称 min-width 0；真实命令 QVDRAWING/QVLAYOUT/.../UPDATETHUMBSNOW 锁定，无搜索/删除/重命名不伪造。 |
| 快速计算器 | ① 溢出字面量（超长/1e+400）Number() 成 Infinity 被 primary 返回 → 两个引擎 push(token) 校验有限性；② `formatCalcNumber(1e30)` 输出 `1e+30` 但旧 tokenizer 不接受指数，导致结果无法回读/续算 → 两个 tokenizer 接受带符号指数（保留 `3e2` 仍非法/Euler 常量契约），修 `toggleSignCalc` 尾数字正则；③ 深层括号/一元链栈溢出 → `MAX_PARSE_DEPTH=256` 限制；④ `M+` 累加溢出成 Infinity/NaN → 两引擎 memoryAdd 有限性保护（溢出 no-op）；⑤ 主表达式/变量输入 IME 回车误提交 → isComposing/keyCode229 保护；⑥ 拖拽 pointer capture 丢失残留 → onLostPointerCapture=endDrag；⑦ 主输入 aria-invalid/aria-describedby/error id，单位输入 aria-invalid，单位输出 aria-live+title，DEG/RAD title；⑧ 主输入/历史/变量/单位结果省略+完整 title；⑨ more-less 20×18→22×22、angle 20→22、section-toggle 20→22、history-item/var-name min-height 22，coarse 40；⑩ 工具栏 flex-wrap、body overflow-y auto/x hidden/overscroll contain/min-width 0；计算语义/复制/剪贴板保持。 |
| 输入搜索选项 | ① 模态无焦点陷阱 → 捕获阶段 Tab/Shift+Tab 首尾回绕（IME 守卫、Escape 分支保留），无焦点项回退 dialog tabIndex -1，初始焦点 firstControlRef/dialog；② 加 aria-describedby=input-search-notes + notes id；③ xs 关闭/底部按钮 18→22、复选框行 22、延迟输入 22、箭头 24×22；④ 宽窗两栏右栏 238px 在 ≤620px 单列、长标签/注释 overflow-wrap anywhere、底部按钮 wrap；真实设置仅 autoComplete/midStringSearch/suggestionDelayMs，其余为 disabled reference 占位不伪造写入；保存同步本地偏好无假 busy；无 reset 不虚构。 |

## 2. 计数与一致性

- 本轮无新命令（`CommandId` 保持 **463**、`ARGUMENT_COMMANDS` **426**、`EXPECTED_COMMAND_COUNT` 463）；无新表（`.ymodel` minor 保持 **114**）；`pendingTools` 为空；插件镜像无变更（未推送插件）。
- 本轮无新/删 i18n 键（**11511** 不变）；复用现有键；`check-i18n.py` 通过。
- 修复：quickprops audit 期望物理行含 lineweight/transparency 但真实 host 投影仅 layer/color/linetype（不伪造）→ 修测试；几何宽度断言误用 MAX_WIDTH（360）实际默认宽度 268 → 改 QUICK_PROPERTIES_WIDTH 常量；quickcalc audit 从 chrome/quick-calc 错误导入 `submitCalc`（实际在 properties/quickcalc-engine）→ 改 import 用 `extended.submitCalc`。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | **7916 passed / 0 failed**；`npm run typecheck` PASS |
| `python3 scripts/check-i18n.py` | OK，**11511 keys** |
| `python3 scripts/check-file-size.py` | OK，**9132 files / limit 1000** |
| `python3 scripts/check-command-docs.py` / `check-architecture.py` | PASS（0 mismatches / 42 packages） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |
| Rust tests | 本轮无 Rust 源码改动，未重跑；沿用 R38：cad-app **6330/3 ignored**、cad-ui-core **1863/1 ignored**、cad-db **710**、cad-host **750** |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r39-2026-12-30/`：`01-quickcalc.png` + log + README；探针 `scripts/lib/linux-bim/r39-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`（cad2d profile，QuickCalc 为共享对话框）。
- `01-quickcalc.png`：通过命令行输入 `QUICKCALC` 打开快速计算器窗口；表达式输入 `2+3*4` 后预览 `= 14`，按 Enter 后主显示 `14`，历史出现 `2+3*4= 14`；画面显示右侧快速计算器（标题/工具条/表达式行 `2+3*4` 预览 `= 14`/主显示 14/内存为空/基本计算器模式/数字键区/科学/单位换算）。
- 日志 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 快速特性：cad_waiting 重试/焦点分层/busy/顺序无关比较为源码/模型测试；真实窄窗 <560px、22/40px、嵌套 z-index/焦点 trap 可能允许 Tab 越过子层背景控件、Resize grip 遮挡未目视；无添加/移除/上移/下移属性命令。
- 快速视图：关闭事件/重开不误报/首卡焦点/listitem 包装/loading 为源码契约；真实 DOM 焦点/禁用 title 原生 tooltip/窄托盘 22px 未目视；未改既有测试。
- 快速计算器：溢出/指数/深度/内存/IME/aria/22px 为源码/模型测试；真实浏览器按键/复制/IME/拖拽、按钮 22px/coarse 40 对密度影响、极窄工具栏换行未目视；截图仅 cad2d 共享对话框（未测区分域）。
- 输入搜索选项：焦点陷阱/aria/22px/单列为源码契约；无真实渲染/读屏；真实设置仅 3 项，其余 disabled 占位不写入；同步保存无假 busy。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
