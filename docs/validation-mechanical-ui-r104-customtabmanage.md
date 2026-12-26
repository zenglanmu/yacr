# 第 104 轮机械设计域：管理自定义页签的已添加命令（lane `customtabmanage`）

分支：`solidworks/r104-customtabmanage`；工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r104-customtabmanage`（基于 main
`5065b5b1d`，含第 103 轮全部工作与第 101 轮自定义页签、第 103 轮内置页签追加）。

全部验证 **NOT RUN**（本 lane 只编辑源码、测试与文档，由主控统一运行）。

## 范围

仅前端，chrome-local 展示状态；不改 Rust、ribbon 静态页签、帮助中心条目、命令表、
`.ymodel`、存储键或任何 IPC。目标是在 Customize → Commands 页补齐自定义页签目标
“已添加的命令”列表与逐行移除，与第 103 轮内置页签追加列表对称。

## 行为

- **列表出现条件**：当 Commands 页的“目标页签”解析为自定义页签
  （`activeCustomTargetTab !== null`）时，在目标区下方、搜索框上方渲染
  `<section className="cm-customize__custom-additions">`，标题与列表
  `aria-label` 复用 `ribbon.customize_builtin_commands`（zh“已添加的命令”/
  en“Added commands”）。内置目标分支
  （`.cm-customize__builtin-additions`）保持不变，两个分支互斥。
- **行内容**：按自定义页签 `commands` 的存储顺序逐条列出；每行
  `className="cm-customize__row cm-customize__added-row"`、
  `data-added-command={token}`（复用内置追加区类名/数据属性）。已知 token 走
  `customTabCatalogEntry(token, COMMAND_CATALOG)` + `itemLabel(t, entry)` 显示
  标签；catalog 不认识的 token 以 `<code>{token}</code>` 原样显示（仍在数据中，
  可被移除）。条目 key 为 `${token}:${index}`，避免历史重复数据造成 React key
  冲突（添加/水合本就会去重）。
- **移除**：每行一个 ghost Button（`cm-customize__remove`），文本
  `ribbon.customize_remove_from_tab`（zh“移除”/en“Remove”），
  `aria-label` 为“移除 <标签或 token>”。点击调用
  `removeCustomCommandFromTab(activeCustomTargetTab.id, token)`：
  在新状态里找到目标页签、`commands.indexOf(token)` 求索引，
  `removeCommandFromCustomTab(customTabs, tabId, index)` 生成新冻结 state，
  非 `null` 时 `setCustomTabs(next)` 写回既有 store（沿用同一
  `yacr.mechanical.customTabs` key，不新增存储/序列化字段），并清空
  `addErrorKey`；页签不存在、token 不在列表或无法移除时静默 no-op。
- **移除后**：不调用 `setTargetTabId`，`targetTabId` 与解析出的
  `activeTargetTabId` 保持不变；页签仍在 `customTabs.tabs` 中，所以目标仍为
  该自定义页签。移除最后一条命令后页签保留为空白自定义页签，列表转为空提示。
- **空提示**：该自定义页签 `commands.length === 0` 时显示
  `<p className="cm-customize__empty" role="status">` 与
  `ribbon.customize_builtin_empty`（zh“尚未向此页签添加命令。”/en“No commands
  have been added to this tab yet.”），复用第 103 轮键。
- **上限/重复/添加/拖放**：`activeTargetCommands` 仍把自定义页签已有
  `commands` 计入，Add/拖放对已存在 token 仍禁用并提示
  `ribbon.customize_add_duplicate`；32 条上限与 `addCommandToCustomTab` 不变。
- **其余不变量**：新建/重命名/删除页签、内置页签追加/拖放/上限/移除、
  `Reset to Defaults`、默认目标（第一自定义否则第一内置）、重置行条件
  （`customTabs.tabs.length > 0 || builtInAdditionsTotal(customTabs) > 0`）
  均未改动。

## 与内置追加列表的对称性

| 方面 | 内置目标（第 103 轮） | 自定义目标（本轮） |
|---|---|---|
| 容器类 | `.cm-customize__builtin-additions` | `.cm-customize__custom-additions`（共享相同 flex/h3 样式规则） |
| 数据属性 | `data-added-command` | `data-added-command` |
| 行/移除类 | `cm-customize__added-row` / `cm-customize__remove` | 同左 |
| 标签来源 | `customTabCatalogEntry` + `itemLabel`，未知 token 用 `<code>` | 同左 |
| 空提示 | `ribbon.customize_builtin_empty` | 同左（复用） |
| 列表/移除键 | `ribbon.customize_builtin_commands` / `ribbon.customize_remove_from_tab` | 同左（复用） |
| 移除函数 | `removeCommandFromBuiltInTab(state, tabId, token)`（按 token） | `removeCustomCommandFromTab` 解析 token→index，调用既有 `removeCommandFromCustomTab(state, tabId, index)`（按索引，模型签名如此） |
| 写回 | `setCustomTabs(next)` | 同左 |

## i18n

**未新增/修改任何 i18n 键**；两目录 `crates/cad-ui-core/i18n/{zh-CN,en}.json`
已存在并复用的键：

- `ribbon.customize_builtin_commands`：zh“已添加的命令”，en“Added commands”
  （用作自定义区标题与列表 `aria-label`）；
- `ribbon.customize_builtin_empty`：zh“尚未向此页签添加命令。”，
  en“No commands have been added to this tab yet.”（用作自定义页签空提示）；
- `ribbon.customize_remove_from_tab`：zh“移除”，en“Remove”（移除按钮文本与
  aria-label 前缀）。

因此键集仍一致，无需同步 `zh-CN`/`en`；无测试枚举 `ribbon.customize_*`
精确数量（已 grep：相关测试只断言所需键存在与非空，以及两目录键集相等）。

## 边界（诚实声明）

- **仅显示层管理已有 token**：不改变自定义页签的添加/去重/8 页签/32 命令上限，
  不改变 ribbon 渲染；catalog 未知 token 在 ribbon 渲染时仍按原规则跳过，但
  在自定义页签的“已添加的命令”列表里可显示、可移除（数据仍保留未知 token）。
- **空白自定义页签保留**：移除最后一条命令只把 `commands` 变为空数组，页签
  对象（id/name）仍在，目标选择不会跳走；重置/删除页签才移除整页签。
- **按索引移除模型**：`removeCommandFromCustomTab` 既有签名是
  `(state, id, index)`；对话框以 `indexOf(token)` 定位第一处匹配。由于
  `addCommandToCustomTab` 拒绝重复且 store hydrate 折叠重复，实际不存在同
  token 多条；若未来出现历史重复数据，移除只删第一处（与索引语义一致）。
- **不新增持久化**：仍只有一个 localStorage key
  `yacr.mechanical.customTabs`、version 1、`tabs`/`additions` 形状不变；
  无新 IPC、无新 command、无 Rust 改动。
- **源码契约测试**：Node 测试无 JSX loader，对话框行为通过源码断言验证
  （与既有 rounds 一致）；主控运行测试与类型检查后才能视为通过。

## 涉及文件

- `apps/desktop-ui/src/domains/ui/CommandManagerCustomizeDialog.tsx`：导入
  `removeCommandFromCustomTab`；新增 `removeCustomCommandFromTab`；Commands
  页新增自定义目标已添加命令区（列表/空提示/移除按钮/未知 token 原样显示）；
  头部注释补充说明。
- `apps/desktop-ui/src/domains/ui/commandmanager-customize.css`：把
  `.cm-customize__custom-additions` 与 `.cm-customize__builtin-additions` 合并
  到相同的 flex 与 h3 机械作用域规则。
- `apps/desktop-ui/test/custom-tabs.test.ts`：纯模型补充“移除最后一条后
  commands 为空但页签保留”“越界/不存在拒绝且输入不变”；新增对话框源码断言
  （自定义目标渲染列表、token→index 调 `removeCommandFromCustomTab` 并
  `setCustomTabs`、空提示/未知 token 显示/移除不重置目标、内置分支不变）。
- `apps/desktop-ui/test/builtin-tab-additions.test.ts`：对话框源码断言补充
  自定义目标分支与移除调用存在；CSS 选择器清单加入
  `.cm-customize__custom-additions`。
- 未修改 `custom-tabs.ts`、`custom-tabs-store.ts`、`DomainRibbonBand.tsx`、
  命令表、帮助中心或 Rust。

## 主控验证命令

以下全部 **NOT RUN**（本 lane 未运行任何测试/构建/类型检查/截图命令）：

```bash
(cd apps/desktop-ui && node --test test/custom-tabs.test.ts \
  test/builtin-tab-additions.test.ts test/commandmanager-commands-tab.test.ts \
  test/mechanical-commandmanager-customize.test.ts \
  test/mechanical-simplified-commandmanager.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
```

## 验证状态

- 单元/契约测试：**NOT RUN**
- 类型检查（`npx tsc` / `npm test` 内含）：**NOT RUN**
- 前端构建（`npm run build`）：**NOT RUN**
- i18n 门禁、文件大小/命名门禁、命令文档门禁：**NOT RUN**
- 机械 UI 运行截图/视觉证据：**NOT RUN**
- 主控全量门禁：**NOT RUN**
