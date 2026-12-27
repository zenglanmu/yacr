# 机械设计域 UI / 能力复刻第 199 轮验收（2026-12-27）

本轮 1 条 lane（`drawviewbodyedges`，Rust 图纸：`DRAWVIEW` 投影实体体（Body3d）的精确 B-rep 边；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `b5ffa5a88`） | **DRAWVIEW 投影 Body3d 精确 B-rep 边**（lane `drawviewbodyedges`，14 文件）：新 `app_drawing_view_body.rs`（421 行，`lib.rs` 注册）：BrepCurve→SemanticGeometry 转换（placement apply 点/方向、半径×scale；Line 长度≤1e-9 跳过；Arc sweep 按 `arbitrary_axis(world_normal)` 帧 start→end 逆时针角差，反射 placement 时 normal 取反；Unsupported 跳过）；去重 1e-6 世界容差（Line 无序端点；Circle 中心/半径/轴 ±；Arc 中心/半径/无序端点+弧中点；跨类不等，保序首现）；`expand_source`/`view_source_entities` 展开 Body3d 为临时 `AcDbLine/AcDbCircle/AcDbArc` 模型行（原 layer/draw_order）；`draw_view`/`draw_standard_views` 两处源收集改用展开源，其余走既有 `project_geometry`/`copy_type_key`/`bounds_of`；`app_drawing_view.rs` 926→**895 行**；`view_created`/`view_empty` 文案未改；无 schema/minor/命令 ID/i18n/前端/插件/新诊断码；`AGENTS.md` DRAWVIEW 句补 Body3d 边投影与边界；测试手工 B-rep（40×30×20 盒 display mesh 顶点）新三文件 8 项（12 条去重 LINE；盒体 TOP/FRONT 各 8 线、objects=16、viewports=2、view_created message；STANDARD 24 行/三视口；Circle/Arc/Unsupported 混入 TOP 2 Circle+Arc(start 0,sweep π)、FRONT 3 条 Line；placement 旋转+平移+scale2 世界几何与投影；反射 placement Arc normal 取反；Unavailable/全 Unsupported → view_empty 零写入；精确盒体+SECTION 副本 VIEW_TOP/FRONT 与无 section 控制组 view_rows 逐字相等 8 行；仅 display-only 体+SECTION 仍 empty）；旧 `view_source_filter.rs` `box_body` 实为 `BodyExact::Unavailable`，断言不变、更新注释并改名末项（断言未放宽）；其它 Body3d 图纸测试夹具为 Unavailable 不受影响。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r199-drawviewbodyedges.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 工程图“模型视图”（`DRAWVIEW FRONT|RIGHT|LEFT|BACK|BOTTOM|STANDARD`）现在能投影**实体体**（拉伸实体等）
  的精确外形边：从体 B-rep 提取去重边（直线/圆/圆弧，含 placement 世界变换），按视图方向精确投影为
  LINE/CIRCLE/ARC 副本；仅含实体体的模型也可生成顶/前/右视图并自动适配视口；共享边只投影一次；
  圆在正视/顶视为圆、侧视为线段；反射变换的圆弧方向正确；无精确 B-rep 的体（如仅显示网格）与
  Unsupported 类型边不投影（保持 `drawing.view_empty` 拒绝）；不提供隐藏线消除（遮挡边也会画出），
  静态不关联。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                      PASS
cargo test -p cad-app --lib view_body_edges --locked              PASS 5 passed
cargo test -p cad-app --lib view_body_curves --locked             PASS 3 passed
cargo test -p cad-app --lib view --locked                         PASS 560 passed
cargo test -p cad-app --lib view_source_filter --locked           PASS 5 passed
cargo test -p cad-app --test drawing_projected_view --locked      PASS 9 passed
cargo test -p cad-app --lib --locked                              PASS 5245 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1579 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11036 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7426 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 206 → **207**）；`.ymodel` minor 保持 **97**。

边界：**无隐藏线消除**（遮挡边也投影，非 SW 长三角隐藏线移除）；`BodyExact::Unavailable` 不投影且**不回退 display mesh/edges**（仅显示体仍 `drawing.view_empty`）；`BrepCurve::Unsupported` 边跳过（全 Unsupported → view_empty，可能缺轮廓）；placement 按相似变换假设（正交×均匀 scale），反射取反 normal；投影后重合的不同 B-rep 边不二次去重（盒体 TOP/FRONT 各 8 条含上下/前后重投影边）；model_bounds 仍用 display mesh（exact 体 mesh 为空会先 `drawing.empty_model`，既有行为）；静态无关联更新；测试全为手工 B-rep（cad-app 测试无 solid modeler，未用真实 EXTRUDE 体做 DRAWVIEW 往返）；DETAILVIEW 不从体 B-rep 取边（仍只复制顶层 2D 图元，新差距记录）；`app_drawing_view.rs` 895 行、新模块 421 行；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
