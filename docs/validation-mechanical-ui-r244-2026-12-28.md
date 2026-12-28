# 机械设计域 UI / 能力复刻第 244 轮验收（2026-12-28）

本轮 1 条 lane（`smartdimcopy`，Rust + i18n 提示：`DRAWSMARTDIM` 支持直接标注视图/剖视/详图副本几何；worktree 隔离，完成后清理），主控合并、修复 viewport 解构/测试类型推断、更新旧 r241 副本拒绝期望并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `d53814fd1`） | **智能尺寸副本选择**（8 文件）：`app_drawing_items.rs` 841 行（`is_dimension_copy_layer`/`copy_layer_viewport`/单实体副本分支；值=副本显示尺寸；模型与两线角度路径不变）；新 `smart_dim_copy.rs` 720 行 10 项（FRONT 线/圆/弧、ISO 椭圆与投影长度、TOP/STANDARD RIGHT viewport、隐藏/未映射拒绝、Paper/角度拒绝、SECTION/DETAIL 副本线）；`AGENTS.md`；i18n hint 文案更新；`model_items_after_view.rs` 既有副本拒绝断言更新。 |
| 主控修复 | `app_drawing_items.rs` `SupportedView` tuple 解构（两分支 `(transform, _)`）；`smart_dim_copy.rs` `.collect::<Vec<_>>()`；`model_items_after_view.rs` 最后一段 `VIEW_TOP` 副本改为成功（4 objects、`measured 100.00`）；`cargo fmt --all`；lane 验证文档追加修正节。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r244-smartdimcopy.md`；本轮无布局变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- “智能尺寸”现在可以直接点选图纸上显示的几何副本（投影视图、剖视图、详图里的直线/圆/圆弧/椭圆）来标注该
  视图中的显示尺寸：投影视图里直线按副本长度、圆按副本直径（Ø）、圆弧按副本半径（R）、椭圆按副本长轴直径，
  尺寸写在对应视图区（前视图在右带、标准三视图的右视图在第三视口、剖视/详图在各自视口），采用副本显示
  几何测量（等轴测里斜向直线显示为投影长度，不再报真实三维长度）。模型空间选实体仍按原规则用第一视图、
  真实模型尺寸；选中两条线做角度/平行距离仍只接受模型直线。隐藏的副本层、无对应视图的画层或歧义选择
  仍按原原因提示且不写入。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                      PASS
cargo test -p cad-app --lib smart_dim --locked                     PASS 52 passed
cargo test -p cad-app --lib model_items --locked                   PASS 36 passed
cargo test -p cad-app --lib drawing --locked                       PASS 2767 passed
cargo test -p cad-app --lib --locked                               PASS 5433 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1612 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
(cd apps/desktop-ui && npm test)                                   PASS 6761 passed / 0 failed（含 tsc）
python3 scripts/check-i18n.py                                      PASS 11097 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7492 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：`npm run build`（本轮无前端运行时代码改动，仅 i18n hint 文案；上一轮已构建）；其他 crate 全量（本轮无改动，沿用上一轮 clippy/各基线）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与前端测试（含 tsc）；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控修正节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 248 → **249**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：副本测量值取显示/投影后几何（ISO 直线为投影长度而非真 3D），与模型实体选择的真实模型尺寸不同；副本选择需其所在复制层是某个受支持 viewport 的唯一未冻结复制层（隐藏层/无匹配/多未冻结层歧义均按原拒绝）；`SECTION_<id>` 层同时含剖面线/矩形/标签，`DETAIL_<id>` 层同时含边界/副本，选中其中任意 LINE/CIRCLE/ARC/ELLIPSE 都会按该视图测量其自身显示尺寸（未区分副本与边界/剖面线来源）；两线角度/平行距离仍仅模型 LINE；视图副本坐标已是投影后坐标，直接经所属 viewport.model_to_paper 映射，无额外旋转；`app_drawing_items.rs` 841 行、`smart_dim_copy.rs` 720 行、`tests/drawing/mod.rs` 699 行、`model_items_after_view.rs` 更新、`model_items_after_view` 中 `DRAWMODELITEMS` 复制层排除仍成立；`DRAWVIEW` 后手工新建额外 `VIEW_*` 层会歧义拒绝；未触碰 998/999/989/992/954/859 边缘文件；无渲染/像素验证。
