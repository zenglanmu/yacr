# 机械设计域 UI：Task Pane 标题栏 pin（第 35 轮）

本轮在机械域 Task Pane 抽屉标题栏的标题与关闭按钮之间增加一个真实的 pin 按钮，
与 rail 现有 pin 共用同一个 `taskpane-pin-store.ts`、同一个 `onTogglePinned` 转换
和同一个持久化键。仅当抽屉打开（`!collapsed && openEntry !== null`）时渲染；折叠或
关闭抽屉会移除按钮但不改变已选 pin 状态。没有新增命令、IPC、storage、store 或 i18n；
rail pin、自动折叠、新文档折叠、宽度、默认页签、顺序、拖拽、自定义对话框与 View 开关
均保持原样。

## 变更

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/MechanicalTaskPane.tsx` | `.sw-taskpane__drawer-head` 内标题与 `.sw-taskpane__drawer-close` 之间新增 `button.sw-taskpane__drawer-pin`：`type="button"`、`icon pin`、`aria-pressed={pinned}`、`title`/`aria-label` 复用 `mechanical.taskpane.pin`/`unpin`、`onClick={onTogglePinned}`；位于开放抽屉分支内，不改变 rail pin 的标记与位置。顶部注释补记标题栏 pin 语义。 |
| `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane.css` | 新增机械域作用域下的 `.sw-taskpane__drawer-pin` 基础/`:hover`/`[aria-pressed="true"]`/`:focus-visible` 规则：22×22 与关闭按钮同几何、同焦点环，pressed 使用既有 `--mech-pressed`；标题 `flex: 1 1 auto`/ellipsis、350px drawer、separator 与 rail pin 规则未改。 |
| `apps/desktop-ui/test/mechanical-taskpane-pin.test.ts` | 新增：开放抽屉标题栏存在 pin（标题前、关闭后）、drawer 关闭/折叠时不渲染该按钮且保持 pin 状态、aria/title/点击回调与 rail 一致；两个 pin 单一订阅/单一 toggle 回调/单一 store 导入，两个订阅者收到同一次发布；无新命令/IPC/storage/i18n；CSS 作用域、与 close 对齐、标题截断、350px、separator 与 rail pin 保持。 |
| `apps/desktop-ui/test/mechanical-taskpane.test.ts` | 在既有组件结构断言中补充：drawer pin 位于 title 与 close 之间。 |

## 验证

按本轮委派约束（不运行测试/构建命令、不使用系统截图工具），本文件记录 **NOT RUN**：
没有在本工作树执行 `node --test`、`tsc`、`npm test`、`npm run build`、Rust 构建或真实宿主/
浏览器截图；本轮结论仅来自源码与测试源码的静态核对（未运行的断言不计通过）。

主控最小测试命令：

```text
(cd apps/desktop-ui && node --test test/mechanical-taskpane-pin.test.ts test/mechanical-taskpane.test.ts)
```

完整前端回归（至少 tsc + 全部 `test/*.test.ts`）：

```text
(cd apps/desktop-ui && npm test)
```

如改动进入构建/宿主验证，再按既有流程运行 `npm run build` 及需要的宿主门禁；本轮未执行。

## 未验证点

- 未运行任何测试/构建；上述断言的实际执行结果 **NOT RUN**。
- 未做真实宿主/WebView 或浏览器渲染验证：抽屉打开时 pin 与 close 的实际像素对齐、350px
  宽度下的标题截断、键盘 Tab 焦点可见性、点击后 rail 与 drawer 两个按钮的实时视觉同步、
  separator 拖动与抽屉宽度调整后的布局，均 **NOT VERIFIED**。
- 未验证其它平台（Windows/macOS/Android/Web）运行时；不改变任何 Rust/ManagerDrag/Corner
  代码，也不声称跨载体验收。
- 未新增截图/证据文件；本轮没有软件渲染截图。
