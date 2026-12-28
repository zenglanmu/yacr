# 机械设计域 UI / 能力复刻第 246 轮验收（2026-12-28）

本轮 1 条 lane（`smartdimcopyangle`，Rust + i18n 提示：`DRAWSMARTDIM` 两条副本 LINE 支持夹角/平行距离；worktree 隔离，完成后清理），主控合并并验收（lane 已完成 rustfmt）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `b6fa46a57`） | **两副本 LINE 角度/平行距离**（8 文件）：`app_drawing_items.rs` 898 行（`draw_smart_angle_dim` 两选副本分类/共享 viewport/混合拒绝；角度=纸面夹角、平行距离=副本几何距离）；`smart_dim_copy.rs` 745 行旧测试更新；新 `smart_dim_copy_angle.rs` 443 行 5 项（FRONT 两副本 90°/平行 20、混合/不同视图拒绝、DETAIL 副本 90°）；`tests/drawing/mod.rs` 703 行；i18n hint 文案；`AGENTS.md`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r246-smartdimcopyangle.md`；本轮无前端运行时代码/布局变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- “智能尺寸”现在也支持同时选中同一视图里的两条副本直线来标注：两条图线不平行时写夹角（显示为 `90.00°`
  这样的角度标注，位于该视图区），平行时写两线平行距离；角度/距离按副本显示几何计算（等轴测里斜向线为
  投影后长度/距离）。两条模型直线仍按原规则写真实模型角度/距离；一条模型线加一条副本线、或来自不同
  视图图层的两条副本线会明确提示“不可见/不能一起标注”且不写入。单选副本继续支持线/圆/弧/椭圆。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                      PASS
cargo test -p cad-app --lib smart_dim --locked                     PASS 57 passed
cargo test -p cad-app --lib drawing --locked                       PASS 2772 passed
cargo test -p cad-app --lib --locked                               PASS 5438 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1612 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
(cd apps/desktop-ui && npm test)                                   PASS 6761 passed / 0 failed（含 tsc）
python3 scripts/check-i18n.py                                      PASS 11097 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7494 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：`npm run build`（本轮无前端运行时代码改动，仅 i18n hint 文案；上一轮已构建）；其他 crate 全量（本轮无改动，沿用上一轮 clippy/各基线）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与前端测试（含 tsc）；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 249 → **250**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：两副本角度/平行距离仅接受同一复制层、匹配同一受支持 viewport 的两条 LINE；模型+副本混合或不同副本层按 `drawsmartdim.not_in_view` 拒绝且零写入；Paper 行两选仍 `not_model`；两副本数值取副本投影后几何（ISO 等投影缩短），模型两线仍为真实 3D 值/第一视图；`drawsmartdim.angle_lines` 与 `not_addressable` 的用户可见错误消息更新为不再只提 model（旧测试只断言 code，未改断言）；`app_drawing_items.rs` 898 行、`smart_dim_copy.rs` 745 行、`smart_dim_copy_angle.rs` 443 行、`tests/drawing/mod.rs` 703 行；未触碰 998/999/989/992/954/859 边缘文件；无渲染/像素验证。
