# 机械设计域 UI 复刻第 44 轮：视图定向对话框（2026-12-25）

本轮在机械域 View 菜单中实现“视图定向…”模态对话框，复用已有的 7 个真实标准视图
（`STANDARD_VIEWS` / `shell.runStandardView(view)`）与其真实可用性规则，不新增 CAD 命令、
IPC、storage 或标准视图数据。按本轮分工，**未运行任何测试、构建、截图或宿主验证命令**；
以下验证状态均为 **NOT RUN**，由主控合并后执行。

## 1. 实现

- **`apps/desktop-ui/src/domains/mechanical/view-orientation-store.ts`**：chrome-local
  会话 store，默认 `{ open: false }`，提供 `viewOrientationSnapshot`、
  `subscribeViewOrientation`、`openViewOrientation`、`closeViewOrientation`、
  `toggleViewOrientation`、`resetViewOrientation`。不可变冻结快照；无 storage / DOM /
  IPC / 命令 / React。
- **`apps/desktop-ui/src/ribbon/actions.ts`**：新增 `viewOrientation: 'viewOrientation'`
  shell action（chrome-local，无 router 命令、无 host payload）。
- **`apps/desktop-ui/src/shell/shell-value.ts`**：`runAction` 将 `viewOrientation`
  路由到 `toggleViewOrientation()`；不发送命令或 IPC。
- **`apps/desktop-ui/src/domains/mechanical/menu.ts`**：`VIEW_STANDARD` 面板保持原 7 个
  真实标准视图的顺序与定义，末尾追加 `mechanical.menu.view_orientation` 行
  （labelKey `mechanical.item.view_orientation`，icon `view`，action 新 token，无 command）。
- **`apps/desktop-ui/src/domains/mechanical/ViewOrientationDialog.tsx`**：portal 模态，
  `role="dialog"` / `aria-modal="true"` / `aria-labelledby`；从 `STANDARD_VIEWS`
  生成 7 个 tile（复用 icon/label），逐项用 `standardViewAvailable(shell, view)` 决定
  `disabled` 且保留项；点击调用 `shell.runStandardView(view)`；关闭按钮、Escape、
  backdrop 关闭；焦点进入并在卸载时恢复；Tab 留在对话框内。
- **`apps/desktop-ui/src/domains/mechanical/mechanical-view-orientation.css`**：机械域作用域
  grep `:root[data-domain="mechanical"]` 的模态/网格/焦点/禁用样式。
- **`apps/desktop-ui/src/components/Workspace.tsx`**：单一挂载 `<ViewOrientationDialog />`。
- **i18n**：`crates/cad-ui-core/i18n/{zh-CN,en}.json` 仅新增
  `mechanical.item.view_orientation`（zh “视图定向…”，en “View Orientation…”）；tile 标签
  复用既有 `view.standard.*`。
- **测试**：新增 `apps/desktop-ui/test/mechanical-view-orientation.test.ts`；更新
  `mechanical-help-center.test.ts`、`mechanical-help-simplified.test.ts`、
  `mechanical-simplified-commandmanager.test.ts` 中由真实目录遍历得出的 Help Center
  条目计数（154 → 155；候选提示计数 121 → 122、缺失候选 113 → 114）。

## 2. 语义边界

- 新入口只打开 chrome-local 对话框；不新增 CAD 命令或 IPC。tile 点击仍走既有
  `shell.runStandardView(view)` → `cad_standard_view { view }` 类型化通道。
- 对话框自身 gate：渲染域为 `mechanical`、非 viewer、非 mobile、且 `shell.documentVisible`。
  gate 失效（切域、关闭文档、切换载体布局）时关闭 store，避免重新进入时留下陈旧打开状态。
- 启用态读取真实 `standardViewAvailable`（文档打开 + 载体声明的 `standardViews` 列表）。
- 没有修改其它域、Rust、Corner、既有 HeadsUp/TaskPane/Manager 行为；原有 7 个标准视图
  命令与顺序保持不变。

## 3. 主控最小验证命令（本轮 NOT RUN）

```bash
cd apps/desktop-ui
node --test test/mechanical-view-orientation.test.ts \
  test/mechanical-help-center.test.ts \
  test/mechanical-help-simplified.test.ts \
  test/mechanical-simplified-commandmanager.test.ts \
  test/mechanical-domain.test.ts \
  test/mechanical-entrypoints.test.ts \
  test/mechanical-menu-checked.test.ts \
  test/mechanical-taskpane-toggle.test.ts

# 可选：完整前端契约（含 tsc）
npm test
npm run build

# i18n 键集/引用检查
python3 ../../scripts/check-i18n.py
```

## 4. 未验证点（NOT RUN）

- 上述所有前端测试、`npm test`、`npm run build`、`check-i18n.py` 均未运行。
- 未做真实宿主/浏览器交互验证（模态焦点陷阱、Escape/backdrop、disabled tile 表现、
  多平台布局、屏幕阅读器、DPI/缩放、真实 GPU/像素）。
- 未验证 Windows/macOS/Android/Web 运行时；仅共享层实现与源码契约测试。

## 5. 证据边界

本轮没有截图、没有真实运行输出；本文件只记录实现内容与待验证状态。任何“通过”结论须由
主控实际执行命令后另行补记，不能由本文件推定。
