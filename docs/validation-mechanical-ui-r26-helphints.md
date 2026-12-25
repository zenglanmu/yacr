# 机械设计域 UI 第 26 轮帮助中心提示回退全覆盖（2026-12-25）

本轮把机械 Help Center 的 hint 回退从仅 `draw.kind.*` 扩展到所有条目，只改
`mechanical-help.ts` 的候选 key 生成与对应契约测试，不涉及 Rust、Scene、Corner、
DisplayManager 或 ConfigManager。按并行子智能体约定，**没有运行任何测试或构建命令**，
没有使用系统截图工具，也没有 push。

## 1. 改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/mechanical-help.ts` | `mechanicalHelpHintKey(item)`：非空 `item.hintKey` 仍优先；否则对**任意** `labelKey` 生成候选 `${labelKey}.hint`；`labelKey` 已以 `.hint` 结尾时原样使用，不重复追加 `.hint`。注释说明候选只是 key 猜测，由调用方 `mechanicalHelpHintText` 按 catalog 存在性（`t(key) === key`）隐藏缺失 key。`mechanicalHelpHintText` 语义不变；151 条/去重/类别/search/首项策略不变；不新增或伪造 i18n key，不硬编码提示文本 |
| `apps/desktop-ui/src/domains/mechanical/MechanicalHelpCenter.tsx` | 不改：已通过 `mechanicalHelpHintText(t, entry)` 渲染 hint，无 `draw.kind` 特判，缺失候选仍由 `{hint === null ? null : (...)}` 隐藏且不显示原 key |
| `apps/desktop-ui/src/domains/mechanical/mechanical-help-center.css` | 不改；现有两行截断/ellipsis/Run 居中样式继续适用 |
| `apps/desktop-ui/test/mechanical-help-center.test.ts` | `expectedEntries()` 的回退改为通用 `labelKey + '.hint'`（含 `.hint` 尾缀守卫）；更新精确计数与可见列表：33 显式 + 118 候选、8 个候选被 catalog 承载、可见 41、隐藏 110；补 `.hint` 尾缀不重复、`hintKey` 优先（含 FILLETEDGE 真实行）、缺失候选（About/Help Center/Search/`LINE`）仍隐藏且不返回原 key；新增 41 条精确可见列表与 8 个被承载候选 key 列表；保留 151 条/类别/search/F1/Run/无新命令 IPC 存储/i18n/CSS/≤1000 断言 |
| `docs/validation-mechanical-ui-r26-helphints.md` | 本记录 |

## 2. 行为与计数

- 真实 151 条目录中：33 条首项自带非空 `hintKey`；其余 **118** 条产生 `labelKey + '.hint'`
  候选（`labelKey` 均不以 `.hint` 结尾，尾缀守卫为防御性分支）。
- 两份 catalog 实际携带其中 **8** 个候选：原有 `draw.kind.*` 6 个（`XLINE`、`transform3d`
  / `draw.kind.mirror3d.hint`、`QLEADER`、`DIMSTYLE`、`STATUS`、`RECOVER`）加上新增的两个
  非 `draw.kind` 候选：
  - `MEASUREGEOM`（label `measure.kind.measuregeom`）→ `measure.kind.measuregeom.hint`：
    “Choose an option: DISTANCE / ANGLE / AREA / POLYLINE reuse the existing measurement
    tools, RADIUS …; VOLUME is not available and is refused.”
  - `VIEWBACK`（label `toolbar.zoom_previous`）→ `toolbar.zoom_previous.hint`：
    “Back to the last recorded view. Pan, wheel zoom and orbit are not recorded as steps.”
- 两条新候选都是对应命令的真实 hint 文案，不是别的条目的 label 或内容；全部 41 条可见
  hint 的文本均与各自 `labelKey` 的 label 文案不同，且不是原始 key（测试断言）。
- 可见 hint 行从 39 增至 **41**（33 显式 + 8 回退）；其余 **110** 个候选 key 在 catalog
  中缺失并保持隐藏（含 `LINE`、`file.about.hint`、`mechanical.menu.help_center.hint`、
  `infocenter.search_label.hint`），不渲染占位或原 key。
- 未新增条目、命令、action、IPC、浏览器存储或 i18n key；未改 Rust/Scene/Corner。

## 3. 主控最小验证命令（本轮未运行，NOT RUN）

```bash
cd apps/desktop-ui
node --test test/mechanical-help-center.test.ts
node --test test/mechanical-domain.test.ts
npm test
python3 ../../scripts/check-file-size.py
```

本轮没有运行上述任何测试、类型检查或构建命令，也未运行宿主与视觉截图；所有结果为
**NOT RUN**。计数与列表通过只读 Node 分析脚本核对真实 ribbon/menu 与两份 catalog 得到，
不是测试通过的证据。

## 4. 未验证点

- `mechanical-help-center.test.ts`、`tsc --noEmit`、前端构建和 `check-file-size.py`
  均未运行；新增断言（尤其 41 条精确列表与 8 个候选 key 顺序）是否实际通过为
  **NOT VERIFIED**。
- 真实浏览器/宿主中新增的 `MEASUREGEOM`、`VIEWBACK` 两行 hint 以及全部缺失候选的隐藏、
  两行截断/长词换行与 Run 对齐未做 DOM/截图验证。
- Windows/macOS/Android/Web 运行时与真实 GPU/像素均 **NOT VERIFIED**。
