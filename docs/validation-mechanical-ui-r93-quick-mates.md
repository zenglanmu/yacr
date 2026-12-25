# 机械设计域 UI 第 93 轮：Context Toolbar Quick Mates（2026-12-25）

本轮实现官方 Context Toolbar 的 Quick Mates 子集与真实 `Show quick mates` 偏好：
选择上下文工具栏（面包屑旁与快捷菜单顶部共用同一组件）新增“快速配合”按钮与菜单，
菜单只列出既有真实装配命令/动作；CommandManager Customize → Toolbars → Context
Toolbar 新增 `Show quick mates` checkbox；持久化复用同一 `yacr.mechanical.contextToolbar`
v1 key。无新命令、IPC 通道、storage key 或 window 监听。

## 1. 实现范围

- `context-toolbar-store.ts`：`ContextToolbarSnapshot` 增加
  `showQuickMates: boolean`（默认 `true`）；新增 `setShowQuickMates`；保留
  `showOnSelection` / `showQuickConfigurations` / `showInShortcutMenu`；
  `resetContextToolbar` 恢复四项；v1 持久化 payload 追加 `showQuickMates`。
  解析旧 v1 payload 时缺失的 `showInShortcutMenu` / `showQuickMates` 各自默认
  `true`（兼容已有持久化），字段存在但类型错误则整个 payload 回默认；仍是同一个
  key，存储访问保持 try/catch、不可变 snapshot 与订阅。
- `selection-quick-mates.ts`：纯模型三行：
  - `assembly.item.mate_coincident` → `MATE COINCIDENT`（icon `align`）
  - `assembly.item.mate_parallel` → `MATE PARALLEL`（icon `align`）
  - `assembly.item.more_mates` → `SHELL_ACTIONS.assemblyMates`（icon `align`，
    既有配合托盘面板）
  行定义与既有装配 ribbon 行逐字段一致；不列未实现的 DISTANCE/ANGLE 等配合类型。
  `quickMateEntryEnabled`：命令行走 `shell.canCommand(command)`，动作行按既有
  ribbon/heads-up 对 `SHELL_ACTIONS` 的“始终可用”规则。
- `SelectionQuickMates.tsx`：订阅 `showQuickMates`；false 时不渲染按钮/菜单并关闭
  已打开菜单；true 时渲染真实按钮（key `mechanical.context_toolbar.quick_mates`，
  zh“快速配合”/en“Quick Mates”，icon `align`）并打开共享 `placeContextMenu` +
  `context-menu` 样式 portal，三行由模型驱动。选择命令走 `shell.runCommand`，
  动作走 `shell.runAction`；禁用行用 `aria-disabled` 且不派发；无新命令/IPC/storage。
- `SelectionContextToolbar.tsx`：在 `<SelectionQuickConfigurations />` 之后挂载
  `<SelectionQuickMates />`；原 7 行顺序、命令、选择 gate 与 ARIA 不变。
- `CommandManagerCustomizeDialog.tsx`：Toolbars → Context Toolbar 新增真实 checkbox
  （`mechanical.context_toolbar.show_quick_mates`，zh“显示快速配合”/en“Show quick mates”），
  checked/onChange 接共享 store；`toolbarsAtDefaults` 纳入 `showQuickMates`；Reset 通过
  同一 `resetContextToolbar()` 恢复 `true`。原 Show on selection / Show quick
  configurations / Show in shortcut menu / QAT / Commands 保持。
- i18n：`crates/cad-ui-core/i18n/{zh-CN,en}.json` 各新增 2 个 key，键集同步。
- `mechanical-selection-quick-mates.css`：机械域 `:root[data-domain="mechanical"]`
  scope，wrapper pointer-transparent，按钮复用既有 `sw-breadcrumbs__tool`。

## 2. 测试更新

- `context-toolbar-persist.test.ts`：四字段默认/独立 set/旧 payload 缺
  `showInShortcutMenu`/`showQuickMates` 默认 true/错误类型整包回默认/写回顺序/
  重启恢复/reset/阻塞存储；新增 `showQuickMates` 独立持久化与旧 payload 用例。
- `context-toolbar-preference.test.ts`：四项默认/独立/订阅；对话框 checkbox、
  `toolbarsAtDefaults`、Reset；i18n key 集合；Quick Mates 组件订阅与隐藏 gate；
  无命令/IPC/storage 扫描；CSS scope 与行数上限。
- `context-toolbar-storage-sync.test.ts`：跨窗口同步快照含 `showQuickMates`，
  消费组件列表加入 `SelectionQuickMates`。
- `context-toolbar-shortcut-menu.test.ts`：Toolbars checkbox/重置断言同步，
  Quick Mates portal 标记 `data-context-menu-child`。
- `mechanical-selection-quick-mates.test.ts`（新增）：三行模型、与装配 ribbon 一致、
  既有 MATE 命令与 `assemblyMates` 动作、`canCommand`/动作可用性/disabled、
  按钮与菜单、共享派发、隐藏 gate、无新命令/IPC/storage、i18n、CSS scope、行数。
- `selection-context-toolbar.test.ts`、`mechanical-selection-quick-configurations.test.ts`、
  `mechanical-commandmanager-customize.test.ts`、`commandmanager-commands-tab.test.ts`：
  挂载顺序、catalog key 集合与 `toolbarsAtDefaults` 断言同步扩展，既有断言保留。

## 3. 验证状态

- **NOT RUN**：按本轮子智能体 lane 约束，未运行任何测试或构建命令，也未使用系统
  截图工具；本文件只记录实现与待主控执行的验证。
- 主控最小验证命令：

```bash
(cd apps/desktop-ui && node --test \
  test/context-toolbar-persist.test.ts \
  test/context-toolbar-preference.test.ts \
  test/context-toolbar-storage-sync.test.ts \
  test/context-toolbar-shortcut-menu.test.ts \
  test/selection-context-toolbar.test.ts \
  test/mechanical-selection-quick-configurations.test.ts \
  test/mechanical-selection-quick-mates.test.ts \
  test/mechanical-commandmanager-customize.test.ts \
  test/commandmanager-commands-tab.test.ts)
(cd apps/desktop-ui && npm test)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

未验证项：真实宿主页面中按钮/菜单的视觉位置、截断与点击、快捷菜单顶部挂载后的
实际交互、真实 OS 输入/焦点/键盘、其它平台运行时；仅完成源码/契约与静态检查准备。
