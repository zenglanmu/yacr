# 机械设计域 UI / 能力复刻第 243 轮验收（2026-12-28）

本轮 1 条 lane（`modelitemsprojection`，Rust：`DRAWMODELITEMS` 选择投影视图时先按该视图方向旋转投影再映射；worktree 隔离，完成后清理），主控合并、修复嵌套解构、fmt 并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `7ac783527`） | **模型项目真实方向投影**（6 文件）：`app_drawing_items_model.rs` 686 行（`view_layer_rotation`、`selected_view_viewport` 返回 rotation、`flatten_view_point`；LINE/CIRCLE/ARC/ELLIPSE 分支旋转点/法向/长轴后送入 viewport；模型测量值不变；旋转后法向不面向视图的曲线跳过）；新 `model_items_projection.rs` 729 行 7 项（rotation 映射、3D FRONT/RIGHT/ISO 线、FRONT XZ 圆/弧/椭圆与 XY 跳过、RIGHT YZ 圆、ISO XY 圆跳过+Z 线）；r242 `model_items_view.rs` 699 行按真实方向投影更新（平面矩形 FRONT/RIGHT 16→4 objects 等）；`AGENTS.md`。 |
| 主控修复 | `app_drawing_items_model.rs` 嵌套解构 `let ((viewport, _), rotation)`；`cargo fmt --all`；lane 验证文档追加修正节。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r243-modelitemsprojection.md`；本轮无布局变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- “模型项目”在选中某个投影视图后，现在按该视图的真实方向投影模型几何（前视图/右视图/等轴测等与
  图纸上显示的投影副本方向一致）：直线按视图方向投影到视图区；圆/圆弧/椭圆在法向面向该视图时
  （如顶视图的 XY 圆、前视图的 XZ 圆）按真实位置标注直径/半径/长轴；侧看边线的圆与轴测视图的
  倾斜圆等不面向视图的曲线跳过（与之前规则一致，不画错位尺寸）。尺寸数值仍为真实模型尺寸；未选择或
  回退第一视图时行为不变；仍只写静态纸面尺寸、一个事务/一步撤销。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                      PASS
cargo test -p cad-app --lib model_items --locked                   PASS 36 passed
cargo test -p cad-app --lib drawing --locked                       PASS 2757 passed
cargo test -p cad-app --lib view --locked                          PASS 616 passed
cargo test -p cad-app --lib --locked                               PASS 5423 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1612 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
python3 scripts/check-i18n.py                                      PASS 11097 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7491 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`（本轮无前端/i18n 改动，沿用上一轮 `npm test` 6761 通过/构建通过）；其他 crate 全量（本轮无改动，沿用上一轮 clippy/各基线）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控修正节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 247 → **248**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：投影旋转用 `DRAWVIEW` 同款 `projection_rotation(DIR)` 并压平深度；模型测量值（LINE 真三维长度、CIRCLE 直径、ARC 半径、ELLIPSE 长轴直径）保持真实值而非投影缩短值；旋转后法向不面向视图的曲线跳过（侧视 XY 圆、ISO/DIMETRIC/TRIMETRIC 倾斜圆等），未做轴测曲线投影；平面几何在前/右视投影中退化为线，r242 平面 fixture 期望由 16→4 objects 是由真实投影行为导致（lane 已逐项记录旧→新，并新增 3D fixture 测试）；`DRAWSMARTDIM` 仍用第一视图 identity；诊断消息不区分视图；`app_drawing_items_model.rs` 686 行、`model_items_view.rs` 699 行、`model_items_projection.rs` 729 行、`tests/drawing/mod.rs` 695 行；未触碰 998/999/989/992/954/859 边缘文件；无渲染/像素验证。
