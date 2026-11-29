# 工程图首片：`MAKEDRAWING` 图纸 + 标题栏 + 投影视图（2026-11-28）

新增 `drawing` 应用域与 `MAKEDRAWING`：创建一张 A4 图纸、几何标题栏和**真实的模型投影视图**
（既有 paper viewport 由表示层裁剪/投影模型几何）。整条命令一个 revision、一个撤销步。

## 1. 已接线

- **应用域**：`ApplicationDomain::Drawing`（token `drawing`）加入 `ALL`/切换器；前端
  `drawing` profile 为 SolidWorks 式域 ribbon + 左侧托盘，无命令行。
- **`MAKEDRAWING`**：无参数（Work-only canonical selector）。要求存在可绘制的模型几何（LINE/
  POLYLINE/CIRCLE/ARC/POINT 或 body display mesh），空模型按 `drawing.empty_model` 拒绝；
  layer 0 缺失按 `drawing.missing_layer` 拒绝。
- **图纸**：新建 `SheetN`（名称不冲突），A4 纸张；写入外框、视图框和右下标题栏（外框 + 横向/纵向
  分隔）共 14 条 paper-space LINE，另加 3 条 **paper-space TEXT**（标题/图号/比例，位于固定锚点）
  和与 TEXT 同批的 `Standard` 文本样式；这些是普通元素/样式行，随 `.ymodel` 持久化。
- **投影视图**：一个真实 `PaperViewport`，矩形 clip (30,60)-(277,190)，`model_to_paper` 按模型
  XY 包围盒等比缩放并居中（0.9 余量；不旋转/不镜像）；表示层按现有 clip/投影规则绘制模型几何。
- **事务/撤销**：布局行 + 14 个 paper 实体通过 validated combined batch 一次写入；实体 id 在批次前
  分配，因此显式把 `ChangeSet.scope` 标 header（否则重开后 id 计数器会回退）。撤销同时删除
  布局与标题栏行，redo 恢复。
- **标题栏字段**：`DRAWTITLE <TITLE|SHEET|SCALE> <text>` 按锚点定位并改写对应 TEXT，一 revision/
  一步撤销；相同文本是 no-op。`cad_status.layouts[].titleFields` 投影当前值；“标题栏与尺寸”面板
  显示三个输入并逐项“应用”。
- **线性尺寸**：`DRAWDIM <x1> <y1> <x2> <y2>` 取视图内两个**图纸**坐标，经 viewport 的
  paper→model 映射测出模型距离，写成 paper-space 尺寸线 + 两个端标 + 数值 TEXT（4 个实体，
  一 revision/一步撤销）；越界按 `drawdim.outside_view`、无活动图纸按 `drawing.no_sheet` 拒绝。
- **BOM**：`DRAWBOM` 按模型空间 INSERT 的块名分组计数，在活动图纸左下写 ITEM/PART/QTY 表
  （网格 + TEXT），一 revision/一步撤销；表头 `ITEM` 已存在时按 `drawing.bom_exists` 拒绝重复插入，
  无组件按 `drawing.bom_empty`、超过 24 种按 `drawing.bom_too_large` 拒绝。UI 的 BOM 按钮为真实
  命令，BOM 编辑/格式/零件号模板仍是 pending 行。
- **UI**：drawing ribbon 有“新建图纸”和“材料明细表”真实按钮；投影视图/剖视图/局部视图/智能尺寸/
  模型项目/注释/BOM 编辑/焊接符号均为逐项 `pending`（各自一句原因）。左侧“图纸”面板读 `cad_status.layouts`
  （名称、视图数、可绘制性），点行发 `SPACE #<id>`；活动图纸按 `activeSpace` 打勾。视图调色板
  保持 pending。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::drawing_sheet` | PASS（**5 passed**：一 revision/一撤销步、1 布局/1 viewport、14 线+3 TEXT、clip 中心映射；空模型拒绝；三个默认标题字段；DRAWTITLE 写入/no-op/撤销；DRAWDIM 模型距离与越界拒绝） |
| `cargo test -p cad-app --lib --locked tests::drawing::bom` | PASS（**2 passed**：PART_A×2/PART_B×1 表、重复 BOM 拒绝、undo 移除表；无组件拒绝） |
| `cargo test -p cad-app --test drawing_bom_roundtrip --locked` | PASS（**1 passed**：保存/重开保留 BOM 头与单元格） |
| `cargo test -p cad-app --lib --locked` | PASS（**3615 passed**） |
| `cargo test -p cad-domain --locked` | PASS（**294 passed**，`drawing` token/六个域） |
| `cargo test -p cad-ui-core --locked` | PASS（**1007 passed**，`MAKEDRAWING` 规范名/计数 269） |
| `cargo test -p cad-host --lib --locked` | PASS（**511 passed**） |
| `cargo test -p cad-store-zip --lib --locked` | PASS（**49 passed**；布局/元素持久化未改） |
| `cargo test -p app-web --lib --locked` | PASS（**155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2182 passed**，6 域 profile、drawing ribbon/tray、BOM 真实/编辑 pending、titleFields 解析/拒绝） |
| `cargo fmt --all -- --check` / clippy（受影响 crate）/ file-size / i18n / architecture / command-docs / fixture-manifest | PASS |
| 域 chrome 基线 | **6/6 0.000%**（软件 Chromium；新增 `drawing.png` 基线） |

**验收截图**：`apps/desktop-ui/test/golden/ui/drawing-sheet.png`，打开
`apps/desktop-ui/test/fixtures/drawing-sheet.ymodel`（120×70 矩形 + R20 圆，`drawing` 域，已执行
`MAKEDRAWING`、`DRAWTITLE TITLE "ACCEPTANCE PART"` 和 `DRAWDIM 70 90 220 90`）并切到
`Sheet1`。画面显示 A4 图框、视图框、矩形/圆投影、右下标题栏文字 `ACCEPTANCE PART` /
`SHEET 1/1` / `SCALE 1:0.60`、以及视图内 `89.74` 的线性尺寸；左侧“标题栏与尺寸”面板显示三个
字段和坐标输入，“图纸”面板 `Sheet1` 打勾。另有 `drawing-bom.png`：打开 `drawing-bom.ymodel`
（PART_A×2、PART_B×1），左下是 ITEM/PART/QTY 表（PART_A 2、PART_B 1），标题栏 `BOM DEMO`。

## 3. NOT VERIFIED / 不在范围

- 标题栏只有三个固定锚点字段（标题/图号/比例），没有多行/自定义字段；字段身份是锚点，移动
  TEXT 后 `DRAWTITLE` 会按 `drawing.title_missing` 拒绝。BOM 只有 ITEM/PART/QTY 三列、数量是
  INSERT 计数；没有零件号/描述/材料、模板/格式/排序/balloon，插入后不可编辑或删除（重复插入
  被拒绝）。图幅/比例不可编辑；视图只能由
  `MAKEDRAWING` 自动生成，不能拾取投影方向、剖切、局部放大或拖放视图。DRAWDIM 是标注几何+
  数值 TEXT，不是参数化尺寸实体，不能关联/驱动视图。
- 工程图尺寸/注释/BOM/焊件符号未实现；没有多图纸模板、图纸格式文件或与模型的关联更新。
- `MAKEDRAWING` **不写** `application_domain`（文档域保持原值）；验收夹具把域设为 `drawing`，
  真实使用中需要另发 `DOMAIN drawing` 切换 profile。
- 截图是软件 Chromium，仅布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android 运行时
  NOT VERIFIED。
