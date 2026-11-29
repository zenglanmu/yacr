# DXF/DWG 约束节点导入与导出（2026-11-28）

`AcDbAssoc2dConstraintGroup` 的显式尺寸节点映射为共享的
`tables/constraints.json` 行，导入后由宿主重解并装回 `SessionState`。几何关系、
隐含/未激活节点和不可解析节点按稳定 `import.constraint.*` 诊断报告，不猜测。

## 1. 已接线

- **读取**：`cad-connector-acadrust::constraints` 遍历文档 `OBJECTS` 中的
  `AssociativeObject { data: ConstraintGroup(..) }`，把约束节点 `connections`
  指向的几何节点（`ACCONSTRAINEDLINE`/`ACCONSTRAINEDCIRCLE`/`ACCONSTRAINEDARC`）通过
  `AcDbAssocGeomDependency.dependent_on` 解析成导入后的 `EntityId`。
- **映射**（仅显式、激活节点）：
  - `Distance` + 1 个 LINE → `length`，值取 `AcDbAssocValueDependency` 的 `Real`；
  - `Angle` + 2 个 LINE → `angular`，内部弧度转换为度，限 `(0,180)`；
  - `RadiusDiameter` + 1 个 CIRCLE/ARC → `radius`/`diameter`，`mode` 0/1，值取
    `Real`；
  - `ACPARALLELCONSTRAINT`/`ACHORIZONTALCONSTRAINT`/`ACVERTICALCONSTRAINT`（acadrust
    的 `Parallel` 载荷按节点 `class_name` 区分）→ `parallel`/`horizontal`/`vertical`；
  - `ACPERPENDICULARCONSTRAINT` → `perpendicular`，`ACEQUALLENGTHCONSTRAINT` → `equal`，
    `ACPOINTCOINCIDENCECONSTRAINT` → `coincident`（点节点按其几何依赖归到所属 LINE）；
  - 同一 `(kind, entities, value)` 只写一行。
- **诊断**：几何关系（`ACPARALLELCONSTRAINT` 等）、`mode` 非 0/1、几何/值不可解析、
  隐含/未激活节点分别汇总为 `import.constraint.node_unsupported`/
  `node_unresolved`/`implied_skipped`；成功映射另有 `constraint.imported`（非
  `import.` 前缀，不把完整导入降级）。
- **安装**：`HostController::publish_imported` 先用 `solve_imported_relations` 对导入
  几何重解并把线端点/圆半径写回数据库，然后装入 `SessionState`；冲突或坏行按
  `import.constraint.conflict`/`invalid` 报告并跳过整张图，几何仍按原样发布。
- **载体**：DXF 与 DWG 共用同一条 acadrust 对象路径；两者都用真实 writer→reader
  合成夹具验证。Web/`dom-canvas` 的 DXF 打开经同一导入漏斗。
- **导出**：`export_with_constraints` 把会话里的 `ConstraintRow` 反向写成
  `AcDbAssoc2dConstraintGroup`（同一套距离/角度/半径直径 + 六个显式几何节点，圆弧值按度→
  弧度、半径/直径按 `mode` 0/1、几何节点按数据库实体类型写 Line/Circle/Arc/Point）。
  DXF 与 DWG 各做 **export→import** 相等测试；实体缺失/几何不符/值缺失的 row 按
  `export.constraint.entity_missing`/`geometry_mismatch`/`value_missing` 具名丢弃，并把
  报告标为不完整。其它格式（STL/IFC/SKP…）仍按 `export.constraint.not_implemented` 明示。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-connector-acadrust --lib --locked` | PASS（**551 passed**：DXF/DWG 各做约束 import 与 export→import 相等；导入夹具 9 行（3 尺寸 + 6 几何），导出往返 10 行（length/angular/radius/diameter + 六个几何）；`ACFIXEDCONSTRAINT`/缺失实体按名报告） |
| `cargo test -p cad-app --lib --locked constraint_import` | PASS（**3 passed**：导入行装入并驱动几何；冲突图报告并跳过；DXF 导出真实写出 `ACHORIZONTALCONSTRAINT`） |
| `cargo test -p cad-app --lib --locked` | PASS（**3605 passed**） |
| `cargo test -p cad-app --test constraint_roundtrip --locked` | PASS（**9 passed**） |
| `cargo test -p cad-constraint --locked` | PASS（**13 passed**） |
| `cargo test -p cad-ui-core --locked` | PASS（**1006 passed**） |
| `cargo test -p app-web --lib --locked` | PASS（**155 passed**：13 关系、`9`/`90°`/`R2`） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2171 passed**） |
| `cargo fmt --all -- --check` / file-size / i18n / architecture / command-docs / fixture-manifest | PASS；域 chrome 基线 **4/4 0.000%**（软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/mechanical-imported-constraints.png`，
`node scripts/ui-golden.cjs --open apps/desktop-ui/test/fixtures/mechanical-imported-constraints.dxf --tab 2 --command FIT`
生成。该 DXF 由 acadrust 真实 writer 从合成约束图写出（4 LINE + 1 CIRCLE；
`Distance=9`、`Angle=π/2`、`RadiusDiameter mode=0 value=2`、水平/竖直/平行/垂直/等长/
重合各一条），打开后 `cad_status` 读出 **9 条关系**，画布显示矩形、圆、`H`/`V`/`∥`/`⊥`/`=`/`●`
与 `9`/`90°`/`R2`，FeatureManager 显示“5 个图元 · 9 个关系”。这是导入路径证据，不是对
vendor 文件的验收。

**导出截图**：`apps/desktop-ui/test/golden/ui/mechanical-exported-constraints.png`
由 `mechanical-exported-constraints.dxf` 打开生成。该 DXF 是
`mechanical-imported-constraints.dxf` 经 `export_with_constraints` 反向写出的字节（同一 9 条
关系），再次导入后仍显示 `9`/`90°`/`R2` 与 H/V/∥/⊥/=/●，FeatureManager 为
“5 个图元 · 9 个关系”，证明 writer→reader→import 的往返一致。

**边界**：截图是软件 Chromium，仅布局/DOM 证据；DXF/DWG 约束**导出**未接线（导出报告按 `export.constraint.not_implemented` 明示丢弃）；
导入的是驱动约束，重解会按约束值调整几何（这是预期行为）。

**坐标/轴向尺寸**：见
[`docs/validation-coordinate-dimensions-2026-11-28.md`](validation-coordinate-dimensions-2026-11-28.md)。

## 3. NOT VERIFIED / 不在范围

- 真实 AutoCAD/SolidWorks 产出的带约束 DXF/DWG：**NOT VERIFIED**；`Angle` 弧度、
  `RadiusDiameter.mode` 0/1、`Distance` 图纸单位均按 acadrust 字段解释，无 vendor
  对照文件。
- 未覆盖的几何约束（fixed/midpoint/point-on-curve/equal-radius/collinear/concentric…）
  按 `import.constraint.node_unsupported` 报告；两点距离、跨实体距离、样条/椭圆节点不映射。
- DXF/DWG 约束导出、DXF 约束节点写回：未接线（`export.constraint.*` 未实现）。
- 真实 GPU/真机、Windows/macOS/Android 运行时 NOT VERIFIED。
