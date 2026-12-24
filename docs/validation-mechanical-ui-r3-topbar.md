# 机械域顶层 Chrome 对齐（R3 topbar）验证记录

日期：2026-12-25（Asia/Shanghai）。工作树：`sw26-r3-topbar`，分支 `solidworks/r3-topbar`。

## 本轮改动

- `apps/desktop-ui/src/domains/mechanical/mechanical-chrome.css`
  - 机械域内用 `.shell > .domain-menubar { order: -2 }`、`.shell > .titlebar { order: -1 }`
    把 Menu Bar 排到 Quick Access/TitleBar 行上方；`.shell` 仍是共享的 flex column，其它域不受影响。
  - 机械域菜单行 35px（`--mech-menubar-h`）、TitleBar/Quick Access 行 31px（`--mech-qat-h`），
    两行使用 `#f7f7f7` 浅灰底与 `#c0c0c0` 细边线；未改 `--ribbon-h` / `--ribbon-bar-h` / `--navrail-w`。
  - 机械域隐藏 TitleBar 中与菜单栏品牌重复的 `.app-mark` 与 `.titlebar__brand`；QAT、工作区、
    InfoCenter、主题/语言与 Utilities 保留。
  - 新增机械菜单栏品牌样式 `.domain-menubar__brand`。
- `apps/desktop-ui/src/domains/ui/DomainMenuBar.tsx`
  - 机械域在同一 flex 行中先渲染应用图标 + `t('app.title')` 品牌段；其它域不显示品牌。
  - 仍只使用共享 `RibbonMenuBar` 渲染菜单，menubar role/aria、键盘模型与下拉定位未改。
- `apps/desktop-ui/src/components/TitleBar.tsx`
  - 机械域（`useRenderedDomain`）在 QAT 的 SAVE 与 UNDO 之间追加真实 `PLOT`（图标 `printer`、
    `file.plot`、`shell.runCommand('PLOT')`，仍由 `shell.canCommand` / `canPlot` 准入）。
  - 其它域 QAT 条目不变；viewer 模式仍只保留 `OPEN`。
- 测试
  - 新增 `apps/desktop-ui/test/mechanical-topbar.test.ts`。
  - 更新 `apps/desktop-ui/test/mechanical-chrome-style.test.ts`：选择器随 `.shell >` 作用域更新，
    隐藏规则列表加入两处机械域品牌去重，`order` 禁止范围收窄到 CommandManager 带（顶层两行的
    机械域 order 由新套件断言）。

## 已运行

- **NOT RUN**：本 lane 按任务约束未运行任何测试/构建（包括 npm/cargo），未用系统截图工具；
  参考图仅用仓库内官方参考包直接查看。
- 已人工核对源码 diff 与行数；新套件与 CSS 均在 1000 行上限内。

## 主控最小验证命令（待主控执行）

```bash
cd apps/desktop-ui
node --test test/mechanical-topbar.test.ts test/mechanical-chrome-style.test.ts \
  test/qat-customize.test.ts test/titlebar-workspace.test.ts test/ribbon-menubar.test.ts \
  test/file-commands.test.ts test/infocenter.test.ts test/theme.test.ts \
  test/autocad-ui-layout.test.ts test/concept-chrome-parity.test.ts test/mechanical-domain.test.ts
npx tsc --noEmit
```

## 未验证项

- 视觉几何（菜单行 35px、工具行 31px、品牌/菜单对齐、浅灰 surfacing）仅有参考图像素依据与
  CSS 声明，**未做浏览器/宿主渲染或截图验证**；真实 GPU/真机/像素结论 NOT VERIFIED。
- 移动端与 clean-screen 布局未运行验证；结构上机械域 order 只作用于 `.shell > .titlebar` 与
  `.shell > .domain-menubar`，这两行在移动端/clean-screen 不渲染。
- 跨域（cad2d/BIM/concept）运行时 QAT/菜单外观未运行验证；由源码条件与 CSS 作用域保证不变。
