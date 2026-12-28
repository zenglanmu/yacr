# 机械设计域 UI / 能力复刻第 236 轮验收（2026-12-28）

本轮 1 条 lane（`papercentermark`，Rust + 前端 + i18n：图纸空间 `CENTERMARK`/`CENTERLINE` + Drawing 功能区按钮 + 提示文案更新；worktree 隔离，完成后清理），主控合并、fmt、移除不可达测试并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `222928464`） | **纸面中心标记/中心线**（18 文件）：新 `app_extended_edit4/paper_center.rs` 297 行；`insert_similarity_tolerance.rs` 334→350 行按 active_space 分支；纸面 layer 0/Space Paper/draw_order 805/z=0/一步撤销；`centermark.paper_space`/`centerline.paper_space` 新错误码；模型分支不变；`ribbon.ts` 519→521 行加 2 按钮；i18n +2 键（11093→11095）+ 过时 hint 更新；新测试 `paper_center_mark_line.rs`（移除不可达夹具后约 650 行 9 项）；help-center 等计数同步（entries 166→168、candidates 131→133、hidden 122→124）；`AGENTS.md`。 |
| 主控修复 | `cargo fmt --all`；移除 `paper_center_commands_require_layer_zero_on_the_sheet` 测试及 `sheet_without_layer_zero` 夹具（builder `finish()` 校验有效文档必须有 layer 0，夹具在构建时 panic；`drawing.missing_layer` 为防御性不可达门，代码保留）；lane 验证文档追加修正节。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r236-papercentermark.md`；本轮无截图探针（几何/消息由测试钉住）。 |

## 2. 本轮用户可见变化

- 激活图纸（Paper）时，工程图功能区新增“中心标记”“中心线”按钮，且 `CENTERMARK`/`CENTERLINE` 命令可直接
  作用于图纸上的对象：
  - `CENTERMARK`：选中纸面 CIRCLE/ARC（如投影视图圆/圆弧），在每个圆心写两条交叉纸面线；默认臂长 =
    半径的 10%，可用 `CENTERMARK ARM <distance>` 或 `CENTERMARK <factor>x`；写入图层 0、纸面空间。
  - `CENTERLINE`：选中两条平行纸面 LINE，写中间纸面线（覆盖投影重叠段），可用
    `CENTERLINE EXTENSION <d> GAP <d>`。
  - 在图纸中误选模型空间对象（或其它图纸对象）会明确拒绝并点名实体，不写入；模型空间下这两条命令
    行为与之前完全一致；两者均为静态标注、一次事务/一步撤销。
- 提示文案同步：中心标记提示说明 `ARM`/`<factor>x` 选项与“模型/图纸空间均可用”；中心线提示说明
  `EXTENSION`/`GAP` 选项与“模型/图纸空间均可用”；不再写“暂不支持”。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked        PASS
cargo test -p cad-app --lib centermark --locked                     PASS 18 passed
cargo test -p cad-app --lib centerline --locked                     PASS 18 passed
cargo test -p cad-app --lib paper_center --locked                   PASS 9 passed
cargo test -p cad-app --lib --locked                                PASS 5394 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                            PASS 1611 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                          PASS
(cd apps/desktop-ui && npm test)                                    PASS 6758 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                               PASS
python3 scripts/check-i18n.py                                       PASS 11095 keys, 2 catalogs
python3 scripts/check-file-size.py                                  PASS 7484 files, limit 1000
python3 scripts/check-file-naming.py                                PASS
python3 scripts/check-command-docs.py                               PASS 0 mismatches
python3 scripts/check-architecture.py                               PASS 42 packages
```

未运行：Rust 其他 crate 全量（本轮无改动，沿用上一轮 403/608/72/712/744 等基线）；`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主，UI 观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与前端测试/构建；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控修正节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 241 → **242**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：纸面 CENTERMARK/CENTERLINE 为静态标注（不关联更新/无中心线符号库）；只处理纸面 CIRCLE/ARC 与两条平行纸面 LINE（其余按名拒绝）；`drawing.missing_layer` 分支在有效文档中不可达（builder 校验要求 layer 0 存在），保留为防御性；模型空间分支/消息/选项逐字不变；`CENTERMARK`/`CENTERLINE` 仍为共享基座命令（非 mechanical 专属，跨域过滤按现有 `command-domains`）；前端 ribbon 两按钮无 hintKey（help-center 候选计数 131→133/hidden 122→124/entries 166→168 已同步）；`app_extended_edit4/paper_center.rs` 297 行、`insert_similarity_tolerance.rs` 350 行、`paper_center_mark_line.rs` 约 650 行、`ribbon.ts` 521 行、`mechanical-help-center.test.ts` 989 行；`app_drawing_detail.rs` 998 行、`argument-commands.ts` 999 行、`mechanical-hole.test.ts` 992 行未动；无渲染/像素验证。
