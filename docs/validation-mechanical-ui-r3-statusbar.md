# 机械设计域 UI 复刻第 3 轮：中性状态栏与两个真实信息 chip（2026-12-25）

本轮目标：把机械域底部状态栏做成更接近 SolidWorks 2026 的浅灰中性状态栏，并显示两个真实
信息 chip：文档单位与已选对象数。参考官方状态栏说明页：
<https://help.solidworks.com/2026/english/SolidWorks/sldworks/r_status_bar.htm>（只读取正文，
未保存页面 HTML；本轮未生成新截图，未运行截图工具）。

**证据边界**：本轮是纯前端展示改动，按主控安排**未运行**任何测试或构建命令，测试结果由主控
统一执行后补记。真实 Linux/Windows/macOS/Android 运行时、真实 GPU 与移动端真机视觉
**NOT VERIFIED**。

## 1. 改动

- 新增 `apps/desktop-ui/src/domains/mechanical/status-facts.ts`：`namedLengthUnitLabel` 仅把
  `mm|cm|m|in|ft` 映射为 `MM|CM|M|IN|FT`；`drawing`、缺失、null、未知 token 返回 `null`，
  不猜 MMGS。
- 新增 `apps/desktop-ui/src/domains/mechanical/mechanical-status.css`：全部规则限定
  `:root[data-domain="mechanical"]`。浅灰/中性背景 `#ececec`、hairline 顶边 `#b4b4b4`、深灰
  文字；坐标/空间/握柄/视图模式/注释比例和新 chip 统一中性 chip 表面；drafting 与工具开关
  的激活态改为轻蓝 `#dbe7f1` / 边框 `#8fb2ca` / 深蓝文字 `#23455f`，关闭态保持中性灰，禁用态
  可区分。不改共享高度，不隐藏控件；紧凑布局只收紧间距和 chip 边界，两个 chip 仍可见。
- `apps/desktop-ui/src/components/StatusBar.tsx`：
  - side-effect 引入机械域状态栏样式；
  - 机械域下读取 `shell.status?.units?.lengthUnit`，仅具名 token 时渲染单位 chip；title /
    aria 复用既有 `t('options.field.drawingUnit')`；
  - 机械域下调用既有 `selectionCount(shell.status?.selection)`，仅 `> 0` 时渲染选择数
    chip；文案复用既有 `t('properties.selected_count', { count })`，带 `aria-live="polite"`
    与 title；
  - 两个 chip 位于视图模式之后、drafting group 之前的正常布局流中；其它域不渲染这两个
    chip，不新增 IPC / 存储 / 命令 / i18n key，不改共享 `style.css`、进度/错误/参数控件和
    状态栏菜单行为。
- 新增 `apps/desktop-ui/test/mechanical-status.test.ts`：覆盖具名单位 token 渲染与
  `drawing`/缺失不渲染、选择数 `> 0` 与 0/畸形值不渲染、既有 key 复用与无新 key、仅机械域
  门控、无新 IPC/存储/命令/本地状态、CSS 作用域/无品牌/无外部资源/无开发词、不改共享 26px
  高度、紧凑布局可用、行数 ≤ 1000。
- 未修改 `crates/cad-ui-core/i18n/{zh-CN,en}.json`。

## 2. 主控最小验证命令

```bash
(cd apps/desktop-ui && node --test test/mechanical-status.test.ts test/statusbar.test.ts test/statusbar-customize.test.ts test/statusbar-workspace.test.ts)
(cd apps/desktop-ui && npm test)
```

本轮执行状态：**NOT RUN**（未在本地运行任何测试/构建命令）。
