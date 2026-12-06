# 2D 收口与 UI 接线（2026-12-06）

本批把若干已存在命令路径的 2D/界面缺口推进到**支持域内不再有可写明缺口**，并拆除机械/概念域里
指向已实现命令的 `pending` 占位。**计数不变**：`SSX`、`REVCLOUD`、`DIMCONSTRAINT`/`GEOMCONSTRAINT`
仍有写明边界，`CLASSICGROUP` 仍缺“把当前选择加入编组”。

## 1. 已接线

- **SELECTSIMILAR**：默认集合改为 AutoCAD `SELECTSIMILARMODE` 130（**Layer + Name**）；新增
  `Linetype scale` / `Plot style` 两个可选维度；块成员用 `ref_effective_layer`/`LayerScope` 取
  INSERT 的**有效图层**，layer 与 plot style 都按它比较；linetype scale 经
  `sanitize_linetype_scale` 归一。实体级 plot style 未建模，只比较有效层的存储名；透明度仍是
  声明的非判据。
- **SSX FLAG**：DXF 组 66 attributes-follow —— 带属性值的 `INSERT`（`Compound` 递归），模板
  seed 读同一谓词；删除 `ssx.flag_not_modelled`。`THICKNESS`/`VECTOR` 保持具名拒绝。
- **REVCLOUD typed 坐标**：`RECT|RECTANGULAR <p1> <p2>`、`POLY|POLYGONAL <p...> [CLOSE]
  [ARC <n>]`、`FREEHAND <p...> [CLOSE] [ARC <n>]` 直接构造且不读选择；bare/OBJECT/MODIFY 与
  无坐标形态仍是选择派生。前端参数语法 + 参数感知选择门（坐标形态无选择也放行）。
- **二维约束**：`GEOMCONSTRAINT CONCENTRIC`（两个 CIRCLE/ARC，复用 `Coincident` 固定圆心）；两点
  `DIMCONSTRAINT ALIGNED|DISTANCE <v>`（复用 `Distance` 原始约束）。新 kind 是既有
  `tables/constraints.json` 行的增量字符串，`FORMAT_MINOR` 仍为 **58**；DXF/DWG 写
  `ACCONCENTRICCONSTRAINT`/`ACDISTANCECONSTRAINT`，只导入无歧义形状。两条 LINE 的距离形式按
  `constraint.aligned_line_endpoints_unsupported` 拒绝。
- **UI**：机械菜单 Smart Dimension → `DIMCONSTRAINT`、Sweep → `SWEEP`、Section Properties →
  `SECTIONPROPS`、Material/Appearance → `MATERIALS`；装配 More mates 聚焦既有
  `mechanical.mates` 托盘；概念 Outliner 打开 `concept.outliner` 托盘。
- **CLASSICGROUP**：文档编组面板改为真实编辑——create（`GROUP CREATE`，捕获当前选择）/rename/
  delete/逐成员 remove（`GROUPEDIT REMOVE`，先把选择替换为同一成员）/按组选中成员
  （`cad_select_entities`，拒绝空组、嵌套实例路径、非安全十进制 id）。仍无 `GROUPEDIT ADD`
  当前选择控件：`cad_status` 不暴露选择 id。

## 2. 验证（Linux x86_64，本机）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app select_similar --locked` | PASS（**11 passed**） |
| `cargo test -p cad-app ssx --locked` | PASS（**9 passed**） |
| `cargo test -p cad-app revcloud --locked` | PASS（**14 passed**） |
| `cargo test -p cad-app constraint --locked` | PASS（**21 + 14 passed**） |
| `cargo test -p cad-ui-core revcloud --locked` | PASS（**5 passed**） |
| `cargo test -p cad-ui-core payload_options --locked` | PASS（**12 passed**） |
| `cargo test -p cad-ui-core constraint --locked` | PASS（**9 passed**） |
| `cargo test -p cad-ui-core --locked` | PASS（**1040 passed, 1 ignored**） |
| `cargo test -p cad-domain --locked` | PASS（**347 passed**） |
| `cargo test -p cad-constraint --locked` | PASS（**13 passed**） |
| `cargo check -p cad-app --all-targets --locked` | PASS |
| `cargo check -p cad-connector-acadrust --all-targets --locked` | PASS |
| `cargo clippy -p cad-app -p cad-domain -p cad-ui-core -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings` | PASS |
| `cargo fmt --all -- --check` | PASS |
| `(cd apps/desktop-ui && npx tsc --noEmit)` | PASS |
| `(cd apps/desktop-ui && npm test)` | PASS（**2281 passed, 0 failed**） |
| `python3 scripts/check-i18n.py` | PASS（4285 keys，两目录一致） |
| `python3 scripts/check-command-docs.py` | PASS（0 mismatches） |
| `python3 scripts/check-file-size.py` | PASS |
| `git diff --check` | PASS |

非本批全量：`cargo test --workspace`、`cargo check --workspace --all-targets`、Windows/macOS/
Android/Web 目标编译与运行时**本轮未跑**。

## 3. NOT VERIFIED / 不在范围

- 仅 Linux 本机 Rust/前端契约；**GUI、GPU、像素、真机、性能**均未验证。
- Windows/macOS/Android/Web 运行时：**NOT VERIFIED**；本批没有按载体分叉，但也没有这些载体的
  运行证据。
- `REVCLOUD Calligraphy`（多段线样式字段）、`SSX THICKNESS/VECTOR`（实体厚度/挤出字段）、
  `CLASSICGROUP` 的 ADD 当前选择、两条 LINE 的驱动距离都仍是**显式缺口**，未用空成功或伪造数据
  补齐。
- SELECTSIMILAR 的 Settings 对话框属全局交互范围；payload 维度已接线但没有面板。
