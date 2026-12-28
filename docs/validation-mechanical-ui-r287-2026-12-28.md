# 机械设计域 UI / 能力复刻第 287 轮验收（2026-12-28）

本轮 1 条前后端 lane：`sectionpattern`（`SECTIONVIEW` 新增可选 `PATTERN ANSI31|ANSI32|ANSI37` 剖面线图案，Section 面板下拉与命令行/谓词同步；默认 ANSI31 旧几何/诊断逐字不变）；主控合并、编译/测试/旧测试同步/clippy/fmt/前端/门禁验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `9044545db` | **SECTIONVIEW PATTERN**（52 文件）：新 `app_drawing_section_hatch.rs` **282**；`app_drawing_section.rs` 926→**836**（SectionPattern/SectionViewInput.pattern/默认旧路径逐字）；`drawtitle_argument.rs` 800→**823**（PATTERN 解析任意顺序/错误码）；`command_payload_types.rs` **645**（doc）；`lib.rs` 导出；前端 `section.ts` **62**（第 8 参 pattern）、`SectionPanel.tsx` **129**（图案下拉）、`argument-bom-grammar.ts` **654**；i18n +4 → **11127**；host `section_patterns.rs` **601**（7 项）、ui-core `section_pattern_arguments.rs` **201**（5 项）、前端 `mechanical-section-pattern.test.ts` **165**（4 项）；旧 `SectionViewInput` 字面量补 `pattern: None`（15+ 文件）、面板 helper 7→8 参、14 个 i18n 计数测试 11123→11127、`argument-bom.test.ts` accepted/refused/canonical 同步；`AGENTS.md`；lane 验证文档。 |
| 主控修复 | `cargo fmt --all` 格式化 2 个测试文件；lane 文档追加主控验证节。 |
| 本轮验证 | 本文件；本轮无截图（剖面线几何为 Rust 单元/集成测试 + 前端源码级验证）。 |

## 2. 本轮用户可见变化

- 剖面视图（`SECTIONVIEW`）新增 **剖面线图案** 选项：`PATTERN ANSI31`（历史单族 45° 线，默认）、`ANSI32`（钢的同向双平行错位族）、`ANSI37`（45°/135° 交叉双族）；Section 面板新增“剖面线图案”下拉（默认/ANSI31/ANSI32/ANSI37）；该选项与角度/间距缩放/视图比例可任意顺序组合，两种新图案共用 40 条剖面线上限并在超出时给出既有截断诊断。
- 默认（不写 PATTERN 或写 ANSI31）的剖面几何、诊断、实体顺序与旧版本逐字一致。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked                    PASS
cargo test -p cad-app --lib section --locked                                    PASS 121 passed
cargo test -p cad-ui-core --lib section --locked                                PASS 14 passed
cargo test -p cad-app --lib --locked                                            PASS 5647 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                                        PASS 1662 passed / 0 failed / 1 ignored
cargo test -p cad-host --lib mechanical --locked                                PASS 17 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                                      PASS
(cd apps/desktop-ui && npm test)                                                PASS 6844 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                                           PASS（含插件 bundle）
python3 scripts/check-i18n.py                                                   PASS 11127 keys, 2 catalogs
python3 scripts/check-file-size.py                                              PASS 7585 files, limit 1000
python3 scripts/check-file-naming.py                                            PASS
python3 scripts/check-command-docs.py                                           PASS 0 mismatches
python3 scripts/check-architecture.py                                           PASS 42 packages
```

未运行：其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；host 重建/截图；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、前端测试/构建、门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 293 → **294**：SECTIONVIEW 剖面线图案）；`.ymodel` minor 保持 **101**；无 schema/归档字段变更；i18n 11123 → **11127**。

边界：`SectionPattern { Ansi31, Ansi32, Ansi37 }`，`SectionViewInput.pattern: Option<SectionPattern>`（无 serde，wire 走文本解析）；省略/None 与 ANSI31 几何/诊断/顺序逐字一致；ANSI32 为本地确定性 steel 定义（同向连续双平行族，两族法向间距 `3*step`、族2 偏移 `sqrt(2)*step`，`step=spacing/sqrt(2)*scale`，`spacing=max(dx,dy)/8`；不含 acad.pat 的 dash/dot 打断）；ANSI37 为交叉双族（族1 原角度单族、族2 `normalized_hatch_angle(angle+90°)`，默认 45°→135°）；两新图案共用 `HATCH_CAP=40`（4 轮廓不计），先族1后族2，超出截断并追加既有 `drawing.section_hatch_truncated`（判定/文案不变）；未知图案值 `drawing.section_pattern: SECTIONVIEW PATTERN must be ANSI31, ANSI32 or ANSI37; got <token>`；缺值/重复/多余 token 旧 `drawing.section_argument` 前缀+旧文案；轮廓/标签/CUTMARK/viewport 限制/图层/draw_order/revision/undo/`drawing.section_created` 文案不变；Section 面板新增 4 个 i18n 键（pattern/pattern_ansi31/ansi32/ansi37；默认选项复用 justify_default；键数 11127）；前端 helper 第 8 可选参数 pattern（空省略、大小写不敏感 canonical、非法 null、旧 5–7 参输出逐字不变）；`app_drawing_section.rs` 836、`app_drawing_section_hatch.rs` 282、`drawtitle_argument.rs` 823、`command_payload_types.rs` 645、`section.ts` 62、`SectionPanel.tsx` 129、`argument-bom-grammar.ts` 654、`section_patterns.rs` 601、`section_pattern_arguments.rs` 201、`mechanical-section-pattern.test.ts` 165；本轮无截图。
