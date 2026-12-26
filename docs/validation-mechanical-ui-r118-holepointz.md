# 第 118 轮机械设计域：`HOLE POINT` 在点 z 严格位于体内时以点 z 平面为孔顶面

分支：`solidworks/r118-holepointz`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r118-holepointz`，基于 main
`1821d6f8e`，含第 117 轮全部工作）。

**本 lane 的测试、编译、check、clippy、fmt 校验与其余门禁脚本全部 NOT RUN**：只编辑了源码、
测试与文档，所有验证由主控统一运行，运行事实全部 NOT VERIFIED。本 lane 仅用 `wc -l` 核对过
文件行数，并对本次改动的 Rust 文件运行过 `rustfmt --edition 2021`（仅格式化，不是构建/测试
证据）。

## 规则

只改 **`HOLE POINT` 形式**；显式中心 `HOLE <x> <y> ...`、`HOLE FACE ...` 的行为逐字不变。
几何仍只沿世界 `−Z` 切（`POINT` 形式没有法向/朝向变化）。

数据来源与既有代码同源：

- 点实体：`SemanticGeometry::Point(position)` 的 `position.z`（`pz`）；
- 体显示包围盒：`crate::app_extrude::body_display_bounds(&target.entity)` 的 `min.z` / `max.z`
  （与第 117 轮之前 `top_z = max.z`、高度 `max.z − min.z` 完全同源）。

判定（`crates/cad-app/src/app_hole/point_top.rs`）：

```text
top_z = pz                    若 min.z + 1e-9 < pz < max.z − 1e-9   （严格在体内）
top_z = max.z                 否则（pz ≤ min.z + 1e-9 或 pz ≥ max.z − 1e-9，
                                   含点 z 在底/顶边界、高于顶、低于底；非有限 z 也走此分支）
```

即：只有**严格**位于体显示包围盒 z 跨度内部的点 z 才成为孔顶面；边界（体底/体顶）与体外的点
沿用既有体顶面 `max.z`，旧行为逐字不变。风扇/别的拒绝码/选择校验/顺序/事务/诊断均未改；
没有新增 payload 字段、语法、schema 或 `FORMAT_MINOR`。

## 依赖 `top_z` 的量（全部自动随新孔顶变化）

1. **盲孔**：`subtract_cylinder` 的构造圆圆心 `(x, y, top_z)`，沿 `−Z` 拉伸 `depth`；
   切口 z 范围为 `[top_z − depth, top_z]`。不额外 clamp 到体底——与既有盲孔语义一致
   （既有显式孔没有沿深度的体内包含检查；深度只需有限、正且 `≤ MAX_EXTRUDE_DISTANCE`）。
2. **`THROUGH`**：令 `drop = |top_z − min.z|`，
   `margin = max(drop * 0.25, 1.0)`，`distance = drop + margin`。
   即 `distance = pz − min.z + max((pz − min.z) * 0.25, 1.0)`（当点在体内时）。
   这与既有公式 `height + max(height * 0.25, 1.0)` 相同，只是 `height` 的顶从 `max.z` 换成
   `top_z`。点 z=6、体 z 0..10 时：`drop = 6`、`margin = 1.5`、`distance = 7.5`，切到
   `z = −1.5`（低于体底 0）。
3. **`CBORE` / `CSINK`**：共享校验 `face_cutters::validate_features` 只看参数之间的大小关系
   （宽于主孔、盲孔沉头更浅等），**校验公式未改**；切刀位置以新的 `top_z` 为基准：
   - 沉孔圆柱从 `z = top_z` 向下 `counterbore.depth`；
   - 沉锥 `PrimitiveSpec::Cone { origin.z = top_z − height, radius_bottom = 主孔半径,
     radius_top = 沉孔半径, height }`，锥口在 `top_z`；
   - 先切沉头/锥，再切主孔，调用顺序不变。
4. **`THREAD <nominal>`**：构造圆圆心 `(x, y, top_z)`（r117 不变式：圆心 z = 孔顶 z），
   `normal = (0, 0, 1)`、`radius = nominal / 2`；`hole.applied` 原文未改，`hole.thread`
   消息未改；`outcome.objects` 无 `THREAD` 时仍只有体 id，有 `THREAD` 时为 `[体, 圆]`。

`hole.applied` 成功消息仍写 `from z={top_z}`，因此点 z 在体内时消息里的 `z` 就是新的点 z
平面（不新增诊断说明，消息模板逐字不变）。

## 代码改动

- `crates/cad-app/src/app_hole/point_top.rs`（新，39 行）：`top_z(point_z, min_z, max_z)` 与
  `vertical_distance(top_z, min_z, blind_depth)` 两个纯函数；严格体内容差常量 `1e-9`。
- `crates/cad-app/src/app_hole.rs`（890 行）：`hole_selected_body` 在 `POINT` 分支保留
  `point_z = Some(point.z)`（显式形式为 `None`），`top_z` / `distance` 改由 `point_top`
  计算；模块/函数文档中“`POINT` 忽略点 z”的旧句改写为上述规则，并写明 `THREAD`/`FACE` 的
  `top_z` 来源差异。`FACE` 分支（在本段之前返回）未改。
- `crates/cad-app/src/app_hole/thread.rs`（120 行）：仅模块文档更新（`POINT` 的圆平面规则），
  实现未改。
- `crates/cad-app/src/tests/drawing/hole_point.rs`（458 行）：仅模块/注释文案更新；既有断言
  未放宽。既有夹具点 z 为 `99.0`（体 0..1，高于顶）与 `0.0`（体底边界），均走 `top_z = max.z`
  旧行为，因此全部既有测试继续成立。
- `crates/cad-app/src/tests/drawing/hole_point_z.rs`（新，494 行，7 个测试）：
  自建 `[0, 10]^3` 精确盒（用既有 `plane_face`，真实 tessellator 得显示包围盒 0..10）+
  `FakeHoleModeler` 记录；覆盖：
  1. 点 `(5, 5, 6)` + `HOLE POINT 5 2`（直径 5、盲深 2）：切口顶 `z = 6`、底 `z = 4`
     （断言 `Extrude` 圆心 z=6、distance=2、方向 `−Z`；与旧顶 10 可区分），原位替换、
     revision +1、`hole.applied`、一步 undo；
  2. 同点 + `HOLE POINT 5 THROUGH`：distance = `6 + max(6 * 0.25, 1.0) = 7.5`，切到
     `z = −1.5 < 0`；
  3. 同点 + `CBORE 8 1`：沉孔 `z ∈ [5, 6]`（半径 4、深 1），主孔 `z ∈ [4, 6]`
     （半径 2.5、深 2），4 次调用顺序 `extrude/subtract/extrude/subtract`；
     同点 + `CSINK 8 90`（盲深 2）：锥高 `1.5`、锥底 `z = 4.5`、锥口 `z = 6`；
  4. 同点 + `THREAD 6`：唯一构造圆 `center = (5, 5, 6)`、`radius = 3`、`normal = +Z`、
     `construction = true`；切削调用仍 2 次；`outcome.objects = [体, 圆]`；
     `hole.thread` 消息 `cosmetic thread Ø6 (construction circle) at the hole top`；
  5. 点 z ∈ {0, 10, 12, −3}（体 0..10）：记录到的 `HoleCall` 序列与显式中心形式
     （无点 z，`top = 10`）**逐字相等**；
  6. 点 z = 6（体内）但 XY = (12, 5) 在包围盒外：`hole.outside_body`、零 kernel 调用、
     revision/实体数不变、无 undo；
  7. 点 z = 6 + 盲深 8：不 clamp 到体底，按给定深 8 切到 `z = −2`（既有盲孔语义）。
- `crates/cad-app/src/tests/drawing/mod.rs`（560 行）：注册 `mod hole_point_z;`。

## 边界 / 风险点

1. **只沿 `−Z`**：点 z 在体内时孔顶是 `z = pz` 的水平平面，但仍沿世界 `−Z` 切；不要求点落在
   体表面，也不沿体表面法向（法向切孔仍是 `HOLE FACE` 形式）。
2. **仅用显示包围盒**：`min.z`/`max.z` 是显示网格顶点的轴对齐包围盒（既有同源），不是任意形体
   的精确体内判定；对非凸/倾斜体，夹在包围盒 z 跨度内但实际在实体外的点仍会被当作孔顶。
   这是本轮范围的显式边界（沿用既有包围盒语义）。
3. **盲孔不 clamp**：点 z 提高后，盲深可能穿出体底；这是既有语义（无沿深度的体内包含检查），
   不是本轮新增行为（测试 7 钉住）。
4. **`THROUGH` margin 随 `top_z` 变**：`drop = top_z − min.z` 也进入 margin，所以点 z 在体内
   时 `distance` 比旧顶面更短（6→7.5 vs 10→12.5），仍保证越过体底（`7.5 > 6`）。
5. **CBORE/CSINK 的“是浅盲孔”校验不含体高**：wider/shallower 判定只看 `depth` 与
   `counterbore.depth` / `countersink` 高度，与 `top_z` 无关（既有公式逐字保留）；位置随
   `top_z` 移动，未新增沿体深的限制。
6. **非有限点 z**：`NaN`/`±∞` 的比较为假 → 沿用体顶 `max.z`（不新增拒绝码）；点 XY 的
   `hole.coordinate` 校验与选择拒绝保持不变。
7. **未改 `hole_thread.rs` 既有测试**：其点 z=99（高于体顶）仍走体顶，注释/断言仍成立；
   `hole.applied` 原文未改以保护既有断言。
8. **未验证运行事实**：编译/测试/clippy/fmt/门禁全部由主控运行；若主控失败，优先检查
   `hole_point_z.rs` 中 `plane_face`/`BrepShell` 的可见性、`HoleInput` 字面量字段、以及
   `point_top::top_z` 的类型推断。

## 主控验证命令（全部 NOT RUN）

```text
cargo test -p cad-app --lib hole_point --locked
cargo test -p cad-app --lib hole_point_z --locked
cargo test -p cad-app --lib hole_thread --locked
cargo test -p cad-app --lib hole --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-app --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

以上命令在本 lane 全部 NOT RUN；结果以主控实际输出为准（本 lane 未运行 cargo test/build/check、
npm、tsc、截图或其它门禁脚本；仅运行过 `wc -l` 与对本次改动的 Rust 文件运行 `rustfmt`）。
本 lane 改动不涉及前端/TS/TSX/i18n/payload/语法，故未列前端命令。

## 变更文件

- `crates/cad-app/src/app_hole.rs`（890 行）
- `crates/cad-app/src/app_hole/point_top.rs`（新，39 行）
- `crates/cad-app/src/app_hole/thread.rs`（仅文档注释；120 行）
- `crates/cad-app/src/tests/drawing/hole_point.rs`（仅注释/断言说明；458 行）
- `crates/cad-app/src/tests/drawing/hole_point_z.rs`（新，494 行）
- `crates/cad-app/src/tests/drawing/mod.rs`（注册新测试模块；560 行）
- `docs/validation-mechanical-ui-r118-holepointz.md`（本文件）
