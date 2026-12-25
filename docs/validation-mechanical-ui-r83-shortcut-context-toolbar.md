# 机械设计域 UI 第 83 轮：Context Toolbar `Show in shortcut menu`（2026-12-25）

本轮实现官方 Context Toolbar 偏好 `Show in shortcut menu`（中文“在快捷菜单中显示”）：
CAD 快捷菜单（canvas 右键菜单）顶部复用同一 `SelectionContextToolbar`，可通过
CommandManager Customize → Toolbars → Context Toolbar 关闭；无新命令、IPC 通道、
存储 key 或 window 监听。

## 1. 实现范围

- `context-toolbar-store.ts`：`ContextToolbarSnapshot` 增加
  `showInShortcutMenu: boolean`（默认 `true`）；新增 `setShowInShortcutMenu`；保留
  `showOnSelection` / `showQuickConfigurations`；`resetContextToolbar` 恢复三项；
  v1 持久化 payload 增加该字段。解析旧 v1 payload 时缺失的
  `showInShortcutMenu` 默认为 `true`（兼容已有持久化），字段存在但类型错误则整个
  payload 回默认；仍是同一个 `yacr.mechanical.contextToolbar` key，全部存储访问保持
  try/catch、不可变 snapshot 与订阅，不引用 React/DOM/window/IPC/命令。
- `SelectionContextToolbar.tsx`：增加可选 `surface?: 'breadcrumbs' | 'shortcut-menu'`。
  面包屑表面仍由 `showOnSelection` 门控（原挂载不变）；快捷菜单表面由
  `showInShortcutMenu` 门控，复用同一 7 行模型与 `SelectionQuickConfigurations`，
  不复制命令、不新增 i18n key。
- `selection-toolbar-gate.ts`：把原 `SelectionBreadcrumbs` 的真实显示 gate 提为纯函数
  （机械域、桌面布局、非 viewer、可见文档、恰好一个选择、非属性管理器、非标注/尺寸
  对象）；面包屑与快捷菜单共用。
- `ContextMenu.tsx`：新增可选 `leading?: React.ReactNode`，在 sections 之前渲染
  `.context-menu__leading` header（并在有 sections 时加一个既有样式的 separator）；
  不传时不产生任何额外 DOM、键盘模型或 ARIA 变化。menu root 仍 `role="menu"`，
  `aria-activedescendant` 只指向菜单项；header 内按钮获焦时 Enter/Space 留给按钮
  原生激活。header 打开的 Quick Configurations portal 标记为
  `data-context-menu-child`，外层菜单不会在点击前误关闭。
- `ShellChrome.tsx`：仅在 `contextToolbar.showInShortcutMenu` 为 true 且共享真实 gate
  通过时向既有唯一 `ContextMenu` 传
  `leading={<SelectionContextToolbar active surface="shortcut-menu" />}`；无选择、
  viewer、移动布局等情况下 `leading` 为 `undefined`。
- `CommandManagerCustomizeDialog.tsx`：Toolbars → Context Toolbar 新增真实 checkbox
  （`mechanical.context_toolbar.show_in_shortcut_menu`，zh“在快捷菜单中显示” /
  en“Show in shortcut menu”），checked/onChange 接共享 store；Reset 通过同一
  `resetContextToolbar()` 恢复 true；`toolbarsAtDefaults` 纳入第三项 Context Toolbar
  偏好。QAT、Commands 与既有选项保持。
- i18n：`crates/cad-ui-core/i18n/{zh-CN,en}.json` 各新增 1 个 key。
- `style.css`：新增 `.context-menu__leading` 轻量 flex 容器规则，沿用既有菜单层级。

## 2. 测试更新

- `context-toolbar-persist.test.ts`：默认值、三项独立 set、旧 v1 payload 缺字段默认
  true、错误类型整包回默认、写回顺序、重启恢复、reset 与阻塞存储。
- `context-toolbar-preference.test.ts`：三项默认/独立/订阅、旧断言保留并扩展到
  三项；对话框 checkbox 与 Reset/toolbarsAtDefaults；i18n key 集合；文件大小。
- `context-toolbar-storage-sync.test.ts`：跨窗口同步快照含三项，旧字段仍可读。
- `context-toolbar-shortcut-menu.test.ts`（新增）：`ContextMenu` `leading` 渲染顺序、
  无 header 时既有菜单/ARIA/键盘不变、无新监听；`ShellChrome` 仅在偏好友好且真实
  selection gate 通过时传同一组件、无新命令/IPC/存储/window 监听；CSS/i18n/文件
  行数上限。
- `mechanical-selection-quick-configurations.test.ts`、`mechanical-commandmanager-customize.test.ts`、
  `commandmanager-commands-tab.test.ts`：catalog key 集合与 `toolbarsAtDefaults`
  断言同步扩展，不放宽既有断言。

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
  test/context-menu.test.ts \
  test/selection-context-toolbar.test.ts \
  test/mechanical-selection-quick-configurations.test.ts \
  test/mechanical-commandmanager-customize.test.ts \
  test/commandmanager-commands-tab.test.ts)
(cd apps/desktop-ui && npm test)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

未验证项：真实宿主页面中右键菜单顶部工具栏的视觉位置/截断/点击与快速配置子菜单的
实际交互、真实 OS 输入/焦点/键盘、其它平台运行时；仅完成源码/契约与静态检查准备。
