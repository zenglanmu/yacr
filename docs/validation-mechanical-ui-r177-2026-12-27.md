# 机械设计域 UI / 能力复刻第 177 轮验收（2026-12-27）

本轮 1 条 lane（`featureeditcutrealkernel`，Rust：`FEATUREEDIT` 切除行值 ≤1e6 上界校验修复 + 真实内核编辑盲切行深度的端到端测试；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `2e465214b` | **`FEATUREEDIT` 切除行上界校验 + 真实内核 cut 行编辑**（lane `featureeditcutrealkernel`，8 文件）：`app_extrude/body_display_bounds.rs` 新增 `validate_cut_edit_value`（`BooleanSubtract`：有限、>0、≤ `MAX_EXTRUDE_DISTANCE`=1e6；错误码 `feature.edit_value`，文案 `the cut depth or symmetric width must be finite, positive and at most 1000000, got {value}`；校验在读取 drawing/内核调用/事务/写入之前；`Shell` 原校验不变）；`feature_rebuild.rs` `cut_brep` 对任意 `requested = Some(value)` 调 `validate_extrude_cut_depth`（`extrudecut.depth_invalid`），对称宽度同样有界；`extrude_cut_scope.rs`/`extrude_cut_selected.rs`/`feature_edit.rs` 注释/文案同步；旧 fake 测试无放宽；`extrude_cut_rebuild.rs` 676→731 新增 `editing_a_cut_row_validates_the_depth_before_the_kernel`（0/−1/NaN/+∞/1_000_000.1 → `feature.edit_value` 内核零调用零写入；1_000_000 边界接受、cutter 距离 1e6）；新真实内核 `solid_feature_edit_cut.rs` 759 行 5 测试：① cut 行 8→12 体积 24000−300π≈23057.522；历史 cut Some(12)/false、base Some(20)、inputs 不变；revision+1/undo+1、单壳、kernel_record 保留、MassProp 成功（贯通对照 24000−500π≈22429.204）；② 非法值 0/−1/NaN/+∞/1000000.1 错误以 `feature.edit_value:` 开头且非 `extrudecut.depth_invalid:`（校验阶段拒绝），B-rep/历史/revision/undo 不变；③ Undo：B-rep 逐字段相等、体积恢复 24000−200π；base 由 `reconcile_extrude_values` 重推 Some(20)，cut 行保持会话侧 Some(12)/false/inputs（undo 只重推 Extrude 行）；④ 快照重开：has_kernel_record true、cut Some(12)/base Some(20)、体积 24000−300π；再编辑到 5 → 24000−125π≈23607.301、历史 Some(5)；⑤ 对称 mid-plane：裸 through-all + `ExtrudeSymmetric=1` 构造（记录 Some(50)）；重置 flag 后编辑到总宽 10 居中 z=0，与盒 [0,20] 仅重叠高度 5 → 体积 24000−125π（非单侧 10 深的 24000−250π）、历史 Some(10)/true；无新命令 ID/i18n/前端/插件/schema/minor。 |
| `d54c65734` | 主控修复：`cargo fmt --all`（`solid_feature_edit_cut.rs` 断言换行）；重跑 `solid_feature_edit_cut` 5 passed、clippy 10 crate 通过。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r177-featureeditcutrealkernel.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 特征编辑修改已有切除特征（拉伸切除行）的盲切深度（或对称中面总宽）现在与新建切除一致：必须
  是有限正数且不超过 1,000,000；非法值在校验阶段即拒绝（`feature.edit_value`），不调用内核、不
  改动模型/历史/撤销；重建/保存重开重放时对称宽度同样受上限保护。
- 真实内核验证：修改已有盲切特征深度（8→12）按新深度重切盒体（体积 24000−300π）；撤销恢复编
  辑前实体/体积；保存重开后再编辑仍生效；对称中面切除的宽度编辑按中面对称重切（居中于草图平面）；
  编辑后的实体可 `MASSPROP`。无新增 UI 控件。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-cli-tools --all-targets --locked   PASS
cargo test -p cad-cli-tools --test solid_feature_edit_cut --locked PASS 5 passed
cargo test -p cad-cli-tools --test solid_blind_cut_rebuild --locked PASS 5 passed
cargo test -p cad-app --test extrude_cut_rebuild --locked        PASS 7 passed
cargo test -p cad-app --lib feature --locked                     PASS 36 passed
cargo test -p cad-app --lib --locked                             PASS 5129 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                         PASS 1567 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                          PASS 403 passed
cargo test -p cad-db --lib --locked                              PASS 608 passed
cargo test -p cad-constraint --lib --locked                      PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked              PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1        PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                       PASS
python3 scripts/check-i18n.py                                    PASS 11013 keys, 2 catalogs
python3 scripts/check-file-size.py                               PASS 7397 files, limit 1000
python3 scripts/check-file-naming.py                             PASS
python3 scripts/check-command-docs.py                            PASS 0 mismatches
python3 scripts/check-architecture.py                            PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的源码/合同/真实内核集成测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 186 → **187**）；`.ymodel` minor 保持 **97**。

边界：真实内核未测 1e6 深切削（远超夹具尺度），只在 fake 层固定 1e6 边界（接受）/1000000.1（拒绝，真实内核也断言拒绝）；错误文案 `feature.edit_value` 沿用既有码；Undo 语义按实际实现（cut 行值不随 undo 回滚、仅 Extrude 行被 `reconcile_extrude_values` 重推）；对称 mid-plane cut 由裸 through-all + `ExtrudeSymmetric=1` 构造（`EXTRUDECUT` 无对称盲切 payload，非本轮新增）；`FEATUREEDIT` 对 shell 校验保持原有限正（无 1e6 上界）；真实内核测试为同进程 `install_snapshot`（非跨进程 `.ymodel` 文件往返）；`docs/compatibility.md` 旧句“贯穿距离从当前 body 重算”未改（如实表述既有行为）。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
