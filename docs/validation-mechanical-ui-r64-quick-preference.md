# 机械设计域 UI 复刻第 64 轮：Show quick configurations 真实偏好

本轮把官方 Context Toolbar 自定义项 `Show quick configurations` 落成真实会话偏好：
在 CommandManager Customize 对话框 Toolbars 页的 Context Toolbar 分区显示该
checkbox，控制选择上下文工具栏里的真实 Quick Configurations 控件是否显示。
不新增命令、IPC、storage、React 之外的依赖、Rust/Corner 改动。

## 1. 改动的文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/context-toolbar-store.ts` | `ContextToolbarSnapshot` 新增 `showQuickConfigurations: boolean`（默认 `true`）；新增 `setShowQuickConfigurations(show)`（重复值 no-op；用 `{ ...snapshot, showQuickConfigurations }` 保留 `showOnSelection`）；`setShowOnSelection` 同样保留 `showQuickConfigurations`；`resetContextToolbar` 同时恢复两项默认（仅当两项都已是默认时 no-op）；仍为冻结的不可变快照 + 订阅，无 storage/DOM/IPC/React |
| `apps/desktop-ui/src/domains/mechanical/SelectionQuickConfigurations.tsx` | 用 `useSyncExternalStore` 订阅 `context-toolbar-store` 读取 `showQuickConfigurations`；数据 effect 在 `false` 时清空列表/active/error/menu 状态并提前返回，不调用 `invoke(PARAM_LIST_COMMAND)`，依赖改为 `[documentLabel, commandCount, showQuickConfigurations]`；所有 hooks（含 layout effect 与收起/外点监听）仍在 `if (!showQuickConfigurations) return null;` 之前无条件执行；隐藏时不渲染按钮、错误提示与菜单；默认 `true` 时读取/命令/菜单/空配置/错误/禁用行为保持不变。仍只有原有 `cad_param_list` 读取与 `-PARAMETERS CONFIG <name>` 分派，无新 IPC/命令/存储 |
| `apps/desktop-ui/src/domains/ui/CommandManagerCustomizeDialog.tsx` | Toolbars 页 Context Toolbar 分区新增真实 checkbox：`checked={contextToolbar.showQuickConfigurations}`、`onChange={event => setShowQuickConfigurations(event.target.checked)}`、文案 key `mechanical.context_toolbar.show_quick_configurations`；`toolbarsAtDefaults` 改为 `contextToolbar.showOnSelection && contextToolbar.showQuickConfigurations && shell.toolbarVisible`；Reset 仍调用 `resetContextToolbar()`（恢复两项 Context Toolbar 偏好）并在 QAT 隐藏时派发既有 `TOOLBAR` 命令；QAT / 原 Context Toolbar / Commands / Lock / 其它 Toolbars 行为保持 |
| `crates/cad-ui-core/i18n/zh-CN.json` | 新增 `mechanical.context_toolbar.show_quick_configurations` = `显示快速配置` |
| `crates/cad-ui-core/i18n/en.json` | 新增 `mechanical.context_toolbar.show_quick_configurations` = `Show quick configurations` |
| `apps/desktop-ui/test/context-toolbar-preference.test.ts` | 更新 store/默认值/shape/独立 set/reset 两项断言；新增 Quick Configurations 组件订阅与 hook 顺序契约；dialog 新 checkbox 与 `toolbarsAtDefaults` 新语义断言；catalog 精确 key 列表与文案；原无命令/IPC/storage 与 CSS/行数门禁保留 |
| `apps/desktop-ui/test/mechanical-selection-quick-configurations.test.ts` | 更新数据 effect 依赖与 `setActive` 写入计数（含隐藏清空）；新增 `showQuickConfigurations=false` 隐藏控件、跳过 host 读取、hook 顺序、默认 true 行为保留断言；catalog 新 key 列表与文案 |
| `apps/desktop-ui/test/mechanical-commandmanager-customize.test.ts` | 新增 Toolbars 新 checkbox 与 setter 导入断言；更新 `toolbarsAtDefaults` 精确新语义；Reset 覆盖第三项（仍经 `resetContextToolbar`）；标题改为三个真实设置 |
| `apps/desktop-ui/test/commandmanager-commands-tab.test.ts` | Toolbars 页标记加入新 checkbox/label/onChange；`toolbarsAtDefaults` 精确新语义；保留原页面与无 storage/IPC 断言 |
| `docs/validation-mechanical-ui-r64-quick-preference.md` | 本文件 |

未改：Rust、Corner、`SelectionContextToolbar.tsx`、`FeatureContextToolbar.tsx`、
`selection-quick-configurations.ts`、CSS、其它 i18n key、命令词表。

## 2. 行为变化

- Default：`showQuickConfigurations = true`，选择上下文工具栏仍按原样显示 Quick
  Configurations 控件并读取既有 `cad_param_list`。
- `false`：组件返回 `null`，不渲染按钮/错误/菜单，也不发起 host 读取（数据 effect
  在读取前提前返回）；选择上下文工具栏的其余七项动作、面包屑、FeatureManager 树
  与菜单不受影响。重新设为 `true` 时 effect 重新读取（依赖包含该偏好）。
- toolbarsAtDefaults 仅在 `showOnSelection`、`showQuickConfigurations` 都为 `true`
  且 QAT 可见时为 true；此时 Reset 禁用。任一不同则 Reset 可用，Reset 恢复两项
  Context Toolbar 默认并（仅 QAT 隐藏时）派发既有 `TOOLBAR`。
- 两项偏好彼此独立：切换一项保留另一项；`resetContextToolbar` 同时恢复两项；
  重复设置同一值不发布新快照；快照保持冻结。

## 3. 主控最小验证命令（本轮未运行，NOT RUN）

```bash
(cd apps/desktop-ui && node --test test/context-toolbar-preference.test.ts test/mechanical-selection-quick-configurations.test.ts test/mechanical-commandmanager-customize.test.ts test/commandmanager-commands-tab.test.ts test/selection-context-toolbar.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 4. 未验证点

- **NOT RUN**：上述 node 测试、`npm test`（tsc + 全部前端测试）、`npm run build`、
  `check-i18n.py`、`check-file-size.py` 本轮均未执行（本轮约束禁止运行测试/构建命令）。
- 未运行浏览器/宿主；真实 WebView 中勾选/取消勾选 Show quick configurations、
  控件即时隐藏/显示与重新读取、Reset 后两项恢复的运行时表现均 **NOT VERIFIED**。
  Node 测试直接导入 store 验证语义，React 接线由源码契约覆盖（Node 测试无 JSX
  loader）。
- 隐藏时 effect 清空本地状态与重新显示时重新读取的时序只由 React 源码契约与
  effect 依赖覆盖，未做真实组件挂载/卸载运行验证。
- 跨载体（Windows/macOS/Android/Web）仅由共享 TS 前端改动覆盖，运行时行为
  **NOT VERIFIED**。
