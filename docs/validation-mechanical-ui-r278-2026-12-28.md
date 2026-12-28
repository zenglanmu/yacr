# 机械设计域 UI / 能力复刻第 278 轮验收（2026-12-28）

本轮 1 条前端 lane（`markuprevcloud`：工程图 Markup 页签补入修订云/修订云特性两个真实共享基座命令按钮）+ 主控真实宿主 Markup 页签截图证据（项目自带设施，host 重建嵌入最新 dist）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `2f66a71fe` | **Markup 修订云按钮**（8 文件）：`ribbon.ts` 579 行在 Markup panel 新增 `mechanical.markup.revcloud`（`REVCLOUD`，labelKey `draw.kind.revcloud`，hintKey `draw.kind.revcloud.hint`）与 `mechanical.markup.revcloud_properties`（`REVCLOUDPROPERTIES`，labelKey `draw.kind.revcloudproperties`，hintKey `draw.kind.revcloudproperties.hint`）；Markup 12→14 行；Help 175→177、explicit 35→37、visible 45→47；`mechanical-markup-layout-tabs.test.ts` 471 行（新 gating/共享基座测试）；`AGENTS.md`。 |
| 主控证据 | 重建 debug host（嵌入 r278 dist）后用 `scripts/capture-full.sh --no-build` + Weston headless 打开 `drawing-mechanical.ymodel`，probe 点 Markup 页签读回 14 行并截图 `r278-markup-revcloud.png`（1600×931，110201 bytes）。 |
| 本轮验证 | 本文件 + lane 验证文档；无 Rust/i18n 键数改动；测试/构建/门禁全通过。 |

## 2. 本轮用户可见变化

- 工程图 Markup（标记）页签新增 **修订云线**（`REVCLOUD`）与 **修订云线特性**（`REVCLOUDPROPERTIES`）两个按钮：
  前者在选中一条路径或命令行坐标形式下生成修订云，后者报告/设置会话弧长；两者复用既有共享基座命令与提示，
  无占位按钮。Markup 页签现在共 14 个按钮。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)                                   PASS 6833 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11123 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7560 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
# 真实宿主截图证据（项目工具，Weston headless 1600×1000，CPU adapter）
scripts/capture-full.sh --dwg docs/evidence/mechanical-ui-r96-2026-12-26/drawing-mechanical.ymodel \
  --out docs/evidence/mechanical-ui-r278-2026-12-29/r278-markup-revcloud.png --at 22 --timeout 900 --no-build
PASS  r278-markup-revcloud.png 1600×931 / 110201 bytes（日志 rows 14 行含修订云线/修订云线特性、error=no error）
```

未运行：Rust 测试/clippy/fmt/check（本轮无 Rust 改动，沿用 r277 的 cad-app 5596 / cad-ui-core 1657 / clippy 基线）；其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试/构建（含 tsc）、门禁与项目截图基础设施采集的真实宿主截图（Weston headless + CPU adapter，WebView 真实 IPC/DOM 读回）；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。截图仅证明 Markup 页签激活、14 个按钮 DOM 可见（经模型查看确认），不作逐像素/性能结论。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 285 → **286**：Markup 修订云/修订云特性按钮）；`.ymodel` minor 保持 **99**；无 schema 变更；i18n 保持 11123。

边界：`REVCLOUD` 是既有共享基座命令，裸按钮仍要求恰选 1 条路径（无选择时本地禁用并提示 `draw.kind.revcloud.hint`；坐标形式走命令行放宽）；`REVCLOUDPROPERTIES` 文档作用域、无文档 `plot.no_document`；两命令的完整实现/calligraphy 未支持边界沿用既有文档（REVCLOUD Object 模式接受开放/闭合多段线、圆、椭圆、样条；Calligraphy 不支持；REVCLOUDPROPERTIES 会话弧长令牌默认 15）；Help Center 条目 175→177（新增 2 个首次 command），explicit 35→37、visible 45→47，candidates 140/backed 10/missing 130 不变；`ribbon.ts` 579、`mechanical-markup-layout-tabs.test.ts` 471、`mechanical-help-center.test.ts` 584、`mechanical-help-simplified.test.ts` 308、`mechanical-help-center-fallback.test.ts` 249、`mechanical-simplified-commandmanager.test.ts` 869；Markup 页签截图仅覆盖 drawing 上下文；未做 DOM 像素对比。
