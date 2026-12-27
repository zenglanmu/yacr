# 机械设计域 UI / 能力复刻第 198 轮验收（2026-12-27）

本轮 1 条 lane（`sectionhatchcap`，Rust 图纸：`SECTIONVIEW` 剖面线达到 40 条上限时发出 `drawing.section_hatch_truncated` 诊断，不再静默截断；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `6b8bceff3`） | **剖面线截断诊断**（lane `sectionhatchcap`，6 文件）：`app_drawing_section.rs`（797 行）：`section_geometry` 返回 `SectionGeometry { entities, truncated }`，两循环改 `loop`（先查 cap：命中则 `truncated = c <= y1 - x0` 或 `offset <= offset_high` 并 break；越界自然退出 `truncated=false`）；与旧 `while` 完全同序（cap 在候选处理前检查，丢弃第 41 条起候选；push/clip/步长/坐标未改）；`section_view`：截断时追加第二条诊断 `object: None, code: "drawing.section_hatch_truncated", message: "SECTIONVIEW: the hatch was capped at 40 lines (angle {hatch_angle} deg, scale {hatch_scale}); increase SCALE to draw fewer, longer-spaced lines"`（顺序 `section_created` 第一）；命令成功写入非错误；未截断时 diagnostics 恰 1 条 `section_created` 文案模板逐字不变、几何/layer/viewport/CUTMARK/label/undo/objects 不变（截断时 `section_created` 行数字段随实际写入变为 45，模板文字不变）；无 schema/minor/命令 ID/i18n/前端/插件/依赖；**新增 1 个诊断码**；新 `section_hatch_cap.rs` 413 行 3 项（未截断三组 len()==1/无截断码/剖面线 11/5/19/默认整条文案逐字；`ANGLE 0 SCALE 0.1` 截断 len()==2/[0] section_created/[1] section_hatch_truncated/object None/截断文案含 capped at 40/angle 0 deg, scale 0.1/increase SCALE/section_created 整条文案（45 行 section、7 行 cutmark）/SECTION 层 44 LINE（4+40）/40 条水平线步长 `12.5/sqrt(2)*0.1`/首条 y=0/端点落矩形内/第 41 候选证明截断；截断视图 vs 默认：轮廓前 4 条相同、SECTION 层 order 从 6000 连续、标签/CUTMARK/两 viewport 相同、一步 Undo 移除 viewport 与 SECTION_/CUTMARK_ 层、revision 为切割前 +2）；旧 `section_hatch_scale.rs::a_tiny_scale_truncates_the_hatch_at_the_cap` 补 `len()==2` 与 `[1].code=="drawing.section_hatch_truncated"`（旧断言未放宽；其它 section 测试不触上限）；`AGENTS.md` SECTIONVIEW 句补 40 条上限与截断诊断。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r198-sectionhatchcap.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 剖面视图（`SECTIONVIEW`）在剖面线过密（超过 40 条上限）时不再静默少画：仍画前 40 条剖面线，
  但在状态/诊断区追加一条明确提示（`drawing.section_hatch_truncated`），告知上限 40 条、当前剖面线
  角度和缩放，并建议增大 `SCALE` 以画更少、更疏的线；正常间距的剖面视图行为与提示完全不变。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                      PASS
cargo test -p cad-app --lib section_hatch_cap --locked            PASS 3 passed
cargo test -p cad-app --lib section --locked                      PASS 99 passed
cargo test -p cad-app --test drawing_section_view --locked         PASS 4 passed
cargo test -p cad-app --lib --locked                              PASS 5237 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1579 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11036 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7422 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化；新诊断未接前端显示）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 205 → **206**）；`.ymodel` minor 保持 **97**。

边界：`truncated` 按“下一候选 c/offset 仍在矩形内（`<=` 上限）”判定，未重跑 clip——退化极细角理论上可能误报截断（保守诊断，文档写明）；默认 45°/scale 1 历史分支候选数 ≤约 17，无法构造截断测试（分支内判定为防御性）；截断时 `section_created` 行数字段随实际写入变为 45（模板文字未变）；新诊断未接前端展示（仅诊断数组/状态 wire 既有通道）；新测试整条文案断言依赖夹具下 `SECTION_<id>`/`CUTMARK_<id>` id 分配与 MAKEDRAWING 布局；`app_drawing_section.rs` 797 行；空腔/阶梯/局部剖/关联更新仍未实现；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
