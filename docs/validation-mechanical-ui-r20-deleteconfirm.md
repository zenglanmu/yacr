# 机械设计域 FeatureManager 删除特征确认模态（第 20 轮，2026-12-25）

本轮为 FeatureManager 特征行右键菜单与悬浮上下文工具栏的“删除特征”增加真实确认
流程：点击 `feature.delete` 先打开确认模态，只有确认后才分发既有
`FEATUREDELETE <order>`。Feature Ops 托盘面板的既有直接删除入口保持不变。

## 1. 改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/FeatureDeleteConfirmDialog.tsx` | 新确认模态：`createPortal` 到 `document.body`，`role="dialog"`、`aria-modal="true"`、`aria-labelledby`/`aria-describedby`；标题复用 `feature.ops.delete`，消息用新键 `mechanical.tree.delete_confirm`（`{name}` 取 `featureOperationKey(row.token)`，未知 token 显示原 token）；确认按钮复用 `draw.kind.erase`，取消复用 `tool.cancel`；复用 `useConfirmDialogFocus` 实现挂载聚焦安全取消、Tab 捕获、Escape 取消与卸载焦点恢复；backdrop `onPointerDown` 只在外层背景时取消；busy 时两按钮 `disabled` 并标 `aria-busy`；命令拒绝显示在模态内 `role="alert"`。 |
| `apps/desktop-ui/src/domains/mechanical/feature-delete-confirm.ts` | 纯 helper `featureDeleteTarget(row)`：只接受非负安全整数 `order`，经既有 `featureDeleteCommand(order)` 构造精确 `FEATUREDELETE <order>`；非法 order/body 行返回 `null`，不打开模态、不伪造命令。 |
| `apps/desktop-ui/src/domains/mechanical/MechanicalTree.tsx` | 新增 `pendingDelete`（含 row/order/command）、`deleteBusy`、`deleteError` 与 `deleteBusyRef`；右键菜单和上下文工具栏的 `feature.delete` 分支在 `runFeatureCommand` 之前拦截并调用 `requestFeatureDelete`，点击不再直接分发；确认处理 `confirmFeatureDelete` 重新调用 `featureDeleteCommand(target.order)` + 既有 `invoke('cad_command', { command })`，以 ref 防重复，成功后清 pending 并 `setNonce` 刷新，失败写 `deleteError`；取消处理清状态且不调用宿主；模态打开期间 `FeatureContextToolbar` 经 `hidden` 隐藏；文档切换时清理 pending。 |
| `apps/desktop-ui/src/domains/mechanical/mechanical-delete-confirm.css` | 仅 `:root[data-domain="mechanical"]` 作用域：固定全屏 backdrop、卡片、标题/消息/错误、右对齐按钮、`:disabled`/`:focus-visible`/`:hover`；复用现有 `--panel`/`--text`/`--danger`/`--hover`/`--focus` 令牌，无品牌和外部资源。 |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | 新增 `mechanical.tree.delete_confirm`：zh `将删除特征“{name}”？此操作可以通过撤销恢复。`；en `Delete feature “{name}”? You can undo this operation.`。键集双目录同步。 |
| `apps/desktop-ui/test/feature-delete-confirm.test.ts` | 新增：helper 的合法/非法 order；模态 portal/dialog 语义/焦点/Escape/backdrop/文案键/busy/无 IPC；树的两入口拦截、确认才分发、取消不调用、busy 防重复、非法 order 不打开、工具栏隐藏、无新 IPC/存储；双目录 i18n；CSS 作用域；≤1000 行。 |
| `apps/desktop-ui/test/feature-tree-menu.test.ts` | 更新删除用例为“打开确认模态而非直接分发”，保留 suppress/rollback/edit/菜单 6 项/无字面命令/无新 IPC 断言。 |
| `apps/desktop-ui/test/mechanical-tree-context-toolbar.test.ts` | 更新工具栏 `hidden` 表达式以覆盖确认模态打开期间；保留既有工具栏/More/排布/命令断言。 |
| `apps/desktop-ui/src/domains/mechanical/feature-menu.ts` | 同步注释：菜单模型仍构造 `FEATUREDELETE`，树在点击时先打开确认模态；不改菜单项、命令或 key。 |
| `AGENTS.md` | 同步“删除特征”描述为“先打开确认模态，确认后才分发”。 |

未修改 Rust、`ToolbarPref`、`Copy11` 或 `ConfirmationCorner`，未新增命令/IPC/存储。

## 2. 验证状态

本轮实现子智能体按分工**未运行**任何测试或构建命令，也**未使用**系统截图工具：

```text
cd apps/desktop-ui && node --test test/feature-delete-confirm.test.ts test/feature-tree-menu.test.ts test/mechanical-tree-context-toolbar.test.ts   NOT RUN (本轮未运行)
cd apps/desktop-ui && npm test                                                   NOT RUN (本轮未运行)
cd apps/desktop-ui && npm run build                                              NOT RUN (本轮未运行)
python3 scripts/check-i18n.py                                                    NOT RUN (本轮未运行)
python3 scripts/check-file-size.py                                               NOT RUN (本轮未运行)
```

主控可执行的最小验证命令：

```bash
(cd apps/desktop-ui && node --test test/feature-delete-confirm.test.ts test/feature-tree-menu.test.ts test/mechanical-tree-context-toolbar.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 3. 未验证点

- 组件/样式/测试的实际运行结果：**NOT RUN**（由主控执行）；`tsc --noEmit` 与 Vite 构建同样未运行。
- 真实宿主中确认按钮调用 `FEATUREDELETE <order>` 的 IPC 往返、拒绝文案与撤销恢复：**NOT VERIFIED**（仅源码/契约测试覆盖）。
- 模态的真实浏览器排版、焦点环、Escape/backdrop 事件时序与移动窄屏表现：**NOT VERIFIED**（未截图，未跑 DOM 测试）。
- Windows/macOS/Android/Web 运行时：**NOT VERIFIED**。
