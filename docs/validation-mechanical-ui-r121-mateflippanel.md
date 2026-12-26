# 机械设计域 UI 复刻第 121 轮 lane `mateflippanel` 验证文档（2026-12-26）

范围：装配“配合”面板（`AssemblyMatesBody`，`cad_mechanical_tree` 的 `kind: "mate"` 行）
每条配合行在既有删除按钮旁加一个**翻转**按钮，点击经面板既有 `apply` →
`invoke('cad_command', { command })` 单漏斗发出 `MATEFLIP <index>`（1-based 行序号）。
不新增命令名、IPC 通道、本地状态或乐观翻转；宿主拒绝原文显示，成功后由既有
`commandCount` 刷新重读。本 lane 只改前端面板、i18n（`assembly.mates.*` 两键）、
样式与前端测试；`MATEFLIP [<index>]` 的宿主语法/校验由同轮 lane `mateflipindex` 负责。

分支 `solidworks/r121-mateflippanel`（基于 main `5424af276`，含第 120 轮全部工作）。
本 lane 为并行子智能体，**禁止运行** `cargo test`/`cargo build`/`cargo check`/`npm test`/
`npm run build`/`npx tsc`/截图命令；只编辑源码、测试、文档。**本文件所有验证均为 NOT RUN**，
由主控合并后执行（见 §9）。主仓库 `/home/zenglanmu/sources/rust/yacr` 未改动。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/assembly/MateList.tsx` | 头部注释补翻转与行序说明；行 map 改为 `(row, idx)`；每行在 `assembly-mates__select` + `sw-tree__meta` 之后、`assembly-mates__delete` 之前渲染 `button.assembly-mates__flip-button`（`title`/可见文案 `t('assembly.mates.flip')`、`aria-label={t('assembly.mates.flip_row', { index: idx + 1 })}`、`onClick={() => void apply(\`MATEFLIP ${idx + 1}\`)}`）；无其它逻辑改动。行数 185 → 197（≤1000） |
| `crates/cad-ui-core/i18n/zh-CN.json` | 新增 `assembly.mates.flip` = `翻转`、`assembly.mates.flip_row` = `翻转第 {index} 个配合`（插在 `delete` 之后） |
| `crates/cad-ui-core/i18n/en.json` | 新增 `assembly.mates.flip` = `Flip`、`assembly.mates.flip_row` = `Flip mate {index}`（同位置） |
| `apps/desktop-ui/src/style.css` | 装配作用域最小规则：`assembly-mates__flip-button` 纳入 select/delete 共享透明按钮规则；新增 2 条规则（`margin-left:4px; color:var(--text-dim); font-size:10.5px` 与 `:hover { color: var(--text) }`） |
| `apps/desktop-ui/test/assembly-mates-flip.test.ts`（新） | 本 lane 契约测试（源码/文案/CSS 文本断言，无 DOM），123 行 |
| `docs/validation-mechanical-ui-r121-mateflippanel.md`（新） | 本文件 |

未改：Rust 全部文件；`app_assembly.rs`/`argument_table.rs`/`commands.rs`/`tests_mate.rs`；
`argument-commands.ts` 与 argument/command 快照测试；catalog/帮助中心/ribbon；
`SelectionQuickMates` 等其它面板；其它命名空间 i18n；依赖/`Cargo.lock`。

## 2. 行按钮位置与顺序

每条配合行的 DOM 顺序（`<li className="sw-tree__row">` 内）：

1. `<Icon name="align" size={13} />`
2. `button.assembly-mates__select`（选择该配合的组件，不变）
3. `span.sw-tree__meta`（`#组件id · #组件id`，不变）
4. `button.assembly-mates__flip-button`（**新增**；`type="button"`；可见文本 “翻转/Flip”；
   `title={t('assembly.mates.flip')}`；`aria-label={t('assembly.mates.flip_row', { index: idx + 1 })}`；
   `onClick={() => void apply(\`MATEFLIP ${idx + 1}\`)}`）
5. `button.assembly-mates__delete`（`DELMATE` 删除，行为和位置语义不变；仍为行末动作）

按钮对**每一行**渲染，不按 kind 隐藏、不新建前端 kind 白名单（宿主按 kind/引用校验并拒绝，
错误原文经既有 `role="alert"` 显示；避免两套 kind 表漂移）。

## 3. index 映射规则与行序假设

- 列表来源：`useEffect` 在 `[documentLabel, commandCount]` 变化时调用
  `readMechanicalTree(invoke)`（`cad_mechanical_tree`），随后
  `setMates(tree.rows.filter(row => row.kind === 'mate'))`。`readMechanicalTree` 的
  `parseMechanicalTreeAnswer` **保留宿主行序**；面板不排序、不反转、不再过滤（`MateList`
  无 `.sort(`/`.reverse(`）。
- 宿主投影（`crates/cad-host/src/mechanical.rs`）：`let mates = &controller.session.assembly_mates;`
  `for (index, mate) in mates.iter().enumerate()` 顺序 push `kind: "mate"` 行，且
  `id: index as u64` 即 **0-based 会话配合序号**。`token` 是 `mate.kind.token()`，
  `members` 是组件 id 列表。因此 `mates` 数组第 `idx` 行（0-based）对应
  `session.assembly_mates[idx]`，命令与 aria-label 使用 `idx + 1`（1-based）。
- `row.id + 1` 在常规情形也等于同一序号；本 lane 按任务契约以列表位置 `idx + 1` 生成命令，
  不依赖 `id` 字段，避免把投影 id 误当命令索引。
- 边界/假设：mate 行在树投影中排在 components 之后、features 之前，页面上限
  `MECHANICAL_TREE_MAX_ROWS = 1024`；若文档超过上限导致答案截断，面板仍只按返回行的
  相对顺序计算 `idx`，此时行位置可能不等于会话绝对序号（既有投影限制，不在本轮改 Rust）。
  在未截断的常规投影下，行位置 = 会话配合序号。
- 命令串格式：`MATEFLIP ` + 十进制 1-based 序号（无其它参数、无前导零、无本地缓存）。
  如第 1 行发 `MATEFLIP 1`，第 3 行发 `MATEFLIP 3`。

## 4. 命令、disabled、错误与刷新

- **单漏斗**：点击调用面板既有的
  `apply = async (command: string) => { ... invoke('cad_command', { command }) ... }`。
  `MateList.tsx` 中 `invoke(` 总数为 4（2× `cad_select_entities` + 2× `cad_command`），
  本轮**未新增**：`cad_command` 仍为 `apply`（通用）与 `remove`（DELMATE）两处；
  翻转不新增 `invoke` 字面量，也不新增 IPC 通道/命令名。`MATEFLIP` 不是静态命令表项，
  只在点击处理里按行拼出。
- **不乐观翻转**：行按钮处理只调用 `apply`，不调用 `setMates`/`setError`，不修改本地 mates
  数组、不改变选择（不调用 `cad_select_entities`）、不打开对话框。成功路径只等宿主
  `answer.accepted === true`。
- **disabled 条件**：沿用现有行按钮语义——既有 `assembly-mates__delete` 行按钮**没有**
  `disabled` 属性；当 `documentLabel === null` 时 effect 清空 `mates`，无 mate 时列表为空，
  行按钮根本不渲染。故新增翻转按钮同样不设 `disabled`（不造新的前端 gate）；命令可用性
  由宿主校验决定。
- **宿主拒绝原文**：`apply` 的 `catch` 用
  `reason instanceof Error ? reason.message : String(reason)` 调 `setError`；若
  `answer` 缺失或 `accepted !== true`，抛
  `new Error(\`${command} was not accepted\`)`。错误经既有
  `{error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}`
  展示。宿主若返回 `mateflip.unsupported_kind` / `mateflip.no_mate` /
  `mateflip.unknown_mate` 等原文，直接显示，不吞不改写。
- **成功后刷新**：`commandCount = shell.status?.commandLog?.length ?? 0`；effect 依赖
  `[documentLabel, commandCount]`，宿主成功命令写日志后自动 `readMechanicalTree` 重读，
  列表/计数更新。面板无额外刷新逻辑。
- **删除按钮不受影响**：`remove` 仍先 `cad_select_entities` 选中该行 `row.members` 再发
  `DELMATE`，行为与之前一致。

## 5. i18n 键（两目录成对）

| 键 | zh-CN | en |
|---|---|---|
| `assembly.mates.flip` | `翻转` | `Flip` |
| `assembly.mates.flip_row` | `翻转第 {index} 个配合` | `Flip mate {index}` |

`{index}` 占位符两侧一致；`t()` 传入 `{ index: idx + 1 }`（数字）。`MateList.tsx` 无硬编码
中文（新测试断言 `[\u4e00-\u9fff]` 不匹配）；只新增 `assembly.mates.*` 两键，未改其它命名空间。

## 6. CSS

`apps/desktop-ui/src/style.css` 装配作用域新增：

```css
.assembly-mates__select,
.assembly-mates__flip-button,
.assembly-mates__delete { /* 共享：无边框/透明背景/继承字体/pointer */ }
.assembly-mates__flip-button {
  margin-left: 4px;
  color: var(--text-dim);
  font-size: 10.5px;
}
.assembly-mates__flip-button:hover { color: var(--text); }
```

与 `.assembly-mates__delete` 的布局边距/悬浮色保持一致；未改其它规则、未新增动效。

## 7. 测试

新增 `apps/desktop-ui/test/assembly-mates-flip.test.ts`（源码文本断言，无 DOM）：

1. 每行渲染翻转按钮：`mates.map((row, idx) => (` 存在；select < flip < delete；翻转按钮模板
   出现 1 次；按钮包含 `title`/可见文案 `assembly.mates.flip`、`aria-label` 带
   `{ index: idx + 1 }`、`onClick` 为 `` apply(`MATEFLIP ${idx + 1}`) ``；无 `disabled`。
2. 序号映射：mates 来自 `tree.rows.filter(row => row.kind === 'mate')`，无 `.sort(`/
   `.reverse(`，命令用 `idx + 1`。
3. 单漏斗/无本地状态：`invoke` 通道顺序为
   `cad_select_entities, cad_command, cad_select_entities, cad_command`；`invoke('cad_command'`
   计数 2、`invoke('cad_select_entities'` 计数 2；`apply` 仍走 `accepted !== true` 抛
   `not accepted`；翻转按钮不含 `setMates`/`setError`/`cad_select_entities`；`<ul>` 之后
   源码无 `setMates(`。
4. 错误与刷新：`role="alert"` 原文展示、`reason.message` 捕获、`commandCount` 与
   `[documentLabel, commandCount]` effect 不变。
5. 源码无 CJK、无 `localStorage`/`sessionStorage`/`fetch(`/`XMLHttpRequest`；`MateList.tsx`
   与测试文件行数 ≤1000（197 / 123）。
6. i18n 双目录 4 个键值精确断言 + `{index}` 占位符存在性一致。
7. CSS：共享选择器含 `.assembly-mates__flip-button`，新增 2 条规则存在。

**既有精准断言同步记录**：grep `MateList`/`assembly.mates`/`assembly-mates` 于
`apps/desktop-ui/test/`——

- 只有 `apps/desktop-ui/test/assembly-mates-panel.test.ts` 读取 `domains/assembly/MateList.tsx`
  （`readModule`）。其断言不涉及按钮总数、行结构、`MATEFLIP`、翻转、invoke 计数或行数，
  只断言现有 `DELMATE`、`role="alert"`、`mateKindKey`、选择规则与九种配合类型；本轮改动
  全部保留这些事实，**无需修改**（旧→新：无断言变化）。
- `design-table.test.ts:389` 的 `assembly-mates__apply-button` 计数（4）属于
  DesignTable/Configuration 组件，不是 `MateList.tsx`，未受影响。
- `ui-copy-clean-batch9.test.ts` 只断言 `assembly.mates.pending`；`mechanical-weldment-panel.test.ts`
  的 `assembly-mates__apply-button weldment-panel__profile-rename` 属于焊件面板，均未受影响。
- 本轮没有修改任何既有测试文件；`mechanical-configuration-order` 等无关测试未动。

## 8. 边界

- **宿主校验权威**：前端对所有 kind 都显示翻转按钮，不按 kind 隐藏、不预判可翻转性；
  `fill` 等不可翻转 kind、越界/未知序号（`mateflip.unsupported_kind` /
  `mateflip.no_mate` / `mateflip.unknown_mate` 等，具体码由同轮 `mateflipindex` 宿主实现
  定义）由宿主拒绝并在面板以原文显示。
- **索引语义**：参数是 1-based 行位置 =（未截断投影下）`session.assembly_mates` 会话配合
  序号；与 `MATEFLIP` 的无参数形式（翻最后一条）无关，面板始终传显式序号。
- **投影截断**：树读取上限 1024 行（含 components/features 等），超限截断时尾部配合可能
  不在列表中；面板不越界推算会话序号。若主控需要操作被截断的配合，需另开投影/分页工作，
  不在本轮范围。
- **无新交互**：不新增选中变化、对话框、本地 undo、localStorage 或新 IPC；不新增命令名
  （`MATEFLIP` 已在 catalog/命令域表；index 参数语法由 `mateflipindex` 落地）。
- **刷新依赖宿主日志**：若宿主成功执行但未写 commandLog，列表不会自动重读（沿用既有面板
  刷新契约，不在本轮改 host）。
- 本 lane 未运行任何构建/测试/截图；所有结论为源码静态断言与阅读结论。

## 9. 主控验证命令（全部 NOT RUN）

```bash
# 前端新契约测试 + MateList 既有测试
(cd apps/desktop-ui && node --test test/assembly-mates-flip.test.ts test/assembly-mates-panel.test.ts)
# 前端全量（tsc --noEmit + node --test test/*.test.ts）
(cd apps/desktop-ui && npm test)
# 前端构建
(cd apps/desktop-ui && npm run build)
# i18n 成对/占位符/引用检查
python3 scripts/check-i18n.py
# 文件大小/命名门禁
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
# 可选：本 lane 只改前端/i18n/文档，不需要 cargo；若主控合并后跑全量再按仓库常规门禁
```

本 lane 执行记录：**NOT RUN**（未运行 `cargo test`/`cargo build`/`cargo check`/`npm test`/
`npm run build`/`npx tsc`/截图；仅用 `git diff`/`wc -l`/JSON 静态阅读核对）。

## 10. 风险点

1. **未编译验证**：`MateList.tsx` 与测试未过 `tsc`/`node --test`；`idx` 为
   `readonly MechanicalRow[]` 的推断 number，`t(..., { index })` 按既有 `count` 用法推断
   可接受数字占位符；主控需先跑 §9 的定向测试与 `npm test`。
2. **索引与宿主契约衔接**：本 lane 假设 `MATEFLIP <n>` 的 `<n>` 是 1-based
   `session.assembly_mates` 序号（同轮 `mateflipindex`）。若宿主最终采用 0-based 或按
   `row.id` 的不同解释，需在合并时对齐（本面板目前发 `idx + 1`，而投影 `row.id` 是 0-based
   会话序号；常规下 `idx + 1 == row.id + 1`）。
3. **树投影截断**：超过 1024 行时尾部 mate 行可能不在面板，`idx` 会与绝对会话序号偏移；
   属既有投影有界读限制，主控若在合并后测试大文档需注意。
4. **测试断言风格**：新测试为源码字符串断言（沿用 `assembly-mates-panel.test.ts` 模式），
   对源码格式化/换行敏感（例如 `mates.map((row, idx) => (`、按钮标记顺序）；若主控后续重排
   代码需同步断言。测试未做真实 DOM 点击/React 渲染验证。
5. **无效 kind 显示**：按要求每行都显示翻转按钮，不可翻转 kind 的拒绝依赖宿主返回原文；
   若宿主拒绝时仅返回通用错误，UI 显示该原文（不翻译、不吞）。
6. **i18n 新键为新增**：未改既有 hint；若产品要求在 `assembly.mates.hint` 中提及“翻转”，
   需成对补充两目录并检查既有 copy 测试（未在 `ui-copy-clean-batch9` 断言范围内）。
