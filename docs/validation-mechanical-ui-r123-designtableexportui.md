# 第 123 轮机械设计域：设计表导出 CSV 行（`designtableexportui`，仅前端）

主控验证全部 **NOT RUN**（本 lane 只编辑源码、测试、i18n 与文档，由主控统一运行）。
例外说明：本 lane 仅运行了只读静态脚本 `python3 scripts/check-i18n.py`，退出码 0，输出
`i18n OK: 10998 keys, 2 catalogs, keys/placeholders consistent, Rust + React static key references resolve, no hardcoded CJK in non-test Rust UI code or React TS/TSX source`。
`cargo test`/`cargo build`/`cargo check`/`npm test`/`npm run build`/`tsc`/截图命令 **未运行**。

分支：`solidworks/r123-designtableexportui`（基于 main `dc49335f6`，含第 122 轮）。
本 lane 只改前端与 i18n；`DESIGNTABLEEXPORT <path.csv>` 的宿主端命令、命令表、`argument-commands.ts`
与快照测试由同轮 lane `designtableexport` 实现，本 lane 不新增命令名、IPC 通道、Rust 代码或其它面板。

## 改动文件

- `apps/desktop-ui/src/domains/mechanical/design-table.ts`（68 → 84 行）
- `apps/desktop-ui/src/domains/mechanical/DesignTable.tsx`（392 → 431 行）
- `apps/desktop-ui/src/domains/mechanical/mechanical-design-table.css`（221 → 229 行）
- `apps/desktop-ui/test/design-table.test.ts`（676 → 788 行）
- `crates/cad-ui-core/i18n/zh-CN.json`、`crates/cad-ui-core/i18n/en.json`（`configurations.design_table.*` 23 → 27 键，两目录各 10994 → 10998 总键）
- 本文件

## 纯 helper（`design-table.ts`）

新增 `export function designTableExportCommand(path: string): string | null`：

- `path.trim()` 后为空 → `null`（空串 / 纯空白）；
- trim 后的 token 含任意空白（空格、制表符、换行、回车、NBSP 等，正则 `[\s\u0000-\u001f\u007f-\u009f]`）
  或控制字符 → `null`（宿主参数解析器只接收一个不含空白的非空 token）；
- 合法 → `DESIGNTABLEEXPORT ${destination}`；保留用户输入的大小写与拼写，不额外规范化；
- 不要求 `.csv` 后缀：扩展名/语义校验（空配置、无文档、不可写路径、无文件系统等）全部归宿主，
  宿主拒绝的原文经既有 `role="alert"` 显示。若同一路径不含空白但宿主拒绝，错误原样呈现；
- 引号、分号等非空白字符不在本地拒绝（本命令的路径是整个参数尾，不同于 `-PARAMETERS` 的引号 token 规则）。

## UI 导出行（`DesignTable.tsx`）

- 位置：覆盖表单 `</fieldset>` 之后、共享错误提示 `role="alert"` 之前，`<div className="design-table__export">`：
  - `<label className="assembly-mates__field design-table__field">` 内 `<span>` 为
    `t('configurations.design_table.export_label')`；
  - 文本输入：`type="text"`、`className="design-table__export-input"`（仅标记，无单独 CSS 规则）、
    `aria-label={t('configurations.design_table.export_label')}`、
    `placeholder={t('configurations.design_table.export_placeholder')}`、`spellCheck={false}`、
    受控 `value={exportPath}`、`onChange={event => setExportPath(event.currentTarget.value)}`、
    `disabled={disabled || busy}`；
  - 按钮：`className="assembly-mates__apply-button"`、`disabled={disabled || busy}`、
    `onClick={() => void exportTable()}`、文案 `t('configurations.design_table.export_button')`。
- 状态：新增 `const [exportPath, setExportPath] = useState('');`（默认空串）；导出成功 **不清空**
  `exportPath`，便于同一目标重复导出（测试断言不存在 `setExportPath('')`）。
- 处理器：
  ```ts
  const exportTable = async (): Promise<void> => {
    const command = designTableExportCommand(exportPath);
    await run(command, 'configurations.design_table.export_invalid');
  };
  ```
- `run` 签名扩展为 `async (command: string | null, invalidKey = 'configurations.design_table.invalid'): Promise<boolean>`：
  `command === null` 时 `setError(t(invalidKey))`；既有调用沿用默认 `invalid` 键，导出调用传入
  `export_invalid`。`run` 仍唯一 `invoke('cad_command', { command })`；`if (disabled) return false;`
  兜底；非 ack 响应抛出宿主 `error`/`reason`/`message` 原文（无则 `refused` 文案），错误写入同一
  `role="alert"`；成功分支行为未变（清表单表达式 + `onRefresh()` + `return true`），导出成功因此仍由
  父级重读 `cad_param_list`，不乐观修改状态、不新增 IPC/存储/网络、不新增 `onRefresh` 调用点。
- 禁用：按钮与输入均 `disabled || busy`（无文档禁用；命令进行中禁用，防重入）。
- 可访问性：`<label>` 包裹输入 + `aria-label` 同一文案键；无 `min`/`step`。

## CSS

- `mechanical-design-table.css` 新增 1 条机械作用域规则：
  `:root[data-domain="mechanical"] .design-table__export { display:flex; flex-wrap:wrap; align-items:flex-end; gap:6px; margin-top:8px; }`。
- 行内控件复用既有 `.design-table__field` 与 `.assembly-mates__apply-button` 样式；无全局选择器、
  无新颜色变量、无媒体查询/动画/外部资源。

## i18n（两目录成对新增 4 键，23 → 27）

| 键 | zh-CN | en |
|---|---|---|
| `configurations.design_table.export_label` | 导出文件 | Export file |
| `configurations.design_table.export_placeholder` | 文件名.csv | file.csv |
| `configurations.design_table.export_button` | 导出设计表（CSV） | Export design table (CSV) |
| `configurations.design_table.export_invalid` | 导出路径无效：请输入不含空格的文件名。 | The export path is invalid: enter a file name without spaces. |

- `configurations.design_table.hint` 两目录同步追加：
  zh “面板底部的导出行可把设计表导出为 CSV 文件（路径为不含空格的单个文件名）。”；
  en “ The export row at the bottom exports the design table to a CSV file (the path is a single file name without spaces).”
  （原文其余部分不变）。
- TS/TSX 无硬编码中文；占位符 `{param}`/`{config}` 规则未受影响。

## 测试（`apps/desktop-ui/test/design-table.test.ts`）

新增：

1. 纯 helper 测试 `designTableExportCommand builds one whitespace-free DESIGNTABLEEXPORT path token`：
   `out.csv`、前后空白 trim、`MyTable.CSV` 大小写保留；空串、纯空白、多 token、内部空格、制表符、
   换行、回车、`\u0000`、`\u0007`、`\u007f`、`\u0085`、`\u00a0` → `null`。
2. 组件测试 `DesignTable adds an export row that dispatches DESIGNTABLEEXPORT through the same funnel`：
   helper 导入与调用、`run(command, 'configurations.design_table.export_invalid')`、唯一 `invoke(` 计数、
   处理器不直接调 `onRefresh`/`invoke`、`setExportPath(` 仅 1 处（输入 onChange）、不清空路径、导出行
   位于 `</fieldset>` 之后且 `role="alert"` 之前、单个文本输入（placeholder/aria-label/spellCheck/value/
   onChange）、输入与按钮各 1 处 `disabled={disabled || busy}`、按钮类/点击/文案、`export_label` 2 处、
   `export_button` 1 处、无 CJK/无 localStorage/无 fetch。
3. 模型测试新增 `export function designTableExportCommand(` 断言；CSS 测试必需类列表新增
   `.design-table__export`；catalog 测试 expected 新增 4 键 + hint 新文案 + 显式
   `Object.keys(expected).length === 27`，既有精确键集循环继续断言两目录 `configurations.design_table.*`
   恰好等于 expected 集合。

既有精确断言同步（旧 → 新）：

- `<input` 计数：2 → 3（表单表达式、单元格内联编辑、导出路径）
- `disabled={disabled || busy}` 计数：6 → 8（两处测试各一处断言；新增导出输入与导出按钮）
- `className="assembly-mates__apply-button"` 计数：4 → 5（新增导出按钮）
- `const run = async (command: string | null): Promise<boolean> => {` 精确串 → 多行签名分项断言
  （`const run = async (`、`command: string | null,`、`invalidKey = 'configurations.design_table.invalid',`、
  `): Promise<boolean> => {`）
- `setError(t('configurations.design_table.invalid'));` → `setError(t(invalidKey));`；
  `t('configurations.design_table.invalid')` 精确调用断言 → `invalidKey = 'configurations.design_table.invalid'`
  默认参数断言
- `configurations.design_table.*` 键数：23 → 27；hint 精确文案同步
- 行数门禁断言覆盖的文件行数更新为上述新行数（均 ≤1000）
- 未放宽断言：唯一 `invoke`、无 localStorage/sessionStorage/fetch/XMLHttpRequest、无 CJK、无
  enum/namespace、相对导入带 `.ts`/`.tsx`、`invoke(` 计数单漏斗、按钮顺序与 `formDisabled` 计数等均保留。

## 边界

- 单 token 无空格路径（如 `out.csv`、`/tmp/out.csv`）→ 本地构造 `DESIGNTABLEEXPORT <path>` 并派发；
  宿主接受后走既有 `onRefresh()`，不本地改矩阵。
- 空/纯空白/含空格/多 token/控制字符路径 → 本地 `null`，错误文案 `export_invalid`，不发 IPC。
- 无文档 → 输入与按钮禁用；`run` 的 `if (disabled) return false;` 兜底。
- 宿主拒绝（例如路径不可写、缺失目录、`.csv` 语义拒绝、无配置、无文件系统）→ 宿主 `error`/`reason`/
  `message` 原文显示在共享 `role="alert"`；无原文时显示既有 `refused` 兜底。
- 导出成功保留 `exportPath`，再次点击可重复导出同一路径；`run` 成功仍清空覆盖表单的表达式（既有行为）。
- 本 lane 不验证宿主命令是否存在；同轮 `designtableexport` lane 未合并时，前端只会把命令文本送入
  既有 `cad_command`，由宿主按未知/拒绝处理。

## 主控验证命令（本 lane 未运行，全部 NOT RUN，除上文 `check-i18n.py`）

```bash
cd apps/desktop-ui && node --test test/design-table.test.ts
cd apps/desktop-ui && npm test
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
git diff --check
```

## 风险点

- `run` 签名由单参改为带默认值的双参；除本文件内调用与 `design-table.test.ts` 的精确断言已同步外，
  若同轮其它 lane 也在改 `DesignTable.tsx`（按分工约束不应发生），需以本实现为准合并。
- 本地 helper 不校验 `.csv` 后缀与文件名引号，依赖宿主对 `DESIGNTABLEEXPORT` 参数的最终校验；
  若宿主与前端规则不一致，界面会显示宿主拒绝原文而非本地拦截。
- 导出行复用 `.design-table__field`（`flex: 1 1 140px`），窄面板下输入与按钮换行；无截图验证（NOT RUN）。
