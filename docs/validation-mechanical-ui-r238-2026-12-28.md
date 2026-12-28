# 机械设计域 UI / 能力复刻第 238 轮验收（2026-12-28）

本轮 1 条 lane（`viewrotate`，Rust + 前端语法：`DRAWVIEW` 可选 `ROTATE <deg>` 旋转请求方向的投影视图副本；worktree 隔离，完成后清理），主控合并、修复测试编译/期望并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `d02f5f534`） | **DRAWVIEW ROTATE**（21 文件）：`DrawingViewInput.rotate: Option<f64>`（14 处字面量补 None）；host `draw_view` 新增 `drawing.view_rotate`（非有限 / STANDARD+ROTATE 拒绝），非零旋转绕旋转前 `VIEW_<dir>` 副本 bounds 中心在纸面平面旋转，旋转后 fit 右侧 viewport，top 视图/左视口不变，`ROTATE 0` 等同省略；消息仅非零旋转追加后缀；`drawtitle_argument.rs` 924 行、`argument-bom-grammar.ts` 589 行、`app_drawing_view.rs` 920 行；新 `view_rotate.rs` 525 行 9 项、cad-ui-core 语法测试 1 项、前端 `argument-bom.test.ts` 471 行；`AGENTS.md` 更新。 |
| 主控修复 | `view_rotate.rs` top 圆比较类型错误（`SemanticGeometry` vs `DbEntity`）→ 改为匹配 Circle 并断言 x/y 未旋转、z 投影压平 0、normal +Z、radius 5；`cargo fmt --all`；lane 验证文档追加修正节。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r238-viewrotate.md`；本轮无截图探针（旋转几何由测试钉住）。 |

## 2. 本轮用户可见变化

- 工程图投影视图命令支持旋转：`DRAWVIEW <方向> [SCALE <factor>] [ROTATE <deg>]`（SCALE 与 ROTATE
  顺序任意）。例如 `DRAWVIEW FRONT ROTATE 90`：生成的右侧前视图副本绕自身投影中心旋转 90°（顶视不动），
  旋转后自动适配右侧视图区；`ROTATE 0` 与不写相同；`DRAWVIEW STANDARD` 不支持旋转（明确提示，不写入）。
  圆/圆弧/椭圆/样条/多段线/点/线均精确旋转；仍需 `SCALE` 时照常只缩放右侧视口。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked        PASS
cargo test -p cad-ui-core --lib draw --locked                       PASS 82 passed
cargo test -p cad-app --lib view --locked                           PASS 601 passed
cargo test -p cad-app --lib --locked                                PASS 5403 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                            PASS 1612 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                          PASS
(cd apps/desktop-ui && npm test)                                    PASS 6758 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                               NOT RUN（本轮无前端运行时代码改动；仅测试/语法镜像 TS，上一轮 build 已通过）
python3 scripts/check-i18n.py                                       PASS 11095 keys, 2 catalogs
python3 scripts/check-file-size.py                                  PASS 7487 files, limit 1000
python3 scripts/check-file-naming.py                                PASS
python3 scripts/check-command-docs.py                               PASS 0 mismatches
python3 scripts/check-architecture.py                               PASS 42 packages
```

未运行：Rust 其他 crate 全量（本轮无改动，沿用上一轮 403/608/72/712/744 等基线）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与前端测试（含 tsc）；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控修正节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 242 → **243**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：ROTATE 仅旋转请求方向的 `VIEW_<dir>` 副本（`VIEW_TOP`/左侧视口不动）；旋转中心为旋转前 front 副本 `bounds_of` 中心（ARC 的 bounds 用中心±半径为保守定义，中心可能取圆心）；90° 旋转用 `to_radians().sin_cos()`，cos≈6.1e-17（测试容差 1e-9）；`transform_geometry` 对 Polyline 重写 `width=0.0`（投影副本本为 0）；无 View Palette/ribbon 旋转输入（仅命令行）；`ROTATE` 语法对不限范围有限数接受，`STANDARD+ROTATE` 由 host 按 `drawing.view_rotate` 拒绝（前端语法放行）；`app_drawing_view.rs` 920 行、`drawtitle_argument.rs` 924 行、`argument-bom-grammar.ts` 589 行、`view_rotate.rs` 525 行、`argument-bom.test.ts` 471 行；`app_drawing_detail.rs` 998 行、`argument-commands.ts` 999 行、`mechanical-help-center.test.ts` 989 行未动；无渲染/像素验证。
