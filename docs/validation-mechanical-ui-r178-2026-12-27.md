# 机械设计域 UI / 能力复刻第 178 轮验收（2026-12-27）

本轮 1 条 lane（`extrudecutsymmetric`，Rust 语法/payload/宿主 + 前端面板/语法/i18n：`EXTRUDECUT SYMMETRIC <total>` 两侧对称中面盲切；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `a788bea14` | **`EXTRUDECUT SYMMETRIC <total>` 两侧对称中面盲切**（lane `extrudecutsymmetric`，19 文件）：Rust 语法 `extrude_cut_grammar.rs` 新增 `parse_extrudecut_symmetric_argument`（`SYMMETRIC` 大小写不敏感；恰一正十进制有限 ≤1e6 token；失败 `extrudecut.depth_invalid` 文案含 symmetric total width；旧 depth 解析逐字保持）；`extrude_cut_argument.rs` 新增 `parse_extrudecut_argument`（`SYMMETRIC` → `CommandPayload::ExtrudeCutSymmetric(total)`）；payload `ExtrudeCutSymmetric(f64)`；host `extrude_cut_selected.rs`：`validate_extrude_cut_depth(total)?` + `symmetric_requested=true`、`symmetric = symmetric_requested || (blind_depth.is_none() && extrude_symmetric(session)?)`、`resolve_cut_scope(Some(total), true)` → `distance=total, direction_z=+1, centered=true`、居中时曲线下移 total/2 再 +Z 拉伸 total、布尔减、历史 `recorded_value=Some(total)` + `record_symmetric(..., Some(total), true)`；诊断对称盲切 `EXTRUDECUT: extruded the selected {} profile symmetrically (total width {total}, {total/2} each side of the profile plane) and subtracted it in place`；错误载荷文案扩展（码 `extrudecut.payload` 不变）；无 schema/minor/命令 ID/插件/依赖/新诊断码；前端：`argument-extrudecut-grammar.ts` 接受 `SYMMETRIC <total>`；`ExtrudeCutMode = 'through'|'blind'|'symmetric'`；`extrude-cut.ts` 生成 `EXTRUDECUT SYMMETRIC <token>`（空/非法/越界 null）；`ExtrudeCutPanel.tsx` 三模式；i18n 新 1 键 `extrudecut.mode.symmetric`（两侧对称/Symmetric (mid-plane)），`extrudecut.hint`/`extrudecut.invalid` 更新覆盖对称，总数 11013→**11014**；`pending-copy.test.ts` TOTAL_KEYS 11014；`ARGUMENT_COMMANDS` 条目仍 246；测试：fake `crates/cad-app/tests/extrude_cut_symmetric.rs` 630 行 6 项 + 真实内核 `crates/cad-cli-tools/tests/solid_extrude_cut_symmetric.rs` 730 行 6 项（80×60 `EXTRUDE` 40 + 圆 r=15 在 z=10：`SYMMETRIC 30` 跨 z=−5..25 开底 → 体积 192000−5625π≈174336.9、质心公式、bbox/MASSPROP/历史 `Some(30)`/symmetric true/undo/reopen；对照 `EXTRUDECUT 30` 跨 z=10..40 → 192000−6750π≈170792.3；`SYMMETRIC 50` 中面 z=20 贯通 → 192000−9000π≈163725.7；`FEATUREEDIT` 对称行 30→20 → 192000−4500π≈177862.8；snapshot 重开；非法 0/−1/NaN/+∞/1000000.1 零写入）+ 前端测试同步（语法接受/拒绝/大写归一化/面板三模式/键文案）。 |
| `e21b438b6` | 主控修复：初版真实内核夹具用 z=20 中面圆 `SYMMETRIC 30`（圆柱完全封闭于盒内）→ 真实内核返回 `solid.lift_unsupported: a record with a void region (a cavity) is not mapped in P1`（既有 seam 仅单壳、不映射封闭内腔）；改夹具为 **z=10 剖面**（对称 30 跨 z=−5..25 在盒内 z=0..25 **开底**、非封闭内腔），相应更新闭式体积/质心（对称 30 = 192000−5625π、质心公式；对照 blind 30 z=10 向 +Z 跨 z=10..40 = 192000−6750π、质心 z<20）；FEATUREEDIT 改总宽 20（跨 z=−10..10 开底 = 192000−4500π）；`SYMMETRIC 50` 贯通测试保留 z=20 剖面；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r178-extrudecutsymmetric.md`；本轮无布局/命令 ID 变化，未新增截图探针；`npm test`/`npm run build` 通过。 |

## 2. 本轮用户可见变化

- 拉伸切除新增“两侧对称”方式：命令行 `EXTRUDECUT SYMMETRIC <总宽度>`（或面板“两侧对称”模式 + 深度输入），
  以草图平面为中心向两侧各切总宽的一半（总宽须 >0 且 ≤1,000,000）；历史记录 `symmetric=true` 与总宽值，
  特征编辑可改总宽并居中重切；保存重开保持；非法总宽在命令校验阶段拒绝（`extrudecut.depth_invalid`，零写入）。
  裸 `EXTRUDECUT`（全部贯通）与 `EXTRUDECUT <深度>`（单侧盲切）行为不变；对称形式不受工具栏
  “对称”开关影响。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core -p cad-cli-tools --all-targets --locked PASS
cargo test -p cad-ui-core --lib extrudecut --locked              PASS 1 passed
cargo test -p cad-app --lib extrude --locked                     PASS 57 passed
cargo test -p cad-app --test extrude_cut_symmetric --test extrude_cut_depth --test extrude_cut_rebuild --locked PASS 8 + 7 + 6 passed
cargo test -p cad-cli-tools --test solid_extrude_cut_symmetric --test solid_extrude_cut_blind --test solid_blind_cut_rebuild --test solid_feature_edit_cut --locked PASS 6 + 7 + 5 + 5 passed（修复后）
cargo test -p cad-app --lib --locked                              PASS 5129 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1573 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6587 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS（vite 构建成功）
python3 scripts/check-i18n.py                                     PASS 11014 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7399 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：`cargo build -p app-linux`/宿主探针截图（前端已构建，但未重建宿主、未做真实界面探针，UI 像素/面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、Rust 10-crate clippy/fmt、库测试、fake/真实内核测试与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 187 → **188**）；`.ymodel` minor 保持 **97**。

边界：真实内核 fixture 避开**封闭内腔**（solidcore seam 仅单壳、`solid.lift_unsupported: a record with a void region (a cavity) is not mapped in P1`）；z=10 剖面 `SYMMETRIC 30` 在盒内 z=0..25 开底（非内腔），z=20 中面封闭的 `SYMMETRIC 30` 不在此列（既有内核边界，非本轮引入）；对称总宽上限 1e6 与盲切/`MAX_EXTRUDE_DISTANCE` 一致；对称 payload 不读取 `ExtrudeSymmetric` 工具开关（裸 through-all 仍受其影响）；对称盲切诊断文案与 through-all 不同（旧断言未放宽）；`FEATUREEDIT` 对称行按总宽居中重放；真实内核测试为同进程 `install_snapshot`；`EXTRUDECUT SYMMETRIC` 仅支持 XY 平行剖面（依托既有 profile 限制）；`command_payload.rs` 999 行、`command_id/extended.rs` 1000 行（接近上限）；前端面板仅源扫描/helper 测试无 DOM 渲染验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
