# 机械设计域 UI 复刻第 32 轮：Task Pane 抽屉宽度调整（2026-12-25）

本轮按官方 Task Pane“可拖动未停靠边调整大小”的语义，为机械 Task Pane 的右侧抽屉
增加真实宽度调整：图标栏（rail）与抽屉之间新增真实 ARIA separator，指针拖动与
ArrowLeft/ArrowRight/Home/End 键盘都可改宽，宽度写回既有 localStorage 偏好并在
重启后恢复。默认 350px、rail 26px、顶部 52px 内缩、折叠、默认页签、拖动排序、
自定义菜单、抽屉内容与 View 菜单开关全部保持。

**宽度模型（`taskpane-resize.ts`，纯算术）**：

- 默认 `350`、最小 `240`、最大 `620`、键盘步进 `16`
- `clampTaskPaneWidth`：四舍五入到整像素并夹在 `[240, 620]`；非有限值回退 350
- `resizeTaskPaneWidth(startWidth, startX, currentX)`：抽屉固定在右侧，分隔条在抽屉
  左缘，因此 `delta = startX - currentX`（向左拖为正值、增宽）；起点宽度先 clamp，
  坐标非有限保持起点宽度，起点宽度非有限回退 350
- `stepTaskPaneWidth(width, delta)`：键盘步进/jump 使用，夹在范围内；非有限 delta
  保持当前宽度，非有限宽度回退 350

**持久化（`taskpane-width-store.ts`）**：

- 唯一 key：`yacr.mechanical.taskPaneWidth`，v1 形状
  `{"version":1,"width":<number>}`，字段顺序 `version`、`width`
- 模块加载时 `hydrateTaskPaneWidth()` 安全读取；缺失/被阻止 storage、坏 JSON、版本
  不符、形状不符、非数字、非有限宽度全部回退 350；范围内有限数字保留并 clamp
- `setTaskPaneWidth(width)` 先 clamp；与当前相同（含四舍五入后相同）返回 `false`
  且不写 storage；真实变化写 v1 payload 并发布冻结快照
- `resetTaskPaneWidthState()` 删除 key 并恢复 350（测试/reset 入口，UI 不调用）
- 所有 storage 读写（含读取 `localStorage` 属性本身）在 `try/catch` 内；不触碰
  `sessionStorage`、`indexedDB`、其它 key，不调用 `clear()`/`key()`
- 无新命令、shell action、IPC 或文档属性；组件自身不访问 storage

**组件（`MechanicalTaskPane.tsx`）**：

- 通过 `useSyncExternalStore(subscribeTaskPaneWidth, taskPaneWidthSnapshot, ...)`
  订阅宽度；所有新增 hook 都在既有 early-return gate 之前
- separator 只在 `!collapsed && openEntry !== null`（抽屉真实可见）时渲染，位于 rail
  之后、`<aside>` 抽屉之前；折叠或未打开内容时不渲染死手柄
- separator 属性：`role="separator"`、`aria-orientation="vertical"`、
  `aria-label={t('mechanical.taskpane.resize')}`、`aria-valuemin`/`aria-valuemax`/
  `aria-valuenow`、`tabIndex={0}`、`className="sw-taskpane__resize"`
- 指针：`onPointerDown`（仅左键，preventDefault，focus，`setPointerCapture`，记录
  `pointerId/startX/startWidth=taskPaneWidth`）、`onPointerMove`（同 pointerId 才
  `setTaskPaneWidth(resizeTaskPaneWidth(...))`）、`onPointerUp`/`onPointerCancel`
  （释放 capture）、`onLostPointerCapture` 清空本地 drag ref；无 window 级监听
- 键盘：ArrowLeft 增宽（`+STEP`）、ArrowRight 收窄（`-STEP`）、Home 跳到最小、
  End 跳到最大；仅四个已处理键 `preventDefault`
- 抽屉 `<aside>` 以内联 `style={{ flex: \`0 0 ${taskPaneWidth}px\`,
  width: \`${taskPaneWidth}px\` }}` 应用宽度；CSS 默认仍为 350px
- hidden/不可见时清空 pending resize drag ref；既有折叠/默认页签/拖动排序/Customize
  菜单/抽屉内容/View 开关断言未放宽

**CSS（`mechanical-taskpane.css`）**：

- 全部规则保持 `:root[data-domain="mechanical"]` 作用域
- `.sw-taskpane__resize`：5px 行内 flex 分隔条、`cursor: col-resize`、
  `touch-action: none`、`user-select: none`、`pointer-events: auto`
- `::before` 画 1px `var(--mech-rule)` 细线；hover/focus-visible 用
  `var(--mech-hover)`/`var(--accent)`；focus-visible 有 `1px solid var(--focus)` 焦点环
- 不引入 `position: absolute/fixed` 或 `z-index`，无第二条布局；既有 rail 26px、
  drawer 350px 默认与 `max-width: calc(100vw - 60px)` 保持

**i18n**：

- 仅新增 `mechanical.taskpane.resize`：zh-CN `调整任务窗格大小`，en `Resize Task Pane`
- 双目录同步；其它 prefix 未改

## 1. 本轮改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/taskpane-resize.ts` | 新增纯宽度算术：默认/最小/最大/步进、clamp、反向拖动 delta、step、非有限回退 |
| `apps/desktop-ui/src/domains/mechanical/taskpane-width-store.ts` | 新增 v1 localStorage 偏好、hydrate/坏数据回退/重复不写/reset/无 storage 安全 |
| `apps/desktop-ui/src/domains/mechanical/MechanicalTaskPane.tsx` | 订阅宽度；抽屉左缘真实 separator；pointer capture 拖动 + Arrow/Home/End；抽屉内联宽度；无新命令/IPC/storage 访问 |
| `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane.css` | 机械域 separator 细线/光标/焦点/hover 样式；既有默认几何不变 |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | 仅新增 `mechanical.taskpane.resize` |
| `apps/desktop-ui/test/mechanical-taskpane-resize.test.ts` | 新增纯数学、store 持久化/hydrate/坏数据/reset/无 storage、组件 separator/pointer/键盘/hooks/默认 350/折叠行为/无新 IPC storage、CSS/i18n/文件大小契约 |
| `apps/desktop-ui/test/mechanical-taskpane.test.ts` | Task Pane i18n key 集加入 `mechanical.taskpane.resize` |
| `apps/desktop-ui/test/mechanical-taskpane-default.test.ts` | 同一 key 集加入 `resize`，测试标题/注释同步 |
| `apps/desktop-ui/test/mechanical-taskpane-customize.test.ts` | 同一 key 集加入 `resize` |
| `apps/desktop-ui/test/mechanical-taskpane-rail-drag.test.ts` | 同一 key 集加入 `resize` |

## 2. 主控最小验证命令（本 lane 未运行）

```text
(cd apps/desktop-ui && node --test test/mechanical-taskpane-resize.test.ts \
  test/mechanical-taskpane.test.ts \
  test/mechanical-taskpane-default.test.ts \
  test/mechanical-taskpane-customize.test.ts \
  test/mechanical-taskpane-toggle.test.ts \
  test/mechanical-taskpane-rail-drag.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 3. 证据边界

- 按本轮分工要求，本 lane **没有运行任何测试、类型检查或构建命令**，也未使用
  系统截图工具；上述命令、`tsc`、打包与真实宿主渲染均为 **NOT RUN / NOT VERIFIED**。
- 未在真实宿主中实际拖动 separator 或按 Arrow/Home/End 验证 DOM 宽度、指针捕获、
  焦点环与重新布局；目前只有纯算术/store 测试与组件/样式源码契约断言，运行时
  **NOT VERIFIED**。
- localStorage 在真实浏览器 private mode / 配额满 / 跨重启行为，以及 Windows、
  macOS、Android、Web 载体运行时：**NOT VERIFIED**。
- 未校验窄窗口下 `max-width: calc(100vw - 60px)` 与拖到 620px 的真实像素交互；
  **NOT VERIFIED**。
