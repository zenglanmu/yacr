# 机械设计域活动工具 PropertyManager 标题栏按钮（第 9 轮，2026-12-25）

本轮为机械域活动工具 PropertyManager 的标题栏增加确认/取消按钮，与参考软件的
PropertyManager 标题栏一致：工具名在左，绿色 check 与红色 X 在右。

## 1. 改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/MechanicalToolPropertyManager.tsx` | 标题右侧新增两个真实按钮：确认用 `Icon name="check"`、title/aria 为 `tool.prompt.confirm`，onClick `shell.submitCommand('CONFIRM')`；取消用 `Icon name="close"`、title/aria 为 `tool.prompt.cancel`，onClick `shell.submitCommand('CANCEL')`。复用 Confirmation Corner 工具模式的同一命令 funnel（与 Enter/Esc 等价），不新增命令、不写 feature-edit store/action、不写 storage/IPC/文档，也不本地清除工具或 PropertyManager 状态；面板何时关闭仍由宿主下一次 `cad_status.tool` 决定。无工具/无工具名时早退不渲染。 |
| `apps/desktop-ui/src/domains/mechanical/mechanical-tool-property.css` | 仅机械域作用域：header 增加 `gap: 6px`，title 保持 `flex: 1 1 auto; min-width: 0`，新增 `__actions`（右对齐、不收缩）与 `__action`（24×24、透明底、无边框）；`__confirm` 用 `--ok`、`__cancel` 用 `--danger`，hover 用 `--hover`，`focus-visible` 用 `--focus`，`:disabled` 保留 0.45 透明度。不改共享 `style.css`，无品牌、外部资源、开发词或媒体查询。 |
| `apps/desktop-ui/test/mechanical-tool-property-manager.test.ts` | 新增断言覆盖：两个按钮位于 header、图标/title/aria、onClick 只提交既有 `CONFIRM`/`CANCEL`、不引用 feature-edit store/action、不使用本地状态、按钮始终可点、无新命令/IPC/存储、无工具早退在 header 之前；CSS 的 header/actions/action/confirm/cancel/focus/disabled/hover 作用域与令牌；保留原有工具名/步骤/参数/过渡/行数断言。 |

README/设计约束：不修改 Rust、Task Pane、FeatureManager Tree、Ribbon、Confirmation Corner、
Pointer 或 Copy；不修改共享样式。

## 2. 验证状态

本轮实现子智能体按分工**未运行**任何测试或构建命令，也**未使用**系统截图工具：

```text
cd apps/desktop-ui && node --test test/mechanical-tool-property-manager.test.ts   NOT RUN (本轮未运行)
cd apps/desktop-ui && npm test                                                   NOT RUN (本轮未运行)
cd apps/desktop-ui && npm run build                                              NOT RUN (本轮未运行)
python3 scripts/check-file-size.py                                               NOT RUN (本轮未运行)
python3 scripts/check-i18n.py                                                    NOT RUN (本轮未运行)
```

主控可执行的最小验证命令：

```bash
(cd apps/desktop-ui && node --test test/mechanical-tool-property-manager.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-file-size.py
```

## 3. 未验证点

- 组件/样式/测试的实际运行结果：**NOT RUN**（由主控执行）；tsc 与浏览器构建同样未运行。
- 真实宿主中点击这两个按钮的 `cad_command` 往返、以及宿主下一次 `cad_status.tool`
  关闭面板的时序：**NOT VERIFIED**（源码/契约测试覆盖）。
- 视觉/像素与窄托盘下的实际排版：**NOT VERIFIED**（未截图；头部 `min-width: 0` 与
  `flex: 0 0 auto` actions 的溢出边界仅由样式断言约束）。
- Windows/macOS/Android/Web 运行时：**NOT VERIFIED**。
- 本轮仅新增 UI 按钮与测试/样式，没有新增 i18n 键、命令、IPC 或存储通道。
