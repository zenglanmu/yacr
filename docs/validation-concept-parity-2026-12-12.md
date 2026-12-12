# 概念域（`concept`）官方行为深测第一轮（2026-12-12）

本轮按用户要求，照 AutoCAD 应用域的“官方文档 → 契约测试”处理方式，用 SketchUp 官方
Help 作为行为基准，对概念域逐功能补深测试，并在发现本地网关与宿主解析不一致时修正。

**证据边界**：本轮只跑了 **Rust 命令契约**、**Node 前端契约（tsc + node --test）** 与
`cargo fmt`/`clippy`。没有打开真实窗口、没有 GPU/像素/真机证据，也没有 `.skp` 语料；
Windows/macOS/Android/Web 运行时一律 **NOT VERIFIED**。SketchUp 官方页面只用于确定
**验收语义**，没有复制其图标、截图或正文。

## 1. 官方参考（本轮查阅）

| 主题 | URL |
|---|---|
| Measurements box | <https://help.sketchup.com/en/using-measurements-box> |
| Push/Pull | <https://help.sketchup.com/en/sketchup/pushing-and-pulling-shapes-3d> |
| Rectangle / Circle | <https://help.sketchup.com/en/sketchup/drawing-basic-shapes> |
| Line | <https://help.sketchup.com/en/sketchup/introducing-drawing-basics-and-concepts> |
| Offset | <https://help.sketchup.com/en/sketchup/offsetting-line-existing-geometry> |
| Move | <https://help.sketchup.com/en/sketchup/moving-entities-around> |
| Rotate / Flip / Arrays | <https://help.sketchup.com/en/sketchup/flipping-mirroring-rotating-and-arrays> |
| Scale | <https://help.sketchup.com/en/sketchup/scaling-your-model-or-parts-your-model> |
| Tape / Protractor / Guides | <https://help.sketchup.com/en/sketchup/measuring-angles-and-distances-model-precisely> |
| Freehand / Groups / Components / 3D Text 等 | 官方 Help 的对应工具页（见 `docs/concept-sketchup.md` 的结构转录） |

## 2. 本轮变更

### 2.1 新增：概念域 typed-argument 直测

`apps/desktop-ui/test/concept-argument-grammar.test.ts`（7 tests）逐个谓词覆盖
`SCENE` / `SHADOWS` / `FOG` / `SOFTENEDGES` / `MAKE2D` / `INSERT` / `BLOCK` 的：
接受形、拒绝形、大小写、自由名称中的空格、数值范围、通道范围、方向顺序无关性、
单行名称，以及“七行都接进唯一 `ARGUMENT_COMMANDS` 表”的接线断言。

这补上了 `argument-concept-grammar.ts` 之前只有**面板级间接覆盖**、没有谓词级边界的空白。

### 2.2 修复：`SCENE` 本地网关与宿主的空白切分不一致

宿主 `parse_scene_argument`（`crates/cad-ui-core/src/session/commands/scene_grammar.rs`）
只按 **空格/制表符** 切分关键字与名称（名称可含空格），换行不是分隔符。本地
`isSceneArgument` 之前用 `\s+`，会把 `SCENE SAVE\nA` 当成合法行放行，再到宿主被拒。
现在本地改为 `[ \t]+`，与宿主逐字一致；测试固定了 `SCENE SAVE\nA` 必须在本地被拒。

### 2.3 新增：概念域 Measurements box 官方对照

`apps/desktop-ui/test/concept-measurements-official.test.ts`（3 tests）用官方页面逐工具
固定测量参数集合与接受域：

| 工具 | 命令 | 参数 | 接受（示例） | 拒绝（示例） |
|---|---|---|---|---|
| Line | `LINE` | `lineLength` / `lineAngle` | 0、12.5 / 0、±30 | -1、NaN / NaN |
| Rectangle | `RECTANG` | `rectWidth` / `rectHeight` | 0、20 / 0、5 | -1、NaN |
| Circle | `CIRCLE` | `circleRadius` | 0、5 | -1、NaN |
| Rotate | `ROTATE` | `rotateAngle` | 0、±30、360 | NaN、∞ |
| Move | `MOVE` | `moveDistance` | 0、12.5 | -1、NaN |
| Scale | `SCALE` | `scaleFactor` | 0、0.5、2.5 | -1、NaN |
| Offset | `OFFSET` | `offsetDistance` | 0、4 | -1、NaN |
| Push/Pull | `PRESSPULL` | `pressPullDistance` | 0、±2.5、1e6 | ±(1e6+1)、NaN、∞ |

同一文件还固定“没有官方测量目标的工具不得伪造参数行”（Follow Me、Rotated Rectangle、
Pie、Freehand、Paint/Scenes/Styles/Shadows/Fog/Outliner、轴测相机等）。

### 2.4 新增：概念域命令所有权全表

`apps/desktop-ui/test/command-domains.test.ts` 增加一条遍历 `DOMAIN_COMMANDS.concept`
的测试：每个概念专属选择子在 `concept` 被允许、在 `cad2d`/`bim`/`mechanical` 被拒；
唯一重叠 `WALK`（BIM 与 concept）单独断言；多词选择子保留精确键（`CAMERA TWO-POINT`
专属，`CAMERA` 共享）。新增概念命令若漏接域表，这条测试会立刻失败。

### 2.5 新增：`FLIP` 的文字真反射

`crates/cad-app/src/tests/flip.rs` 增加 `FLIP` 对 `Text` 的效果契约：官方 Flip Along
反射字形（不是可读重排），本实现的 `mirrortext=true` 路径应切换 `SemanticGeometry::Text.mirrored`
并让基线转半圈；第二次 `FLIP` 恢复可读字形。之前 `flip.rs` 只测直线。

### 2.6 补强：`TEXT3D` 的退化尺寸

`crates/cad-app/src/tests/text3d.rs` 的拒绝表补上 `extrusion = 0` 与 `±∞`：零挤出是平面
片而不是 3D 实体，必须在写前按 `text3d.invalid_size` 拒绝（App 层已有同值断言，这里固定
命令层入口）。

## 3. 逐功能审计（已实现部分与深测证据）

下表把概念域工具/面板映射到**现有**深测证据；`partial` 行的“与官方差异”是
`docs/concept-sketchup.md` 已声明的边界，本轮没有把它们伪装成已复刻。

### 3.1 工具

| 功能 | 实现 | 深测证据 | 与官方的已声明差异 |
|---|---|---|---|
| Select | `SELECT` 会话选择 | `cad-ui-core` 选择契约、`concept-menu-toolbar-admission` | 子元素选择受各命令模型限制 |
| Eraser | `ERASE` | `tests/drawing/mesh_edit.rs`（面/边擦除、合并、具名拒绝、撤销） | 无拖动连续擦除/Shift 柔化 |
| Line | `LINE` | `tests/drawing/mesh_edit.rs`、`crates/cad-host/src/tests/face_inference.rs`、`docs/adr/0107-0110` | 推断/切面/建面为概念域子集 |
| Arc | `ARC` | 既有 ARC 契约 | 官方 `A` 是 2 点弧；本构建 `A` → 3 点 `ARC`，`ARC2POINT`/`ARC3POINT` 仍 pending |
| Rectangle | `RECTANG` | `tool-parameters*`、`concept-measurements-official` | 无逗号 `长,宽` 形式、无负值翻转、无 Alt 中心绘制 |
| Rotated Rectangle | `RECTANGROTATED` | `tests/drawing/concept_shapes.rs`（三点、任意平面、退化拒绝、一步撤销） | 无 Shift 锁平面 |
| Circle | `CIRCLE` | `tool-parameters*`、`concept-measurements-official` | 无边数参数（官方 Entity Info 可改） |
| Polygon | `POLYGON` | `tool-parameters*` | 共享 CAD 多边形，不是 SketchUp 的“圆的分段”语义 |
| Pie | `PIE` | `tests/drawing/concept_shapes.rs`（圆心+采样弧、退化拒绝） | 三点捕获只定 ≤180°；更大扇形需 `ARC`+`LINE` |
| Freehand | `SKETCH` | `tests/extras/execute.rs`（开放 LWPOLYLINE、≥2 点、非有限点、一步撤销） | 无压感/拟合/自动切面；host 采样上限不在本轮 |
| Offset | `OFFSET` | `concept-measurements-official`、既有 OFFSET 契约 | 曲线偏移，不是面边界内/外偏移 |
| Move | `MOVE` | `tool-parameters*`、`tests/drawing/mesh_edit.rs`（面/边） | 面/边跟随推拉为子集 |
| Rotate | `ROTATE` | `tool-parameters*`、`concept-measurements-official` | 无量角器拖拽交互 |
| Scale | `SCALE` | `tool-parameters*`、`concept-measurements-official` | 无逐轴 `x,y,z` 维度输入 |
| Mirror / Flip | `MIRROR` / `FLIP` | `tests/flip.rs`（含本轮文字反射）、`tests/drawing/mirror_curves*` | `MIRROR` 是 CAD 镜像；`FLIP` 副本是新 entity id，块成员/子图元按名拒绝 |
| Push/Pull | `PRESSPULL` | `tests/drawing/press_pull.rs`（面移动、负距离、0/unset、无 modeler/非 body 拒绝） | 无双击重复/ Ctrl 复制模式；轮廓→实体子集 |
| Follow Me | `FOLLOWME` | `tests/drawing/follow_me*`（直路/90° 斜接/圆轮廓/封盖/全部具名拒绝/轮廓路径保留） | 弧/bulge 轮廓、闭合路径、点选路径面按名拒绝；结果是网格 |
| Tape Measure | `DIST` | `tool-parameters*`、`tests/guides.rs` | 无偏移/延伸/多次复制模式 |
| Protractor | `PROTRACTOR` | `tests/guides.rs`（角度与 `PROTRACTOR GUIDE`） | 无其它 guide 类型/角度圆弧 |
| Dimension | `DIMLINEAR` | 既有标注契约 | CAD 标注，不是 LayOut 尺寸 |
| Text / 3D Text | `TEXT` / `TEXT3D` | `tests/text3d.rs`（实体网格、拒绝表、Viewer 拒绝） | 无字体对话框/旋转/对齐/斜体/描边 |
| Axes | `UCS` | 既有 UCS 契约 | 会话坐标轴 |
| Paint / Materials | `MATERIALS` / `PAINT` / `MATERIAL` | `tests/materials.rs` + `tests/materials/*`、`materials.test.ts` | 无独立纹理导入/UV 投影/非网格纹理；无拾取即涂 |
| Groups / Components | `GROUP` / `INSERT` / `BLOCK` / `MAKEUNIQUE` | `tests/drawing/make_unique.rs`、`components.test.ts`、`outliner.test.ts` | 无缩略图/替换/嵌套就地编辑/拖放 |
| Outliner | `cad_outliner` + `GROUPEDIT`/`HIDEOBJECTS`/… | `crates/cad-host/src/tests/outliner.rs`、`outliner.test.ts` | 无嵌套展开/块成员排序 |
| Scenes | `SCENE` | `tests/scenes*`（相机/标签/显示/柔化/隐藏/剖面快照与 Viewer 拒绝） | 无缩略图/边级快照/多剖面 |
| Styles | `VSCURRENT` / `EDGES` / `EDGECOLOR` | `styles.test.ts`、`extras_vscurrent.rs` | 无材质/贴图样式、profiles/深度提示等；界面主题不是 SketchUp Style |
| Shadows / Fog | `SHADOWS` / `FOG` | `tests/display.rs`（开关/太阳/CAST/区间/颜色/越界/Viewer） | 无地面接收体/软阴影/日期时间/北向角；无天空混合 |
| Soften Edges | `SOFTENEDGES` | `tests/soften.rs`（默认/显式角度/无操作/全部拒绝/往返） | 无 Smooth normals/逐边手工柔化 |
| Section Planes | `SECTIONPLANE` | `tests/section.rs`、ADR-0103 | 带孔/非流形切面不封盖；不裁 wipeout mask/点云 |
| Solid Tools | `UNION`/`SUBTRACT`/`INTERSECT`/`OUTERSHELL`/`TRIMSOLID`/`SPLITSOLID` | `tests/drawing/mesh_solids*`、`tests/drawing/solids*` | Outer/Trim/Split 只收闭合网格；结果是网格，不是精确 B-Rep |
| Camera | `CAMERA` / `CAMERA TWO-POINT` | `tests/camera_tool*`（放置、放平、未变拒绝） | 无 lens-shift 倾斜两点透视/高度锁定；`CAMERA WALK` 按名拒绝 |
| Walk / Lookaround | `WALK` / `LOOKAROUND` | `tests/camera_tool/revision.rs`（点/数值、拒绝、一步 ZOOM PREVIOUS） | 无碰撞/上下楼/连续漫游/自由拖动 |
| Make2D | `MAKE2D` | `tests/make2d.rs`（默认/可见隐藏层/剖切/进度/拒绝） | 见 ADR；平面投影子集 |
| Match Photo / Overlays | `cad_match_photo` / `cad_overlays` | `panels.test.ts`、`crates/cad-host` 读取 seam | 只读能力声明与具名拒绝，不伪造照片/叠加定义 |

### 3.2 Measurements box

本轮新增的 `concept-measurements-official.test.ts` 固定了 8 个有官方测量目标的工具；
其余概念工具在 `TOOL_PARAMETERS` 中**没有**参数行，界面不会伪造输入框。官方有、本构建
未建模的输入形（圆的边数、矩形逗号/负值、逐轴缩放、数组 `x`/`*`/`/` 后缀）保持缺失，
不写成“已支持”。

## 4. 本轮命令与结果

```text
(cd apps/desktop-ui && node --test test/concept-argument-grammar.test.ts)
  PASS 7/7

(cd apps/desktop-ui && node --test test/concept-measurements-official.test.ts)
  PASS 3/3

(cd apps/desktop-ui && node --test test/command-domains.test.ts)
  PASS 6/6

(cd apps/desktop-ui && npm test)
  PASS 2437/2437（`tsc --noEmit` + 全部前端契约）

cargo test -p cad-app --lib flip --locked
  PASS 17/17（含新增 `flip_reflects_a_text_run_to_its_true_mirror_image_and_a_second_flip_restores_it`）

cargo test -p cad-app --lib text3d --locked
  PASS 7/7（拒绝表含新增 0 / ±∞ 挤出）

cargo clippy -p cad-app --lib --tests --locked -- -D warnings
  PASS（exit 0）

cargo fmt --all -- --check
  PASS（exit 0）
```

未运行：`cargo test --workspace`、`cargo check --workspace`、架构/文件大小/i18n/命令文档
门禁，以及任何 GUI/GPU/像素/native/Android/Web 运行 —— 本轮改动只在上述范围，按仓库
“日常只验证自己的改动范围”执行；全量门禁 **NOT RUN**。

## 5. 已修复（2026-12-12 第二轮）

- **圆的边数**：新增 `CircleSides` 参数（`0` 保持解析圆，`3..=1024` 生成分段闭合
  `LWPOLYLINE`），Measurements 条投影 `circleSides`；`CIRCLE` 命令读取参数并分段提交。
  测试：`circle_sides`（命令层）、`circle_sides_are_projected...`（wire）、
  `tool-parameters.test.ts`。
- **矩形 `长,宽` / 负值**：`RectWidth`/`RectHeight` 改为有限有符号值；负值按官方“与指示
  方向相反”翻转。新增 typed `RECTANG <width>,<height>`（也接受空格分隔），写入同两个
  参数后启动两角捕获。测试：`rectangle-argument.test.ts`、typed-rect host 测试、
  `a_negative_rect_extent_applies_the_opposite_direction`。
- **逐轴缩放**：新增 `SCALE AXES <x> <y> <z>`（正整数因子，绕选择包围盒中心）。线/直线
  多段线/点/网格与 body 显示缓存走精确仿射；圆/弧/椭圆按名拒绝（当前仅相似变换的
  表示无法诚实表达非均匀像）；精确 B-rep 的 exact 声明降级为
  `body.nonuniform_scale`，不静默烘焙。测试：`scale_axes`、`scale-axes-argument.test.ts`。
- **2 点弧**：新增 `ARC2POINT` 捕获（起点、终点、bulge 点；bulge 的弦垂距即拱高），
  经同一 `arc_parameters` 构造写入 `AcDbArc`；菜单/工具栏/命令表接线，官方 `A` 快捷键
  改映射到 `ARC2POINT`，3 点形式保留 `ARC`/`ARC3POINT` 行。测试：`arc_2point`（3 tests）。
- **Freehand 采样**：补 `LassoGesture::push_sample` 单测（2 px 步长、非有限点忽略、
  1024 点后减半而不是截断）。
- **Ctrl 复制面**：`PressPullFace` 增加 `copy` 位；`Modifiers.control` 上链，面拾取时写入
  会话一次性标记。精确实体的 **平面单环** 面用 `ExtrudeProfile` 生成一个**新** `AcDb3dSolid`
  （原体不动，一次事务/一步撤销）；放置过的体、非平面面、带孔面与网格面按名拒绝。
  测试：`ctrl_copy_extrudes_a_new_body_and_keeps_the_original`。
- **双击重复 Push/Pull**：前端 `dblclick` 发 `pointer_double` → `RepeatPressPull`；第一次
  点击已完成选择，重复用当前选择 + 上次成功距离 + 双击位置作为种子。没有历史距离/选择时是
  具名 no-op。测试：`press_pull_repeat`（2 个具名 no-op）。
- **MOVE 数组 `3x`/`3*`/`3/`**：新增 `MoveArrayCount`/`MoveArrayMode`；测量条距离字段的
  `3x`/`3*`/`3/` 解析成 count+mode（不改距离）。`MOVEARRAY` 一次事务创建 `count` 个副本、
  **原对象保留**：外部按 `i×delta`，内部按 `i×delta/count`。测试：`move_array`（3 tests）、
  `tool-parameters.test.ts` 的 suffix 单测。

## 6. 边界

- Ctrl 复制只支持**精确实体的单个平面环**；网格面复制、带孔面、放置过的体按名拒绝，不做
  近似。
- 双击重复要求第一次点击已选中一个面/体；没有历史距离或选择时只发具名状态，不写文档。
- MOVE 数组的 `3x`/`3*`/`3/` 在**距离字段**输入；`count` 是一次性的（命令成功后清零），
  原始对象不移动。
- **真实宿主证据**：仍没有真实窗口点击、GPU 或真机证据；概念域现行 `.skp` 证据见
  `docs/validation-linux-concept-2026-11-30.md`，不得把本轮结果当作视觉/性能验收。

## 7. 第二轮命令与结果

```text
cargo test -p cad-app --lib --locked          PASS 3899 passed, 0 failed, 3 ignored
cargo test -p cad-ui-core --lib --locked      PASS 1070 passed, 0 failed, 1 ignored
cargo test -p cad-host --lib --locked         PASS 560 passed, 0 failed
(cd apps/desktop-ui && npm test)              PASS 2444 passed, 0 failed
cargo check -p app-linux --all-targets --locked  PASS
cargo clippy -p cad-app -p cad-ui-core -p cad-host --lib --tests --locked -- -D warnings
                                              PASS (exit 0)
cargo fmt --all -- --check                    PASS (exit 0)
python3 scripts/check-file-size.py            PASS
python3 scripts/check-i18n.py                 PASS
python3 scripts/check-command-docs.py         PASS (0 mismatches)
```
