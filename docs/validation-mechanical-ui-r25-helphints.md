# 机械设计域 UI 第 25 轮帮助中心提示回退（2026-12-25）

本轮只改机械 Help Center 的目录提示取值、对话框可见性判断与契约测试，不涉及 Rust、
Scene、Corner、DisplayManager 或 ConfigManager。按并行子智能体约定，**没有运行任何测试或
构建命令**，没有使用系统截图工具，也没有 push。

## 1. 改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/mechanical-help.ts` | 新增纯 helper `mechanicalHelpHintKey(item)`：非空 `item.hintKey` 优先，否则 `labelKey` 以 `draw.kind.` 开头时回退候选 `${labelKey}.hint`，其它为 `null`。`collectEntries()` 改用该 helper，仍只在首次去重命中时取值。新增纯 helper `mechanicalHelpHintText(t, entry)`：无 hintKey 或 `t(key) === key`（目录缺 key）时返回 `null`，否则返回真实本地化文本；不硬编码提示文本。151 条/去重/类别/search/首项策略不变 |
| `apps/desktop-ui/src/domains/mechanical/MechanicalHelpCenter.tsx` | 行内改用 `const hint = mechanicalHelpHintText(t, entry)`；仅 `hint !== null` 时渲染 `sw-help-center__row-hint`，`title` 与文本同源；无 hint/缺 key 不占位、不显示原 key。Run/search/类别/F1/焦点/Escape/关闭保持不变；无新命令/IPC/存储/i18n key |
| `apps/desktop-ui/src/domains/mechanical/mechanical-help-center.css` | 不改；现有 `sw-help-center__row-hint` 两行截断、ellipsis、Run 居中样式继续适用，未新增全局规则 |
| `apps/desktop-ui/test/mechanical-help-center.test.ts` | 扩展：`mechanicalHelpHintKey` 的 draw.kind 回退/显式 hintKey 优先/空串回退/其它 null；`mechanicalHelpHintText` 对缺失 key 返回 null（含身份 localizer）、对真实 key 返回目录文本；真实 catalog 计数；原 LINE 为 `null` 的断言更新为 `.hint` 候选，保留原语义；对话框源代码断言改用 helper 并确认不直接读 `entry.hintKey`；双语目录只校验实际可见的 hint 文本；保留 151 条/类别/search/F1/Run/无 IPC/存储/CSS/≤1000 断言 |

## 2. 行为与计数

- 回退只按真实目录命名规则生成**候选 key**：不新增条目、不新增 i18n key、不从后续同 token
  行回填；候选是否显示由 `t(candidate) !== candidate` 决定。
- 真实 151 条目录中：33 条首项自带 `hintKey`（33 个键）；38 条 `draw.kind.*` 行产生回退候选；
  两份 catalog 实际携带其中 **6** 个候选（`XLINE`、`transform3d`、`QLEADER`、`DIMSTYLE`、
  `STATUS`、`RECOVER`）。因此可见 hint 行从 33 增至 **39**（33 + 6），另有 32 个候选 key 缺失
  并保持隐藏（含 `LINE`）。
- `mechanicalHelpHintText` 的可见性判断是纯函数，缺失 key 返回 `null`；对话框沿用原有
  `{hint === null ? null : (...)}` 条件分支，因此不会渲染占位或原 key。
- 没有新增命令、action、IPC、浏览器存储或 i18n key；没有改 Rust、Scene 或 Corner。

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
- 真实浏览器/宿主中回退后新增的 6 行 hint、缺失 key 隐藏、两行截断/长词换行与 Run 对齐
  未做 DOM/截图验证。
- Windows/macOS/Android/Web 运行时与真实 GPU/像素均 **NOT VERIFIED**。
