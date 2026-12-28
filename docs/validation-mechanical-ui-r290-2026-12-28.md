# 机械设计域 UI / 能力复刻第 290 轮验收（2026-12-28）

本轮 1 条后端 lane：`viewletterscope`（DETAILVIEW/SECTIONVIEW 字母计数只统计被对应视口拥有的复制图层，用户自建同前缀层不再影响字母或 `drawing.section_exists`）；主控另采集真实宿主 Drawing 页签剖面视图按钮打开 Section 面板（图案 ANSI32）截图证据。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `ba3155668` | **视图字母归属修复**（8 文件）：新 `app_drawing_view_letter_scope.rs` **140 行**（计数辅助：名 `PREFIX_<layer.id>`、全局可见、恰在一个非 index0 视口未冻结、配对 marker 存在）；`app_drawing_detail.rs` 817→**794**、`app_drawing_section.rs` 836→**816** 改用 helper（section 的 `drawing.section_exists` 同步）；`lib.rs` 注册；新 host `view_letter_scope.rs` **992**（7 项）；`tests/drawing/mod.rs` 注册；`detail_letters.rs`/`section_letters.rs` 仅注释；`AGENTS.md`。 |
| 主控修复 | `view_letter_scope.rs` clippy `get().is_none()`→`!contains_key()`；`cargo fmt --all`；lane 文档追加主控验证节。 |
| 主控证据 | `scripts/capture-full.sh --no-build` + Weston headless，probe 点 Drawing → 剖面视图；读回 `sectionButton=true`、pattern options 默认/ANSI31/ANSI32/ANSI37、`patternValue=ANSI32`、error=no error；产出 `r290-section-panel.png`（1600×931，149575 bytes）。 |
| 本轮验证 | 本文件 + lane 验证文档；无 i18n/前端改动；Rust 测试/clippy/fmt/门禁全通过。 |

## 2. 本轮用户可见变化

- 工程图局部视图/剖视图的自动字母现在只统计由视图命令真正创建并绑定到对应视口的复制图层：用户自建的同前缀可见图层（例如 `DETAIL_99`、`SECTION_99`）不再让下一个局部/剖视变成 B/C，也不会误报“该图纸已有剖视图”。真实视图序列 A、B、…、跨图纸 A-A/B-B 与 26 字母上限行为不变。
- 真实宿主截图确认：Drawing 页签新增的 **剖面视图** 按钮可打开 Section 面板，面板含剖面线图案下拉（默认/ANSI31/ANSI32/ANSI37），选择 ANSI32 读回成功；同一截图也显示 **局部视图** 按钮已出现在 Drawing 页签。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                                   PASS
cargo test -p cad-app --lib view_letter_scope --locked                          PASS 7 passed
cargo test -p cad-app --lib detail --locked                                     PASS 121 passed
cargo test -p cad-app --lib section --locked                                    PASS 123 passed
cargo test -p cad-app --lib --locked                                            PASS 5663 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                                        PASS 1662 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                                      PASS
python3 scripts/check-i18n.py                                                   PASS 11127 keys, 2 catalogs
python3 scripts/check-file-size.py                                              PASS 7589 files, limit 1000
python3 scripts/check-file-naming.py                                            PASS
python3 scripts/check-command-docs.py                                           PASS 0 mismatches
python3 scripts/check-architecture.py                                           PASS 42 packages
# 真实宿主截图证据（项目工具，Weston headless 1600×1000，CPU adapter）
scripts/capture-full.sh --dwg docs/evidence/mechanical-ui-r96-2026-12-26/drawing-mechanical.ymodel \
  --out docs/evidence/mechanical-ui-r290-2026-12-29/r290-section-panel.png --at 24 --timeout 900 --no-build
PASS  r290-section-panel.png 1600×931 / 149575 bytes（sectionButton=true、patternSelect=true、4 options、ANSI32 readback、error=no error）
```

未运行：前端 `npm test`/`npm run build`（本轮无前端/i18n 改动，沿用 r289 的 6849 / build OK 基线）；其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、门禁与项目截图基础设施采集的真实宿主截图（Weston headless + CPU adapter，WebView 真实 IPC/DOM 读回）；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。截图仅证明 Drawing 页签按钮、Section 面板打开与图案下拉 ANSI32 读回（经模型查看确认），不作逐像素/性能结论。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 296 → **297**：视图字母归属修复）；`.ymodel` minor 保持 **101**；无 schema/i18n 变更（11127）。

边界：字母判定依赖生成命名 `DETAIL_<layer.id>`/`SECTION_<layer.id>`、全局可见、恰在一个非 index 0 视口未冻结且该视口冻结配对 marker（`DETAILMARK_<id+1>`/`CUTMARK_<id+1>` 且存在）；手工删除 marker 层或改 overrides 会改变计数范围；极端手工 override（用户层仅留在 section viewport）可能被视为拥有层；`index==0` 基础视口排除依赖当前布局顺序（真实视图永远追加；未来移动/删除基础视口命令需复核）；正常命令流字母/26 上限/文案/诊断/层 id/名称分配/几何不变；`app_drawing_view_letter_scope.rs` 140、`app_drawing_detail.rs` 794、`app_drawing_section.rs` 816、`view_letter_scope.rs` 992；Section 面板截图显示 X1/Y1/X2/Y2、剖面线角度、剖面线缩放、视图比例、剖面线图案=ANSI32、创建剖面视图按钮；本轮无前端改动。
