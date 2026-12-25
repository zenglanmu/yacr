# 机械设计域 UI 复刻第 55 轮：Customize CommandManager 工具栏页“恢复默认值”

## 1. 本轮落地

`CommandManagerCustomizeDialog` 的 `Toolbars` 页在 Context Toolbar 与 Quick Access
Toolbar 两个分区之后增加真实 `Reset to Defaults` 按钮（部分官方重置）：

- 按钮文案使用新 i18n key `ribbon.reset_toolbars_defaults`（zh `恢复默认值` /
  en `Reset to Defaults`），复用既有 `refresh` 图标；两个目录同步。
- 点击调用真实 `resetContextToolbar()`，把会话级 Context Toolbar 偏好恢复为默认
  `true`；该 store 发布新快照，`Show context toolbar on selection` checkbox 由
  `useSyncExternalStore` 刷新。
- 仅当 `shell.toolbarVisible === false` 时通过既有真实命令路径
  `shell.runCommand('TOOLBAR')`（常量 `QAT_SHOW_COMMAND`）显示 Quick Access
  Toolbar；已可见时不重复派发命令，也不派发 `-TOOLBAR HIDE`。与 QAT checkbox /
  `QatCustomizeMenu` 共用同一条命令。
- 按钮 `disabled={shell.viewerMode || toolbarsAtDefaults}`，其中
  `toolbarsAtDefaults = contextToolbar.showOnSelection && shell.toolbarVisible`：
  viewer 模式或两个真实设置均已在默认值时禁用；handler 另行拒绝 viewer 模式。
- 未新增命令、IPC、存储、命令浏览器条目或文档状态；不伪造 Lock / Quick Access
  位置 / 官方其它未支持项的重置。
- 原有 CommandManager / Commands / Toolbars 三页、Context Toolbar 与 QAT checkbox、
  CommandManager 页 reset footer、Commands 搜索/Run、tab 键盘/aria/focus/Escape/
  backdrop 均保持不变。

## 2. 修改文件

- `apps/desktop-ui/src/domains/ui/CommandManagerCustomizeDialog.tsx`
- `apps/desktop-ui/src/domains/ui/commandmanager-customize.css`
- `apps/desktop-ui/test/mechanical-commandmanager-customize.test.ts`
- `apps/desktop-ui/test/commandmanager-commands-tab.test.ts`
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

- 按钮真实渲染、点击后的 checkbox 刷新与 QAT 显隐仅由源码契约断言与 store 单元
  测试覆盖；未做浏览器/真实宿主运行时或视觉验证。
- `TOOLBAR` 在 QAT 隐藏时的真实显示效果未运行宿主点验。
- 其它平台运行时、真实 GPU、真实 OS 输入均 **NOT VERIFIED**。

## 5. 与参考的剩余差距

- 本轮只重置 `Toolbars` 页两个真实设置（Context Toolbar 偏好 + Quick Access
  Toolbar 可见性）；官方其余工具栏/锁定/拖放/位置自定义未支持，未伪造。
- 官方完整工具栏自定义页、拖放重排与多工具栏布局仍为后续工作。
