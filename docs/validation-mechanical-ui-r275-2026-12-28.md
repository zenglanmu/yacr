# 机械设计域 UI / 能力复刻第 275 轮验收（2026-12-28）

本轮 2 条并行 lane：`noteborderstyle`（`DRAWNOTE` BORDER 样式 `BOX|CIRCLE|TRIANGLE|HEXAGON|DIAMOND|PENTAGON` + Note 面板）与 `interferencehidden`（`INTERFERENCECHECK [IGNOREHIDDEN]` 官方忽略隐藏本体/零部件选项）；worktree 隔离、分别提交，主控合并、修复编译/几何/测试期望/fmt 并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `718cc5da2` | **DRAWNOTE 边框样式**（36 文件）：`drawnote_argument.rs` 297 行解析 `BORDER [SHAPE]`；`app_drawing_note.rs` 602 行写 BOX 旧 4 LINE / CIRCLE ELLIPSE / TRIANGLE/DIAMOND/HEXAGON/PENTAGON 闭合 LINE，ANGLE 绕原点旋转；Note 面板新增边框样式下拉（联动边框复选框）；`note.ts` 92 行第 11 参；`argument-bom-grammar.ts` 649 行；i18n +1 → **11122**（复用 balloon shape 标签）；新测试 host 669 + ui-core 197 + 前端 168 行；`AGENTS.md`。 |
| `6bd5a505c` | **INTERFERENCECHECK IGNOREHIDDEN**（22 文件）：`CommandPayload::InterferenceCheck { ignore_hidden }`（`command_payload.rs` 正好 1000 行）；新 `interference_argument.rs` 44 行语法；`app_interference.rs` 710 行隐藏判定与过滤（图层不可见或 `hidden_entities`；先旧校验后过滤，剩余 2..8；裸 None 旧行为不变）；前端 argument 行（参数命令 327→328）；i18n hint 更新（键数不变）；新测试 host 497 + ui-core 130 + 前端 94 行；旧 payload 构造 11+11+2 处同步；`AGENTS.md`。 |
| 主控修复 | `interferencecheck_argument` `pub(crate)`；CIRCLE 边框用边框矩形 `box_width` 计算椭圆长半轴/ratio（原误用未含 padding 的文本 width）；干扰测试过滤诊断期望 2 bounds+1 volume；前端旧断言同步（11 参/`setBorderShape(next)`/11122）；`snap_grid` selector 列表补 INTERFERENCECHECK；`cargo fmt --all`；lane 文档追加主控验证节。 |
| 本轮验证 | 本文件 + 两条 lane 验证文档；本轮无截图（Note 面板新样式下拉/Interference 选项为文本级验证，下一轮可补真实截图）。 |

## 2. 本轮用户可见变化

- 注释（`DRAWNOTE`）的边框不再只有矩形：`BORDER CIRCLE` 画椭圆边框（贴合文本边框包围盒）、`BORDER TRIANGLE`、
  `BORDER DIAMOND`、`BORDER HEXAGON`、`BORDER PENTAGON` 画对应封闭轮廓，`BORDER`/`BORDER BOX` 仍是旧矩形；
  旋转角度、对齐、内边距、高度、引线均可组合；Note 面板新增“边框样式”下拉（选择样式自动勾选边框）。
- 装配体干涉检查新增可选 `IGNOREHIDDEN`：`INTERFERENCECHECK IGNOREHIDDEN` 会先按旧规则校验，再跳过隐藏的
  本体/网格（图层不可见或通过 HIDEOBJECTS/ISOLATEOBJECTS 隐藏），对剩余可见本体应用 2–8 限制并报告；裸
  `INTERFERENCECHECK` 行为完全不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked       PASS
cargo test -p cad-app --lib interference --locked                  PASS 28 passed
cargo test -p cad-ui-core --lib interference --locked              PASS 3 passed
cargo test -p cad-app --lib drawnote --locked                      PASS 44 passed
cargo test -p cad-ui-core --lib note --locked                      PASS 28 passed
cargo test -p cad-app --lib --locked                               PASS 5579 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1653 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
(cd apps/desktop-ui && npm test)                                   PASS 6825 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11122 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7554 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：其他 crate 全量（沿用上一轮 clippy/各基线）；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；`cargo build -p app-linux`/宿主探针截图；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、前端测试/构建与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 281 → **283**：DRAWNOTE 边框形状 + INTERFERENCECHECK IGNOREHIDDEN）；`.ymodel` minor 保持 **99**；无 schema 变更；i18n 11121 → **11122**；参数命令选择器 327 → **328**。

边界：`BORDER` 后首个 token 为 6 样式名之一（大小写不敏感）才作为样式；`BORDER 35 200` 仍旧矩形；`BORDER FOO` 等未知 token 保留旧 `drawing.note_position` 错误；`BORDER BOX` 与缺省几何/诊断逐字相同；CIRCLE 用 `SemanticGeometry::Ellipse`（长半轴取实际较长边，包围盒=边框矩形，ratio∈(0,1]），不是 CALayer 圆；多边形顶点为本轮确定性定义（非官方逐像素坐标）；所有形状随 ANGLE 绕注释原点 `(x,y)` 旋转，LEADER/箭头不变；`border=false` 时 border_shape 无效果；前端 helper 第 11 参 `borderShape`（空/box 输出旧 `BORDER`；非 box 输出 `BORDER <UPPER>`；border=false 却给样式返回 null）；Note 面板样式与边框联动（选样式自动勾选、取消清空）；`INTERFERENCECHECK [IGNOREHIDDEN]`：隐藏定义仅图层表不可见 + `session.hidden_entities`（不处理临时 layer_overrides/装配组件可见性）；先旧校验后过滤隐藏 body/mesh，剩余 2..8；隐藏非 body 仍报旧错（not_solid 等）；自动收集裸仍不过滤；`CommandPayload::None` 与 `{ignore_hidden:false}` 均走旧路径；`interference.argument` 拒绝未知/重复/多余 token；旧 `interference` 测试 payload 构造更新为显式变体（断言不变）；`command_payload.rs` 正好 **1000 行**（后续新增变体需先腾行）；`app_drawing_note.rs` 602、`drawnote_argument.rs` 297、`app_interference.rs` 710、`interference_argument.rs` 44、`note.ts` 92、`NotePanel.tsx` 134、`argument-bom-grammar.ts` 649、`argument-commands.ts` 538、`argument-interference-grammar.ts` 17；`drawnote_border_style.rs` 669、`interference_ignore_hidden.rs` 497、`drawnote_border_style_arguments.rs` 197、`interference_arguments.rs` 130、`mechanical-note-border-style.test.ts` 168、`mechanical-interference-ignore-hidden.test.ts` 94；未做 DOM/像素截图验证。
