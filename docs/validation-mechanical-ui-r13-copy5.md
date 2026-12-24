# 机械设计域 UI 复刻第 13 轮：命令目录标签去开发占位（2026-12-25）

本轮清理 `draw.kind.*`（不含 `.hint`）中仍含开发占位词的双目录标签：共 **299** 个 key
（zh-CN 293 个 `（未实现）` + 6 个 `（命令行拼写，未实现）`；en 299 个 ` (not implemented)`），
双目录同步。不改功能、键集、占位符、`.hint`、TSX、Rust、命令或行为；未触碰
`layers.*`、`properties.*`、`drawing.*`、`selection_filter.*`、`layout.*`、`ribbon.*`。

## 改写要点

- 中文标签去掉末尾的 `（未实现）`，保留真实名称与控制台命令名；带“命令行拼写”的 6 个
  标签只去掉 `，未实现`，保留既有的 `（命令行拼写）` 区分。
- 英文标签去掉末尾的 ` (not implemented)`，保留真实名称与控制台命令名。
- 示例：`弧长标注（未实现）` → `弧长标注`；`NEWSHEETSET（未实现）` → `NEWSHEETSET`；
  `计算器（未实现）` → `计算器`；`3D 对象捕捉（命令行拼写，未实现）` →
  `3D 对象捕捉（命令行拼写）`；`Arc-length dimension (not implemented)` →
  `Arc-length dimension`。

## 测试更新

- 既有测试中未发现对本轮 299 个标签精确字符串的断言，因此无既有精确断言改动。
- 新增 `apps/desktop-ui/test/ui-copy-clean-batch5.test.ts`
  - 扫描双目录全部 874 个 `draw.kind.*` 非 `.hint` 标签，非空且不含
    `尚未实现|未实现|未接线|未建模|宿主|pending|not implemented|not wired|not modeled|
    not modelled|host`；
  - 双目录键集一致且每个标签的占位符一致；
  - 断言关键名称保留：`弧长标注`、`Arc-length dimension`、`NEWSHEETSET`、`计算器`、
    `Calculator`、`3D 对象捕捉（命令行拼写）`、`.NET 加载器` 等；
  - 抽样对照 `.hint` 原值不变（`dimarc`、`cal`、`newsheetset`，其中 `cal` hint 仍保留
    原开发占位措辞，下一批处理）。

## 证据边界

- 按本轮指令**未运行任何测试/构建命令**，以下全部 **NOT RUN**：
  - `cd apps/desktop-ui && node --test test/ui-copy-clean-batch5.test.ts`
  - `cd apps/desktop-ui && npm test`
  - `cd apps/desktop-ui && npm run build`
  - `python3 scripts/check-i18n.py`
- 仅做静态核对：目标前缀扫描开发词为 0、`json.load` 可解析、双目录键集与原值对照
  （仅 299 个标签变化，hint 与其它 key 逐项相同）、`git diff --check`。
- UI/真实宿主渲染与多载体行为：**NOT VERIFIED**（本轮只改 i18n 标签与测试契约）。
