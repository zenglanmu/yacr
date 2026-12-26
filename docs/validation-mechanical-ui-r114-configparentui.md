# 第 114 轮机械设计域：ConfigurationManager 父配置 UI

全部验证 **NOT RUN**（本 lane 只编辑源码、测试与文档，由主控统一运行）。

## 范围与前置

- 命令层 `-PARAMETERS CONFIGPARENT <config> <parent|NONE>` 已在第 112 轮实现
  （`docs/validation-mechanical-ui-r112-configparent.md`）；本轮不新增命令、不改 Rust、
  不改命令表 / ribbon / 帮助中心 / `DesignTable.tsx`。
- 创建区的可选父配置选择（`draftParent` + `createConfigCommand(draftName, parent)`）在
  第 113 轮已在工作树中；本轮只补齐 **已有配置改父配置** 入口与 `params.ts` 的命令构造器。

## `params.ts`：`configParentCommand(name, parent)`

- 位置：`apps/desktop-ui/src/params/params.ts`，紧跟 `createConfigCommand`。
- 输入校验（复用 `paramTargetToken` 与 `CONTROL_CHARACTER`，与 `configSetCommand` /
  `configDescriptionCommand` 同一规则）：
  - `name.trim()` 非空、不含双引号、不含控制字符（含 tab / 换行）；否则返回 `null`。
  - `parent === null` → 裸 `NONE`：`-PARAMETERS CONFIGPARENT <configToken> NONE`
    （宿主语义为清除父配置）。
  - `parent` 为字符串：`trim()` 后空 → `null`；含控制字符 → `null`；含双引号 →
    `paramTargetToken` 拒绝 → `null`。
  - 含空格的名称由 `paramTargetToken` 加双引号（`"Wide wall"`）。
- **字面 `NONE` 父配置名**：`parent.trim().toUpperCase() === 'NONE'` 时强制输出
  `"<原样 trim 名称>"`（如 `"NONE"` / `"none"` / `"None"`），因为宿主语法把裸 `NONE`
  （大小写不敏感）解释为清除，把带引号的 `"NONE"` 解释为字面配置名。因此选择名为
  `NONE` 的父配置永远不会误清除父链；`NONE of these` 这类仅以 NONE 开头的名称走普通
  引用规则。
- 第一操作数（被编辑的配置）可以是字面名称 `NONE`，此时保持裸 token（`CONFIGPARENT NONE Base`）；
  语法只把第二操作数的裸 `NONE` 当作清除。
- 返回 `-PARAMETERS CONFIGPARENT <configToken> <parentToken|NONE>`；不 build 任何新命令名。

## `ConfigurationManager.tsx`

- 创建区（既有，保持）：`draftParent` 为 `''` 时传 `null`，否则传所选配置名；
  `createConfigCommand(draftName, parent)` 经 `send` → `invoke('cad_command', { command })`；
  成功后清空名称与父配置选择（`setDraftName('')` / `setDraftParent('')`）。
- 改父配置（新增，每行一个 `<select>`，方案 (a)）：
  - 位置：配置行内、主激活按钮之后、手动排序/操作按钮之前；
    `className="configuration-manager__parent-select"`。
  - `value={config.parent ?? ''}`：值直接来自宿主 `cad_param_list` 的 `ParamConfigRow.parent`，
    不做本地乐观修改。
  - 选项：`''` → `t('configurations.parent_none')`（清除 / 无父配置），加其余配置名
    （排除自身 `config.name`）；若宿主返回的 `config.parent` 不在本次读取的配置集合中
    （陈旧值），额外补一个该名称的选项，避免受控 `select` 显示成别的值。
  - `onChange` → `changeParent(config.name, next === '' ? null : next)` →
    `send(configParentCommand(name, parent), 'configurations.parent_invalid')`：
    走现有 `send` 唯一 `invoke('cad_command')` 漏斗；宿主拒绝原文显示在既有
    `role="alert"` 错误区；成功 `await load()` 重新读取 `cad_param_list` 刷新（不本地改行）。
  - `disabled={documentLabel === null || busy}`：无文档禁用；新增 `busy` 状态在 `send`
    的 `try/finally` 中置位/复位，写入期间禁用该 select（`send` 仍是唯一的写漏斗）。
  - 父配置编辑不改激活配置（不调用 `activate`）、不新开确认对话框、不新增 IPC / storage。
  - 本地构造失败（`configParentCommand` 返回 `null`，例如名称含引号/控制字符）时不发 IPC，
    直接显示 `configurations.parent_invalid`。

## i18n（`crates/cad-ui-core/i18n/{zh-CN,en}.json`，成对）

- 新增：
  - `configurations.edit_parent`：zh `改父配置：{name}` / en `Change parent: {name}`
    （行内 select 的 `aria-label`）。
  - `configurations.parent_invalid`：zh `父配置名称无效。` / en
    `The parent configuration name is invalid.`
- 调整：`configurations.parent_none` 由 `无父配置` / `No parent` 改为
  `（无）` / `(None)`（创建区与行内 select 共用的空选项）。
- 未改：`configurations.parent`（`父配置：{name}` / `Parent: {name}`，行内父链只读展示）、
  `configurations.parent_placeholder`、`configurations.invalid_name`、全部
  `configurations.design_table.*` 与 `configurations.order.*`。
- 两目录键集保持一致；未新增 `configurations.design_table.*` 键。

## CSS

- 新增 `apps/desktop-ui/src/domains/mechanical/mechanical-configuration-parent.css`，
  3 条规则，全部带 `:root[data-domain="mechanical"]` 作用域：
  `.configuration-manager__parent-select`、`:focus-visible`、`:disabled`；
  复用既有 `--line` / `--field` / `--text` / `--text-disabled` / `--focus` token，
  无 `url()` / `@import` / `@media` / 外部资源。

## 测试

- 新增 `apps/desktop-ui/test/config-parent-ui.test.ts`：
  - `configParentCommand` 纯测试：普通名、含空格引号名、`null`→裸 `NONE`、字面
    `NONE`/`none`/`None` → `"NONE"` 等引号形式、`NONE of these`、配置名 `NONE` 保持裸 token、
    空/纯空白/含引号/含控制字符（tab、换行、NUL）→ `null`；生成行通过
    `isDashParametersArgument`。
  - `ConfigurationManager.tsx` 源码断言：创建区 `createConfigCommand(draftName, parent)`；
    行内 `select` 值来自 `config.parent`、`onChange` 调 `configParentCommand(config.name, …)`
    经 `send`/`invoke('cad_command')`、`disabled={documentLabel === null || busy}`、成功
    `await load()` 刷新、仅 `'cad_command'` 一个 `cad_*` 字面量、无 `localStorage`/`fetch`/
    `@tauri-apps`/CJK、相对导入带扩展名。
  - i18n 双目录键与精确文案。
  - CSS 作用域/类名/禁用资源断言。
  - 文件行数门禁（组件、`params.ts`、CSS、测试文件均 ≤1000 行）。
- 既有测试按事实复核（本次未放宽任何断言）：`mechanical-configuration-order.test.ts`
  对 `createConfigCommand(draftName, parent)`、CSS 导入、`'cad_command'` 唯一字面量、
  `configurations.order.*` 键集的断言仍成立；`mechanical-configuration-description.test.ts`
  对 `configDescriptionCommand`、`send`、两套 wire 名的断言仍成立；`design-table.test.ts`
  对 `invoke(PARAM_LIST_COMMAND)` 恰好 2 处、`<DesignTable>` 位置与 `'cad_command'` 唯一
  字面量的断言仍成立。未修改这些既有测试文件。

## 改动文件

- `apps/desktop-ui/src/params/params.ts`
- `apps/desktop-ui/src/domains/mechanical/ConfigurationManager.tsx`
- `apps/desktop-ui/src/domains/mechanical/mechanical-configuration-parent.css`（新）
- `apps/desktop-ui/test/config-parent-ui.test.ts`（新）
- `crates/cad-ui-core/i18n/zh-CN.json`
- `crates/cad-ui-core/i18n/en.json`
- `docs/validation-mechanical-ui-r114-configparentui.md`（本文件）

## 主控验证命令（本 lane **NOT RUN**）

```bash
cd apps/desktop-ui && node --test test/config-parent-ui.test.ts
cd apps/desktop-ui && node --test test/parameters.test.ts test/mechanical-configuration-order.test.ts test/mechanical-configuration-description.test.ts test/design-table.test.ts
cd apps/desktop-ui && npm test && npm run build
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

## 风险点

- 未运行任何 tsc/测试/构建：`ConfigurationManager.tsx` 与 `params.ts` 只经人工静态审阅。
- `configurations.parent_none` 文案改为 `（无）`/`(None)`，创建区空选项文案随之变化（功能不变）。
- `busy` 状态由 `send` 统一驱动，只禁用了新增的行内父配置 select；既有创建/重命名/删除按钮
  的禁用行为未改。
- 行内 select 与行内只读父配置标签并存，信息有重复；未改行布局骨架。
- 父配置链的宿主校验（未知父、环）仍由宿主负责并原文显示，UI 不做预校验。
