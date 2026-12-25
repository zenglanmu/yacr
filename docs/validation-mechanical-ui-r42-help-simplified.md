# 机械设计域 UI 复刻第 42 轮：Help Center 纳入 Simplified CommandManager 真实命令（2026-12-25）

本轮只改 Help Center 的目录来源：在正常 CommandManager 与菜单之外，再遍历真实的
`MECHANICAL_SIMPLIFIED_RIBBON_TABS`。沿用既有 dispatch token 去重（normal ribbon 优先、
菜单最后），因此共享命令仍保留原 occurrence，唯一新增条目是 Basic Modeling Tools 页签里的
真实 `SKETCH` 命令。不新增命令、action、IPC、storage 或 i18n 键。

## 1. 改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/mechanical-help.ts` | 导入并遍历 `MECHANICAL_SIMPLIFIED_RIBBON_TABS`（顺序：正常 ribbon → 简化 CommandManager → 菜单）；去重与 category/hintKey 首项规则不变 |
| `apps/desktop-ui/test/mechanical-help-center.test.ts` | 期望遍历加入简化 tabs；真实条目 153 → 154；候选 hint 120 → 121、不可见候选 112 → 113；新增 SKETCH 字段断言 |
| `apps/desktop-ui/test/mechanical-help-simplified.test.ts` | 新增：normal ribbon 优先去重（LINE/RECTANG/CIRCLE/POLYGON/ARC 保持原 occurrence）、SKETCH 来自 Basic tab、category/hint/search、真实计数、共享 shell Run 与无新命令/IPC/storage/i18n |
| `apps/desktop-ui/test/mechanical-simplified-commandmanager.test.ts` | 更新 Help Center 相关断言：153 → 154，SKETCH 由简化 Basic 提供且仅一条；菜单仍无 SKETCH |

## 2. 实际目录值

- **条目**：154（原 153 + 唯一新 `SKETCH`）。
- **SKETCH**：`id=mechanical.basic.sketch`、`labelKey=draw.kind.sketch`、`icon=spline`、
  `command=SKETCH`、`category=mechanical.tab.basic_modeling_tools`、
  `hintKey=draw.kind.sketch.hint`（候选键，真实 catalog 未携带，故隐藏且原键不可搜索）。
- **共享命令**：`LINE`/`RECTANG`/`CIRCLE`/`POLYGON`/`ARC` 仍为 normal Sketch tab 的首次
  occurrence（`mechanical.line` 等），简化 Basic 的同 token 行不覆盖。
- **hint 计数**：显式 `hintKey` 33、命名候选 121、catalog 真实携带候选 8、可见 hint 41、
  不可见候选 113；两种语言一致。
- **Run**：SKETCH 是 command 条目，经 `mechanicalHelpEntryEnabled(..., shell.canCommand)` 准入后
  走对话框既有 `shell.runCommand(entry.command)`，没有新增 shell 分支或硬编码 token。

## 3. 验证状态

本子智能体按任务约束**未运行**任何测试/构建命令（NOT RUN），也未使用系统截图工具；
无运行时或视觉证据。以下命令供主控执行：

```text
(cd apps/desktop-ui && node --test test/mechanical-help-center.test.ts test/mechanical-help-search-hints.test.ts test/mechanical-help-simplified.test.ts test/mechanical-simplified-commandmanager.test.ts)
(cd apps/desktop-ui && npm test)
python3 scripts/check-file-size.py
```

未验证：上述测试与 `tsc`/构建结果；真实宿主界面与搜索交互；其它平台运行时。
