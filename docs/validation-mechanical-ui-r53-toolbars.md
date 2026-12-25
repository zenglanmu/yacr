# 机械设计域 UI 复刻第 53 轮：Customize CommandManager 工具栏页签

## 1. 本轮落地

`CommandManagerCustomizeDialog` 在既有 `CommandManager` / `Commands` 两个页签后增加
真实 `Toolbars` 页签（默认仍打开 `CommandManager`）：

- **上下文工具栏区**：把原 `CommandManager` 页的 `Context Toolbar` 段落整体移到
  `Toolbars` 页；仍读写 `context-toolbar-store`，`checked` 取
  `contextToolbar.showOnSelection`，`onChange` 仍走 `setShowOnSelection`，
  `mechanical.context_toolbar.section` / `mechanical.context_toolbar.show_on_selection`
  双 key 不变。
- **快速访问工具栏区**：真实 checkbox，`checked={shell.toolbarVisible}`，
  `disabled={shell.viewerMode}`，文案/aria 复用既有 `draw.kind.toolbar`，点击派发
  `shell.runCommand(shell.toolbarVisible ? '-TOOLBAR HIDE' : 'TOOLBAR')`，与
  `QatCustomizeMenu` 共用同一条真实命令路径。
- 新 i18n 仅新增 `ribbon.customize_toolbars_tab`（zh `工具栏` / en `Toolbars`），
  两个目录同步；其余文案全部复用既有 key（`qat.label`、`draw.kind.toolbar`、
  既有 context toolbar key）。
- 未新增命令、IPC、存储、命令浏览器条目或文档状态；`Toolbars` 页只放上述两个
  真实设置。CSS 未新增选择器，沿用机械域作用域内的
  `.cm-customize__section` / `.cm-customize__check` 布局。

## 2. 修改文件

- `apps/desktop-ui/src/domains/ui/CommandManagerCustomizeDialog.tsx`
- `apps/desktop-ui/test/commandmanager-commands-tab.test.ts`
- `apps/desktop-ui/test/mechanical-commandmanager-customize.test.ts`
- `apps/desktop-ui/test/context-toolbar-preference.test.ts`
- `crates/cad-ui-core/i18n/zh-CN.json`
- `crates/cad-ui-core/i18n/en.json`
- 本文件

## 3. 主控验证命令（本实现子智能体未运行）

按工作指令，本轮**未运行任何测试/构建命令**：

```bash
(cd apps/desktop-ui && node --test test/commandmanager-commands-tab.test.ts \
  test/mechanical-commandmanager-customize.test.ts \
  test/context-toolbar-preference.test.ts)
(cd apps/desktop-ui && npm test)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

以上均为 **NOT RUN**；测试结果与退出码由主控补录。

## 4. 未验证点

- 浏览器/真实宿主中的页签点击、焦点回还、窄宽度布局与滚动仅由源码契约断言，
  未做运行时/视觉验证。
- `TOOLBAR` / `-TOOLBAR HIDE` 点击后的真实可见性切换未运行宿主点验。
- 其它平台运行时、真实 GPU、真实 OS 输入均 **NOT VERIFIED**。

## 5. 与参考的剩余差距

- `Toolbars` 页只实现已有真实状态的两个设置；官方其余工具栏/锁定/拖放自定义
  项目前没有真实状态或命令，未伪造。
- 参考软件的 `Commands` 页仍为本仓库真实命令浏览器 + Run，不等同于官方完整
  自定义命令页。
