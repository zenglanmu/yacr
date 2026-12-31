# UI 域 R42：对象选择过滤器、数据提取、字段对话框、比例列表审计加固（2026-12-30，总第 349 轮）

本轮 4 个子代理并行（`r42-objectfilters`、`r42-dataextraction`、`r42-fielddialog`、`r42-scalelist`），主控合并、验收测试、截图、提交推送；本轮无新命令/新表/新 i18n 键（无需 registry）。用户可见文案不出现产品名/开发说明。

## 1. 本轮审计发现与修复

| 范围 | 真实缺陷与最小修复 |
|---|---|
| 对象选择过滤器 | ① 提交中（busy）遮罩/头部关闭/Cancel/Escape 仍直接 onClose → 新增 `requestClose = useCallback(() => { if (busy) return; onClose(); })`，统一切换焦点/Escape(`useConfirmDialogFocus(..., requestClose)`)、遮罩、关闭、Cancel；关闭/Cancel disabled+busy title（`linux.busy`）；Apply `aria-busy`，busy title 显示 busy；② 头部关闭 xs 18px、列表项/选项可能 <22 → `.selection-filter` 作用域下 `.ui-button`/`.ui-icon-button` min-height 22、图标 min-width 22、list-item/option/control min-height 22（保留 coarse 40）；③ 核对 10 属性/10 比较符/`FILTER <expr>` 生成（单 term/AND/OR/XOR 恰 2、值含空格括号引号、引号拒绝）与宿主 parse_filter_request/isFilterArgument 一致，并用 admitCommandText 验证无文档/加载/pending；无“反转/反选”真实动作不伪造。 |
| 数据提取 | ① loading 仍显示无文档/可导出 → 用 `shell.documentOpen && !loading`，加载复用既有 `plot_dialog.loading` 并作禁用提示；② 导出进行中 Escape/遮罩/关闭/Close 可关闭 → `requestClose` busy 保护（Escape/遮罩/关闭/底部 Close 均受 busy），`aria-busy`+不确定进度 `layers.states.busy`（不伪造进度条）；③ 错误比较用保旧值 ref，清空后再现相同错误被当成功 → 改为检测新 `cad_status` 对象推送并按是否清除错误判成功；④ 空路径 Export 禁用 title 缺 → 覆盖空/非法/未加载/无文档/忙碌/未准入原因；⑤ 错误/成功/路径输入/标题 h2 补 title，错误/成功单行省略，正文/待定 overflow-wrap anywhere，输入行/底部按钮 wrap，body x-hidden/y auto；⑥ 头部关闭 18→22、底部按钮/输入 ≥22（输入 24）；⑦ `dataExtractionCommand` 原去双引号导致 `" out.csv"` 前导空格在宿主 trim 后丢失 → 路径首尾空白时重新加引号，成功文案显示实际目标路径；⑧ 路径输入 Enter 提交（IME/repeat 保护）+aria-describedby，动态消息 id/role。 |
| 字段对话框 | ① busy 时 Close/Cancel/backdrop/Escape 直接 onClose，输入/选择未锁 → `requestClose` busy 拦截（Escape 经共享 hook 传同回调），Close/Cancel disabled+busy title，类别/字段/格式/坐标/高度 disabled，4 个编辑回调 busy 直接返回；② OK 禁用 title 本地拒绝为空 → 顺序 无文档/加载→busy→refused reasonKey→未准入；③ 精度静默改写：`finiteFieldNumber` 只查打印非空，`0.0000001`/`1.23456789` 被改写 `AT 0`/`1.234568`、`0x10` 被接受 → 要求十进制拼写（无 hex/binary）且 `Number(formatFieldNumber(v))===v`，否则本地拒绝；合法（1e3/`+.5`/`5.`）行不变；④ xs 按钮/图标 18、option 19 → `.field-dialog` 下按钮/图标 ≥22、option min-height 22+padding4；⑤ 字段标签省略+title，值标签/预览/表达式/字段名/格式 option title；⑥ footer wrap、body/columns/insertion min-width 0、≤520px 单列；⑦ 切换类别/字段/格式或编辑坐标清旧宿主错误，状态/错误段落稳定 id 由 dialog aria-describedby 关联，根 aria-busy；命令/真实词表一致。 |
| 比例列表 | ① 打开焦点不进入/无 Tab 圈禁/关闭不恢复/内联态结束焦点落 body → 焦点管理+Tab 约束+初始/恢复+行 data-autofocus；② busy 时 Escape/遮罩/关闭/OK/Cancel 与子对话框可关闭，删除确认态 Escape 直接关整个框 → requestClose busy 锁，Escape 先关子态，删除确认 Escape 取消确认；③ loading 显示 no_document → `field.loading`，空列表 role=status；④ Add/Edit/Delete/OK/Cancel busy/loading/unavailable title；⑤ 行 18px、xs 按钮/图标 18 → 行与 ui-button/ui-icon-button ≥22；⑥ body/子表单 flex 1 1 auto，长比例名/状态行 overflow-wrap anywhere；⑦ 根 aria-busy+tabIndex -1；模型 scale-list.ts/status 无缺陷保持。 |

## 2. 计数与一致性

- 本轮无新命令（`CommandId` 保持 **463**、`ARGUMENT_COMMANDS` **426**、`EXPECTED_COMMAND_COUNT` 463）；无新表（`.ymodel` minor 保持 **114**）；`pendingTools` 为空；插件镜像无变更（未推送插件）。
- 本轮无新/删 i18n 键（**11511** 不变）；复用现有键；`check-i18n.py` 通过。
- 修复：field-dialog audit 测试回调缺 `async` 导致 `await` 语法错误 → 补 `async`；objects/filters 既有测试的 `keys.length === 83` 硬编码改动态覆盖全部 `selection_filter.*` 键（未放宽）。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | **8015 passed / 0 failed**；`npm run typecheck` PASS |
| `python3 scripts/check-i18n.py` | OK，**11511 keys** |
| `python3 scripts/check-file-size.py` | OK，**9147 files / limit 1000** |
| `python3 scripts/check-command-docs.py` / `check-architecture.py` | PASS（0 mismatches / 42 packages） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |
| Rust tests | 本轮无 Rust 源码改动，未重跑；沿用 R38：cad-app **6330/3 ignored**、cad-ui-core **1863/1 ignored**、cad-db **710**、cad-host **750** |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r42-2026-12-30/`：`01-scalelist.png` + log + README；探针 `scripts/lib/linux-bim/r42-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`（cad2d profile，比例列表为共享对话框）。
- `01-scalelist.png`：命令行输入 `SCALELISTEDIT` 打开“编辑图形比例”（dialogPresent=true）；标题“编辑图形比例”；按钮 添加…/编辑…/上移/下移/删除/重置/确定/取消/帮助；列表为空显示“此图纸未存储任何比例。”，“未选择比例”；画面显示对话框与按钮，初始焦点落在头部关闭图标（`ui-button--ghost ui-button--xs ui-icon-button`）。
- 日志 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 对象选择过滤器：busy/焦点/22px 为源码/模型测试；真实 DOM/浏览器/触屏/窄窗/coarse 40 未验证；无“反转/反选”真实动作不伪造；既有测试未运行但主控全套通过。
- 数据提取：loading/busy/status 判成功/引号路径/Enter/aria 为源码/模型测试；真实浏览器/DOM/读屏/主机 status 推送时序/写盘未运行验证。
- 字段对话框：busy/OK title/十进制精确/22px/窄窗/错误 id 为源码/模型测试；真实 WebView option min-height、520px 堆叠、触控 22px、footer 换行、标签省略未目视；原生 select 下拉按 Escape 可能经共享 hook 关框（共享 hook 未改）；共享 hook Escape 未 stopPropagation 是否与全局键竞争未运行时验证。
- 比例列表：焦点/Tab/恢复/Escape 子态/busy/loading/aria/22px 为源码测试；真实 DOM/浏览器/620px 换行滚动/22px 触控观感未验证；截图列表为空。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
