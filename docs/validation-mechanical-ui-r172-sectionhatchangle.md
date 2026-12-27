# 验证记录：机械设计域第 172 轮 — `SECTIONVIEW ... ANGLE <deg>` 可指定剖面线角度（lane `sectionhatchangle`）

分支：`solidworks/r172-sectionhatchangle`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r172-sectionhatchangle`，基于 main `82ef4cb31`，
含第 171 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、`npx tsc`、门禁脚本与截图全部 NOT RUN**：只编辑了文件，所有验证由主控
统一运行。运行事实全部 **NOT VERIFIED**。无 schema/minor、无新命令 ID、无新诊断码（沿用
`drawing.section_argument`/`drawing.section_payload`/`drawing.section_created` 等）、无插件/依赖改动。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/app_drawing_section.rs`（576 → 689 行） | `SectionViewInput` 新增 `hatch_angle_deg: Option<f64>`；`normalized_hatch_angle`（`rem_euclid(180)`，`-0.0`/≥180 → `0.0`）；45° 旧路径逐字保留；通用角度线族（法向偏移 `step = spacing/√2`、矩形参数裁剪 `clip_hatch_segment`）；宿主诊断消息加 `hatch {angle} deg`；非有限角度 `drawing.section_argument` 拒绝 |
| `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs`（650 → 688 行） | 新 `parse_sectionview_argument`：4 token 旧形式或 6 token `ANGLE <deg>`（关键字大小写不敏感、角度有限）；错误文案 `drawing.section_argument: SECTIONVIEW takes four finite model coordinates (x1 y1 x2 y2), optionally followed by ANGLE <degrees>; got ...`；`sectionview_argument` 走新解析函数 |
| `crates/cad-ui-core/src/session/drawing_arguments.rs` | 导出 `parse_sectionview_argument` |
| `crates/cad-app/src/tests/drawing/section.rs` / `multisheet.rs` / `sheet_view_region.rs`、`crates/cad-app/tests/drawing_section_view.rs` | 5 个既有 `SectionViewInput` 构造点补 `hatch_angle_deg: None`（默认 45° 行为不变）；集成测试新增角度 0° 保存/重开用例 |
| `crates/cad-app/src/tests/drawing/section_hatch_angle.rs`（新增，444 行）+ `drawing/mod.rs` 注册 | 8 个 `#[test]`：默认/45 等价、0°/90°/30°、归一化、只改剖面线、非有限拒绝、一步 undo |
| `crates/cad-ui-core/src/session/tests/tests_commands/section_arguments.rs`（新增，163 行）+ `tests_commands.rs` 注册 | 3 个 `#[test]`：解析载荷、拒绝（缺/多/非 ANGLE/非数字/NaN/inf/非有限坐标）、分派到 `SECTIONVIEW` |
| `apps/desktop-ui/src/domains/drawing/section.ts`（25 行） | `sectionViewCommand(x1,y1,x2,y2, angle?)`：`undefined`/空白 → 不发 ANGLE（默认 45°）；有限数 → ` ANGLE <数值>`；非有限 → `null`；旧 4 参数调用兼容 |
| `apps/desktop-ui/src/domains/drawing/SectionPanel.tsx`（79 行） | 坐标下方新增可选角度输入（默认空）；非有限角度本地报 `drawing.section.angle_invalid`；命令经 helper 拼接 |
| `apps/desktop-ui/test/drawing-domain.test.ts`、新 `section-hatch-angle-panel.test.ts` | helper 角度用例；面板源扫描（角度 state/标签/helper 第 5 参/本地校验/单 invoke/无 CJK/≤1000 行）；i18n 键存在 |
| `crates/cad-ui-core/i18n/{zh-CN,en}.json` | 新增 2 键：`drawing.section.angle`（剖面线角度（°）/Hatch angle (deg)）、`drawing.section.angle_invalid`（剖面线角度必须是有限的角度值 / The hatch angle needs a finite number of degrees.）；总数 11009 → **11011** |
| `apps/desktop-ui/test/pending-copy.test.ts` | `TOTAL_KEYS` 11009 → 11011，测试名同步 |
| `docs/validation-mechanical-ui-r172-sectionhatchangle.md`（新增） | 本记录 |

未改 `ui-copy-clean-batch10`（仅 `draw.kind.*`）；`ARGUMENT_COMMANDS` 无 `SECTIONVIEW`（grep 确认，
前端命令行不使用额外语法表）；`SectionViewInput` 非持久化载荷（`CommandPayload::SectionView`）。

## 2. 剖面线公式与默认 45° 等价性

### 既有实现（逐字保留为 45° 分支）

矩形 `[x0, x1] × [y0, y1]`（剖面视图坐标：水平 = 主体跨度，垂直 = Z）。旧 45° 线族：
`spacing = max(x1 - x0, y1 - y0) / 8`；`c` 从 `y0 - x1` 起、步长 `spacing`，`c <= y1 - x0` 且
`segments.len() < HATCH_CAP + 4` 时，取 `start = max(x0, y0 - c)`、`end = min(x1, y1 - c)`，
`end - start > 1e-9` 时写入 `((start, start+c), (end, end+c))`（即 `y = x + c`，方向 `(1,1)`）。
`HATCH_CAP = 40`，`segments` 起始含 4 条轮廓线，循环守卫 `segments.len() < HATCH_CAP + 4` 即
**最多 40 条剖面线，超限截断**；既有实现与测试从未构造超限用例（下面说明当前间距下不可能超限）。

### 通用角度（`angle ∈ [0, 180)`，`angle != 45`）

- `u = (cos θ, sin θ)`（`|分量| < 1e-12` 吸附为 0，保证 0°/90° 严格水平/竖直）；
  `n = (-sin θ, cos θ)`。
- 线族 `n · p = offset`，法向偏移从矩形四角投影的 `min` 到 `max`，步长
  **`step = spacing / √2`**（即旧 45° 线族 `y = x + c` 的实际法向距离；`spacing` 仍为
  `max(w, h) / 8`；`spacing <= 1e-9` 时不画剖面线，同旧）。
- 每条线与轴对齐矩形用参数方程裁剪：`p(t) = offset·n + t·u`，x/y 两轴分别求 t 区间，取交集；
  交集长度 `> 1e-9` 时写入端点为 t 下界/上界的线段（`clip_hatch_segment`）。
- 循环守卫同为 `offset <= offset_high && segments.len() < HATCH_CAP + 4`（与旧同语义：超限截断）。
  按该间距，法向投影范围 `≤ √2 · max(w,h)`，最多约 17 条线，因此 `HATCH_CAP = 40` 实际不会触发，
  仍保留为守卫。
- 顺序：轮廓 4 条在前，剖面线按 offset 递增；整层 `draw_order = 6000 + index` 连续；`SECTION A-A`
  标签、paper viewport、`CUTMARK_<n>`（`6100..=6104`/`6110..=6111`）规则与坐标完全不变。

### 默认 45° 等价性

`hatch_angle_deg = None` → 宿主取 45.0；`Some(45.0)`、`Some(225.0)`、`Some(-135.0)` 归一化后
均为 45.0，走**逐字保留**的旧分支：与旧实现相同的 `c` 起点、步长、裁剪与 `push` 条件，
因此剖面线坐标/顺序/数量逐位一致（新测试 `omitted_and_45_degree_hatch_are_the_same_historical_45_geometry`
断言默认与 `ANGLE 45` 的整个 `SECTION_` 层 `(x1,y1,x2,y2,order)` 精确相等，并断言 100×40 夹具为
11 条 45° 线）。`ANGLE 0` 为水平线族（夹具 5 条，y 常数、x 覆盖 0..100）；`ANGLE 90` 为竖直线族
（夹具 12 条，x 常数、y 覆盖 0..40）；`ANGLE 30` 方向 `(cos30, sin30)`（夹具 9 条、端点均在矩形
内且在边界上，`atan2(dy,dx) ≈ 30°`，容差 1e-9）。

### 归一化

`normalized_hatch_angle(angle) = angle.rem_euclid(180.0)`，结果恰为 0 或 ≥180 时归 0（消除 `-0.0`
与舍入到 180 的情况）。`-30`→`150`，`150`→`150`，`180`→`0`，`360`→`0`，`225`→`45`，
`-180`→`0`。宿主在生成几何前校验角度有限：`Some(NaN/inf)` → `drawing.section_argument` 拒绝
（语法解析器已先拒绝非有限角度）。

## 3. 语法 / payload / 构造点

- `SECTIONVIEW x1 y1 x2 y2`（4 token，逐字兼容旧语法，载荷 `hatch_angle_deg: None`）。
- `SECTIONVIEW x1 y1 x2 y2 ANGLE <deg>`：第 5 token 与 `ANGLE` 大小写不敏感匹配，第 6 token 为
  有限 f64（任意有限值，含负/小数/大数；宿主 `rem_euclid(180)`）。
- 其它（3/5/7+ token、第 5 token 非 `ANGLE`、缺角度、角度非数字/NaN/inf、坐标非有限）→
  `drawing.section_argument: SECTIONVIEW takes four finite model coordinates (x1 y1 x2 y2),
  optionally followed by ANGLE <degrees>; got ...`。坐标的既有语义校验（轴对齐、剖切线须穿过主体、
  单实体、每图纸一个额外视图）全部不变，仍在宿主 `section_extents`/`cut_marker`/`section_view`。
- `SectionViewInput` 新增 `pub hatch_angle_deg: Option<f64>`（`None` = 45°）。全仓构造点共 5 处
  （`crates/cad-app/tests/drawing_section_view.rs`、`src/tests/drawing/section.rs`、
  `src/tests/drawing/multisheet.rs` ×2、`src/tests/drawing/sheet_view_region.rs`）已补
  `hatch_angle_deg: None`；语法解析点 1 处（`drawtitle_argument.rs`）填 `None` 或 `Some(angle)`。
- 诊断消息：`SECTIONVIEW: added a SECTION_<n> section view (<rows> rows, hatch <angle> deg) from
  the display bounds of one body and a CUTMARK_<n> parent cut marker (...); stepped/partial
  sections, hollow cavities and associative updates are NOT IMPLEMENTED`。全仓无对旧消息的精确断言
  （grep `drawing.section_created`/`section view (` 无测试匹配），新测试断言默认/0°/90° 消息含
  `hatch 45 deg`/`hatch 0 deg`/`hatch 90 deg`。

## 4. 前端与 i18n

- `sectionViewCommand(x1, y1, x2, y2, angle?)`：前 4 参含义与旧 4 参调用完全兼容；`angle` 为
  `undefined`、`''` 或纯空白 → 不输出 `ANGLE`（宿主默认 45°）；`string|number` 且
  `Number.isFinite` → 追加 ` ANGLE <数值>`（`String(number)`，居中空格）；非有限（`NaN`/`Infinity`/
  非数字串）→ 返回 `null`。4 坐标非有限或两点重合仍返回 `null`。
- `SectionPanel.tsx`：4 个坐标输入下方新增可选 `type="number" step="any"` 角度输入（state `angle`
  默认 `''`）；本地空串放行、非有限报 `drawing.section.angle_invalid`；否则调
  `sectionViewCommand(..., angle)` 并保持唯一 `invoke('cad_command', ...)` 漏斗、`role="alert"`
  错误行与成功 notice 行。无硬编码中文、无 storage、无新 IPC。
- i18n 新增 2 键（`drawing.section.angle`、`drawing.section.angle_invalid`，两目录成对，无占位符）；
  目录键总数 11009 → **11011**；`pending-copy.test.ts` 的 `TOTAL_KEYS` 与测试名同步为 11011。
  `ui-copy-clean-batch10.test.ts`（仅 `draw.kind.*`）不涉及。

## 5. 测试同步点

- 既有 `crates/cad-app/src/tests/drawing/section.rs` 的 `cut` helper 补 `hatch_angle_deg: None`；
  其余既有断言（45° 剖面线、轮廓、标签、viewport、CUTMARK、undo、拒绝、保存重开）未改，默认行为
  逐位一致。`crates/cad-app/tests/drawing_section_view.rs` 既有用例补字段，并新增
  `a_section_view_with_a_hatch_angle_survives_save_and_reinstall`（`Some(0.0)` → 快照 → 重开：
  2 个 viewport、SECTION 层 9 行 = 4 轮廓 + 5 水平剖面线、剖面线 `y1 == y2` 保持）。
- 新 `crates/cad-app/src/tests/drawing/section_hatch_angle.rs`（8 项）：
  `omitted_and_45_degree_hatch_are_the_same_historical_45_geometry`（默认 ≡ ANGLE 45，整层行精确
  相等、诊断含 `hatch 45 deg`、11 条斜率 +1 的线）；`angle_0_draws_a_horizontal_hatch_family`
  （5 条水平线、覆盖 x 0..100、y∈[0,40]、≤40）；`angle_90_draws_a_vertical_hatch_family`
  （12 条竖直线、覆盖 y 0..40、≤40）；`angle_30_lines_run_at_30_degrees_and_stay_inside_the_rectangle`
  （9 条、方向 30°±1e-9、端点在矩形内/边界）；`angles_normalize_modulo_180_degrees`（纯函数 +
  -30≡150、0≡180、45≡225 整层行精确相等）；`the_angle_changes_only_the_hatch_lines`（4 条轮廓
  精确相等、剖面线不同、整层 order `6000..6000+len` 连续、标签位置/CUTMARK 行/两 viewport 精确
  相等）；`a_non_finite_hatch_angle_is_refused_without_writing`（NaN/±inf →
  `drawing.section_argument`、revision 不变）；`an_angled_section_undoes_in_one_step`（一步 undo
  移除 SECTION_/CUTMARK_ 层与第二个 viewport）。
- 新 `crates/cad-ui-core/src/session/tests/tests_commands/section_arguments.rs`（3 项）：
  `sectionview_coordinates_and_optional_angle_parse_to_the_payload`（4/6 token、空白、大小写、
  负数与小数角）；`sectionview_refuses_missing_extra_and_non_numeric_arguments`（13 组拒绝，含
  旧文案前缀 + 新 `optionally followed by ANGLE <degrees>` + `got ...` 精确子串）；
  `sectionview_argument_dispatches_the_angle_form_to_the_command`（空会话到达 sheet gate
  `drawing.no_sheet`/`drawing.no_view`，非法角度停在 `drawing.section_argument`，
  `normalize_command("SECTIONVIEW") == Some(CommandId::SectionView)`）。
- 前端：`drawing-domain.test.ts` 新增 `section view write line appends an optional finite hatch angle`
  （`'30'`/`30`/`-30`/`45.5` → 精确命令串；`undefined`/`''`/`'   '` → 无 ANGLE；`NaN`/`Infinity`/
  `Number.NaN`/`'x'` → `null`）；新 `section-hatch-angle-panel.test.ts`（helper 精确断言、面板源
  扫描角度 state/label/控制/value/onChange/位置在坐标之后/helper 第 5 参/本地校验键/单 invoke/
  `role="alert"`/无 CJK/≤1000 行、两目录 2 键存在非空）。
- 未构造 `HATCH_CAP` 超限用例：现有间距规则（`step = max/8/√2`）下法向投影 ≤ √2·max，最多约
  17 条线，40 条上限在当前几何下不可达；循环守卫与截断语义按旧保留（见 §2）。

## 6. 主控验证命令（本 lane 全部 NOT RUN，**NOT VERIFIED**）

```bash
cargo test -p cad-app --lib section --locked
cargo test -p cad-ui-core --lib section --locked
cargo test -p cad-app --test drawing_section_view --locked
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py                 # 期望 11011 keys, 2 catalogs
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-fixture-manifest.py
```

## 7. 风险点

1. **全部验证 NOT RUN**：Rust/TS 编译与测试、clippy、fmt、npm、门禁脚本均未运行；所有断言与数值
   （11/5/12/9 条剖面线、方向/边界容差等）来自静态推导。若主控运行失败，请按 §2 公式定位，不要放宽
   精确断言（尤其默认 45° 行精确相等）。
2. **45° 分支特判**：`angle_deg == 45.0` 走旧代码；`44.999999999` 走通用分支，几何接近但不保证与
   45° 逐位相等。`ANGLE 45` 与省略严格等价；如需「45±ε 也逐位相等」需另行设计，未做。
3. **通用分支的端点落在边界**：30° 等角度的端点经参数裁剪计算，测试用 1e-9 容差判断在矩形内/
   边界；首条接触角点的退化线段（长度 ≤1e-9）按旧 `end - start > 1e-9` 语义跳过。
4. **间距语义**：通用分支法向步长取旧 45° 的实际法向距离 `spacing/√2`（故 0°/90° 条数比
   `max/8` 略密）；这是为保持 45° 等价所选的统一换算，若产品期望「任意角度都按 max/8 法向步长」
   需产品决策（45° 旧行为将不可逐位保持）。
5. **`HATCH_CAP` 不可达**：当前间距下最多约 17 条剖面线，40 上限仅作守卫；未新增超限测试。
6. **诊断文案**：`hatch {angle} deg` 用 `{}` 格式化 f64，非整数角（如 33.333333333333336）原样打印；
   测试仅断言 45/0/90 的整数文本。旧消息精确断言全仓 grep 无匹配。
7. **i18n 键名**：新键用 `drawing.section.angle`/`drawing.section.angle_invalid`（与既有
   `drawing.section_panel.*` 前缀不同），按本轮指令命名；若后续统一前缀需同步两目录 + 面板 + 测试。
8. **前端未经构建**：TS 仅在 Node 测试中运行 helper/源扫描（`test/*.ts` 不进 `tsc`）；`SectionPanel.tsx`
   JSX 未编译，SFC/类型检查以 `npm test && npm run build` 为准。
