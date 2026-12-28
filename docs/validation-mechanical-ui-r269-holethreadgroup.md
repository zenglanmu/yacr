# 机械设计域能力复刻第 269 轮 lane 记录（`holethreadgroup`，2026-12-28）

分支 `solidworks/r269-holethreadgroup`（基于 main `7e8d1681a`，含前 268 轮全部工作）。
本文件是子智能体 lane 的实现与测试设计记录；**本轮 lane 未运行任何 cargo test / cargo build /
cargo check / cargo fmt / clippy / npm test / npm run build / tsc / 门禁 / 截图命令，所有验证均为
NOT RUN**，由主控在工作树运行后回填结果。

## 1. 目标与实现

“孔”面板（`HolePanel.tsx`）的标准螺纹下拉原先把 `THREAD_STANDARDS` 的 76 个标准
（26 metric + 23 inch + 9 BSPP G + 9 BSPT R + 9 NPT）平铺在一个 `<select>`。本轮用
`<optgroup>` 按螺纹系列分组显示：Metric、Inch、BSPP、BSPT、NPT（顺序与 `THREAD_STANDARDS`
当前顺序一致），保持每个选项的 value / label 与选择行为不变（选标准仍自动填
`thread=规范名`、`diameter=tapDrill`；`thread` 文本框自定义行为不变），`THREAD_STANDARDS`
扁平 76 项导出继续保留。无新命令 ID、无 schema / `.ymodel` minor 变更、无后端 / 插件 / 依赖改动；
i18n 新增 5 个分组标签键，键总数 11106 → **11111**。

### 1.1 分组数据结构与面板渲染

- `apps/desktop-ui/src/domains/mechanical/hole.ts` 405 → **428** 行：
  - 新增 `export interface ThreadGroup { readonly labelKey: string; readonly standards: readonly MetricThread[] }`。
  - 新增 `export const THREAD_GROUPS: readonly ThreadGroup[]`（5 项，引用原导出数组，不复制行）：
    1. `{ labelKey: 'hole.thread_group.metric', standards: METRIC_THREADS }`（26）
    2. `{ labelKey: 'hole.thread_group.inch', standards: INCH_THREADS }`（23）
    3. `{ labelKey: 'hole.thread_group.bspp', standards: PIPE_THREADS }`（9）
    4. `{ labelKey: 'hole.thread_group.bspt', standards: BSPT_THREADS }`（9）
    5. `{ labelKey: 'hole.thread_group.npt', standards: NPT_THREADS }`（9）
  - `THREAD_STANDARDS` 仍为显式拼接 `...METRIC_THREADS, ...INCH_THREADS, ...PIPE_THREADS,
    ...BSPT_THREADS, ...NPT_THREADS`，类型 `readonly MetricThread[]`、顺序与长度 76 不变；
    `threadStandard` / `holeCommand` 未改。
- `apps/desktop-ui/src/domains/mechanical/HolePanel.tsx` 284 → **289** 行：
  - 导入改为 `import { holeCommand, THREAD_GROUPS, threadStandard } from './hole.ts';`
    （不再直接导入扁平的 `THREAD_STANDARDS`）。
  - `<select>` 内保留首项 `<option value="">{t('hole.standard_thread_custom')}</option>`；
    其后改为 `{THREAD_GROUPS.map(group => (<optgroup key={group.labelKey}
    label={t(group.labelKey)}>{group.standards.map(entry => (<option key={entry.name}
    value={entry.name}>{entry.name}</option>))}</optgroup>))}`。
  - `value={standardThread}` 与既有 `onChange` 逻辑（空值清 `thread`、命中标准写
    `setThread(standard.name)` 与 `setDiameter(String(standard.tapDrill))`）完全不变；
    `thread` 文本框不变；组件头部注释说明 76 项分五组显示。
- i18n（`crates/cad-ui-core/i18n/zh-CN.json` / `en.json`，各 +5 键，总数 11106 → **11111**）：

| 键 | zh-CN | en |
|---|---|---|
| `hole.thread_group.metric` | `公制` | `Metric` |
| `hole.thread_group.inch` | `英制` | `Inch` |
| `hole.thread_group.bspp` | `BSPP 管螺纹` | `BSPP pipe` |
| `hole.thread_group.bspt` | `BSPT 管螺纹` | `BSPT pipe` |
| `hole.thread_group.npt` | `NPT 管螺纹` | `NPT pipe` |

### 1.2 文件改动与行数

| 文件 | 行数 | 改动 |
|---|---:|---|
| `apps/desktop-ui/src/domains/mechanical/hole.ts` | 405 → **428** | 新增 `ThreadGroup` 接口、`THREAD_GROUPS` 5 项（labelKey + 原数组引用）；`THREAD_STANDARDS` 显式拼接 76 项保持；注释 |
| `apps/desktop-ui/src/domains/mechanical/HolePanel.tsx` | 284 → **289** | 导入 `THREAD_GROUPS`；`<select>` 用 `<optgroup label={t(group.labelKey)}>` 分组渲染 76 个 `<option>`；首项自定义 option 与 onChange 行为不变；注释 |
| `crates/cad-ui-core/i18n/zh-CN.json` | 键数 11106 → **11111** | 新增 5 个 `hole.thread_group.*` 键（值见上表） |
| `crates/cad-ui-core/i18n/en.json` | 键数 11106 → **11111** | 新增 5 个 `hole.thread_group.*` 键（值见上表） |
| `AGENTS.md` | 1 句 | HOLE THREAD 句补充：孔面板标准螺纹下拉按 `THREAD_GROUPS` 分 Metric/Inch/BSPP/BSPT/NPT 五个 `<optgroup>` 显示，组标签取 5 个新键，选项值/文本/选择行为与自定义文本框不变，`THREAD_STANDARDS` 扁平 76 项导出保持 |
| 新 `apps/desktop-ui/test/mechanical-hole-thread-groups.test.ts` | **188** | 分组数据 / 面板源 / i18n / 行为不变 / 行数门禁测试 5 项 |
| `docs/validation-mechanical-ui-r269-holethreadgroup.md` | 本文件 | lane 记录（NOT RUN） |

未触碰 `docs/compatibility.md`、`docs/mechanical-command-target.md`（由主控写），未触碰
998/999/989/984/908/968/957/900/859 等边缘文件；`mechanical-hole.test.ts` 保持 **998 行**
（≤1000，仅做等长 token 替换）。

### 1.3 旧测试同步（旧 → 新，逐个）

| 文件 | 旧 | 新 |
|---|---|---|
| `apps/desktop-ui/test/pending-copy.test.ts` | `const TOTAL_KEYS = 11106;`；测试名 `both catalogs keep the same 11106-key set ...` | `TOTAL_KEYS = 11111`；测试名 `... 11111-key set ...` |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts` | 测试名 `... 11106-key set`；两处 `Object.keys(zh/en).length, 11106` | 测试名 `... 11111-key set`；两处 `11111` |
| `apps/desktop-ui/test/detail-scale.test.ts` | 测试名 `... 11106-key set`；两处 `11106` | 测试名 `... 11111-key set`；两处 `11111` |
| `apps/desktop-ui/test/revision-table-export.test.ts` | 两处 `Object.keys(zh/en).length, 11106` | 两处 `11111` |
| `apps/desktop-ui/test/table-list-exports.test.ts` | 两处 `Object.keys(zh/en).length, 11106` | 两处 `11111` |
| `apps/desktop-ui/test/mechanical-hole-bspt-thread.test.ts` | `THREAD_STANDARDS\.map\(entry =>`（注释 `'the options come from the 76-name table'`）；两处 key count `11106` / `'the key count stays 11106'` | `THREAD_GROUPS\.map\(group =>`（注释 `'the options come from the 76-name grouped table'`）；两处 key count `11111` / `'the key count is 11111'` |
| `apps/desktop-ui/test/mechanical-hole-npt-thread.test.ts` | 同上 `THREAD_STANDARDS\.map\(entry =>`；两处 key count `11106` | 同上 `THREAD_GROUPS\.map\(group =>`；两处 key count `11111` |
| `apps/desktop-ui/test/mechanical-hole-pipe-thread.test.ts` | `assert.match(source, /THREAD_STANDARDS\.map\(entry =>/, 'the options come from the 76-name table');` | `assert.match(source, /THREAD_GROUPS\.map\(group =>/, 'the options come from the 76-name grouped table');` |
| `apps/desktop-ui/test/mechanical-hole-custom-thread.test.ts` | `THREAD_STANDARDS\.map\(entry =>`（`'the options come from the table'`） | `THREAD_GROUPS\.map\(group =>`（`'the options come from the grouped table'`） |
| `apps/desktop-ui/test/mechanical-hole-trapezoidal-thread.test.ts` | 同上 | 同上 |
| `apps/desktop-ui/test/mechanical-hole-sharp.test.ts` | `THREAD_STANDARDS\.map\(entry =>`（`'the options come from the combined table'`） | `THREAD_GROUPS\.map\(group =>`（`'the options come from the grouped table'`） |
| `apps/desktop-ui/test/mechanical-hole.test.ts`（998 行不变） | 第 845 行 `assert.match(source, /THREAD_STANDARDS\.map\(entry =>/, 'the options come from the combined 76-name table');` | 同一行改为 `assert.match(source, /THREAD_GROUPS\.map\(group =>/, 'the five optgroups come from the 76-name group table');`（行数仍 998；`<option>` 正则、76 项长度/名字顺序、选择填 thread/diameter 断言等全部保留） |

说明：各旧测试中 `THREAD_STANDARDS.length === 76`、表值/顺序/切片、`<option>` 正则、
`setThread` / `setDiameter` / `setStandardThread` 断言均未放宽；只替换了因面板渲染入口由
`THREAD_STANDARDS.map` 改为 `THREAD_GROUPS.map` 而失效的源正则，以及 i18n 总键数。

## 2. 新测试矩阵（NOT RUN）

新文件 `apps/desktop-ui/test/mechanical-hole-thread-groups.test.ts`（188 行，5 项）：

1. `THREAD_GROUPS splits the 76 standards into five ordered groups`：
   `THREAD_GROUPS.length === 5`；`labelKey` 顺序精确为
   `hole.thread_group.metric → inch → bspp → bspt → npt`；各组长度 26/23/9/9/9；合计 76；
   每组 `standards` 与 `METRIC_THREADS` / `INCH_THREADS` / `PIPE_THREADS` / `BSPT_THREADS` /
   `NPT_THREADS` 为同一数组引用（`assert.equal` 引用相等）。
2. `THREAD_STANDARDS stays the flat 76-row merge of THREAD_GROUPS in order`：
   `THREAD_STANDARDS.length === 76`；与 `THREAD_GROUPS.flatMap(group => group.standards)` 全等；
   名字序列为 metric+inch+BSPP+BSPT+NPT 逐表拼接；76 个名字唯一；对每个标准断言
   `threadStandard(name)` 仍解析为自身与相同 tapDrill，且
   `holeCommand(0, 0, tapDrill, 10, false, null, null, false, false, name)` 输出
   `HOLE 0 0 <tapDrill> 10 THREAD <canonical name>`（选择行为数据路径不变）。
3. `both catalogs carry the five thread-group keys and the 11111-key set`：
   zh/en 键集合相等且各 11111；5 个键的 zh/en 文本精确等于上表；`THREAD_GROUPS` 的 5 个
   labelKey 集合与目录中的新增键集合一致。
4. `hole.ts declares the group label keys and HolePanel renders one optgroup per group`：
   `hole.ts` 源含 5 个 `hole.thread_group.*` 键、`export interface ThreadGroup`、
   `export const THREAD_GROUPS: readonly ThreadGroup[]`；`HolePanel.tsx` 导入
   `{ holeCommand, THREAD_GROUPS, threadStandard }`，源含 `THREAD_GROUPS.map(group =>`、
   `<optgroup key={group.labelKey} label={t(group.labelKey)}>`、
   `{group.standards.map(entry => (`、`<option key={entry.name} value={entry.name}>...`、
   自定义首项 `hole.standard_thread_custom`、`value={standardThread}`、`setStandardThread`、
   空值清 `thread`、`setThread(standard.name)`、`setDiameter(String(standard.tapDrill))`、
   `threadStandard(thread) !== null`、`value={thread}`、`type="text"`；且源不含
   `THREAD_STANDARDS` / `THREAD_STANDARDS.map`。
5. `the grouped selector stays within the 1000-line gate and the panel keeps translated text`：
   `hole.ts`（428）/`HolePanel.tsx`（289）/本测试（188）均 ≤1000 行；`HolePanel.tsx` 无硬编码
   CJK 字符。

## 3. 验证命令（本轮未运行，NOT RUN；由主控执行）

```text
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

本轮 lane 未运行：以上全部命令、任何 cargo test/build/check/fmt/clippy、tsc、截图或真实宿主
探针。期望：`npm test` 包含新增 5 项与同步后的 5 个总计测试（11111）；`check-i18n.py` 输出
11111 keys, 2 catalogs；`check-file-size.py` 全部 ≤1000（含本测试 188、`mechanical-hole.test.ts`
998）。

## 4. 风险点

- 若其它并行 lane 在同一轮也改 i18n 键数（11106→11111 之外的增量）或改 `mechanical-hole*.test.ts`
  的源断言，合并时需以最终键数与前缀为准；本 lane 只把全仓测试中 `11106` 的命中同步为 11111。
- `HolePanel.tsx` 不再包含字面 `hole.thread_group.*` 键（由 `hole.ts` 的 `THREAD_GROUPS`
  labelKey 提供，面板用 `t(group.labelKey)` 翻译）；若后续测试/检查期望面板源码直接出现 5 个键，
  需改为断言 `hole.ts` 数据（本 lane 新测试已同时断言数据与 `t(group.labelKey)` 渲染）。
- 未做 DOM/截图验证：`<optgroup>` 在各平台 WebView 的原生下拉外观与分组折叠属于宿主控件行为，
  本轮仅静态 + 数据级测试；无真实 GPU/真机/像素结论。
- 无 Rust/后端改动，故无 cargo 测试变更；`THREAD_STANDARDS` 保持显式拼接而非由
  `THREAD_GROUPS` flatMap 生成，若未来新增标准表需同时更新两处（注释已说明其等价关系）。
- 面板选项总数仍为 76 + 1 自定义首项；`mechanical-hole.test.ts` 保持 998 行未越 1000 行门禁。

## 主控合并验证（2026-12-29）

- 与 `ribbonmarkup` lane 合并后 i18n 最终 11115 键：`mechanical-hole-thread-groups.test.ts` 11111 → 11115；其余 11111/11110 总计断言统一 11115（见 ribbon lane 修正节）。
- 主控验证：`npm test` 6801 passed / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11115、file-size 7526、architecture 42）通过、`cad-ui-core --lib` 1637 / 1 ignored。
