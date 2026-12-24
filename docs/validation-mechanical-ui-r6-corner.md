# 机械设计域 UI 复刻第 6 轮：Confirmation Corner 扩展到活动工具（2026-12-25）

第 5 轮的 Confirmation Corner 只服务于活动特征编辑。本轮扩展为同一对绿色确认 /
红色取消按钮也能服务机械域宿主的活动工具：有该文档的特征编辑时保持第 5 轮行为
（feature 优先），没有特征编辑但 `cad_status.tool` 有合法字符串 `key` 时显示，
否则不渲染。按钮不新增命令或 IPC，只复用既有的 Enter/Esc 命令漏斗。

## 1. 实现

| 文件 | 变更 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/confirmation-corner.ts` | 门控扩展为纯 pattern：`confirmationCornerPattern` 返回 `none` / `feature` / `tool`；feature 编辑（当前文档）优先于活动 tool；工具要求 `tool.key` 为非空字符串，缺失/非法不显示；原有 `confirmationCornerActive` 保留为 `pattern !== 'none'`；不访问 DOM/IPC |
| `apps/desktop-ui/src/domains/mechanical/MechanicalConfirmationCorner.tsx` | 读取 `shell.status?.tool` 计算 pattern；feature 模式保持原共享 `submitFeatureEdit`/`cancelFeatureEdit`、busy/disabled、错误行与 `mechanical.tree.edit_apply`/`tool.cancel` 文案；tool 模式同一容器/图标，点击调用 `shell.submitCommand('CONFIRM')` / `shell.submitCommand('CANCEL')`，使用 `tool.prompt.confirm`/`tool.prompt.cancel` 文案，不显示错误行、不读写 feature store、不自造确认状态；工具结束时由宿主 `cad_status.tool` 变化让角消失 |
| `apps/desktop-ui/src/domains/mechanical/mechanical-confirmation.css` | 仅更新顶部注释说明也服务活动工具；位置、字号、作用域与挂载不变 |
| `apps/desktop-ui/test/mechanical-confirmation-corner.test.ts` | 扩展纯 pattern 测试（none/tool/feature、feature 优先、非法 tool key、各门控）；组件源码断言 tool 模式只调用 `shell.submitCommand('CONFIRM')`/`('CANCEL')`、不调用 feature action、不显示错误行、无新 IPC/命令/存储、无本地清 edit；更新 i18n 键清单，保留 CSS 位置/字号/作用域与单点挂载断言 |

未修改：Rust、PropertyManager/ToolPM、Rollback、TaskPane、i18n 目录、共享样式、
Workspace、`feature-edit-actions.ts` 语义。

## 2. 主控最小验证

按本轮 lane 指令，**本 lane 未运行任何测试或构建命令**；以下结果均为 **NOT RUN**，
请主控在工作树安装依赖后执行：

```bash
(cd apps/desktop-ui && node --test \
  test/mechanical-confirmation-corner.test.ts \
  test/mechanical-property-manager.test.ts \
  test/mechanical-headsup.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
```

## 3. 未验证点

- 所有运行时/真实宿主/真实输入/截图：**NOT RUN / NOT VERIFIED**；本 lane 禁止运行
  测试、构建与系统截图工具。
- tool 模式下 `CONFIRM`/`CANCEL` 是否使宿主以预期时序清除 `cad_status.tool`、
  角在真实轮询下何时消失，仅有既有 Enter/Esc 漏斗契约依据，未做运行验证。
- 工具确认被宿主拒绝时错误如何呈现由现有命令漏斗/日志负责，确认角不新增错误行；
  实际行为未运行验证。
- 按键与鼠标焦点、屏幕阅读器播报、Windows/macOS/Android/Web 运行时未验证。
