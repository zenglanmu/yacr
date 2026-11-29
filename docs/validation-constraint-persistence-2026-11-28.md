# 二维约束持久化、长度/角度/半径/直径尺寸与草图节点（`.ymodel` minor 33）（2026-11-28）

关系集随 `.ymodel` 写入 `tables/constraints.json`，打开时解码、重解并装回 `SessionState`；
`DIMCONSTRAINT` 写入驱动长度、两线夹角或圆/弧半径/直径，`DELCONSTRAINT` 删除关系；机械草图视图用宿主投影的归一化锚点
渲染 H/V/=/∥/⊥/● 与驱动数值，FeatureManager 显示“草图1”节点。设计见
[ADR-0054](adr/0054-2d-constraint-solver.md) D4。

## 1. 已接线

- **表**：`cad-domain::constraint` 的 `ConstraintRow { kind, entities, value? }`，`kind` ∈
  `coincident/horizontal/vertical/parallel/perpendicular/equal/length`，行数上限 256，严格拒绝未知键。
  行只引用整实体 id，不存求解变量，重开时由当前几何重建点向量；`length` 行带驱动值。
- **保存**：`HostController::snapshot_document` 在关系集非空时写表；空关系集不产生表（Phase 2
  只复制计划内条目）。
- **打开**：`install_snapshot` 解码表、`relations_from_table` 还原关系、对加载后的几何做
  残余校验后装入 `SessionState`；坏行/孤儿/加载后冲突按
  `constraint.table`/`constraint.orphan`/`constraint.conflict_on_load` 拒绝打开。
- **命令**：
  - `GEOMCONSTRAINT <kind>`：LINE 上的重合/水平/竖直/平行/垂直/等长与当前长度；
  - `DIMCONSTRAINT [<length>]`：一个选中 LINE 的驱动长度；裸命令按当前长度，带值则重解；
  - `DIMCONSTRAINT ANGULAR <degrees>`：两条选中 LINE 的驱动夹角（`(0,180)` 度，短弧），
    同一无序线对的第二次角度尺寸替换旧值；
  - `DIMCONSTRAINT RADIUS|DIAMETER <value>`：一个选中 `CIRCLE`/`ARC` 的驱动半径/直径；两者是
    同一驱动的两种拼写（互相替换），半径变量进入求解向量；坐标尺寸仍按名拒绝；
  - `DELCONSTRAINT`：删除当前选择引用的关系；几何不变，不写 revision/ChangeSet/历史。
- **删除/撤销**：删除受约束 LINE 时，共享的 `reconcile_selection` 同步丢弃引用缺失实体的关系，
  保存不会写出孤儿行；撤销/重做删除只恢复几何，不恢复关系（关系集不在绘图撤销记录内），这是
  显式限制。
- **minor**：`FORMAT_MINOR_CONSTRAINTS = 33`，`document_minor` 最高优先级；minor ≤ 32 读新档按
  `unsupported_minor` 拒绝，旧档无表 = 空关系集。
- **状态/wire**：`CadStatus.constraintCount` 与 `constraintGlyphs[{kind,x,y,text?}]`（viewport
  归一化 `0..=1`，空数组省略）；宿主按 `viewport.camera.world_to_screen` 投影，重合关系取两线
  最近端点对的中点，水平关系取线 25% 处避开浮动工具栏；`length` 行带保存值的紧凑文本
  （`80`/`80.5`），`angular` 行带 `45°` 形式的角度文本并锚在角顶点向内的 35% 处，`radius`/
  `diameter` 行带 `R2`/`⌀4` 文本并锚在圆周右侧；无法解析的实体/屏幕外锚点跳过而不是臆造位置。
- **UI**：机械视图 `ConstraintGlyphs` 覆盖层（`pointer-events: none`）渲染徽标；只有**同一锚点**
  上的重复徽标按像素级扇形展开，不同角落的重合徽标不互相位移；驱动尺寸用方角数值徽标。
  `cad_mechanical_tree` 在模型空间 `LINE`/`CIRCLE`/`ARC` 集合上投影一个 `sketch` 节点
  （`members` 为图元 id，`inputs` 为图元数，`parameters` 为关系数），FeatureManager 显示
  “草图1 … 5 个图元 · 13 个关系”，
  点选通过共享 `cad_select_entities` 选择这些线。
- **尺寸命令 UI**：机械“关系”面板的“智能尺寸”从 pending 改为真实 `DIMCONSTRAINT` 按钮；命令
  行 `DIMCONSTRAINT 12.5` 走同一 typed 载荷。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-constraint --locked` | PASS（**11 passed**：求解/残余/rank/冲突、角度投影、半径/直径变量与非法值） |
| `cargo test -p cad-app --test constraint_roundtrip --locked` | PASS（**6 passed**：长度/角度/半径值往返、删除后空表可重开、删除受约束线无孤儿行） |
| `cargo test -p cad-app --lib --locked` | PASS（**3598 passed**：长度/角度/半径/直径置值与替换、非法值/错误几何拒绝、DELCONSTRAINT 不动几何、命令/会话/快照） |
| `cargo test -p cad-store-zip --lib --locked` | PASS（**49 passed**：minor 链/写读计划） |
| `cargo test -p cad-store-zip --test constraints_minor --locked` | PASS（**2 passed**：写 minor 33、无表保持 minor 4、`length`/`angular` 值解码） |
| `cargo test -p cad-host --locked` | PASS（**509 passed**：`sketch` 节点/图元成员/关系计数，含 CIRCLE） |
| `cargo test -p cad-ui-core --locked` | PASS（**1005 passed**：status/glyph 投影、树 wire、长度/角度/半径/直径参数解析） |
| `cargo test -p app-web --lib --locked` | PASS（**155 passed**：生产 `dom-canvas` 打开路径装载 13 条关系、13 个锚点、`9`/`90°`/`R2` 文本） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2171 passed**：TS 类型、覆盖层、树解析、DIMCONSTRAINT 参数准入） |
| `cargo clippy -p cad-constraint -p cad-domain -p cad-app -p cad-host -p cad-ui-core -p cad-store-zip --all-targets --locked -- -D warnings` | PASS |
| `cargo fmt --all -- --check` / file-size / i18n / architecture / command-docs / fixture-manifest | PASS；域 chrome 基线比对 **4/4 0.000%**（cad2d/bim/concept/mechanical，软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/mechanical-constraint-sketch.png`，由
`node scripts/ui-golden.cjs --url … --out … --open apps/desktop-ui/test/fixtures/mechanical-constrained-sketch.ymodel --background '#8ea3b8' --command FIT --tab 2`
生成 —— 即**重新打开**含 `tables/constraints.json` 的归档（2×HORIZONTAL、2×VERTICAL、
2×EQUAL、4×COINCIDENT、1×LENGTH=9、1×ANGULAR=90、1×RADIUS=2）。画面显示解出的矩形与圆、
10 枚几何徽标、数值“9”/“90°”/“R2”，左侧 FeatureManager 显示“草图1”与
`5 个图元 · 13 个关系`。归档经 `unzip`+`zstd` 独立核对：manifest minor 33，表内 13 行、
`length value=9.0`、`angular value=90.0`（度）、`radius value=2.0`。

**边界**：截图是 `chrome-headless-shell` 软件渲染，只是布局/DOM 证据，不是 GPU/像素/性能验收；
驱动尺寸是数值徽标，不是完整尺寸实体（无尺寸线/箭头/引线/尺寸界线）；角度为短弧 `(0,180)`。

## 3. NOT VERIFIED / 不在范围

- 真实 GPU、真机、Windows/macOS/Android 运行时一律 **NOT VERIFIED**；本轮只在 Linux 环境运行。
- DXF/DWG 的 acadrust 约束节点映射；`DC*`/`AUTOCONSTRAIN`/`CONSTRAINTBAR`/`CONSTRAINTSETTINGS`；
  样条/块成员上的关系；坐标尺寸、圆弧/圆上的几何关系（只做半径/直径驱动）。
- 约束的导入/导出拒绝码（`import.constraint.*`/`export.constraint.*`）尚未接线。
- 徽标不是可点选择/编辑入口（仅展示，不拦截指针）；关系编辑/删除不可撤销；撤销/重做删除
  不恢复被删实体的关系。
