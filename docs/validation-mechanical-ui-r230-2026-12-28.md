# 机械设计域 UI / 能力复刻第 230 轮验收（2026-12-28）

本轮 1 条 lane（`drawviewdimetric`，Rust + 前端 + i18n：`DRAWVIEW DIMETRIC`/`TRIMETRIC` 正二测/正三测投影，修正 r229 ISO 朝向为 Z 向上；worktree 隔离，完成后清理），主控合并、修复一处前端测试并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `ac8731a6d`） | **DIMETRIC/TRIMETRIC + ISO 朝向修正**（23 文件）：新 `app_drawing_view_rotation.rs` 126 行通用正交旋转；`app_drawing_view.rs` 921→856 行；`drawtitle_argument.rs` 839→847 行（9 方向）；ISO 新矩阵 X→(−1/√2,−1/√6)、Y→(1/√2,−1/√6)、Z→(0,2/√6)（Z 向上，长 √(2/3)）；DIMETRIC 视线 (1,1,0.5) 归一（X/Y=√5/3，Z=2√2/3）；TRIMETRIC 视线 (1,0.75,0.5) 归一（X=√(13/29)、Y=√(20/29)、Z=5/√29）；层 `VIEW_DIMETRIC`/`VIEW_TRIMETRIC`、第二右带 viewport、圆→椭圆/弧→椭圆弧精确、box 12 边；i18n +2 键 `view.standard.dimetric`（二轴测/Dimetric）、`view.standard.trimetric`（三轴测/Trimetric）总 11085；前端 `isDrawViewArgument` 9 方向、`view-palette.ts` 加两 tile（复用 `viewIsometric` 图标），未加 ribbon；测试：新 `view_dimetric_trimetric.rs` 551 行 7 项、`view_iso.rs` 388→390 行按新朝向 6 项、`view_curves_helpers.rs` 401 行、`command_normalization_covers_every_variant.rs` 598 行、前端 `view-palette.test.ts` 153 行、`drawing-view-palette.test.ts`、`argument-bom.test.ts` 443 行、i18n 总数 11085 同步；`AGENTS.md` 更新。 |
| 主控修复 | `mechanical-view-orientation.test.ts`：3D 方向对话框键集合断言排除 View Palette 专用的 `view.standard.dimetric`/`trimetric`（并单独断言两键双语非空且不同）；原断言要求 `view.standard.*` 精确等于 `STANDARD_VIEWS` 的 7 键（新键导致失败）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r230-drawviewdimetric.md`；本轮无截图探针（新增投影方向已有 Rust/前端测试覆盖）。 |

## 2. 本轮用户可见变化

- 工程图 View Palette 新增“二轴测”“三轴测”两个视图按钮（也可输入 `DRAWVIEW DIMETRIC`/
  `DRAWVIEW TRIMETRIC`），与等轴测一样在当前图纸右侧生成对应轴测投影视图（`VIEW_DIMETRIC`/
  `VIEW_TRIMETRIC` 图层）：二轴测两个轴等长（√5/3）、第三轴较长（2√2/3）；三轴测三轴互不相等；
  圆/圆弧显示为精确椭圆/椭圆弧；三轴测/二轴测/等轴测均为静态投影副本、无隐藏线消除。
- 修正等轴测视图朝向：此前模型 Z 轴在纸面朝下（整幅上下颠倒），现在 Z 轴朝上（X 左下、Y 右下），
  符合等轴测惯例；投影长度仍为 √(2/3)。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked        PASS
cargo test -p cad-ui-core --lib draw --locked                       PASS 78 passed
cargo test -p cad-app --lib view --locked                           PASS 592 passed
cargo test -p cad-app --lib --locked                                PASS 5360 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                            PASS 1608 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                          PASS
(cd apps/desktop-ui && npm test)                                    PASS 6753 passed / 0 failed（含 tsc；较上轮 +1）
(cd apps/desktop-ui && npm run build)                               PASS
python3 scripts/check-i18n.py                                       PASS 11085 keys, 2 catalogs
python3 scripts/check-file-size.py                                  PASS 7478 files, limit 1000
python3 scripts/check-file-naming.py                                PASS
python3 scripts/check-command-docs.py                               PASS 0 mismatches
python3 scripts/check-architecture.py                               PASS 42 packages
```

未运行：Rust 其他 crate 全量（本轮无改动，沿用上一轮 403/608/72/712/744 等基线）；`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主，UI 观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与前端测试/构建；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 235 → **236**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：ISO/DIMETRIC/TRIMETRIC 均为静态投影副本（无关联更新/无隐藏线消除），复用每张图纸“第二个 viewport”限制（已有额外视图时 `drawing.view_limit` 拒绝）；二轴测/三轴测的视线方向为确定性正交定义（(1,1,0.5)/(1,0.75,0.5) 归一），非参考软件官方角度数据；只接受 `ISO`/`DIMETRIC`/`TRIMETRIC` 词（`ISOMETRIC` 等别名仍拒绝）；ISO 朝向变化不涉及持久化格式（`.ymodel` 无变更），r229 旧测试已更新；`app_drawing_view.rs` 856 行、`app_drawing_view_rotation.rs` 126 行、`view_iso.rs` 390 行、`view_dimetric_trimetric.rs` 551 行、`view_curves_helpers.rs` 401 行、`argument-bom-grammar.ts` 563 行、`view-palette.ts` 89 行、`argument-bom.test.ts` 443 行、`mechanical-help-center.test.ts` 989 行未动；`app_drawing_detail.rs` 998 行、`argument-commands.ts` 999 行未动；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
