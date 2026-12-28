# 机械设计域 UI / 能力复刻第 271 轮验收（2026-12-28）

本轮为**纯结构整理轮**（3 条并行 lane，均只拆分文件，不改变任何行为/诊断/文案/测试断言）：把 4 个接近 1000 行上限的文件降下来，为后续能力轮释放空间。worktree 隔离，分别提交，主控合并后验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `a6de5d58e` | **孔测试拆分**：`mechanical-hole.test.ts` 998→**507 行**（迁出 3 个测试）；新 `mechanical-hole-thread.test.ts` **317 行**（2 个公制/英制表测试）；新 `mechanical-hole-command.test.ts` **188 行**（1 个命令行 admission 测试）；17 个测试名/断言总数不变；历史 `validation-mechanical-ui-r152`/`r163` 引用同步。 |
| `eee35d55d` | **DETAILVIEW 拆分**：`app_drawing_detail.rs` 998→**785 行**；新 `app_drawing_detail_geom.rs` **177 行**（`line`/`circle`/`label`/`clip_to_disc`/`point_at`/`clip_to_rect`）；新 `app_drawing_detail_layout.rs` **58 行**（`bounds_of`/`own_layers`）；`lib.rs` +2 模块；`pub(crate) use` 保持旧路径；主逻辑逐字一致。 |
| `26ac06f4c` | **argument-commands 拆分**：`argument-commands.ts` 999→**530 行**；新 `argument-command-viewport.ts` **279 行**（viewport 表）；新 `argument-command-annotation.ts` **225 行**（annotation 表）；`ARGUMENT_COMMANDS` 合并顺序/导出名/导入路径/规则逐字一致。 |
| 主控合并 | 三条 lane 合并无冲突；`cargo fmt --all` 格式化；三条 lane 验证文档追加主控验证节。 |
| 本轮验证 | 本文件 + 三条 lane 验证文档；未新增/修改任何行为、命令、i18n、schema、minor。 |

## 2. 本轮用户可见变化

无。只做源码/测试文件拆分，运行时行为、UI、命令语法、诊断文案与导出保持不变。benefit：`argument-commands.ts`（999）、`app_drawing_detail.rs`（998）、`mechanical-hole.test.ts`（998）三个临界文件降到 530/785/507 行，后续能力轮可安全加代码/测试。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                      PASS
cargo test -p cad-app --lib detail --locked                        PASS 113 passed
cargo test -p cad-app --lib --locked                               PASS 5541 passed / 0 failed / 3 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
(cd apps/desktop-ui && npm test)                                   PASS 6801 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11115 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7534 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：`cargo test -p cad-ui-core --lib`（本轮无 Rust/i18n 改动，沿用 r270 的 1637 / 1 ignored 基线）；其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；`cargo build -p app-linux`/宿主探针截图（本轮无 UI 改动）；真实 GPU/物理显示器/OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的编译、库测试、10-crate clippy、fmt、前端测试/构建与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数保持 **277**）；`.ymodel` minor 保持 **99**；无 schema 变更；i18n 保持 11115。

边界：只做文件拆分，测试/断言/诊断/行为逐字保留（各 lane 已做行/断言比对，主控通过完整测试/构建确认）；`argument-command-viewport.ts`/`argument-command-annotation.ts` 需保持与主文件相同导入约束；`app_drawing_detail_geom.rs`/`app_drawing_detail_layout.rs` 的 `pub(crate)` helper 由主文件重新导出旧路径；`mechanical-hole.test.ts` 拆出的测试在 `node --test test/*.test.ts` 下自动发现。当前仍接近上限的文件：`max_entry_bytes.rs` 998、`app_drawing_detail.rs` 已降至 785、`mechanical-help-center.test.ts` 989、`drawtitle_argument.rs` 984、`balloon_shape.rs` 968、`paper_center_copy.rs` 957、`app_drawing_view.rs` 947、`thread.rs` 908、`app_drawing_section.rs` 897、`model_items_tilted_ellipse.rs` 892、`drawnote_angle.rs` 888、`app_drawing_items_model.rs` 852。
