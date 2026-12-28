# 机械设计域 UI / 能力复刻第 262 轮验收（2026-12-28）

本轮 2 条并行 lane（`tiltedcurves`：`DRAWMODELITEMS` 倾斜圆/弧按投影位置标注；`trthread`：`HOLE THREAD` 自定义梯形螺纹 `Tr<major>x<pitch>`），worktree 隔离，分别合并、fmt 并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `7729373dd`） | **HOLE THREAD Tr**（17 文件）：host `thread.rs` 680 行 `custom_trapezoidal`（Tr 大小写不敏感、窄十进制、正、pitch<major、≤1e6、底孔=公称−螺距、装饰圆半径=公称/2、规范名 `Tr<major>x<pitch>`、M/Tr 互斥、49 项标准表不变）；`hole_grammar.rs` 560 行；前端 `hole.ts` 312 行、`argument-hole-grammar.ts` 113 行、`HolePanel.tsx` 281 行（仅注释）；i18n `hole.hint` 更新（键数不变）；新测试 6+4+9 项；`AGENTS.md`。 |
| （cherry-pick `a507a5e82`） | **DRAWMODELITEMS 倾斜圆/弧**（6 文件）：`app_drawing_items_model.rs` 826 行：倾斜 CIRCLE 生成投影椭圆位置的真实直径尺寸（`ModelItem::Ellipse`），倾斜 ARC 生成投影位置的半径尺寸（`ModelItem::Arc`），侧视仍跳过、facing 旧路径逐字一致、源码 ELLIPSE 不变；新 `model_items_tilted_curves.rs` 617 行 4 项；旧 `model_items_projection.rs` 784 行 1 项更新；`AGENTS.md`。 |
| 主控修复 | 合并顺序后者 `tests/drawing/mod.rs` 自动合并；`cargo fmt --all` 格式化 `model_items_projection.rs`/`model_items_tilted_curves.rs`/`tests_commands.rs`；`tests_commands.rs` 注册数合并为 126；lane 验证文档追加主控验证节。 |
| 本轮验证 | 本文件 + 两个 lane 验证文档；本轮无布局 CSS 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- **模型项目（DRAWMODELITEMS）**：等轴测/二轴测/三轴测或经 `DRAWVIEW ... ROTATE` 旋转的视图里，圆和圆弧现在也能生成
  尺寸——圆按投影椭圆位置标注真实直径（Ø），圆弧按投影弧位置标注真实半径（R），不再被跳过；侧视退化成线段的圆/弧
  仍跳过，正对视图的圆/弧与以前完全一致。
- **孔（HOLE THREAD）**：除 49 个标准螺纹和自定义公制 `M<major>x<pitch>` 外，现在支持自定义梯形螺纹
  `Tr<major>x<pitch>`（大小写不敏感）；底孔直径=公称−螺距，装饰螺纹圆直径=公称；命令行、前端孔面板线程文本框与
  语法准入都支持，写错规格或主孔直径与底孔不匹配会明确拒绝且不写入。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked       PASS
cargo test -p cad-app --lib model_items --locked                   PASS 49 passed
cargo test -p cad-app --lib hole --locked                          PASS 213 passed
cargo test -p cad-ui-core --lib hole --locked                      PASS 42 passed
cargo test -p cad-app --lib --locked                               PASS 5498 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1620 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
(cd apps/desktop-ui && npm test)                                   PASS 6772 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11105 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7505 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：其他 crate 全量（本轮无改动，沿用上一轮 clippy/各基线）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与前端测试/构建；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 264 → **266**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：倾斜圆传给 `plan_ellipse_major_dimension` 的是纸面 ±Z 法向 + 长轴/比例表达（倾斜椭圆位置与真实直径正确，未修改 helper 对源 ELLIPSE 的旧行为）；倾斜圆/弧仅用 `|nz|` 判侧视，极小倾斜按倾斜处理，`normal` 单位化失败跳过且不加诊断；圆弧文本仍为真实半径，leader 锚点为投影弧中点；`Tr` 不在 49 项标准表中（走线程文本框，无下拉项），未知螺纹错误消息追加 `Tr` 说明，底孔不匹配沿用 `hole.thread_standard` 零写入，1e-6 容差；`model_items_tilted_curves.rs` 617 行、`model_items_projection.rs` 784 行、`app_drawing_items_model.rs` 826 行、`thread.rs` 680 行、`hole_grammar.rs` 560 行、`hole.ts` 312 行；无渲染/像素验证。
