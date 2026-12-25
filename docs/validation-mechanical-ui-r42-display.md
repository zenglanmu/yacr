# 机械设计域 UI 复刻第 42 轮：DisplayManager 接入 Shadows/Fog（2026-12-25）

本轮把 concept 域既有的 Shadows/Fog 面板接入机械域左侧 DisplayManager：
同一个管理器由 2 页扩展为 4 页（`appearance / scenes / shadows / fog`），
Shadows/Fog 直接渲染既有 `DisplayBody`，不复制面板、不新增命令、IPC、存储或
i18n key，也不改 concept 的全局样式。

## 1. 改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/display-manager.ts` | `DisplayManagerTab` 增加 `'shadows' \| 'fog'`；`DISPLAY_MANAGER_TABS` 按 appearance → scenes → shadows → fog 排序，复用 `mechanical.manager.appearance` / `concept.panel.scenes` / `concept.panel.shadows` / `concept.panel.fog`；默认仍为 appearance，Home/End/左右 wrap 保持通用逻辑 |
| `apps/desktop-ui/src/domains/mechanical/MechanicalDisplayManager.tsx` | 从 `../ui/tray-display-bodies.tsx` 导入既有 `DisplayBody`；`shadows` 页渲染 `<DisplayBody part="shadows" />`，`fog` 页渲染 `<DisplayBody part="fog" />`；使用与 MaterialsBody 相同的 `.concept-tray--default > .concept-tray__body` 作用域包装，让已有 concept-display-panels 样式生效；aria/tab/tabpanel、统一 store、Scenes/Materials 页保持不变 |
| `apps/desktop-ui/src/commands/command-domains.ts` | 只把既有的 `SHADOWS`、`FOG` 加入 `MECHANICAL_COMMANDS`；concept 仍保留两者，其它命令未动；前端准入因此允许 concept + mechanical，拒绝 cad2d/bim |
| `apps/desktop-ui/src/domains/mechanical/mechanical-display.css` | 仅机械域作用域：4 页签同一行等分并省略、Shadows/Fog 包装容器采用与 appearance 相同的概念托盘几何中和、`.concept-displaypanels` 在窄托盘内不撑宽；长内容继续由外层 `.sw-tray__panel` 滚动；未改默认 350px 任务窗宽或其它组件 |
| `apps/desktop-ui/test/mechanical-display-manager.test.ts` | 4 tab 顺序/label/默认/键盘 wrap、store 接收 shadows/fog、DisplayBody 导入与两页渲染/作用域包装、SHADOWS/FOG 双域准入与拒绝、CSS 机械域作用域、无新 IPC/命令/中文硬编码、文件行数上限 |
| `apps/desktop-ui/test/command-domains.test.ts` | concept 表 overlap 集合加入 `SHADOWS`/`FOG`；双域 owner、其它域拒绝、选择器形态与真实命令准入断言 |

未改：Rust/host、HelpSimplified、Corner、plugin submodule。

## 2. 验证状态

本轮实施子智能体按调度要求**没有运行任何测试或构建命令**，也没有使用截图工具。

| 检查 | 状态 |
|---|---|
| `cd apps/desktop-ui && node --test test/mechanical-display-manager.test.ts` | NOT RUN（本轮不运行） |
| `cd apps/desktop-ui && node --test test/command-domains.test.ts` | NOT RUN（本轮不运行） |
| `cd apps/desktop-ui && node --test test/concept-display-panels.test.ts` | NOT RUN（本轮不运行） |
| `cd apps/desktop-ui && node --test test/agent-plugin.test.ts` | 预期失败：本工作树 plugin submodule 未初始化；且 `plugins/ai-agent/src/domains/command-ownership.ts` 的 `MECHANICAL_COMMANDS` 需主控同步补 `SHADOWS`、`FOG`（concept mirror 已有），否则 drift 断言失败 |
| `cd apps/desktop-ui && npm test` | NOT RUN（本轮不运行） |
| `cd apps/desktop-ui && npm run build` | NOT RUN（本轮不运行） |
| 真实宿主界面/截图 | NOT RUN（本轮不运行） |

主控最小验证命令：

```bash
cd apps/desktop-ui
node --test test/mechanical-display-manager.test.ts test/command-domains.test.ts test/concept-display-panels.test.ts
# plugin mirror 同步 SHADOWS/FOG 后：
node --test test/agent-plugin.test.ts
```

## 3. 需要主控在 main 的 plugin 子模块补的 id

`plugins/ai-agent/src/domains/command-ownership.ts` 的 `MECHANICAL_COMMANDS`
需要新增 `'SHADOWS'`、`'FOG'`（与 `apps/desktop-ui/src/commands/command-domains.ts`
的本轮机械表保持一致；concept 表已经包含两者）。本轮按约定没有修改 plugin
子模块。

## 4. 未验证点 / 证据边界

- 没有运行任何测试、类型检查、前端构建或 Rust 构建；以上契约测试的通过结论需主控执行后得出。
- 没有宿主运行/截图/DOM 证据：4 页签的实际宽度、省略与滚动、Shadows/Fog 控件在机械域内
  的实际渲染和真实命令执行（`SHADOWS ...` / `FOG ...`）均 **NOT VERIFIED**。
- 未验证 Windows/macOS/Android/Web 运行时；本轮只修改前端源码与测试。
