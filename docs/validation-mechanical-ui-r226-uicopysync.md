# 机械设计域 UI 文案同步（第 226 轮，lane `uicopysync`）

本轮仅更新 4 个 i18n 键（zh-CN/en 成对）的用户可见文案，不新增/删除键（键数保持
**11083**），不新增命令、不改 Rust 行为、不改 schema/minor/插件/依赖，不新增/修改 i18n 键集。

**本 lane 未运行任何 cargo test/build/check、npm test/build/tsc 或截图**；只编辑文件。
主控验证命令见 §4。

## 1. 改动键（旧 → 新）

### `drawing.tables.export_hint`（zh-CN / en）

- zh 旧：`WELDCUTLISTEXPORT <路径.csv>：通过当前环境的文件通道把文档派生的焊件切割清单写成 CSV 文件。不改动图纸；缺少焊件成员、当前环境没有文件系统或写入失败会被拒绝。`
- zh 新：`输入 CSV 路径后点击对应导出按钮：可把焊件切割清单、材料清单、图纸清单或修订表写成 CSV 文件。不改动图纸；缺少可导出的数据、当前环境没有文件系统或写入失败时会给出提示。`
- en 旧：`WELDCUTLISTEXPORT <path.csv>: write the document's derived weldment cut list to a CSV file through the current environment's file channel. The drawing is not modified; missing weldment members, a runtime without a filesystem or a failed write is refused.`
- en 新：`Enter a CSV path and click the matching export button to write the weldment cut list, material list, sheet list or revision table to a CSV file. The drawing is not modified; missing exportable data, a runtime without a filesystem or a failed write reports a message.`

移除命令名与内部拒绝描述；改为 Drawing Tables 面板同一 CSV 路径（四个按钮分别派发
`WELDCUTLISTEXPORT`/`MATLISTEXPORT`/`SHEETLISTEXPORT`/`REVISIONTABLEEXPORT`）的通用用户说明。

### `drawing.tables.export_placeholder`（zh-CN / en）

- 旧：`/tmp/cutlist.csv` → 新：`/tmp/table.csv`（通用表格导出示例路径）。

### `drawing.item.model_items.hint`（zh-CN / en）

- zh 旧：`按活动图纸第一个受支持的投影视图，为每条可见模型 LINE 写一个线性尺寸（尺寸线、两个端标记与数值文本各一份）；超过 64 条按 drawitem.cap 拒绝，不静默截断；注释是静态的，模型改变后不会关联更新。`
- zh 新：`按活动图纸第一个受支持的投影视图，为顶层模型上可见的直线、圆、圆弧和完整椭圆按类型写尺寸：直线写线性尺寸，圆写直径尺寸（Ø），圆弧写半径尺寸（R），完整椭圆沿长轴写直径尺寸（Ø）；图纸复制图层与重复的相同几何会被跳过，曲线尺寸越出图纸时跳过该项，超过 64 条可见模型项目时提示上限并拒绝写入；注释是静态的，模型改变后不会关联更新。`
- en 旧：`On the active sheet’s first supported projected view, write one linear dimension per visible model LINE (dimension line, two end ticks and a value text). More than 64 lines is refused as drawitem.cap rather than silently truncated; the annotations are static and do not update with the model.`
- en 新：`On the active sheet’s first supported projected view, dimension the visible top-level model lines, circles, arcs and full ellipses by type: a line gets a linear dimension, a circle a diameter dimension (Ø), an arc a radius dimension (R) and a full ellipse a major-axis diameter dimension (Ø); drawing-copy layers and duplicate identical geometry are skipped, a curve dimension that falls outside the sheet is skipped, and more than 64 visible model items reports the limit and refuses to write; the annotations are static and do not update with the model.`

对齐实际能力（`crates/cad-app/src/app_drawing_items.rs`、`app_drawing_items_model.rs`）：
活动图纸第一个受支持投影视图；仅顶层模型源，排除 `VIEW_`/`SECTION_`/`DETAIL_`/
`DETAILMARK_`/`CUTMARK_` 图纸复制图层；LINE/CIRCLE/ARC/ELLIPSE 按类型写线性/直径/半径/
长轴直径尺寸；同几何去重；64 条/项上限；曲线越出图纸跳过该项；注释静态不关联更新。
用户文案不出现 `drawitem.cap`/`drawitem.nothing`/`drawing.model_items` 等内部码。

### `hole.hint`（zh-CN / en）

- zh：在标准螺纹说明末尾（标准名单之后）追加
  `标准名单之外也可使用自定义公制 M<公称直径>x<螺距>，底孔直径为公称直径减螺距。`
- en：追加
  `You can also use a custom metric M<major>x<pitch> outside the standard list; its tap-drill diameter is the major diameter minus the pitch.`

标准名单（49 个标准螺纹名）与既有“底孔钻径 + 公定位装饰构造圆”说明保持逐字不变；
只补自定义公制说明，不暴露实现细节。

## 2. 测试同步

- `apps/desktop-ui/test/mechanical-hole.test.ts`（990 → **992 行**，≤1000）：
  在既有 i18n 断言处新增 2 行，验证 `en['hole.hint']` 含 `custom metric`、`zh['hole.hint']`
  含 `自定义公制`。既有标准名单 `includes(...)` 断言未放宽；自定义说明放在标准名单说明末尾，
  不破坏原名单子串断言。
- `apps/desktop-ui/test/weldcutlist-export.test.ts`：仅断言这些键存在、非空、中英不同、
  不出现参考品牌/2024，不含旧 `export_hint`/`export_placeholder` 精确文案断言，无需改动。
- `apps/desktop-ui/test/drawing-tables-panel.test.ts`：不含 `export_hint`/placeholder 文案断言，无需改动。
- `ui-copy-clean-batch*.test.ts`：扫描 `draw.kind.*` 标签/提示计数与 digest；本次改动的键
  不在 `draw.kind.*` 集合内，`LABEL_COUNT`/`HINT_COUNT` 不变，无需改动。
- `pending-copy.test.ts` / `check-i18n.py`：键数仍为 **11083**，键集未变。
- 全仓 grep `drawing.tables.export_hint`/`drawing.tables.export_placeholder`/
  `drawing.item.model_items.hint`/`hole.hint`/`drawitem.cap`：运行时代码之外仅见历史验证文档
  与上述测试；历史验证文档不改。

## 3. 文件清单

- `crates/cad-ui-core/i18n/zh-CN.json`
- `crates/cad-ui-core/i18n/en.json`
- `apps/desktop-ui/test/mechanical-hole.test.ts`
- `docs/validation-mechanical-ui-r226-uicopysync.md`（本文件）

无命令 ID/schema/minor/插件/依赖变更；`AGENTS.md` 未改。

## 4. 主控验证命令（本 lane 未运行，NOT RUN）

```bash
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py                 # 期望键数 11083
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

## 5. 风险点

- 只改文案与 1 个前端测试的 2 行断言；未运行测试，待主控执行 §4。
- `mechanical-hole.test.ts` 992 行，距 1000 行上限余 8 行；后续再加断言需拆文件。
- `mechanical-weldment-panel.test.ts` 对另一键 `weldment.panel.cutexport.placeholder`
  仍断言 `/tmp/cutlist.csv`，本轮未触碰该键，不受影响。
