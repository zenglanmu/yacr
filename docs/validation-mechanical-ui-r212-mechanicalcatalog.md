# 验证记录：机械设计域第 212 轮 — 机械域命令目录补齐与 BOM/THICKEN 域归属（lane `mechanicalcatalog`）

分支：`solidworks/r212-mechanicalcatalog`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r212-mechanicalcatalog`，基于 main `fac5868a6`，含第 211 轮全部
工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、`tsc`、门禁脚本与截图全部 NOT RUN**：只编辑了源码、测试、i18n 与文档，所有验证由
主控统一运行。运行事实全部 **NOT VERIFIED**。本 lane 未改 Rust、依赖/patch、schema/minor、命令 ID；无新增命令名。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/commands/command-domains.ts`（171 → 177 行） | `MECHANICAL_COMMANDS` 追加 8 个机械专属命令：`BOMINSERT`、`BOMCOPY`、`BOMMOVEUP`、`BOMMOVEDOWN`、`BOMSORT`、`BOMCLEAR`、`BOMRENUMBER`（图纸 BOM 行编辑）与 `THICKEN`（机械特征家族：平面片体沿外法向加厚为闭合实体）；附注释 |
| `apps/desktop-ui/src/commands/catalog-mechanical.ts`（新增 37 行） | 新目录切片 `MECHANICAL_COMMAND_CATALOG`：22 行机械图纸/视图/标注/BOM/检查命令 |
| `apps/desktop-ui/src/commands/catalog.ts`（246 → 250 行） | 加 import 与末尾 `...MECHANICAL_COMMAND_CATALOG`，追加在最后以保持旧行 index 不变 |
| `apps/desktop-ui/test/mechanical-catalog.test.ts`（新增 141 行） | 新目录行恰好一次、labelKey 中英存在且无开发/占位文案、中文标签含 CJK / 英文标签不含 CJK、icon 在 `icons.tsx` 名集合、group 合法、追加在末尾；命令面板建议可搜到；8 个归属行 mechanical 允许 / bim、concept、cad2d 拒绝（`commandOwnerDomains`/`commandAllowedInDomain`/`admitCommandText`） |
| `crates/cad-ui-core/i18n/zh-CN.json`、`en.json` | 新增 22 个标签键（每语言各 22），键数 11036 → **11058**；无新增 `.hint` 键（目录行只有 `labelKey`） |
| `apps/desktop-ui/test/pending-copy.test.ts` | `TOTAL_KEYS` 11036 → **11058**（含测试名） |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts` | 全目录键数断言 11036 → **11058**（测试名与 zh/en 两处） |
| `apps/desktop-ui/test/detail-scale.test.ts` | 全目录键数断言 11036 → **11058**（测试名与 zh/en 两处） |
| `apps/desktop-ui/test/ui-copy-clean-batch5.test.ts` | `draw.kind.*` 非 `.hint` 标签数 887 → **909** |
| `apps/desktop-ui/test/ui-copy-clean-batch10.test.ts` | `LABEL_COUNT` 887 → **909**；`LABEL_DIGEST` 按新键集重算：zh `9e27f775…` → `49f00288b2187b14b8f115e71582b78bddce0037197ee0b7c0632453bd0bdc13`，en `820716af…` → `8cd3f3cb871ad7eb76a52c8d0d289c01a59c275831b60bb5f5421012a1293930`；`HINT_COUNT` 752 不变 |
| `docs/validation-mechanical-ui-r212-mechanicalcatalog.md`（新增） | 本记录 |

所有改动/新增代码文件均 ≤1000 行（`catalog.ts` 250、`command-domains.ts` 177、`catalog-mechanical.ts` 37、
新测试 141）。新增 TS 只用可剥离语法、相对导入带 `.ts`、无硬编码中文、无 `enum`/`namespace`/参数属性。

## 2. 审计结果（只读 Python：解析 `MECHANICAL_COMMANDS` 与 `catalog*.ts` 的 `id:`）

- 改动前：`MECHANICAL_COMMANDS` 72 项；`catalog*.ts` 共 938 个唯一 id（939 个 `id:`，`MATERIALS` 原有两行）。
  机械表相对目录缺 37 项。
- 本轮补目录 22 行（均为缺失项）：`MAKEDRAWING`、`NEWSHEET`、`DRAWTITLE`、`DRAWDIM`、`DRAWMODELITEMS`、
  `DRAWSMARTDIM`、`DRAWBOM`、`DRAWVIEW`、`SECTIONVIEW`、`DETAILVIEW`、`DRAWNOTE`、`DATUMAXIS`、`DRAFTCHECK`、
  `INTERFERENCECHECK`、`SECTIONPROPS`、`BOMINSERT`、`BOMCOPY`、`BOMMOVEUP`、`BOMMOVEDOWN`、`BOMSORT`、`BOMCLEAR`、
  `BOMRENUMBER`。
- 已存在未重复补：`THICKEN`（`catalog.ts` 第 98 行已有行，本轮只补 mechanical 归属）、`FEATUREDELETE`、
  `FEATUREREORDER`、`WELDCUTLIST`、`SHEETLIST`、`MATLIST`、`BOMEXPORT`、`WELDCUTLISTEXPORT`、
  `DESIGNTABLEEXPORT`、`DESIGNTABLEIMPORT`、`BALLOON`、`DATUMFEATURE`、`GEOMTOL`、`SURFACEFINISH`、
  `HOLECALLOUT`、`INSERTCOMPONENT`…`SHEETFORMAT`/`REVISION`/`REVISIONTABLE`/`CONSTRUCTION`/`SKETCHFILLET`/
  `SKETCHCHAMFER`/`SLOT`/`HOLE`/`COMPONENTPATTERN`/`MIRRORCOMPONENT`/`EXPLODEASSEMBLY` 等机械表已有且目录已在本轮前存在。
- 改动后：`MECHANICAL_COMMANDS` 80 项；`catalog*.ts` 共 960 个唯一 id（961 个 `id:`）；机械表仍缺目录 22 项：
  `SCENE`、`BOMSET`、`BOMDELETE`、`BOMTEMPLATE`、`BOMCOLUMN`、`BOMROLLUP`、`BOMDERIVED`、`BOMTEMPLATESAVE`、
  `BOMTEMPLATEAPPLY`、`BOMTEMPLATEDELETE`、`FEATUREEDIT`、`FEATURESUPPRESS`、`FEATUREUNSUPPRESS`、`ROLLBACK`、
  `ROLLFORWARD`、`STRUCTURALMEMBER`、`ENDCAP`、`GUSSET`、`WELDBEAD`、`WELDPROFILE`、`ENDTRIM`、`WELDSYMBOL`。
  原因：不在本轮明确清单（15 个图面/标注/检查命令 + 7 个 BOM 行编辑 + `THICKEN` 归属）内；这些命令已有真实宿主
  路由/面板直发，r210 已为其中带参命令补齐前端语法，目录行留待后续轮次，避免本 lane 越界扩大 i18n 键集与测试计数。
  `SCENE` 是 concept 共用命令（catalog 当前也缺行），未在本机械轮单独补。

## 3. 目录行与 i18n（22 个新键，每键 zh-CN / en）

| id | labelKey | icon | group | zh-CN | en |
|---|---|---|---|---|---|
| `MAKEDRAWING` | `draw.kind.makedrawing` | `drawing` | `file` | 新建工程图 | New Drawing |
| `NEWSHEET` | `draw.kind.newsheet` | `plus` | `file` | 新建图纸 | New Sheet |
| `DRAWTITLE` | `draw.kind.drawtitle` | `text` | `annotate` | 编辑标题栏 | Edit Title Block |
| `DRAWVIEW` | `draw.kind.drawview` | `view` | `annotate` | 投影视图 | Projected View |
| `SECTIONVIEW` | `draw.kind.sectionview` | `cut` | `annotate` | 剖面视图 | Section View |
| `DETAILVIEW` | `draw.kind.detailview` | `zoomIn` | `annotate` | 局部视图 | Detail View |
| `DRAWDIM` | `draw.kind.drawdim` | `dimlinear` | `annotate` | 线性尺寸 | Linear Dimension |
| `DRAWSMARTDIM` | `draw.kind.drawsmartdim` | `dimlinear` | `annotate` | 智能尺寸 | Smart Dimension |
| `DRAWMODELITEMS` | `draw.kind.drawmodelitems` | `list` | `annotate` | 模型项目 | Model Items |
| `DRAWBOM` | `draw.kind.drawbom` | `table` | `annotate` | 插入材料明细表 | Insert Bill of Materials |
| `DRAWNOTE` | `draw.kind.drawnote` | `text` | `annotate` | 图纸注释 | Drawing Note |
| `DATUMAXIS` | `draw.kind.datumaxis` | `axes` | `draw` | 基准轴 | Datum Axis |
| `DRAFTCHECK` | `draw.kind.draftcheck` | `check` | `properties` | 拔模分析 | Draft Analysis |
| `INTERFERENCECHECK` | `draw.kind.interferencecheck` | `alert` | `properties` | 干涉检查 | Interference Check |
| `SECTIONPROPS` | `draw.kind.sectionprops` | `massprop` | `measure` | 截面属性 | Section Properties |
| `BOMINSERT` | `draw.kind.bominsert` | `plus` | `modify` | 插入材料明细表行 | Insert BOM Row |
| `BOMCOPY` | `draw.kind.bomcopy` | `copy` | `modify` | 复制材料明细表行 | Copy BOM Row |
| `BOMMOVEUP` | `draw.kind.bommoveup` | `chevronUp` | `modify` | 上移材料明细表行 | Move BOM Row Up |
| `BOMMOVEDOWN` | `draw.kind.bommovedown` | `chevronDown` | `modify` | 下移材料明细表行 | Move BOM Row Down |
| `BOMSORT` | `draw.kind.bomsort` | `list` | `modify` | 排序材料明细表 | Sort BOM |
| `BOMCLEAR` | `draw.kind.bomclear` | `erase` | `modify` | 清空材料明细表 | Clear BOM |
| `BOMRENUMBER` | `draw.kind.bomrenumber` | `list` | `modify` | 重新编号材料明细表 | Renumber BOM |

未新增 `.hint` 键：`CommandCatalogEntry` 只有 `labelKey`/`icon`/`group`，目录行无 hintKey；机械帮助中心的
`.hint` 回退只读 ribbon/menu 行，本轮新目录标签不改变其计数与候选集。所有 icon 均已核对存在
`apps/desktop-ui/src/icons.tsx` 的 `P` 名集合；group 均在现有 7 个合法值内。

## 4. 旧测试同步（逐项旧 → 新）

| 文件 | 断言 | 旧 | 新 |
|---|---|---|---|
| `pending-copy.test.ts` | `TOTAL_KEYS` 与测试名 | 11036 | 11058 |
| `detail-ellipse-panel.test.ts` | 测试名 + zh/en 键数（3 处） | 11036 | 11058 |
| `detail-scale.test.ts` | 测试名 + zh/en 键数（3 处） | 11036 | 11058 |
| `ui-copy-clean-batch5.test.ts` | `zhKeys.length`（draw.kind 非 hint） | 887 | 909 |
| `ui-copy-clean-batch10.test.ts` | `LABEL_COUNT` | 887 | 909 |
| `ui-copy-clean-batch10.test.ts` | `LABEL_DIGEST['zh-CN']` | `9e27f77541e8e1019767b8052687aad648e0216235a12d9a3b0f8748e1c521ed` | `49f00288b2187b14b8f115e71582b78bddce0037197ee0b7c0632453bd0bdc13` |
| `ui-copy-clean-batch10.test.ts` | `LABEL_DIGEST.en` | `820716afe908ea898467cc7564bb084d5e1db8cfeb372a008125032da41d6956` | `8cd3f3cb871ad7eb76a52c8d0d289c01a59c275831b60bb5f5421012a1293930` |

digest 由只读 Python 按与测试相同的排序与 `JSON.stringify` 等价格式重算，并用旧 887 键集复算出旧摘要逐字一致
（zh `9e27…`、en `8207…`）后采用。`ui-copy-clean-batch10.test.ts` 的 `HINT_COUNT=752` 未变（无 hint 新增）。
`command-domains.test.ts` 无 `MECHANICAL_COMMANDS` 精确名单/计数断言（仅 concept `size>=20` 与重叠表断言，未
受影响）；`argument-bom.test.ts` / `case-preserving-mechanical.test.ts` 只验证 mechanical 域准入，8 个新归属不
破坏（其中 `THICKEN` 的选择计数由该测试既有状态提供）；`mechanical-domain.test.ts` / `domain-ribbon-placement.test.ts`
的 `knownCommands` 是目录 ∪ pre-catalog 并集，追加目录行不改变结果。

## 5. 主控验证命令（本 lane 未运行，全部 NOT RUN）

```bash
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

门禁用退出码判断，不要用管道吞退出码（`set -o pipefail`）。

## 6. 风险点

- 新目录行让命令面板/建议能搜到 22 个机械命令；是否真的可执行仍由宿主 `cad_commands` 词表与域准入决定，
  目录本身不伪造支持（新测试不断言 `supported`，只断言建议行存在与标签键）。
- `BOMCLEAR`/`BOMRENUMBER` 及 7 个 BOM 行编辑从 shared base 改为 mechanical-only：BIM/concept/cad2d 下现在按
  `command.domain` 拒绝；已 grep 确认这些命令在这些域没有真实入口/测试依赖。
- `THICKEN` 归 mechanical：此前按 shared base 各域准入，现仅 mechanical；机械 ribbon 入口仍可用。
- `catalog-mechanical.ts` 追加在 `catalog.ts` 最后 spread，既有行 index 不变；但任何依赖“目录末尾是
  DESIGNTABLEIMPORT”的隐含测试将看到新行（grep 未发现此类断言）。
- 新 i18n 键只在 `draw.kind.*` 标签集内，不新增 `.hint`；`ui-copy-clean-batch10` 的 label digest 与
  `ui-copy-clean-batch5` 的 909 计数已同步；后续再增 `draw.kind` 标签需继续同步这两处。
- 本 lane 未运行任何测试/构建，结论均待主控验证；未做截图/DOM/像素验证（NOT VERIFIED）。
