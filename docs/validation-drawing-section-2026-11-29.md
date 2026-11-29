# 工程图剖面视图：SECTIONVIEW（2026-11-29）

`SECTIONVIEW x1 y1 x2 y2` 用模型坐标中的一条**轴对齐直线**作剖切平面，对单个实体体取剖：
在 `SECTION_<id>` 图层写剖面矩形与固定 45° 剖面线，加第二个 paper viewport 和
`SECTION A-A` 纸张标签。父视图冻结剖面图层，几何与视图随 `.ymodel` 持久化并可一步撤销。

## 1. 已接线

- **剖切**（`app_drawing_section.rs`）：活动 paper 图纸必须有基础视图；文档已有 `SECTION_`
  图层按 `drawing.section_exists`、已有侧视图（viewport 数 >1）按 `drawing.section_limit` 拒绝。
  模型空间必须恰好一个带显示网格的 `Body3d`，否则 `drawing.section_body`。
- **直线校验**：两点有限；必须沿 X 或沿 Y（容差 1e-6），且剖切平面严格落在实体包围盒内部，
  否则统一 `drawing.section_miss`（对角/退化/盒外都拒绝）。
- **剖面几何**：水平跨度取被切方向另一轴的包围盒（X 剖取 X 跨度、Y 剖取 Y 跨度），竖向取 Z 跨度；
  4 条轮廓线 + 间距 max(w,h)/8 的 45° 线状剖面线（总数 ≤44 条），全部在 `SECTION_<layer-id>`
  图层、模型空间、`draw_order` 6000+。
- **视图**：基础 viewport 收到左半幅并冻结剖面图层；新 viewport 用剖面矩形拟合右半幅，冻结其它
  所有图层。附件 4：`SECTION A-A` 是纸张 TEXT（layer 0，4 mm），随图纸保存。
- **撤销/持久化**：一个事务包含实体、图层与 layout 三个 patch；一次撤销同时移除 viewport、图层与
  几何。剖面是普通图层/实体/viewport，保存/打开自动恢复（integration 测试覆盖）。
- **前端**：drawing 域托盘新增“剖面视图”面板（X1/Y1/X2/Y2 + 创建按钮），写 `SECTIONVIEW ...`；
  ribbon 的 “Section view” pending 位与其 i18n 键已删除（编辑入口是真实面板）。
- **明确未实现**：空腔/阶梯/偏移/局部剖、父视图上的剖切线/箭头、剖面视图与模型关联更新、
  多实体同时剖切、每张图纸多个额外视图、剖面线符号库。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::section` | PASS（**3 passed**：X 直剖生成轮廓+剖面线+标签与一步撤销；对角/盒外/退化/无实体拒绝；重复剖视与已有侧视图拒绝） |
| `cargo test -p cad-app --test drawing_section_view --locked` | PASS（**1 passed**：保存/安装后 2 个 viewport、`SECTION_` 图层、几何范围 100×40） |
| `cargo test -p cad-app --lib --locked` | PASS（**3625 passed**） |
| `cargo test -p cad-domain --locked` / `cad-host --lib` / `cad-ui-core` / `cad-store-zip` / `app-web --lib` | PASS（**295 / 512 / 1007 / 49 / 155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2187 passed**：剖面命令行、托盘槽位） |
| `cargo fmt --all -- --check` / clippy（cad-app、cad-ui-core、cad-store-zip、cad-db、cad-domain，`-D warnings`） / file-size / i18n（3937 keys） / architecture / command-docs / fixture-manifest / `git diff --check` | PASS |
| 域 chrome 基线 | **6/6 0.000%**（drawing 基线因新增托盘面板已更新；软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/drawing-section.png`。fixture 为真实 solidcore
拉伸的 100×60×40 实体 + `MAKEDRAWING` + `SECTIONVIEW 0 30 100 30`：左半幅是基础视图，右半幅是
带 45° 剖面线的 100×40 剖面，图纸上方有 `SECTION A-A` 标签，Sheets 面板显示“2 个视图”，左侧
“剖面视图”面板显示四个坐标输入与创建按钮。

## 3. NOT VERIFIED / 不在范围

- 只剖一个实体、只取显示包围盒外轮廓；壳体空腔、阶梯/偏移/局部剖、剖切线箭头与关联更新未实现。
- 剖面视图是普通扁平几何，不随模型修改更新；每张图纸只允许一个额外视图（侧视图或剖视图二选一）。
- 截图是软件 Chromium 的布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android/Web 运行时
  **NOT VERIFIED**。
