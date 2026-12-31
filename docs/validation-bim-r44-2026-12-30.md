# UI/工具与 BIM 面板域 R44：工具选项板面板/选项、BIM 视图过滤器、UCS 图标审计加固（2026-12-30，总第 351 轮）

本轮 4 个子代理并行（`r44-toolpanel`、`r44-tooloptions`、`r44-viewfilters`、`r44-ucsicon`），主控合并、验收测试、截图、提交推送；本轮无新命令/新表/新 i18n 键（无需 registry）。用户可见文案不出现产品名/开发说明。

## 1. 本轮审计发现与修复

| 范围 | 真实缺陷与最小修复 |
|---|---|
| 工具选项板面板 | ① loading 折进 documentOpen 致 Insert 禁用提示 no_document、toolAdmission busy 分支不可达 → 两者分离，加载显示 `classicinsert.refusal.busy`；② 空状态不分场景 → 新纯模型 `toolPalettesEmptyState/Key`，用既有 `field.loading`/`toolpalettes.tool_properties.no_document`/`toolpalettes.empty` 区分，空状态 role=status；③ 菜单打开对话框后菜单先卸载、shell 恢复焦点落 body → `runMenuItem` 先显式聚焦菜单按钮再关菜单，头部 View Options 按钮异步读取前先聚焦；④ 菜单 Tab 不再留在关闭/背景控件 → 关闭菜单并把焦点交回菜单按钮或 Blocks 选项卡（Escape/方向键/Home/End/外部 pointerdown 保持）；⑤ 选中工具名称/元信息 title，面板标题文本包 `.tool-palettes__title-text` 省略、图标不被压；⑥ 点击/按下无名 tile/list 行误清空选择 → 仅命名行可更新选择；⑦ Insert sm 20→≥22、面板作用域按钮/图标/tab/菜单项/BlockList 行 Focus/Insert ≥22；菜单 min/max-width/height（calc 100%-34px）/overflow-y auto/overscroll contain/overflow-wrap；tiles/list/actionbar min-width 0、actionbar wrap、tabs 不压；Shell 核对无新缺陷（标题省略/capture Escape/焦点陷阱/IME/backdrop/单一 onClose busy 由调用方守卫）。 |
| 工具选项板视图/工具属性 | View Options：① 保存 pending 时滑块/单选/下拉仍可改、setStyle/setSize/setApplyTo 未检查 busy → 全部控件 disabled={pending}，setter 加 busy 守卫；② `Apply to` 强转 → 按 `TOOL_PALETTES_APPLY_TO` 闭合查表，未知忽略；③ 草稿种子非法 state 致 undefined → `normalizeViewState` 归一但合法仍独立副本；④ OK/Cancel/title busy；标签/legend/单选项/刻度 title；⑤ requestClose 改 useCallback([onClose]) 避免草稿变化重复挂 Escape 监听；错误 role=alert/data-error-code/title 与失败保留草稿保持。Tool Properties：① loading 误报 no_document → `field.loading`+role=status；② 名称输入 title=Read-only 看不到全文 → title={nameText}，只读提示移到字段容器，名称/说明/图像标签 title；③ 颜色/线型值 title+label title；④ 关闭按钮补 `toolpalettes.tool_properties.close_button` title；只读字段 readOnly/aria-readonly 保持；⑤ CSS 省略/min-width 0、刻度行 wrap、滑块/单选 min-height 22、按钮/图标 ≥22，作用域保持。 |
| BIM 视图过滤器 | ① 无文档/loading 显示空列表且四按钮可派发 → 读 loading/documentLabel，无文档显示 `bim.dock.browser.no_document`、加载显示 `field.loading`（既有键），四按钮 `!hasDocument` 禁用+title，Clear 点击补 hasDocument 守卫；② ADD 名称/类别/参数/值含独立 `PARAM` token（ASCII 大小写不敏感）会被语法/宿主拆成条件分隔符 → 模型 `viewFilterHasParamToken`，`viewFilterAddCommand`/`viewFilterInputError` 拒绝；Apply/Delete 按整段名称不受影响；输入 aria-invalid 同步；③ 初始空表单即显示 role=alert/aria-invalid → dirty 后才显示/标记；④ `.bim-viewfilters` min-width 0、列表 overflow-x hidden、错误/空状态 overflow-wrap anywhere；22px/12rem 列表滚动/100% 宽度保持；核对仅 `shell.runCommand` 4 条真实命令、无 LIST/RENAME 伪造、无本地状态/乐观列表/额外 I/O；内联托盘无对话框不伪造 Escape/busy/focus trap。 |
| UCS 图标 | 真实实现：仅有效状态+`documentVisible`+`ucs.iconVisible===true` 才渲染，否则 null；iconVisible 仅来自 host 无本地镜像；相机姿态 volatileStatusStore 回退 status.view；纯展示叠加层无点击/键盘/焦点、CSS pointer-events none，切换入口为既有 `UCSICON ON|OFF` 命令（不改变）；根/SVG aria-hidden/role=presentation/focusable=false，名称 title={ucs.name}；无新键/CJK/产品名/额外 I/O/status 写入。修复：`.ucs-icon` 加 `max-width: calc(100% - 24px)` 避免极窄画布溢出裁切（SVG 等比缩放）。 |

## 2. 计数与一致性

- 本轮无新命令（`CommandId` 保持 **463**、`ARGUMENT_COMMANDS` **426**、`EXPECTED_COMMAND_COUNT` 463）；无新表（`.ymodel` minor 保持 **114**）；`pendingTools` 为空；插件镜像无变更（未推送插件）。
- 本轮无新/删 i18n 键（**11511** 不变）；复用现有键；`check-i18n.py` 通过。
- 修复：`ucs-manager-audit.test.ts` 1009 行超 1000 门禁 → 拆为 `ucs-manager-audit.test.ts`（830）与 `ucs-manager-audit-more.test.ts`（257），断言未删减；其余无测试失败。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | **8078 passed / 0 failed**；`npm run typecheck` PASS |
| `python3 scripts/check-i18n.py` | OK，**11511 keys** |
| `python3 scripts/check-file-size.py` | OK，**9158 files / limit 1000** |
| `python3 scripts/check-command-docs.py` / `check-architecture.py` | PASS（0 mismatches / 42 packages） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |
| Rust tests | 本轮无 Rust 源码改动，未重跑；沿用 R38：cad-app **6330/3 ignored**、cad-ui-core **1863/1 ignored**、cad-db **710**、cad-host **750** |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r44-2026-12-30/`：`01-toolpalettes.png` + log + README；探针 `scripts/lib/linux-bim/r44-evidence.js`；`scripts/capture-full.sh --no-build`（显式 WAYLAND_DISPLAY/XDG_RUNTIME_DIR）；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`（cad2d profile）。
- `01-toolpalettes.png`：命令行输入 `TOOLPALETTES` 打开工具选项板（panelPresent=true，role=dialog）；选项卡 块；空态文案“本图纸没有块。”；按钮 块；画面显示右下浮动工具选项板窗口，标题“工具选项板”与图标/设置/关闭按钮、块 tab 与空状态。
- 日志 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 工具选项板面板：loading/空态/焦点/Tab/选择/22px/窄矮窗为源码/模型测试；真实 WebView 焦点恢复/菜单极窄极矮滚动/min() 布局/长名省略未实测；Shell 未改（标题省略/capture Escape/焦点陷阱/IME/backdrop 既有）。
- 工具选项板选项：busy 锁/Apply to 校验/草稿归一/loading/只读 title/22px 为源码/模型测试；真实长名称 input 省略/legend 省略/刻度换行观感未目视；共享壳关闭按钮 busy 时仍显示可点（点击被 requestClose 拦截），未改 Shell disabled 视觉态。
- BIM 视图过滤器：状态/按钮禁用/PARAM 歧义/dirty 门控/窄托盘为源码/模型测试；真实窄托盘换行/禁用 title/loading→文档打开时序/应用高亮/读屏未验证；真实 VIEWFILTER 链路未重跑；仅隐藏无颜色覆盖不伪造。
- UCS 图标：模型/状态门控/纯展示/aria/CSS 为源码/模型测试；真实 DOM/WebView/窄窗/触控/BIM 窄桌面与 bottom 50px 避让未截图确认；图标不可点击不伪造。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
