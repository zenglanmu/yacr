# 第 107 轮机械设计域：焊件切割清单导出入口（WeldmentPanel CSV 导出）

分支：`solidworks/r107-weldcutexport`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r107-weldcutexport`，基于 main
`2740c4940`，含第 106 轮全部工作）。本文件只记录事实与边界。

**本 lane 的编译、测试、构建、tsc、截图与门禁脚本全部 NOT RUN**：只编辑了源码、测试与
文档，所有验证由主控统一执行。只对两个 i18n JSON 做了 Python `json.load` 语法解析与键集
对比（不是 `scripts/check-i18n.py`）。

## 0. 现状核对（重要）

`WELDCUTLISTEXPORT <path.csv>` 的**命令、会话层实现、前端命令注册、catalog、i18n 与
Drawing Tables 面板入口已在第 95 轮落地并合入 main**（提交 `c3bb028d0`，见
`docs/validation-mechanical-ui-r95-cutlist-export.md`）。本 lane 按第 107 轮任务只补齐
**机械域 `WeldmentPanel`（焊件面板）中的导出入口**，不改动既有命令契约：

- 后端（`crates/cad-app/src/command_id/extended.rs` 的 `WeldCutListExport`、`selector.rs` /
  `selectors_all.rs` / `requires_work_mode.rs`、`app_dispatch.rs` 的具名拒绝）、
  `crates/cad-ui-core/src/session/weldcutlist_export.rs`、`commands/argument_table.rs`、
  `commands/command_table/io.rs`、`point_style/argument_command.rs` 均已存在；
- 前端 `argument-commands.ts`（`WELDCUTLISTEXPORT`）、`command-text.ts`
  （`CASE_PRESERVING_ARGUMENTS`）、`command-domains.ts`（mechanical 唯一）、`catalog.ts`
  （`draw.kind.weldcutlistexport`）与 `domains/drawing/{tables.ts,DrawingTablesPanel.tsx}`
  均已存在；
- 测试 `crates/cad-ui-core/src/session/tests/tests_commands/weldcutlist_export.rs`、
  `apps/desktop-ui/test/weldcutlist-export.test.ts`、
  `apps/desktop-ui/test/drawing-tables-panel.test.ts` 已存在。

本 lane 没有改这些既有文件；如主控的 r107 验收要求改变既有契约（例如把 Work-only 改成
与 `BOMEXPORT` 相同的 Viewer-legal、或把空清单从拒绝改成写表头），需要另行明确，本 lane
未做该行为变更（见 §5 风险）。

## 1. 既有命令语义（对照现状，作为本入口的契约）

- 语法：`WELDCUTLISTEXPORT <path.csv>`。trim 后的整段余串是路径（可含空格、保留大小写）；
  路径为空、含 NUL、或扩展名不是 `.csv`（大小写不敏感）→ 写前以
  `weldcutlistexport.path: ...` 拒绝。
- 数据源：`cad_app::weldment_cut_rows(&session.weldment_members, &drawing)`，与纸面
  `WELDCUTLIST` 表同源（profile 名或 `SQUARE <size>` 分组，长度累加源 LINE 的 3D 长度，
  数量为成员数；源 LINE 缺失的成员跳过）。
- CSV：RFC 4180（共享 `bom_export::push_record`），记录以 CRLF 结束，UTF-8 无 BOM。
  列固定为 `ITEM,SECTION,LENGTH,QTY`：
  - `ITEM`：1 起的行序号；
  - `SECTION`：`WeldmentCutRow::section`；
  - `LENGTH`：`format!("{:.3}", row.length)`；
  - `QTY`：`WeldmentCutRow::quantity`。
- 拒绝码（写前）：无图纸 / 无焊件成员 / 无可派生行 →
  `weldcutlistexport.no_cutlist: ...`（**不允许导出空表**；与纸面表需有行一致）。
- 权限：`authorize(CommandId::Extended(ExtendedCommandId::WeldCutListExport))`，
  **Work-only**（Viewer/只读在派生与写入前拒绝；`requires_work_mode.rs` 与测试
  `weldcutlistexport_is_work_only` 固定）。
- 文件通道：`HostResources::write_named_file`；无文件系统运行时 →
  `unsupported-runtime: weld-cutlist-export (this carrier has no writable filesystem)`；
  其它失败 → `weldcutlistexport.write_failed: <path>: <reason>`。
- 成功：`record_command("WELDCUTLISTEXPORT")`，状态行
  `WELDCUTLISTEXPORT: wrote N bytes of CSV to <path>; the drawing was not modified`；
  不打开事务、不 bump revision、不写撤销、不改文档。
- 裸 IPC（只有 selector、无文本）：`app_dispatch.rs` 返回具名拒绝
  `weldcutlistexport.needs_path: ...`（不伪造路径、不写文件）。

## 2. 本轮改动（机械 WeldmentPanel 导出入口）

### 2.1 `apps/desktop-ui/src/domains/mechanical/weldment.ts`

- 末尾复用 Drawing Tables 的同一路径构建器（不复制 `.csv` 规则）：
  ```ts
  export {
    weldCutListExportCommand,
    weldCutListExportPathValid,
  } from '../drawing/tables.ts';
  ```
  与同文件既有的 `weldSymbolCommand` re-export 同型。`weldCutListExportPathValid` /
  `weldCutListExportCommand` 仍是 `domains/drawing/tables.ts` 中的唯一实现：
  trim、非空、拒绝控制字符（`\u0000-\u001f\u007f-\u009f`）、`.csv` 大小写不敏感。

### 2.2 `apps/desktop-ui/src/domains/mechanical/WeldmentPanel.tsx`

- 面板头部注释由“Six”更新为“Seven”，列出只读 `WELDCUTLISTEXPORT <path.csv>`。
- 新增本地状态 `exportPath`（`useState('')`，默认空，不伪造路径）。
- 派生 `const cutExport = weldCutListExportCommand(exportPath);`。
- 面板末尾（型材库区之后、错误提示之前）新增 section（复用既有 CSS 类，未改 CSS）：

  | 元素 | 内容 |
  |---|---|
  | `<fieldset>` | `className="weldment-panel__section"`，`disabled={locked}`（无文档或 busy 禁用） |
  | legend | `t('weldment.panel.cutexport.heading')` |
  | hint | `t('weldment.panel.cutexport.hint')` |
  | label + input | `t('weldment.panel.cutexport.path')`；`value={exportPath}`；`placeholder={t('weldment.panel.cutexport.placeholder')}`；`aria-label` 同 path；`onChange` 只改本地 state |
  | button | `t('weldment.panel.cutexport.apply')`；`onClick={() => void run(cutExport, 'weldment.panel.cutexport.invalid')}` |

- 复用面板既有 `run(command, invalidKey)`：先 `hasDocument` 检查，`command === null` 时以
  `t(invalidKey)` 本地拒绝（不发 IPC），合法时走既有唯一
  `invoke('cad_command', { command })` 漏斗，宿主拒绝原文进入 `role="alert"`。
- **不新增** 文件选择器/文件对话框、IPC、storage、CSS 或 success 本地结果；面板仍只有
  1 处 `invoke(`。

### 2.3 i18n（两目录成对新增 6 键；键集一致）

`crates/cad-ui-core/i18n/{zh-CN,en}.json`：

| 键 | en | zh-CN |
|---|---|---|
| `weldment.panel.cutexport.heading` | Export cut list (CSV) | 导出切割清单（CSV） |
| `weldment.panel.cutexport.hint` | `WELDCUTLISTEXPORT <path.csv>` 说明（同源行、文件通道、不改文档、宿主拒绝原样显示） | 对应中文说明 |
| `weldment.panel.cutexport.path` | CSV destination | CSV 目标路径 |
| `weldment.panel.cutexport.placeholder` | `/tmp/cutlist.csv` | `/tmp/cutlist.csv` |
| `weldment.panel.cutexport.apply` | Export cut list | 导出切割清单 |
| `weldment.panel.cutexport.invalid` | Enter a destination path ending in .csv. | 请输入以 .csv 结尾的目标路径。 |

TS/TSX 未新增中文字符串。新增键都属于 `weldment.panel.*`，被
`mechanical-weldment-panel.test.ts` 的“catalog 面板键 ↔ 源码引用”集合核对覆盖；不新增
Help Center 键/条目，不改命令计数。

### 2.4 测试更新（`apps/desktop-ui/test/mechanical-weldment-panel.test.ts`）

- 导入机械 helper re-export 的 `weldCutListExportCommand`；新增纯函数用例（空格路径、
  大小写保留、`.csv` 大小写不敏感、空/非 `.csv`/控制字符/NUL 拒绝）。
- 既有“one cad_command funnel”用例同步：builder 列表加入
  `weldCutListExportCommand(exportPath)`；`useState('')` 列表加入
  `exportPath/setExportPath`；`disabled={locked}` 计数 6 → 7；断言
  `run(cutExport, 'weldment.panel.cutexport.invalid')`；`weldmentPanelInvalidKey(` 计数仍为
  8（导出使用字面 key 传给 `run`，不新增映射项）。
- 既有 section 用例的列表加入 `cutexport`。
- 新增“cut-list export section validates the path locally before the one command funnel”
  源码断言用例：cutExport 计算、各 i18n 键引用、本地校验先于 IPC、单 `invoke(`、无
  `type="file"`/文件选择器、无 storage/`@tauri-apps`、7 个 disabled fieldset、helper
  模块无 `invoke(` 且无 CJK。
- 既有双语用例追加 6 个新键的 en/zh 精确/模式断言。
- 既有行数上限用例自动覆盖新行数（WeldmentPanel.tsx 403 行、weldment.ts 200 行、
  mechanical-weldment-panel.test.ts 617 行，均 ≤1000）。

## 3. 本轮不改动 / 不新增

- 不改 `argument-commands.ts`（993 行，已有 `WELDCUTLISTEXPORT` 与 `BOMEXPORT` 同型语法、
  `requiresArgument` 未设置）、`command-domains.ts`、`catalog.ts`、`command-text.ts`。
- 不改后端任何 Rust 文件、不改 manifest / 依赖 / patch、不改 `plugins/*`（含
  `plugins/ai-agent` 所有权镜像）。
- 无 schema / `.ymodel` minor / 新持久化表；导出只读。

## 4. 证据边界（全部 NOT RUN）

- 本 lane **未运行** `cargo test`/`cargo check`/`cargo build`/`npm test`/`npm run build`/
  `npx tsc`/截图/门禁脚本，所有结论均为代码与测试源码层面的设计事实，**未验证通过**。
- `weldment.panel.cutexport.*` 的 i18n 文件只做了 Python `json.load` 语法与键集检查；
  `scripts/check-i18n.py`、前端 `tsc` 与 Node 测试 **NOT RUN**。
- 真实文件对话框/文件选择器不在本轮范围：目标路径是命令行式类型化参数；
  `dom-canvas` 只读查看器没有编辑/导出路由，不能到达该命令。
- 真实文件系统写入、无文件系统运行时的 `unsupported-runtime: weld-cutlist-export` 行为
  由既有 session 单测（fake `HostResources`）契约描述，本轮 **NOT RUN**，不能宣称已通过；
  Windows/macOS/Android/Web 的路径/文件通道运行时 **NOT VERIFIED**。
- 未运行真实 UI 渲染，面板视觉布局/像素证据 **NOT VERIFIED**。
- 命令、会话层与 Drawing Tables 面板入口是第 95 轮已合入实现的既有事实；本文件不重复
  宣称其运行验证结果。

## 5. 风险 / 不确定点

- **权限差异**：既有 `WELDCUTLISTEXPORT` 为 Work-only（`requires_work_mode.rs` 与
  `weldcutlistexport_is_work_only` 测试固定），而 `BOMEXPORT` 不是 Work-only（Viewer-legal）。
  本 lane 按 r95 既有契约保持不变；若主控希望改成与 `BOMEXPORT` 一致，需要同时改
  `requires_work_mode.rs`、`extended_vocabulary.rs` 期望表、`weldcutlist_export.rs` 测试与
  r95 文档，本 lane 未做。
- **空清单**：既有契约拒绝（`weldcutlistexport.no_cutlist`），不写只含表头的 CSV；本 lane
  的面板入口沿用宿主拒绝原文显示，不本地预判行数。
- **面板需要已打开的图纸与焊件成员**：`weldcutlist_export_csv` 要求 `controller.drawing()`
  存在且 `weldment_cut_rows` 非空；只有焊件成员而没有工程图（`MAKEDRAWING`）的文档会被宿主
  以 `weldcutlistexport.no_cutlist: no drawing is open; ...` 拒绝，面板显示原文。
- 新测试与既有测试都在本轮 **未运行**；若主控的 `tsc` 暴露类型或导入问题，优先检查
  `weldCutListExportCommand` 的 re-export 路径与 `mechanical-weldment-panel.test.ts` 的
  新增断言。
- 未改共享台账（`docs/mechanical-command-target.md`、`docs/compatibility.md`、`AGENTS.md`），
  避免与并行 lane 冲突；主控可按需补记。

## 6. 供主控运行的验证命令

```bash
# Rust 契约（既有命令，本轮未改但应回归）
cargo test -p cad-ui-core weldcutlistexport --locked
cargo test -p cad-ui-core command_normalization_covers_every_variant --locked
cargo test -p cad-ui-core every_extended_variant_has_one_table_row_and_normalizes --locked
cargo test -p cad-ui-core extended_table_rows_are_exactly_the_all_set --locked
cargo test -p cad-ui-core the_snapunit_grammar_is_the_documented_one_and_reuses_the_argument_machinery --locked
cargo check -p cad-app -p cad-ui-core --all-targets --locked

# 前端（本 lane 改动集中在机械焊件面板）
cd apps/desktop-ui
node --test test/mechanical-weldment-panel.test.ts \
  test/weldcutlist-export.test.ts test/drawing-tables-panel.test.ts \
  test/zoom-argument.test.ts test/point-display-sysvar.test.ts \
  test/zoom-window-previous.test.ts
npm test
npm run build
cd ../..

# 门禁
python3 scripts/check-i18n.py
python3 scripts/check-command-docs.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
cargo fmt --all -- --check
```

## 7. 本轮改动文件

- `apps/desktop-ui/src/domains/mechanical/WeldmentPanel.tsx`
- `apps/desktop-ui/src/domains/mechanical/weldment.ts`
- `apps/desktop-ui/test/mechanical-weldment-panel.test.ts`
- `crates/cad-ui-core/i18n/en.json`
- `crates/cad-ui-core/i18n/zh-CN.json`
- `docs/validation-mechanical-ui-r107-weldcutexport.md`（本文件）
