# 机械设计域 UI 复刻第 9 轮：用户可见文案去开发口吻（2026-12-25）

第 9 轮只清理本轮用户可见的机械 / ViewCube / View Palette 文案：
去掉“宿主 / ADR / 尚未实现 / 未建模 / not implemented / not modelled”等开发口吻，
改为中性、诚实的用户语言。不改功能、键集、语言数量、TSX、Rust、命令或行为。

## 改动范围

唯一文案权威 `crates/cad-ui-core/i18n/{zh-CN,en}.json`，本轮只改以下 7 个 key
（第 7 个是主控在真实宿主点击“参数管理器”后补充的）：

| key | 中文新文案 | 英文新文案 |
|---|---|---|
| `viewcube.orientation_unavailable` | 当前视图方向无法确定，视图立方不能旋转 | The view orientation cannot be determined, so the cube cannot rotate |
| `viewcube.standard_only` | 拖动视图立方可旋转视图；仅六个面与主页提供标准视图 | Drag the cube to rotate the view; only the six faces and Home provide standard views |
| `drawing.view_palette.hint` | 单击视图，将其放到当前图纸的默认位置。 | Click a view to place it on the active sheet at its default position. |
| `mechanical.item.section_props.hint` | 读取当前选中的闭合平面轮廓（圆/椭圆/闭合多段线/闭合样条/HATCH）的截面属性：面积、形心、质心二阶矩 Ix/Iy/Ixy/J、主轴与主轴矩、回转半径 kx/ky/kz、截面模量 Sx/Sy/S1/S2 与塑性模量 Zx/Zy/Z1/Z2；只读，不修改模型。 | Read the section properties of the selected closed planar profiles (circle/ellipse/closed polyline/closed spline/hatch): area, centroid, centroidal second moments Ix/Iy/Ixy/J, principal axes and moments, radii of gyration kx/ky/kz, section moduli Sx/Sy/S1/S2 and plastic moduli Zx/Zy/Z1/Z2. Read-only; the model is not changed. |
| `mechanical.pending.constraint` | 二维草图约束求解器支持重合、水平、竖直、平行、垂直、等长与驱动长度；“穿透”（PIERCE）约束当前不可用，不会添加穿透关系或改动几何。 | The 2D sketch constraint solver supports coincident, horizontal, vertical, parallel, perpendicular, equal and driving length; the pierce constraint is currently unavailable, and no pierce relation is added and no geometry changes. |
| `mechanical.pending.assembly` | 装配支持添加零部件与配合（重合/平行/垂直/距离/角度/锁定），并可替换组件；当前不能创建独立零件文档，组件以块引用呈现。 | Assemblies support adding components and mates (coincident, parallel, perpendicular, distance, angle and lock) and replacing components; a standalone part document cannot be created yet, and components are shown as block references. |
| `parameters.solver_not_modeled` | 尺寸与几何约束参数由约束求解器及对应的尺寸、约束命令管理；此处仅管理用户参数表。 | Dimensional and geometric constraint parameters are managed by the constraint solver and the corresponding dimension and constraint commands; only the user-parameter table is managed here. |

能力边界保持诚实：

- ViewCube：方向无法确定时明确不可旋转；只声明拖动旋转与六面/主页标准视图，
  不提内部相机上报或边/角区域缺口。
- View Palette：只说明单击放到默认位置，不暗示支持拖拽定位。
- 截面属性：按 `SECTIONPROPS` 实际汇总字段列出面积、形心、二阶矩、主轴、回转半径、
  截面模量与塑性模量；只读不修改模型，删除已过时的“截面模量/塑性模量未实现”。
- 机械约束 pending：真实列出求解器支持的约束类型；穿透（PIERCE）明确当前不可用。
- 机械装配 pending：零部件、配合、替换组件可用；独立零件文档当前不能创建，组件是块引用。
- 参数管理器提示：只管理用户参数表；尺寸与几何约束参数由约束求解器及对应命令管理。

## 测试更新

- `apps/desktop-ui/test/domain-pending-copy.test.ts`
  - 旧正则（`穿透.*尚未实现`、`新建零件.*尚未建模`、
    `pierce constraint is not implemented`、`New Part is not modelled`）更新为新契约。
  - 仍断言约束求解器与穿透不可用、装配零部件/配合与独立零件文档不可创建，
    并新增“不含开发词”的反向断言。
- `apps/desktop-ui/test/viewcube.test.ts`
  - 只把断言消息从“edge/corner limit is stated”改为“standard-view limit is stated”；
    组件源文本断言未变。
- 新增 `apps/desktop-ui/test/mechanical-copy-clean.test.ts`
  - 7 个 key 在双目录都存在、非空、不含
    `尚未实现|未实现|未建模|未接线|宿主|ADR|stub|not implemented|not modelled|not modeled|host`；
  - 双目录键集一致；
  - 保留真实语义词：视图方向/标准视图限制、默认位置、截面量/只读、穿透不可用、
    独立零件文档不可创建与块引用、仅管理用户参数表与约束求解器。

## 证据边界

- 按本轮指令**未运行任何测试/构建命令**，以下全部 **NOT RUN**：
  - `cd apps/desktop-ui && node --test test/domain-pending-copy.test.ts test/viewcube.test.ts test/mechanical-copy-clean.test.ts`
  - `cd apps/desktop-ui && npm test`
  - `cd apps/desktop-ui && npm run build`
  - `python3 scripts/check-i18n.py`
- 仅做静态核对：`git diff --check`、JSON 可解析（`json.load`）、逐行核对 7 个 key 的中英文案
  与测试断言文本一致，未改其它 key。
- 未验证：真实 UI 文案渲染后长度换行/截断、英文长度在窄托盘中的布局、真实桌面宿主
  点击/拖动行为；本轮不改行为，因此不声称新增运行证据。
