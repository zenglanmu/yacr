# 机械设计域 UI 复刻第 7 轮：CommandManager 大按钮带文字切换（2026-12-25）

本轮目标：按 `docs/solidworks-2026-ui-reference.md` §3（`c_commandmanager.htm`）与官方
“右键 CommandManager 勾选/清除 `Use Large Buttons with Text`” 的行为，在机械域 CommandManager
页签右键菜单中增加真实的会话级显示切换：默认大按钮带文字，清除后切换为紧凑图标模式。

**证据边界**：本轮按主控安排只做前端实现与契约测试，**未运行**任何测试、构建或截图命令；
测试结果由主控统一执行后补记。真实 OS 渲染、字体度量、缩放/DPI、其它平台运行时
**NOT VERIFIED**。

## 1. 改动

- `apps/desktop-ui/src/domains/ui/DomainRibbonBand.tsx`
  - 新增会话状态 `largeButtonsWithText`（默认 `true`）。为 `false` 时根元素在 below 布局下增加
    稳定 class `domain-ribbon--compact-buttons`；above 布局（BIM/草稿等）的菜单与 class 不变。
  - 右键页签的共享 `ContextMenu` 改为两个 section：原 `ribbon-tab-visibility`（全部真实页签
    勾选）+ 新 `ribbon-button-display`（一个 checkable toggle，稳定 id
    `ribbon-large-buttons`，`key: ribbon.use_large_buttons_text`，`command: null`，
    `enabled: true`，`checked: largeButtonsWithText`）。
  - `onRun` 命中 toggle id 时翻转 boolean 并关闭菜单；其它 id 继续走既有可见性切换。
  - 保留右键不改变 active tab、可见性勾选、active 回落与 Ctrl+PageUp/PageDown 切页行为；未写入
    storage/IPC/文档，也未新增命令。
- `apps/desktop-ui/src/domains/ui/ribbon-tab-visibility.ts`
  - 新增稳定 id/key 常量与纯函数 `ribbonLargeButtonsItem(largeButtonsWithText)`，把第二 section
    的 toggle 行建模为与可见性行同构的数据（`command: null`），便于 Node 契约测试直接断言。
- `apps/desktop-ui/src/domains/mechanical/mechanical-chrome.css`
  - 在 `:root[data-domain="mechanical"] .domain-ribbon--tabs-below.domain-ribbon--compact-buttons`
    作用域内：隐藏 large button 的 `.ribbon-button__label`（仅文本），按钮收窄为
    `min-width: 36px / max-width: 44px / padding: 3px 4px / gap: 0`，图标缩到 24px；
    图标、点击区域、hover/focus/disabled 状态、title 与共享渲染器给出的 `aria-label` 均保留。
  - small button 不隐藏既有标签，只把 padding 收紧到 `0 3px`、最大宽度收到 120px。
  - 未修改面板/页签高度，未改共享 `--ribbon-*` / `--navrail-w` token；规则全部在机械域作用域内。
- `crates/cad-ui-core/i18n/{zh-CN,en}.json`
  - 仅新增 `ribbon.use_large_buttons_text`：zh-CN `使用大按钮带文字`，en
    `Use Large Buttons with Text`。
- `apps/desktop-ui/test/mechanical-cm-buttons.test.ts`（新增）
  - 默认大按钮带文字、紧凑 class 仅在 below + 紧凑模式出现；第二 section 的位置与 toggle 行的
    id/key/command/enabled/checked；切换翻转状态并关闭菜单、关闭不重置、重新打开反映当前状态；
    可见性切换仍保留；仅 below；CSS 隐藏 large label/紧凑尺寸/small 标签保留/作用域/不改高度与
    共享 token/无品牌外部资源；无新命令/IPC/storage；双目录 i18n 键；相关文件 ≤1000 行。
- `apps/desktop-ui/test/domain-ribbon-tab-visibility.test.ts`
  - 更新菜单契约断言：section 数量内容（可见性 section 在前，`ribbon-button-display` 在后）；
    key 引用集合加入 `ribbon.use_large_buttons_text` 并在双目录校验；
    可见性/快捷键断言未放宽。
- `apps/desktop-ui/test/mechanical-chrome-style.test.ts`
  - `display: none` 精确清单加入紧凑模式的 large label 选择器（其余隐藏项不变）。

未改 Rust、PM/ToolPM/Rollback/Corner/TaskPane/Tree，未 push。

## 2. 主控最小验证命令

```bash
(cd apps/desktop-ui && node --test \
  test/mechanical-cm-buttons.test.ts \
  test/domain-ribbon-tab-visibility.test.ts \
  test/domain-ribbon-keys.test.ts \
  test/mechanical-chrome-style.test.ts \
  test/mechanical-tab-strip.test.ts \
  test/mechanical-topbar.test.ts \
  test/mechanical-headsup.test.ts)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

本轮执行状态：**NOT RUN**（未运行任何测试、构建或截图命令）。

## 3. 未验证点

- 未运行上述 Node 测试、TypeScript 检查、构建或应用；测试结论以主控执行结果为准。
- 未做真实界面截图/DOM 验证：紧凑模式的实际视觉间距、图标与标签的观感、触摸/缩放下的可读性
  **NOT VERIFIED**。
- 未验证 `aria-label`/`title` 在 compact（label 被 CSS 隐藏）时由共享渲染器提供的实际可访问名称
  （本轮只确认未改动共享渲染器与 CSS 不涉及 `aria-label`）。
- 未验证其它域/above 布局在真实运行中的菜单与类完全无变化（仅源码契约断言：菜单仍只在
  `below && tabMenu` 渲染，compact class 由 `below &&` 门控，CSS 选择器要求机械域 below 作用域）。
- 未验证会话状态在组件卸载/重挂载或切换文档后是否保留（按设计仅为组件内 session state）。
