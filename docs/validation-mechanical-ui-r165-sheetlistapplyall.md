# 验证记录：机械设计域第 165 轮 — 图纸列表面板“应用到所有图纸”选项（`sheetlistapplyall`）

分支：`solidworks/r165-sheetlistapplyall`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r165-sheetlistapplyall`，基于 main
`cc9750ff6`，含第 164 轮全部工作）。

**本 lane 的编译、测试、check、clippy、前端测试/构建/tsc、截图与门禁脚本全部
NOT RUN**：只编辑了源码、i18n 目录、测试与本文档，所有验证由主控统一运行。运行事实全部
NOT VERIFIED。

## 范围与文件清单

- `apps/desktop-ui/src/domains/drawing/sheet-actions.ts`（113 行）：新增纯 helper
  `sheetFormatApplyCommand(format: string, applyAll: boolean): string | null`。
  用既有 `isSheetFormat` 校验，非 A 系列格式返回 `null`；`applyAll` 为真返回
  `SHEETFORMAT <format> ALL`，为假返回 `SHEETFORMAT <format>`。既有
  `sheetFormatCommand`（`NEWSHEET` 行）不改名、行为不变；两者职责区分（创建新图纸 vs
  迁移既有图纸）。
- `apps/desktop-ui/src/domains/drawing/SheetList.tsx`（409 行）：
  - 新状态 `const [applyAll, setApplyAll] = useState(false)`（默认不勾选）。
  - `drawing-sheet-format` 按钮组内、标题与五个格式按钮之间新增复选框
    `<label className="drawing-sheet-format__apply"><input type="checkbox" checked={applyAll}
    onChange={event => setApplyAll(event.currentTarget.checked)} />{t('drawing.sheet.apply_all')}</label>`；
    复选框名称来自可见 label 文案（catalog 键 `drawing.sheet.apply_all`）。
  - 格式按钮 `aria-label`：勾选时用 `drawing.sheet.format_action_all`
    （`将所有图纸改为 {format}` / `Change every sheet to {format}`），不勾选保持既有
    `drawing.sheet.format_action`（`将活动图纸改为 {format}` / `Change the active sheet to {format}`）；
    两个键均为静态字面量 `t('…')` 调用，供 i18n 静态扫描。
  - 禁用规则：`disabled={applyAll ? layouts.length === 0 : activeSheet === null}` ——
    不勾选保持既有“必须有活动图纸”；勾选后 `SHEETFORMAT … ALL` 不要求活动 paper
    图纸（宿主 r164 在 Model 活动空间也可执行），只要求至少存在一个布局（无布局时宿主会
    以 `drawing.no_sheet` 拒绝，前端直接禁用避免无意义派发）。
  - 派发：`onClick={() => void run(sheetFormatApplyCommand(option, applyAll))}` ——
    走既有唯一 `run`/`cad_command` 漏斗；`null`（非法格式）由 `run` 的既有分支在 IPC 前
    报 `drawing.sheets.name_invalid`；成功/失败提示、`role="alert"` 与
    `cad_status.error`（`layout.`/`drawing.` 前缀）显示均不变。
  - 高亮/当前格式指示不变：`aria-pressed={currentFormat === option}`、
    `is-active` class 与 `drawing.sheet.format_current` 仍只反映宿主报告的**活动图纸**格式；
    勾选“应用到所有图纸”不改变高亮语义。
  - 文件头注释与 `activeSheet` 上方注释更新，说明 ALL 选项及其与活动图纸的关系。
  - 不新增 IPC 通道、存储、命令名；无硬编码 CJK；行数 409 ≤ 1000。
- `crates/cad-ui-core/i18n/zh-CN.json`、`en.json`：新增 2 个键（成对、占位符一致，
  均插在 `drawing.sheet.format_action` 之后）：
  - `drawing.sheet.apply_all`：`应用到所有图纸` / `Apply to all sheets`
  - `drawing.sheet.format_action_all`：`将所有图纸改为 {format}` / `Change every sheet to {format}`
  键总数 11006 → **11008**（两目录相同）。
- `apps/desktop-ui/test/sheet-format-tray.test.ts`：旧源扫描断言按新源码同步：
  - 旧 `aria-label={t('drawing.sheet.format_action', { format: option })}` 断言改为分别断言
    两个键都在源码中（不放宽为不检查）。
  - 旧 `disabled={activeSheet === null}` 断言改为
    `disabled={applyAll ? layouts.length === 0 : activeSheet === null}`。
  - 旧 `onClick={() => void run(\`SHEETFORMAT ${option}\`)}` 与 `` `SHEETFORMAT ${option}` ``
    计数断言改为 `onClick={() => void run(sheetFormatApplyCommand(option, applyAll))}` 与
    `sheetFormatApplyCommand(` 在源码中恰好出现 1 次（代码路径只能经 helper 组行）。
  - catalog 文案测试新增两键的 zh-CN/en 精确值断言。
- `apps/desktop-ui/test/drawing-sheet-apply-all.test.ts`（新，69 行）：
  - helper 行为：`('A4', false)` → `SHEETFORMAT A4`、`('A3', true)` → `SHEETFORMAT A3 ALL`、
    全部 `SHEET_FORMATS` × 两种模式；`sheetFormatCommand('A4'/'A3')` 仍为 `NEWSHEET` /
    `NEWSHEET A3`（两 helper 不混淆）。
  - 非法格式 `''`、`'a4'`、`'a3 all'`、`'A5'`、`'B4'`、`'A4 ALL'`、`'A4 '`、`' A4'`、
    `'SHEETFORMAT'`、`null`、`undefined`、`42` 在两种模式下均返回 `null`。
  - SheetList 源扫描：默认 `useState(false)`、`type="checkbox"`、`checked={applyAll}`、
    `onChange` 写入 `event.currentTarget.checked`、label 用 `drawing.sheet.apply_all`、
    按钮调用 `sheetFormatApplyCommand(option, applyAll)`、disabled 条件、aria-label 条件分支
    （两个键）、`aria-pressed` 仍由 `currentFormat` 决定、onClick 走 helper。
- `apps/desktop-ui/test/pending-copy.test.ts`：`TOTAL_KEYS` 11006 → 11008，测试名同步
  为 `11008-key set`。
- `apps/desktop-ui/test/drawing-sheet-format.test.ts`：不改 —— 已覆盖 `SHEETFORMAT`
  `A3 ALL`/`a3 all`/`A2 aLl`/`a0 ALL` 语法（r164），本轮不新增命令/语法。
- 本文档。
- **未改**：Rust 源码（宿主 r164 已支持 `SHEETFORMAT <格式> ALL`）、`SHEETFORMAT` 语法与
  命令清单、schema/`FORMAT_MINOR`/命令 ID/插件、`drawing` 其它面板、mechanical 其它域、
  其它 i18n 键、`apps/desktop-ui/src/style.css`（新 checkbox 复用既有 flex 行的默认控件
  样式，无自定义 CSS 改动）、依赖/patch。

## 行为摘要

- 默认（不勾选）：与 r164 之前完全一致 —— 仅活动图纸，按钮在无活动 paper 图纸
  （无文档/无图纸/Model 空间活动）时禁用，派发 `SHEETFORMAT <格式>`。
- 勾选：按钮派发 `SHEETFORMAT <格式> ALL`（宿主 r164 语义：全部布局迁移/清理、一步 undo、
  任一布局无标准图框整命令拒绝、空布局 `drawing.no_sheet`、不要求活动空间为 Paper 且不切换
  活动图纸）；`activeSheet === null` 不再禁用，仅 `layouts.length === 0` 时禁用。
- 失败提示/成功路径、面板对 `cad_status.error` 的显示、按钮文本（A4…A0）、切换图纸的
  `SPACE` 派发、行操作（重命名/复制/删除）与“下一张图纸格式”select 均不变。
- 高亮与当前格式句子仍描述活动图纸；勾选后若无活动图纸，`sheetFormat` 通常为 null，
  不高亮任何按钮。

## 边界与风险

- 勾选状态是本地视图状态（不持久化、不进撤销、不写文档）；切换面板/文档后回到默认不勾选。
- 勾选后若活动图纸存在，高亮仍只标活动图纸当前格式，可能与其他图纸实际格式不同 —— 这是
  既有的活动图纸指示语义，本轮按任务要求保持简单，不新建“全部图纸格式一致”的读模型。
- `SHEETFORMAT <格式> ALL` 的“任一布局无框整拒”在 UI 上以 `run`/`cad_status.error` 的
  既有方式逐字显示宿主错误；本轮不预先在面板判断各布局图框完整度（面板不复制宿主判定）。
- 勾选且无任何布局时按钮禁用；若未来宿主允许空布局 ALL 为空成功，需要重新评估该禁用。
- 无 Rust 改动，无须运行 cargo；前端测试为源扫描 + 纯 helper（仓库无 DOM 渲染级测试基建）。
- 未做截图/浏览器验证；checkbox 未新增 CSS，布局依赖既有 `.drawing-sheet-format` flex 行。

## 主控验证命令（全部 NOT RUN）

```text
(cd apps/desktop-ui && node --test test/drawing-sheet-apply-all.test.ts test/sheet-format-tray.test.ts test/sheet-actions.test.ts test/drawing-sheet-format.test.ts test/pending-copy.test.ts)  # NOT RUN
(cd apps/desktop-ui && npm test)                              # NOT RUN（含 tsc）
(cd apps/desktop-ui && npm run build)                         # NOT RUN
python3 scripts/check-i18n.py                                 # NOT RUN（预期 11008 键、两目录一致）
python3 scripts/check-file-size.py                            # NOT RUN
python3 scripts/check-file-naming.py                          # NOT RUN
python3 scripts/check-command-docs.py                         # NOT RUN
python3 scripts/check-fixture-manifest.py                     # NOT RUN
```

所有结论由主控统一运行后补记；本 lane 不声称任何测试/构建/门禁通过。
