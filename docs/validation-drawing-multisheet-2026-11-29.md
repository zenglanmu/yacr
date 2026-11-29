# 多图纸工程图：NEWSHEET 与按图保存的 BOM/副本图层（2026-11-29）

`NEWSHEET` 追加一张 A4 图纸（与 `MAKEDRAWING` 相同的 sheet 边框、标题栏和基础 viewport），
命名 `SheetN` 并切到新图纸；`SPACE #<id>` / 图纸面板切换。BOM 行集与列模板改为**每张图纸一份**，
`SECTION_*`/`DETAIL_*`/`VIEW_*` 副本图层只在所属图纸的 viewport 可见。

## 1. 已接线

- **NEWSHEET**：复用 `MAKEDRAWING` 的 sheet 创建路径（同一事务/撤销步），但生成下一个
  `SheetN` 名称并切换 `active_space`；无文档/空模型按既有 `drawing.empty_model` 拒绝。
- **BOM 按图保存**：`SessionState.drawing_bom` 从单表改为 `Vec<DrawingBomTable>`；
  `DRAWBOM` 只追加/替换活动图纸的表，`BOMSET`/`BOMDELETE`/`BOMTEMPLATE` 只改活动图纸。
  保存时所有表的行扁平写入 `tables/drawing-bom.json`（行已带 `sheet`），非默认模板表每张图纸
  一行写入 `tables/drawing-bom-template.json`；打开时按 sheet 分组解码并逐表校验 layout 存在。
- **副本图层按图隔离**：新 sheet 的基础 viewport 冻结已存在的 `VIEW_*`/`SECTION_*`/`DETAIL_*`
  图层；`DRAWVIEW`/`SECTIONVIEW`/`DETAILVIEW` 创建的新图层会同时冻结到**其它所有 layout** 的
  每个 viewport（同一事务，含各自 layout patch）。
- **每图纸的剖视判断**：`drawing.section_exists` 只在该 layout 的某个 viewport 仍显示 `SECTION_*`
  图层时触发；别的图纸的剖视不再阻塞本图纸。
- **持久化/撤销**：多 layout patch 与实体/图层 patch 同一事务；一次撤销同时移除新 sheet 的实体、
  layout 与对其它 layout 的冻结修改。
- **前端**：drawing ribbon 新增真实“新建图纸”项（`NEWSHEET`）；Sheets 面板/底部标签由
  `cad_status.layouts` 驱动（已有），点行/标签发 `SPACE #<id>`。
- **明确未实现**：多图纸 BOM 汇总/全局序号、图纸模板文件、跨图纸视图引用、sheet 复制/重排/删除、
  活动空间撤销恢复（撤销只回滚文档，与 `MAKEDRAWING` 相同）。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::multisheet` | PASS（**3 passed**：追加/命名/切换/一步撤销；BOM 行与模板按图独立；剖视/局部图层按图纸可见与跨图纸冻结） |
| `cargo test -p cad-app --test drawing_multisheet --locked` | PASS（**1 passed**：两张图纸的 BOM 行/模板/注释保存并重开） |
| `cargo test -p cad-app --lib --locked` | PASS（**3635 passed**） |
| `cargo test -p cad-ui-core --locked` | PASS（**1007 passed**，命令词表 283） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2189 passed**：ribbon 含 NEWSHEET） |
| `cargo fmt --all -- --check` / clippy（cad-app、cad-ui-core、cad-store-zip、cad-db、cad-domain，`-D warnings`） / file-size / i18n（3943 keys） / architecture / command-docs / fixture-manifest / `git diff --check` | PASS |
| 域 chrome 基线 | **6/6 0.000%**（drawing 基线因 ribbon 新增按钮已更新；软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/drawing-multisheet.png`。fixture 为 100×60 模型
+ 两个 `PART_A` 插入 + `MAKEDRAWING` + `DRAWBOM`（Sheet1）+ `NEWSHEET` + `DRAWBOM` +
`DRAWTITLE TITLE "SHEET TWO"` + `DRAWNOTE 35 185 "SECOND SHEET DETAILS"`。截图为 Sheet2：
底部 `Model | Sheet1 | Sheet2` 三个标签、Sheets 面板“2 张图纸”且 Sheet2 勾选，标题栏
`SHEET TWO`，图纸左上注释，左下为 Sheet2 自己的 BOM 表。

## 3. NOT VERIFIED / 不在范围

- 只有 A4、单一基础视图的 sheet 生成；没有跨图纸 BOM 汇总/全局序号、图纸模板、sheet 复制/重排/
  删除、跨图纸关联视图与图纸专用注释样式。
- 撤销不恢复会话的 `active_space`（与 `MAKEDRAWING` 的既有行为一致，已记录）。
- 截图是软件 Chromium 的布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android/Web 运行时
  **NOT VERIFIED**。
