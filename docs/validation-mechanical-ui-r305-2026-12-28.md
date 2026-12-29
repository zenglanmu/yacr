# 机械设计域 UI / 能力复刻第 305 轮验收（2026-12-28）

本轮 1 条后端 bugfix lane：`sectioncapfix`（修正 `SECTIONVIEW` ANSI32/ANSI37 第一族触 40 条候选线 cap 时 `truncated` 仍为 false 的边角；现在族1触 cap 置 truncated=true 并停止追加族2；旧 under-cap 几何/诊断/ANSI31 不变）；主控另采集真实宿主 Symbols 成组序号面板（r304 UI）截图证据。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `2833047a8`（cherry-pick） | **剖面线族1 cap 修复**（5 文件）：`app_drawing_section_hatch.rs` 370→**382**（族1/族2 cap 控制流）；新 host `section_cap_family1.rs` **511**（6 项）；`tests/drawing/mod.rs` **820**；`AGENTS.md`。 |
| 主控修复 | `let mut truncated = false` → `let truncated;`（clippy unused_assignments）；测试闭包未使用 `x1/x2` 加下划线；`cargo fmt --all`。 |
| 主控证据 | `scripts/capture-full.sh --no-build` + Weston headless，probe 点 Sheet1 布局页签→工程图页签→成组序号按钮；读回 `stackButton=true`、7 个 `data-symbol-tool` 节仅 balloon_stack 显示、error=no error；产出 `r305-balloon-stack-panel.png`（1600×931，171354 bytes）。 |
| 本轮验证 | 本文件 + lane 验证文档；Rust 定向/全量、10-crate clippy、fmt、门禁全部通过；无前端/i18n 改动；无截图前已由主控补截图。 |

## 2. 本轮用户可见变化

- 剖面视图双族剖面线（ANSI32/ANSI37）在第一族就用满 40 条候选线上限时，现在会正确给出 `drawing.section_hatch_truncated` 诊断并停止追加第二族（此前会静默不报截断）；未触上限的旧图案几何/诊断与 ANSI31 逐字不变。
- 真实宿主截图确认 `BALLOONSTACK` 的 Symbols 面板图形入口已可用：Drawing 页签“成组序号”按钮打开 Symbols 面板成组序号区，显示 X/Y（35/200）、序号（1 2 3）、堆叠方向（向上）、间距（2）、形状（圆形）、气泡大小、引线目标字段。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                                   PASS
cargo test -p cad-app --lib section --locked                                    PASS 136 passed
cargo test -p cad-app --lib ansi32 --locked                                     PASS 12 passed
cargo test -p cad-app --lib section_cap_family1 --locked                        PASS 6 passed
cargo test -p cad-app --lib --locked                                            PASS 5764 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                                        PASS 1674 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                                      PASS
python3 scripts/check-i18n.py                                                   PASS 11138 keys, 2 catalogs
python3 scripts/check-file-size.py                                              PASS 7617 files, limit 1000
python3 scripts/check-file-naming.py                                            PASS
python3 scripts/check-command-docs.py                                           PASS 0 mismatches
python3 scripts/check-architecture.py                                           PASS 42 packages
# 真实宿主截图证据（项目工具，Weston headless 1600×1000，CPU adapter）
scripts/capture-full.sh --dwg docs/evidence/mechanical-ui-r96-2026-12-26/drawing-mechanical.ymodel \
  --out docs/evidence/mechanical-ui-r305-2026-12-29/r305-balloon-stack-panel.png --at 24 --timeout 900 --no-build
PASS  r305-balloon-stack-panel.png 1600×931 / 171354 bytes（stackButton=true、7 sections、error=no error）
```

未运行：前端 `npm test`/`npm run build`（本轮无前端/i18n 改动，沿用 r304 的 6868 / build OK 基线）；其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、门禁与项目截图基础设施采集的真实宿主截图（Weston headless + CPU adapter，WebView 真实 IPC/DOM 读回）；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。截图仅证明 Symbols 成组序号工具区打开/字段/读回（经模型查看确认），不作逐像素/性能结论。本轮无新增命令名（新命令 ID 计数保持 **37/100**；能力计数 311 → **312**：剖面线族1 cap 截断诊断修复）；`.ymodel` minor 保持 **101**；无 schema/i18n 变更（11138）。

边界：`ANSI32`/`ANSI37` 族1 触 cap → truncated=true 且不追加族2；族1 未触 cap 时由族2 返回值决定 truncated；`ANSI31` 单族/`HATCH_CAP=40` 候选线计数/虚线相位/几何顺序/轮廓 4 条不计/诊断文案不变；旧测试 0 处断言修改；`app_drawing_section_hatch.rs` 382、`section_cap_family1.rs` 511、`tests/drawing/mod.rs` 820；Symbols 成组序号面板截图显示 X/Y=35/200、序号 `1 2 3`、堆叠方向向上、间距2、形状圆形、气泡大小、引线目标字段；本轮无前端/i18n 改动。
