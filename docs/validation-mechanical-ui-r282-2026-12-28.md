# 机械设计域 UI / 能力复刻第 282 轮验收（2026-12-28）

本轮 1 条维护 lane（`splitlimits`：`mate_tangent.rs` 与 `max_entry_bytes.rs` 纯重构拆分到 ≤800 行）+ 主控真实宿主 Hole 面板截图证据。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `1e48d8432` | **近 1000 行拆分**（8 文件）：`mate_tangent.rs` 1000→**477** + 新 `mate_tangent_tests.rs` **523**（15 tests 迁移，断言不变）；`assembly.rs` **51**；`max_entry_bytes.rs` 998→**230** + 新 `max_entry_bytes_gate.rs` **674** + `max_entry_bytes_table.rs` **109**（parse/open/gate/TABLE_ENTRIES 重导出不变）；`read.rs` **276**；`docs/validation-mechanical-ui-r282-splitlimits.md`。 |
| 主控修复 | `cargo fmt --all` 格式化 `mate_tangent_tests.rs`；lane 验证文档追加主控验证节。 |
| 主控证据 | `scripts/capture-full.sh --no-build` + Weston headless 打开 `drawing-mechanical.ymodel`，probe 点特征页签“孔”，读回 `holeButton=true`、`threadSelect=true`、5 个 optgroup（公制 26/英制 23/BSPP 9/BSPT 9/NPT 9）、77 option、error=no error；产出 `r282-hole-panel.png`（1600×931，222461 bytes）。 |
| 本轮验证 | 本文件 + lane 验证文档；无前端/i18n 改动；Rust 测试/clippy/fmt/门禁全通过。 |

## 2. 本轮用户可见变化

- 无功能变更（纯代码整理：释放 `mate_tangent.rs` 1000 行与 `max_entry_bytes.rs` 998 行两个临界文件空间，后续可继续扩展相切配合/归档门禁）。
- 真实宿主截图确认：特征页签“孔”按钮打开 **Hole 面板**；线程标准下拉有 5 个分组（公制 26 / 英制 23 / BSPP 9 / BSPT 9 / NPT 9，共 76 标准 + 自定义=77 项），与代码 `THREAD_STANDARDS`/`THREAD_GROUPS` 一致（DOM 读回；截图区显示面板提示，下拉在滚动区下方）。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-store-zip --all-targets --locked     PASS
cargo test -p cad-app --lib tangent --locked                      PASS 77 passed / 1 ignored
cargo test -p cad-store-zip --locked                              PASS（全部 integration/lib tests 通过）
cargo test -p cad-app --lib --locked                              PASS 5611 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1657 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11123 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7568 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
# 真实宿主截图证据（项目工具，Weston headless 1600×1000，CPU adapter）
scripts/capture-full.sh --dwg docs/evidence/mechanical-ui-r96-2026-12-26/drawing-mechanical.ymodel \
  --out docs/evidence/mechanical-ui-r282-2026-12-29/r282-hole-panel.png --at 22 --timeout 900 --no-build
PASS  r282-hole-panel.png 1600×931 / 222461 bytes（日志 holeButton=true、threadSelect=true、5 optgroups 26/23/9/9/9、77 options、error=no error）
```

未运行：前端 `npm test`/`npm run build`（本轮无前端/i18n 改动，沿用 r281 的 6834 / build OK 基线）；其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、门禁与项目截图基础设施采集的真实宿主截图（Weston headless + CPU adapter，WebView 真实 IPC/DOM 读回）；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。截图仅证明 Hole 面板打开/提示可见及线程下拉 DOM 的 5 组 77 选项（经模型查看确认面板），不作逐像素/性能结论。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数保持 **289**）；`.ymodel` minor 保持 **99**；无 schema/i18n 变更（11123）。

边界：`mate_tangent.rs` 1000→477（测试迁入 `mate_tangent_tests.rs` 523，测试名/断言不变，模块路径变为 `assembly::mate_tangent_tests::*`，`sub` 可见性 `pub(super)`）；`max_entry_bytes.rs` 998→230 + gate 674 + table 109（`read.rs` re-export 路径不变，门禁/错误码/1 GiB 语义不变）；`assembly.rs` 51、`read.rs` 276；Hole 面板截图仅显示面板提示（滚动区在上方溢出），螺纹下拉 5 组/77 项由 probe 读回确认；未做 DOM 像素对比；本轮无功能变更。
