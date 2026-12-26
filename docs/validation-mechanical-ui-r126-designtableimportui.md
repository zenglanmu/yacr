# 第 126 轮机械设计域：设计表导入 CSV 行（`designtableimportui`，仅前端 + i18n）

主控验证全部 **NOT RUN**（本 lane 只编辑源码、测试、i18n 与文档，由主控统一运行）。
本 lane **未运行** `cargo test`/`cargo build`/`cargo check`/`npm test`/`npm run build`/`npx tsc`/截图命令，
也未运行任何 `node --test`；改动事实均来自读取源码与 grep 静态计数。

分支：`solidworks/r126-designtableimportui`（基于 main `8947ff480`，含第 125 轮）。
本 lane 只改前端与 i18n；新命令 `DESIGNTABLEIMPORT <path.csv>` 的宿主端实现、命令表、
`argument-commands.ts`、`catalog.ts`、快照与 `draw.kind.designtableimport` 由同轮 lane
`designtableimport` 实现，本 lane 不新增命令名、IPC 通道、Rust 代码或其它面板。

## 改动文件

- `apps/desktop-ui/src/domains/mechanical/design-table.ts`（84 → 100 行）
- `apps/desktop-ui/src/domains/mechanical/DesignTable.tsx`（431 → 466 行）
- `apps/desktop-ui/src/domains/mechanical/mechanical-design-table.css`（229 → 230 行）
- `apps/desktop-ui/test/design-table.test.ts`（788 → 796 行，仅受影响精确计数/断言同步）
- `apps/desktop-ui/test/design-table-import.test.ts`（新文件，238 行）
- `crates/cad-ui-core/i18n/zh-CN.json`、`crates/cad-ui-core/i18n/en.json`
  （`configurations.design_table.*` 27 → 31 键；两目录总键数 11000 → 11004）
- 本文件

未修改 Rust、`argument-commands.ts`、`ui-copy-clean-*`、其它面板、其它 i18n 命名空间、
`catalog.ts`、`command-domains.ts`、`command-text.ts`、`helpers-host-names-a.ts` 与快照。

## 纯 helper（`design-table.ts`）

新增 `export function designTableImportCommand(path: string): string | null`，与
`designTableExportCommand` 同规则：

- `path.trim()` 后为空 → `null`（空串 / 纯空白）；
- trim 后的 token 含任意空白（空格、制表符、换行、回车、NBSP 等，正则
  `[\s\u0000-\u001f\u007f-\u009f]`）或控制字符 → `null`（宿主参数解析器只接收一个不含空白
  的非空 token）；
- 合法 → `DESIGNTABLEIMPORT ${source}`；保留用户输入的大小写与拼写，不额外规范化；
- 不要求 `.csv` 后缀：扩展名/语义校验（文件不可读、CSV 非法、无文档等）全部归宿主，
  宿主拒绝的原文经既有 `role="alert"` 显示；
- 引号、分号等非空白字符不在本地拒绝（路径是整条参数尾，不同于 `-PARAMETERS` 的引号 token 规则）。

## UI 导入行（`DesignTable.tsx`）

- 位置：`.design-table__export` 行之后、共享错误提示 `role="alert"` 之前，
  `<div className="design-table__import">`（结构与 export 行一致）：
  - `<label className="assembly-mates__field design-table__field">` 内 `<span>` 为
    `t('configurations.design_table.import_label')`；
  - 文本输入：`type="text"`、`className="design-table__import-input"`（仅标记，无单独 CSS 规则）、
    `aria-label={t('configurations.design_table.import_label')}`、
    `placeholder={t('configurations.design_table.import_placeholder')}`、`spellCheck={false}`、
    受控 `value={importPath}`、`onChange={event => setImportPath(event.currentTarget.value)}`、
    `disabled={disabled || busy}`；
  - 按钮：`className="assembly-mates__apply-button"`、`disabled={disabled || busy}`、
    `onClick={() => void importTable()}`、文案 `t('configurations.design_table.import_button')`。
- 状态：新增 `const [importPath, setImportPath] = useState('');`（默认空串）；导入成功 **不清空**
  `importPath`（测试断言不存在 `setImportPath('')`）。
- 处理器：
  ```ts
  const importTable = async (): Promise<void> => {
    const command = designTableImportCommand(importPath);
    await run(command, 'configurations.design_table.import_invalid');
  };
  ```
- 复用既有 `run(command, invalidKey = 'configurations.design_table.invalid')`：`command === null` 时
  `setError(t(invalidKey))`（导入传 `import_invalid`）；唯一 `invoke('cad_command', { command })`；
  `if (disabled) return false;` 兜底；非 ack 响应抛出宿主 `error`/`reason`/`message` 原文（无则
  `refused` 文案），错误写入同一 `role="alert"`；成功分支行为未变（清表单表达式 + `onRefresh()` +
  `return true`），导入成功因此由父级重读 `cad_param_list`，**不做乐观状态修改**、不新增 IPC/存储/网络、
  不新增 `onRefresh` 调用点。
- 禁用：导入输入与按钮均 `disabled || busy`（无文档禁用；命令进行中禁用，防重入）。
- 可访问性：`<label>` 包裹输入 + `aria-label` 同一文案键。
- 顶部模块注释补充 import 行说明（导入行在导出行之后，成功保留输入路径）。

## CSS

- `mechanical-design-table.css` 把既有导出规则合并为双选择器（行数 229 → 230）：
  ```css
  :root[data-domain="mechanical"] .design-table__export,
  :root[data-domain="mechanical"] .design-table__import {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: 6px;
    margin-top: 8px;
  }
  ```
- 行内控件复用既有 `.design-table__field` 与 `.assembly-mates__apply-button` 样式；无全局选择器、
  无新颜色变量、无媒体查询/动画/外部资源。

## i18n（两目录成对新增 4 键，27 → 31；总键数 11000 → 11004）

| 键 | zh-CN | en |
|---|---|---|
| `configurations.design_table.import_label` | 导入文件 | Import file |
| `configurations.design_table.import_placeholder` | 文件名.csv | file.csv |
| `configurations.design_table.import_button` | 导入设计表（CSV） | Import design table (CSV) |
| `configurations.design_table.import_invalid` | 导入路径无效：请输入不含空格的文件名。 | The import path is invalid: enter a file name without spaces. |

- `configurations.design_table.hint` 两目录同步追加导入说明（原文其余部分不变）：
  - zh 追加：“导入行可把 CSV 文件导入为设计表（路径为不含空格的单个文件名）。”
  - en 追加：“ The import row imports a CSV file as the design table (the path is a single file name without spaces).”
- TS/TSX 无硬编码中文；占位符 `{param}`/`{config}` 规则未受影响；两目录键集一致（已用只读 python
  解析确认各 11004 键、`configurations.design_table.*` 31 键）。

## 测试

### 新文件 `apps/desktop-ui/test/design-table-import.test.ts`（5 项）

1. 纯 helper：`out.csv`、前后空白 trim、`MyTable.CSV` 大小写保留、`table.txt` 不强制 `.csv`；
   空串、纯空白、多 token、内部空格、制表符、换行、回车、`\u0000`、`\u0007`、`\u007f`、
   `\u0085`、`\u00a0` → `null`。
2. 组件源码：helper 导入、`importPath` state、`importTable` 处理器包含
   `designTableImportCommand(importPath)` 与 `await run(command, 'configurations.design_table.import_invalid')`、
   处理器不直接调用 `onRefresh`/`invoke`、组件唯一 `invoke(` 计数 1、`import_invalid` 调用 1 处、
   `setImportPath(` 仅 1 处且无清空、无 localStorage/fetch、无 CJK、无乐观状态
   （无 `setRows(`/`setConfigurations(`/`setActive(`）；导入行位于 `</fieldset>` 之后、export 行
   `</div>` 之后、`role="alert"` 之前；导入块内单个文本输入（placeholder/aria-label/spellCheck/
   value/onChange）、`disabled={disabled || busy}` 2 处、按钮类/点击/文案、`import_label` 2 处、
   `import_button` 1 处。
3. 模型源码：导出 `designTableImportCommand`、`DESIGNTABLEIMPORT ${source}`；DOM-free/无翻译/
   含无 `enum`/`namespace` 的既有 banned 列表与相对导入 `.ts`/`.tsx` 规则。
4. i18n：两目录键集一致；4 个新键在 zh/en 的精确文案；`configurations.design_table.*` 恰好
   31 键（`tableKeys.length === 31`）；zh/en `hint` 以导入说明结尾。
5. 行数门禁：`DesignTable.tsx`、`design-table.ts`、`mechanical-design-table.css`、
   `design-table-import.test.ts` 均 ≤1000 行。

### `design-table.test.ts` 受影响精确断言同步（旧 → 新）

- `<input` 计数：3 → 4（表单表达式、单元格内联编辑、导出路径、导入路径），注释与断言消息同步。
- `disabled={disabled || busy}` 计数：8 → 10（两处测试各一处：line 413 与 line 500 附近），
  断言消息补 import 输入/按钮。
- `className="assembly-mates__apply-button"` 计数：5 → 6（新增导入按钮）。
- `configurations.design_table.*` 键数：27 → 31（`Object.keys(expected).length === 31`），expected
  新增 4 个 import 键；`hint` 精确文案两目录同步追加导入说明。
- CSS 必需类列表新增 `.design-table__import`；双选择器仍全部以
  `:root[data-domain="mechanical"]` 开头（selectorsOf 逐段检查）。
- 未放宽断言：唯一 `invoke`、无 localStorage/sessionStorage/fetch/XMLHttpRequest、无 CJK、
  无 enum/namespace、相对导入带 `.ts`/`.tsx`、按钮顺序与 `formDisabled` 计数、导出行块断言、
  `export_label`/`export_button` 计数等均保留未改。

## 边界

- 单 token 无空格路径（如 `out.csv`、`/tmp/out.csv`）→ 本地构造 `DESIGNTABLEIMPORT <path>` 并派发；
  宿主接受后走既有 `onRefresh()` 重读 `cad_param_list`，不本地改矩阵/配置列表。
- 空/纯空白/含空格/多 token/控制字符路径 → 本地 `null`，错误文案 `import_invalid`，不发 IPC。
- 无文档 → 输入与按钮禁用；`run` 的 `if (disabled) return false;` 兜底。
- 宿主拒绝（例如文件不可读、CSV 非法、无文档、无文件系统 / `unsupported-runtime: design-table-import`、
  `design-table-import.*` 错误码）→ 宿主 `error`/`reason`/`message` 原文显示在共享 `role="alert"`；
  无原文时显示既有 `refused` 兜底。
- 导入成功保留 `importPath`，再次点击可重复导入同一路径；`run` 成功仍清空覆盖表单的表达式（既有行为）。
- 本 lane 不验证宿主命令是否存在；同轮 `designtableimport` lane 未合并时，前端只会把命令文本送入
  既有 `cad_command`，由宿主按未知/拒绝处理。

## 主控验证命令（本 lane 未运行，全部 NOT RUN）

```bash
cd apps/desktop-ui && node --test test/design-table.test.ts test/design-table-import.test.ts
cd apps/desktop-ui && npm test
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
git diff --check
```

## 风险点

- `DesignTable.tsx` 增长到 466 行、`design-table-import.test.ts` 238 行，均距 1000 行门禁有余量。
- 导入行复用 `.design-table__field`（`flex: 1 1 140px`），窄面板下输入与按钮可能换行；无截图验证（NOT RUN）。
- 本地 helper 不校验 `.csv` 后缀与引号，依赖宿主对 `DESIGNTABLEIMPORT` 参数的最终校验；若宿主与
  前端规则不一致，界面会显示宿主拒绝原文而非本地拦截。
- 同轮 `designtableimport` lane 若改动 `DesignTable.tsx`/`design-table.ts`（按分工约束不应发生），
  需以本实现为准合并；i18n `configurations.design_table.hint` 被两端同时修改的风险需主控合并时核对。
- 新测试未执行；其字符串断言基于当前源码文本编写，若主控运行发现断言串细节偏差需按实际调整。
