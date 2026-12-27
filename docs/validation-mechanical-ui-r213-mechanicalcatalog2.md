# 验证记录：机械设计域第 213 轮 — 前端命令目录补齐剩余机械命令（lane `mechanicalcatalog2`）

分支：`solidworks/r213-mechanicalcatalog2`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r213-mechanicalcatalog2`，基于 main `7ba1ce28b`，含第 212 轮全部
工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、`tsc`、门禁脚本与截图全部 NOT RUN**：只编辑了源码、测试、i18n 与文档，所有验证由
主控统一运行。运行事实全部 **NOT VERIFIED**。本 lane 未改 Rust、依赖/patch、schema/minor、命令 ID、域归属表
与插件子模块；无新增命令名。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/commands/catalog-mechanical.ts`（37 → 61 行） | 在数组末尾追加 21 行机械命令目录（BOM 行/列/模板、特征历史、焊件），旧 22 行 index 不变 |
| `crates/cad-ui-core/i18n/zh-CN.json`、`en.json` | 各新增 21 个标签键 `draw.kind.<id lowercase>`（无 `.hint`），键数 11058 → **11079** |
| `apps/desktop-ui/test/mechanical-catalog.test.ts`（134 → 157 行） | `NEW_ROWS` 由 22 行扩为 43 行（旧 22 + 新 21，顺序一致）；`slice(-NEW_ROWS.length)` 断言全部 43 行位于目录末尾且旧 22 紧邻新 21 之前；标签/图标/分组/双语/无开发措辞/命令面板搜索断言自动覆盖新 21 行；`NEW_OWNERS` 共享基座测试保持原样 |
| `apps/desktop-ui/test/pending-copy.test.ts` | `TOTAL_KEYS` 与测试名 11058 → **11079** |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts` | 测试名 + zh/en 键数（3 处）11058 → **11079** |
| `apps/desktop-ui/test/detail-scale.test.ts` | 测试名 + zh/en 键数（3 处）11058 → **11079** |
| `apps/desktop-ui/test/ui-copy-clean-batch5.test.ts` | `draw.kind.*` 非 `.hint` 标签数 909 → **930** |
| `apps/desktop-ui/test/ui-copy-clean-batch10.test.ts` | `LABEL_COUNT` 909 → **930**；`LABEL_DIGEST` 按新 930 键集重算（`HINT_COUNT=752` 不变） |
| `docs/validation-mechanical-ui-r213-mechanicalcatalog2.md`（新增） | 本记录 |

未改：`catalog.ts`（250 行，仍以 `...MECHANICAL_COMMAND_CATALOG` 末尾 spread）、`command-domains.ts`（21 个
命令此前已全部在 `MECHANICAL_COMMANDS` 内）、`test/helpers-host-names-a.ts`（21 个名字此前已全部在
`HOST_NAMES_HEAD` 内，无需补名）、`test/helpers-host-names-b.ts`。所有改动/新增代码文件 ≤1000 行；新增 TS
只用可剥离语法、相对导入带 `.ts`、无硬编码中文。

## 2. 新增 21 行目录（追加在 `catalog-mechanical.ts` 末尾）

| id | labelKey | icon | group | zh-CN | en |
|---|---|---|---|---|---|
| `BOMSET` | `draw.kind.bomset` | `table` | `modify` | 编辑材料明细表行 | Edit BOM Row |
| `BOMDELETE` | `draw.kind.bomdelete` | `erase` | `modify` | 删除材料明细表行 | Delete BOM Row |
| `BOMTEMPLATE` | `draw.kind.bomtemplate` | `settings` | `properties` | 设置材料明细表格式 | Format BOM |
| `BOMCOLUMN` | `draw.kind.bomcolumn` | `list` | `modify` | 定义材料明细表列 | Define BOM Column |
| `BOMROLLUP` | `draw.kind.bomrollup` | `table` | `annotate` | 汇总材料明细表 | Roll Up BOM |
| `BOMDERIVED` | `draw.kind.bomderived` | `list` | `modify` | 定义派生列 | Define Derived Column |
| `BOMTEMPLATESAVE` | `draw.kind.bomtemplatesave` | `table` | `file` | 保存材料明细表模板 | Save BOM Template |
| `BOMTEMPLATEAPPLY` | `draw.kind.bomtemplateapply` | `table` | `file` | 应用材料明细表模板 | Apply BOM Template |
| `BOMTEMPLATEDELETE` | `draw.kind.bomtemplatedelete` | `erase` | `file` | 删除材料明细表模板 | Delete BOM Template |
| `FEATUREEDIT` | `draw.kind.featureedit` | `pencil` | `modify` | 编辑特征 | Edit Feature |
| `FEATURESUPPRESS` | `draw.kind.featuresuppress` | `eyeOff` | `modify` | 抑制特征 | Suppress Feature |
| `FEATUREUNSUPPRESS` | `draw.kind.featureunsuppress` | `eye` | `modify` | 解除抑制 | Unsuppress Feature |
| `ROLLBACK` | `draw.kind.rollback` | `undo` | `modify` | 回滚特征历史 | Roll Back Feature History |
| `ROLLFORWARD` | `draw.kind.rollforward` | `redo` | `modify` | 恢复回滚 | Roll Forward |
| `STRUCTURALMEMBER` | `draw.kind.structuralmember` | `line` | `modify` | 插入结构构件 | Structural Member |
| `ENDCAP` | `draw.kind.endcap` | `rectang` | `modify` | 端盖 | End Cap |
| `GUSSET` | `draw.kind.gusset` | `polygon` | `modify` | 角撑板 | Gusset |
| `WELDBEAD` | `draw.kind.weldbead` | `fillet` | `modify` | 焊缝 | Weld Bead |
| `WELDPROFILE` | `draw.kind.weldprofile` | `settings` | `modify` | 编辑焊件轮廓 | Weld Profile |
| `ENDTRIM` | `draw.kind.endtrim` | `cut` | `modify` | 端部修剪 | End Trim |
| `WELDSYMBOL` | `draw.kind.weldsymbol` | `hatch` | `annotate` | 焊缝符号 | Weld Symbol |

图标选取先例：特征行的 `eyeOff`/`eye`/`undo`/`redo`/`pencil` 与
`src/domains/mechanical/feature-menu.ts` 同级操作一致；`BOMROLLUP` 与 `WELDSYMBOL` 采用
`src/domains/mechanical/ribbon.ts` 既有行的 `table`/`hatch`。所有 icon 已在只读审计中核对存在于
`apps/desktop-ui/src/icons.tsx` 的 `P` 名集合；group 均在 7 个合法值内；无 `text` 图标。
`SCENE`（concept 共用命令）按本轮指令不补。

## 3. i18n 键与计数（旧 → 新）

- 新增键（每 locale 21 个）：`draw.kind.bomset`、`draw.kind.bomdelete`、`draw.kind.bomtemplate`、
  `draw.kind.bomcolumn`、`draw.kind.bomrollup`、`draw.kind.bomderived`、`draw.kind.bomtemplatesave`、
  `draw.kind.bomtemplateapply`、`draw.kind.bomtemplatedelete`、`draw.kind.featureedit`、
  `draw.kind.featuresuppress`、`draw.kind.featureunsuppress`、`draw.kind.rollback`、
  `draw.kind.rollforward`、`draw.kind.structuralmember`、`draw.kind.endcap`、`draw.kind.gusset`、
  `draw.kind.weldbead`、`draw.kind.weldprofile`、`draw.kind.endtrim`、`draw.kind.weldsymbol`。
- 全目录键数：zh-CN 与 en 各 11058 → **11079**。
- `draw.kind.*` 非 `.hint` 标签：909 → **930**；`.hint` 仍 **752**（本轮无 hint 新增）。

## 4. 旧测试同步（旧 → 新）

| 文件 | 断言 | 旧 | 新 |
|---|---|---|---|
| `pending-copy.test.ts` | `TOTAL_KEYS` 与测试名 | 11058 | 11079 |
| `detail-ellipse-panel.test.ts` | 测试名 + zh/en 键数（3 处） | 11058 | 11079 |
| `detail-scale.test.ts` | 测试名 + zh/en 键数（3 处） | 11058 | 11079 |
| `ui-copy-clean-batch5.test.ts` | `zhKeys.length`（draw.kind 非 hint） | 909 | 930 |
| `ui-copy-clean-batch10.test.ts` | `LABEL_COUNT` | 909 | 930 |
| `ui-copy-clean-batch10.test.ts` | `LABEL_DIGEST['zh-CN']` | `49f00288b2187b14b8f115e71582b78bddce0037197ee0b7c0632453bd0bdc13` | `0fb97f8e07b6e19660a29b74209638b681f4a186fc068623ef37fb4cd7f18fec` |
| `ui-copy-clean-batch10.test.ts` | `LABEL_DIGEST.en` | `8cd3f3cb871ad7eb76a52c8d0d289c01a59c275831b60bb5f5421012a1293930` | `cc3030e7c92991660beb294289116eba3e4a4b459bd40fa63bbf65f4b2e7db42` |

digest 由只读 Python 按与测试相同的排序（键升序）与 `JSON.stringify` 等价数组格式（`[["key","value"],…]`、
UTF-8、非 ASCII 原样）复算：先用改动前 909 键集复算出旧 zh `49f00288…`、en `8cd3f3cb…` 逐字一致，再用改动后
930 键集算出新摘要。`ui-copy-clean-batch10.test.ts` 的 `HINT_COUNT=752` 未变。`grep` 确认 `11058`/`909` 在
前端测试与 `crates/cad-ui-core` 中已无残留断言（二进制 fixture 中的偶然字节除外）。

## 5. 目录/宿主词表一致性（只读审计）

- 只读 Python 对比 `catalog-mechanical.ts` 的 43 行与 `mechanical-catalog.test.ts` 的 `NEW_ROWS` 43 行：
  id/labelKey/icon/group 与顺序完全一致；前 22 行为 r212 批次，后 21 行为本轮批次。
- 21 个新 id 此前均已在 `test/helpers-host-names-a.ts`；`HOST_NAMES = [...HOST_NAMES_HEAD, ...HOST_NAMES_TAIL]`
  因而全部命中，`commands.test.ts` 的“目录恰为路由拒绝死项”空列表断言保持成立（新命令 `isSupportedCommand`
  为 true）。本轮未修改 `HOST_NAMES` 镜像。
- 21 个新 id 此前均已在 `src/commands/command-domains.ts` 的 `MECHANICAL_COMMANDS` 内；本轮未改域归属与共享
  基座。
- zh-CN / en 键集一致（各 11079）；21 个新标签均通过开发措辞正则、中文含 CJK、英文不含 CJK、非空检查。

## 6. 主控验证命令（本 lane 未运行，全部 NOT RUN）

```bash
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

门禁用退出码判断，不要用管道吞退出码（`set -o pipefail`）。预期：`check-i18n.py` 输出 **11079 keys, 2
catalogs**。

## 7. 风险点

- 新目录行只让命令面板/建议可搜到并显示中英文与图标；是否真的可执行仍由宿主 `cad_commands` 词表与域准入
  决定，目录本身不伪造支持（新测试不断言带参命令的裸参数形态）。
- 若后续继续新增 `draw.kind.*` 标签，需继续同步 `ui-copy-clean-batch5` 的 930、`ui-copy-clean-batch10`
  的 `LABEL_COUNT=930` 与两个 digest，以及 `pending-copy`/`detail-ellipse-panel`/`detail-scale` 的 11079。
- `mechanical-catalog.test.ts` 的 `slice(-43)` 现在覆盖旧 22 + 新 21；任何后续追加都会要求同步该数组，否则
  测试失败（符合 append-only 约定）。
- 本 lane 未运行任何测试/构建，结论均待主控验证；未做截图/DOM/像素验证（NOT VERIFIED）。
