# 机械设计域 UI / 能力复刻第 265 轮验收（2026-12-28）

本轮 1 条 lane（`multiview`，Rust：`DRAWVIEW` 同一图纸支持多个投影侧视图；worktree 隔离，完成后清理），主控合并、修复测试遮蔽/clippy、fmt 并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `f09c53dcf`） | **DRAWVIEW 多侧视图**（10 文件）：`app_drawing_view.rs` 947 行（首调不变；追加委托）；新 `app_drawing_view_more.rs` 370 行；`frame.rs` 374 行 `projected_view_clips`；追加不同方向只写新 `VIEW_<dir>` 层+viewport（不重写 VIEW_TOP），最多 3 侧视图/4 viewport；确定性 2/3/4 视图带布局；旧视图按原 scale 重 fit；overrides 保持每 viewport 仅自身复制层未冻结；重复方向 `view_exists`、超限 `view_limit` 新文案；ROTATE/SCALE 对追加视图生效；STANDARD/SECTION/DETAIL 限制不变；新 `drawview_multiple.rs` 574 行 3 项；旧 `drawing_projected_view.rs` 1 项更新（不同方向第二次调用成功，重复方向 view_exists）；`tests/drawing/mod.rs` 734 行；`AGENTS.md`。 |
| 主控修复 | `drawview_multiple.rs` 变量遮蔽（外层 `bounds`→`all_bounds`/内层 `rect`）；clippy `unnecessary_get_then_check` → `!contains_key`；`cargo fmt --all` 格式化 3 文件；lane 验证文档追加主控验证节。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r265-multiview.md`；本轮无布局 CSS 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 同一张工程图图纸现在可以放多个投影侧视图：先用视图调色板/`DRAWVIEW FRONT` 得到顶视图+前视图后，
  再选 `RIGHT`/`ISO` 等不同方向会追加对应方向的视图（放在右侧上方/下方，已有视图按原比例重新适配）；
  最多 3 个侧视图（加顶视图共 4 个视图）。同一方向重复生成仍提示已存在；超过上限会明确提示；
  每个视图可独立带比例/旋转（`SCALE`/`ROTATE`）；对任一视图的副本选择“模型项目/智能尺寸/中心标记”等命令
  都能正确映射到该视图（各自图层只在自己的 viewport 中可见）。`STANDARD` 标准三视图流程与剖视/局部视图的
  既有视图限制保持不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --lib drawview --locked                     PASS 75 passed
cargo test -p cad-app --lib model_items --locked                  PASS 63 passed
cargo test -p cad-app --test drawing_projected_view --locked      PASS 9 passed
cargo test -p cad-app --lib --locked                              PASS 5519 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1622 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11106 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7515 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：`npm test`/`npm run build`（本轮无前端改动，沿用 r264 6773 基线）；其他 crate 全量（沿用上一轮 clippy/各基线）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 270 → **271**）；`.ymodel` minor 保持 **99**；无 schema 变更。

边界：首调（单侧视图）行为/几何/诊断/旧测试逐字保持；追加要求 `VIEW_TOP` 存在且所有 viewport 各自唯一未冻结复制层均为 `VIEW_*`（带 `DETAIL_`/`SECTION_` viewport 的布局仍按旧 `drawing.view_limit` 拒绝追加）；最多 3 个侧视图（4 viewport）；纸面为确定性 2/3/4 视图带布局（A4 精确坐标见验证文档；随图纸缩放）；追加时已有投影视图按原 scale 重新 fit 到新 band（clip/transform 改变，undo 整体恢复）；新 viewport 冻结所有既有层（含普通层/旧复制层），每个 viewport 只有自身复制层未冻结；`DRAWVIEW TOP` 仍 `drawing.view_unsupported`（projection_rotation 无 TOP 分支，未改）；`STANDARD` 既有 3 视图布局可再追加 1 个方向到 4 viewport，再调 STANDARD 仍旧 view_limit 拒绝；SECTION/DETAIL 限制不变；`app_drawing_view_more.rs` 370 行、`frame.rs` 374 行、`drawview_multiple.rs` 574 行、`app_drawing_view.rs` 947 行；无渲染/像素验证。
