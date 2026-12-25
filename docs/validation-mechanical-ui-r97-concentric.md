# 第 97 轮机械设计域：真实 `MATE CONCENTRIC`（同轴心配合，圆柱面 B-Rep 参考）

本 lane 落地“同轴心”配合的第一片：两个圆柱 B-Rep 面（`BrepSurface::Cylinder`）的轴线对齐。
`MATE CONCENTRIC` 不带标量；第二条轴线与第一条共线且方向一致（默认），保留沿轴的滑动自由度；
`MATEFLIP` 反向轴方向（180° 旋转）。持久化用 `.ymodel` minor 78 档。

## 验证状态

**全部 NOT RUN**。按主控约束，本 lane 没有运行 `cargo test` / `cargo build` / `cargo check` /
`npm test` / `npm run build` / `npx tsc` / 截图或其它验证脚本；只编辑源码、测试与文档。
下面“主控验证命令”供主控执行，所有结果以主控实跑为准。

## 语义

- **圆柱面参考**：`brep:face:<shell>/<face>` 在 `BrepSurface::Plane` 之外接受
  `BrepSurface::Cylinder { origin, axis, .. }`。`resolve_mate_ref` 应用 `BrepData::placement`
  得到世界 anchor 与单位方向（归一化失败返回 `None`）；解析结果为 `MateRef::Axis { anchor,
  direction }`。平面仍解析为 `MateRef::Face`，网格边仍为 `MateRef::Edge`，行为不变。
  圆柱面参考**只**被 `Concentric` 接受；其它配合（重合/平行/垂直/距离/角度/锁/锁定旋转）拿到
  Axis 时以 `assembly.mate.concentric_reference` 拒绝。
- **轴线对齐**：`sub_element_delta(Concentric, …)` 要求两个 ref 都是 Axis（否则 `None`）。
  `target = if flipped { -d1 } else { d1 }`；`rotation = rotation_between(d2, target)`，绕第二条
  轴线的 anchor `a2` 旋转；平移把 `a2` 移到第一条轴线上离它最近的点
  `closest = a1 + d1 * dot(a2 - a1, d1)`。返回 `translation.matrix_mul(&rotated)`。
  因此解算后第二条轴线过 `closest`、方向平行 `d1`（flipped 时反向）；`dot(closest - a1, d1)`
  与解算前的轴向投影相同，**沿轴滑动自由度保留**（不强行对齐 `a1` 的轴向位置）。
- **再次求解 no-op**：轴线已共线且方向已对齐时，`rotation_between` 返回单位旋转，
  `closest - a2` 在容差内为零，`transform_is_noop` 为真，求解器不写任何实体。
  重复 `MATE CONCENTRIC` 同一对圆柱面经 `has_mate` 去重，配合表保持 1 行、`objects` 为空。
- **flipped**：`MateKind::Concentric` 加入 `MATEFLIP` 的可翻转集合（要求 2 个子元素）。翻转后
  `target = -d1`，`rotation_between(d2, -d1)` 为 180° 旋转（两端反向），平移仍把 anchor 拉回
  第一条轴线并保留轴向投影。`MateRow.flipped` 沿用 round 96 字段，缺省 false 省略。
- **整组件拒绝**：`apply_mate` 对 `Concentric` 且未选子元素（两个整组件 INSERT，或直接选
  整 body 而无脸/边键）以 `assembly.mate.concentric_reference` 拒绝；平面-平面、边-边、面-边混合、
  圆柱-平面混合同样以 `assembly.mate.concentric_reference` 拒绝；`value` 非 None 走既有
  `assembly.mate.value`；Viewer 模式按 `PermissionDenied` 拒绝。
- **原点求解分支**：`solved_mate_entities` 的原点分支对 `MateKind::Concentric` 直接
  `continue`（命令层已拒绝整组件同轴心，防御性不猜 placement）。

## 改动

### 领域与持久化

- `crates/cad-domain/src/assembly.rs`
  - `MateKind` 新增 `Concentric`（serde snake_case / token `"concentric"`）。
  - 校验沿用表规则：Concentric 不带标量（`value` 必须 None，带值报
    `assembly.mate.value`），`flipped` 允许；`sub_elements` 仍要求非空时恰好两个非空键。
  - 单元测试：token/roundtrip（flipped false/true）、拒绝带值、旧行（缺 `value`/`flipped`）
    解码为 `None`/`false`。
- `crates/cad-app/src/assembly/assembly_mate.rs`
  - `MateRef` 新增 `Axis { anchor, direction }`；`resolve_mate_ref` 对 Cylinder 应用 placement
    后返回 Axis；`canonical_sub_element` 对 `brep:face:` 委托 `resolve_mate_ref`，圆柱键通过。
  - `sub_element_delta` 增加 Axis-Axis 的 `Concentric` 分支（上文语义）；Axis 与其它 kind /
    非 Axis 混选返回 `None`。平面/边既有分支不变。
  - 注释/错误措辞更新为“planar face, a cylindrical face (concentric mates only) or a linear
    mesh edge”。
  - 单元测试：轴线对齐与轴向滑动保留、二次求解单位变换、flipped 反向 180°、平面/边/混合与
    非 Concentric 配合拒绝 Axis。
- `crates/cad-app/src/app_assembly.rs`
  - `apply_mate` 增加 Concentric 引用校验（见上）；`same_kind` 对 Concentric 要求 Axis-Axis，
    其它 kind 仍 Face-Face/Edge-Edge 且拒绝 Axis；`has_mate` 去重照旧。
  - `flip_last_mate`（`MATEFLIP`）可翻转集合加入 `(Concentric, 2)`，注释同步。
  - 错误文案更新为包含圆柱面（仅同轴心）。
- `crates/cad-app/src/assembly/transform_is_noop.rs`
  - 原点分支 match 增加 `MateKind::Concentric => continue`。
- `crates/cad-app/src/command_id/ids.rs`：`Mate` / `MateFlip` 文档注释同步 Concentric。
- `crates/cad-ui-core/src/session/assembly_arguments.rs`：`MATE CONCENTRIC` 解析为
  `AssemblyMateSpec { kind: Concentric, value: None }`；不支持提示加入 CONCENTRIC。
- `crates/cad-ui-core/src/session/commands/argument_table.rs`：MATE selector 文档注释同步。
- `crates/cad-ui-core/src/session/tests/tests_mate.rs`：`MATE CONCENTRIC` / `concentric` 无值语法
  通过、`MATE CONCENTRIC 30` 拒绝。

### `.ymodel` format minor 78

- `crates/cad-domain/src/ymodel/mod.rs`：`FORMAT_MINOR` 77 → **78**，追加 minor 78 说明。
  只有 mates 行 `kind == "concentric"` 时抬高到 78；普通 mates 行保持 37，flipped /
  lock_rotation 行保持 77。pre-78 reader 拒绝未知 kind 而不是忽略。
- `crates/cad-db/src/snapshot/mate_alignment_tier.rs`：新增
  `DocumentSnapshot::has_mate_concentric()`（扫描 `TableKind::Mates` 行 `kind == "concentric"`）。
- `crates/cad-store-zip/src/minor/format_minor_plain.rs`：
  `FORMAT_MINOR_CONCENTRIC_MATE = 78`、与 77 相邻的常量断言；`document_minor` 顶部先判
  `has_mate_concentric()` 返回 78，再判 `has_mate_alignment()` 返回 77。
- `crates/cad-store-zip/src/read/max_entry_bytes.rs`：minor < 78 的档案若
  `has_mate_concentric()`，以 `ymodel.unsupported_minor` 拒绝（早于 77 的 mate alignment gate）。
- `crates/cad-store-zip/src/minor.rs`：tier 表登记 78；顶层断言改为
  `FORMAT_MINOR_CONCENTRIC_MATE == cad_domain::ymodel::FORMAT_MINOR`，并断言
  `FORMAT_MINOR_MATE_ALIGNMENT == FORMAT_MINOR_CONCENTRIC_MATE - 1`。
- `crates/cad-store-zip/tests/archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs`：
  顶层 minor 固定值 77 → 78，说明文字追加。
- 新测试 `crates/cad-store-zip/tests/mate_concentric_minor.rs`：
  - `concentric` 行写入 → minor 78 且重开保留 `sub_elements`、无 `value`；
  - `flipped: true` 的 `concentric` 行仍为 78；
  - 普通 `parallel` 行仍为 37、`flipped` 行仍为 77；
  - minor 77 归档带 concentric 行按 `ymodel.unsupported_minor` 拒绝；
  - minor 77 无 concentric 归档仍可打开。

### 前端

- `apps/desktop-ui/src/commands/argument-assembly-grammar.ts`：MATE 无值种类加入 `CONCENTRIC`。
- `apps/desktop-ui/src/domains/assembly/mate-types.ts`：新增第 7 行
  `{ id: 'concentric', labelKey: 'assembly.item.mate_concentric', command: 'MATE CONCENTRIC', value: null }`；
  `PENDING_MATE_KINDS` 仅剩 `['tangent']`。
- `apps/desktop-ui/src/domains/assembly/mate-kind.ts`：`MateKindToken` 增加 `'concentric'`，
  `mateKindKey('concentric')` → `assembly.mate.concentric`。
- `apps/desktop-ui/src/domains/assembly/MateList.tsx`：注释改为仅相切 pending。
- i18n 双目录（键集一致）：
  - 新增 `assembly.item.mate_concentric`（zh “同轴心配合” / en “Concentric Mate”）；
  - 新增 `assembly.mate.concentric`（zh “同轴心” / en “Concentric”）；
  - `assembly.mates.pending` → 仅相切（zh “相切配合暂不支持。” / en “Tangent mates are not supported yet.”）；
  - `assembly.pending.more_mates` → 支持列表追加同轴心（zh “…锁定与同轴心。” /
    en “…lock and concentric are available.”）。
- 测试更新：
  - `apps/desktop-ui/test/assembly-mates-panel.test.ts`：7 行 id/command/labelKey/value 精确断言；
    pending 仅 `['tangent']`；`MATE CONCENTRIC` 现在是真实行；
  - `apps/desktop-ui/test/assembly-domain.test.ts`：语法接受 `CONCENTRIC`/`concentric`、
    拒绝 `CONCENTRIC 30`；
  - `apps/desktop-ui/test/ui-copy-clean-batch9.test.ts`：pending 断言仅相切（并断言不含同轴），
    more_mates 断言支持列表含同轴心。

### 新增 cad-app 集成测试

`crates/cad-app/tests/assembly_concentric_mate.rs`（夹具：两个带圆柱面 0 + 平面面 1 + 单三角
显示网格的 Body3d；一个含两个 INSERT 组件的数据库）：

- `MATE CONCENTRIC` 后第二条轴线与第一条重合（anchor 到第一条线距离 < 1e-9、方向点积 ≈ 1）、
  轴向投影 z=7 保留；再次求解不写对象且去重；
- 组件被平移离开轴线（+4,-3,+2）后再次求解被拉回轴线，且轴向 z=9 保留；
- `MATEFLIP` 后轴方向反向（点积 ≈ -1）、anchor 仍在轴线上、轴向滑动保留；第二次求解重开
  （snapshot → 新 `HostController::install_snapshot`）保留 `kind == "concentric"`、
  `flipped == true` 与反向解；
- 拒绝：整组件选择、平面-平面、边-边、面-边混合、圆柱-边混合、圆柱面配合到非 Concentric
  都以 `assembly.mate.concentric_reference` 拒绝；标量走 `assembly.mate.value`；Viewer 模式
  `PermissionDenied`。

## 主控验证命令

```bash
# Rust
cargo test -p cad-domain assembly --locked
cargo test -p cad-app --test assembly_concentric_mate --locked
cargo test -p cad-app --test assembly_face_mate --locked
cargo test -p cad-app --test assembly_roundtrip --locked
cargo test -p cad-app --lib assembly --locked
cargo test -p cad-db --lib snapshot --locked
cargo test -p cad-store-zip --test mate_concentric_minor --locked
cargo test -p cad-store-zip --test mate_alignment_minor --locked
cargo test -p cad-store-zip --lib minor --locked
cargo test -p cad-store-zip --test archive --locked
cargo test -p cad-ui-core --lib tests_mate --locked
cargo test -p cad-host --lib mechanical --locked

# 前端
(cd apps/desktop-ui && npm test)

# 格式/静态门禁（主控按常规全量跑）
cargo fmt --all -- --check
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

以上全部 **NOT RUN**。

## 风险点 / 未验证假设

1. **未编译**：`MateKind` 的所有穷举 match（`token()`、`sub_element_delta`、
   `solved_mate_entities`、`apply_mate` 的 `(kind, value)` match）、`MateRef` 的所有 match、
   `match (first_ref, second_ref)` 均只人工核对；需主控编译确认。
2. **圆柱 B-Rep 夹具**：集成测试的 `cylinder_body` 手工构造 `BrepSurface::Cylinder` + 空
   loops + 单三角显示网格，未经过内核 tessellation/有效性校验；`resolve_mate_ref` 只按
   shell/face id 与 surface 解析，预期可用，但需实跑确认 `transform_geometry` 对精确体
   placement 的合成与测试断言一致。
3. **旋转轴向选择**：`rotation_between` 对非平行/反平行取 `cross(from,to)`；本测试的轴从 +X
   转到 +Z 唯一确定，flipped 时 180° 旋转轴由 helper 决定（+Z 轴情形 helper 选 X 轴），
   只断言轴方向与 anchor，不锁定具体旋转轴。
4. **minor 表**：`FORMAT_MINOR_CONCENTRIC_MATE = 78`、新常量断言链、`max_entry_bytes.rs` 拒绝
   gate、`archive_two_writes_*` 的 78 固定值以及 `minor.rs` 顶层断言均未编译；若其它并行
   lane 同时抬高 `FORMAT_MINOR`，合并时需按新旧事实统一。
5. **前端精确断言**：`assembly-mates-panel.test.ts` 新增第 7 行与 pending 集断言；若其它
   lane 同时调整 mate 面板/ribbon，需合并后核对。`MateTypeCommand` 无 icon 字段，故只在
   表格行使用既有 labelKey（`assembly.item.mate_concentric`），未新增 ribbon 按钮。
6. **i18n key**：新增 `assembly.item.mate_concentric` 与 `assembly.mate.concentric`；两目录
   键集已人工核对一致，需 `check-i18n.py` 实跑确认无静态 key 遗漏。
