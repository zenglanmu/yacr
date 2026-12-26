# 机械设计域 UI / 能力复刻第 114 轮 lane `piercebutton`（2026-12-26）

本轮 lane 只改前端：把机械 Sketch 页签的 `mechanical.pierce` pending 行换成
真实 `GEOMCONSTRAINT PIERCE` 命令，同步 pending 文案、fixture 与精确测试。
后端在第 113 轮已实现 `GEOMCONSTRAINT PIERCE`（`.ymodel` minor 89），本 lane
不修改任何 Rust 代码、`parametric-panels.ts` 或其它面板。

## 1. 源码 / 文案 / fixture 变更

### `apps/desktop-ui/src/domains/mechanical/ribbon.ts`

- 头部注释：从 “only the two tools with no kernel operation left … `mechanical.pierce`
  （unsupported pierce relation）与 `mechanical.new_part`” 改为只保留
  `mechanical.new_part` 一个 `RibbonPendingItem`；删除 `NO_CONSTRAINT` 常量与
  “no sketch constraint solver” 注释（该常量已无引用）。
- `SKETCH_RELATIONS` 注释：`six geometric relations` → `seven geometric relations`，
  `All seven dispatch` → `All eight dispatch`（六个关系 + length + pierce）。
- 行变更（`SKETCH_RELATIONS` 内）：

  ```ts
  // 之前
  pending('mechanical.pierce', 'mechanical.item.pierce', 'dot', NO_CONSTRAINT),
  // 之后（与邻近关系行相同的 constraintItem 结构，无 hintKey）
  constraintItem('mechanical.pierce', 'mechanical.item.pierce', 'dot', 'PIERCE'),
  ```

  id 保持 `mechanical.pierce`，labelKey 保持 `mechanical.item.pierce`，icon 保持
  `dot`，分派命令为 `GEOMCONSTRAINT PIERCE`；页签内 `mechanical.new_part`
  仍为唯一 pending 行。

### i18n（两目录成对）

- 删除 `mechanical.pending.constraint`（唯一使用方即上述 pending 行，删除后无源码引用）：
  - zh-CN 原值：`二维草图约束求解器支持重合、水平、竖直、平行、垂直、等长、同心、相切与驱动长度；“穿透”（PIERCE）约束当前不可用，不会添加穿透关系或改动几何。`
  - en 原值：`The 2D sketch constraint solver supports coincident, horizontal, vertical, parallel, perpendicular, equal, concentric and tangent relations plus driving length; the pierce constraint is currently unavailable, and no pierce relation is added and no geometry changes.`
- 两文件仍为 10,967 个键（删除前 10,968），键集一致；`mechanical.item.pierce`
  （穿透 / Pierce）、`draw.kind.geomconstraint.hint`、`ribbon.parametric.geometric.hint`
  已包含真实 PIERCE 语义，无需新增键。
- 没有新增 TS/TSX 中文字面量；i18n 只删除过期句子，不添加新文案。

### `apps/desktop-ui/test/fixtures/mechanical-2024.json`

- `pendingTools`：`["mechanical.pierce", "mechanical.new_part"]` →
  `["mechanical.new_part"]`。

## 2. 测试同步（逐文件）

| 测试文件 | 变更 |
|---|---|
| `mechanical-help-center.test.ts` | 真实 Help Center 条目数 `163 → 164`；`expected.length` 与 `MECHANICAL_HELP_ENTRIES.length` 均 164。显式 hint 行 `34` 不变；命名候选行 `129 → 130`；被真实目录命中的 fallback 仍为 `9`；可见 hint 行仍为 `43`；隐藏候选 `120 → 121`。pending 无 entry 检查仅保留 `mechanical.new_part`，新增断言 `mechanicalHelpEntryFor('command', 'GEOMCONSTRAINT PIERCE')` 为真实条目且 id 为 `mechanical.pierce`。 |
| `mechanical-help-simplified.test.ts` | `rows.length` 与导出条目数 `163 → 164`；候选 `129 → 130`；隐藏 `120 → 121`；显式 `34`、backed `9`、可见 `43` 不变。 |
| `mechanical-simplified-commandmanager.test.ts` | `MECHANICAL_HELP_ENTRIES.length` `163 → 164`（`SKETCH` 与菜单 `TOOLBAR` 行仍在）。 |
| `domain-round50-truth.test.ts` | 源码注释断言改为 `/only one tool has no kernel operation left/`，新增 `doesNotMatch(/unsupported pierce relation/)`；fixture `pendingTools` 精确值改为 `['mechanical.new_part']`。 |
| `mechanical-copy-clean.test.ts` | `KEYS` `7 → 6`（删除 `mechanical.pending.constraint`）；测试名与注释同步为六键；原 constraint copy 测试替换为：断言两目录该键为 `undefined`，并断言 `draw.kind.geomconstraint.hint` 与 `ribbon.parametric.geometric.hint` 两目录都包含真实 PIERCE 文案（`PIERCE（穿透）` / `PIERCE puts one selected POINT` / `PIERCE needs one selected POINT`）。 |
| `domain-pending-copy.test.ts` | `KEYS` `8 → 7`（删除 `mechanical.pending.constraint`）；头部注释改为 PIERCE 已是真实命令、仅 New Part pending；测试改名并删除该键的旧 pending 文案断言，替换为两目录 `undefined` 断言；assembly pending 断言全部保留。 |
| `mechanical-domain.test.ts` | 无需改断言：pending 集合仍由 `MECHANICAL_RIBBON_TABS` 与 fixture `pendingTools` 双向比对，更新 fixture 后自动为 `['mechanical.new_part']`；“each item one token or pending key”和 catalog 解析继续覆盖 `GEOMCONSTRAINT PIERCE`。 |
| `domain-ribbon-placement.test.ts` | 无需改断言：`GEOMCONSTRAINT PIERCE` 的 base 为既有 `GEOMCONSTRAINT`，共享准入/机械域归属与其它 `GEOMCONSTRAINT <kind>` 行一致。 |
| `mechanical-entrypoints.test.ts` | 无需改量化断言：真实命令集合新增 `GEOMCONSTRAINT PIERCE`（≥100 目标仍满足），共享准入按 base `GEOMCONSTRAINT` 检查。 |
| `ui-copy-clean-batch*.test.ts` | 无需改：被删除键不在任何 batch 的 `KEYS` 列表；`draw.kind.*` 计数/摘要（`884` 标签、`752` hint）未受影响。 |
| `ribbon-parametric-panels.test.ts` / `constraint-argument.test.ts` | 无需改：第 113 轮已有 `GEOMCONSTRAINT PIERCE`、PIERCE 语法与 hint 断言。 |

`mechanical-help-center.test.ts` 文件行数 986 → 989（仍 ≤1000）；其它修改文件均未超 1000 行。

## 3. 主控验证命令（本 lane 全部 NOT RUN）

下列命令仅列出，编辑子智能体按硬约束未运行任何 cargo/npm/npx/截图命令：

```bash
cd apps/desktop-ui
node --test \
  test/mechanical-help-center.test.ts \
  test/mechanical-help-simplified.test.ts \
  test/mechanical-simplified-commandmanager.test.ts \
  test/mechanical-copy-clean.test.ts \
  test/domain-pending-copy.test.ts \
  test/domain-round50-truth.test.ts \
  test/mechanical-domain.test.ts \
  test/domain-ribbon-placement.test.ts \
  test/mechanical-entrypoints.test.ts \
  test/ribbon-parametric-panels.test.ts \
  test/constraint-argument.test.ts
npx tsc --noEmit
python3 scripts/check-i18n.py
```

或按项目常规执行 `(cd apps/desktop-ui && npm test)`。

## 4. NOT RUN 与风险点

- **全部验证 NOT RUN**：未运行 `cargo test` / `cargo build` / `cargo check` /
  `npm test` / `npm run build` / `npx tsc` / 截图命令；JSON 仅以 Python `json.load`
  做过语法与键集人工核对（非项目测试）。新的 Help Center 计数 164/130/121 依据
  `mechanical-help.ts` 的 dedup 遍历顺序与当前目录推断，需主控运行测试确认。
- `mechanical.pending.constraint` 键已从两目录删除；若未合入的本轮其它 lane
  仍引用该键或文档需保留历史说明，需主控在合并时检查。
- 未修改范围外文档：`docs/application-domains.md:240` 等仍可能写着机械 ribbon
  pending 含 `mechanical.pierce`（历史说明），不在本 lane 允许文件清单内；
  `docs/validation-mechanical-ui-r9-copy.md` 仍记录已删除键的历史文案。
- 未新增 `mechanical.item.pierce.hint`（保持邻近关系行无 hintKey 的结构），
  因此在 Help Center 中该行有命名候选但无可见 hint；这已计入新的 130 候选 /
  121 隐藏计数，若主控希望显示 hint 需另加键并同步计数。
