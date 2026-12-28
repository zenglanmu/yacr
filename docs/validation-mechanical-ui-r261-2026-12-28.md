# 机械设计域 UI / 能力复刻第 261 轮验收（2026-12-28）

本轮 1 条 lane（`modelitemsrotated`，Rust：`DRAWMODELITEMS` 选中被 `DRAWVIEW ... ROTATE` 旋转的视图时按旋转后的副本位置投影；worktree 隔离，完成后清理），主控合并、fmt 并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `489b3c2ed`） | **DRAWMODELITEMS 回放视图旋转**（9 文件）：`Application.drawing_view_rotations` 内存映射（document/layout/layer → (度数, 旋转前投影包围盒中心)）；`DRAWVIEW` 成功记录非 0 旋转、ROTATE 0/无旋转/STANDARD/失败/重画清键；`reset_for_new_content` 清空；`DRAWMODELITEMS` 选中该复制层时对 LINE/CIRCLE/ARC/ELLIPSE 的投影点/轴做额外纸面内旋转后再送入 viewport（测量值不变），未旋转/旧路径逐字不变；新 `model_items_rotated.rs` 703 行 5 项；`tests/drawing/mod.rs` 715 行；`AGENTS.md`。 |
| 主控修复 | `cargo fmt --all` 格式化 `lib_document.rs`/`model_items_rotated.rs`；lane 验证文档追加主控验证节。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r261-modelitemsrotated.md`；本轮无布局 CSS 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 用视图调色板/`DRAWVIEW FRONT ROTATE 30` 等旋转过的投影视图，选中该视图的副本层再执行“模型项目”
  （`DRAWMODELITEMS`）时，生成的尺寸现在落在旋转后的副本位置上（线、圆、弧、椭圆都按同一角度/中心旋转），
  同时尺寸数值仍是真实模型尺寸；未旋转视图与旧流程完全不变。用 `ROTATE 0` 或重新生成未旋转视图会清除记录。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --lib model_items --locked                  PASS 45 passed
cargo test -p cad-app --lib --locked                              PASS 5488 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1616 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11105 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7501 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：`npm test`/`npm run build`（本轮无前端改动，沿用 r260 6763 基线）；其他 crate 全量（沿用上一轮 clippy/各基线）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 263 → **264**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：视图旋转记录**仅在内存**（不随 `.ymodel` 保存；文件重开/替换/快照安装/New/Close 后丢失，选中曾旋转的视图会回退到未加额外旋转的旧投影，需重新生成视图）；undo `DRAWVIEW` 后键保留（redo 可恢复；层 id 单调，影响仅内存；重画/STANDARD/reset 清）；只有选中该 `VIEW_<dir>` 副本层时应用；未选择/回退第一个受支持 view 不应用；`DRAWVIEW` 旋转仅纸面内角度，未与 `DRAWSMARTDIM` 单模型实体路径联动（`DRAWSMARTDIM` 选中副本维度按副本几何本身，无需该记录）；`app_drawing_view.rs` 941 行、`app_drawing_items_model.rs` 754 行、`lib_document.rs` 357 行、`model_items_rotated.rs` 703 行；无渲染/像素验证。
