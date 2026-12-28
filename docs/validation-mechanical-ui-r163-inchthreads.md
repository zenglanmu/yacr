# 第 163 轮机械设计域：`HOLE ... THREAD` 追加 10 个统一英制 UNC/UNF 标准（20→30）

分支：`solidworks/r163-inchthreads`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r163-inchthreads`，基于 main
`aa968df6f`，含第 162 轮全部工作；第 120 轮公制粗牙 9 个、第 122 轮细牙 6 个、
第 134 轮细牙 5 个，合计公制 20 个不变）。

**本 lane 的编译、测试、check、clippy、前端测试/构建/tsc、截图与门禁脚本全部
NOT RUN**：只编辑了源码、测试、i18n 与本文档，所有验证由主控统一运行。运行事实全部
NOT VERIFIED。编辑时仅用 `rustfmt --edition 2021` 对 5 个改动的 Rust 文件做了本地格式化
（不是 `cargo fmt --check` 门禁，门禁仍 NOT RUN）。

## 范围

- `HOLE ... THREAD` 值 token 追加 10 个统一英制 UNC/UNF 规格（名称原样保留 `/` 与 `-`）：
  `1/4-20`、`1/4-28`、`5/16-18`、`5/16-24`、`3/8-16`、`3/8-24`、`7/16-14`、
  `1/2-13`、`1/2-20`、`5/8-11`。
- 既有 20 个 ISO 公制粗牙/细牙表值、顺序、校验与构造圆行为逐字不变；标准名总数 20→30
  （公制 20 + 统一英制 10；英制追加在公制之后）。
- `pitch` 只文档化（`25.4 / TPI`，不参与校验）；`tap_drill` 用标准英寸钻头直径 × 25.4
  的精确表值（mm）；宿主仍要求主孔 `diameter` 与表的 `tap_drill` 相差 `<= 1e-6`。
- 语法层、载荷（`thread_standard = Some(规范名)`、`thread_nominal = Some(公称)`）、
  宿主底孔校验、构造圆半径 `nominal / 2`、`hole.thread` 成功诊断、事务/撤销均沿用既有
  逻辑，仅扩表。数值 `THREAD <nominal>` 行为完全不变（`thread_standard = None`，无底孔
  校验）。
- 无 schema / `.ymodel` minor 变化：`thread_standard` 只存在于进程内 `HoleInput`，不持久化；
  未新增命令名/命令 ID、未新增 i18n 键（键集 11006 不变，`pending-copy` 的 `TOTAL_KEYS`
  不变）、未改依赖/patch。
- 未改 assembly、约束栈、`app_hole/face_region.rs`、`hole_face*` 测试、其它面板、其它 i18n
  命名空间、`app_hole/thread.rs` 以外的宿主模块（`app_hole.rs` 仅文档注释同步）；
  grep `M3x0.35`/`M20x1.5` 于 `crates/cad-host` 无 HOLE 语法镜像测试需同步。
- 契约测试仍是合成夹具 + fake modeler；无真实内核 / GPU / 渲染 / 真机 / GUI 交互 / 视觉证据。

## 标准表（唯一权威：Rust `crates/cad-app/src/app_hole/thread.rs`）

新增统一英制 UNC（粗牙）/ UNF（细牙）10 行（公称直径、螺距、底孔钻径单位 mm）：

| 名称 | 类型 | 公称直径 | 螺距（`25.4 / TPI`） | 底孔钻径（标准钻头换算 mm） |
|---|---|---|---|---|
| 1/4-20 | UNC | 6.35 | 1.27 | 5.1054（#7 = 0.201 in） |
| 1/4-28 | UNF | 6.35 | `25.4 / 28.0` | 5.4102（#3 = 0.213 in） |
| 5/16-18 | UNC | 7.9375 | `25.4 / 18.0` | 6.5278（F = 0.257 in） |
| 5/16-24 | UNF | 7.9375 | `25.4 / 24.0` | 6.9088（I = 0.272 in） |
| 3/8-16 | UNC | 9.525 | 1.5875 | 7.9375（5/16 in） |
| 3/8-24 | UNF | 9.525 | `25.4 / 24.0` | 8.4328（Q = 0.332 in） |
| 7/16-14 | UNC | 11.1125 | `25.4 / 14.0` | 9.921875（25/64 in = 0.390625） |
| 1/2-13 | UNC | 12.7 | `25.4 / 13.0` | 10.715625（27/64 in = 0.421875） |
| 1/2-20 | UNF | 12.7 | 1.27 | 11.509375（29/64 in = 0.453125） |
| 5/8-11 | UNC | 15.875 | `25.4 / 11.0` | 13.49375（17/32 in = 0.53125） |

公制 20 行（`METRIC_THREADS: [MetricThread; 20]`）逐字未变。交织顺序：公制表
`M3..M20x1.5` 保持原顺序，英制表在上述 10 行内按公称从小到大排列，统一列表/下拉/错误消息
均按「公制 20 个后追加英制 10 个」顺序（`THREAD_STANDARDS`）。

Rust 表结构（`app_hole/thread.rs`）：

- 保留 `MetricThread` / `METRIC_THREADS`（20）；新增 `InchThread`
  （`name`/`nominal`/`pitch`/`tap_drill`，`nominal`/`pitch` 与 `MetricThread` 一样标
  `#[allow(dead_code)]` 仅文档化）与 `INCH_THREADS: [InchThread; 10]`。
- 新增 `inch_thread(name)`（`eq_ignore_ascii_case` 且 `trim`）与统一查找
  `thread_standard(name) -> Option<(&'static str, f64, f64)>`（先查 `METRIC_THREADS`
  再查 `INCH_THREADS`，返回规范名/公称/底孔）。
- `validate_thread` 改为经 `thread_standard(name)` 解析，使用返回的规范名与底孔做
  `hole.thread_standard` 拒绝文案；`thread_nominal` 的设置仍由语法层按公称写入。

## 同步点（全仓）

### 1. 宿主（`crates/cad-app`）

- `src/app_hole/thread.rs`：上节表格/结构/统一查找；`validate_thread` 校验顺序不变：
  标准名解析（未知 → `hole.thread`）→ 主孔 `diameter` 与 `tap_drill` 差 `> 1e-6`
  （→ `hole.thread_standard`，在 nominal 校验之前）→ 既有 nominal 有限/正/`<= 1_000_000`
  （→ `hole.thread`）与 `nominal <= 主孔直径`（→ `hole.thread_diameter`）。
  未知标准名文案更新为：
  `unknown thread designation `<name>`; expected an ISO metric coarse or fine thread M3, M3x0.35,
  M4, M4x0.5, M5, M5x0.5, M6, M6x0.75, M8, M8x1, M10, M10x1.25, M12, M12x1.25, M14x1.5, M16,
  M16x1.5, M18x1.5, M20, M20x1.5, or a unified inch UNC/UNF thread 1/4-20, 1/4-28, 5/16-18,
  5/16-24, 3/8-16, 3/8-24, 7/16-14, 1/2-13, 1/2-20, 5/8-11`。
  底孔不匹配文案格式不变：`hole.thread_standard: <NAME> needs the <tap:.2> tap-drill hole
  diameter, got <diameter:.2>`（例：`1/4-20` + 5.0 →
  `hole.thread_standard: 1/4-20 needs the 5.11 tap-drill hole diameter, got 5.00`）。
- `src/app_hole.rs`：仅模块文档同步（30 个标准名：`METRIC_THREADS` 20 +
  `INCH_THREADS` 10；不再写「20 个」）。
- `src/command_payload/payload_extra/hole.rs`：仅 `HoleInput`/模块文档同步（标准名可为
  公制 20 或统一英制 10；英制名含 `/` 与 `-`）；`HoleInput` 字段/类型/序列化不变。

### 2. 会话语法（`crates/cad-ui-core`）

- `src/session/commands/hole_grammar.rs`：
  - 新增 `INCH_THREAD_NAMES: [(&str, f64); 10]`（名称 → 公称 mm，顺序同 Rust 表）与
    `inch_thread_name`，统一 `thread_standard_name`（先公制后英制），`parse_thread` 改用
    统一查找；规范名原样存 `thread_standard`，公称存 `thread_nominal`。
  - 未知标准名错误文案更新为列出 30 个标准名（公制 20 后追加“`or a unified inch UNC/UNF
    thread 1/4-20, 1/4-28, 5/16-18, 5/16-24, 3/8-16, 3/8-24, 7/16-14, 1/2-13, 1/2-20,
    5/8-11`”），仍以 `got {nominal}` 结尾；数值路径、长度边界、token 位置规则不变。
  - `HOLE`/`HOLE POINT`/`HOLE FACE` 三种形式的 token 计数/顺序规则不变（英制名是单 token，
    空白分词即可）。
  - 模块/函数文档同步。
- `src/session/drawing_arguments/hole_argument.rs`：仅模块文档同步（公制 20 或英制 10）。

### 3. 前端（`apps/desktop-ui`）

- `src/domains/mechanical/hole.ts`：
  - 类型 `ThreadStandard`（`name`/`nominal`/`tapDrill`），`MetricThread` 保留为类型别名；
  - `METRIC_THREADS` 20 行逐字不变；新增 `INCH_THREADS` 10 行（同上表）；
  - 新增 `THREAD_STANDARDS = [...METRIC_THREADS, ...INCH_THREADS]`（30 行，公制在前、
    英制在后）；
  - 新增 `inchThread(value)` 与统一 `threadStandard(value)`（`trim` + `toUpperCase`
    比较，返回规范表项；未知返回 `null`）；`metricThread` 仍只查公制表（既有行为）；
  - `holeCommand` 标准名路径改用 `threadStandard`：本地 `|d - tapDrill| <= 1e-6` 校验，
    不匹配返回 `null`，匹配追加 ` THREAD <规范名>`（`1/4-20` 原样）。
- `src/commands/argument-hole-grammar.ts`：新增 `INCH_THREAD_NAMES` 10 名；
  `isThreadValue` 接受 `isPositiveDecimal` 或公制 20 或英制 10 之一；未知 token（如
  `1/4-32`）拒绝；token 计数逻辑不变。
- `src/domains/mechanical/HolePanel.tsx`：导入 `THREAD_STANDARDS` 与 `threadStandard`；
  `<select>` 选项由 `THREAD_STANDARDS.map` 生成（20+10=30 项，公制后英制）；选中后填入
  `standard.name` 与 `standard.tapDrill`；`invalidKey` 用 `threadStandard(thread) !== null`
  区分 `hole.thread_standard_invalid`；未改 UI 文案结构/i18n 键，TSX 无硬编码中文。

### 4. i18n（`crates/cad-ui-core/i18n/{zh-CN,en}.json`）

- 只修改 `hole.hint` 值（两目录成对）：标准螺纹列表由公制 20 名扩为 30 名（公制 20 后
  追加统一英制 UNC/UNF 10 名，表顺序），并说明可追加的“标准螺纹”含公制与英制；保留
  “标准螺纹需要对应底孔钻径”“在孔口顶面创建公称直径的螺纹装饰构造圆（不改变切削几何）”
  “不是标准孔体”说明。
- 键集不变（两目录各 11006 个键），无占位符变化，未新增键；`pending-copy` `TOTAL_KEYS`
  不变、`ui-copy-clean-batch10` 的 `draw.kind.*` 扫描不受影响（`hole.hint` 非 `draw.kind.*`，
  新文案无 DEV 词/无参考商业软件名）。

## 测试同步（全部 NOT RUN）

### Rust 语法（`crates/cad-ui-core/src/session/tests/tests_commands/`）

- `hole_thread_arguments.rs`：未知公制名消息断言由 20 名列表同步为 30 名列表（`M7` 仍
  拒绝，含 `got M7` 断言）。
- `hole_thread_fine_arguments.rs`（191→313 行）：
  - 未知细牙消息列表断言同步为 30 名（`M8x1.5` 仍拒绝）。
  - 新增 3 个测试：
    1. `hole_thread_inch_parses_all_ten_designations_on_all_three_forms`：10 个英制名 ×
       三种形式（显式 `1 2 5 12 THREAD <name>` / `POINT 5 12` / `FACE 5 THROUGH`）逐一解析，
       断言 `thread_standard = Some(规范名)`、`thread_nominal = Some(公称)`、形式标志、
       显式无沉头、`FACE` 保持 `THROUGH`；
    2. `hole_thread_inch_combines_with_cbore_and_csink_and_keeps_numeric_threads`：英制名
       与 `CBORE`/`CSINK` 组合（显式/POINT/FACE），以及数值 `THREAD 6` 与公制 `M6` 路径
       不变；
    3. `hole_thread_inch_refuses_unknown_designations_as_hole_thread`：`1/4-32`、
       `1/4-20UNC`、`#10-24`、`1/4`、`1/4x20`、`1/2-12`、`5/8-10`、`3/16-20` 在三形式/
       带 CBORE 时均以 `hole.thread` 拒绝；消息含 30 名列表与 `got 1/4-32`。

### Rust 应用（`crates/cad-app/src/tests/drawing/`）

- `hole_thread_fine.rs`（378→616 行）新增 4 个测试（旧 4 个细牙/5 个细牙测试与公制粗牙测试
  `hole_thread_standard.rs`、数值测试 `hole_thread.rs` 均未变）：
  1. `hole_inch_thread_accepts_all_ten_standards_at_their_tap_drill`：10 个英制名逐一用
     表内底孔成功；构造圆圆心 `(0.5,0.5,1.0)`、半径 `公称/2`（如 1/4-20 → 3.175、
     5/8-11 → 7.9375）、`hole.thread` 消息
     `cosmetic thread Ø<公称> (construction circle) at the hole top`、revision +1、
     shell id 7、`outcome.objects = [body, circle]`；
  2. `hole_inch_thread_refuses_the_wrong_tap_drill_with_zero_writes`：10 个错误底孔用例 →
     `hole.thread_standard`，revision/实体数/undo/内核调用/圆均不变；精确断言 1/4-20 +
     5.0 的消息 `hole.thread_standard: 1/4-20 needs the 5.11 tap-drill hole diameter, got
     5.00`；
  3. `hole_inch_thread_tolerance_unknown_names_and_nominal_check`：`1/4-20` 底孔
     `5.1054 ± 5e-7` 在 1e-6 内接受、`+1e-5` 拒绝；带首尾空格的 `" 5/8-11 "` 在宿主
     解析成功；未知/损坏英制名（`1/4-32`、`1/4-20UNC`、`#10-24`、`1/4`、`1/4x20`、
     `5/8-10`、`3/16-20`）→ `hole.thread` 零写入；标准名通过底孔校验后仍执行既有 nominal
     检查（nominal = 底孔 → `hole.thread_diameter`；NaN → `hole.thread`，均零内核调用）；
  4. `hole_inch_thread_works_for_the_point_form_and_cbore`：`HOLE POINT` + `THREAD 1/4-20`
     圆心取点 XY/body top、半径 3.175；`CBORE` 大口径不替代英制底孔校验、构造圆仍用 6.35
     公称。

### 前端（`apps/desktop-ui/test/mechanical-hole.test.ts`；第 271 轮拆分后英制表用例移至 `mechanical-hole-thread.test.ts`、命令行 admission 用例移至 `mechanical-hole-command.test.ts`）

- 导入增加 `INCH_THREADS`、`THREAD_STANDARDS`、`threadStandard`。
- 新增 `the unified inch thread table mirrors the host and the builder fills its tap drill`：
  10 行 `INCH_THREADS` 名称/公称/底孔深比较；`THREAD_STANDARDS.length === 30` 且顺序为
  公制 20 + 英制 10；`metricThread('1/4-20') === null`；`threadStandard` 对 `' 1/4-20 '`、
  公称/底孔、`M6` 公制名、未列英制名（`1/4-32`/`1/4-20UNC`/`#10-24`）返回期望；
  10 个英制名逐一 `holeCommand` 填底孔成功（含首尾空格规范化）、显式/POINT/FACE/CBORE、
  错误底孔（5.0）与 `1/4-32` 返回 `null`、3/8-24 不接受 3/8-16 底孔。
- `ARGUMENT_COMMANDS.HOLE.parse` 合法列表新增 10 个英制例（显式/POINT/FACE/CBORE/
  CSINK），拒绝列表新增 `1/4-32`、`1/4-20UNC`、`#10-24`、`POINT ... 1/4-32`、
  `FACE ... 5/8-10`。
- 面板源断言同步：`THREAD_STANDARDS.map`（原 `METRIC_THREADS.map`）、
  `threadStandard(thread) !== null`（原 `metricThread(thread) !== null`）、`invalidKey`
  正则中的 `threadStandard`；新增 `doesNotMatch(source, /METRIC_THREADS/)`。
- i18n hint 断言：新增中英 `1/4-20`、`5/8-11` 正则；整段列表断言由 20 名同步为 30 名
  （公制 20 名后接 `; unified inch UNC/UNF ...` / `；统一英制 UNC/UNF ...`，按表顺序），
  断言说明文字由 “20 standards” 改为 “30 standards”。
- 行数：测试文件 801→915 行（≤1000）。

## 边界与行为

- 公制 20 名（表值、顺序、大小写规范化 `M`/`m`、`x`/`X`）完全不变；英制名只含数字、`/`、
  `-`，`eq_ignore_ascii_case`/`toUpperCase` 比较与表名等价。
- 英制名在命令行/语法中是单个 token（空白分词；`1/4-20` 不拆成 `/` 或 `-` 片段）；
  三种 `HOLE` 形式的参数形状、`THREAD` 必须在最后、`CBORE`/`CSINK` 与 `THREAD` 组合
  校验不变。
- 宿主/语法均 `trim` 标准名；前端 `holeCommand` 输出规范名。不认识的英制名
  （`1/4-32` 等）在宿主 → `hole.thread`，在语法层 → `hole.thread`，在前端语法 →
  本地拒绝（`isThreadValue` 为 false），在前端 builder → `null`。
- 底孔比较用精确表值（mm）与 `1e-6` 容差；`pitch`（`25.4 / TPI`）只文档化，不参与任何
  校验；构造圆半径 `nominal / 2` 用英制公称（如 1/4-20 = 6.35 → 3.175；5/8-11 = 15.875
  → 7.9375）；圆心/法向/构造属性/事务/一步撤销/`outcome.objects = [body, circle]` 均不变。
- 英制标准名通过底孔校验后仍走既有 nominal 校验（`nominal > 主孔直径`、有限正数、
  `<= 1_000_000`）；`CBORE`/`CSINK` 大口径不参与底孔比较；数值 `THREAD <nominal>` 与
  公制标准名路径完全不变。
- `thread_standard` 仅在进程内 `HoleInput`，不持久化，无 schema/minor 变化；无新命令 ID、
  无新 i18n 键、无依赖/patch 改动。

## 主控验证命令（全部 NOT RUN）

```text
cargo test -p cad-app --lib hole --locked
cargo test -p cad-ui-core --lib hole --locked
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && node --test test/mechanical-hole.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-command-docs.py
python3 scripts/check-file-naming.py
```

- `cargo test -p cad-app --test *hole*`：已核对 `crates/cad-app/tests/` 下没有名称匹配
  `*hole*` 的集成测试文件，该命令不适用（非跳过）；`hole` 契约测试均在
  `crates/cad-app/src/tests/drawing/hole_thread*.rs` 的 lib 测试内，由上面的
  `cargo test -p cad-app --lib hole` 覆盖。
- 以上命令全部 NOT RUN；主控运行后若出现格式/断言/编译差异，以主控结果为准。

## 风险点

- 所有测试未运行：新增测试/文案/表值的编译与运行正确性 NOT VERIFIED；尤其需主控运行
  `cargo test -p cad-ui-core --lib hole`、`cargo test -p cad-app --lib hole` 与
  `node --test test/mechanical-hole.test.ts`。
- 只改了允许范围内的文件；未改 `docs/mechanical-command-target.md` 台账、`docs/compatibility.md`
  与第 163 轮验收文档（由主控统一记录）。
- 新未知标准名文案（“unknown thread designation … ISO metric … unified inch …”）若其它未
  grep 到的断言引用旧串需由主控在合并时核对；已 grep 全仓旧串（`expected M3`、`20 ISO`、
  `20 standards`）仅剩本轮有意保留的文档/表描述。
- 英制表值来自任务给定数据（英寸钻头 × 25.4，四舍五入到表值小数位），`pitch` 表达式保留
  `25.4 / TPI`；宿主与前端表必须一致（本 lane 已逐行核对，测试将再次约束）。
- `HolePanel.tsx` 下拉选项顺序为公制 20 后英制 10；若将来需要按公称全局排序，需同时改
  Rust/语法/前端四处顺序与测试。
- `rustfmt --edition 2021` 本地格式化已执行（非门禁）；`cargo fmt --check` 仍 NOT RUN。
