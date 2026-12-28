# 机械设计域第 287 轮 lane 记录（`sectionpattern`，2026-12-29）

分支 `solidworks/r287-sectionpattern`（基于 main `4f540f0d0`）。
本文件是子智能体 lane 记录：**未运行任何 `cargo test` / `cargo build` / `cargo check` /
`cargo clippy` / `cargo fmt` / `npm test` / `npm run build` / `tsc` / 截图 / 门禁脚本**，
所有验证均为 **NOT RUN**，由主控在工作树运行后回填结果。
无新命令 ID / schema / `.ymodel` minor / 插件 / 依赖；`docs/compatibility.md` 与
`docs/mechanical-command-target.md` 由主控写。

## 1. 目标与语法

`SECTIONVIEW` 新增可选剖面线图案尾：

`SECTIONVIEW x1 y1 x2 y2 [ANGLE <deg>] [SCALE <factor>] [VIEWSCALE <factor>] [PATTERN ANSI31|ANSI32|ANSI37]`

- `PATTERN` 关键字与值均大小写不敏感；与 `ANGLE`/`SCALE`/`VIEWSCALE` **任意顺序**，
  每个关键字至多一次。
- 省略 `PATTERN` → `SectionViewInput.pattern: None`，等价 `ANSI31`，旧几何/诊断逐字不变；
  显式 `PATTERN ANSI31` → `Some(SectionPattern::Ansi31)`，Host 与 `None` 走同一几何路径。
- `PATTERN ANSI32` / `PATTERN ANSI37` → `Some(SectionPattern::Ansi32 / Ansi37)`。
- 未知图案值 → 新稳定错误
  `drawing.section_pattern: SECTIONVIEW PATTERN must be ANSI31, ANSI32 or ANSI37; got <token>`
  （英文消息含三个图案名；解析阶段拒绝、零写入、不派发命令）。
- 缺值（`... PATTERN`、奇数 token）、重复 `PATTERN`、未知/多余关键字 →
  沿用旧 `drawing.section_argument` 前缀与**旧文案逐字**（语法提示仍只列
  ANGLE/SCALE/VIEWSCALE，与历史测试一致）。

## 2. 确定性几何定义（`app_drawing_section_hatch.rs`）

剖面线共享 `HATCH_CAP = 40` 条上限（4 条轮廓线不计入）；矩形为
`[x0,x1] × [y0,y1]`（剖面视图坐标），`spacing = max(x1-x0, y1-y0) / 8`，
`step = spacing / sqrt(2) * scale`（历史 ANSI31 法向步距）。每族起点为矩形四角的
最小法向偏移 `offset_low`，按族步距递增并逐条经原 `clip_hatch_segment` 裁剪到矩形；
退化（长度 ≤ 1e-9）线段跳过。每族生成时若已画满 40 条且下一个候选偏移仍落在矩形内，
则该族返回 `truncated = true` 并停止，前面的线保留（原单族判定语义不变）。

- **ANSI31 / 省略**：单族，方向为 `ANGLE` 归一化角，法向步距 `step`。
  `angle = 45°` 且 `scale = 1` 时仍走历史 `c = y - x`、`c += spacing` 循环（逐字保留），
  因此默认剖面的 11 条剖面线坐标/顺序/条数与诊断与旧实现完全一致。
- **ANSI32**：**同向**双平行族（不是交叉），两族方向均为 `ANGLE`，各自法向间距
  `3 * step`；族 2 相对族 1 沿法向偏移 `sqrt(2) * step`
  （`offset = offset_low + k * 3 * step`，族 2 `offset = offset_low + sqrt(2) * step + k * 3 * step`）。
  这是本仓库确定性的本地 ANSI32 steel 定义（对应 acad.pat ANSI32 的 3× 间距与
  `sqrt(2)/3` 相位比：`sqrt(2)/3 * 3 * step = sqrt(2) * step`），写入 AGENTS 与本文件。
- **ANSI37**：交叉双族：族 1 与 ANSI31 单族完全相同（同角度、`step`；45°/scale1 仍走历史循环），
  族 2 使用 `normalized_hatch_angle(angle + 90°)` 的单族（同 `step`），默认 45° 时为 135°。
- 顺序：先族 1 后族 2；总段数受 `HATCH_CAP=40` 限制；超出时截断并追加既有
  `drawing.section_hatch_truncated` 诊断（判定：截断时下一个候选仍在矩形内；文案逐字沿用：
  `SECTIONVIEW: the hatch was capped at 40 lines (angle <主角度> deg, scale <scale>);
  increase SCALE to draw fewer, longer-spaced lines`）。`drawing.section_created` 文案不变
  （仍写实际行数、主角度与 scale）。
- 轮廓、`SECTION <L>-<L>` 标签、`CUTMARK_<id>`、viewport/裁剪/`VIEWSCALE` 变换、
  layer/draw_order/对象顺序/revision/一步撤销逐字不变；只有剖面线段集合按图案改变。

## 3. 实现文件

| 文件 | 行数（旧→新） | 变更 |
|---|---|---|
| `crates/cad-app/src/app_drawing_section.rs` | 926→**836** | `SectionPattern { Ansi31, Ansi32, Ansi37 }`（`pub`，lib 根导出）；`SectionViewInput.pattern: Option<SectionPattern>`；模块文档/`section_view` 文档补 PATTERN；`HATCH_CAP`/`clip_hatch_segment`/单族生成迁入新模块；`section_geometry(..., pattern)` 调用新模块；payload 错误文案字段补 `pattern`；诊断/标签/视口/撤销代码不变 |
| `crates/cad-app/src/app_drawing_section_hatch.rs` | 新 **282** | `HATCH_CAP=40`、`HatchGeometry`、原 `clip_hatch_segment` 逐字搬移、`FamilySpec`/`append_family`（历史 45°/scale1 循环、通用法向步距、phase、cap/truncated 语义）、`section_hatch` 三图案分发（ANSI31 单族；ANSI32 两平行族 3×step + √2·step 相位；ANSI37 两交叉族 angle+90°） |
| `crates/cad-app/src/lib.rs` | 模块注册+导出 | `mod app_drawing_section_hatch;`；`pub use app_drawing_section::{SectionPattern, SectionViewInput, SECTION_HATCH_SCALE_MAX}` |
| `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs` | 800→**823** | `parse_sectionview_argument` 支持 `PATTERN`（大小写不敏感、任意顺序、至多一次）；未知值 `drawing.section_pattern`；缺值/重复/未知关键字沿用旧 `drawing.section_argument`（旧文案逐字）；文档注释同步 |
| `crates/cad-ui-core/src/session/tests/tests_commands/section_pattern_arguments.rs` | 新 **201** | 新 parser 合约测试 5 项（见 §5） |
| `crates/cad-ui-core/src/session/tests/tests_commands.rs` | 134→**135** | 注册 `mod section_pattern_arguments;` |
| `crates/cad-app/src/tests/drawing/section_patterns.rs` | 新 **601** | 新 Host 合约测试 7 项（见 §5） |
| `crates/cad-app/src/tests/drawing/mod.rs` | 765→**767** | 注册 `mod section_patterns;` |
| `apps/desktop-ui/src/domains/drawing/section.ts` | 49→**62** | `SECTION_PATTERNS`；`sectionViewCommand` 第 8 可选参数 `pattern`（空/空白省略；三图案大小写不敏感 canonical `PATTERN ANSI31|ANSI32|ANSI37`，位于 `VIEWSCALE` 之后；非法返回 null；旧 5/6/7 参数输出逐字不变） |
| `apps/desktop-ui/src/domains/drawing/SectionPanel.tsx` | 119→**129** | 新增“剖面线图案”下拉（`drawing.section.pattern`，默认空选项复用 `drawing.note_panel.justify_default`，三图案选项 `drawing.section.pattern_ansi31|ansi32|ansi37`）；state 默认空；命令 funnel 仍唯一 `cad_command`，下发 `sectionViewCommand(..., viewScale, pattern)`；非法/拒绝仍走 `drawing.section_panel.invalid` 本地提示 |
| `apps/desktop-ui/src/commands/argument-bom-grammar.ts` | 649→**654** | `isSectionViewArgument` 接受可选 `PATTERN`（三值大小写不敏感、任意顺序、各关键字至多一次、缺值/重复/非法值 false）；旧语法不变 |
| `crates/cad-ui-core/i18n/{en,zh-CN}.json` | 11123→**11127** 键 | 新 4 键：`drawing.section.pattern`（剖面线图案 / Hatch pattern）、`drawing.section.pattern_ansi31|ansi32|ansi37`（ANSI31/ANSI32/ANSI37，双语言同值） |
| `apps/desktop-ui/test/mechanical-section-pattern.test.ts` | 新 **165** | 新前端合约测试 4 项（见 §5） |
| `apps/desktop-ui/test/argument-bom.test.ts` | 550→**556** | SECTIONVIEW accepted +3（PATTERN 三值/大小写/组合）、refused +5（缺值/非法值/重复/缺值+关键字）、canonical +1（小写 pattern 大写化） |
| 其余测试文件 | 见 §6 | 仅旧测试事实同步（`pattern: None` / 调用参数 / 键数） |

## 4. 前端与 i18n

- 面板字段顺序：4 坐标 → ANGLE → SCALE → VIEWSCALE → PATTERN 下拉 → 创建按钮；
  select 仅产生合法三值或空串，空串省略 `PATTERN`。
- helper 规范化：输入大小写不敏感，输出 canonical 大写；顺序固定为
  `ANGLE` → `SCALE` → `VIEWSCALE` → `PATTERN`。
- `argument-commands.ts` 的 `ARGUMENT_COMMANDS` 计数不变（SECTIONVIEW 已存在），
  仅 `argument-bom-grammar.ts` 语法谓词扩展。
- 新键精确文案见上表；`drawing.section_panel.hint` 不改（仍为原剖切提示，未新增 PATTERN 文案键）。

## 5. 新测试矩阵

### 5.1 Host（`crates/cad-app/src/tests/drawing/section_patterns.rs`，7 项）

1. `omitted_and_explicit_ansi31_keep_the_historical_hatch_geometry_and_diagnostics`：
   None 与显式 ANSI31 的 section 行（坐标/顺序/条数）与 diagnostics 完全相等；
   默认 11 条 45° 剖面线、首条 `(87.5,0)→(100,12.5)`、末条 `(0,37.5)→(2.5,40)`；
   `ANGLE 30 SCALE 2 VIEWSCALE 0.5` 下 None 与 ANSI31 也相等。
2. `ansi32_draws_two_parallel_families_at_three_times_step_with_sqrt2_phase`：
   默认 45°/scale1 ANSI32 共 7 条（族 1 三条 `c=-62.5,-25,12.5`；族 2 四条
   `c=-82.3223,-44.8223,-7.3223,30.1777`），全部斜率为 +1（同向平行、非交叉），
   族步距 37.5（=3×12.5）、族 2 相位 `12.5√2`，端点均在矩形内。
3. `ansi32_composes_with_angle_scale_and_viewscale_without_touching_the_view`：
   `ANGLE 30 SCALE 2 VIEWSCALE 0.5` 下 ANSI32 与 None 的轮廓、标签、cutmark、viewport
   （clip + model_to_paper）完全相等；仅 hatch 改变（3 条、方向 30°），诊断含 `hatch 30 deg, scale 2`。
4. `ansi37_draws_the_single_family_then_the_crossing_family_at_angle_plus_90`：
   默认 45°/scale1 ANSI37 为 11（与 ANSI31 hatch 逐项相等）+ 11（135°、斜率 -1）共 22 条；
   仅 1 条 `drawing.section_created`（含 `hatch 45 deg, scale 1`）；模型 section 行 26 条、
   draw_order 从 6000 连续（标签为 paper 行紧随）。
5. `ansi37_caps_both_families_at_forty_lines_and_appends_the_truncated_diagnostic`：
   `ANGLE 0 SCALE 0.25`：族 1 19 条水平线（y=k·step），族 2 补 21 条竖直线（x=100−j·step），
   共 40 条；2 条诊断（created + `drawing.section_hatch_truncated`，含 `capped at 40`、
   `angle 0 deg, scale 0.25`、`increase SCALE`）；created 行数 45；下一个候选仍在矩形内。
6. `ansi32_caps_the_second_family_at_forty_lines_and_appends_the_truncated_diagnostic`：
   `ANGLE 0 SCALE 0.05`：族 1 31 条（y=k·3·step）、族 2 9 条（y=√2·step+k·3·step），共 40；
   2 条诊断（截断文案含 `angle 0 deg, scale 0.05`）；下一个族 2 候选仍在矩形内。
7. `pattern_sections_undo_in_one_step_and_keep_viewports_markers_and_labels`：
   ANSI32/ANSI37 各自：2 viewport、`SECTION A-A` 标签、`CUTMARK_` 层、剖面层/父视图层
   overrides 规则不变；ANSI32 7 条 / ANSI37 22 条 hatch；命令 revision +1、Undo 后
   1 viewport、无 SECTION_/CUTMARK_ 层、revision 累计 +2。

### 5.2 `cad-ui-core`（`crates/cad-ui-core/src/session/tests/tests_commands/section_pattern_arguments.rs`，5 项）

1. 默认 None；`PATTERN ANSI31/ANSI32/ANSI37` 大小写（`pattern ansi32`、`Pattern AnSi31` 等）
   解析到对应枚举。
2. PATTERN 与 ANGLE/SCALE/VIEWSCALE 任意顺序（5 种组合）等价；与各子集组合正确。
3. 非法图案值（`ANSI30`/`ANSI33`/`foo`/`31`/`ANSI31 ANSI32`/`ANSI99`）→
   `drawing.section_pattern:` 且消息含 ANSI31/ANSI32/ANSI37 与 `got`。
4. 缺值/重复/多余 token → `drawing.section_argument:` 旧前缀+旧文案+`got`。
5. `sectionview_argument` 对 PATTERN 合法形式到达 sheet gate；非法图案在解析阶段被拒、
   不到达命令（零写入）；`normalize_command("SECTIONVIEW")` 仍为 `SectionView`。

### 5.3 前端（`apps/desktop-ui/test/mechanical-section-pattern.test.ts`，4 项）

1. `sectionViewCommand`：默认/空/空白省略；三图案大小写与 canonical 输出；与
   ANGLE/SCALE/VIEWSCALE 组合顺序；非法图案返回 null；旧 5/6/7 参数输出不变。
2. `isSectionViewArgument`：10 条 accepted（含任意顺序/大小写/组合）；9 条 refused
   （缺值/非法值/重复/多余 token）。
3. `SectionPanel.tsx` 源码：pattern state 空、label key、受控 select、三 option 与默认 option、
   位于 viewscale 之后、helper 第 8 参、唯一 `invoke('cad_command')`、无硬编码 CJK、≤1000 行。
4. i18n：双目录 11127 键；4 个新键精确值（zh/en）。

## 6. 旧测试同步（逐个旧→新）

### 6.1 Rust `SectionViewInput` 字面量补 `pattern: None`（断言不变）

| 文件 | 处数 |
|---|---|
| `crates/cad-app/tests/drawing_section_view.rs` | 4 |
| `crates/cad-app/src/tests/drawing/section.rs` | 1 |
| `crates/cad-app/src/tests/drawing/section_hatch_angle.rs` | 1 |
| `crates/cad-app/src/tests/drawing/section_hatch_scale.rs` | 1 |
| `crates/cad-app/src/tests/drawing/section_hatch_cap.rs` | 1 |
| `crates/cad-app/src/tests/drawing/section_view_scale.rs` | 1 |
| `crates/cad-app/src/tests/drawing/section_beside_view.rs` | 1 |
| `crates/cad-app/src/tests/drawing/section_letters.rs` | 1 |
| `crates/cad-app/src/tests/drawing/multisheet.rs` | 2 |
| `crates/cad-app/src/tests/drawing/view_source_filter.rs` | 1 |
| `crates/cad-app/src/tests/drawing/view_body_edges_helpers.rs` | 1 |
| `crates/cad-app/src/tests/drawing/sheet_view_region.rs` | 1 |
| `crates/cad-app/src/tests/drawing/drawview_five.rs` | 1 |
| `crates/cad-app/src/tests/drawing/detail_source_filter.rs` | 1 |
| `crates/cad-app/src/tests/drawing/smart_dim_copy.rs` | 1 |
| `crates/cad-app/src/tests/drawing/model_items_copy_views.rs` | 1 |
| `crates/cad-ui-core/src/session/tests/tests_commands/section_arguments.rs` | 14 |

### 6.2 前端面板测试调用参数 7→8（`..., viewScale)` → `..., viewScale, pattern)`）

- `apps/desktop-ui/test/section-hatch-angle-panel.test.ts`（1 处）
- `apps/desktop-ui/test/section-hatch-scale-panel.test.ts`（1 处）
- `apps/desktop-ui/test/section-view-scale-panel.test.ts`（1 处）

### 6.3 i18n 键数 11123→11127（断言/注释同步）

| 文件 | 处数 |
|---|---|
| `apps/desktop-ui/test/table-list-exports.test.ts` | 2 |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts` | 3 |
| `apps/desktop-ui/test/detail-scale.test.ts` | 3 |
| `apps/desktop-ui/test/pending-copy.test.ts` | 2 |
| `apps/desktop-ui/test/revision-table-export.test.ts` | 2 |
| `apps/desktop-ui/test/mechanical-balloon-size.test.ts` | 3 |
| `apps/desktop-ui/test/mechanical-hole-npt-thread.test.ts` | 4 |
| `apps/desktop-ui/test/mechanical-hole-bspt-thread.test.ts` | 4 |
| `apps/desktop-ui/test/mechanical-hole-thread-groups.test.ts` | 3 |
| `apps/desktop-ui/test/mechanical-interference-ignore-hidden.test.ts` | 2 |
| `apps/desktop-ui/test/mechanical-note-border-style.test.ts` | 3 |
| `apps/desktop-ui/test/mechanical-note-justify.test.ts` | 4 |
| `apps/desktop-ui/test/mechanical-note-padding.test.ts` | 4 |
| `apps/desktop-ui/test/mechanical-symbol-tool.test.ts` | 3 |

共 14 文件 38 处；所有总计测试断言由 11123 改为 11127。

### 6.4 语法测试新增

`apps/desktop-ui/test/argument-bom.test.ts`：SECTIONVIEW accepted 5→8、refused 11→16、
canonical 列表 +1（`sectionview 0 0 10 10 pattern ansi32` →
`SECTIONVIEW 0 0 10 10 PATTERN ANSI32`）。

## 7. 主控验证命令（全部 NOT RUN）

```bash
cargo test -p cad-app --lib section --locked
cargo test -p cad-ui-core --lib section --locked
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
```

（clippy 的 10-crate 范围以主控既有清单为准；以上命令均**未运行**。）

## 8. 风险点

- 未编译/未运行：新模块 `app_drawing_section_hatch.rs` 从原 `app_drawing_section.rs`
  搬移 `clip_hatch_segment` 与生成循环，需主控确认模块可见性（`normalized_hatch_angle`
  为 `pub(crate)`）、`SectionPattern` lib 根导出与测试编译；新测试的数值期望由手算
  （45°/90° 角、矩形 100×40、`spacing=12.5`）得出，未实际运行验证。
- ANSI32 的相位/间距为本仓库确定性本地定义
  （两族同向、间距 `3*step`、族 2 法向偏移 `sqrt(2)*step`）；与 acad.pat 完整
  dash/dot 语义不等价（本轮只做连续平行族，不做线段打断）。
- ANSI37 族 2 使用 `normalized_hatch_angle(angle + 90)`；角度 135° 时族 2 归一为 45°
  且走通用循环而非历史 45°/scale1 特殊循环（坐标同一族，浮点末位可能不同，仅影响
  显式非默认角度 135 的 ANSI37；默认 45° 的族 2 为 135° 通用循环）。
- 截断判定沿用“当前候选仍在矩形内”的原语义；ANSI37/ANSI32 在族边界处截断时
  判定基于族 2 的下一候选，测试覆盖两族均在 cap 处截断的路径。
- 前端面板未新增 `drawing.section.invalid` 键（按“仅 4 个新键”要求）；pattern
  select 只能产生合法三值或空串，非法/拒绝仍由既有 `drawing.section_panel.invalid`
  本地提示或宿主错误承担。
- `app_drawing_section.rs` 836 行、`section_patterns.rs` 601 行、`section.ts` 62 行、
  `SectionPanel.tsx` 129 行，均 ≤1000；`AGENTS.md` 仅更新 SECTIONVIEW 句。
- 只写验证文档（NOT RUN）；`docs/compatibility.md` 与
  `docs/mechanical-command-target.md` 由主控更新。

## 主控验证（2026-12-29）

- 主控验证：`cargo test -p cad-app --lib section` 121 passed、`cargo test -p cad-ui-core --lib section` 14 passed、`cad-app --lib` 5647 / 3 ignored、`cad-ui-core --lib` 1662 / 1 ignored、`cad-host --lib mechanical` 17、10-crate clippy、fmt、`npm test` 6844 / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11127、file-size 7585、architecture 42、file-naming、command-docs 0 mismatches）全部通过；`cargo fmt --all` 已格式化 2 个测试文件。本轮无截图。
