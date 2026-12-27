# 机械设计域 UI / 能力复刻第 180 轮验收（2026-12-27）

本轮 1 条 lane（`detailviewscale`，Rust 语法/payload/宿主 + 前端面板/语法/i18n：`DETAILVIEW ... [SCALE <factor>]` 可选局部视图比例；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `1741cc29a` | **`DETAILVIEW ... [SCALE <factor>]` 可选比例**（lane `detailviewscale`，32 文件）：语法 `drawtitle_argument.rs` 新增 `split_detail_scale`；四边界后可选 `SCALE <factor>`（不区分大小写、恰一有限 `0<f≤1000`；错误 `drawing.detail_argument: DETAILVIEW takes an optional SCALE <factor> with one finite factor greater than 0 and at most 1000; got {text}`；旧边界文案保留并追加 `, optionally followed by SCALE <factor>`；圆边界尾随多余 token 旧宽松接受→现拒绝）；`DetailViewInput` 四变体加 `scale: Option<f64>`（全仓构造点同步）；`app_drawing_detail_curves.rs` 新增 `DETAIL_SCALE_MAX=1000`、`DetailViewInput::SCALE_MAX/scale()`、`detail_scale()`（宿主再校验，非法 `drawing.detail_argument` 零写入）、`scale_detail_transform()`、`detail_fit_transform()`；**变换按实际存储约定**（`model_to_paper` 实为 paper→model）：纸面放大 f 倍 → 存储线性块 `M' = M/f`，锚点 `T(center)` 不变、`T' = T(c) − M'·c`；中心 c = 详情视口 clip 纸张中心；`None`/`Some(1.0)` 与历史 `fit_transform` 逐位一致；只改 `viewports[1].model_to_paper`，clip/override/父视口/`DETAIL_`/`DETAILMARK_`/标签/诊断不变；无 schema/minor/命令 ID/插件/依赖/新诊断码；前端 `detail.ts` 新增 `DETAIL_SCALE_MAX`、`detailScale`，三 helper 加可选 `scale` 末参；`DetailPanel.tsx` 新增“比例（SCALE）”输入（空=自动适配；非法本地 `drawing.detail_panel.scale_invalid`）；i18n 新 2 键 `drawing.detail_panel.scale`/`drawing.detail_panel.scale_invalid`（11014→**11016**）；`pending-copy.test.ts` TOTAL_KEYS 11016；测试新 `crates/cad-app/src/tests/drawing/detail_scale.rs` 473 行 8 项 + `tests/drawing_detail_view.rs` 保存/重开矩阵用例 + `cad-ui-core` `detail_arguments.rs` 3 项（四形式 SCALE 精确、20 种非法拒绝、sheet gate）+ 前端 `detail-scale.test.ts` 与既有面板/文案测试同步；`AGENTS.md` DETAILVIEW 句补 SCALE 说明。 |
| `ccc79820b` | 主控修复：`app_drawing_detail.rs` 恢复 `fit_transform` 导入（lane 在替换详情调用时删了导入，父视口两处仍用）；`split_detail_scale` 返回类型生命周期 `&'a [&'a str]`（E0106）；`detail_scale.rs` 未用变量改 `_min_x`；clippy `needless_range_loop`（缩放循环改 `&mut matrix[..2]`）；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r180-detailviewscale.md`；本轮无布局/命令 ID 变化，未新增截图探针；`npm test`/`npm run build` 通过。 |

## 2. 本轮用户可见变化

- 局部放大视图支持指定比例：`DETAILVIEW <边界> SCALE <倍率>`（边界可为圆、`RECT`、`POLY`、`ELLIPSE`；
  倍率必须 >0 且 ≤1000，默认自动适配）；`SCALE 2` 在图纸视口内把内容放大 2 倍（围绕详情视口中心），
  `0.5` 缩小一半；视口裁剪边界、父视图标记、标签、`DETAIL_` 层几何坐标不变；面板新增可选“比例
  （SCALE）”输入（留空=自动适配，非法本地提示）；保存/重开保留比例；组 `SCALE 2` 与 `SCALE 1`
  及旧形式（省略）逐位一致；带 `SCALE` 的四种边界均可经命令行执行（面板只覆盖圆/矩形/多边形）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked     PASS
cargo test -p cad-app --lib detail --locked                      PASS 69 passed（修复后）
cargo test -p cad-app --lib detail_scale --locked                PASS 6 passed
cargo test -p cad-app --test drawing_detail_view --locked        PASS 6 passed
cargo test -p cad-ui-core --lib detail --locked                  PASS 12 passed
cargo test -p cad-app --lib --locked                              PASS 5144 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1576 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                       PASS
(cd apps/desktop-ui && npm test)                                 PASS 6595 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                            PASS（vite 构建成功）
python3 scripts/check-i18n.py                                    PASS 11016 keys, 2 catalogs
python3 scripts/check-file-size.py                               PASS 7402 files, limit 1000
python3 scripts/check-file-naming.py                             PASS
python3 scripts/check-command-docs.py                            PASS 0 mismatches
python3 scripts/check-architecture.py                            PASS 42 packages
python3 scripts/check-fixture-manifest.py                        PASS 50 fixtures
```

未运行：`cargo build -p app-linux`/宿主探针截图（前端已构建，但未重建宿主、未做真实界面探针，UI 像素/面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、Rust 10-crate clippy/fmt、库测试与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 189 → **190**）；`.ymodel` minor 保持 **97**。

边界：比例只作用于详情视口（`viewports[1].model_to_paper` 存储的 paper→model 变换线性块 ÷ factor，锚点纸张中心；与 `DRAWVIEW ... SCALE` 的 `fit_transform_scaled` 方向一致：倍率越大纸面越大）；`SCALE` 只能在边界 token 之后、恰一次；椭圆带 `SCALE` 仅命令行（面板原本无椭圆输入）；圆边界尾随多余 token 旧宽松接受→现拒绝（收紧）；`factor == 1.0` 特判逐位相等，其他值经浮点除以 factor；大倍率（如 1000）下内容超出视口区域（视口裁剪语义不变，未见渲染层像素验证）；`detail_created` 消息不含比例；`app_drawing_detail.rs` 996 行（接近上限）；`app_drawing_detail_curves.rs` 增加 helpers；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
