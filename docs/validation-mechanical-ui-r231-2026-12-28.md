# 机械设计域 UI / 能力复刻第 231 轮验收（2026-12-28）

本轮 1 条 lane（`revolvebase`，Rust：特征历史重建链支持 `REVOLVE` 基体；worktree 隔离，完成后清理），主控合并、修复测试编译错误与真实内核预期并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `8c3164911`） | **REVOLVE 基体重建**（13 文件）：`app_revolve.rs` 337→390 行共享 `RevolveSetup`/`revolve_setup`/`revolve_brep`；`feature_rebuild.rs` 377→428 行基体匹配 `Extrude \| Revolve`、角度校验、Revolve 重建分支、第二基体拒绝；`feature_suppress.rs`/`app_feature_delete.rs`/`app_feature_reorder.rs`/`app_feature_rollback.rs`/`feature_edit.rs`/`body_display_bounds.rs` 逐处支持 Revolve 基体；错误文案 4 处更新（无新增错误码）；新 `cad-app/src/tests/drawing/revolve_base_rebuild.rs` 886 行 10 项（fake modeler）；新 `cad-cli-tools/tests/solid_revolve_rebuild.rs` 685 行 7 项（真实内核）；`AGENTS.md` feature-history 句。 |
| 主控修复 | ① `revolve_base_rebuild.rs` rollback 测试 `calls` 遮蔽编译错误（首次 clone 改名 `first`）；② 真实内核测试发现 **部分角旋转（0<angle<360）在 solidcore 中性 B-rep 抬升因 rational-spline 边按 `solid.lift_unsupported` 拒绝**（`'rational-spline' edge curve is not mapped ... P1`），3 个真实测试改为断言该显式拒绝、零写入/零修订/零 undo/体积与行角度保持 360°，并为整圈 360° 编辑/重开增加通过断言；移除未用常量；`AGENTS.md`/lane 验证文档补充部分角限制。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r231-revolvebase.md`；本轮无前端/布局/UI 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 以旋转特征（`REVOLVE`）为基础特征的零件：之后可以编辑旋转角、抑制/解除抑制下游切除或壳、删除/重排
  下游特征、删除旋转基体（可撤销恢复实体）、回滚/恢复到特征链，这些操作都按保存的旋转轮廓、可选构造
  轴线与角度重放旋转基体及下游链（此前会报无 extrude 基体/重建不支持）。保存重开后的 `.ymodel` 仍保留
  旋转行并可同样重建。**限制**：当前真实 solidcore 只能完整重建整圈 360°；把角度改成部分角（如 180°/90°）
  会被显式拒绝（`solid.lift_unsupported`，零写入），几何保持原状——不会静默产生错误几何或空成功。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-cli-tools --all-targets --locked       PASS
cargo test -p cad-app --lib feature --locked                         PASS 48 passed
cargo test -p cad-app --lib revolve --locked                         PASS 21 passed
cargo test -p cad-app --lib rebuild --locked                         PASS 72 passed
cargo test -p cad-cli-tools --test solid_revolve_rebuild --locked    PASS 7 passed（真实 solidcore）
cargo test -p cad-cli-tools --test solid_revolve --locked            PASS 1 passed
cargo test -p cad-cli-tools --test solid_feature_edit_shell --locked PASS 7 passed
cargo test -p cad-cli-tools --test solid_feature_ops --locked        PASS 8 passed
cargo test -p cad-cli-tools --test solid_feature_suppress_geometry --locked PASS 7 passed
cargo test -p cad-cli-tools --locked                                 PASS 全部测试
cargo test -p cad-app --lib --locked                                 PASS 5371 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                             PASS 1608 passed / 0 failed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1            PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                           PASS
python3 scripts/check-i18n.py                                        PASS 11085 keys
python3 scripts/check-file-size.py                                   PASS 7480 files, limit 1000
python3 scripts/check-file-naming.py                                 PASS
python3 scripts/check-command-docs.py                                PASS 0 mismatches
python3 scripts/check-architecture.py                                PASS 42 packages
```

未运行：Rust 其他 crate 全量（本轮无改动，沿用上一轮 403/608/72/712 等基线）；`npm test`/`npm run build`（本轮无前端改动，沿用上一轮 6753 通过基线）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试（cad-cli-tools 真实 solidcore）、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证修正节已追加真实结果）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 236 → **237**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：**部分角旋转（0<angle<360）在真实 solidcore 中性 B-rep 抬升失败**（rational-spline 边，`solid.lift_unsupported`），故真实内核只验证整圈 360°；fake modeler 测试覆盖角度参数/事务路径（180°/90°）；旋转行只存 `inputs`（profile 实体 + 可选构造轴线 LINE）与 `value`（角度），未持久化世界轴选择——inputs 无构造线时重建按命令默认世界 X（命令默认路径一致；显式世界 Y/Z 的既有格式限制，真实内核测试覆盖世界 X 与构造轴线路径）；真实内核下游 `SHELLBOX` 只支持轴对齐盒体，旋转基体上的 shell 重放由 fake modeler 覆盖（真实内核覆盖下游 `EXTRUDECUT` 链）；`SWEEP`/`LOFT` 基体仍不支持；`app_revolve.rs` 390 行、`feature_rebuild.rs` 428 行、`feature_suppress.rs` 280 行、`app_feature_delete.rs` 211、`app_feature_reorder.rs` 184、`app_feature_rollback.rs` 268、`feature_edit.rs` 38、`body_display_bounds.rs` 190、`revolve_base_rebuild.rs` 886、`solid_revolve_rebuild.rs` 685、`drawing/mod.rs` 675；`app_drawing_detail.rs` 998 行、`argument-commands.ts` 999 行、`max_entry_bytes.rs` 986 行未动；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
