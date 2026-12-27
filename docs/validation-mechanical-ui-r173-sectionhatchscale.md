# 验证记录：机械设计域第 173 轮 — `SECTIONVIEW ... SCALE <factor>` 可指定剖面线缩放因子（lane `sectionhatchscale`）

分支：`solidworks/r173-sectionhatchscale`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r173-sectionhatchscale`，基于 main `04c529b39`，
含第 172 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、`npx tsc`、门禁脚本与截图全部 NOT RUN**：只编辑了文件，所有验证由主控
统一运行。运行事实全部 **NOT VERIFIED**。无 schema/minor、无新命令 ID、无新诊断码（沿用
`drawing.section_argument`/`drawing.section_payload`/`drawing.section_created` 等）、无插件/依赖改动。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/app_drawing_section.rs`（689 → 718 行） | `SectionViewInput` 新增 `hatch_scale: Option<f64>`（`None` = 1.0）；新增 `pub const SECTION_HATCH_SCALE_MAX: f64 = 1000.0`（与 `app_drawing_view.rs` 的 `VIEW_SCALE_MAX` 同界）；`section_geometry` 增加 `scale` 参数；默认 45° 旧分支条件改为 `angle_deg == 45.0 && scale == 1.0`；通用角度分支 `step = spacing / √2 * scale`；宿主再校验 `hatch_scale` 有限、>0、≤1000，否则 `drawing.section_argument` 零写入；诊断消息 `... (<rows> rows, hatch <angle> deg, scale <scale>) ...`；payload 错误文案补 `hatch_scale` 字段名 |
| `crates/cad-app/src/lib.rs` | `pub use app_drawing_section::{SectionViewInput, SECTION_HATCH_SCALE_MAX};` |
| `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs`（688 → 721 行） | `parse_sectionview_argument`：4 坐标后可跟 `ANGLE <deg>` 与 `SCALE <factor>` 的**任意顺序**、各至多一次（关键字大小写不敏感）；`SCALE` 必须有限、>0、≤1000；错误文案 `drawing.section_argument: SECTIONVIEW takes four finite model coordinates (x1 y1 x2 y2), optionally followed by ANGLE <degrees> and/or SCALE <factor>; got ...`；`sectionview_argument` 文档注释同步 |
| `crates/cad-ui-core/src/session/tests/tests_commands/section_arguments.rs`（163 → 265 行） | 既有 5 个 `SectionViewInput` 期望值补 `hatch_scale: None`；新增 `sectionview_scale_parses_in_either_order_with_the_angle`（仅 SCALE、大小写、小数、`ANGLE 30 SCALE 2` 与 `SCALE 2 AnGlE 30` 同载荷、上界 1000、`SCALE 1.0 ANGLE 45`）；拒绝数组新增 SCALE 缺值/非数字/NaN/±inf/0/负数/1000.1/多值/重复/未知关键字等 11 项，旧消息断言同步为含 `and/or SCALE <factor>`；分派测试新增 `SCALE 2` 与 `SCALE 2 ANGLE 30` 到达 sheet gate、`SCALE 0` 停在 `drawing.section_argument` |
| `crates/cad-app/src/tests/drawing/section.rs` / `multisheet.rs`（×2）/ `sheet_view_region.rs`、`section_hatch_angle.rs`、`crates/cad-app/tests/drawing_section_view.rs` | 既有 `SectionViewInput` 构造点全部补 `hatch_scale: None`（默认 1.0 行为不变） |
| `crates/cad-app/src/tests/drawing/section_hatch_scale.rs`（新增，539 行）+ `drawing/mod.rs` 注册 | 8 个 `#[test]`：默认/`SCALE 1`/`SCALE 1.0`/`ANGLE 45 SCALE 1` 逐位相同；`SCALE 2`（默认 45°）通用分支间距加倍；`ANGLE 0 SCALE 2` 水平线间隔加倍；`ANGLE 30 SCALE 0.5` 间距减半；只改剖面线；`HATCH_CAP=40` 截断；非有限/0/负/超界拒绝零写入 + 上界 1000 接受；一步 undo |
| `crates/cad-app/tests/drawing_section_view.rs` | 新增 `a_section_view_with_a_hatch_scale_survives_save_and_reinstall`（`Some(2.0)` → 快照 → 重开：2 个 viewport、SECTION 层 9 行 = 4 轮廓 + 5 条 45° 剖面线、截距步长 25 保持） |
| `apps/desktop-ui/src/domains/drawing/section.ts`（25 → 34 行） | 导出 `SECTION_HATCH_SCALE_MAX = 1000`；`sectionViewCommand(x1,y1,x2,y2, angle?, scale?)`：`scale` 为 `undefined`/空串/纯空白 → 不发 `SCALE`；有限且 `0 < factor ≤ 1000` → 追加 ` SCALE <数值>`；非法 → `null`；输出顺序恒为 ` ANGLE <a>` 再 ` SCALE <s>` |
| `apps/desktop-ui/src/domains/drawing/SectionPanel.tsx`（79 → 97 行） | 角度输入下方新增可选 scale 输入（state 默认 `''`）；本地校验有限/>0/≤1000，失败报 `drawing.section.scale_invalid`；helper 第 6 参传 scale；单 `invoke('cad_command')` 漏斗与 `role="alert"` 保持 |
| `apps/desktop-ui/test/section-hatch-angle-panel.test.ts` | helper 调用源扫描从 5 参改为 6 参（`angle, scale`）；其余断言不变 |
| `apps/desktop-ui/test/drawing-domain.test.ts` | 新增 `section view write line appends an optional hatch scale after the angle` |
| `apps/desktop-ui/test/section-hatch-scale-panel.test.ts`（新增，107 行） | helper 接受/拒绝/顺序/上界用例；面板源扫描（scale state/label/value/onChange/位于角度之后/helper 第 6 参/本地校验/单 invoke/role=alert/无 CJK/≤1000 行）；两目录键存在非空 |
| `crates/cad-ui-core/i18n/{zh-CN,en}.json` | 新增 2 键：`drawing.section.scale`（剖面线缩放 / Hatch scale）、`drawing.section.scale_invalid`（剖面线缩放必须是大于 0 且不超过 1000 的有限数值 / The hatch scale needs a finite number greater than 0 and no more than 1000.）；总数 11011 → **11013** |
| `apps/desktop-ui/test/pending-copy.test.ts` | `TOTAL_KEYS` 11011 → 11013，测试名同步 |
| `docs/validation-mechanical-ui-r173-sectionhatchscale.md`（新增） | 本记录 |

未改 `ARGUMENT_COMMANDS`（前端命令行不使用额外的 SECTIONVIEW 语法表）、未改 schema/minor/命令 ID/插件。

## 2. 剖面线公式与默认等价性

### 默认 45° 旧分支（逐字保留）

矩形 `[x0, x1] × [y0, y1]`，`spacing = max(x1 - x0, y1 - y0) / 8`。旧 45° 线族
（`y = x + c`）：`c` 从 `y0 - x1` 起、步长 **`spacing`**（`scale == 1.0` 时不变），
`c <= y1 - x0` 且 `segments.len() < HATCH_CAP + 4` 时，`start = max(x0, y0 - c)`、
`end = min(x1, y1 - c)`，`end - start > 1e-9` 写入 `((start, start+c), (end, end+c))`。

条件改为 **`angle_deg == 45.0 && scale == 1.0`**：`hatch_scale = None` 宿主取 1.0，
`SCALE 1`/`SCALE 1.0` 也为 1.0，故默认、`SCALE 1`、`SCALE 1.0`、`ANGLE 45 SCALE 1`
都走同一旧代码，坐标/顺序/数量与 r172 逐位一致（新测试对整层 `SECTION_` 行的
`(x1,y1,x2,y2,order)` 做精确相等断言；100×40 夹具 11 条 45° 线）。`ANGLE 45 SCALE 1`
与缺省等价。

### 通用角度分支（含 `angle == 45` 且 `scale != 1`）

- `u = (cos θ, sin θ)`（`|分量| < 1e-12` 吸附 0）、`n = (-sin θ, cos θ)`。
- 线族 `n · p = offset`，offset 从矩形四角投影的 `min` 到 `max`，步长
  **`step = (spacing / √2) * scale`**（r172 的 `step = spacing / √2` 乘缩放因子）。
- 每条线与轴对齐矩形用参数方程裁剪（`clip_hatch_segment`，交集 `> 1e-9`）。
- 循环守卫同为 `offset <= offset_high && segments.len() < HATCH_CAP + 4`：
  `segments` 起始含 4 条轮廓线，**最多 40 条剖面线**，超限截断；小 scale 多线时按此守卫截断
  （新测试 `ANGLE 0 SCALE 0.1` 夹具：`step = 12.5/√2*0.1`，正好 40 条）。
- `angle == 45`、`scale != 1` 即使走通用分支，其线族仍为 `y = x + c`，法向步长
  `(spacing/√2)*scale`，与旧 45° 线族按比例缩放一致。

### 夹具数值（100×40，`spacing = 12.5`）

- 默认 / `SCALE 1` / `SCALE 1.0` / `ANGLE 45 SCALE 1`：旧分支 **11 条** 45° 线，逐位一致。
- `SCALE 2`（省略 ANGLE → 45° 通用分支）：`step = (12.5/√2)*2 = 25/√2`；截距
  `y - x = c` 步长 25，`c = -100`（角点相切退化）与 `c = 40`（相切）被跳过/越界，
  实际 **5 条**（c = -75, -50, -25, 0, 25）；方向 45°、端点均在矩形内。
- `ANGLE 0 SCALE 2`：水平线族 `y = offset`，`step = 25/√2 ≈ 17.6777`；
  `y ≈ 0, 17.6777, 35.3553` → **3 条**（未缩放 angle 0 为 5 条）。
- `ANGLE 30 SCALE 0.5`：`step = (12.5/√2)*0.5 ≈ 4.41942`；法向偏移范围约 84.64，
  20 个候选 offset 中首尾两个角点相切退化被裁剪跳过 → **19 条**（未缩放 angle 30 为 9 条）；
  方向 30°、法向相邻偏移差 = step（容差 1e-9）。
- `ANGLE 0 SCALE 0.1`：`step ≈ 0.88388`，按守卫截断为 **40 条**。

以上条数/步长用独立 Python 公式复核后写入测试断言（不涉及运行仓库测试）。

### 归一化与校验

- 角度归一化不变：`normalized_hatch_angle = rem_euclid(180)`，45° 特判与 r172 相同。
- 宿主校验 `hatch_scale`：`Some(scale)` 必须 `scale.is_finite() && scale > 0.0 &&
  scale <= SECTION_HATCH_SCALE_MAX (1000.0)`，否则 `drawing.section_argument` 零写入；
  `None` → 1.0。语法解析器先执行同一范围校验（`cad_app::SECTION_HATCH_SCALE_MAX`）。

## 3. 语法 / payload / 构造点

- `SECTIONVIEW x1 y1 x2 y2`（旧 4 token 形式，逐字兼容，载荷 `hatch_angle_deg: None,
  hatch_scale: None`）。
- `SECTIONVIEW x1 y1 x2 y2 ANGLE <deg>`、`... SCALE <factor>`、
  `... ANGLE <deg> SCALE <factor>`、`... SCALE <factor> ANGLE <deg>`：关键字大小写不敏感，
  各至多一次，任意顺序；坐标须为 4 个有限数；`ANGLE` 为任意有限 f64（宿主再归一化）；
  `SCALE` 为有限 f64 且 `0 < factor ≤ 1000`。
- 其它（非 4+2n token、缺值、多值、重复关键字、未知关键字、非数字、NaN/inf、≤0、>1000、
  坐标非有限）→ `drawing.section_argument: SECTIONVIEW takes four finite model coordinates
  (x1 y1 x2 y2), optionally followed by ANGLE <degrees> and/or SCALE <factor>; got ...`。
  坐标的既有语义校验（轴对齐、剖切线须穿过主体、单实体、每图纸一个额外视图）不变。
- `SectionViewInput` 新增 `pub hatch_scale: Option<f64>`；既有构造点共 7 处已补
  `hatch_scale: None`（`tests/drawing_section_view.rs` ×2、`src/tests/drawing/section.rs`、
  `multisheet.rs` ×2、`sheet_view_region.rs`、`section_hatch_angle.rs`），解析点 1 处填入
  解析结果。
- 诊断消息：`SECTIONVIEW: added a SECTION_<n> section view (<rows> rows, hatch <angle> deg,
  scale <scale>) from the display bounds of one body and a CUTMARK_<n> parent cut marker (...);
  stepped/partial sections, hollow cavities and associative updates are NOT IMPLEMENTED`。
  旧测试 `.contains("hatch 45 deg")` 仍成立；新测试断言 `hatch 45 deg, scale 1` /
  `hatch 0 deg, scale 2` / `hatch 30 deg, scale 0.5` / `hatch 0 deg, scale 0.1`。
- 只改剖面线：新测试 `the_scale_changes_only_the_hatch_lines` 断言默认 vs `SCALE 2` 的
  4 条轮廓线精确相等、剖面线不同、整层 order `6000..6000+len` 连续、`SECTION A-A` 标签位置/
  CUTMARK 行/两 viewport 精确相等。

## 4. 前端与 i18n

- `sectionViewCommand(x1, y1, x2, y2, angle?, scale?)`：前 5 参兼容 r172；`scale` 为
  `undefined`、`''` 或纯空白 → 不输出 `SCALE`（宿主默认 1.0）；`string|number` 且有限、
  `>0` 且 `≤1000` → 追加 ` SCALE <数值>`；非法（非有限/非数字串/0/负数/>1000）→ 返回 `null`。
  输出顺序固定 ` ANGLE <a>` 在前、` SCALE <s>` 在后，与命令行任意顺序解析兼容；坐标非有限或
  两点重合仍返回 `null`。
- `SectionPanel.tsx`：角度输入下方新增可选 `type="number" step="any"` scale 输入（state `scale`
  默认 `''`）；本地空串放行，非空时校验有限/>0/≤1000，失败报 `drawing.section.scale_invalid`；
  否则调 `sectionViewCommand(..., angle, scale)`，保持唯一 `invoke('cad_command', ...)` 漏斗、
  `role="alert"` 错误行与成功 notice 行。无硬编码中文、无 storage、无新 IPC。
- i18n 新增 2 键（`drawing.section.scale`、`drawing.section.scale_invalid`，两目录成对，无占位符）；
  目录键总数 11011 → **11013**；`pending-copy.test.ts` 的 `TOTAL_KEYS` 与测试名同步为 11013。

## 5. 测试同步点

- 既有 `SectionViewInput` 构造点补 `hatch_scale: None`，既有断言（45°/0°/90°/30° 剖面线、
  轮廓、标签、viewport、CUTMARK、undo、拒绝、保存重开）未放宽，默认行为逐位一致。
- 新 `crates/cad-app/src/tests/drawing/section_hatch_scale.rs`（8 项）：
  `omitted_scale_and_scale_one_are_bit_identical_to_the_default_hatch`（None≡SCALE 1≡
  ANGLE 45 SCALE 1 整层行精确相等、诊断含 `hatch 45 deg, scale 1`、11 条斜率 +1 线；
  ANGLE 30 下 SCALE 1 与省略也逐位相等）；
  `scale_two_without_angle_doubles_the_45_degree_hatch_spacing`（5 条、45°、相邻截距差 25、
  法向距离 `(spacing/√2)*2`、端点矩形内、与默认数不同）；
  `angle_zero_scale_two_doubles_the_horizontal_hatch_spacing`（3 条、水平、y 步长
  `25/√2`、x 覆盖 0..100）；
  `angle_30_scale_half_halves_the_hatch_spacing`（19 条、方向 30°、法向偏移步长
  `(12.5/√2)*0.5`、端点矩形内、≤40）；
  `the_scale_changes_only_the_hatch_lines`（轮廓/标签/CUTMARK/viewport/order 精确不变）；
  `a_tiny_scale_truncates_the_hatch_at_the_cap`（`ANGLE 0 SCALE 0.1` → 恰好 40 条、步长
  `(12.5/√2)*0.1`）；
  `an_invalid_hatch_scale_is_refused_without_writing`（NaN/±inf/0/-0.5/1000.5 →
  `drawing.section_argument`、revision 不变；1000 上界接受）；
  `a_scaled_section_undoes_in_one_step`（一步 undo 移除 SECTION_/CUTMARK_ 层与第二个
  viewport，revision `before_cut + 2`）。
- 新 `crates/cad-ui-core/src/session/tests/tests_commands/section_arguments.rs`：
  解析测试 + 拒绝 27 组（含旧 13 组与新增 14 组 SCALE/重复/多值/越界等拒绝）+ 分派 6 个形式。
- `crates/cad-app/tests/drawing_section_view.rs` 新增 scale 保存/重开用例；
  `a_section_view_with_a_hatch_angle_survives_save_and_reinstall` 保持不变（除补字段）。
- 前端：新 `section-hatch-scale-panel.test.ts`（helper/面板源/两目录键）；
  `section-hatch-angle-panel.test.ts` 仅 helper 调用参数列表同步；`drawing-domain.test.ts`
  新增 scale 用例；`pending-copy.test.ts` TOTAL_KEYS 11013。

## 6. 主控验证命令（本 lane 全部 NOT RUN，**NOT VERIFIED**）

```bash
cargo test -p cad-app --lib section --locked
cargo test -p cad-ui-core --lib section --locked
cargo test -p cad-app --test drawing_section_view --locked
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py                 # 期望 11013 keys, 2 catalogs
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-fixture-manifest.py
```

## 7. 风险点

1. **全部验证 NOT RUN**：Rust/TS 编译与测试、clippy、fmt、npm、门禁脚本均未运行；所有断言与数值
   （5/3/19/40 条剖面线、步长、方向等）来自静态推导并用独立公式复核。若主控运行失败，请按 §2
   公式定位，不要放宽精确断言（尤其默认 45° 行精确相等与 SCALE 1 逐位等价）。
2. **上限 1000**：`SECTION_HATCH_SCALE_MAX = 1000.0` 对齐既有 `DRAWVIEW SCALE` 的
   `VIEW_SCALE_MAX = 1000.0`；解析器、宿主、前端 helper 与面板四处同界。若产品要求其它上限需四处
   同步并更新测试。
3. **45° 特判**：只有当 `angle_deg == 45.0 && scale == 1.0` 才走旧 45° 分支；
   `SCALE 1.0000000001` 或 `44.999999999` 走通用分支，几何接近但不保证与旧分支逐位相等
   （语义正确，按比例缩放）。
4. **通用分支的端点落在边界**：角点相切线经参数裁剪得到零长度而跳过（如 45° 的 `c=-100`、
   30° 的极值偏移），测试条数按此推导（5/19 条）；容差 1e-9。
5. **`HATCH_CAP` 截断**：小 scale 时多线按既有 `segments.len() < HATCH_CAP + 4` 截断，
   `ANGLE 0 SCALE 0.1` 恰好 40 条；这是既有守卫语义，不是新行为。测试未涉及超大矩形。
6. **诊断文案**：`scale {hatch_scale}` 用 `{}` 格式化 f64（`1.0` 打印为 `1`，`0.5` 打印
   `0.5`）；旧测试 `.contains("hatch 45 deg")` 仍匹配。全仓无对旧消息的精确断言需进一步放宽。
7. **i18n 键名**：新键 `drawing.section.scale`/`drawing.section.scale_invalid` 与 r172 的
   `drawing.section.angle*` 成对；总数 11013 已同步 `pending-copy.test.ts`。
8. **前端未经构建**：TS 仅在 Node 测试中执行 helper/源扫描（`test/*.ts` 不进 `tsc`）；
   `SectionPanel.tsx` JSX 未编译，类型检查以主控 `npm test && npm run build` 为准。
9. **行数**：`app_drawing_section.rs` 718、`drawtitle_argument.rs` 721、新测试 539、
   `SectionPanel.tsx` 97，全部 ≤1000。
