# 机械设计域 UI 复刻第 54 轮：Selection Context Toolbar Quick Configurations

## 1. 本轮落地

在机械域选择上下文工具栏（原 7 行真实命令/动作不变、顺序与 ARIA 不变）末尾挂载真实的
Quick Configurations 控件：

- 新增 `SelectionQuickConfigurations.tsx`：按钮 label 使用新 key
  `mechanical.context_toolbar.quick_configurations`（zh“快速配置” / en“Quick Configurations”），
  图标复用现有 `settings` glyph（现有 icon 集没有 `configuration`/`options`，未新增图标）。
- 读取走 `ConfigurationManager` 已在用的 host read：`invoke(PARAM_LIST_COMMAND)` +
  `parseParamListAnswer`；不新增 IPC、命令、存储或轮询。
- 读取时机：控件挂载、`documentLabel` 变更、`status.commandLog.length` 变更；`documentLabel`
  为 `null` 时清空配置/active/错误；旧文档答案用 `live` 守卫丢弃；读取失败清空列表并把
  host 原因为错误提示（按钮禁用 + `role="alert"`），不伪造列表或成功。
- active 勾选来自 host 的顶层 `active` 字段（与 `ConfigurationManager` 同一字段）；
  配置名按 host 原名直接显示（不经 i18n catalog，避免名称与 catalog key 碰撞）。
- 菜单复用共享 context-menu 样式与 `placeContextMenu` 定位（portalled 到 body）；
  每行用 `shell.canCommand(item.command)` 做真实 admission，选中行调用
  `shell.runCommand(configActivationCommand(name))`（既有 `-PARAMETERS CONFIG <name>` 路径），
  本地不做乐观 active 切换；无配置/无文档/读取失败时按钮禁用，不伪造 base 行。
- 机械域 CSS：`mechanical-selection-quick-configurations.css`，全部规则以
  `:root[data-domain="mechanical"]` 作用域，wrapper 保持 pointer-transparent。
- 不进入 Help Center / localStorage / 命令域表；不改 Rust/Corner。

## 2. 改动文件

- `apps/desktop-ui/src/domains/mechanical/SelectionQuickConfigurations.tsx`（新增）
- `apps/desktop-ui/src/domains/mechanical/selection-quick-configurations.ts`（新增，纯模型）
- `apps/desktop-ui/src/domains/mechanical/mechanical-selection-quick-configurations.css`（新增）
- `apps/desktop-ui/src/domains/mechanical/SelectionContextToolbar.tsx`（挂载新控件）
- `crates/cad-ui-core/i18n/{zh-CN,en}.json`（新增 1 个 key）
- `apps/desktop-ui/test/mechanical-selection-quick-configurations.test.ts`（新增）
- `apps/desktop-ui/test/selection-context-toolbar.test.ts`（更新既有断言）
- `apps/desktop-ui/test/context-toolbar-preference.test.ts`（更新既有断言）

## 3. 验证状态

本轮按主控要求**没有运行任何测试/构建命令**，以下全部 **NOT RUN**：

- `(cd apps/desktop-ui && node --test test/mechanical-selection-quick-configurations.test.ts)`
- `(cd apps/desktop-ui && node --test test/selection-context-toolbar.test.ts)`
- `(cd apps/desktop-ui && node --test test/context-toolbar-preference.test.ts)`
- `python3 scripts/check-i18n.py`
- `python3 scripts/check-file-size.py`
- `(cd apps/desktop-ui && npm test)` / `npm run build`

## 4. 未验证点

- 未在真实宿主上点击验证菜单打开、配置激活与 host `cad_status` 回读刷新；无截图/视觉证据。
- `canCommand('-PARAMETERS CONFIG <name>')` 的逐行 admission 未运行验证（复用现有命令语法与该
  命令的既有 catalog 条目）。
- 新 CSS 与弹出菜单的实际布局、焦点与键盘行为（Escape/外出点击已实现但未运行）**NOT VERIFIED**。
- Windows/macOS/Android/Web 运行时均 **NOT VERIFIED**。
