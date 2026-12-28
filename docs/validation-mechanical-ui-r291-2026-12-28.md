# 机械设计域 UI / 能力复刻第 291 轮验收（2026-12-28）

本轮 1 条后端 lane：`centerlineangle`（`CENTERLINE` 对两条非平行 LINE 生成角平分线，模型/纸面/副本三路径；平行两线旧行为不变）；主控另采集真实宿主 Drawing 页签局部视图按钮打开 Detail 面板截图证据。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `b283b2310` | **CENTERLINE 角平分线**（10 文件）：新 `app_extended_edit4/centerline_angle.rs` **115**（centerline_between/angle_bisector_line）；`insert_similarity_tolerance.rs` **351**、`paper_center.rs` **365** 改用 helper（平行旧路径不变）；`app_extended_edit4.rs` 注册/导出；新 host `centerline_angle.rs` **685**（8 项）；`tests/drawing/mod.rs` **777**；旧 `p3.rs`/`paper_center_mark_line.rs`/`paper_center_copy.rs` 非平行拒绝用例按新事实更新；i18n 仅更新 `draw.kind.centerline.hint` 值（键数 11127）；`AGENTS.md`；lane 验证文档。 |
| 主控修复 | 测试 sqrt2 近似字面量改 `std::f64::consts::SQRT_2` 表达式（clippy approx_constant）；`cargo fmt --all`；lane 文档追加主控验证节。 |
| 主控证据 | `scripts/capture-full.sh --no-build` + Weston headless，probe 点 Drawing → 局部视图；读回 `detailButton=true`、error=no error；产出 `r291-detail-panel.png`（1600×931，179652 bytes）。 |
| 本轮验证 | 本文件 + lane 验证文档；Rust 测试/clippy/fmt/前端测试/门禁全通过。 |

## 2. 本轮用户可见变化

- 工程图中心线（`CENTERLINE`）现在按官方手册支持选择两条 **非平行线**：自动求两无限直线交点并沿两线方向和的角平分线生成中心线，长度覆盖四端点在平分线上的投影，`EXTENSION`/`GAP` 同样生效；模型空间、纸面与视图副本路径一致。
- 两条平行/反平行/共线仍沿用旧中位线几何与错误；近共线（叉积 ≤1e-9）仍按平行处理；无唯一交点/退化/跨度耗尽明确拒绝零写入。官方中心线帮助提示同步更新（不新增 i18n 键）。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                                   PASS
cargo test -p cad-app --lib centerline --locked                                 PASS 29 passed
cargo test -p cad-app --lib extended_edit4 --locked                             PASS 38 passed
cargo test -p cad-app --lib --locked                                            PASS 5671 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                                        PASS 1662 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                                      PASS
(cd apps/desktop-ui && npm test)                                                PASS 6849 passed / 0 failed（含 tsc）
python3 scripts/check-i18n.py                                                   PASS 11127 keys, 2 catalogs
python3 scripts/check-file-size.py                                              PASS 7592 files, limit 1000
python3 scripts/check-file-naming.py                                            PASS
python3 scripts/check-command-docs.py                                           PASS 0 mismatches
python3 scripts/check-architecture.py                                           PASS 42 packages
# 真实宿主截图证据（项目工具，Weston headless 1600×1000，CPU adapter）
scripts/capture-full.sh --dwg docs/evidence/mechanical-ui-r96-2026-12-26/drawing-mechanical.ymodel \
  --out docs/evidence/mechanical-ui-r291-2026-12-29/r291-detail-panel.png --at 24 --timeout 900 --no-build
PASS  r291-detail-panel.png 1600×931 / 179652 bytes（detailButton=true、error=no error）
```

未运行：Rust 全 workspace 测试；web/wasm 构建；其它平台交叉编译；host 重建（沿用 r290 已嵌入 r289 dist 的二进制）；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、前端测试、门禁与项目截图基础设施采集的真实宿主截图（Weston headless + CPU adapter，WebView 真实 IPC/DOM 读回）；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。截图仅证明 Drawing 页签局部视图按钮打开 Detail 面板（经模型查看确认），不作逐像素/性能结论。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 297 → **298**：CENTERLINE 非平行角平分线）；`.ymodel` minor 保持 **101**；无 schema 变更；i18n 键数保持 11127（仅 hint 值更新）。

边界：平行判定网旧 `|u1×u2| <= 1e-9`（近共线仍走旧平行路径）；非平行角平分方向固定 `normalize(u1+u2)`，依赖每条 LINE 存储 start→end 方向（反转某条线取另一外角平分线，无 bis2 选项）；长度取四端点投影 `[min,max]` 不裁剪；交点取 A 线该参数 z（纸面 z=0/共享水平面）；EXTENSION/GAP 净延长 ext-gap、两端同移，span+2*net<=1e-9 拒绝；X/Y 2D 行列式求交，无唯一 2D 交点/非有限 `centerline.degenerate`；Z 方向/3D 竖直或非 XY 平面角不支持；`centerline.applied` 文案保持旧 midway 文本；i18n hint 值已更新（键数 11127）；`centerline_angle.rs` 115、`insert_similarity_tolerance.rs` 351、`paper_center.rs` 365、`centerline_angle.rs`（测试）685、`tests/drawing/mod.rs` 777；Detail 面板截图显示比例/ CX-CY-R /创建局部视图、矩形局部视图、多边形局部视图；未做 DOM 像素对比。
