# 机械设计域 UI / 能力复刻第 288 轮验收（2026-12-28）

本轮 1 条后端 lane：`smarttiltellipse`（`DRAWSMARTDIM` 单选模型 ELLIPSE 支持倾斜/非正对视图；复用 DRAWMODELITEMS 的投影 SVD 长轴规划，真实模型长轴直径文本/2 实体/诊断/undo 不变；正对旧路径逐字不变）；主控合并、编译/测试/旧测试同步/clippy/fmt/门禁验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `fb7926220` | **DRAWSMARTDIM 倾斜模型椭圆**（8 文件）：`app_drawing_items.rs` 900→**925**（ELLIPSE 分支旧 facing 优先，仅 `!from_copy` 且旧 `drawsmartdim.not_in_view` 时转倾斜）；`app_drawing_items_tilted_ellipse.rs` **274**（抽 `tilted_ellipse_projection` 共用；新 `plan_tilted_ellipse_smart_dimension`）；`app_drawing_items_model.rs` **853**（doc）；新 host `smart_dim_tilted_ellipse.rs` **717**（9 项）；`tests/drawing/mod.rs` **772** 注册；`model_items_tilted_ellipse.rs` 仅注释；`AGENTS.md`；lane 验证文档。 |
| 主控修复 | `smart_dim_tilted_ellipse.rs` 一处未用 `mut app`（clippy）；`cargo fmt --all`；lane 文档追加主控验证节。 |
| 本轮验证 | 本文件；本轮无截图（几何为 Rust 单元/集成测试级验证）。 |

## 2. 本轮用户可见变化

- 工程图智能尺寸（`DRAWSMARTDIM`）单选模型完整椭圆时，倾斜/非正对视图（斜视图、轴测/二轴测/三轴测及预旋转等价视角）现在也能生成 **真实模型长轴直径** 尺寸：`Ø<模型长轴直径>` 文本不随投影缩放，投影长轴方向由 SVD 主特征向量确定；引线/文本偏移/实体数与正对时一致。
- 正对视图的旧输出逐字不变；侧视退化仍明确拒绝 `drawsmartdim.not_in_view`；中心/长轴端点越出视图 `drawsmartdim.outside_view`；非有限/ratio 越界/投影退化 `drawsmartdim.degenerate`；部分椭圆弧仍 `drawsmartdim.ellipse_partial`；副本选择、LINE/CIRCLE/ARC/两线路径不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                                   PASS
cargo test -p cad-app --lib smart --locked                                      PASS 68 passed
cargo test -p cad-app --lib drawsmartdim --locked                               PASS 1 passed
cargo test -p cad-app --lib model_items --locked                                PASS 63 passed
cargo test -p cad-app --lib --locked                                            PASS 5656 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                                        PASS 1662 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                                      PASS
python3 scripts/check-i18n.py                                                   PASS 11127 keys, 2 catalogs
python3 scripts/check-file-size.py                                              PASS 7586 files, limit 1000
python3 scripts/check-file-naming.py                                            PASS
python3 scripts/check-command-docs.py                                           PASS 0 mismatches
python3 scripts/check-architecture.py                                           PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`（本轮无前端/i18n 改动，沿用 r287 的 6844 / build OK 基线）；其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；host 重建/截图；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 294 → **295**：DRAWSMARTDIM 倾斜模型椭圆）；`.ymodel` minor 保持 **101**；无 schema/i18n 变更（11127）。

边界：DRAWSMARTDIM 模型源始终投影到第一受支持 viewport（普通 `MAKEDRAWING`/`DRAWVIEW` 的 top 视图，identity），不读取/应用 `DRAWVIEW ... ROTATE` 记录（旧模型源行为；测试断言记录存在但输出按 identity）；倾斜分支用 identity rotation、无 extra rotation、view_center=(center.x,center.y,0)；旧正对路径（含 -Z 法向）优先且逐字不变；倾斜路径复用 `DRAWMODELITEMS` 同一 SVD（`u=major_axis`、`w=ratio·|u|·normalize(normal×u)`、`C=AAᵀ` 最大特征值/特征向量、`σ1/σ2`、`projected_ratio=σ2/σ1 clamp≤1`）；文本仍 `Ø{2·|major_axis|:.2}`，2 实体 leader LINE 100 + TEXT 101，4 mm 文本偏移、`drawing.smart_dimension` 诊断、单事务/一步 undo/revision 不变；参数非有限/ratio∉(0,1]/major 非法/start-sweep 非有限/投影退化（normal∥major/σ1≤1e-9/ratio≤0）→ `drawsmartdim.degenerate`；部分椭圆弧（|sweep|<TAU-tol）→ `drawsmartdim.ellipse_partial`（旧 helper 优先于方向判断）；侧视 edge-on（|normal.z|/|normal|≤1e-9）→ 既有 `drawsmartdim.not_in_view`+旧文案；中心/长轴端点出 `viewport.paper_bounds` → `drawsmartdim.outside_view`；文本锚点 4 mm 偏移不单独检查 viewport/sheet 边界（与旧单椭圆一致）；副本选择 `from_copy` 完全走旧逻辑；`app_drawing_items.rs` 925、`app_drawing_items_tilted_ellipse.rs` 274、`app_drawing_items_model.rs` 853、`smart_dim_tilted_ellipse.rs` 717、`tests/drawing/mod.rs` 772；旧 `smart_dim_ellipse` ±X/±Y edge-on 与 -Z 正对路径保持；本轮无截图。
