# Drawing 投影视图：`DRAWVIEW FRONT|RIGHT`（2026-11-28）

在一张图纸上增加第二个持久化 paper viewport：把模型几何旋转到请求的投影平面并在专用图层上
生成扁平的投影副本，原视图与新视图各自只显示自己的图层。副本与视口随 `.ymodel` 保存。

## 1. 已接线

- **命令**：`DRAWVIEW FRONT|RIGHT`（Work-only）解析为 `DrawingView` payload；无活动图纸
  `drawing.no_sheet`、没有首个视图 `drawing.no_view`、已有投影视图 `drawing.view_limit`、
  重复图层 `drawing.view_exists`、不支持方向 `drawing.view_unsupported` 拒绝。
- **投影**：FRONT 把模型 `(x,y,z)` 旋转到 `(x,z,-y)`，RIGHT 到 `(y,z,-x)`；随后把 z 归零，
  得到真正的 paper 平面副本。只复制/投影 LINE、POLYLINE、POINT；圆/弧/body 的投影（椭圆合成/
  消隐轮廓）未实现，模型没有可投影线条时按 `drawing.view_empty` 拒绝。
- **图层/视口**：创建 `VIEW_TOP` 与 `VIEW_<DIR>` 两个图层；原视口改为只看 `VIEW_TOP`，
  新视口只看 `VIEW_<DIR>`（每个 viewport 用 layer_overrides 冻结其它图层）。两个视口各占图纸
  左右半区，clip 与 model_to_paper 都由各自投影副本的 XY 包围盒拟合。图层 + 实体 + 布局行
  在同一 revision/撤销步写入。
- **持久化**：副本是普通模型元素、视口在布局表行、图层在 layer 表，均随 `.ymodel` 保存；
  打开后两个视口与图层原样恢复。
- **UI**：drawing ribbon 的“投影视图”改为真实 `DRAWVIEW FRONT`；新增“其它投影方向”pending
  行（RIGHT 可经命令行执行；剖视/局部视图未实现）。section/detail/annotation 仍 pending。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --test drawing_projected_view --locked` | PASS（**2 passed**：两个 viewport、top/front 图层各 8 条副本、保存/重开恢复；第二个投影视图按 `drawing.view_limit` 拒绝） |
| `cargo test -p cad-app --lib --locked` | PASS（**3617 passed**） |
| `cargo test -p cad-domain --locked` | PASS（**295 passed**） |
| `cargo test -p cad-ui-core --locked` | PASS（**1007 passed**，276 条命令词表） |
| `cargo test -p cad-host --lib --locked` | PASS（**512 passed**） |
| `cargo test -p cad-store-zip --lib --locked` / `app-web --lib` | PASS（**49 / 155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2183 passed**，drawing ribbon 真实投影 button + pending 其它方向） |
| `cargo fmt --all -- --check` / clippy / file-size / i18n / architecture / command-docs / fixture-manifest | PASS |
| 域 chrome 基线 | **6/6 0.000%**（软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/drawing-projected.png`，打开
`drawing-projected.ymodel`（100×60×40 线框盒，`MAKEDRAWING` + `DRAWVIEW FRONT`），切到
`Sheet1` 并 `PLAN`/`FIT`。画面左半是 100×60 顶视图，右半是 100×40 前视图，图纸框/标题栏完整；
左侧图纸面板显示 `Sheet1 · 2 个视图`。

## 3. NOT VERIFIED / 不在范围

- 投影副本是**静态几何**：模型改变后不会自动更新，也没有关联视图/消隐线/剖面线；只支持
  LINE/POLYLINE/POINT，圆/弧/实体投影未实现。每个图纸最多一个投影视图（`drawing.view_limit`）。
- 剖视图、局部视图、投影方向交互拾取、注释/尺寸编辑仍 pending；副本也会出现在模型空间图层上
  （专用 `VIEW_*` 图层），真实产品应隐藏。
- 真实 GPU、真机与其他载体运行时 NOT VERIFIED；截图仅软件 Chromium 布局证据。
