# 机械设计域 UI / 能力复刻第 188 轮验收（2026-12-27）

本轮 1 条 lane（`sectionviewscale`，Rust 语法/payload/宿主 + 前端面板/语法/i18n：`SECTIONVIEW ... [VIEWSCALE <factor>]` 可选剖面视图比例；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `5bb6e4b14`） | **`SECTIONVIEW ... [VIEWSCALE <factor>]` 可选剖面视图比例**（lane `sectionviewscale`，26 文件）：语法 `drawtitle_argument.rs`（785 行）：`ANGLE`/`SCALE`/`VIEWSCALE` 任意顺序各至多一次、大小写不敏感；VIEWSCALE 有限 `0<f≤1000`；错误文案更新 `... optionally followed by ANGLE <degrees>, SCALE <factor> and/or VIEWSCALE <factor>; got ...`；`SectionViewInput` 加 `view_scale: Option<f64>`（全部构造点同步）；host `app_drawing_section.rs`（751 行）再校验零写入；复用 `app_drawing_detail_curves::scale_detail_transform`（存储 paper→model：线性 ÷factor、锚点纸张中心不变、`factor==1.0` 逐位返回）；中心 `((right_min+max_x)/2,(min_y+max_y)/2)`；只改 `viewports[1].model_to_paper`；剖面矩形/剖面线/`SECTION_*`/标签/CUTMARK/override/父视口/诊断不变；无 schema/minor/命令 ID/插件/依赖/新诊断码；前端 `section.ts` 第 6 参 viewScale（空省略、合法 ` VIEWSCALE <v>`、非法 null；输出顺序 ANGLE→SCALE→VIEWSCALE）；`SectionPanel.tsx` 可选“视图比例（VIEWSCALE）”输入；i18n 新 2 键 `drawing.section.viewscale`/`viewscale_invalid`（11024→**11026**）；测试新 `section_view_scale.rs` 612 行 6 项（默认/1.0 逐位、2.0/0.5 只改 transform、组合 ANGLE 30 SCALE 2 VIEWSCALE 0.5、非法零写入+1000 接受、undo）+ `cad-ui-core` `section_arguments.rs` 265→421 + `drawing_section_view.rs` 保存重开矩阵用例 + 前端 `section-view-scale-panel.test.ts` 与既有面板/文案/键数测试同步；`AGENTS.md` SECTIONVIEW 句更新（旧固定 45°/父视图未实现描述改为实际 ANGLE/SCALE/CUTMARK/VIEWSCALE）。 |
| （fmt 提交） | 主控修复：`cargo fmt --all`（`section_view_scale.rs` 换行等）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r188-sectionviewscale.md`；本轮无布局/命令 ID 变化，未新增截图探针；`npm test`/`npm run build` 通过。 |

## 2. 本轮用户可见变化

- 剖面视图支持设置视图比例：`SECTIONVIEW x1 y1 x2 y2 VIEWSCALE <倍率>`（倍率 >0 且 ≤1000，默认自动适配；
  可与 `ANGLE`（剖面线角度）、`SCALE`（剖面线间距缩放）任意顺序组合，各至多一次）；`VIEWSCALE 2` 在剖面
  视口内把内容放大 2 倍（围绕剖面视口中心），`0.5` 缩小一半；剖面矩形、剖面线（角度/间距）、`SECTION A-A`
  标签、父视图剖切标记/箭头不变；面板新增可选“视图比例（VIEWSCALE）”输入（留空=自动适配，非法本地提示）；
  保存/重开保留；组 `VIEWSCALE 1` 与省略逐位一致。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked     PASS
cargo test -p cad-app --lib section_view_scale --locked          PASS 6 passed
cargo test -p cad-app --lib section --locked                     PASS 96 passed
cargo test -p cad-ui-core --lib section --locked                 PASS 9 passed
cargo test -p cad-app --test drawing_section_view --locked       PASS 4 passed
cargo test -p cad-app --lib --locked                              PASS 5189 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1579 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6609 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS（vite 构建成功）
python3 scripts/check-i18n.py                                     PASS 11026 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7410 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主、未做真实界面探针，UI 像素/面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、Rust 10-crate clippy/fmt、库测试与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 195 → **196**）；`.ymodel` minor 保持 **97**。

边界：VIEWSCALE 与 `SCALE`（剖面线间距）/`DETAILVIEW SCALE` 均用 1000 上限并共享 `scale_detail_transform` 的 paper→model ÷factor 语义（倍率越大纸面越大）；view 中心取剖面 clip 区域中心（`two_band_split` 布局变动需同步）；大倍率（如 1000）下内容超出视口区域（视口裁剪语义不变、未渲染验证）；`SECTION_*` 副本几何坐标不变只变视口变换；诊断 `drawing.section_created` 消息不含视图比例；`app_drawing_detail.rs` 999 行未动；`app_drawing_section.rs` 751 行；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
