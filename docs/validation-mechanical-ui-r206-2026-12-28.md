# 机械设计域 UI / 能力复刻第 206 轮验收（2026-12-28）

本轮 1 条 lane（`drawmodelitemscurves`，Rust 图纸：`DRAWMODELITEMS` 扩展为也标注可见模型 CIRCLE/ARC/ELLIPSE 的直径/半径/长轴尺寸；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `7ef1c901a`） | **DRAWMODELITEMS 圆/弧/椭圆尺寸**（lane `drawmodelitemscurves`，9 文件）：`app_drawing_items.rs` 997→**748 行**（移出 `draw_model_items`；`SupportedView`/`first_supported_view` pub(crate)），新 `app_drawing_items_model.rs` 510 行（`lib.rs` 注册）；`command_id/ids.rs` 注释 999 行；规则：LINE 原逻辑逐位保留；CIRCLE：中心/radius/diameter 有限（radius 有限>1e-9、diameter>0）、`normal_faces_view`、paper 中心 inside、paper_radius=model_to_paper(center+(r,0,0)) 有限>1e-9、去重 `Circle(paper cx,cy,paper_radius)`、`diameter_dimension_entities` 45° 引线+`Ø{diameter:.2}`；ARC：中心/radius/start/sweep 有限且 `|sweep|>1e-12`、mid_angle 有限、`normal_faces_view`、paper 中心与 paper 中点 inside、去重 `Arc(paper cx,cy,mid_x,mid_y,start,sweep)`（含中点区分 ±Z 镜像弧）、`radius_dimension_entities` 引线+`R{radius:.2}`；ELLIPSE：`plan_ellipse_major_dimension`（整圈、ratio∈(0,1]、normal、中心与 ±长轴端点 inside），Err 跳过；去重 `Ellipse(paper cx,cy,major_x,major_y,diameter,ratio)`；`ellipse_major_dimension_entities` 长轴引线+`Ø{diameter:.2}`；遍历顺序 `drawing.entities()`（EntityId 升序），plans enum 保留混合顺序；共享 `MODEL_ITEM_CAP=64`；曲线 helper 的 100/101 draw_order 经 `push_rebased` 重排 `100+entities.len()`（混合 100..109）；曲线不检查 leader 是否在纸张内（同 DRAWSMARTDIM），不处理重叠，未排除 VIEW_ 复制层（旧行为，文档记录）；消息：纯 LINE 成功/cap/nothing 文案逐字保持；仅当已见过可见曲线实体时成功诊断改 `wrote N dimension(s) ... visible model geometry ...`、cap 改 `visible model items`、nothing 改 `visible model geometry`；诊断码仍 `drawing.model_items`/`drawitem.cap`/`drawitem.nothing`；无 schema/minor/命令 ID/i18n/前端/插件/依赖/新诊断码；`AGENTS.md`/`docs/compatibility.md` 早期能力表同步；新 `model_items_curves.rs` 882 行 10 项（单圆 r5→Ø10.00 2 实体/order100/101/位置/revision/undo；弧 r8 π/2→R8.00；椭圆 major10 ratio.5→Ø20.00；混合 LINE/CIRCLE/ARC/ELLIPSE 10 实体按模型序/order100..109/文本 `100.00,Ø10.00,R8.00,Ø20.00`/一步撤销；三类各两份相同几何去重→6 实体/3 尺寸；视图外圆→drawitem.nothing 零写入；离面/零半径/长轴端点出界跳过仅保 LINE；隐藏层与 LAYVPI 冻结视图层圆不生成；65 圆→drawitem.cap `more than 64 visible model items` 零写入；纯 LINE 两条线诊断整句等于旧文案）；旧 `model_items.rs`/`sheet_view_region.rs`/CLI `drawing_model_items` 未改仍过。 |
| （fix 提交） | 主控修复：`cargo fmt --all`（新模块/测试换行）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r206-drawmodelitemscurves.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 图纸“模型项目”（`DRAWMODELITEMS`）现在除了为可见模型直线写线性尺寸外，还为可见模型圆写直径尺寸
  （`Ø<直径>.2` 文本 + 45° 引线）、为圆弧写半径尺寸（`R<半径>.2` + 引线）、为椭圆写长轴直径尺寸；
  投影与尺寸实体规则与“智能尺寸”（`DRAWSMARTDIM`）一致；同一几何只标一次；总项数超过 64 时按
  `drawitem.cap` 明确拒绝而不截断；纯直线模型的行为、实体顺序、编号与提示文案保持完全一致；混合
  模型按模型实体顺序标注并在诊断中称 “visible model geometry/items”。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                      PASS
cargo test -p cad-app --lib model_items --locked                  PASS 13 passed
cargo test -p cad-app --lib sheet_view_region --locked            PASS 7 passed
cargo test -p cad-cli-tools --test drawing_model_items --locked   PASS 1 passed
cargo test -p cad-app --lib --locked                              PASS 5290 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1580 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11036 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7436 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 213 → **214**）；`.ymodel` minor 保持 **97**。

边界：曲线尺寸 leader 位置沿用 DRAWSMARTDIM 固定位置（不检查纸张边界，不处理多个尺寸重叠）；曲线 helper 错误（非整圈椭圆/非 XY 法向/退化）折为跳过；`normal_faces_view` 限制（背向视图的圆/弧/椭圆跳过）；ELLIPSE 仅整圈/ratio∈(0,1]；ARC `|sweep|>1e-12`；重复行按 paper 几何 rounded 去重；DRAWMODELITEMS 未排除 `VIEW_`/`SECTION_` 等复制层（保持旧行为，可能重复标注视图副本中的曲线/线——新文档记录）；曲线 draw_order 重排 `100+entities.len()` 为有意约定；纯 LINE 文案逐字保持、有曲线时消息措辞改变（诊断码不变）；`app_drawing_items.rs` 748 行、`app_drawing_items_model.rs` 510 行、`model_items_curves.rs` 882 行；`command_payload.rs` 999 行、`command_id/extended.rs` 1000 行、`command_id/ids.rs` 999 行、`app_drawing_detail.rs` 995 行、`mechanical-hole.test.ts` 996 行；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
