# 机械设计域 UI / 能力复刻第 264 轮验收（2026-12-28）

本轮 2 条并行 lane（`tiltedellipse`：`DRAWMODELITEMS` 倾斜源椭圆按投影 SVD 位置标注真实长轴直径；`notetext`：`DRAWNOTE` 可选大写 `TEXT` 字面量前缀），worktree 隔离，分别合并、fmt 并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `e526bd076`） | **DRAWMODELITEMS 倾斜椭圆**（9 文件）：`plan_ellipse_major_dimension_with_diameter` 新 helper + `app_drawing_items_tilted_ellipse.rs` 156 行 SVD 规划；`app_drawing_items_model.rs` 852 行 facing 旧路径/倾斜 SVD 分流；部分弧/侧视/退化跳过；`DRAWSMARTDIM` 不变；新 `model_items_tilted_ellipse.rs` 892 行 7 项；`tests/drawing/mod.rs` 728 行；`AGENTS.md`。 |
| （cherry-pick `17437d2e7`） | **DRAWNOTE `TEXT` 前缀**（12 文件）：`drawtitle_argument.rs` 984 行解析大写 `TEXT` 字面量；前端 `argument-bom-grammar.ts` 614 行、`note.ts` 61 行（首词 HEIGHT/ANGLE/TEXT 自动加 `TEXT `）；i18n hint 更新（键数不变）；`note_arguments.rs` 809 行 +2；`drawnote_angle.rs` 888 行 +1；前端 `drawing-note.test.ts` 349 行、`argument-bom.test.ts` 515 行；`AGENTS.md`。 |
| 主控修复 | `TEXT` 标记改为仅大写以保留旧 `text`/`Text` 文本行为（旧测试 `DRAWNOTE 0 0 leader 1 2 text` 恢复通过）；`note_arguments` 小写用例改旧文本语义；`drawnote_angle` 期望角度类型标注 f64；`cargo fmt --all` 格式化 4 文件；lane 验证文档追加主控验证节。 |
| 本轮验证 | 本文件 + 两个 lane 验证文档；本轮无布局 CSS 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- **模型项目（DRAWMODELITEMS）**：等轴测/二轴测/三轴测或旋转视图里，模型空间的**完整椭圆**现在也能生成
  尺寸——按投影后椭圆的真实长轴方向放置，文字仍是真实模型长轴直径（Ø）；部分椭圆弧仍不支持，侧视/退化仍跳过。
  正对视图的椭圆与以前完全一致；`DRAWSMARTDIM` 单模型椭圆仍按原规则只支持正对视图的完整椭圆。
- **注释（DRAWNOTE）**：新增可选的字面量前缀 `TEXT`（仅大写）：`DRAWNOTE 35 200 TEXT HEIGHT 5` 写出文本
  “HEIGHT 5”；`TEXT TEXT foo` 写出文本 “TEXT foo”；不写 `TEXT` 时旧行为不变（小写 `text` 仍是普通文本）。
  注释面板会自动给以 HEIGHT/ANGLE/TEXT 开头的文本加上 `TEXT ` 前缀，所以面板里输入以关键字开头的注释不再被误解析。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked       PASS
cargo test -p cad-app --lib model_items --locked                   PASS 62 passed
cargo test -p cad-app --lib drawnote --locked                      PASS 24 passed
cargo test -p cad-ui-core --lib note --locked                      PASS 15 passed
cargo test -p cad-app --lib --locked                               PASS 5516 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1622 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
(cd apps/desktop-ui && npm test)                                   PASS 6773 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11106 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7513 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：其他 crate 全量（本轮无改动，沿用上一轮 clippy/各基线）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与前端测试/构建；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 268 → **270**）；`.ymodel` minor 保持 **99**；无 schema 变更。

边界：倾斜椭圆投影比例被 clamp ≤1（投影成圆时仍输出真实长轴直径 Ø）；仅完整椭圆（`|sweep|>=TAU-tol`），部分椭圆弧仍不支持；`|view_normal.z|/|n|<=1e-9` 侧视跳过；退化（normal×u 叉积、σ1≤1e-9、ratio≤0）逐项跳过且无逐项诊断（全部跳过仍按既有 `drawitem.nothing` 拒绝）；`DRAWSMARTDIM` 单模型椭圆行为不变（仍只 facing）；`TEXT` 标记仅大写（小写/混合保留为普通文本），`TEXT` 后无文本 `drawing.note_empty`；文本以大写 `TEXT` 开头且想保留字面文本需 `TEXT TEXT ...`；面板 helper 自动加前缀仅在首词 HEIGHT/ANGLE/TEXT；`drawtitle_argument.rs` 984 行（仅余 16 行）、`drawnote_angle.rs` 888 行、`model_items_tilted_ellipse.rs` 892 行、`note_arguments.rs` 809 行；无渲染/像素验证。
