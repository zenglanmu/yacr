# 打印/出图（plot：纸空间布局 → 光栅 PNG 或矢量 SVG/PDF）

规范 §3.3（纸空间布局、视口矩形裁剪、视图变换与比例）、§5.2/§6/§8（离屏渲染）、
§19（CLI 结构化输出）。相关文档：`docs/layouts.md`（视口几何与表示层）、
`docs/headless-render.md`（无头 GPU 与回读纪律）、`docs/cli.md`（CLI 契约）。

本文描述 `plot` 能力的契约与已实现范围：把一个具名纸空间布局按纸张尺寸、页边距、旋转
与打印比例映射到给定像素画布，用现有无头 GPU 回读 + PNG 编码写出光栅文件；或用纯 CPU
矢量路径写出 SVG/PDF；并说明导入的 PLOTSETTINGS 数据、**缺省页**的显式来源，以及明确
未实现的部分（HPGL、打印样式表）。

## 1. 能力与数据流

```
DWG ──cad-connector-acadrust::plot──▶ cad-db plot_settings 表
                                          │
布局名 ──cad-representation::enumerate_layouts──▶ LayoutId
                                          │
cad-representation::build_paper_space ────▶ 纸面坐标(mm)表示（视口变换已应用）
                                          │
cad-representation::plot::plan_plot ──────▶ PlotPage（像素画布 + paper→pixel 仿射）
                                          │
cad-cli-tools::run_plot ──────────────────▶ 仿射到像素 → SceneCache → wgpu 离屏 →
                                             read_target_rgba → encode_png → PNG
```

- **纸空间布局**：`plot` 操作选择一个具名布局（`--layout <name>`，缺省取第一个布局）。
  布局来自数据库真实布局表，不发明布局。
- **纸张尺寸/页边距/旋转/比例**：来自该布局的 `PlotSettingsRecord`（见 §3）。
- **视口变换**：`build_paper_space` 已把每个受支持视口的 `model→paper` 变换应用到模型
  几何并按视口矩形裁剪；因此 1:100 这类比例由视口携带，`plot` 不重复施加。
- **像素映射**：`plan_plot` 把纸张毫米映射到像素画布，处理页边距、旋转（0/90/180/270
  及任意角，任意角经 `to_radians` 计算）与打印比例（对纸张内容的缩放）。
- **出图**：CLI 用 `Renderer::render` 绘制、`read_target_rgba` 回读、`encode_png` 编码，
  原子写入 PNG。

## 2. 纯规划器（无 GPU）

`cad-representation::plot` 是纯函数模块，无 GPU、无窗口、无数据库副作用，可独立单测：

| 项 | 角色 |
|---|---|
| `PlotScale { numerator, denominator }` | 纸张内容的统一打印比例；`factor()` 取分数 |
| `PlotTarget::Dpi(f64)` / `PlotTarget::Pixels{width,height}` | 画布尺寸的两种给定方式 |
| `PlotPage` | 结果：`width`、`height`、`dpi`、`pixels_per_mm`、`rotation_degrees`、`printable_mm`、`paper_to_pixel` |
| `PlotPage::map_paper_point` | 纸张毫米 → 像素（y 向下，图像约定） |
| `PlotPage::map_model_point` | 模型点经受支持视口 → 像素；不支持视口返回 `None` |
| `plan_plot` / `plan_plot_rotated` | 由记录（+ 显式角度）生成 `PlotPage` |
| `plan_plot_for_record` | 直接使用记录内的 `scale_numerator/denominator` |
| `normalize_degrees` | 角度归一化到 `[0, 360)` |
| `to_millimetres` | 英寸→毫米；`Pixels` 无物理尺寸，显式 `Unsupported` |

语义要点：

- **画布 = 可打印区域**：页边距之外的纸张边框不进入输出，画布尺寸由 `纸张尺寸 − 页边距`
  在旋转后的外接框决定。
- **旋转**：纸面为 y 向上（制图约定），画布为 y 向下（图像约定）；`plan_plot` 的
  `paper_to_pixel` 已包含 y 翻转，90°/270° 交换画布宽高。CLI 再翻转一次得到渲染器需要的
  y 向上像素空间，两者互逆，不会二次翻转。
- **比例**：`PlotScale` 缩放纸面内容本身。**纸空间布局出图通常为 1:1**（`layout_plot_scale`）；
  模型空间 1:100 由视口变换承担。二者分离，避免比例被重复施加。
- **校验**：纸张尺寸/页边距/比例非正、非有限，或页边距吃光可打印区，均返回显式
  `InvalidInput`；`Pixels` 纸张单位无 DPI 时返回 `Unsupported`。

单测覆盖：A4@300dpi、A4 90° 旋转后的画布与角点、页边距扣除、1:100 比例、1:100 视口
模型点→像素、`Pixels` 适配与居中、任意角旋转、单位换算、缺省页。

## 3. 导入：PLOTSETTINGS 与布局内嵌字段

`cad-connector-acadrust::plot`（新模块，**不修改** `src/entity.rs`）在布局读取后运行，按优先级
读取两处来源：

1. **独立 `ObjectType::PlotSettings` 对象**（DXF PLOTSETTINGS）：通过 `owner` 指向布局
   对象句柄关联；同一布局下优先级最高。DXF group 1 `page_name` 是**页面设置名**，作为
   该布局的 `page_setup_name` 绑定导入，从不用来猜对象属于哪个布局。
2. **布局对象 `ObjectType::Layout` 的内嵌 plot 字段**（native DWG 的存储方式）。

关联**必须**经句柄：数据库 `LayoutId` 由块记录名（`*Paper_Space`）键控，而 `Layout`
对象携带显示名（`Layout1`）与块记录句柄；按名字直接比较会把两者错配。

映射到 `cad-db::PlotSettingsRecord` 的字段：

| acadrust 字段 | 数据库字段 |
|---|---|
| `PlotSettings.paper_size` / `Layout.paper_size` | `paper_size_name` |
| `paper_width` / `paper_height` | `paper_width` / `paper_height`（原样，单位见 `paper_units`） |
| `margins.{left,bottom,right,top}` / `plot_margin_*` | `PlotMargins` |
| `rotation`（枚举）/ `Layout.plot_rotation`（code） | `PlotRotation`（经 `to_degrees` 归一） |
| `scale_numerator` / `scale_denominator` | 同名字段 |
| `plot_type` | `PlotType` |
| `paper_units` | `PlotPaperUnits` |
| `printer_name` / `plot_printer_name` | `device_name`（空/`none_device` = `None`，只存名称） |
| `current_style_sheet` / `plot_style_sheet` | `plot_style_sheet`（空/`none_device` = `None`，只存名称） |
| `page_name` / `plot_page_name` | `page_setup_name`（经 `validate_page_setup_name`；无效名不落库） |

`has_paper()` 要求宽高均为正；零尺寸记录视为“无数据”不落库——否则会伪装成已导入但不可用
的配置。落库记录 `provenance = Imported`。

记录能表达的就是上表字段 + 三个名称。源里其余 plot 字段被读取但本构建**不建模**，任何非缺省值
各产出稳定 `import.*` 诊断（都计入 `Partial`），不静默丢弃：

| 源字段 | 诊断 |
|---|---|
| `current_style_sheet` / `plot_style_sheet` 非空 | `import.plot_style_unsupported`（名称入库并可往返，CTB/STB 笔表不应用） |
| `shade_plot_mode` 非 `AsDisplayed`（group 76） | `import.shade_plot_unsupported` |
| `scale_type`（group 75）不是 `CustomScale`（1，fit 或标准比例码） | `import.plot_scale_unsupported`（142/143 比值仍按源入库） |
| `origin_x/y`（46/47）非零或 `plot_centered` 置位 | `import.plot_offset_unsupported` |
| 窗口 48/49/140/141 非零 | `import.plot_window_unsupported` |
| `plot_view_name`（group 6）非空 | `import.plot_view_unsupported` |
| `plot_hidden`/`plot_viewport_borders`/`scale_lineweights` 等不应用的 flags | `import.plot_flags_unsupported`（`plot_centered` 归 offset、`use_standard_scale` 归 scale） |
| `page_setup_name` 不能作为存储名 | `import.page_setup_name_unsupported` |

### 3.1 导出/导入：存储页面设置写回 LAYOUT 与 ACAD_PLOTSETTINGS

命名页面设置库（`document.json` `variables.page_setups`，`NamedPageSetup`）在 DXF/DWG 中是
`ACAD_PLOTSETTINGS` 字典下的独立 `PLOTSETTINGS` 对象（字典键 = 页面设置名，对象 owner =
字典句柄、`page_name` = 名称）。导出把库里每一行按 save 顺序写成这样的对象并在字典加条目；
导入从 `ACAD_PLOTSETTINGS`（header 句柄或根 named-objects 字典条目）读回
`DocumentPageSetups`：每行用与 `PlotSettingsRecord` 相同的字段映射 + `NamedPageSetup` 的
确切校验规则；无效/多出的行（空纸名、非正尺寸/比例、重名、超过 32 行、条目不是
`PLOTSETTINGS`）按 `import.page_setup_library_unsupported` 具名跳过，不修复/截断；
非缺省未建模字段（CTB/STB、shade plot、fit/标准比例、偏移居中、窗口、打印视图、flags）
同样产出 §3 列出的 `import.*` 诊断（主体为 `named page setup '<name>'`）。**空库是缺省**：
默认文档不引入任何 `PlotSettings` 对象、`ACAD_PLOTSETTINGS` 字典保持空。

`cad-connector-acadrust::export::write_page_setups` 在 DXF/DWG 写出前，把每个已存
`PlotSettingsRecord`（`provenance` 为 `Imported` 或 `Authored`；查询时的 `DefaultPage` 回退不是
存储数据，不写）写入输出文档中同名 `LAYOUT` 记录的 `AcDbPlotSettings` 内嵌字段，**不另建**布局
自有的独立 `PLOTSETTINGS` 对象（独立对象只用于上面的命名库行）。写出的字段：`paper_size`/`paper_width`/`paper_height`（4/44/45）、
margins（40–43）、`paper_units`（72）、`plot_rotation`（73）、`plot_type`（74）、
`plot_scale_numerator`/`plot_scale_denominator`（142/143，`plot_scale_type` 写 `CustomScale`=1，
因为记录存的就是自定义比值）、`plot_printer_name`（2）、`plot_style_sheet`（7）、
`plot_page_name`（1；`None` 写空串）。未建模字段（偏移/居中、窗口、打印视图名、flags、shade plot）
**不写**，保持输出布局的缺省值，不臆造。

关联：本导出不写数据库布局结构，输出文档只有默认纸空间页签 `Layout1`。数据库布局按显示名（大小写
不敏感）匹配输出 `LAYOUT`；数据库恰好一个布局且输出恰有一个纸空间页签时，即使显示名不同也把该页面
设置写到这唯一页签（所有值逐字保留，布局显示名差异以 `export.plot_settings_single_tab` note 说明）；
其余没有匹配 `LAYOUT` 的已存页面设置**不**挂到别的布局，而是产出具名
`export.plot_settings_not_written`（`Dropped`，计入 dropped，完整性为 `Missing`）。
命名库行若无法写出（输出文档没有可用的 `ACAD_PLOTSETTINGS` 字典或字典已有同名条目）产出
`export.page_setup_not_written` 并计入 dropped。

默认文档（没有已存页面设置）不写也不报：不引入 `PLOTSETTINGS` 对象，`Layout1` 保持 writer 缺省值，
数据库里有布局行但没有页面设置也不改变输出字节；命名库为空时 `ACAD_PLOTSETTINGS` 字典保持空。
DWG 与 DXF 走同一输出文档（上游 `DwgWriter` 写出
LAYOUT 的 plot 字段）；证据仍只是上游 reader 的自回读，不是厂商兼容性结论。

## 4. 精确 vs 缺省/Partial

- **Imported（精确）**：记录来自上述两处来源之一，字段原样保存，`provenance =
  Imported`。CLI JSON 的 `paper.provenance = "imported"`。
- **DefaultPage（显式缺省，非精确）**：布局在本文件中**没有**任何 plot 数据时，
  `DrawingDatabase::plot_settings_for` 返回一张显式的缺省页：**ISO A4（210 × 297 mm）**、
  零页边距、无旋转、1:1，`provenance = DefaultPage { reason }`，CLI JSON 的
  `paper.provenance = "default_page"` 且 `paper.default_reason` 给出原因。A4 是 ISO 标准值，
  不是厂商/打印机配置；缺省页只为“可出图”提供一个中立画布，不声称来自文件。
- **Synthetic（合成场景）**：输入 DWG 没有任何纸空间布局时，`plot` 仍用内存中的合成 A4
  纸面（含矩形框与对角线）走完规划器与编码器，并在 JSON 标记
  `layout.synthetic = true`。合成图仅验证链路，不构成对导入图形的证据。
- **Partial（显式不完整）**：视口若非受支持状态（透视、扭转、倾斜、非矩形裁剪、缺失比例
  等），`build_paper_space` 按既有契约产出 `Partial` 诊断、不猜变换；该视口内容缺席，
  但图纸本身与其受支持内容仍会出图，`completeness` 如实反映。此逻辑与
  `docs/layouts.md` 一致，`plot` 不改写它。导入阶段读到但未应用的 plot-style 引用/
  非缺省 shade plot、fit/标准比例、偏移居中、窗口、打印视图、未建模 flags 也计入
  `Partial`（`import.*` 诊断），见 §3、§8。

## 5. 回读纪律

`plot` 复用 `cad-render-wgpu` 无头路径，严格遵守 `docs/headless-render.md`：

- GPU 提交封装在渲染器内部；CLI 只经 `cad-render-wgpu` 公开接口拿到图像字节，**不**直接
  `use wgpu`。
- **整幅 GPU→CPU 回读仅发生在“取一帧作证据”的离屏诊断路径**；`plot` 正是这样一次证据
  输出，绝不在生产合成中逐帧回读。
- `renderer.set_poll_timeout(600s)`：软件适配器（Mesa lavapipe）的大帧可合法超时，避免把
  慢速 CPU 帧误报为设备丢失。
- 无适配器时返回显式 `gpu_failure`，绝不空成功；PNG 仅在成功出帧后原子写入。

## 6. CLI 契约

```
cad-cli-tools plot <input.dwg> [--layout <name>] [--dpi <f64>|--width <u32> --height <u32>]
                              [--plot-format png|svg|pdf] [--png <file>] [--out <file>] [--locale <tag>]
```

- `--layout <name>`：布局名（显示名或块记录名，大小写不敏感）；缺省取第一个布局。找不到
  时报 `invalid_input` 并列出可用布局。
- `--dpi <f64>`：由纸张尺寸推导画布；与 `--width/--height` 二选一（给了 DPI 用 DPI）。
  非正/非有限/非数字为用法错误（退出码 2）。
- `--width/--height`：像素画布（缺省 1280 × 720），按纸张外接框等比适配并居中（letterbox）。
- `--plot-format`：`png`（缺省，无头 GPU 光栅）| `svg` | `pdf`（纯 CPU 矢量，不需要 GPU）。
- `--png <file>`：输出文件路径（对任意格式均适用）；缺省按格式取扩展名
  `<stem>.plot.png` / `<stem>.plot.svg` / `<stem>.plot.pdf`。仅在成功后原子写入。

结果 JSON（stdout，`--out` 时写文件）：

```json
{
  "schema_version": 1,
  "operation": "plot",
  "layout": { "id": 1, "name": "Layout1", "synthetic": false },
  "width": 320,
  "height": 452,
  "dpi": 38.7,
  "paper": {
    "size_name": "ISO_A3_(297.00_x_420.00_MM)",
    "width": 297.0,
    "height": 420.0,
    "units": "millimeters",
    "rotation_degrees": 90.0,
    "printable_mm": [273.0, 396.0],
    "scale": { "numerator": 1.0, "denominator": 1.0, "factor": 1.0 },
    "provenance": "imported",
    "default_reason": null
  },
  "output": "/tmp/a4-layout.plot.png",
  "bytes": 4321,
  "pixels": { "non_background": 578, "coverage": 0.0026, "distinct_colors": 2 },
  "frame": { "draw_calls": 1, "vertices": 2, "triangles": 0 },
  "timings": { "plan_ms": 0.01, "gpu_ms": 169.5, "total_ms": 215.0 },
  "adapter": { "backend": "vulkan", "name": "llvmpipe (LLVM 21.1.8, 128 bits)", "device_type": "cpu" },
  "completeness": {
    "status": "partial",
    "items": ["layout 'Layout1' requests plot scale type ScaleToFit (DXF group 75 = 0); …"]
  },
  "status": "ok",
  "note": "raster paper-space plot; no vector PDF/HPGL export and no plot styles (see docs/plot.md)"
}
```

`status` 恒为 `"ok"`（失败走向结构化错误文档，退出非零）。`paper.provenance` 与
`default_reason` 是判断精确性的唯一依据。

## 7. 测试与证据

- `cad-db`：plot 表可缺省 + 缺省页、记录往返（旋转/页边距）、未知布局写入被拒。
- `cad-connector-acadrust`：`fixtures/plot/a4-layout.dwg`（**合成**，acadrust `DwgWriter`
  产出）导入后取到独立 PLOTSETTINGS 的 A3/90°/12mm 值；无记录布局解析为显式缺省 A4。
  另有纯逻辑与端到端契约：非空 plot style 表引用产出 `import.plot_style_unsupported`、
  空/缺省引用不产出（`a_referenced_plot_style_sheet_is_reported_unsupported`、
  `a_layout_without_a_plot_style_sheet_is_not_reported_unsupported`）。
- 页面设置导出往返（`export/tests/page_setup.rs`，仅 acadrust 上游 writer/reader 自回读）：
  带非默认纸张/旋转/比例/边距/设备名/样式表名/页绑定的合成数据库经 DXF 与 DWG 导出→导入逐字段
  等价、第二次往返稳定；默认文档与「有布局行但无页面设置」文档输出字节一致且不新增
  `PLOTSETTINGS` 对象；单布局异名页签映射有 `export.plot_settings_single_tab` note 且值往返；
  多布局中无匹配 `LAYOUT` 的页面设置产出 `export.plot_settings_not_written` 并计入 dropped；
  未建模字段（fit 比例/偏移居中/窗口/打印视图/flags/shade/CTB）导入仍各自产出 `import.*` 诊断
  （Partial）；`import.plot_style_unsupported` 的收窄点：样式表名入库并往返、笔表不应用仍报该码。
  命名页面设置库（`ACAD_PLOTSETTINGS`）DXF/DWG 往返逐行等价（`the_named_page_setup_library_round_trips_through_dxf`/
  `..._through_dwg`）；不可存储行（零纸张、重名、非 PlotSettings 条目）具名跳过并保持有效行
  （`named_page_setup_rows_that_cannot_be_stored_are_reported_and_skipped`）。
- `cad-representation`：规划器纯单测（§2）。
- `cad-cli-tools`：`plot` 名称解析；缺文件在任何 GPU 工作前 `invalid_input`；未知布局
  `invalid_input`；在 lavapipe 上对合成 fixture 出图，断言 PNG 非空且 IHDR 尺寸与请求一致、
  `non_background > 0`、`paper.provenance == "imported"`。

复现（原生、软件 Vulkan；此处钉住软件 ICD 仅为无 GPU 环境复现与确定性，本机验证请去掉该
变量改用真实 GPU）：

```bash
VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json \
  cargo test -p cad-cli-tools -p cad-representation -p cad-connector-acadrust -p cad-db --locked
```

实际执行证据由控制器汇总到 `docs/validation.md`，**本文不代填**。

## 8. 明确未实现（gap）

- **打印样式表（CTB/STB）不应用（引用已读、显式 Unsupported）**：
  `PlotSettings.current_style_sheet` 与 `Layout.plot_style_sheet` 现**被读取**，但名称本身
  无法表达颜色/线宽/淡显映射（acadrust 只暴露引用名，不暴露解析后的表值），因此笔表本身
  不加载、不应用；颜色/线宽仍按既有实体样式渲染。**名称本身入 `plot_style_sheet` 并可经 DXF/DWG
  导出→导入往返**（见 §3.1）；**带非空样式表引用的布局会产出显式
  `import.plot_style_unsupported` 诊断**（`cad-connector-acadrust::plot`），导入报告据此
  把完整性降为 `Partial`，不再静默成功。
- **打印机/绘图仪配置未实现**：`device_name`（源 `printer_name`/`plot_printer_name`）只作为
  名称入库并经导出写回 `plot_printer_name` 往返；不应用任何设备/PC3 配置，输出尺寸由用户
  DPI/像素决定，不查询系统打印机能力。
- **`Pixels` 纸张单位**：无物理尺寸，规划器显式 `Unsupported`，需用户给 DPI。
- **渲染色 / 隐藏线 / 着色模式**：`shade_plot_mode`、`shade_plot_dpi`、
  `shade_plot_resolution`、`plot_hidden` 等未应用；`plot` 走统一的 2D 线/网格渲染。
  非缺省 shade plot 模式（`ShadePlotMode != AsDisplayed`）现产出显式
  `import.shade_plot_unsupported` 诊断，非缺省 `plot_hidden`/`plot_viewport_borders`/
  `scale_lineweights` 等 flags 产出 `import.plot_flags_unsupported`；这些字段不导出
  （导出布局保持缺省值），同样不静默。
- **打印偏差/居中标志**：`plot_centered`、`origin_x/y`、`paper_image_origin_*` 未应用；
  当前画布总是居中纸张可打印区。非缺省偏移/居中产出 `import.plot_offset_unsupported`，
  非零窗口产出 `import.plot_window_unsupported`，非空打印视图名产出
  `import.plot_view_unsupported`；不导出。
- **打印比例类型（fit / 标准比例）**：记录只存自定义比值 `scale_numerator:scale_denominator`，
  不存 group 75 的 fit/标准比例选择。源不是 `CustomScale` 时产出
  `import.plot_scale_unsupported`（142/143 比值仍按源入库）；导出把存储的比值写成
  `CustomScale`（1），不声称保留 fit/标准选择。
- **黄金图未入库**：合成 fixture 只固定链路，不构成兼容性或视觉黄金证据。
- **HPGL 未实现**：矢量导出只提供 SVG/PDF，HPGL 属独立工作。
- **SVG/PDF 中未整形的文字**：文字在表示层已按字体整形为线段时进入矢量输出；若某实体
  仅剩 `DisplayPrimitive::Text`（无字体可用），矢量路径显式报告 `vector.text_unshaped`
  而不丢图，不伪造文字。
- **PDF 无字体/图像嵌入**：仅路径；不嵌入字体、不写图像 XObject。

以上未实现项均**不伪造成功**：相关字段未读取即不声称支持，读取后不能应用的（plot-style
引用、非缺省 shade plot、fit/标准比例、偏移/居中、窗口、打印视图、未建模 flags）以显式
`import.*` 诊断报告；不能写出的已存页面设置以 `export.plot_settings_not_written` 报告；
缺省页与合成场景都有显式 provenance 标记。

## 9. 矢量导出（SVG/PDF，CPU-only）

`--plot-format svg|pdf` 走纯 CPU 矢量路径：复用相同的布局选择、`plan_plot_for_record`
与 `build_paper_space`（视口变换已应用、INSERT 已展开），由
`cad-representation::plot_vector` 收集 `DisplayRepresentation` 为路径文档，再序列化。
该路径**不创建 GPU 设备**，因此不需要 Vulkan/lavapipe，也可在无适配器的机器与单元测试
中运行。

- SVG：自包含 XML，`width/height/viewBox` 用毫米，`stroke-width` 为毫米；y 轴在写出时
  按页面高度翻转（文档坐标为 y-up 毫米）。
- PDF：最小单页 PDF 1.4，`/MediaBox` 为毫米对应的点；路径描边/填充；每个不同透明度
  生成一个 ExtGState `/ca`/`CA`，经页面 `/Resources /ExtGState` 引用并以 `gs` 选择，
  写入后恢复不透明；全不透明文档不产生透明度对象。
- 完整性：无法表达为路径的图元（未整形文字、图像、未展开实例、空网格、退化/非有限
  折线）逐项产生稳定诊断码（`vector.*`）并降级 `completeness`，绝不静默丢图。网格基色
  纹理同理：SVG/PDF 只有路径、没有图像通道，因此带纹理的网格按其几何写出并附一条
  `vector.mesh_texture_unsupported` 诊断（键名逐个列出），而不是让成品看起来像未贴图的
  图纸；需要纹理时用 `--plot-format png`。
- 报告 JSON 增加 `format`，矢量路径给 `width_mm/height_mm/paths`，输出文件由 `--png`
  指定，缺省追加所选格式扩展名（不会把矢量写进 `.png` 名字）。

矢量导出仍是**路径级**：不按打印样式改色、不做线宽复杂段、不嵌入字体。真实图纸的矢量
视觉验收需按 `docs/testing-dwg.md` 单独记录，合成 fixture 只证明链路。
