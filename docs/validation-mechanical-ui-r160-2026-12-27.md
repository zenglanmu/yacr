# 机械设计域 UI / 能力复刻第 160 轮验收（2026-12-27）

本轮 1 条 lane（`detailellipserotate`，Rust 图纸：`DETAILVIEW ELLIPSE` 可选旋转角；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `84cbf51b5` | **`DETAILVIEW ELLIPSE cx cy rx ry [angle]` 旋转椭圆边界**（lane `detailellipserotate`，10 文件）：会话语法 `detail_ellipse_argument.rs`（40 行）：4 或 5 token（`cx cy rx ry [angle-deg]`；angle 省略=0.0；少/多/非数字/NaN/inf/半轴 ≤0 → `drawing.detail_argument` 含 `four or five` + `[angle-deg]`）；host `app_drawing_detail.rs`（952 行）：`DetailViewInput::Ellipse { center, rx, ry, angle_deg }`、`Boundary::Ellipse { center, rx, ry, angle }`；非有限 angle → `drawing.detail_ellipse`（`DETAILVIEW ELLIPSE needs a finite rotation angle in degrees`）；归一化 `angle_deg.rem_euclid(360.0).to_radians()`；`app_drawing_detail_ellipse.rs`（127 行）：裁剪 `q=R(−θ)(p−c)` 再 `(q.x/rx, q.y/ry)` 进单位圆盘复用 `clip_to_disc((0,0),1)`（θ=0 逐位等同 r159）；AABB `half_x=hypot(rx cosθ, ry sinθ)`、`half_y=hypot(rx sinθ, ry cosθ)`；边界实体 `SemanticGeometry::Ellipse`：`major_axis=(rx cosθ, rx sinθ, 0)`、`ratio=ry/rx`、center/normal/start=0/sweep=TAU 不变（旋转随 ELLIPSE 持久化，无新字段/schema/minor）；父标记 `A` 锚点 `ellipse_marker_anchor`：参数 t=45° 点 `c + R(θ)(rx/√2, ry/√2)` 经父视口投影后沿 45° 外移 2 mm；`DETAIL A` 标签/视口/裁剪副本/undo/保存重开沿用；`drawtitle_argument.rs` 仅文档注释；无命令 ID/`command_payload.rs`/前端/i18n/插件改动；测试新 `detail_ellipse_rotated.rs` 579 行 4 项（90°：AABB(−5,−10)-(5,10)、y=0→±5、x=0→±10、y=x→±2√5、y=5→±5√0.75、major_axis≈(0,10,0)、局部视口映射、标记 A 纸面≈(81.868272,145.506097)、draw_order 8005/8006/9600/9610、outcome 9、撤销；45°：y=0/x=0→±2√10、y=x→±5√2、y=5→x=3±2√6、AABB 半宽 √62.5、major_axis=(5√2,5√2,0)、标记 A 纸面≈(98.164214,146.664214)（模型锚点 (2.5,7.5)）；归一化/非法角度 360°==0°、−30°==330°、30°→(5√3,5)、NaN/±inf → `drawing.detail_ellipse` 零写入；省略=0.0/4–5 token/6 token/非数字/NaN/inf/非法半轴拒绝）；同步 `detail_ellipse.rs` helper 补 `angle_deg: 0.0` + 诊断期望串、`drawing_detail_view.rs` 既有 payload 补 `angle_deg: 0.0` + 新增 45° 保存/重开、`detail_ellipse_arguments.rs` 4/5 token 接受 + 6 token 拒绝 + 非数字/NaN/inf angle 拒绝 + 分派旋转用例。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r160-detailellipserotate.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- `DETAILVIEW ELLIPSE cx cy rx ry [角度]`：可加一个旋转角（度，逆时针；省略=0 轴对齐）创建
  旋转椭圆边界的局部放大；椭圆边界实体、裁剪、视口适配、`DETAIL A` 标签与父视图 `A` 标记都按
  旋转后的椭圆；角度非有限被拒绝；轴对齐既有行为不变。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked      PASS
cargo test -p cad-app --lib detail_ellipse_rotated --locked       PASS 4 passed
cargo test -p cad-app --lib detail_ellipse --locked               PASS 10 passed
cargo test -p cad-app --lib drawing --locked                      PASS 2392 passed
cargo test -p cad-app --test drawing_detail_view --locked         PASS 3 passed
cargo test -p cad-ui-core --lib detail --locked                   PASS 9 passed
cargo test -p cad-app --lib --locked                              PASS 5050 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1558 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11006 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7374 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；
`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU /
物理显示器 / OS 键鼠验收；旋转椭圆边界的真实渲染/像素（仅代码层核对实体字段/持久化/裁剪，运行 NOT VERIFIED）。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的源码/合同/单元测试、clippy、fmt 与门禁；不能推广为真实 GPU、
真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 171 → **172**）；`.ymodel` minor 保持
**97**。

边界：旋转角为有限度值，host 唯一归一化 `rem_euclid(360)`（360°==0°、−30°==330°、1e6° 可接受；
极大角度归一化精度受 f64 余数影响）；旋转表达于 ELLIPSE `major_axis`（`ratio=ry/rx` 不变），无新
持久化字段；父标记 `A` 锚点取参数 t=45° 边界点后经父视口投影外移 2 mm（启发式，同 r159）；裁剪
只复制 LINE/折线（POINT/CIRCLE/ARC 不复制，既有边界）；下游渲染/显示裁剪/选择/测量只做实体字段与
持久化层核对，若下游假设 `major_axis.y == 0` 的旧代码需全量测试暴露；真实渲染未验证；`DETAILVIEW`
仍仅活动图纸/既有上限。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/
`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
