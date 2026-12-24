# 机械设计域 UI 复刻第 4 轮：CommandManager 页签条像素细化（2026-12-25）

本轮目标：按 `docs/reference/solidworks-2026/commandmanager-features-sketch-tabs.png`
与 `docs/solidworks-2026-ui-reference.md` §2.1–2.2，对机械域 CommandManager 页签条做最后的
样式细化：纯文字页签、23px 页签带、保留既有颜色与活动页连通关系。仅改 CSS 与测试，不改任何
命令/页签行为、TSX、i18n 或 Rust。

**证据边界**：本轮为主控安排下的纯样式/契约改动；**未运行**任何测试、构建或截图命令，
测试结果由主控统一执行后补记。真实 OS 渲染、字体度量、缩放/DPI 与其它平台运行时
**NOT VERIFIED**。

## 1. 改动

- `apps/desktop-ui/src/domains/mechanical/mechanical-chrome.css`（机械域 `.domain-ribbon--tabs-below`
  作用域内）：
  - 页签 `.ribbon-tab > .icon { display: none; }`：隐藏共享 `ribbon-tab` 渲染的图标，使页签成为
    纯文字；只作用于页签直属图标，不隐藏菜单栏、工具按钮、Heads-up 或其它图标。文字标签仍由
    共享 `DomainRibbonBand.tsx` 渲染。
  - `.ribbon__tabs` 设置 `height: 23px`（border-box，含上下 1px 分隔线），与官方页签带一致；
    不修改共享 `--ribbon-h` / `--ribbon-bar-h` / `--navrail-w`。
  - 页签 padding 调整为 `0 12px`、`font-size` 调整为 `11.5px`，贴合 23px 高度与参考列宽。
  - 未选页签 `#d4d4d4`、活动页 `#f7f7f7` 与面板带连通、分隔线 `#838383`、hover/active/focus、
    `.is-active::after { top: -1px; height: 1px; }` 上边线覆盖均保留；带高与面板带高度未改。
  - 更新顶部说明注释（不再写“页签条继承共享高度”）。
- `apps/desktop-ui/test/mechanical-chrome-style.test.ts`：
  - 将“strip row keeps the shared height”断言替换为 `height: 23px` 断言。
  - `display: none` 精确清单加入 `:root[data-domain="mechanical"] .domain-ribbon--tabs-below .ribbon-tab > .icon`（其余隐藏项不变，未放宽）。
- 新增 `apps/desktop-ui/test/mechanical-tab-strip.test.ts`：
  - 图标仅在该机械域 below 作用域隐藏且只有页签图标被隐藏；标签仍由共享 TSX 渲染、点击行为未改。
  - strip 显式 23px，共享 ribbon/navrail token 未声明或覆盖，band 根仍未设高度。
  - 页签/条带背景色、分隔线、hover/active/focus、活动页 `is-active` 与 `::after` 向上缝合保留。
  - 无品牌名/外部资源/命令/IPC/脚本钩子；所有规则以 `:root[data-domain="mechanical"]` 开头，
    页签规则均位于 below scope。
  - CSS 与本测试文件行数 ≤1000。

未改 `DomainRibbonBand.tsx`、机械 ribbon 定义、i18n、Rust 或其它 lane 文件。

## 2. 主控最小验证命令

```bash
(cd apps/desktop-ui && node --test test/mechanical-chrome-style.test.ts test/mechanical-tab-strip.test.ts test/mechanical-domain.test.ts)
(cd apps/desktop-ui && npm test)
```

本轮执行状态：**NOT RUN**（未运行任何测试、构建或截图命令）。
