# 机械设计域 UI 第 24 轮帮助中心提示（2026-12-25）

本轮仅改机械 Help Center 的领域辅助、对话框、样式与契约测试，不涉及 Rust、
DisplayManager、ConfigManager 或 Corner。按并行子智能体约定，**没有运行任何测试或构建
命令**，没有使用系统截图工具，也没有 push。

## 1. 改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/mechanical-help.ts` | `MechanicalHelpEntryBase` 新增 `hintKey: string | null`；在首次去重命中时从真实 `RibbonItem.hintKey` 取值，`undefined`/`null`/空串记 `null`，不新增、不拼接、不从后续同 token 行补提示；去重规则、151 条、类别与 search 均不变 |
| `apps/desktop-ui/src/domains/mechanical/MechanicalHelpCenter.tsx` | 行内新增标签/提示的纵向容器；仅当 `entry.hintKey !== null` 时在标签下渲染 `t(entry.hintKey)`，并把同一文本作为 `title`，类名 `sw-help-center__row-hint`；无 hint 行返回 `null` 不占位；Run/token/aria/focus/Escape/关闭/搜索/类别/151 条/Run 行为不变 |
| `apps/desktop-ui/src/domains/mechanical/mechanical-help-center.css` | 机械域作用域内新增 `sw-help-center__row-text` 与 `sw-help-center__row-hint`：提示 11px 淡色、两行截断（`-webkit-line-clamp: 2` + ellipsis）、`overflow-wrap: anywhere` 支持窄对话框长词换行；行保留 `min-height: 28px`，Run 按钮 `align-self: center` 对齐 |
| `apps/desktop-ui/test/mechanical-help-center.test.ts` | 断言条目精确 151、helper 首项 hint、无 hint 为 `null`、多处真实 hint 值、投影与真实行一致；对话框 hint 条件渲染/`title`/无占位/无硬编码 hint key；双语 catalog 解析每个 hintKey；CSS 提示截断与 Run 对齐；保留既有 Run/搜索/类别/F1/无 IPC/存储/行数断言 |

## 2. 行为说明

- 帮助中心提示完全复用真实目录键：源 ribbon/menu 行已有
  `RibbonItem.hintKey`（例如 `EXTRUDE` → `draw.kind.extrude.hint`、
  `DRAWVIEW STANDARD` → `mechanical.item.standard_3_view.hint`）。helper 只
  在首次去重命中时携带首项 `hintKey`，后续同 token 行即使有 hint 也不回填。
  静态核对的源行中未出现“首项无 hint、后续同 token 有 hint”的情形。
- 真实条目总数保持 **151**（源数据本轮未改）。`search` 仍只含 id、labelKey 与
  dispatch token，不改变搜索行为；类别与显示文本合并不变。
- 对话框中没有新增 `invoke`、`cad_command`、`fetch`、`WebSocket`、
  `localStorage`/`sessionStorage`/`indexedDB`，也没有新增命令、action、IPC 或
  i18n 键。静态核对源行共出现 32 个去重 `hintKey`，在 `zh-CN`/`en` 两份现有
  catalog 中均存在。
- 对话框保持真实 portal、模态 aria、Escape/焦点陷阱/焦点恢复、F1 监听清理、
  Run 走共享 `canCommand`/`runCommand`/`runAction` 后关闭；有 hint 行新增的
  只是标签下方文本，Run、token 与图标保持原位置。

## 3. 主控最小验证命令（本轮未运行，NOT RUN）

```bash
cd apps/desktop-ui
node --test test/mechanical-help-center.test.ts
node --test test/mechanical-domain.test.ts
npm test
python3 ../../scripts/check-file-size.py
```

本轮没有运行上述任何测试、类型检查或构建命令，也未运行宿主与视觉截图；所有结果为
**NOT RUN**。

## 4. 未验证点

- `mechanical-help-center.test.ts`、`tsc --noEmit`、前端构建和 `check-file-size.py`
  均未运行；仅人工/源码静态核对，新增断言是否实际通过为 **NOT VERIFIED**。
- 真实浏览器/宿主中窄对话框的两行截断、长词换行、行高与 Run 对齐未做 DOM/截图验证。
- 真实宿主里的 Help Center 打开、搜索、类别过滤、运行命令/动作与 F1 行为未重跑；
  本轮只改 hint 投影与渲染。
- Windows/macOS/Android/Web 运行时与真实 GPU/像素均 **NOT VERIFIED**。
