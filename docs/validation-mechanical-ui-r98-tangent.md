# 第 98 轮机械设计域：真实 `MATE TANGENT`（相切配合，圆柱面 + 平面）

全部验证 **NOT RUN**（本次 lane 只编辑源码、测试与文档，由主控统一运行）。

## 语义

- `MATE TANGENT` 不带标量；接受一个圆柱 B-Rep 面（`BrepSurface::Cylinder`，
  经 `MateRef::Axis { anchor, direction, radius }`）与一个平面 B-Rep 面
  （`BrepSurface::Plane`，`MateRef::Face`），两种选择顺序都可。
- **选择顺序 A：平面在前、圆柱在后**（第二组件为圆柱）：圆柱轴
  `d` 绕第二 anchor `a` 旋到与平面平行（`target = normalize(d - n(d·n))`；
  `|d·n|≈1` 时用确定性垂直回退 `cross(n, X)` / `cross(n, Y)`）；
  旋转绕 `a` 不改 `a`。`signed = dot(a - p, n)`，
  `target_dist = if signed < -1e-12 { -r } else { r }`；随后沿 `n` 平移
  `n * (target_dist - signed)`。结果：轴平行平面、轴到平面距离 = `r`、保持当前侧。
- **选择顺序 B：圆柱在前、平面在后**（第二组件为平面）：平面法向 `n` 绕平面
  anchor `p` 旋到与圆柱轴 `d` 垂直（`target = normalize(n - d(n·d))`；
  `|n·d|≈1` 时用同一确定性垂直回退）；绕 `p` 旋转保持 `p` 不动，新法向
  `n' = target`。`signed = dot(a - p, n')`（`a` 为第一圆柱 anchor），
  `target_dist = if signed < -1e-12 { -r } else { r }`；由于被移动的是平面，
  平移取 `n' * (signed - target_dist)`，使新的 `dot(a - p', n') = target_dist`
  （等价于把平面沿法向移到轴距 = `r` 的当前侧；注意与顺序 A 的符号相反）。
- 圆柱半径来自 `BrepSurface::Cylinder.radius`，经 `BrepPlacement.scale` 取绝对值
  缩放（`radius.abs() * placement.scale.abs()`）；`placement.apply` 用于 anchor，
  `placement.apply_direction` 用于方向，轴方向归一化。
- 保留自由度：求解只沿平面法向平移并绕第二 anchor 旋转；后续沿平面内/沿轴方向
  的滑动不被拉回，再次 `MATE TANGENT` 得到单位变换（no-op）且经 `has_mate`
  去重，配合表仍为 1 行、`objects` 为空。
- 当前侧：`signed < -1e-12` 取 `-r`，否则（含 `signed≈0`）取 `+r`。
- 重开：`tables/mates.json` 保存 `kind: "tangent"` 与两个 `brep:face:*` 键，
  `install_snapshot` 经 `apply_mates_to_database` 重新求解。
- `MATEFLIP` 不支持相切：`mateflip.unsupported_kind: tangent`（`flipped` 不被改动）。

## 拒绝码

- `assembly.mate.tangent_reference: a tangent mate needs one cylindrical face
  reference and one planar face reference`
  - 整组件（两个 INSERT）或整实体（`Body3d` 无子元素）；
  - 平面-平面、边-边、轴-轴、面-边；
  - 子元素/整组件混合。
- `assembly.mate.value: ...`：带标量（非 Distance/Angle 的 `value`）。
- `assembly.mate.unsupported_reference: ...`：既不是平面面、圆柱面也不是可解析
  网格边的子元素。
- `mateflip.unsupported_kind: tangent`。
- 查看器模式：`PermissionDenied`（由工作模式门禁拒绝）。

## `.ymodel` minor 79

- `cad-db`：`DocumentSnapshot::has_mate_tangent()`（mates 表存在
  `kind == "tangent"` 行）；`mate_alignment_tier.rs` 文档更新到 79。
- `cad-store-zip`：`FORMAT_MINOR_TANGENT_MATE = 79`；
  `document_minor` 在 `has_mate_concentric` **之前** 判定 `has_mate_tangent`；
  常量断言链加入 `FORMAT_MINOR_CONCENTRIC_MATE + 1 == FORMAT_MINOR_TANGENT_MATE`；
  `minor.rs` 顶部表格加 `tangent` 行 79；顶档断言改为
  `FORMAT_MINOR_TANGENT_MATE == cad_domain::ymodel::FORMAT_MINOR`；
  读 gate（`max_entry_bytes.rs`）在 minor < 79 且携带 `tangent` 行时以
  `ymodel.unsupported_minor` 拒绝。
- `cad-domain::ymodel::FORMAT_MINOR` 78 → **79**，文档说明新增 `79` 段。
- 普通 mates 行保持 minor 37，flipped/lock_rotation 保持 77，concentric 保持 78；
  tangent 行（含 `flipped` 与否）写 79。
- 测试：`crates/cad-store-zip/tests/mate_tangent_minor.rs` 覆盖
  - tangent 行写 79 并重开保留；
  - minor 78 带 tangent 被 `UNSUPPORTED_MINOR` 拒绝；
  - 普通/flipped/concentric 行保持旧档位；
  - minor 78 的 concentric 档仍可打开。
- 既有 pin：`crates/cad-store-zip/tests/archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs`
  的 `FORMAT_MINOR` 断言 78 → 79 并追加说明。

## 改动文件

Rust 领域/应用/存储：
- `crates/cad-domain/src/assembly.rs`：`MateKind::Tangent`（token `"tangent"`）、
  校验拒绝标量、token/roundtrip/带值拒绝单测。
- `crates/cad-app/src/assembly.rs`：注册 `mod mate_tangent`。
- `crates/cad-app/src/assembly/assembly_mate.rs`：`MateRef::Axis.radius`、
  `resolve_mate_ref` 取圆柱半径并按 placement 缩放；`sub_element_delta` 把
  `Tangent` 交给新模块；穷举 match 加 `Tangent`；测试 `axis()` 辅助补 radius。
- `crates/cad-app/src/assembly/mate_tangent.rs`（新）：相切 delta、回退、单测。
- `crates/cad-app/src/assembly/transform_is_noop.rs`：origin 分支
  `Concentric | Tangent => continue`。
- `crates/cad-app/src/app_assembly.rs`：`apply_mate` 的 Tangent 引用校验与
  `assembly.mate.tangent_reference`；`MATEFLIP` 文档说明；错误文案把圆柱面适用范围
  更新为 concentric 与 tangent。
- `crates/cad-app/src/command_id/ids.rs`：`MATE`/`MATEFLIP` 文档更新。
- `crates/cad-app/tests/assembly_tangent_mate.rs`（新）：两种顺序、滑动保留、
  二次 no-op/去重、placement 缩放半径、重开重解、MATEFLIP 拒绝、全部拒绝用例。
- `crates/cad-app/tests/assembly_roundtrip/assembly_roundtrip_mate_flip_and_lock_rotation.rs`
  与 `assembly_roundtrip.rs`：新增 `MATEFLIP` 拒绝 tangent 的枚举用例。

存储格式：
- `crates/cad-db/src/snapshot/mate_alignment_tier.rs`
- `crates/cad-store-zip/src/minor/format_minor_plain.rs`
- `crates/cad-store-zip/src/minor.rs`
- `crates/cad-store-zip/src/read/max_entry_bytes.rs`
- `crates/cad-domain/src/ymodel/mod.rs`
- `crates/cad-store-zip/tests/mate_tangent_minor.rs`（新）
- `crates/cad-store-zip/tests/archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs`

命令语法/UI：
- `crates/cad-ui-core/src/session/assembly_arguments.rs`：`MATE TANGENT` →
  `AssemblyMateSpec { kind: Tangent, value: None }`；拒绝文案列表加入 TANGENT。
- `crates/cad-ui-core/src/session/commands/argument_table.rs`：文档。
- `crates/cad-ui-core/src/session/tests/tests_mate.rs`：`MATE TANGENT`/`tangent`
  通过、`MATE TANGENT 30` 拒绝。
- `apps/desktop-ui/src/commands/argument-assembly-grammar.ts`：TANGENT 准入。
- `apps/desktop-ui/src/domains/assembly/mate-types.ts`：tangent 真实行
  (`MATE TANGENT`, 标签 `assembly.item.mate_tangent`)；`PENDING_MATE_KINDS` 置空。
- `apps/desktop-ui/src/domains/assembly/mate-kind.ts`：类型与 token 映射
  `tangent → assembly.mate.tangent`。
- `apps/desktop-ui/src/domains/assembly/MateList.tsx`：仅 `PENDING_MATE_KINDS`
  非空时渲染 `assembly.mates.pending`。
- `crates/cad-ui-core/i18n/{zh-CN,en}.json`：新增 `assembly.item.mate_tangent`
  （相切配合 / Tangent Mate）与 `assembly.mate.tangent`（相切 / Tangent）；
  `assembly.mates.pending` 更新为相切适用于圆柱面+平面的说明；
  `assembly.pending.more_mates` 列出包含相切在内的支持列表。
- 前端测试：`apps/desktop-ui/test/assembly-mates-panel.test.ts`、
  `assembly-domain.test.ts`、`ui-copy-clean-batch9.test.ts` 精确行/待定集/文案
  断言更新。

## 主控验证命令

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r98-tangent

cargo test -p cad-domain assembly --locked
cargo test -p cad-app --test assembly_tangent_mate --locked
cargo test -p cad-app --test assembly_concentric_mate --locked
cargo test -p cad-app --test assembly_roundtrip --locked
cargo test -p cad-ui-core session::tests::tests_mate --locked
cargo test -p cad-store-zip --test mate_tangent_minor --locked
cargo test -p cad-store-zip --test mate_concentric_minor --locked
cargo test -p cad-store-zip archive_two_writes_of_one_snapshot_are_byte_identical --locked

(cd apps/desktop-ui && node --test test/assembly-mates-panel.test.ts test/assembly-domain.test.ts test/ui-copy-clean-batch9.test.ts)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
cargo fmt --all -- --check
```

以上全部 **NOT RUN**（本 lane 未执行任何 cargo/npm/tsc/截图命令；仅对改动过的
Rust 文件运行了 `rustfmt --edition 2021` 做格式化，未运行 `cargo fmt --check`）。

## 风险点

1. 选择顺序 B 的平移符号：平面是被移动组件，必须用
   `n' * (signed - target_dist)`；按顺序 A 的 `target_dist - signed` 会把平面
   推到错误一侧且距离 ≠ `r`。实现与测试断言按几何等价式（保持当前侧、距离 = `r`）
   编写。
2. 半径缩放采用 `placement.scale.abs()`（镜像/负缩放时半径保持正长度）。
3. `assembly.mates.pending` 的 i18n key 仍保留（batch9 精确 key 清单要求其存在），
   但面板在 `PENDING_MATE_KINDS` 为空后不再渲染它；文案已不再声称相切“暂不支持”。
4. `assembly.mate.tangent` 同时作为配合类型标签（机械树/面板列表经
   `mateKindKey`）与相切相关文案；未映射的 `kind` 仍按 token 原样显示。
5. 新 i18n 键追加在目录末尾（键集两端一致），若其它测试按物理顺序比对目录需确认。
6. 未运行编译器；`MateRef::Axis` 新增 `radius` 后，任何外部（非本仓）模式匹配需要
   同步加 `radius`/`..`。仓库内所有匹配已 grep 更新。
