# 第 134 轮机械设计域：`HOLE ... THREAD` 再追加 5 个公制细牙标准名（15→20）

分支：`solidworks/r134-threadextra2`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r134-threadextra2`，基于 main
`5b31432a7`，含第 133 轮全部工作；第 120 轮粗牙 9 个、第 122 轮细牙 6 个）。

**本 lane 的编译、测试、check、clippy、fmt、前端测试/构建/tsc、截图与门禁脚本全部
NOT RUN**：只编辑了源码、测试、i18n 与文档，所有验证由主控统一运行。运行事实全部
NOT VERIFIED。

## 范围

- `HOLE ... THREAD` 值 token 追加 5 个标准公制细牙规格（名称规范形 `M` 大写、`x` 小写；
  输入大小写不敏感，如 `m3x0.35`/`M3X0.35` → `M3x0.35`）：
  `M3x0.35`（3 / 0.35 / 2.7）、`M4x0.5`（4 / 0.5 / 3.5）、`M5x0.5`（5 / 0.5 / 4.5）、
  `M14x1.5`（14 / 1.5 / 12.5）、`M18x1.5`（18 / 1.5 / 16.5）。
- 既有 15 个标准名（r120 粗牙 9 + r122 细牙 6）表值逐字保留；标准名总数 15→20。
- 语法层、载荷（`thread_standard = Some(规范名)`、`thread_nominal = Some(公称)`）、宿主底孔校验、
  构造圆半径 `nominal / 2`、`hole.thread` 成功诊断、事务/撤销均沿用既有逻辑，仅扩表。
- 数值 `THREAD <nominal>` 行为完全不变（`thread_standard = None`，无底孔校验）。
- 无 schema / `.ymodel` minor 变化：`thread_standard` 只存在于进程内 `HoleInput`，不持久化；
  未新增命令名、未新增 i18n 键。
- 未改 assembly、约束栈、`app_hole/face_region.rs`、`hole_face*` 测试、其它面板、其它 i18n
  命名空间、依赖、patch；grep `M20x1.5` / `M6x0.75` 于 `crates/cad-host` 无 HOLE 语法镜像测试需同步。
- 契约测试仍是合成夹具 + fake modeler；无真实内核 / GPU / 渲染 / 真机 / GUI 交互 / 视觉证据。

## 标准表（唯一权威：Rust `crates/cad-app/src/app_hole/thread.rs`）

ISO 公制螺纹（公称直径 mm、螺距 mm、底孔钻径 mm），按公称大小交织排序，共 20 行：

| 名称 | 公称直径 | 螺距 | 底孔钻径 | 类型 |
|---|---|---|---|---|
| M3 | 3.0 | 0.5 | 2.5 | 粗牙（r120） |
| M3x0.35 | 3.0 | 0.35 | 2.7 | 细牙（r134 新增） |
| M4 | 4.0 | 0.7 | 3.3 | 粗牙（r120） |
| M4x0.5 | 4.0 | 0.5 | 3.5 | 细牙（r134 新增） |
| M5 | 5.0 | 0.8 | 4.2 | 粗牙（r120） |
| M5x0.5 | 5.0 | 0.5 | 4.5 | 细牙（r134 新增） |
| M6 | 6.0 | 1.0 | 5.0 | 粗牙（r120） |
| M6x0.75 | 6.0 | 0.75 | 5.2 | 细牙（r122） |
| M8 | 8.0 | 1.25 | 6.8 | 粗牙（r120） |
| M8x1 | 8.0 | 1.0 | 7.0 | 细牙（r122） |
| M10 | 10.0 | 1.5 | 8.5 | 粗牙（r120） |
| M10x1.25 | 10.0 | 1.25 | 8.8 | 细牙（r122） |
| M12 | 12.0 | 1.75 | 10.2 | 粗牙（r120） |
| M12x1.25 | 12.0 | 1.25 | 10.8 | 细牙（r122） |
| M14x1.5 | 14.0 | 1.5 | 12.5 | 细牙（r134 新增） |
| M16 | 16.0 | 2.0 | 14.0 | 粗牙（r120） |
| M16x1.5 | 16.0 | 1.5 | 14.5 | 细牙（r122） |
| M18x1.5 | 18.0 | 1.5 | 16.5 | 细牙（r134 新增） |
| M20 | 20.0 | 2.5 | 17.5 | 粗牙（r120） |
| M20x1.5 | 20.0 | 1.5 | 18.5 | 细牙（r122） |

新增 5 行来源说明：值取常用公制细牙底孔钻径表（`M3x0.35`→2.7、`M4x0.5`→3.5、
`M5x0.5`→4.5、`M14x1.5`→12.5、`M18x1.5`→16.5；螺距仅文档化，不参与校验）。
交织顺序（Rust 表、语法名表/错误消息列表、前端表/解析/select 选项同序）：

```text
M3, M3x0.35, M4, M4x0.5, M5, M5x0.5, M6, M6x0.75, M8, M8x1,
M10, M10x1.25, M12, M12x1.25, M14x1.5, M16, M16x1.5, M18x1.5, M20, M20x1.5
```

四处镜像必须一致：

- Rust `crates/cad-app/src/app_hole/thread.rs`：`METRIC_THREADS: [MetricThread; 20]`
  （`name`/`nominal`/`pitch`/`tap_drill`；宿主校验的唯一来源）。
- 语法层 `crates/cad-ui-core/src/session/commands/hole_grammar.rs`：
  `METRIC_THREAD_NAMES: [(&str, f64); 20]`（名称 → 公称直径；底孔/螺距校验只在宿主）。
- 前端 `apps/desktop-ui/src/domains/mechanical/hole.ts`：`METRIC_THREADS`（`name`/`nominal`/
  `tapDrill`，20 行，顺序与 Rust 表一致）。
- 语法层前端 `apps/desktop-ui/src/commands/argument-hole-grammar.ts`：
  `METRIC_THREAD_NAMES` 列 20 个名称用于本地 token 语法（按大写比较）。

## 语法（`hole_grammar.rs` / `argument-hole-grammar.ts`）

```text
HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> | CSINK <diameter> <angle>] [THREAD <nominal|standard>]
HOLE POINT <diameter> <depth|THROUGH> [CBORE <diameter> <depth> | CSINK <diameter> <angle>] [THREAD <nominal|standard>]
HOLE FACE <diameter> <depth|THROUGH> [CBORE <diameter> <depth> | CSINK <diameter> <angle>] [THREAD <nominal|standard>]
```

- `THREAD` 值 token：
  - 数值：沿用既有 `parse_signed_decimal` + 有限/正/`<= 1_000_000` 语义，
    `thread_nominal = Some(n)`、`thread_standard = None`；行为不变。
  - 标准名：20 个（9 粗 + 11 细），**大小写不敏感**（`m3x0.35`、`M3X0.35` 接受），规范化为
    `M3x0.35`（`M` 大写、`x` 小写）；解析为 `thread_nominal = Some(公称)`、
    `thread_standard = Some("M3x0.35")`。标准名不经过数值长度上限（表内公称都 `<= 20`）。
  - 未知 token（`M8x1.5`、`M7x1`、`M8x`、`M6x1`、`M7`、`xyz` 等）→ `hole.thread`，消息：
    `hole.thread: HOLE THREAD takes a positive finite nominal diameter or a standard metric
    thread M3, M3x0.35, M4, M4x0.5, M5, M5x0.5, M6, M6x0.75, M8, M8x1, M10, M10x1.25,
    M12, M12x1.25, M14x1.5, M16, M16x1.5, M18x1.5, M20 or M20x1.5; got <text>`。
  - `THREAD` 仍必须在最后（三种形式、`CBORE`/`CSINK` 之后）；缺值、多 token、错序、
    `CBORE`+`CSINK` 组合规则不变（`hole.invalid_payload`）。
- 前端 `argument-hole-grammar.ts`：`THREAD` 值 token 允许 `isPositiveDecimal` 或 20 个
  标准名之一（`toUpperCase` 比较，接受 `x`/`X`）；未知 token 拒绝；token 计数逻辑不变
  （`THREAD` + 1 值，rest 长度 2 或 5）。

## 宿主校验（`crates/cad-app/src/app_hole/thread.rs`，切削前、零写入）

顺序沿用第 120/122 轮：

1. `thread_standard = Some(name)`：在 20 行标准表中大小写不敏感解析（`eq_ignore_ascii_case`）。
   - 未知/损坏字符串（手工 payload 的 `M8x1.5`、`M7`、`bogus` 等）→ `hole.thread:
     unknown standard metric thread `<name>`; expected M3, M3x0.35, M4, M4x0.5, M5, M5x0.5,
     M6, M6x0.75, M8, M8x1, M10, M10x1.25, M12, M12x1.25, M14x1.5, M16, M16x1.5,
     M18x1.5, M20 or M20x1.5`（防御，零写入）。
   - 主孔 `diameter` 与该标准底孔钻径不相等（`(diameter - tap_drill).abs() > 1e-6`）→
     `hole.thread_standard: <NAME> needs the <tap:.2> tap-drill hole diameter, got <diameter:.2>`。
     例：`M3x0.35` + 2.5 → `hole.thread_standard: M3x0.35 needs the 2.70 tap-drill hole
     diameter, got 2.50`。
     该检查在 `hole.thread_diameter` **之前**（例：M3x0.35 + 直径 2.5 → `hole.thread_standard`）。
2. 既有 `thread_nominal` 校验照旧：非有限/≤0 → `hole.thread`；`> 1_000_000` → `hole.thread`；
   `nominal <= 主孔 diameter` → `hole.thread_diameter`。新细牙公称恒大于底孔，合法细牙不会触发
   `hole.thread_diameter`；数值 `THREAD` 仍走该检查。
3. 构造圆半径 `nominal/2`（如 M3x0.35 → 1.5、M14x1.5 → 7.0、M18x1.5 → 9.0）、`hole.thread`
   成功诊断文本 `cosmetic thread Ø<nominal> (construction circle) at the hole top`
   （如 `Ø3`、`Ø14`、`Ø18`）、圆心/法向/构造属性/事务/一步撤销/
   `outcome.objects = [body, circle]` 均不变。
4. `CBORE`/`CSINK` 大口径不参与底孔校验（沉孔/锥口不是主孔直径）。
5. 数值 `THREAD 6`：`thread_standard = None`，**无底孔校验**，仅 `nominal > 主孔直径` 与既有
   数值范围检查不变。

## 前端（`apps/desktop-ui`）

- `src/domains/mechanical/hole.ts`：
  - `METRIC_THREADS` 扩到 20 行（按公称交织顺序：`M3, M3x0.35, M4, M4x0.5, M5, M5x0.5, M6,
    M6x0.75, M8, M8x1, M10, M10x1.25, M12, M12x1.25, M14x1.5, M16, M16x1.5, M18x1.5,
    M20, M20x1.5`）。
  - `metricThread(value)` 保持 `toUpperCase()` 比较，接受 `m3x0.35`/`M3X0.35` 并返回规范名
    `M3x0.35`。
  - `holeCommand` 标准名路径不变：本地校验 `Math.abs(d - standard.tapDrill) <= 1e-6`，
    不匹配返回 `null`；匹配则追加 ` THREAD <规范名>`。
- `src/domains/mechanical/HolePanel.tsx`：`<select>` 选项由
  `METRIC_THREADS.map(entry => <option key={entry.name} value={entry.name}>{entry.name}</option>)`
  生成，自动列出 5 个新选项（顺序由表顺序决定）；选中行为不变（`setThread(standard.name)` +
  `setDiameter(String(standard.tapDrill))`）；未改该文件。
- `src/commands/argument-hole-grammar.ts`：20 个名称（按大写比较）或正数；未知拒绝。

## i18n（`crates/cad-ui-core/i18n/zh-CN.json` / `en.json` 成对）

- 更新 `hole.hint`（两目录）：列出的标准公制螺纹扩展为粗牙 + 细牙 20 个（按交织顺序含
  `M3x0.35`、`M4x0.5`、`M5x0.5`、`M14x1.5`、`M18x1.5`），并保留“标准螺纹需要对应底孔钻径”
  与“不是标准孔体”的说明。
- `hole.point_hint` / `hole.face_hint` 未列具体规格名（只写 `<nominal|standard>`），未改。
- 未新增 i18n 键；TS/TSX 无硬编码中文；未使用 `enum`/`namespace`/参数属性；相对导入带 `.ts`/`.tsx`。

## 测试（全部 NOT RUN）

### Rust 语法（`crates/cad-ui-core/src/session/tests/tests_commands/`）

- `hole_thread_arguments.rs`：既有 `hole_thread_refuses_unknown_standard_names_as_hole_thread`
  对 `hole.thread` 消息的断言由 15 名列表同步为 20 名列表（`M6x1` 仍按未知拒绝）。
- `hole_thread_fine_arguments.rs`：
  - 未知细牙消息列表断言由 15 名同步为 20 名（`M8x1.5` 仍未知）。
  - 新增 `hole_thread_extra_fine_parses_all_five_designations_on_all_three_forms`：5 个新规格
    × 3 形式（显式 `1 2 4 12` / `POINT 4 12` / `FACE 4 THROUGH`）× 3 种大小写（规范名、
    全小写、`X` 大写）逐一解析，断言 `thread_standard` 规范名、`thread_nominal` 公称、
    形式标志（`center_from_point`/`center_from_face`）、显式无沉头、`FACE` 保持 `THROUGH`。
  - 既有 6 细牙解析/粗牙/数值测试不变。

### Rust 应用（`crates/cad-app/src/tests/drawing/hole_thread_fine.rs`）

- 既有 4 个细牙测试（6 规格）不变；新增 2 个测试：
  1. `hole_extra_fine_thread_accepts_all_five_new_standards_at_their_tap_drill`：5 个新规格
     逐一用表内底孔钻径成功；构造圆圆心 `(0.5,0.5,1.0)`、半径 `公称/2`
     （M3x0.35 → 1.5、M4x0.5 → 2.0、M5x0.5 → 2.5、M14x1.5 → 7.0、M18x1.5 → 9.0）、
     `hole.thread` 消息 `cosmetic thread Ø<公称> (construction circle) at the hole top`、
     revision +1、shell id 7、`outcome.objects = [body, circle]`。
  2. `hole_extra_fine_thread_refuses_the_wrong_tap_drill_with_zero_writes`：
     M3x0.35+2.5、M4x0.5+3.3、M5x0.5+4.2、M14x1.5+14、M18x1.5+17.5 →
     `hole.thread_standard`，revision/实体数/undo/内核调用/圆均不变；精确断言 M3x0.35+2.5
     的消息 `hole.thread_standard: M3x0.35 needs the 2.70 tap-drill hole diameter, got 2.50`。
- 既有粗牙测试 `hole_thread_standard.rs` 与数值测试 `hole_thread.rs` 不变。

### 前端（`apps/desktop-ui/test/mechanical-hole.test.ts`）

- `METRIC_THREADS` 表断言由 15 行同步为 20 行（名称/公称/底孔，交织顺序）与 Rust 表一致。
- `metricThread` 新增 `m3x0.35`/`M4X0.5` 规范名、` M5x0.5 ` 底孔、`M14x1.5` 公称、
  `m18x1.5` 底孔断言；既有 `M8x1.5`/`M7x1`/`M8x` 仍返回 `null`。
- `holeCommand` 新增 `m3x0.35`/`M4X0.5` → 规范名 `THREAD M3x0.35`/`THREAD M4x0.5`、
  `M5x0.5`/`M14x1.5`/`M18x1.5` 底孔接受、`M3x0.35` + 3.3 返回 `null`。
- `ARGUMENT_COMMANDS.HOLE.parse`：合法列表新增 5 个新规格的显式/`POINT`/`FACE` 与
  CBORE/CSINK 组合、小写及 `X` 大写形式；拒绝列表保留既有未知项。
- i18n hint 断言新增 `M3x0.35`、`M14x1.5`、`M18x1.5`（中英），并新增“20 名列表按表顺序”
  的整段子串断言（英文 `, ` / 中文 `、`）。
- HolePanel 的 `METRIC_THREADS.map` 选项断言不变（选项自动来自表）。

## 主控验证命令（全部 NOT RUN）

```text
cargo test -p cad-ui-core hole_thread_fine_arguments --locked
cargo test -p cad-ui-core hole_thread_arguments --locked
cargo test -p cad-app --lib hole_thread_fine --locked
cargo test -p cad-app --lib hole_thread_standard --locked
cargo test -p cad-app --lib hole_thread --locked
cargo check -p cad-ui-core --all-targets --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-ui-core -p cad-app --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && node --test test/mechanical-hole.test.ts)
(cd apps/desktop-ui && npm test)
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-i18n.py
cargo test -p cad-host --locked   # 确认 HOLE 语法/payload 镜像无回归（grep 无 THREAD 镜像）
```

以上命令在本 lane 全部 NOT RUN；结果以主控实际输出为准（本 lane 未运行 cargo test/build/check、
npm、tsc、截图或其它门禁）。

## 边界与风险点

1. **仅追加 5 个细牙规格**：`M3x0.35`、`M4x0.5`、`M5x0.5`、`M14x1.5`、`M18x1.5`；其它细牙
   （如 `M8x1.5`、`M7x1`、`M8x`）、粗牙带螺距后缀（`M6x1`）、英制 UNC/UNF、管螺纹均不支持，
   按 `hole.thread` 或 `hole.invalid_payload` 拒绝；不开放自定义螺距。
2. **标准名只校验底孔直径**：不校验螺距（表值仅文档化）、不校验螺纹深度、公差/等级；
   不校验 CBORE/CSINK 口径；数值 `THREAD` 不做底孔校验。
3. **装饰圆仍非真实螺纹几何**：没有螺旋/牙型/小径；只是孔口顶面半径 `公称/2` 的构造圆。
4. **名称规范化**：规范形 `M` 大写、`x` 小写（`M3x0.35`）；语法、宿主查询与前端 `metricThread`
   都按大写比较（大小写不敏感）。
5. **校验顺序**：标准表解析（`hole.thread`）→ 底孔钻径（`hole.thread_standard`）→
   `thread_nominal` 有限/正/上界（`hole.thread`）→ `nominal > 主孔直径`
   （`hole.thread_diameter`）。手工 payload 的 `thread_standard = Some` 且
   `thread_nominal = None` 仍返回 `Ok(None)`；未知标准名先被 `hole.thread` 拒绝。
6. **`thread_standard` 不持久化**：`.ymodel` 无 schema/minor 变化；重开文档后构造圆仍在，
   但标准名不保存。
7. **前端本地校验与宿主双保险**：面板 `holeCommand` 在标准名 + 直径不等于底孔时返回 `null`
   并显示 `hole.thread_standard_invalid`；宿主仍独立校验并返回 `hole.thread_standard` 原文。
8. **未验证运行事实**：所有编译/测试/前端/i18n 门禁均由主控执行；本 lane 不声称任何测试
   通过或 UI 运行正常。若运行失败，优先检查：固定数组长度（Rust `[MetricThread; 20]` /
   `[(&str, f64); 20]`）、`hole_thread_arguments.rs` 与 `hole_thread_fine_arguments.rs`
   的 20 名消息列表断言、`mechanical-hole.test.ts` 表/解析/整段 hint 顺序断言。

## 变更文件

- `crates/cad-app/src/app_hole/thread.rs`（20 行标准表、文档、`hole.thread` 列表消息）
- `crates/cad-ui-core/src/session/commands/hole_grammar.rs`（20 个名称镜像、`hole.thread` 消息、文档）
- `crates/cad-ui-core/src/session/drawing_arguments/hole_argument.rs`（文档更新）
- `crates/cad-ui-core/src/session/tests/tests_commands/hole_thread_arguments.rs`（消息列表同步）
- `crates/cad-ui-core/src/session/tests/tests_commands/hole_thread_fine_arguments.rs`
  （消息列表同步 + 新 5 规格三形式/大小写解析测试）
- `crates/cad-app/src/tests/drawing/hole_thread_fine.rs`（新 5 规格宿主成功/错底孔零写入测试）
- `crates/cad-ui-core/i18n/zh-CN.json`、`en.json`（`hole.hint` 成对更新 20 名）
- `apps/desktop-ui/src/domains/mechanical/hole.ts`（`METRIC_THREADS` 20 行、文档）
- `apps/desktop-ui/src/commands/argument-hole-grammar.ts`（20 个名称、文档）
- `apps/desktop-ui/test/mechanical-hole.test.ts`（表/`metricThread`/`holeCommand`/解析/hint 断言）
- `docs/validation-mechanical-ui-r134-threadextra2.md`（本文件）
