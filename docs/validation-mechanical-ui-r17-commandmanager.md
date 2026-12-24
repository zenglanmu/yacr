# 机械设计域 UI 复刻第 17 轮验收：CommandManager 启用/停用

本轮为机械 CommandManager 增加 session 级启用/停用。状态属于展示偏好：
不写文档、不持久化、不发 IPC、不增加 CAD 命令。实现与测试已落盘，**本轮未运行
任何测试或构建命令（NOT RUN）**；下列验证命令由主控执行。

## 1. 实现

- `ribbon-display-store.ts` 的不可变快照新增 `enabled: boolean`（默认 `true`）；
  新增 `toggleCommandManager()` 保留 hidden/order/largeButtons 选择并切换状态；
  `resetRibbonDisplayState()` 通过默认快照恢复 `enabled: true`。
- `DomainRibbonBand.tsx` 只对 below 摆放的机械 CommandManager 读取 `enabled`：
  禁用时不渲染 ribbon（菜单栏/工作区保持），不注册 Ctrl+Page 监听，不保留
  页签菜单/变体弹层；同时关闭瞬时菜单并让溢出测量在恢复后重新运行。恢复启用后
  继续使用原有的隐藏页签、页签顺序与紧凑/大按钮状态。
- `ribbon-tab-visibility.ts` 新增页签右键菜单可勾选行 `Enable CommandManager`
  （`ribbon.enable_commandmanager`），checked 反映 enabled，点击通过
  `toggleCommandManager()` 切换并关闭菜单；右键菜单新增该独立 section。
- `mechanical/menu.ts` 的 View 菜单新增“显示/隐藏 CommandManager”
  （`mechanical.menu.command_manager`，shell action `commandManager`），
  供禁用后恢复。
- `ribbon/actions.ts` 新增 `SHELL_ACTIONS.commandManager`；`shell-value.ts` 的
  `runAction` 分支调用 `toggleCommandManager()`，没有新增 CAD command/IPC/storage。
- `ribbon-tab-reset.ts` 的 reset 行在含禁用状态时也可用；reset 恢复 enabled=true。
- 双目录 i18n 新增键：
  - zh-CN：`mechanical.menu.command_manager` = “显示/隐藏 CommandManager”，
    `ribbon.enable_commandmanager` = “启用 CommandManager”；
  - en：`mechanical.menu.command_manager` = “Show/Hide CommandManager”，
    `ribbon.enable_commandmanager` = “Enable CommandManager”。

## 2. 测试契约

新增/更新前端测试覆盖：

- store 默认 enabled、切换、不可变冻结、订阅通知、reset 恢复与布局字段保留；
- 页签 Enable 行 checked/稳定 id/key、无 CAD command；
- band 禁用时返回 null、不注册快捷键、菜单状态清理、恢复时重新注册；
- 机械 View 菜单项、action token 与 `runAction` 分支；
- reset 恢复 enabled、reset 行在禁用时可用；
- 既有 visibility/order/large/reset/Ctrl+Page/last-visible/only-below 契约；
- 不新增 command/IPC/storage；双目录 i18n key 与文本；
- 改动文件与测试文件均 ≤1000 行。

## 3. 主控最小验证

```bash
(cd apps/desktop-ui && node --test test/ribbon-display-store.test.ts test/ribbon-tab-reset.test.ts test/domain-ribbon-tab-visibility.test.ts test/domain-ribbon-keys.test.ts test/mechanical-cm-buttons.test.ts test/ribbon-tab-order.test.ts test/mechanical-commandmanager-toggle.test.ts test/mechanical-domain.test.ts)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

如需完整前端验证，再执行 `(cd apps/desktop-ui && npm test)`；
本轮未运行 `npm run build` / Rust 构建。

## 4. 未验证点

- 所有测试/构建在本轮均 **NOT RUN**；结果待主控验证。
- 未做真实宿主运行/截图/OS 输入证据；禁用后由 View 菜单恢复、页签右键菜单点击
  切换、菜单栏/工作区保持均为源码级与纯模型契约，运行时行为 NOT VERIFIED。
- 未触及 Rust、TaskPane、Copy9、FeatureLabel、Corner。
