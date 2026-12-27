# 机械设计域 UI / 能力复刻第 229 轮验收（2026-12-28）

本轮 1 条 lane（`drawviewiso`，Rust + 前端：`DRAWVIEW ISO` 等轴测投影视图 + View Palette/ribbon 入口；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `4671f2080`） | **DRAWVIEW ISO**（17 文件）：`drawview_argument` 接受 `ISO`；`projection_rotation("ISO")` 等轴测正交 det=+1 矩阵（X→(1/√2,1/√6)、Y→(−1/√2,1/√6)、Z→(0,−2/√6)）；`VIEW_TOP`/`VIEW_ISO` 层 + 第二右带 viewport；圆/圆弧精确投影为椭圆/椭圆弧（ratio=1/√3），精确体 box 12 边；SCALE 仅缩放第二视口；前端 `isDrawViewArgument` 7 方向、`view-palette.ts` `view.iso` tile（复用 `view.standard.isometric` 与 `viewIsometric` 图标）、`ribbon.ts` `mechanical.projected_iso`；无新命令 ID/schema/minor/i18n 键（11083）；新 `cad-app/src/tests/drawing/view_iso.rs` 388 行 6 项、`view_curves_helpers.rs` ISO 分支、cad-ui-core 语法矩阵、前端 `view-palette`/`drawing-view-palette`/`argument-bom`/`mechanical-help-*` 测试同步（help entries 165→166 等）；`AGENTS.md` DRAWVIEW/View Palette 句更新。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r229-drawviewiso.md`；本轮无截图探针（新增方向已有 Rust/前端测试覆盖）。 |

## 2. 本轮用户可见变化

- 工程图“投影视图/视图调色板/Drawing 选项卡”新增**等轴测**入口：点击视调色板“等轴测”或 Drawing 视图组
  的等轴测按钮（或在命令行输入 `DRAWVIEW ISO [SCALE <factor>]`）会在当前图纸右侧生成等轴测投影视
  图（`VIEW_ISO` 图层）：模型三轴按等轴测缩短（√(2/3)），圆/圆弧显示为精确椭圆/椭圆弧；与其它方向
  一样为静态投影视图（无关联更新/无隐藏线消除）；原前/后/左/右/俯/仰视与标准三视图不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked        PASS
cargo test -p cad-ui-core --lib draw --locked                       PASS 78 passed
cargo test -p cad-app --lib view --locked                           PASS 585 passed
cargo test -p cad-app --lib --locked                                PASS 5353 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                            PASS 1608 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                          PASS
(cd apps/desktop-ui && npm test)                                    PASS 6752 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                               PASS
python3 scripts/check-i18n.py                                       PASS 11083 keys, 2 catalogs
python3 scripts/check-file-size.py                                  PASS 7476 files, limit 1000
python3 scripts/check-file-naming.py                                PASS
python3 scripts/check-command-docs.py                               PASS 0 mismatches
python3 scripts/check-architecture.py                               PASS 42 packages
```

未运行：Rust 其他 crate 全量（本轮无改动，沿用上一轮 403/608/72/712/744 基线等）；`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主，UI 观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与前端测试/构建；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 234 → **235**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：ISO 为静态投影副本（无关联更新/无隐藏线消除），复用每张图纸“第二个 viewport”限制（已有额外视图时 `drawing.view_limit` 拒绝）；只接受 `ISO` 词（不接 `ISOMETRIC` 别名）；`drawing.view_unsupported` 消息更新含 ISO（旧测试同步）；`VIEW_ISO` 层名同其它方向；Box/圆/圆弧测试为手工/合成几何；`app_drawing_view.rs` 921 行、`drawtitle_argument.rs` 839 行、`view_iso.rs` 388 行、`view_curves_helpers.rs` 390 行、`argument-bom-grammar.ts` 552 行、`view-palette.ts` 86 行、`ribbon.ts` 519 行、`argument-bom.test.ts` 434 行、`mechanical-help-center.test.ts` **989 行**（接近 1000）、`mechanical-simplified-commandmanager.test.ts` 857 行；`app_drawing_detail.rs` 998 行、`argument-commands.ts` 999 行未动；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
