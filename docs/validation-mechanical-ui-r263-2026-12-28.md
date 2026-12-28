# 机械设计域 UI / 能力复刻第 263 轮验收（2026-12-28）

本轮 2 条并行 lane（`viewpersist`：`DRAWVIEW ... ROTATE` 旋转记录持久化（`.ymodel` minor 98→99）；`balloonsquarecircle`：`BALLOON` 第 14 种形状 `SQUARE_CIRCLE_INSPECTION`），worktree 隔离，分别合并、fmt 并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `70a9f3b0e`） | **视图旋转记录持久化**（43 文件）：新 `.ymodel` 表 `tables/drawing-view-rotations.json`，`FORMAT_MINOR` 98→99（仅带记录时写 99）；读门 minor<99 含表拒绝 `unsupported_minor`、无表旧档照常；写侧拒绝非有限、读侧严格解码（坏行 `drawing.view_rotation_row:` 拒绝且不替换文档）；SAVE/OPEN 接入；12 个 minor pin 测试与 byte-identical/`minor.rs` 同步；`cad-store-zip/tests/drawing_view_rotations_minor.rs` 6 项；`cad-app/tests/drawing/model_items_rotated_persist.rs` 416 行 6 项；`docs/ymodel` 与 `AGENTS.md`。 |
| （cherry-pick `e98365af1`） | **BALLOON 方形圆检验**（21 文件）：`SquareCircleInspection` 第 14 形状（方形 half=R/√2 + 内切圆 half + 居中文字；4 LINE→Circle→TEXT；6/9 对象；rim 内切圆）；`symbols.rs` 211 行、`balloon` 文件 500 行；`SymbolsPanel` 14 项；i18n +1 键（11105→11106）；新 `balloon_square_circle.rs` 348 行 4 项；语法/前端矩阵同步；`AGENTS.md`。 |
| 主控修复 | 两条 lane 合并顺序自动合并；`cargo fmt --all` 格式化 `app_drawing_view_rotations.rs`/`balloon_square_circle.rs`/`model_items_rotated_persist.rs`/`minor.rs`/`read.rs`/`drawing_view_rotations_minor.rs`；lane 验证文档追加主控验证节。 |
| 本轮验证 | 本文件 + 两个 lane 验证文档；本轮无布局 CSS 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- **保存/重开视图旋转**：用 `DRAWVIEW FRONT ROTATE 30`（或视图调色板旋转角度）旋转过的投影视图，保存为
  `.ymodel` 后重新打开，记录仍在——选中该视图的副本层执行“模型项目”（`DRAWMODELITEMS`）生成的尺寸仍落在
  旋转后的副本位置（旧档无记录时照旧回退）。带视图旋转记录的文档会以新的 `.ymodel` minor 99 写出，旧版本
  程序打开会明确提示版本不支持；没有视图旋转记录的文档格式档位不变，旧文件照常打开。
- **气泡形状“方形圆检验”**：工程图符号托盘的形状下拉新增第 14 项“方形圆检验”（Square Circle Inspection）：
  写出的气球是方形轮廓内加一个内切圆，编号文字居中；引线起点落在内切圆轮廓上。命令行
  `BALLOON ... SHAPE SQUARE_CIRCLE_INSPECTION` 同样支持。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core --all-targets --locked PASS
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-store-zip --locked                              PASS（全测试通过；含 drawing_view_rotations_minor 6 passed）
cargo test -p cad-app --lib model_items --locked                  PASS 55 passed
cargo test -p cad-app --lib balloon --locked                      PASS 40 passed
cargo test -p cad-ui-core --lib balloon_argument --locked         PASS 2 passed
cargo test -p cad-app --lib --locked                              PASS 5508 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1620 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6772 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS（含插件 bundle）
python3 scripts/check-i18n.py                                     PASS 11106 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7511 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：其他 crate 全量（本轮无改动，沿用上一轮 clippy/各基线）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试（cad-domain/cad-db/cad-store-zip/cad-app/cad-ui-core 及相关 clippy）、10-crate clippy、fmt、门禁与前端测试/构建；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 266 → **268**）；`.ymodel` minor 提升 **98 → 99**（仅带旋转记录文档写 99；旧档无表不变）。

边界：旋转记录表按 `(layout, layer)` 行存储，安装时不校验 layout/layer 是否仍存在（陈旧层记录保持 inert，不会命中 DRAWMODELITEMS）；读侧坏行拒绝且不替换文档；`rows_to_json` 拒绝非有限值；新表读门仅针对 minor<99 且非空表；viewpersist 新表使 `FORMAT_MINOR=99`，12 个既有 minor pin 测试与 archive byte-identical/`minor.rs` top-tier 断言已同步，shell opening 仍为 98；`docs/ymodel` reference 旧 stale 65 更新为 99，versioning 66–98 历史表未回填；`max_entry_bytes.rs` 998 行；`SQUARE_CIRCLE_INSPECTION` 按形状名做确定性几何（方形 half=R/√2 + 内切圆半径 half + 居中文字；对象顺序 4 LINE→Circle→TEXT；无 leader 6/带 leader 9；rim 内切圆；通用消息仍叫 outline），未逐像素比对官方截图；`balloon_square_circle.rs` 348 行、`app_drawing_items_model.rs` 828 行、`thread.rs` 680 行；无渲染/像素验证。
