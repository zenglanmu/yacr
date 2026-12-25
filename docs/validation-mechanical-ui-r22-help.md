# 机械设计域 UI 第 22 轮帮助中心完善（2026-12-25）

本轮仅改 `apps/desktop-ui` 的机械帮助中心与 Help 菜单，不涉及 Rust、RowProperties 或
Corner。按本轮子智能体约定，**没有运行测试或构建命令**，也没有使用系统截图工具。

## 1. 改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/help-shortcut.ts` | 新增纯函数 F1 解析：仅机械域、桌面、非 viewer、非 mobile 且未打开时 `open`；Help Center 已开时 `keep-open`（消费 WebView 默认键，不切换/不重开/不关闭）；文本输入、`shell.popupOpen`、其它模态、IME、修饰键一律 `none` |
| `apps/desktop-ui/src/domains/mechanical/MechanicalHelpCenter.tsx` | 外层组件用 `useEffect` 安装 `keydown` capture 监听（enabled 时），读取最新 shell ref；`open` 时调用 `openHelpCenter()`，`preventDefault`/`stopPropagation` 阻止 WebView 帮助；effect 清理并移除监听；类别按钮改用显示文本分组 |
| `apps/desktop-ui/src/domains/mechanical/mechanical-help.ts` | 新增 `mechanicalHelpCategoryGroups` 按本地化显示文本合并类别（`all` 独立）；`filterMechanicalHelpEntries` 改为匹配相同显示名的所有真实 category key；条目收集/去重逻辑不变 |
| `apps/desktop-ui/src/domains/mechanical/menu.ts` | Help 菜单新增 `mechanical.menu.help_search`（`infocenter.search_label`、`search`、`SHELL_ACTIONS.conceptSearch`）；顺序：搜索命令 → 帮助中心 → 关于 |
| `apps/desktop-ui/src/shell/shell-value.ts` | `conceptSearch` 分支先立即聚焦 InfoCenter，再用 `setTimeout(..., 0)` 在 `RibbonMenuBar` 的 `closeAll(true)` 把焦点还给菜单触发按钮之后重新聚焦；不新增 action/命令/IPC/存储 |
| `apps/desktop-ui/test/mechanical-help-center.test.ts` | 更新菜单/类别断言，新增 F1 纯函数全部门禁、listener 安装/清理源码断言、搜索 action 延迟聚焦、不打开帮助中心、不新增 CAD 命令/IPC/存储断言 |

## 2. 行为说明

- **F1**：机械域桌面（非 viewer、非 mobile）且帮助中心关闭时按 F1 打开帮助中心，并
  `preventDefault`/`stopPropagation` 防止 WebView 自带的帮助。帮助中心已打开时 F1 被消费但
  **保持打开**（不切换关闭、不重复打开）。文本输入/搜索框、`shell.popupOpen`、其它
  `aria-modal="true"` 模态以及 IME/带 Ctrl/Alt/Meta 的按压都不触发 F1 监听；viewer/mobile
  不安装监听。无需新增命令、IPC 或存储。
- **Help 菜单“搜索命令”**：新增真实 action 行复用已存在的 `SHELL_ACTIONS.conceptSearch`；
  主控真实宿主探针发现 `RibbonMenuBar.activateRow` 在 `runItem` 后立即 `closeAll(true)`，
  把焦点还给菜单触发按钮，导致首次聚焦失效。`shell-value.ts` 的 `conceptSearch` 分支现在
  先立即调用 `focusInfoCenterSearch()`，再用 `setTimeout(..., 0)` 在菜单关闭后的下一个任务
  再次聚焦；不会打开帮助中心，也不新增 action/命令/IPC/存储。标签键复用现有
  `infocenter.search_label`（zh“搜索命令”/en“Search commands”）。
- **类别合并**：帮助中心按钮按当前 locale 的显示文本合并；当前数据中 ribbon 的
  `mechanical.tab.view` 与 menu 的 `mechanical.menu.view` 都显示“视图/View”，对话框只显示
  一个“视图”按钮，过滤时匹配这两个真实 category key。真实条目与去重逻辑不变；原有 150 条
  全部保留，新增的真实 Help 菜单“搜索命令”行使目录为 **151** 条（无伪造条目）。

## 3. 主控最小验证命令（本轮未运行，NOT RUN）

```bash
cd apps/desktop-ui
node --test test/mechanical-help-center.test.ts
node --test test/mechanical-domain.test.ts
node --test test/domain-ribbon-placement.test.ts
npm test
```

或按工作区约定执行前端单测/构建；本轮没有运行任何测试/构建命令，因此所有测试结果均为
**NOT RUN**。

## 4. 未验证点

- 真实宿主页面内的 F1 物理键盘事件顺序、WebView 默认帮助抑制、焦点恢复与 IME 行为未运行
  （仅纯函数与源码断言）。
- Help 菜单“搜索命令”点击后 InfoCenter 搜索框的真实聚焦/选中：主控探针发现的焦点被
  `closeAll(true)` 抢回问题已在 `shell-value.ts` 加延迟重聚焦修复，但本轮按要求未运行测试/
  构建，也未自行重跑真实宿主探针，修复后的运行时行为仍 NOT VERIFIED。
- 类别“视图”合并后的真实运行时按钮数量/过滤结果未在界面中截图验证（按数据纯函数断言）。
- Windows/macOS/Android/Web 运行时、真实 GPU/像素均 NOT VERIFIED。
