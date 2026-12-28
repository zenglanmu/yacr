# 机械设计域 UI / 能力复刻第 277 轮验收（2026-12-28）

本轮 1 条代码 lane（`viewfive`：`DRAWVIEW` 同一图纸侧视图上限 3→4，共 5 个 viewport）+ 主控真实宿主 Symbols 面板截图证据（项目自带 `scripts/capture-full.sh`，Boloon 大小输入 TIGHT 读回）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `a34faa943` | **DRAWVIEW 四侧视图/五 viewport**（7 文件）：`frame.rs` 417 行 `projected_view_clips` 5-view 三带（A4 side2 (160,152)-(277,190)、side3 (160,106)-(277,144)、side4 (160,60)-(277,98)）；`app_drawing_view_more.rs` 360 行 `MAX_VIEWPORTS` 5、新 view_limit 文案；`drawview_multiple.rs` 646 行旧 4th-side 拒绝改为 5th-side；新 `drawview_five.rs` 687 行 6 项；`tests/drawing/mod.rs` 756 行；`AGENTS.md`。 |
| 主控修复 | `drawview_five.rs` 旋转线段端点顺序容差；undo 回 1 视图时 `VIEW_TOP` 已移除，条件断言；`cargo fmt --all`；lane 文档追加主控验证节。 |
| 主控证据 | `scripts/capture-full.sh --no-build` + Weston headless 打开 `drawing-mechanical.ymodel`，probe 点 Markup → 工程图符号打开 Symbols 面板，读回 `sizeInput=true`/`sizeValue="TIGHT"`/error=no error；产出 `r277-symbols.png`（1600×931，151288 bytes）与日志。 |
| 本轮验证 | 本文件 + lane 验证文档；无前端/i18n 改动。 |

## 2. 本轮用户可见变化

- 同一张工程图图纸现在可以放最多 **4 个投影侧视图**（加上顶视图共 5 个视图）：第 4 个侧视图放在右列下半区，
  右列按 8 mm 间隔分成三条带（第二、第三、第四侧视图），已有视图按各自原比例重新适配；第 5 个侧视图会明确提示
  上限。原有 2/3/4 视图布局完全不变，剖视/局部视图/标准三视图的既有视图限制保持不变。
- 真实宿主截图确认：Markup → 工程图符号面板显示 X/Y、序号项目、形状、引线 X/Y、“气泡大小（TIGHT 或 mm，可选）”
  （输入 TIGHT 已读回）、插入零件序号按钮。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                      PASS
cargo test -p cad-app --lib drawview --locked                      PASS 81 passed
cargo test -p cad-app --lib model_items --locked                   PASS 63 passed
cargo test -p cad-app --lib --locked                               PASS 5596 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1657 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
python3 scripts/check-i18n.py                                      PASS 11123 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7559 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
# 真实宿主截图证据（项目工具，Weston headless 1600×1000，CPU adapter）
scripts/capture-full.sh --dwg docs/evidence/mechanical-ui-r96-2026-12-26/drawing-mechanical.ymodel \
  --out docs/evidence/mechanical-ui-r277-2026-12-29/r277-symbols.png --at 24 --timeout 900 --no-build
PASS  r277-symbols.png 1600×931 / 151288 bytes（日志：symbolsButton=true、sizeInput=true、sizeValue=TIGHT、error=no error）
```

未运行：前端 `npm test`/`npm run build`（本轮无前端/i18n 改动，沿用 r276 的 6832 / build OK 基线）；其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；host 重建（r277 仅后端 DRAWVIEW 改动，截图用前端 dist 已含 r276 Symbols 面板；host 已在 r277 开始前用 r276 dist 重建）；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与项目截图基础设施采集的真实宿主截图（Weston headless + CPU adapter，WebView 真实 IPC/DOM 读回）；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。截图仅证明窗口写出 PNG、Symbols 面板打开、气泡大小输入存在且 TIGHT 读回（经模型查看确认），不作逐像素/性能结论。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 284 → **285**：DRAWVIEW 最多 4 个侧视图）；`.ymodel` minor 保持 **99**；无 schema 变更；i18n 保持 11123。

边界：`DRAWVIEW` 5-view 布局仅 A4 三带采用本轮固定坐标（top/front 左列旧值；右列 3 带 38mm + 8mm gutter，随图纸缩放；非 A4 5-view 无精确断言，沿用旧 A3 两带/详情带测试）；旧 2/3/4 view bands/几何/诊断/旧测试逐字保持；第 5 个侧视图 `drawing.view_limit` 新文案；追加时既有视图按原 SCALE 重 fit 到新带；第四 side 支持 `ROTATE`/`SCALE`；`DRAWVIEW STANDARD` 仍 3 视图且第 5 视图后旧 `drawing.view_limit`；`SECTIONVIEW >2` 仍 `drawn.section_limit`、`DETAILVIEW >=3` 仍 `drawing.detail_limit`；混有 SECTION/DETAIL viewport 的图纸追加 DRAWVIEW 仍旧 `drawing.view_limit`；`app_drawing_view_more.rs` 360 行、`frame.rs` 417、`drawview_five.rs` 687、`drawview_multiple.rs` 646、`tests/drawing/mod.rs` 756、`app_drawing_view.rs` 947（未改）；Symbols 面板截图仅覆盖 drawing 上下文 Markup → 工程图符号（Boloon 大小输入），未覆盖 Note 面板/孔面板/新气泡图形（无截图）。
