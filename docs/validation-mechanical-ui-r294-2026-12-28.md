# 机械设计域 UI / 能力复刻第 294 轮验收（2026-12-28）

本轮 1 条后端 lane：`ansi32dash`（`SECTIONVIEW PATTERN ANSI32` 按内建 `.pat` 比例绘制双平行虚线族；ANSI31/ANSI37 旧几何不变；`HATCH_CAP` 仍计 40 条候选线）；主控另采集真实宿主 Drawing 页签注释面板（全部按钮）截图证据。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `e68e0e7af`（cherry-pick） | **ANSI32 虚线剖面线**（7 文件）：`app_drawing_section_hatch.rs` 282→**374**（dash/gap=step/step/2、全局 t 相位、负 t/裁剪、候选线 cap 语义）；`app_drawing_section.rs` 816→**821**（doc）；`section_patterns.rs` 603→**700**（仅 ANSI32 断言同步）；新 host `section_ansi32_dash.rs` **736**（7 项）；`tests/drawing/mod.rs` **779**；`AGENTS.md`。 |
| 主控修复 | `cargo fmt --all` 格式化 3 个文件（无行为改动）。 |
| 主控证据 | `scripts/capture-full.sh --no-build` + Weston headless，probe 点 Sheet1 布局页签→Drawing 页签；读回 `hasNote/hasBalloon/hasDatum/hasGeomTol/hasSurface/hasHole/hasWeld` 全 true、error=no error；产出 `r294-drawing-annotate.png`（1600×931，127729 bytes）。 |
| 本轮验证 | 本文件 + lane 验证文档；无 i18n/前端改动；Rust 测试/clippy/fmt/门禁全通过。 |

## 2. 本轮用户可见变化

- 剖面视图剖面线 `ANSI32` 不再画双平行实线，而是按内建 `.pat` 比例绘制双平行 **虚线族**：族间距 3×step、dash=step、gap=step/2，虚线相位按图形线参数全局对齐（含负参数与矩形边界裁剪）；默认/ANSI31 与 ANSI37 保持旧几何逐字不变；超 40 条候选线仍截断并报原诊断。
- 真实宿主截图确认 Drawing 页签注释面板已有图纸注释、零件序号、基准要素、几何公差、表面粗糙度、孔标注、焊接符号与工程图符号总入口按钮（r292/r293 的组合在真实宿主读回 true）。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                                   PASS
cargo test -p cad-app --lib section --locked                                    PASS 130 passed
cargo test -p cad-app --lib ansi32 --locked                                     PASS 11 passed
cargo test -p cad-app --lib --locked                                            PASS 5678 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                                        PASS 1662 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                                      PASS
python3 scripts/check-i18n.py                                                   PASS 11127 keys, 2 catalogs
python3 scripts/check-file-size.py                                              PASS 7595 files, limit 1000
python3 scripts/check-file-naming.py                                            PASS
python3 scripts/check-command-docs.py                                           PASS 0 mismatches
python3 scripts/check-architecture.py                                           PASS 42 packages
# 真实宿主截图证据（项目工具，Weston headless 1600×1000，CPU adapter）
scripts/capture-full.sh --dwg docs/evidence/mechanical-ui-r96-2026-12-26/drawing-mechanical.ymodel \
  --out docs/evidence/mechanical-ui-r294-2026-12-29/r294-drawing-annotate.png --at 24 --timeout 900 --no-build
PASS  r294-drawing-annotate.png 1600×931 / 127729 bytes（7 个按钮 readback true、error=no error）
```

未运行：前端 `npm test`/`npm run build`（本轮无前端/i18n 改动，沿用 r293 的 6853 / build OK 基线）；其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、门禁与项目截图基础设施采集的真实宿主截图（Weston headless + CPU adapter，WebView 真实 IPC/DOM 读回）；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。截图仅证明 Drawing 页签注释面板按钮存在与读回（经模型查看确认），不作逐像素/性能结论。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 300 → **301**：ANSI32 虚线剖面线）；`.ymodel` minor 保持 **101**；无 schema/i18n 变更（11127）。

边界：dash=step、gap=step/2（与 builtin `45,0,0,0,.375,.125,-.0625` 的 0.375/0.125/-0.0625 比例一致）；相位按 `t=p·direction` 全局对齐、`period=1.5*step`，负 t 用 floor 计算；首/末 dash 按矩形边界裁剪、无零长段；`HATCH_CAP=40` 计候选剖面线（拆出的虚线段不计数），outline 4 条不计；族1自身触 cap 时既有控制流不置 `truncated`（旧行为保持，未改），族2触 cap 时置 true 并报 `drawing.section_hatch_truncated`；极小 SCALE 下虚线段数不受 40 限制（单条候选线可产生大量虚线段，本轮未新增虚线段上限）；ANSI31/ANSI37 旧几何/段数/诊断全等；`app_drawing_section_hatch.rs` 374、`app_drawing_section.rs` 821、`section_patterns.rs` 700、`section_ansi32_dash.rs` 736、`tests/drawing/mod.rs` 779；Drawing 注释面板截图显示布局在 Drawing 页签；本轮无前端改动。
