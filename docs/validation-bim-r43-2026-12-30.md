# UI 域 R43：UCS 管理器/详情、图像调整、工具选项板浮动选项审计加固（2026-12-30，总第 350 轮）

本轮 4 个子代理并行（`r43-ucsmanager`、`r43-ucsdetails`、`r43-imageadjust`、`r43-toolpalettes`），主控合并、验收测试、截图、提交推送；本轮无新命令/新表/新 i18n 键（无需 registry）。用户可见文案不出现产品名/开发说明。

## 1. 本轮审计发现与修复

| 范围 | 真实缺陷与最小修复 |
|---|---|
| UCS 管理器 | ① busy 时 Escape/遮罩/标题关闭/OK/Cancel 仍直接 onClose → 统一 `requestClose`（busy 返回），关闭/OK/Cancel disabled+`linux.busy` title；② 未处理 `shell.pending` → `shellBusy = busy || shell.pending`，动作控件禁用，`run()`/打开菜单详情/删除确认均受守卫；③ loading 误显示 no_document → `field.loading` 区分，Named/Orthographic/Settings 三 tab 显示对应状态；④ 根 aria-busy/aria-describedby，当前 tab notice/错误行 id 关联；Settings tab 无文档/加载提示；关闭/保存/设为当前/详情/删除/确认/行/预设/设置 title；⑤ current-line/plane-name/向量/Ortho 标签 title+省略（`.ucs-manager__ortho-label`），确认框/设置标签断行，table-layout fixed；⑥ tabs/footer/save 行 wrap，卡片/body/panels/panel/layout/group/setting/ortho-name/select/input min-width 0；⑦ ui-button/ui-icon-button/ortho-name/setting ≥22px；⑧ 清 CSS 注释产品名；模型/命令语义未改（UCS SAVE/UCSMAN RESTORE/DELETE/UCS WORLD/UCSICON/六正交 UCS 3POINT 预设）。 |
| UCS 详情 | 真实为只读详情（Name/Origin/X Axis/Y Axis/Z Axis/Relative To，无旋转/保存/取消/命令）。修复：① 头部关闭 18→22；② 6 个只读 dd 补完整 title，CSS 省略（overflow hidden/ellipsis/nowrap）避免长值撑开窄窗；③ body min-width 0/overscroll contain、fields min-width 0；④ `ucsDetailsOf` 非平面值（name 非 string）返回 null，不再误当 Unnamed；⑤ UcsManager 打开后文档关闭/loading 关闭详情快照（effect `!hasDocument && details!==null → setDetails(null)`）；⑥ 清 CSS 注释产品名、更新过时注释；⑦ note 段落 id+aria-describedby，底部 Close title。 |
| 图像调整 | ① loading 误显示 no_document → `field.loading`；② Escape/背景/Close/Cancel busy 可关闭 → `requestClose`（busy 拒绝），Close/Cancel disabled，背景/Escape 同一入口；③ 无 Tab 陷阱/恢复/手写初始化 → 共享 `useConfirmDialogFocus`（目标时初始亮度滑块，无目标 Cancel；选择变化重新聚焦；卸载恢复），有 dialog ref/tabIndex；④ 新增 `shellBusy = busy || shell.pending` 禁用全部字段/Reset/OK+aria-busy；⑤ 错误状态不可达：`submitCommand` 不 throw → 加 `shell.canCommand` 准入（未准入禁用 OK+unavailableReasonKey title/错误）；提交后等新鲜 `cad_status`，`status.error` 非空保留框显示 `image_adjust.error.failed`，成功推送才关闭；⑥ 数字空值 `Number('')==0` → 忽略空白/非有限，保留原值（范围裁剪/取整保持）；⑦ dialog aria-describedby（hint/notice/error）/aria-busy/tabIndex=-1/data-testid，标题/字段标签/端点/文件名 title+省略，预览仍 pending 占位不伪造；⑧ 按钮/图标/滑块/复选行 ≥22、body min-width 0/overflow-x hidden、表单布局字段行 min-width 0、footer wrap、460px 断点；⑨ 清组件/模型注释产品名/年份。 |
| 工具选项板浮动选项 | ① 共享壳底部按钮 sm 20px、标题关闭 xs 18px → `.tool-palettes-dialog` 下统一 ≥22，control min-height 22；② h2 inline-flex 文本无法省略且无 title → h2 title + `.tool-palettes-dialog__title` 独立省略，图标/关闭按钮不被长标题压；③ Flyout Close 补 `toolpalettes.flyout.close_button` title；④ 空形状行（冻结不可达）补 title+省略，不引入形状/新键；⑤ body min-width 0、footer wrap/min-width 0；⑥ 核对 Escape 捕获、IME、Tab 陷阱、初始/恢复、backdrop、单模态、aria-modal/labelledby 正确；Flyout 纯只读空模型无 OK/Cancel/Apply、无命令/宿主通道/I/O/status 写入/loading/error/busy 伪造；菜单 dock/auto-hide/transparency/sort/customize 仍 disabled pending。 |

## 2. 计数与一致性

- 本轮无新命令（`CommandId` 保持 **463**、`ARGUMENT_COMMANDS` **426**、`EXPECTED_COMMAND_COUNT` 463）；无新表（`.ymodel` minor 保持 **114**）；`pendingTools` 为空；插件镜像无变更（未推送插件）。
- 本轮无新/删 i18n 键（**11511** 不变）；复用现有键；`check-i18n.py` 通过。
- 修复：R43 两代理同时改 UcsDetailsDialog/UcsManagerDialog，主控合并 ucs-manager.css 冲突（保留 HEAD 注释、并入 `overflow-x:hidden` 与 `.ucs-details__head .ui-icon-button`）；imageadjust audit FOCUSABLE selector 字符串转义错（`-1]"` vs `-1]`）→ 修正；ucsmanager audit 旧 dd overflow-wrap 断言与 ucsdetails 的 ellipsis 冲突 → 改断言 ellipsis+title；ucsdetails audit h2 带 title 属性和 hasDocument/shellBusy 新写法 → 按真实源码断言并强化语义。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | **8044 passed / 0 failed**；`npm run typecheck` PASS |
| `python3 scripts/check-i18n.py` | OK，**11511 keys** |
| `python3 scripts/check-file-size.py` | OK，**9152 files / limit 1000** |
| `python3 scripts/check-command-docs.py` / `check-architecture.py` | PASS（0 mismatches / 42 packages） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |
| Rust tests | 本轮无 Rust 源码改动，未重跑；沿用 R38：cad-app **6330/3 ignored**、cad-ui-core **1863/1 ignored**、cad-db **710**、cad-host **750** |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r43-2026-12-30/`：`01-ucsmanager.png` + log + README；探针 `scripts/lib/linux-bim/r43-evidence.js`；`scripts/capture-full.sh --no-build`（需显式 WAYLAND_DISPLAY=wayland-0/XDG_RUNTIME_DIR）；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`（cad2d profile，UCS 管理器为共享对话框）。
- `01-ucsmanager.png`：命令行输入 `UCSMAN` 打开 UCS 对话框（dialogPresent=true，标题 UCS）；tabs 命名 UCS/正交 UCS/设置；行 世界当前/名称深度/俯视当前 0.0000/仰视/前视/后视/左视/右视；按钮 命名 UCS/正交 UCS/设置/世界当前/保存/设为当前/详细信息/删除/俯视当前/仰视/前视/后视等；画面显示当前 UCS 世界、名称列表、保存/设为当前/详细信息/删除与当前 UCS 原点/X/Y/Z 轴。
- 日志 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- UCS 管理器：busy/pending/loading/aria/标题/22px/窄窗为源码/模型测试；真实 DOM/浏览器/窄窗/长 CJK/checkbox 22px 热区/Details 焦点未验证；截图仅命名 UCS tab。
- UCS 详情：只读 6 字段/非平面校验/无文档关快照/aria 为源码/模型测试；真实 dd 省略+title 浮层/窄窗/22px 对齐未验证。
- 图像调整：loading/busy/共享焦点/准入/新鲜 status/空数字/22px/460px 为源码/模型测试；真实浏览器布局/行内 56/24/44px 可读性/22px 观感/焦点迁移/status 推送时序与 10×30ms 轮询未验证。
- 工具选项板浮动：22px/标题省略/flyout Close title/空形状行/窄窗 wrap 为源码测试；真实渲染/主题对比度/换行未目视；Flyout 空模型无 OK/Cancel/Apply/命令/I/O/status 写入。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
