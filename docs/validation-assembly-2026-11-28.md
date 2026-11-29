# 装配域首片：Insert Component + 三种组件配合 + DELMATE（`.ymodel` minor 37）（2026-11-28）

新增 `assembly` 应用域、`INSERTCOMPONENT`、`MATE COINCIDENT|DISTANCE <v>|PARALLEL` 与
`DELMATE`，组件复用既有块引用，配合关系写入新表 `tables/mates.json`。

## 1. 已接线

- **应用域**：`ApplicationDomain::Assembly`（token `assembly`）加入文档属性与切换器。装配
  profile 复用 SolidWorks 式域 ribbon，只有“插入零部件 / 重合配合 / 移动”三项；左侧
  FeatureManager/PropertyManager 托盘 + 新增配合面板（逐行删除走 `DELMATE`），无命令行。
- **INSERTCOMPONENT**：`INSERTCOMPONENT [<name>] <x> <y>` 解析为
  `CommandPayload::InsertComponent`，经既有块表读取与 INSERT 路径创建块引用；裸命令把文档
  第一个组件块放在原点。未知块按 `insertcomponent.no_block` 拒绝。
- **MATE 三种**：选中两个模型空间 INSERT 组件，配合总是把第二个组件解到第一个：
  `COINCIDENT` 使插入点重合；`DISTANCE <v>` 沿当前 `first→second` 方向（重合时取第一个组件的
  局部 X 轴）保持非负距离 `v`；`PARALLEL` 绕第二个组件的插入点旋转，使两者局部 X 轴一致
  （不平移）。一个事务/一步撤销；同一对组件 + 同 kind + 同 value 不重复记录。非组件选择按
  `assembly.mate.not_component`、数量不是两个按 `assembly.mate.needs_two_components`、
  距离非法按 `assembly.mate.invalid_value`、非距离带 value 按 `assembly.mate.value` 拒绝。
- **多配合求解**：每次 MATE 与每次打开都对全部配合做有界固定点求解（最多八趟），旋转与平移
  都在 1e-9 内幂等；链式配合（`A-B` 后 `B-C`）会在后续趟里传播；只把真正变化的 INSERT
  写进同一事务，已一致的文档不写。相互冲突的配合会在趟数上限内停止，命令只报告已应用的
  kind，不声称全局求解成功。
- **DELMATE**：裸命令读取当前选择，删除所有触及任一选中组件的配合行；只改会话，不移动几何、
  不写历史，下一次保存持久化更短的 `tables/mates.json`；无选择按
  `assembly.mate.selection_required`、带参数按 `assembly.mate.delete_takes_no_argument` 拒绝。
- **持久化**：`tables/mates.json`，行 `{kind, components:[a,b], value?}`（`value` 只出现在
  `distance` 行，缺省表示无标量），上限 256，`FORMAT_MINOR = 37`（同一未发布表内新增可选字段，
  旧 coincident/parallel 行按无 value 解码）。保存写会话配合；打开解码、过滤缺失/非 INSERT 组件，并按全部配合
  重解平移（已一致时不写事务），再装回 `SessionState`。删除组件时 `reconcile_selection` 同步
  丢弃引用它的配合。
- **FeatureManager / 配合面板**：`cad_mechanical_tree` 在模型空间 INSERT 上投影 `component` 行
  （token 为块名），在会话配合上投影 `mate` 行（`members` 为组件 id）；装配托盘的“配合”文件夹
  展示配合 kind 标签/值，点行选择对应组件。新增的 `assemblyMates` 托盘面板提供距离数值 +
  “应用距离配合”、 “平行配合”两个真实命令按钮，并逐行列出配合（kind、组件 id、删除按钮）；
  点行选组件、删除按钮走 `cad_select_entities` + `DELMATE`。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --test assembly_roundtrip --locked` | PASS（**7 passed**：重合保存/安装重放；INSERTCOMPONENT；链式重解 + DELMATE 持久化；重复 MATE 去重 + 空选择拒绝；距离保持方向/持久化；平行旋转/不平移/持久化；距离 payload 校验与同值去重） |
| `cargo test -p cad-app --lib --locked` | PASS（**3605 passed**） |
| `cargo test -p cad-domain --locked` | PASS（**294 passed**：三角色 token、distance value 校验、JSON 省略/解码） |
| `cargo test -p cad-host --lib --locked` | PASS（**510 passed**：component 行与三种 mate 行投影） |
| `cargo test -p cad-store-zip --lib --locked` | PASS（**49 passed**）；`--test constraints_minor` **6 passed**（mates 写 minor 37） |
| `cargo test -p cad-connector-acadrust --lib --locked` | PASS（**551 passed**） |
| `cargo test -p cad-ui-core --locked` | PASS（**1006 passed**，命令表含 `DELMATE`） |
| `cargo test -p app-web --lib --locked` | PASS（**155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2176 passed**，含 5 域切换、四按钮装配 ribbon、MATE 语法准入、配合面板与 `assemblyMates` 托盘种类准入） |
| `cargo fmt --all -- --check` / clippy（受影响 crate）/ file-size / i18n / architecture / command-docs / fixture-manifest | PASS；域 chrome 基线 **5/5 0.000%**（软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/assembly-mate.png`，打开
`apps/desktop-ui/test/fixtures/assembly-two-components.ymodel`（三个块组件 `PART_A`
矩形、`PART_B` 圆、`PART_C` 矩形；一条 6 单位距离配合 `#30-#31` 与一条平行配合
`#30-#32`）。画面显示装配 ribbon“插入零部件/重合配合/平行配合/移动”，FeatureManager 显示
`PART_A #30`、`PART_B #31`、`PART_C #32`、配合文件夹与“距离/平行”，配合面板含距离输入框
（10）、“应用距离配合/平行配合”按钮、两行配合与删除按钮；画布显示三个分开的组件。

**边界**：截图是软件 Chromium，仅布局/DOM 证据；组件是块引用，不是独立零件文件；配合只作用于
组件插入点与局部 X 轴，没有面/边/轴拾取。

## 3. NOT VERIFIED / 不在范围

- 角度配合、面/边/轴拾取配合、配合求解器的一般自由度（当前只按配合顺序做有界固定点迭代）、
  子装配、外部零件文件、装配爆炸/干涉/质量属性；
- 真实 SolidWorks/其他 CAD 的装配文件互操作；`mates.json` 是本项目表格，不是 DXF/DWG 语义；
- 真实 GPU、真机、Windows/macOS/Android 运行时 NOT VERIFIED；大量 SolidWorks 功能未实现。
