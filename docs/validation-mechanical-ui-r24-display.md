# 机械设计域 UI 复刻第 24 轮：DisplayManager（2026-12-25）

本轮把机械设计域左侧管理器里的“外观”页签升级为 `DisplayManager`（显示管理器），
内容复用已真实存在的两个面板：外观（`MaterialsBody`）与场景（`ScenesBody`）。

## 1. 本轮改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/tray.ts` | `mechanical.appearance`（`kind: 'materials'`）替换为 `mechanical.display`（`titleKey: 'mechanical.manager.display'`，`kind: 'mechanicalDisplay'`）；其它托盘行与顺序不变 |
| `apps/desktop-ui/src/domains/ui/DomainTray.tsx` | 第四项 manager entry 改为 `{ id: 'mechanical.display', labelKey: 'mechanical.manager.display', icon: 'palette' }`；其余 entries/overflow/active fallback 不变 |
| `apps/desktop-ui/src/domains/ui/slots.ts` | `TrayPanelKind` 增加 `'mechanicalDisplay'` |
| `apps/desktop-ui/src/domains/ui/tray-body.tsx` | 新增 `case 'mechanicalDisplay': return <MechanicalDisplayManager />;` |
| `apps/desktop-ui/src/domains/ui/registry.ts` | `validTrayPanel` 的运行时 kinds allowlist 同步加入 `'mechanicalDisplay'`（否则注册整张机械托盘会因 `domain.ui: mechanical.tray` 失败；未知 kind 仍被拒绝） |
| `apps/desktop-ui/src/domains/mechanical/display-manager.ts` | 新纯模型：两个页签（外观、场景）、默认页（外观）与 Left/Right/Home/End 页签键盘切换 |
| `apps/desktop-ui/src/domains/mechanical/MechanicalDisplayManager.tsx` | 新管理器：`role=tablist/tab/tabpanel`、`aria-selected`、`aria-controls`、`aria-labelledby`；默认渲染 `<MaterialsBody />`，切到场景渲染 `<ScenesBody />`；不复制命令/读取逻辑，无新命令、IPC、storage 或文档写入 |
| `apps/desktop-ui/src/domains/mechanical/mechanical-display.css` | 机械域作用域（`:root[data-domain="mechanical"]`）的 DisplayManager 页签与容器样式；复用 Materials/Scenes 既有样式，适配窄托盘/换行/焦点可见 |
| `apps/desktop-ui/src/commands/command-domains.ts` | `MECHANICAL_COMMANDS` 增加 `SCENE`（与 concept 重叠，类似 `DATUMPLANE`/`REPLACECOMPONENT`）；concept 仍保留 `SCENE` 资格 |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | 新增 `mechanical.manager.display`：`显示管理器` / `DisplayManager`；页签复用 `mechanical.manager.appearance` 与 `concept.panel.scenes` |
| `apps/desktop-ui/test/fixtures/mechanical-2024.json` | 机械托盘 id 列表同步为 `mechanical.display` |
| `apps/desktop-ui/test/mechanical-display-manager.test.ts`（新） | 页签模型/默认页/键盘；托盘 id/label/kind 替换；slot/manager entry/dispatcher；UI registry 接受 `mechanicalDisplay` 且仍拒绝未知 kind；两页复用 MaterialsBody/ScenesBody；aria；无新 IPC/命令/storage；`SCENE` 机械域准入；Task Pane appearance 入口不变；i18n；CSS 作用域；≤1000 行 |
| `apps/desktop-ui/test/mechanical-domain.test.ts` | 托盘断言补充 `mechanical.display` 的 titleKey/kind，确认旧 appearance/materials 行移除 |
| `apps/desktop-ui/test/mechanical-manager-chrome.test.ts` | PRIMARY 的 `mechanical.appearance` 更新为 `mechanical.display`，增加 label/icon/旧 id 移除断言 |
| `apps/desktop-ui/test/mechanical-tree-filter.test.ts` | 管理器页签存在性列表同步到 `mechanical.display` |
| `apps/desktop-ui/test/mechanical-tool-property-manager.test.ts` | 手动管理器样例 id 同步到 `mechanical.display` |
| `apps/desktop-ui/test/command-domains.test.ts` | 增加 `SCENE` 为 concept+mechanical 重叠的断言，并更新 concept overlap 集合 |

**不变**：Task Pane 的 appearance 入口（`TaskPaneContentId`/`MECHANICAL_TASKPANE_ENTRIES`）
及其 `MaterialsBody` 内容与抽屉行为未改；Rust、HelpHints、Corner 未改。

## 2. 证据边界（本地实现代理未运行测试/构建）

按本轮分工要求，实现子智能体**没有运行任何测试或构建命令**，也没有使用系统截图工具。
因此本文件的结论仅为源码/契约层实现说明；运行时、真实宿主 DOM、视觉与交互证据均为
**NOT RUN / NOT VERIFIED**。

主控最小验证命令：

```bash
cd apps/desktop-ui
node --test test/mechanical-display-manager.test.ts test/mechanical-domain.test.ts \
  test/mechanical-manager-chrome.test.ts test/command-domains.test.ts \
  test/mechanical-taskpane.test.ts test/mechanical-tree-filter.test.ts \
  test/mechanical-tool-property-manager.test.ts
npm test
cd ../..
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-architecture.py
```

未验证点：
- 未运行 `tsc --noEmit` / `npm test` / `npm run build`，TypeScript 类型与打包结果 **NOT RUN**。
- 未在真实宿主中渲染 DisplayManager，页签 DOM、焦点环、键盘 Home/End/方向键、窄托盘布局与
  滚动 **NOT VERIFIED**（仅源码/纯模型契约测试）。
- `MaterialsBody`/`ScenesBody` 复用后的视觉布局（包括 MaterialsBody 通过
  `.concept-tray--default .concept-tray__body` 祖先复用既有样式）**NOT VERIFIED**。
- `SCENE` 在机械域的真实命令执行/宿主效果 **NOT VERIFIED**（仅域准入表与既有命令路径）。
- Windows/macOS/Android/Web 运行时 **NOT VERIFIED**。
