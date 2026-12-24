# 机械设计域 UI 复刻第 3 轮：CommandManager 页签右键显示/隐藏（2026-12-25）

本轮目标：按 SolidWorks 2026 CommandManager 官方手册（`c_commandmanager.htm`，
见 [`docs/solidworks-2026-ui-reference.md`](solidworks-2026-ui-reference.md) §3）实现
“右键单击 CommandManager 页签 → Tabs → 勾选/清除页签”的会话级显示/隐藏。

**证据边界**：本轮是纯前端契约改动；按主控安排**未运行**任何测试、构建或截图命令，
测试结果由主控统一执行后补记。真实 OS 鼠标/触控右键、真实键盘与焦点、真实 GPU 与其它
平台运行时 **NOT VERIFIED**。

## 1. 改动

- 新增纯模块 `apps/desktop-ui/src/domains/ui/ribbon-tab-visibility.ts`：
  - `visibleRibbonTabs(tabs, hiddenIds)`：按注册顺序返回可见页签，未知隐藏 id 忽略。
  - `toggleRibbonTabVisibility(tabs, hiddenIds, id)`：返回新的 `Set`，不修改输入；
    隐藏最后一个可见页签返回 `null`；未知 id 返回当前集合的副本（显式 no-op）。
  - `ribbonTabVisibilityItems(tabs, hiddenIds)`：为每个真实页签生成
    `visibility:<tab.id>` 行（`key` 用 `tab.labelKey`、`command: null`、`checked` 为可见性）；
    最后一个可见页签的清除行禁用并复用已有 `ribbon.pending.unavailable` 提示；隐藏行保持
    启用，使所有原有命令都能通过右键菜单重新显示。
- `apps/desktop-ui/src/domains/ui/DomainRibbonBand.tsx`：
  - `tabsPosition === 'below'`（仅 mechanical）时，每个页签的 `onContextMenu` 阻止原生菜单、
    关闭 variant popover、以视口 `clientX/clientY` 打开 `tabMenu`；不改变 active tab。
    其它域（`above`）不处理右键。
  - `hiddenIds` 与 `tabMenu` 为 chrome-local 状态（默认空、不持久化）；使用共享
    `ContextMenu` 渲染单一 flat menu，section 包含所有真实 tabs。
  - `onRun` 调 toggle，结果非 `null` 才更新 `hiddenIds`，随后关闭菜单；`onDismiss` 关闭。
  - tablist 只渲染可见页签；隐藏 active 时派生/effect 回落到第一个可见页签；全隐藏时回退到
    真实 tab 集而不渲染空白 band（toggle 本身已阻止隐藏最后一个）。
  - Ctrl+Page Up/Page Down 的循环输入改为 `visibleTabs`；`tabMenu` 打开时全局切页守卫
    直接返回。`ribbonTabCycleKey` 与命令 dispatch 路径未改。
- 新增 `apps/desktop-ui/test/domain-ribbon-tab-visibility.test.ts`：覆盖纯 helper
  （顺序、未知隐藏 id、隐藏当前、至少保留一个、输入不变、未知 id 副本）与 band 源码契约
  （below-only 右键、共享 `ContextMenu`、所有 tabs 出现在菜单、onRun 更新 `hiddenIds`、
  active 回落、visible-only 循环、`tabMenu` 守卫、无新命令/IPC/存储、仅已有 i18n key）。
- 更新 `apps/desktop-ui/test/domain-ribbon-keys.test.ts` 的依赖数组、`preventDefault`
  计数（右键处理新增一处）与 visible-tab 当前页签表达式断言；未放宽。
- `docs/application-domains.md` 的 mechanical 行补一句页签右键显示/隐藏说明。
- 未改 CSS、i18n 目录、Rust、其它 lane 文件。

## 2. 主控最小验证命令

```bash
(cd apps/desktop-ui && node --test test/domain-ribbon-tab-visibility.test.ts test/domain-ribbon-keys.test.ts test/domain-ribbon-placement.test.ts test/mechanical-domain.test.ts)
(cd apps/desktop-ui && npm test)
```

本轮执行状态：**NOT RUN**（未在本地运行任何测试/构建/截图命令）。
