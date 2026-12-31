# UI 域 R41：标注样式、页面设置、多重引线样式、图案填充编辑审计加固（2026-12-30，总第 348 轮）

本轮 4 个子代理并行（`r41-dimstyle`、`r41-pagesetup`、`r41-mleader`、`r41-hatch`），主控合并、验收测试、截图、提交推送；本轮无新命令/新表/新 i18n 键（无需 registry）。用户可见文案不出现产品名/开发说明。

## 1. 本轮审计发现与修复

| 范围 | 真实缺陷与最小修复 |
|---|---|
| 标注样式对话框 | ① busy 时 Escape/遮罩/关闭/Close 可关闭，Modify/内联新建/重命名/删除确认可退出 → `requestClose`/`closeHeader` busy 守卫；Escape busy 阻止冒泡不改视图；关闭/Close/内联按钮与输入 busy disabled+`linux.busy` title；setCurrent/confirmDelete/submitModify/openModify/openNew/openRename/openDelete/openCompare 与右键菜单入口 busy/disabled 防护；② 无 Tab 焦点陷阱/初始焦点/恢复 → `trapTabKey`，初始优先选中样式行、卸载恢复；进入 Modify 聚焦当前 tab、返回管理器聚焦选中行；Compare 嵌套 `dialogRef` 限定父级 Tab 陷阱、记录触发按钮并恢复、Compare 打开父 aria-hidden；③ loading 误报无文档 → `loading` 显示既有 `field.loading`；④ 标题/预览标题/基础样式下拉/Modify 文本样式/单位格式/通用下拉/Compare 选择器补 title，对话框 select 省略样式；Modify select 补 aria-invalid，textFill 纳入字段校验/标红；⑤ 按钮/图标/tab/check/radio ≥22px；删除确认文本/Compare 摘要表格任意断行、`.dim-style__body` flex 1 1 auto、预览标题 min-width 约束。 |
| 页面设置系列 | ① PageSetupDialog 保存 busy 时 Escape/遮罩/关闭/Cancel 可关闭 → `requestClose` busy 守卫（参照 PlotDialog），关闭/Cancel disabled，OK 补 busy/loading/校验 title，aria-busy/aria-describedby/消息 id；② 加载误报“未打开图纸” → 用既有 `plot_dialog.loading` 区分 loading/no document（Manager 列表空态同）；③ Manager/模型忽略 loading 仍暴露旧行 → `pageSetupManagerRows/CurrentLayout/Items/Model` 与 `pageSetupBindingCurrentSetup` 在 loading 返回空行/none/禁用，memo deps 补 loading；④ Manager 无 Tab 焦点环/嵌套 Import 焦点 → 加 Manager 与 Import Tab 环、Import 记录触发元素并恢复、右键菜单 restoreFocus；⑤ busy 时 Rename/Delete/Import/轮询仍可关闭/继续触发 → requestClose/closeImport/submitPrompt/confirmImport busy 守卫、按钮输入 disabled+`linux.busy` title、List 行菜单 busy 不打开；⑥ 行 title 用完整 `item.label`（含绑定后缀），当前布局/当前设置/导入路径/New 选项补 title，当前值 ellipsis；⑦ PageSetupDialog 嵌套 `plot-dialog__backdrop--nested` z-index 70；⑧ 头部关闭/footer/Manager 按钮 ≥22px、当前值/提示溢出；⑨ New 名称错误 aria-invalid/aria-describedby/错误 id、选项 title；Manager 无伪造 Copy（同图 PSETUPIN 仍命令行能力），Import 用真实 `PSETUPIN LIST/FROM`。 |
| 多重引线样式 | ① **新建样式完全无法提交**：`submitNew` 已实现但 mode==='new' 只渲染 fieldset 无 form/onSubmit，Continue(type=submit)/回车不触发 → 真实 `<form onSubmit={...submitNew}>` 包裹 fieldset，接 `mleaderStyleNewCommand`→`shell.submitCommand`；② busy 时 Escape/遮罩/header Close/footer Close 直接 onClose → `requestClose` busy 守卫，header Close disabled+busy title，Modify Cancel/inline Cancel busy title；Escape 加 defaultPrevented 守卫；③ loading 误画无文档 → 显式 loading 用 `field.loading`；④ 无 Tab 陷阱/初始焦点/恢复 → `trapTabKey`（getClientRects 可见性过滤），初始优先 data-autofocus→首个可用行/控件→卡片，恢复检查 opener isConnected；⑤ 列表/当前值/modify 标题/文字样式下拉补 title，CSS select 省略、当前值/删除确认/错误/字段标签 overflow-wrap；⑥ checkbox/select 补 aria-invalid，文字样式浏览按钮 busy 显示 linux.busy title；⑦ `.mleader-style .ui-button/.ui-icon-button` ≥22×22、check ≥22、list-filter/inline/inline-field/create-new min-width 0；命令/model/通道与宿主 parse_style_op/args 一致（含空格名/引号/大小写），未改语义。 |
| 图案填充编辑/调色板 | ① HatchEditDialog 无模态焦点/恢复/aria-busy/tabIndex -1，Escape/遮罩 busy 仍关闭 → FOCUSABLE+trapTabKey、初始回退卡片（非 pattern 时 pattern 输入禁用）、opener 恢复、`requestClose` 统一锁 Escape/遮罩/Close/Cancel、IME 229 守卫、aria-busy/busy 状态行、submit `!hasDocument` 守卫；Close/Cancel/OK/Recreate/Separate/Associate/More Options busy/不可用 title+disabled；② loading 误报无文档 → 区分加载用 `field.loading`；③ `decimal()` |v|≥1e21 时 toFixed 返回 `1e+21`，产生宿主拒绝的指数命令 → 检测 e/E 返回空串由字段校验拒绝（无部分命令行）；④ 透明 91–100 选 Percent 种出 95 立即校验失败 → percent 回退钳制 0–90（模型仍校验）；⑤ 调色板无 Tab 圈禁/焦点恢复/IME、禁用行初始聚焦失败 → 加 focus trap/恢复/IME、禁用行回退 tab、初始查询限 dialog；行名/当前/选中摘要/tab 标签/OK 禁用原因 title；两对话框遮罩 onKeyDown 阻止泄漏；⑥ target/渐变/标签/摘要省略+title；Hatch/Palette form/body 弹性收缩、body 纵向滚动、palette tabs 横向滚动、footer/control 换行、420px 单列、触控 ≥22px；复用既有键。 |

## 2. 计数与一致性

- 本轮无新命令（`CommandId` 保持 **463**、`ARGUMENT_COMMANDS` **426**、`EXPECTED_COMMAND_COUNT` 463）；无新表（`.ymodel` minor 保持 **114**）；`pendingTools` 为空；插件镜像无变更（未推送插件）。
- 本轮无新/删 i18n 键（**11511** 不变）；复用现有键；`check-i18n.py` 通过。
- 修复：dimstyle audit 断言字面 `t('dim_style.no_document')` 与动态 `t(loading ? 'field.loading' : ...)` 不符 → 同时断言两键与动态语义；mleader audit fixture 缺 `textStyleName` 导致模型正确报 `mleader_style.error.text_style` → 补 `'Standard'` 并另测空值错误；pagesetup audit `RENAME "Plot A4"` 期望漏引号 → 补引号（实现正确）。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | **7977 passed / 0 failed**；`npm run typecheck` PASS |
| `python3 scripts/check-i18n.py` | OK，**11511 keys** |
| `python3 scripts/check-file-size.py` | OK，**9142 files / limit 1000** |
| `python3 scripts/check-command-docs.py` / `check-architecture.py` | PASS（0 mismatches / 42 packages） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |
| Rust tests | 本轮无 Rust 源码改动，未重跑；沿用 R38：cad-app **6330/3 ignored**、cad-ui-core **1863/1 ignored**、cad-db **710**、cad-host **750** |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r41-2026-12-30/`：`01-dimstyle.png` + log + README；探针 `scripts/lib/linux-bim/r41-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`（cad2d profile，标注样式为共享对话框）。
- `01-dimstyle.png`：命令行输入 `DIMSTYLE` 打开“标注样式管理器”；dialogPresent=true，role=dialog（外层），标题“标注样式管理器”；样式列表 Standard（选中行 `dim-style__row is-selected`，初始焦点在该行）；按钮 Standard/置为当前/新建…/修改…/替代…/比较…/关闭/帮助；画面显示当前标注样式 Standard、预览（文字高度 0.18/箭头大小 0.18/使用全局比例 1/精度 2/文字样式 Standard）、说明“当前标注样式。”。
- 日志 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 标注样式：busy/焦点/Compare 嵌套/loading/aria/22px 为源码测试；真实浏览器焦点落点/select 省略/窄窗布局/触控尺寸未目视；截图仅主管理器 Standard。
- 页面设置：busy/loading/Manager 焦点/Import 焦点/z-index/22px 为源码契约；真实 DOM/浏览器视觉/Read 焦点未验证；无 Copy 按钮（PSETUPIN 命令行能力）不伪造。
- 多重引线样式：新建 form 修复/焦点/字段校验/22px 为源码测试；真实渲染/读屏/窄窗未验证；嵌套 Modify 共享壳无第二 portal。
- 图案填充：焦点/恢复/busy/指数拒绝/透明钳制/调色板/22px/420px 单列为源码/模型测试；真实 DOM/浏览器渲染/窄窗/触控未验证；调色板 palette tabs 横向滚动外观未目视。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
