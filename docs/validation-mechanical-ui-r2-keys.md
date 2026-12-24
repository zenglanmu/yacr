# 机械设计域 UI 复刻第 2 轮：CommandManager 页签快捷键（2026-12-25）

本轮目标：把 SolidWorks 2026 官方 CommandManager 的页签快捷键落到机械域：

> `Use Ctrl+Page Up and Ctrl+Page Down to scroll through the CommandManager tabs.`
> （`c_commandmanager.htm`，见 [`docs/solidworks-2026-ui-reference.md`](solidworks-2026-ui-reference.md) §3）

**证据边界**：本轮是纯前端契约改动；按主控安排**未运行**任何测试或构建命令，测试结果由主控统一
执行后补记。真实 OS 键盘/焦点/IME、真实 GPU 与其它平台运行时 **NOT VERIFIED**。

## 1. 改动

- 新增纯模块 `apps/desktop-ui/src/domains/ui/ribbon-tab-cycle.ts`：
  - `ribbonTabCycleKey(event)`：仅 `ctrlKey` 且不带 `altKey`/`metaKey`/`shiftKey` 的
    `PageDown` → `'next'`、`PageUp` → `'prev'`；其它键与修饰组合返回 `null`。
  - `nextRibbonTabId(tabs, activeId, direction)`：在传入的真实 tabs 顺序上循环
    （首尾回绕），未知 active 从首项起步，空列表返回空串，单页签原地；不修改输入。
- `DomainRibbonBand.tsx` 在 `tabsPosition === 'below'` 时注册 `window` 的 `keydown` 监听
  （只有 mechanical 传 `below`；BIM/其它 band 为 `above`，不注册）：
  - 忽略 `event.defaultPrevented`、`shell.popupOpen`、`isTextEntryTarget(event.target)` 与
    `document.activeElement` 为文本输入的情况；
  - 命中 Ctrl+PageDown/PageUp 且目标 tab 真正变化时：`preventDefault()`、
    `setOpenMenu(null)`、`setActiveId(nextId)`；
  - effect 依赖 `[below, tabs, activeId, shell.popupOpen]`，清理时移除监听，无 stale closure；
  - 未改鼠标点击、role/aria、active 回落、contextual tab、overflow 逻辑；无新命令/IPC/存储。
- 新增 `apps/desktop-ui/test/domain-ribbon-keys.test.ts`：真实 mechanical tabs 的顺序循环与
  回绕、未知 active、空/单页签、键位解析（拒绝 alt/meta/shift/无 ctrl/其它键），以及 band
  源码契约（below-only 监听、文本输入/弹窗/已处理事件守卫、仅实际变化才 `preventDefault`、
  `setOpenMenu(null)` + `setActiveId`、清理、依赖、无 IPC/存储、above 不挂监听）。
- `apps/desktop-ui/test/domain-ribbon-placement.test.ts` 与
  `apps/desktop-ui/test/mechanical-domain.test.ts` 的既有 ribbon 断言保持原样，未放宽。
- `docs/application-domains.md` 的 mechanical 行补一句快捷键说明。

## 2. 主控最小验证命令

```bash
(cd apps/desktop-ui && node --test test/domain-ribbon-keys.test.ts test/domain-ribbon-placement.test.ts test/mechanical-domain.test.ts)
(cd apps/desktop-ui && npm test)
```

本轮执行状态：**NOT RUN**（未在本地运行任何测试/构建命令）。
