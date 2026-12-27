# 机械设计域 UI / 能力复刻第 228 轮验收（2026-12-28）

本轮 1 条 lane（`shellopening`，Rust：持久化 `SHELLBOX` 非默认开口面到特征历史行，重建链按记录开口重建；`.ymodel` minor 97→98；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `2d5f7baf6`） | **Shell 开口持久化 + minor 98**：`FeatureHistoryRow.opening: Option<String>`（6 标签，默认 None）；`record_shell`；`SHELLBOX` 记录非默认开口；`to_json`/`from_json`/`live_rows` 支持可选 `"opening"`（仅 Shell Some 写；非法/非字符串/非 shell 拒绝 `feature_history.opening`）；`rebuild_shell_brep(..., opening)`；`feature_rebuild` Shell 分支按 row.opening 重建（None→+Z，无效标签 `feature.rebuild_shell_opening` 零写入）；FEATUREEDIT/抑制/删除/重排/回滚均保留 opening；`FORMAT_MINOR_FEATURE_HISTORY_SHELL_OPENING=98`、`has_feature_history_shell_opening`、`document_minor` tier、`FORMAT_MINOR` 97→98、读门 `feature_history_opening_gate.rs`（低版本带 opening 拒绝 `unsupported_minor`）；38 处 FeatureHistoryRow 字面量补 `opening: None`；12 个 minor pin 测试与 `archive_two_writes...` 97→98；`AGENTS.md`/`docs/ymodel` 参考行更新；新测试：feature_history 单元 5、roundtrip、`shell_opening_history.rs` 546 行 8 项（fake modeler）、`solid_shell_opening.rs` 436 行 5 项（真实 solidcore，+X 体积 8192/11568/14496 vs +Z 7152/10128/12736）、`feature_history_shell_opening_minor.rs` 193 行 5 项；无新命令 ID/i18n/前端/插件/依赖。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r228-shellopening.md`；本轮无前端/布局变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 对带 `SHELLBOX` 的实体零件：给侧/底/顶面开口（选中面）后，之后**编辑壳壁厚、抑制/解除抑制、删除/重排
  特征、回滚/恢复**都会按原来的开口面重建（此前一律变回顶面 +Z 开口）；只有默认顶面 +Z 开口或旧文档
  仍按 +Z。保存到 `.ymodel` 会记住开口（仅存在非默认开口时文档格式 minor 升到 98，旧版本打开此类文档会
  显式拒绝 `unsupported_minor` 而不是悄悄按默认开口重建）；默认开口文档 minor 不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-db -p cad-store-zip --all-targets --locked   PASS
cargo test -p cad-app --lib feature_history --locked                       PASS 6 passed
cargo test -p cad-app --lib shell --locked                                 PASS 25 passed
cargo test -p cad-app --lib feature --locked                               PASS 48 passed
cargo test -p cad-app --test feature_history_roundtrip --locked            PASS 5 passed
cargo test -p cad-store-zip --test feature_history_shell_opening_minor --locked PASS 5 passed
cargo test -p cad-store-zip --test extrude_symmetric_minor --locked        PASS 5 passed
cargo test -p cad-store-zip --test feature_history_minor --locked          PASS 2 passed
cargo test -p cad-store-zip --locked                                       PASS 全部测试（含 12 个 pin 的 98）
cargo test -p cad-cli-tools --test solid_shell_opening --locked            PASS 5 passed
cargo test -p cad-cli-tools --test solid_feature_edit_shell --locked       PASS 7 passed
cargo test -p cad-cli-tools --test solid_feature_suppress_geometry --locked PASS 7 passed
cargo test -p cad-cli-tools --locked                                       PASS 全部测试
cargo test -p cad-app --lib --locked                                       PASS 5347 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                                   PASS 1608 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                                    PASS 403 passed
cargo test -p cad-db --lib --locked                                        PASS 608 passed
cargo test -p cad-constraint --lib --locked                                PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked                        PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1                  PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                                 PASS
python3 scripts/check-i18n.py                                              PASS 11083 keys, 2 catalogs
python3 scripts/check-file-size.py                                         PASS 7475 files, limit 1000
python3 scripts/check-file-naming.py                                       PASS
python3 scripts/check-command-docs.py                                      PASS 0 mismatches
python3 scripts/check-architecture.py                                      PASS 42 packages
python3 scripts/check-fixture-manifest.py                                  PASS 50 fixtures
```

未运行：`npm test`/`npm run build`（本轮无前端改动，沿用上一轮 6752 通过基线）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成/真实内核测试（cad-cli-tools 用真实 solidcore）、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 233 → **234**）；**`.ymodel` minor 97 → 98**（仅存在非默认 shell 开口的文档写 98；默认 +Z/旧档不抬高）。

边界：`opening` 只记录非默认开口（`+Z` 省略）；旧文档/无 opening 行重建仍按默认 `+Z`（无法知道历史开口）；`from_json` 只接受六个精确大写标签；`feature_history.opening` / `feature.rebuild_shell_opening` 为新增错误文案（复用 InvalidInput，无新诊断码）；`FEATUREEDIT` 只回写 value、suppress 只改 suppressed，opening 随行保留；`cargo test -p cad-store-zip --locked` 全套通过（12 个 minor pin 97→98 已同步）；`archive_two_writes_of_one_snapshot_are_byte_identical` pin 97→98；`feature_history.rs` 687 行、`feature_rebuild.rs` 377 行、`max_entry_bytes.rs` 986 行、`format_minor_plain.rs` 913 行、`minor.rs` 413 行、`feature_history_opening_gate.rs` 33 行、`shell_opening_history.rs` 546 行、`solid_shell_opening.rs` 436 行、`feature_history_shell_opening_minor.rs` 193 行；`app_drawing_detail.rs` 998 行、`argument-commands.ts` 999 行未动；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
