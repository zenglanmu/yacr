# 机械设计域 UI / 能力复刻第 224 轮验收（2026-12-28）

本轮 1 条 lane（`holecustomthread`，Rust + 前端：`HOLE THREAD` 支持自定义公制螺纹 `M<公称>x<螺距>`，底孔 = 公称 − 螺距；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `ed7bd643d`） | **自定义公制 HOLE THREAD**（18 文件）：`hole_grammar.rs`（529 行）新增 `custom_metric_thread`（表内优先 → 自定义 → 数值路径；M/m、x/X 大小写不敏感；major/pitch 有限 >0、pitch<major、≤1e6；规范化去尾零；`M6x1` 走自定义；未知名错误消息追加 `M<major>x<pitch>`）；`thread.rs`（640 行）新增 `custom_metric`（tap_drill=major-pitch；规则同上 + tap_drill>0）与 `validate_thread` 自定义分支（底孔容差 1e-6 → `hole.thread_standard`；thread_nominal 与 major 一致校验 → `hole.thread` 精确消息；原 nominal/上界/`hole.thread_diameter` 顺序不变）；构造圆路径不变；`AGENTS.md` 新增句；前端 `hole.ts`（289 行）`customMetricThread`/`threadStandard` 回落/`holeCommand`/规范化、`argument-hole-grammar.ts`（101 行）`isCustomMetricThread`；`THREAD_STANDARDS` 仍 49、HolePanel 未改；测试：cad-ui-core 新 `hole_custom_thread_arguments.rs` 169 行 4 项、cad-app 新 `hole_thread_custom.rs` 404 行、前端新 `mechanical-hole-custom-thread.test.ts` 190 行；旧测试同步（`hole_thread_arguments.rs`/`hole_thread_fine_arguments.rs`/`hole_thread_fine.rs`/`mechanical-hole.test.ts` 996→990 行移除现合法自定义的拒绝用例并更新消息）；无 schema/minor/命令 ID/i18n 新键/新诊断码。 |
| 主控修复 | cad-ui-core 新测试 `lowercase`/`trailing_zero` 期望补 `x:1.0,y:2.0`（解析输入 `1 2 ...`，`base()` 原为 0,0）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r224-holecustomthread.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 孔命令 `THREAD` 除 49 个标准名外支持自定义公制规格：`M7x1`、`M7.5x1.25`、小写 `m7X1` 等；底孔直径
  必须等于“公称直径 − 螺距”（容差 0.000001），装饰螺纹圆半径仍为公称直径的一半；`M7x1.0` 等尾零写法会
  规范化为 `M7x1` 显示在错误消息中；表内标准名优先（`M6`/`M8x1`/`#4-40` 等行为不变）；纯数字
  `THREAD 7` 保持旧行为；`M7`（无螺距）、`M7x0`、`M7x8`、`#12-24` 等仍以明确错误拒绝。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked       PASS
cargo test -p cad-ui-core --lib hole --locked                       PASS 38 passed
cargo test -p cad-app --lib hole --locked                           PASS 207 passed
cargo test -p cad-app --lib drawing --locked                        PASS 2673 passed
cargo test -p cad-app --lib --locked                                PASS 5333 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                            PASS 1601 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                          PASS
(cd apps/desktop-ui && npm test)                                    PASS 6747 passed / 0 failed（含 tsc；较上轮 +8）
(cd apps/desktop-ui && npm run build)                               PASS
python3 scripts/check-i18n.py                                       PASS 11082 keys, 2 catalogs
python3 scripts/check-file-size.py                                  PASS 7467 files, limit 1000
python3 scripts/check-file-naming.py                                PASS
python3 scripts/check-command-docs.py                               PASS 0 mismatches
python3 scripts/check-architecture.py                               PASS 42 packages
```

未运行：Rust 其他 crate 全量（本轮无改动，沿用上一轮 403/608/72/712/744 基线）；`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主，UI 面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、门禁与前端测试/构建；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **35/100**；能力计数 229 → **230**）；`.ymodel` minor 保持 **97**；无 schema 变更。

边界：自定义仅公制 `M<major>x<pitch>`（英寸自定义如 `#12-24` 仍拒绝）；表内标准优先；`HOLE THREAD` 只做底孔校验+装饰构造圆（无真实螺旋切削）；前端 `isHoleArgument` 的 `\d+` 不接受 `M+7x1`（builder/host 接受但命令行本地拒绝；builder 生成规范化名不受影响）；HolePanel 仍只有 49 项标准下拉，自定义需在 `thread` 输入框/命令行输入；`hole_grammar.rs` 529 行、`thread.rs` 640 行、`hole_custom_thread_arguments.rs` 169 行、`hole_thread_custom.rs` 404 行、`hole.ts` 289 行、`argument-hole-grammar.ts` 101 行、`mechanical-hole.test.ts` 990 行、`mechanical-hole-custom-thread.test.ts` 190 行；`app_drawing_detail.rs` 998 行、`argument-commands.ts` 999 行未动；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
