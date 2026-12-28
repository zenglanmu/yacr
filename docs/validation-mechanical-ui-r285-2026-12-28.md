# 机械设计域 UI / 能力复刻第 285 轮验收（2026-12-28）

本轮 1 条后端 lane：`loftrebuild`（LOFT 基体进入应用特征历史重建链：记录 open/closed、`loft_closed` 行键与 `.ymodel` minor 100 gate、抑制/删除/重排/回滚/下游 cut/shell 重放、FEATUREEDIT 对 Loft 明确拒绝）；主控合并、编译/测试/旧测试同步/clippy/fmt/门禁验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `c0af1cf4c` | **LOFT 历史重建**（48 文件）：新 `app_loft_geom.rs` **373**（共享几何）；`app_loft.rs` 889→**664**（命令共用几何 + record_loft）；`feature_history.rs` **866**（loft_closed/record_loft/to_json/from_json/4 单测）；`feature_rebuild.rs` 428→**509**（Loft base 重建/缺 flag 拒绝/旧 Extrude/Revolve 回归）；`body_display_bounds.rs` FEATUREEDIT Loft 拒绝；delete/reorder/rollback/suppress base 识别同步；`cad-domain` `FORMAT_MINOR=100`；store-zip minor 100 gate + `feature_history_loft_closed_gate.rs` + `has_feature_history_loft_closed()` + `minor.rs` 文档/测试；新 host `feature_loft_rebuild.rs` **738**（9 项）、store-zip `loft_history_minor.rs` **194**（5 项）、feature_history roundtrip/单元；旧测试根本 pin 99→100 与 Loft base 拒绝用例改 Sweep；`AGENTS.md`；lane 验证文档。 |
| 主控验证 | 定向与全量测试、clippy 10 crate、fmt、门禁全部通过；lane 文档追加主控验证节。 |
| 本轮验证 | 本文件；本轮无截图（历史重建为 Rust 单元/集成 + 归档 minor gate 验证）。 |

## 2. 本轮用户可见变化

- 特征历史现在能重建 **LOFT（放样）基体**：开式/闭式放样状态随历史行记录，`FEATURESUPPRESS`/`FEATUREUNSUPPRESS`、
  `FEATUREDELETE`、`FEATUREREORDER`、`ROLLBACK`/`ROLLFORWARD` 会按原闭合轮廓输入顺序与 open/closed 状态重放放样，
  并继续重放下游 cut/shell；`FEATUREEDIT` 对 Loft 行明确提示无距离/角度可编辑（零写入）。
- 含 Loft 行的新文档写 `.ymodel` minor **100**；旧档缺 `loft_closed` 仍可打开，但重建按
  `feature.loft_closed_missing` 明确拒绝（不猜默认几何）。`SWEEP` 基体仍不支持重建。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-store-zip -p cad-db --all-targets --locked        PASS
cargo test -p cad-app --lib feature --locked                                    PASS 61 passed
cargo test -p cad-app --lib loft --locked                                       PASS 31 passed
cargo test -p cad-app --lib tangent --locked                                    PASS 77 passed / 1 ignored
cargo test -p cad-app --lib revolve --locked                                    PASS 21 passed
cargo test -p cad-store-zip --locked                                            PASS（全部 lib/integration tests 通过）
cargo test -p cad-app --lib --locked                                            PASS 5624 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                                        PASS 1657 passed / 0 failed / 1 ignored
cargo test -p cad-host --lib mechanical --locked                                PASS 17 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                                      PASS
python3 scripts/check-i18n.py                                                   PASS 11123 keys, 2 catalogs
python3 scripts/check-file-size.py                                              PASS 7576 files, limit 1000
python3 scripts/check-file-naming.py                                            PASS
python3 scripts/check-command-docs.py                                           PASS 0 mismatches
python3 scripts/check-architecture.py                                           PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`（本轮无前端/i18n 改动，沿用 r284 的 6840 / build OK 基线）；其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；host 重建/截图；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 291 → **292**：LOFT 特征历史基体重建）；`.ymodel` minor **99 → 100**；无 schema 其它变更/i18n 变更（11123）。

边界：LOFT 历史只支持整实体顶部轮廓输入（命令路径在选择/记录前按 `loft.not_addressable` 拒绝块成员/子元素；输入去重排除 target，构造实体跳过）；open 放样 >=2 截面、closed 放样 >=3 截面；命令与历史共用 `loft_geometry`，几何一致；`loft_closed: Option<bool>`：新 Loft 行写 bool（open 也写 false，写 minor 100）；旧 Loft 行缺键→None，可打开但重建 `feature.loft_closed_missing`（零写入，不猜默认）；`FEATUREEDIT` Loft 行 `feature.edit_unsupported: loft has no editable distance or angle` 零写入；Sweep 基体仍拒绝（display-only/无基体规则）；Loft base 不需 modeler，下游 cut/shell 仍需 `solid-modeler`；下游 Shell 仍要求重建后单轴对齐六面盒（等截面开放 Loft 可用，其它 Loft 下游 shell 按 `shell.requires_axis_aligned_box` 拒绝）；`.ymodel` 新 Loft（closed/open）minor 100；minor<100 携带 `loft_closed` 键读门 `unsupported_minor`（消息含 `loft_closed`/`100`/`open or closed`）；`FORMAT_MINOR=100`，`FORMAT_MINOR_FEATURE_HISTORY_LOFT_CLOSED=100`，`DRAWING_VIEW_ROTATIONS=99`；`app_loft_geom.rs` 373、`app_loft.rs` 664、`feature_history.rs` 866、`feature_rebuild.rs` 509、`feature_loft_rebuild.rs` 738、`loft_history_minor.rs` 194；本轮无截图。
