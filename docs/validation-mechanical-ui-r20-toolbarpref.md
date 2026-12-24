# 机械设计域 UI 复刻第 20 轮：上下文工具栏 `Show on selection`（2026-12-25）

本轮给机械域增加一个真实的 **session 级**偏好：是否在选择对象时显示两个上下文工具栏
（选择面包屑旁的选择工具栏、FeatureManager 选中特征行的浮动工具栏）。选项来自参考软件的
context toolbar 设置；本轮只做 `Show on selection` 这一项，不伪造 quick configurations /
quick mates 等其它选项。状态只存在一个纯数据 store 中，不写文档、storage、IPC，也不新增
CAD 命令。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/context-toolbar-store.ts` | 新 store：snapshot `{showOnSelection: boolean}` 默认 `true`；`contextToolbarSnapshot` / `subscribeContextToolbar` / `setShowOnSelection(boolean)` / 仅测试用 `resetContextToolbar`；不可变冻结发布，同值不发布；无 storage/DOM/IPC/命令/React |
| `apps/desktop-ui/src/domains/mechanical/SelectionContextToolbar.tsx` | 通过 `useSyncExternalStore` 读取偏好；`showOnSelection=false` 时返回 `null` 不渲染选择工具栏；hook 无条件、在早退之前；breadcrumbs 的 `active` 门不变 |
| `apps/desktop-ui/src/domains/mechanical/FeatureContextToolbar.tsx` | 通过 `useSyncExternalStore` 读取偏好；以 `hidden = hiddenByMenu \|\| !showOnSelection` 统一驱动测量/滚动监听/定位/渲染；偏好关闭时监听清理、portal 不渲染；树选择、右键菜单、More 菜单及六项动作保持 |
| `apps/desktop-ui/src/domains/ui/CommandManagerCustomizeDialog.tsx` | 新增“Context Toolbar”区块与“Show context toolbar on selection”复选框，读写 `context-toolbar-store`；只新增这一个真实选项，其它页签/大按钮/启用/重置/关闭/Escape/焦点逻辑保持不变 |
| `crates/cad-ui-core/i18n/{zh-CN,en}.json` | 新增 `mechanical.context_toolbar.section`（zh “上下文工具栏” / en “Context Toolbar”）与 `mechanical.context_toolbar.show_on_selection`（zh “在选择时显示上下文工具栏” / en “Show context toolbar on selection”）；双目录键集一致，不改其它 prefix |
| `apps/desktop-ui/test/context-toolbar-preference.test.ts` | 新契约测试：store 默认值/发布/静默/冻结/复位、纯数据边界、选择工具栏隐藏时 breadcrumbs 保持、特征工具栏统一门与清理、对话框读写与既有键盘/关闭行为、i18n 精确键集、无新命令/IPC/storage、CSS 作用域、≤1000 行 |
| `docs/validation-mechanical-ui-r20-toolbarpref.md` | 本记录 |

未改：Rust 代码、DeleteConfirm、Copy11、Confirmation Corner、其它工作树、既有选择工具栏行模型、
FeatureManager 特征菜单、CommandManager 页签/大按钮/启用/重置模型、共享 ribbon CSS。

## 2. 行为与边界

- 默认 `showOnSelection=true`：两个上下文工具栏与既有行为一致。
- 设为 `false`：`SelectionContextToolbar` 不渲染（`nav`/`ol` 面包屑轨迹仍由
  `SelectionBreadcrumbs` 渲染，D 键定位仍作用于轨迹）；`FeatureContextToolbar` 不渲染且不保留
  滚动/缩放监听，树选择、右键菜单、More 按钮和双击编辑路径不受影响。
- 重新设为 `true`：两个工具栏按原有 `active` / 行可见性条件恢复。
- 对话框复选框 `checked` 直接来自 store，`onChange` 把 `event.target.checked` 传给
  `setShowOnSelection`；重复设置同值不发布。
- store 每次变化发布新的 `Object.freeze` 快照；快照只在 session 内存在，关闭应用回到默认。
- 没有新命令词表、Tauri/IPC、localStorage/sessionStorage/indexedDB、fetch 或
  `@tauri-apps` 访问。

## 3. 测试覆盖

- `context-toolbar-preference.test.ts`：store 默认 `true`、`setShowOnSelection(false)` 发布并冻结
  新快照且旧快照不变、同值静默、取消订阅、`resetContextToolbar` 复位；store 源文件不含
  storage/DOM/IPC/命令/React；两者隐藏/恢复的源码契约；breadcrumbs 不读取偏好且轨迹/挂载点保持；
  特征工具栏统一 `hidden` 门、`useSyncExternalStore` 无条件调用、resize/scroll 监听插入与清理、
  树内右键菜单/More 保持；对话框 import、区块/复选键、checked/onChange、唯一选项、关闭/Escape/
  焦点保持；i18n 两目录精确键值与键集；无新命令/IPC/storage；CSS 机械作用域；涉及文件与测试
  自身 ≤1000 行。
- 既有 `selection-context-toolbar.test.ts`、`selection-breadcrumbs.test.ts`、
  `mechanical-tree-context-toolbar.test.ts`、`feature-tree-menu.test.ts`、
  `mechanical-commandmanager-customize.test.ts` 断言未删除、未放宽。

## 4. 验证状态

本 lane **未运行**任何测试、构建或截图（按分工要求）。所有结论仅为源码/契约层。

## 5. 主控最小验证命令（本 lane 未运行）

```bash
(cd apps/desktop-ui && node --test \
  test/context-toolbar-preference.test.ts \
  test/selection-context-toolbar.test.ts \
  test/selection-breadcrumbs.test.ts \
  test/mechanical-tree-context-toolbar.test.ts \
  test/feature-tree-menu.test.ts \
  test/mechanical-commandmanager-customize.test.ts)

(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

可选扩展：`(cd apps/desktop-ui && npm test)`（`tsc --noEmit` + 全部前端测试）。
