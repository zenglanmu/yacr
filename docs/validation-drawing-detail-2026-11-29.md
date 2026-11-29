# 工程图局部视图：DETAILVIEW（2026-11-29）

`DETAILVIEW cx cy r` 用模型坐标中的一个圆作边界，把**顶部视图的模型 LINE/POLYLINE** 裁剪到圆内、
放大后画在 `DETAIL_<id>` 图层上，并新增 paper viewport 与 `DETAIL A` 纸张标签。几何与视图随
`.ymodel` 持久化，一次撤销同时移除 viewport、图层与裁剪副本。

## 1. 已接线

- **边界**：圆心/半径必须有限，半径 `0 < r ≤ 10000`（`drawing.detail_radius` / `drawing.detail_center`）；
  圆内没有任何 LINE/POLYLINE 时按 `drawing.detail_empty` 拒绝；已有三视图时按
  `drawing.detail_limit` 拒绝。
- **裁剪**（`app_drawing_detail.rs`）：对每条模型直线/折线逐段求与圆盘的交区间（二次方程），
  只复制圆内子段并把 z 压平；零深度的边自然被丢弃。圆内点数/段数无固定上限，但只处理线/折线。
- **图层与视图**：`DETAIL_<layer-id>` 图层写裁剪线（`draw_order` 8000+）、边界 CIRCLE 与纸张
  `DETAIL A` 标签（4 mm）。基础 viewport 收到左半幅并冻结该图层；若图纸已有第二个视图，它收到
  右上带（y ≥128）并按自身可见图层的几何重新拟合，局部视图用右下带（y ≤120）；否则局部视图用
  右半幅。新 viewport 冻结其它所有图层。
- **撤销/持久化**：一个事务含实体、图层与 layout patch；一次撤销移除全部三部分。局部视图是普通
  图层/实体/viewport，保存/打开自动恢复。
- **前端**：drawing 域托盘新增“局部视图”面板（CX/CY/R + 创建），写 `DETAILVIEW ...`；ribbon 的
  detail pending 位与其 i18n 键已删除。命令词表升到 281。
- **明确未实现**：父视图上的圆圈与引线、非圆形（矩形/样条）边界、从侧视/剖视取局部、局部视图
  关联更新、多个局部视图的自动排版、模型圆/弧/实体的裁剪（只处理线/折线）。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::detail` | PASS（**4 passed**：裁剪/圆边界/标签/一次撤销；侧视图收右上与第三视图；非法圆/空区域/第三个局部视图拒绝；无图纸拒绝） |
| `cargo test -p cad-app --test drawing_detail_view --locked` | PASS（**1 passed**：保存/安装后 2 viewport、`DETAIL_` 图层、边界圆、`DETAIL A`、裁剪点在圆内） |
| `cargo test -p cad-app --lib --locked` | PASS（**3629 passed**） |
| `cargo test -p cad-ui-core --locked` | PASS（**1007 passed**，命令词表 281） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2188 passed**：DETAILVIEW 命令行、托盘槽位） |
| `cargo fmt --all -- --check` / clippy（cad-app、cad-ui-core、cad-store-zip、cad-db、cad-domain，`-D warnings`） / file-size / i18n（3939 keys） / architecture / command-docs / fixture-manifest / `git diff --check` | PASS |
| 域 chrome 基线 | **6/6 0.000%**（drawing 基线因新增托盘面板已更新；软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/drawing-detail.png`。fixture 为 100×60×40 线框盒
（顶面含 10×10 小矩形）+ `MAKEDRAWING` + `DETAILVIEW 75 40 18`：左半幅是基础视图，右半幅是放大
的圆形局部视图（圆内小矩形被放大、圆外线段被裁掉），图签上方 `DETAIL A`，Sheets 面板“2 个视图”，
左侧“局部视图”面板显示 CX/CY/R 与创建按钮。

## 3. NOT VERIFIED / 不在范围

- 只从顶部视图裁剪 LINE/POLYLINE；圆/弧/实体显示网格、非圆形边界、父视图标记、侧视/剖视来源与
  关联更新均未实现。
- 局部视图是扁平副本，不随模型修改更新；每张图纸最多 3 个视图（基础 + 侧视/剖视 + 局部）。
- 截图是软件 Chromium 的布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android/Web 运行时
  **NOT VERIFIED**。
