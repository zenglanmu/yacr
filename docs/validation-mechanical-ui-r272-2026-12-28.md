# 机械设计域 UI / 能力复刻第 272 轮验收（2026-12-28）

本轮 2 条并行 lane（`detailletter`：DETAILVIEW 同 sheet 多局部视图字母 A/B 递增；`helptest`：纯拆分 help-center 测试文件）+ 主控真实宿主 Markup 页签截图证据（项目自带 `scripts/capture-full.sh`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `bb7489381` | **DETAILVIEW 字母递增**（5 文件）：`app_drawing_detail.rs` 785→817 行新增 `next_detail_letter`（本 sheet 可见未冻结 `DETAIL_` 层数 → A/B）；第二 detail 标签 `DETAIL B`/父标记 `B`，第一个 `DETAIL A`/`A` 逐字保持；>25 字母 `drawing.detail_letter` 零写入；`viewports >= 3` 仍 `drawing.detail_limit`；新 `detail_letters.rs` 309 行 4 项；`tests/drawing/mod.rs` 744 行；`AGENTS.md`。 |
| `1f8dd795d` | **help-center 测试拆分**：`mechanical-help-center.test.ts` 989→584 行（7 tests）；新 `mechanical-help-center-fallback.test.ts` 248 行（2 tests）；新 `mechanical-help-center-dialog.test.ts` 266 行（4 tests）；13 tests 逐字保留、assert 286 不变。 |
| 主控证据 | 项目内 `scripts/capture-full.sh --no-build` + Weston headless 打开 `drawing-mechanical.ymodel`，probe 点击 Markup 页签并读回 host；产出 `r272-markup.png`（1600×931，108091 bytes）与日志（tabs 7、markupTab=true、12 行、error=no error）。 |
| 本轮验证 | 本文件 + 两条 lane 验证文档；主控合并后 fmt/测试/门禁全部通过。 |

## 2. 本轮用户可见变化

- 同一张图纸可放最多 2 个局部视图（`DETAILVIEW`，3 个 viewport 上限不变）：第一个仍是 `DETAIL A`（父视图标记 `A`），
  第二个现在自动变为 `DETAIL B`（父标记 `B`），不再重复 `DETAIL A`；另一张图纸重新从 A 开始。字母按本 sheet 上可见的
  `DETAIL_` 图层数递增（最多 26 个字母，用尽具名拒绝且不写入）。
- Markup 页签真实宿主截图确认：顶部“标记”页签激活时显示 12 个按钮（工程图符号、图纸注释、零件序号、基准要素、
  几何公差、表面粗糙度、孔标注、焊接符号、智能尺寸、模型项目、中心标记、中心线）。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                      PASS
cargo test -p cad-app --lib detail --locked                        PASS 117 passed
cargo test -p cad-app --lib --locked                               PASS 5545 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1637 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
(cd apps/desktop-ui && npm test)                                   PASS 6801 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11115 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7537 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
# 真实宿主截图证据（项目工具，Weston headless 1600×1000，CPU adapter）
scripts/capture-full.sh --dwg docs/evidence/mechanical-ui-r96-2026-12-26/drawing-mechanical.ymodel \
  --out docs/evidence/mechanical-ui-r272-2026-12-28/r272-markup.png --at 22 --timeout 900 --no-build
PASS  r272-markup.png 1600×931 / 108091 bytes（日志：markupTab=true、12 行、error=no error）
```

未运行：其他 crate 全量（沿用上一轮 clippy/各基线）；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；host 重建（沿用 r270 debug 二进制含当前 frontend dist）；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、前端测试/构建、门禁与项目截图基础设施采集的真实宿主截图（Weston headless + CPU adapter，WebView 真实 IPC/DOM 读回）；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。截图仅证明窗口写出 PNG、Markup 页签激活与 12 个按钮 DOM 可见（经模型查看确认），不作逐像素/性能结论。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 277 → **278**）；`.ymodel` minor 保持 **99**；无 schema 变更；i18n 保持 11115。

边界：DETAILVIEW 字母按本 sheet 上名称 `DETAIL_*` 且至少一个 viewport 未冻结的图层数决定（用户自建可见 `DETAIL_*` 层会参与计数，与 section 可见性检查同款设计选择）；最多 26 个字母，用尽 `drawing.detail_letter`；view 上限仍 3（本 sheet 最多 2 个 detail）；第二个 detail 的旧诊断文案仍写历史 `A label` 文字（保持旧测试逐字不变，与实际 B 标签不一致，已在 lane 文档记录）；`DETAILMARK_<n>` 层名中的数字仍是层 id，不是字母；`app_drawing_detail.rs` **817 行**、`detail_letters.rs` 309 行；Markup 页签截图仅覆盖 drawing 上下文；Help Center 测试拆分后 helper 在 fallback 文件内重复（后续改动需两处同步）；`mechanical-help-center.test.ts` 584、`fallback` 248、`dialog` 266；`mechanical-help-center.test.ts` 已不再接近上限。
