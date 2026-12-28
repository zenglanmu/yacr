# 机械设计域 UI / 能力复刻第 259 轮验收（2026-12-28）

本轮 1 条 lane（`noteborderrotate`，Rust + i18n 文案：`DRAWNOTE` 的 BORDER 边框随 `ANGLE` 与文字一起旋转；worktree 隔离，完成后清理），主控合并、fmt 并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `e09750a9f`） | **DRAWNOTE 边框随角度旋转**（6 文件）：`app_drawing_note.rs` 345→364 行，边框 4 角点在 ANGLE 非 0 时相对 `(x,y)` 旋转 `angle.to_radians()` 再按原顺序连线；ANGLE 0/未给保持旧轴对齐几何逐字不变；TEXT 与边框共用 rotation；LEADER 不旋转；i18n hint 文案更新（键数不变）；`drawnote_angle.rs` 394→656 行（1 旧测试更新 + 3 新测试）；`AGENTS.md`。 |
| 主控修复 | `cargo fmt --all` 格式化 `app_drawing_note.rs`/`drawnote_angle.rs`；lane 验证文档追加主控验证节。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r259-noteborderrotate.md`；本轮无布局 CSS 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 带边框的注释在设置旋转角度后，矩形边框与文字一起绕注释起点旋转（45°、90° 等），不再出现文字旋转、
  边框仍水平的情况；旋转角度留空/为 0 时边框与文字几何与之前完全一致；引线及箭头仍保持轴对齐并指向原目标。
  面板/命令行行为与对象数量、图层、绘制顺序不变；提示文案已说明边框随文字旋转、引线不旋转。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --lib drawnote --locked                     PASS 22 passed
cargo test -p cad-app --lib note --locked                         PASS 26 passed
cargo test -p cad-app --lib --locked                              PASS 5482 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1614 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6763 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS（含插件 bundle）
python3 scripts/check-i18n.py                                     PASS 11105 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7500 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：其他 crate 全量（本轮无改动，沿用上一轮 clippy/各基线）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与前端测试/构建；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 261 → **262**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：边框尺寸仍按未旋转文字估算（`chars×height×0.7`、高度+padding），不随真实字形或旋转后外接框重算；旋转中心固定为注释起点 `(x,y)`；LEADER 起点/箭头始终不旋转（保持 `(x,y)`→目标）；角度不归一化（`360°`/极大有限角走 TEXT 原有 `to_radians().sin_cos()` 浮点路径）；ANGLE 固定顺序在 HEIGHT 后、文本前；`HEIGHT`/`ANGLE` 作为文本首词无法直接表达；面板非法角度沿用通用 invalid；`app_drawing_note.rs` 364 行、`drawnote_angle.rs` 656 行；无渲染/像素验证。
