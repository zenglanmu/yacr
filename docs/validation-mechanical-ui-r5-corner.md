# 机械设计域 UI 复刻第 5 轮：Confirmation Corner（2026-12-25）

本轮补上第 4 轮记录中的剩余差距之一：机械域图形区右上角的 Confirmation Corner。
当 `feature-edit-store` 中存在当前文档的活动特征编辑时，显示绿色确认勾和红色取消
叉；没有编辑时不渲染。两个按钮与 PropertyManager 共用同一组提交/取消动作。

## 1. 官方行为依据

只读抓取 `https://help.solidworks.com/2026/english/SolidWorks/sldworks/c_accepting_features.htm`
（2026 英文帮助，curl 带浏览器 UA，返回 200）。页面 “Accepting Features” 的
“Confirmation Corner” 段落记录了：

- 创建特征预览后，可以在图形区右上角的 Confirmation Corner 点击 OK 或 Cancel 图标；
- 活动 PropertyManager 中也可以点击 OK 或 Cancel；
- 系统选项 General 页有 `Enable Confirmation Corner` 开关；
- 可用 `D` 键把 OK/Cancel 移到指针位置，再按 `D` 移回。

本轮只实现可诚实接线的部分：活动特征编辑期间在图形区显示确认/取消图标，并与
PropertyManager 的同一提交/取消路径共用动作。系统选项开关、`D` 键指针移动、
Enter/Esc 快捷键在本仓库没有对应宿主状态/快捷键通道，**未实现且不伪造**。

## 2. 实现

| 文件 | 变更 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/feature-edit-store.ts` | 新增 `featureEditStillSubmitting(target)`：仅当当前 edit 的 document/order/value/busy 与提交目标完全一致时才允许结算迟到回答 |
| `apps/desktop-ui/src/domains/mechanical/feature-edit-actions.ts` | 新建共享动作：`submitFeatureEdit(t)` 处理 busy、`featureEditCommand`、唯一 `invoke('cad_command', { command })`、仅 `accepted === true` 清理、失败保留并写入真实错误；重新导出本地 `cancelFeatureEdit`；不新增命令名/存储 |
| `apps/desktop-ui/src/domains/mechanical/MechanicalPropertyManager.tsx` | 删除组件内重复提交逻辑，确认/取消改用共享 action；字段、错误、busy/disabled、EntityInfo 回退行为不变 |
| `apps/desktop-ui/src/domains/mechanical/confirmation-corner.ts` | 新建纯门控 `confirmationCornerActive`：仅 mechanical、桌面（非 mobile）、非 viewer、有可见文档且存在该文档的 edit |
| `apps/desktop-ui/src/domains/mechanical/MechanicalConfirmationCorner.tsx` | 新建确认角组件：无条件订阅 feature-edit store，`role="group"` 容器，check/close 两个真实按钮，busy 禁用两按钮，错误在角内 `role="alert"` 显示；无编辑/切文档自动消失 |
| `apps/desktop-ui/src/domains/mechanical/mechanical-confirmation.css` | 新建作用域样式：全部规则 `:root[data-domain="mechanical"]`，右上角 `top: 8px; right: calc(var(--navrail-w) + 150px)`（ViewCube 左缘为 +142px，留 8px 间距）；≤1200px 桌面宽度时下移到 `top: 44px` 避开居中的 Heads-up 工具栏；绿色 `--ok`/红色 `--danger`、浅灰底/细边、focus-visible、移动端隐藏、根层 pointer-events 透传 |
| `apps/desktop-ui/src/domains/mechanical/HeadsUpToolbar.tsx` | 用 Fragment 在 `.sw-headsup` 旁挂载一次 `<MechanicalConfirmationCorner />`（不改 Workspace） |
| `apps/desktop-ui/test/mechanical-property-manager.test.ts` | 提交契约断言改指向共享 action；保留真实 FEATUREEDIT/cad_command/失败不伪造/取消不写/迟到回答守卫断言；更新 i18n 键位置与文件行数清单 |
| `apps/desktop-ui/test/mechanical-confirmation-corner.test.ts` | 新增：纯门控分支、迟到回答守卫行为、共享 action 源码契约、PM 委托、确认角按钮/接线/busy/alert、i18n 键、CSS 作用域与避让、Toolbar 单点挂载、无新命令/IPC/存储、行数上限 |

未修改：Rust、CommandManager、Rollback、TaskPane、ViewCube、i18n 目录、共享
`style.css`、全局 CSS 变量、Workspace、依赖。

## 3. 主控验证

按本轮 lane 指令，**本 lane 未运行任何测试或构建命令**，以下结果均为 **NOT RUN**，
请主控在工作树安装依赖后执行：

```bash
(cd apps/desktop-ui && node --test \
  test/mechanical-confirmation-corner.test.ts \
  test/mechanical-property-manager.test.ts \
  test/mechanical-headsup.test.ts \
  test/mechanical-manager-chrome.test.ts \
  test/selection-breadcrumbs.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
```

## 4. 未验证点

- 所有运行时/真实宿主/真实输入/截图：**NOT RUN / NOT VERIFIED**；本 lane 禁止运行
  测试、构建与系统截图工具，因此没有新的软件渲染或真机证据。
- 位置避让是按既有 CSS 数值推导（ViewCube `--viewball-size: 128px`、
  `right: calc(var(--navrail-w) + 14px)`；Heads-up 居中；管理托盘在左），未做实际窗口
  像素测量；窄桌面宽度下与居中 Heads-up 工具栏的最终间距需运行确认。
- 提交失败时错误会在 PropertyManager 与确认角各显示一份（同一 store 的真实错误
  文本，不伪造），实际视觉是否过于重复需运行确认。
- 官方 `Enable Confirmation Corner` 开关、`D` 键指针移动、Enter/Esc 快捷键未实现；
  确认角不提供 System Options 假开关。
- 仅图标按钮的键盘焦点顺序、屏幕阅读器实际播报、Windows/macOS/Android/Web 运行时
  未验证。
