# 水平/竖直距离、线端点与 POINT 坐标尺寸（`.ymodel` minor 34/35/36）（2026-11-28）

在既有二维约束上增加三种驱动尺寸：一条 LINE 的**水平跨度**、**竖直跨度**，以及其
**起点/终点 X/Y 坐标**，以及 **POINT 实体**的 X/Y 坐标。它们沿用
`tables/constraints.json`：轴/起点坐标 kinds 取 **minor 34**，终点坐标取 **35**，POINT
坐标取 **36**。

## 1. 已接线

- **命令**：`DIMCONSTRAINT HDIST <value>`、`VDIST <value>`、`COORDX <value>`、
  `COORDY <value>`、`COORDXEND <value>`、`COORDYEND <value>`；都要求恰好一个选中 LINE。
  `COORDXPOINT <value>`、`COORDYPOINT <value>` 要求恰好一个选中 `POINT` 实体。
  - `HDIST`/`VDIST` 的值必须有限且为正，驱动两端点在该轴上的**带符号**差（符号由
    当前几何决定，持久化值保持正数）；
  - `COORDX`/`COORDY` 可正可负，驱动 LINE **起点**的 X/Y 坐标；
  - `COORDXEND`/`COORDYEND` 同样可正可负，驱动 LINE **终点**的 X/Y 坐标；
  - `COORDXPOINT`/`COORDYPOINT` 驱动 `POINT` 实体的位置 X/Y；
  - 同一 LINE 上同 kind 的旧尺寸被替换，不同 kind 可共存。
- **求解器**：`Constraint::AxisDistance`（两点的有符号轴向差）与
  `Constraint::Coordinate`（单点坐标）；非法 axis/非有限坐标按
  `InvalidCoordinate` 拒绝。
- **持久化**：`ConstraintKind::{HorizontalDistance, VerticalDistance, CoordinateX,
  CoordinateY}` 取 **34**；`{CoordinateXEnd, CoordinateYEnd}` 取 **35**；
  `{CoordinateXPoint, CoordinateYPoint}` 取 **36**；普通约束文档仍为 33。
- **状态/UI**：glyph kind `HDIST`/`VDIST`/`COORDX`/`COORDY`/`COORDXEND`/`COORDYEND`/
  `COORDXPOINT`/`COORDYPOINT`，文本 `H20`/`V15`/`X10`/`Y10`/`X30`/`Y25`/`X7`/`Y-4`；
  距离锚在线 1/3、2/3，线端点/POINT 坐标锚在对应点。
- **DXF/DWG**：导出把 `HDIST`/`VDIST` 写成 `direction_type=1/2` 的 `Distance` + LINE 节点；
  `COORDX`/`COORDY` 写成 `direction_type=1/2` 的 `Distance` + **Point** 节点；终点坐标用
  本项目 `direction_type=3/4`，POINT 坐标用 `5/6`。导入按方向类型与节点类型映射回八种
  kind；DXF 与 DWG 都做 export→import 相等。
  这是本项目的映射约定，不是 vendor 文件核实结论。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-constraint --locked` | PASS（**13 passed**：轴向距离/坐标投影与非法坐标拒绝） |
| `cargo test -p cad-app --lib --locked` | PASS（**3605 passed**：H/V 距离、线端点/POINT 坐标驱动、替换与持久化） |
| `cargo test -p cad-app --test constraint_roundtrip --locked` | PASS（**9 passed**：线端点/POINT 坐标等新行保存/装载/重解往返） |
| `cargo test -p cad-connector-acadrust --lib --locked` | PASS（**551 passed**：DXF/DWG 约束导入/导出，含四种新 kind 的 export→import 相等） |
| `cargo test -p cad-ui-core --locked` | PASS（**1006 passed**：参数解析与 glyph 文本/锚点） |
| `cargo test -p cad-store-zip --lib --locked` | PASS（**49 passed**）；`--test constraints_minor` **5 passed**（坐标 34、终点 35、POINT 36） |
| `cargo test -p app-web --lib --locked` | PASS（**155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2171 passed**） |
| `cargo fmt --all -- --check` / file-size / i18n / architecture / command-docs / fixture-manifest | PASS；域 chrome 基线 **4/4 0.000%**（软件 Chromium） |

**验收截图（线端点）**：`apps/desktop-ui/test/golden/ui/mechanical-coordinate-dimensions.png`，
打开 `apps/desktop-ui/test/fixtures/mechanical-coordinate-dimensions.dxf`（一条斜线 +
`HDIST=20`、`VDIST=15`、`COORDX=10`、`COORDY=10`、`COORDXEND=30`、`COORDYEND=25`）。
`cad_status` 读出 **6 条关系**，画布显示 `H20`/`V15`/`X10`/`Y10`/`X30`/`Y25`，
FeatureManager 为“1 个图元 · 6 个关系”。

**验收截图（POINT）**：`apps/desktop-ui/test/golden/ui/mechanical-point-coordinates.png`，
打开 `apps/desktop-ui/test/fixtures/mechanical-point-coordinates.dxf`（一条线 + 一个 POINT，
`COORDXPOINT=10`、`COORDYPOINT=10`）。`cad_status` 读出 **2 条关系**，画布显示 `X10`/`Y10`，
FeatureManager 为“2 个图元 · 2 个关系”。

**边界**：截图是软件 Chromium，仅布局/DOM 证据；坐标尺寸只作用于 LINE 的**起点**，
不是任意草图点；距离尺寸只作用于单 LINE 的两端点。

## 3. NOT VERIFIED / 不在范围

- 真实 AutoCAD/SolidWorks 的 horizontal/vertical/coordinate constraint 节点语义（本实现
  用 `direction_type` 1/2 + Point/Line 节点区分）未用 vendor 文件核实。
- 两点间水平/竖直距离、圆弧/圆/样条上的坐标尺寸不映射；终点/POINT 坐标的
  `direction_type=3/4/5/6` 是本项目约定。
- 真实 GPU、真机、Windows/macOS/Android 运行时 NOT VERIFIED；大量 SolidWorks
  UI/功能仍未实现。
