# 机械设计域 UI / 能力复刻第 171 轮验收（2026-12-27）

本轮 1 条 lane（`extrudecutrebuildrealkernel`，真实内核 solidcore：拉伸 → 盲切 → `FEATUREEDIT` 基础厚度重建的端到端体积契约测试；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `7e03d9a1e` | **真实内核盲切重建端到端契约测试**（lane `extrudecutrebuildrealkernel`，2 文件，未改任何 src）：新 `crates/cad-cli-tools/tests/solid_blind_cut_rebuild.rs`（727 行 5 测试，真实 `SolidCoreModeler`/`SolidCoreTessellator` + 真实布尔/重建，`MassProp` 用户命令测量体积容差 1e-6）：40×30 矩形 4 LINE → `EXTRUDE`（`ProfileRefs` + `ExtrudeDistance=20`）→ 体积 24000；历史 order 0 `Extrude`/target/inputs=[1..4]/`value=Some(20)`/symmetric false；`CreateCircle` r=5 @ (20,15,0) → `EXTRUDECUT` `ExtrudeCutDepth(8.0)` → 体积 24000−200π≈23371.681；历史 order 1 `BooleanSubtract`/inputs=[circle]/`value=Some(8)`/symmetric false；`FEATUREEDIT` base 0 值 30 → revision+1/undo+1、历史 base `Some(30)`、cut `Some(8)`/false、单壳重建体 `kernel_record` 保留、体积 36000−200π≈35371.681（非贯通 33643.805）；对照裸 `EXTRUDECUT`（`value=None`）同编辑 30 → 贯通体积 36000−750π≈33643.805（历史切行仍 None；差 550π）；Undo：一步 undo 后存储 B-rep 与编辑前逐字段相等；`reconcile_extrude_values` 将 base 行从恢复后 z 跨度重推 `Some(20.0)`、cut 行保持 `Some(8.0)`（历史切行 value 不随 undo 回滚，按实际实现断言）；revision +2、undo_depth 回编辑前、体积恢复 24000−200π；快照重开：`snapshot_document` `has_kernel_record()==true` → 新 HostController `install_snapshot`（重注入真实 modeler/tessellator）→ 历史 base 30/cut 8、体积 36000−200π；再 `FEATUREEDIT` base 40 → 体积 48000−200π≈47371.681（cut `Some(8)`）。无新命令 ID/i18n/前端/插件/schema/minor。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r171-extrudecutrebuildrealkernel.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 经真实内核确认：修改基础拉伸的厚度（特征编辑）后，后续盲切拉伸切除按原指定深度重放（而非
  变成全部贯通）；全部贯通行则按新厚度重新贯穿；撤销恢复重建前实体与体积；保存/重开后再编辑仍
  保留盲切深度；切后实体可 `MASSPROP` 量测。无新增 UI 控件。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo test -p cad-cli-tools --test solid_blind_cut_rebuild --locked   PASS 5 passed
cargo test -p cad-cli-tools --test solid_extrude_cut_blind --test solid_kernel_record_lift --locked PASS 7 + 3 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11009 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7386 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：`cargo test -p cad-cli-tools --test solid_blind_cut_rebuild` 已跑；其它 cli 真实内核测试（solid_extrude_cut/solid_shell/solid_boolean_multi_shell/solid_revolve/solid_options）本轮未重跑（无 src 改动，r169 已验证）；库全量测试（无 src 改动，未重跑）；前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的真实 solidcore 内核端到端集成测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 181 → **182**）；`.ymodel` minor 保持 **97**。

边界：真实内核测试为同进程；`MassProp` 体积文本 `{:.6}` 定点解析；快照重开为 `install_snapshot`（非跨进程 `.ymodel` 文件往返）；Undo 历史语义按实际实现（切行 value 不回滚、base 行 `reconcile_extrude_values` 重推）；未改 src（仅新增测试）；`solid_command` 等未在本轮重跑；真实内核其它算子/平台边界同 r169。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
