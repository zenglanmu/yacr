# 机械设计域 UI / 能力复刻第 116 轮 lane `sheetformatpolish`（2026-12-26）

工作树：`/home/zenglanmu/sources/rust/yacr-worktrees/r116-sheetformatpolish`，分支
`solidworks/r116-sheetformatpolish`（基于 main `1c811a859`，含第 115 轮全部工作）。

本轮两项收尾：

- **A（Rust）**：`LAYOUTMERGE` 合并并删除源 layout 后，在同一批次/同一撤销步内按新的
  layout 顺序维护剩余图纸标题栏的 `SHEET n/N` 页码（复用 `renumber_sheet_titles`）。
- **B（前端）**：Drawing 托盘的图纸区新增“图纸格式”一行，5 个 A 系列按钮
  （`A4` `A3` `A2` `A1` `A0`）经既有 `run`/`cad_command` 单一漏斗派发第 115 轮已有命令
  `SHEETFORMAT <fmt>`；不改 Rust 命令、ribbon、帮助中心或其它面板，不新增 IPC /
  localStorage / 命令名。

无 schema / `.ymodel` minor 变更，无新依赖 / patch。

## A. `LAYOUTMERGE` 后维护 `SHEET n/N`

### A.1 决策（读源码得出，非推测）

`crates/cad-app/src/app_layout/layout_command.rs` 的 `LayoutPayload::Merge` 分支：

- 取参：`resolve_layout_name(&drawing, source/target)` 解出 `source_id`/`target_id`；
  `source_id == target_id` 先返回 `layoutmerge.same_layout`（未知名字是既有的
  `layout.unknown`）。
- 写什么：把 `SpaceId::Paper(source_id)` 的全部实体移到 `SpaceId::Paper(target_id)`
  （改 `space`，保留 id / 几何），并在同一 `apply_drawing_changes_with_blocks_display_layers_and_layouts`
  批次里删除源 layout 行（`layout_changes = &[(source_id, None)]`）。
- 因此 **layout 数量从 N 变 N-1**，`SHEET n/N` 的 `n`（位置）与 `N`（总数）都会过期。
  目标 layout 保留自己的 id（`layouts()` 是 `BTreeMap<LayoutId, Layout>` 的 `values()`，
  即按 LayoutId 升序 = 页签顺序），所以剩余 layout 的新位置是“删除源行后的 id 顺序”。
- 既有 `layoutmerge.applied` 诊断与 `outcome.objects`（= 被移动的纸张实体 id）语义保持
  不变；本轮**不新增**诊断码（重编号是否有变化由最终 TEXT 内容体现）。

### A.2 实现（同批 / 同撤销）

在 `layout_command.rs` 的 `Merge` 分支（文件现 649 行，≤1000）：

1. 先算出被移动实体移动后的形态 `moved_after`（只改 `space`）。
2. 取 `remaining_layouts = candidate.layouts().filter(id != source_id).map(id)`
   （按 id 顺序）。
3. 为让页码重写看到**合并后**的纸张内容（目标 layout 里此时同时有自己与源图纸的标题
   TEXT），在 scratch 克隆 `probe` 上用同一批次形状执行一次合并（同一 `transaction`，
   其 revision 不发布、不进 history）；随后调用既有
   `crate::drawing_title::renumber_sheet_titles(&probe, &remaining_layouts)`。
4. 把重编号补丁折进真实写入：若被改写的 TEXT 正好是被移动的行（`moved_after` 中存在同
   id），则用重编号后的 `after` 替换该移动行（`space` 变更 + 文本改写成为**一条**
   entity change，避免 `apply_drawing_changes_*` 的“同一实体改两次”`Invariant`）；
   否则作为额外 entity change 加入同一 `entity_changes`。
5. 真实 `candidate` 只调用一次 `apply_drawing_changes_with_blocks_display_layers_and_layouts`
   → **一次 revision、一个 `ChangeSet`、一个 undo 记录**（label 仍 `layoutmerge`）。
6. undo 记录：被移动实体的补丁仍是 `before=原 paper/源空间旧文本`、`after=目标空间/新文本`；
   未被移动但被重编号的 TEXT（例如目标自己的标题）追加 `before/after` 补丁，撤销时恢复旧
   页码；`layout_patches` 仍只有 `layout_patch(source_id, before_row, None)`。
7. `outcome.objects` 仍只含被移动的纸张实体；`moved_count` 取 `objects.len()`，不再受额外
   重编号补丁计数影响。
8. 失败路径不变且**零写入**：`layoutmerge.same_layout`、未知 layout 都在克隆/probe/事务写入
   前拒绝；probe 若拒绝（如层锁）也直接返回错误，真实 `candidate` 未发布。

### A.3 重编号 helper 边界（按 `drawing_title.rs` 实际行为）

- `renumber_sheet_titles` 对每个 layout 用 `field_entity(layout, Sheet)`：在**该 layout 的
  paper 空间**按 `EntityId` 升序（`entities()` 是 `BTreeMap` 的 `values()`）找**第一个**位于
  `Sheet` 锚点（锚点按该 layout 当前图框宽度 `sheet_size`，缺图框回退 A4，容差 `1e-6`）的
  TEXT。
- 只重写形如 `SHEET <digits>/<digits>` 的默认文本；自定义文本（`CUSTOM`、`SHEET A/B`、
  `SHEET 1/2 EXTRA` 等）原样跳过；layout 没有该锚点 TEXT 则跳过、不伪造新文本。
- **合并后同一 layout 可能有两套标题 TEXT**（目标自己的 + 被移入的源标题；同格式时锚点相同）：
  只有 id 较小的那一条会被改写，另一条旧页码**原样保留**。因为 `MAKEDRAWING`/`NEWSHEET`
  分配单调递增的 id，通常目标自己的标题 id 更小：把 `Sheet2` 并入 `Sheet1` 时 `Sheet1` 的
  标题被改为新页码，`Sheet2` 移入的标题仍是旧 `SHEET 2/2`；把较早的 `Sheet1` 并入较晚的
  `Sheet2` 时，移入的 `Sheet1` 标题 id 更小，成为第一个锚点命中而被改写，`Sheet2` 自己的
  标题保持旧值。两种方向均有契约测试覆盖（见 A.4）。

### A.4 新增测试：`crates/cad-app/src/tests/drawing/layout_merge_numbers.rs`

文件 450 行；已在 `crates/cad-app/src/tests/drawing/mod.rs` 按字母序注册
`mod layout_merge_numbers;`。

1. `layoutmerge_two_sheets_renumber_to_one_of_one_and_undo_restores` — 两张 A4 图纸
   `SHEET 1/2`/`SHEET 2/2`，把 Sheet2 并入 Sheet1 → 只剩 Sheet1 且 `SHEET 1/1`；Sheet1 标题
   实体 id 不变；移入的 Sheet2 标题仍 `SHEET 2/2`；诊断恰为 `layoutmerge.applied`；revision +1、
   undo +1；undo 恢复 2 个 layout / `SHEET 1/2`+`SHEET 2/2` / 移入标题回到 Sheet2 空间 /
   revision +2；redo 回到合并后的 1 张 `SHEET 1/1`。
2. `layoutmerge_three_sheets_keep_layout_order_numbers` — 三张 `SHEET 1/3`/`2/3`/`3/3`，把
   Sheet3 并入 Sheet1 → 剩 `[Sheet1, Sheet2]`（id 顺序）且 `SHEET 1/2`+`SHEET 2/2`；
   `SHEET 3/3` 移入标题行原样保留；undo 恢复三张与 `1/3`/`2/3`/`3/3`。
3. `layoutmerge_earlier_sheet_into_later_rewrites_only_the_first_anchor` — 把 Sheet1 并入 Sheet2
   → 只剩 Sheet2，移入的较早标题（id 更小）成为第一锚点并被改成 `SHEET 1/1`，Sheet2 自己的
   标题保持 `SHEET 2/2`；undo 恢复 2 张与 `1/2`/`2/2` 及两行旧文本。
4. `layoutmerge_keeps_custom_titles_verbatim` — （a）目标标题改为 `CUSTOM` 后合并，自定义文本
   不被重写，移入源标题保持 `SHEET 2/2`；（b）源标题改为 `SHEET A/B` 后并入，目标自己的
   默认标题被改为 `SHEET 1/1`，自定义文本保持 `SHEET A/B`。
5. `layoutmerge_skips_layouts_without_a_title_block` — 手工两张无标准框 layout（Manual1 带
   陈旧 `SHEET 9/9` 锚点文本、Manual2 无标题栏），合并后 Manual1 的陈旧默认页码被更正为
   `SHEET 1/1`；缺锚点不报错、不造文本。
6. `layoutmerge_same_layout_refusal_writes_nothing_and_keeps_numbers` — 带真实标题的两张图纸
   上 `Sheet1` 并入 `Sheet1` → `layoutmerge.same_layout`，revision / undo depth / layout 表 /
   页码全部不变。

既有 `crates/cad-app/src/tests/layout_commands*` 测试：`grep -n "SHEET\|sheet_text\|title"`
未发现任何对旧页码或合并后标题的断言（唯一命中是 `persistence: untitled` 的无关行）；
既有 `layoutmerge_moves_entities_and_deletes_the_source_in_one_undo_step` 的夹具无标题 TEXT，
重编号为空列表，其诊断断言（恰 `["layoutmerge.applied"]`）、revision、undo/redo 断言保持有效，
无需同步。`sheet_numbers.rs`（685 行）未改。

## B. 前端 Drawing 托盘图纸格式入口

### B.1 组件与交互

- 目标文件 `apps/desktop-ui/src/domains/drawing/SheetList.tsx`（`DrawingSheetsBody`，372 行），
  由 `src/domains/ui/tray-body.tsx` 挂载；接线入口是既有 `useShell()` 的 `cad_status.layouts`
  （`layoutTabsOf`）与 `activeSpaceOf`，派发走既有 `run` → `invoke('cad_command', { command })`
  单一漏斗。
- 在图纸工具栏下方新增一行：

  ```tsx
  <div className="drawing-sheet-format" role="group" aria-label={t('drawing.sheet.format')}>
    <span className="drawing-sheet-format__label">{t('drawing.sheet.format')}</span>
    {SHEET_FORMATS.map(option => (
      <button
        key={`sheet-format:${option}`}
        type="button"
        className="drawing-sheet-format__button"
        aria-label={t('drawing.sheet.format_action', { format: option })}
        disabled={activeSheet === null}
        onClick={() => void run(`SHEETFORMAT ${option}`)}
      >
        {option}
      </button>
    ))}
  </div>
  ```

- `activeSheet = layouts.find(layout => layout.id === activeId) ?? null`：`activeId` 来自
  `activeSpaceOf(shell.status)`，非 paper 或无图纸时都是 `null`。**无活动图纸（含无文档、
  无图纸、当前在 Model）时 5 个按钮整体 `disabled`**；带活动图纸时点击派发
  `SHEETFORMAT A4|A3|A2|A1|A0`。
- 不本地乐观改状态：布局列表仍每次从 `cad_status.layouts` 派生；成功/失败后的刷新由宿主
  `cad_status` 变化驱动的既有重渲染完成，无新 store/IPC/localStorage/sessionStorage。
- 错误显示：`run` 沿用面板既有 catch → 本地 `role="alert"` 原文；同时把“队列化 native 载体
  通过 `cad_status.error` 报告的拒绝”的展示前缀从仅 `layout.` 扩为
  `layout.` 或 `drawing.`（`SHEETFORMAT` 拒绝码为 `drawing.no_sheet` /
  `drawing.sheet_frame_missing` / `drawing.sheet_format_payload`），以保证拒绝原文也在面板内
  显示。无本地文案改写。
- 可访问性：沿用现有按钮模式，`aria-label` 用占位键 `drawing.sheet.format_action` + 格式；
  CSS 提供 `:focus-visible` 轮廓；`role="group"` + 行标题。
- 面板原有的“新建图纸格式 `<select>` + `+`”保持不变（它只决定 `NEWSHEET` 的格式），与新的
  “图纸格式”按钮行语义分开：前者新建，后者改活动图纸。

### B.2 CSS（机械作用域）

`apps/desktop-ui/src/style.css` 在 `.drawing-sheets__confirm` 规则后新增 4 条规则，全部以
`:root[data-domain="mechanical"] .drawing-sheet-format*` 限定（不泄漏到其它域/面板）：
行布局、标签、5 个 20px 高小按钮（沿用牌面 `--field`/`--line`/`--text`/`--focus` 令牌）、
`hover:not(:disabled)`、`:focus-visible`、`:disabled`（opacity 0.5 + default cursor）。

### B.3 i18n

`crates/cad-ui-core/i18n/zh-CN.json` 与 `en.json` 成对新增 2 键（插在
`drawing.sheet.refused` 之后）：

| 键 | zh-CN | en |
|---|---|---|
| `drawing.sheet.format` | 图纸格式 | Sheet format |
| `drawing.sheet.format_action` | 将活动图纸改为 {format} | Change the active sheet to {format} |

两目录键集与占位符集保持成对；不涉及 `draw.kind.*` 计数。

### B.4 测试

- 新 `apps/desktop-ui/test/sheet-format-tray.test.ts`（92 行，4 个测试）：
  1. 源码断言：`activeSheet` 解析、`drawing-sheet-format` 行、标题键、按钮模板来自
     `SHEET_FORMATS`、恰好一个按钮模板且可见文本为 `{option}`、`aria-label` 用
     `format` 占位键、`disabled={activeSheet === null}`、点击经
     `run(\`SHEETFORMAT ${option}\`)` 且该模板恰出现一次。
  2. 无新通道：`invoke('cad_command'` 仍恰 2 处、无 `fetch(`/`localStorage`/`sessionStorage`、
     无 CJK、≤1000 行。
  3. i18n 两目录键的精确保文与 `{format}` 占位符。
  4. CSS 含机械作用域的行/按钮/focus 规则。
- 既有测试同步检查：`sheet-actions.test.ts` 对 `SheetList.tsx` 的断言（`<select>`、
  `drawing-sheets__format`、`newSheetCommand(format)`、`invoke` 计数 2、无 CJK、行数 ≤1000）
  在新增代码后仍成立，无需改；其它 `grep SheetList|drawing-sheets|drawing.sheet.` 命中的测试
  （`sheet-actions.test.ts`、`ui-copy-clean-batch4.test.ts`、`drawing-sheet-format.test.ts`、
  `drawing-view-palette.test.ts` 等）均不依赖新按钮数量、不依赖 `drawing.sheet.*` 键总数或
  精确键集，故无旧→新计数需要同步。i18n 两目录总键数各 +2。

## C. 改动文件清单

- `crates/cad-app/src/app_layout/layout_command.rs`（`Merge` 分支重编号；649 行）
- `crates/cad-app/src/tests/drawing/layout_merge_numbers.rs`（新，450 行）
- `crates/cad-app/src/tests/drawing/mod.rs`（注册 `mod layout_merge_numbers;`）
- `apps/desktop-ui/src/domains/drawing/SheetList.tsx`（372 行）
- `apps/desktop-ui/src/style.css`（新增机械作用域格式行规则）
- `apps/desktop-ui/test/sheet-format-tray.test.ts`（新，92 行）
- `crates/cad-ui-core/i18n/zh-CN.json` / `en.json`（各 +2 键）
- `docs/validation-mechanical-ui-r116-sheetformatpolish.md`（本文件）

未改：`sheet_format.rs`、`app_layout_copy.rs`、`sheet_numbers.rs`、hole/detail/constraint/
参数/其它面板、ribbon、帮助中心、schema/minor、依赖/Cargo patch。

## D. 主控验证命令（本 lane 全部 **NOT RUN**）

```bash
cargo test -p cad-app layout --locked
cargo test -p cad-app layoutmerge --locked
cargo test -p cad-app sheet_numbers --locked
cargo test -p cad-app layout_merge_numbers --locked
cargo test -p cad-app layout_commands --locked
cargo check -p cad-app --all-targets --locked
cargo fmt --all -- --check
cargo clippy -p cad-app --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-i18n.py
(cd apps/desktop-ui && node --test test/sheet-format-tray.test.ts)
(cd apps/desktop-ui && node --test test/sheet-actions.test.ts test/drawing-sheet-format.test.ts)
(cd apps/desktop-ui && node --test test/ui-copy-clean-batch4.test.ts test/i18n.test.ts)
(cd apps/desktop-ui && npm test)
```

说明：本 lane 没有运行 `cargo test` / `cargo build` / `cargo check` / `npm test` /
`npm run build` / `npx tsc` / 任何截图命令；仅对改动过的两个 Rust 文件运行了 `rustfmt`
（`--check` 通过），其余验证全部由主控执行并记 **NOT RUN**。

## E. 证据状态

- 上述 D 节命令：**全部 NOT RUN**（含 `cargo test -p cad-app layout` /
  `sheet_numbers` / 前端 `node --test` / `npm test` / `check-i18n.py` /
  `check-file-size.py`）。
- 无运行时段、无 UI/像素/截图证据；行为结论仅来自源码与契约测试设计。

## F. 风险点 / 边界

- **合并后同锚点双标题 TEXT**：重编号只改每个 layout 第一锚点命中（id 最小）的一行，另一
  行保留旧页码（例如并入的源图纸标题仍是 `SHEET 2/2`）。这是复用 `renumber_sheet_titles`
  实际行为的文档化边界，A.4 两方向测试均已固定；若产品要求两份标题都同步或合并时删除重复
  标题，需要另立行为，不在本轮。
- **重编号仅按 layout 行存在性**：`LAYOUTMERGE` 不改变保留 layout 的 id 顺序（BTreeMap），
  因此新页码 = 删除源行后的 id 排名；若某 layout 无标题栏/文本被拖离锚点，跳过不改。
- **probe 克隆成本**：每次 `LAYOUTMERGE` 额外克隆一次绘图数据库用于求合并后视图；结果与
  真实合并同批、同撤销，只多一次内存拷贝，不抬 revision。
- **前端错误展示范围**：`shownHostError` 现在也会在图纸面板显示 `drawing.` 前缀的宿主错误
  （为 `SHEETFORMAT` 拒绝原文）；若其它 drawing 命令的队列错误同时出现，面板也会显示该
  原文，这是有意的“原文显示”取舍。
- **按钮禁用条件**：仅在存在活动 paper 图纸时启用；Model 空间/无文档/无图纸时禁用。宿主
  仍保留 `drawing.no_sheet` / `drawing.sheet_frame_missing` 等服务端拒绝（例如手工 layout
  没有标准图框时按钮可点但宿主拒绝原文），前端不做预判。
- 无新命令名、无新 IPC、无 ribbon/帮助中心改动；`SHEETFORMAT` 现有 catalog 行与语法不变。
