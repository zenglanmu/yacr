# 第 99 轮机械设计域（lane mates99）：圆柱–圆柱相切 + Quick Mates 加入同轴心/相切

全部验证 **NOT RUN**（本 lane 只编辑源码、测试与文档，由主控统一运行）。

## 1. Rust：`MATE TANGENT` 新增 Axis + Axis（两个圆柱 B-Rep 面，外切）

### 1.1 几何语义（`crates/cad-app/src/assembly/mate_tangent.rs`）

- `tangent_delta` 新增 `(MateRef::Axis, MateRef::Axis)` 分支；两个圆柱面参考各带
  `anchor`、`direction`、`radius`（`resolve_mate_ref` 已按 `BrepPlacement.scale.abs()`
  给出世界半径），任意选择顺序都是“第二组件相对第一组件移动”。
- **旋转**：`rotation = rotation_between(d2, d1)`（复用现有 helper；恰好反向时
  helper 用确定性垂直轴做 180° 旋转），`rotated = rotated_about(a2, &rotation)`；
  旋转绕第二 anchor `a2`，故 `a2` 不变。
- **平移**：`separation = a2 - a1`，`along = dot(separation, d1)`，
  `perp = separation - d1 * along`。
  - 目标轴距 `= |r1| + |r2|`（外切）。
  - 若 `|perp| < 1e-9`（共轴/同点）用确定性垂直方向
    `perpendicular_to(d1)`（`d1` 不接近 X 时 `normalize(cross(d1, X))`，否则
    `normalize(cross(d1, Y))`）作为径向；否则 `radial = normalize(perp)`。
  - `target = radial * (|r1| + |r2|)`，`translation = target - perp`
    （只改垂直分量，保持轴向位置）。
  - 返回 `Transform3::translation(t).matrix_mul(&rotated)`（先旋转后平移）。
- 结果：两轴平行（同向，`dot(d2', d1) = 1`）、轴线距离 = `r1 + r2`、保持当前
  径向侧（`radial` 方向不变）、轴向滑动自由度保留（`along` 不变）。再次求解
  `d2' = d1` 且 `perp' = target`，变换为恒等（no-op）；`has_mate` 去重不变。
- `flipped` 仍被 `tangent_delta` 最前面的 `if flipped { return None; }` 拒绝
  （`MATEFLIP` 对 `tangent` 仍返回 `mateflip.unsupported_kind: tangent`）。

### 1.2 接受/拒绝范围（`crates/cad-app/src/app_assembly.rs`）

- `MATE TANGENT` 的 `apply_mate` 现在接受：`Face + Axis`、`Axis + Face`（既有）与
  `Axis + Axis`（新增，两顺序）；拒绝 `Face + Face`、任何含 `Edge` 的组合、
  整组件（两个 INSERT）或整实体（`Body3d` 无子元素）、子元素/整组件混合。
  拒绝统一沿用错误码 `assembly.mate.tangent_reference`（文案更新为
  “two cylindrical face references or one cylindrical face reference and one
  planar face reference”）。
- 无需新 `MateKind`、无 `.ymodel` minor 变更（`tangent` 行仍写 minor 79）。
- `sub_element_delta` 的 tangent 入口直接委托 `tangent_delta`（无需改分支）；
  `transform_is_noop` 的 origin 分支仍对 `Tangent` 跳过（origin 选择被
  `apply_mate` 拒绝）；`resolve_mate_ref` 的 `MateRef::Axis` 注释已经覆盖
  concentric/tangent。

### 1.3 测试（均 NOT RUN）

- 新集成测试 `crates/cad-app/tests/assembly_tangent_cylinder.rs`（7 个用例）：
  1. `two_cylinders_are_made_externally_tangent_with_parallel_axes_and_kept_slides`：
     半径 3 与 5 的两圆柱初始偏移且轴倾斜；两轴平行同向、轴距 = 8、径向侧保持、
     轴向位置保持、二次求解 no-op 且去重、沿轴滑动 4 保持未拉回。
  2. `two_cylinders_are_made_tangent_in_the_reverse_selection_order`：选择顺序
     反转（先半径 5 后半径 3），只有第二选择组件移动，轴距 = 8。
  3. `coaxial_cylinders_use_the_deterministic_perpendicular_fallback`：共轴但
     anchor 沿轴分离 5 的两圆柱，使用确定性 +Y 回退偏移 8 并保留 z = 5。
  4. `a_cylinder_tangent_mate_survives_snapshot_reopen_and_re_solves`：移动第二
     圆柱偏离相切位置后 snapshot（`tables/mates.json` 的 `kind`、`sub_elements`、
     无 `value`/`flipped`），`install_snapshot` 到新 `HostController` 后重新求解
     到轴距 = 8。
  5. `mateflip_refuses_a_cylinder_tangent_mate_by_token`：`MATEFLIP` 以
     `mateflip.unsupported_kind: tangent` 拒绝，mate 行与几何不变。
  6. `cylinder_tangent_refuses_other_reference_shapes_by_name`：拒绝整组件、
     整实体、轴+边、平面+平面、面+边、圆柱面+整实体混合，均
     `assembly.mate.tangent_reference` 且不落 mate 行。
  7. `cylinder_tangent_refuses_a_scalar_and_viewer_mode`：带标量拒绝
     （`assembly.mate.value`），Viewer 模式拒绝（`PermissionDenied`）。
- 既有 `crates/cad-app/tests/assembly_tangent_mate.rs`：移除“轴/轴必被拒绝”
  的用例与文档说明，其余圆柱面+平面断言保持不变。
- `mate_tangent.rs` 单元测试新增 Axis+Axis（旋转、平移、径向保持、轴向滑动、
  二次求解 no-op）与共轴确定性回退用例；拒绝用例改为验证 Face+Face、Edge+Edge、
  Face+Edge、Edge+Axis、Axis+Edge 与两个 flipped 情形。

## 2. 前端：Quick Mates 菜单加入同轴心（Concentric）与相切（Tangent）

- `apps/desktop-ui/src/domains/mechanical/selection-quick-mates.ts`：
  `SELECTION_QUICK_MATES_ENTRIES` 按官方 Quick Mates 顺序为
  `coincident, concentric, parallel, tangent, more_mates`；新增行：
  - `mechanical.selection_toolbar.mate_concentric`，labelKey
    `assembly.item.mate_concentric`，icon `align`，command `MATE CONCENTRIC`；
  - `mechanical.selection_toolbar.mate_tangent`，labelKey
    `assembly.item.mate_tangent`，icon `align`，command `MATE TANGENT`。
  注释同步更新（不再写“only coincident/parallel”）。
- `apps/desktop-ui/src/domains/mechanical/selection-quick-mate-options.ts`：
  - `QuickMateKind` 扩展为 `'coincident' | 'concentric' | 'parallel' | 'tangent'`。
  - `quickMateFollowUps`：
    - `parallel` → `[Flip Alignment, Lock Rotation]`（顺序不变）；
    - `coincident` / `concentric` → `[Lock Rotation]`；
    - `tangent` → `[]`（不提供 Flip，也不提供 Lock Rotation）。
  - `quickMateKindOfCommand` 识别 `MATE CONCENTRIC` 与 `MATE TANGENT`。
  - `Flip Alignment` 仍只在 parallel 之后提供（不回退 r96 “Flip only after
    parallel”设计；`MATEFLIP` 对 tangent 拒绝、对 concentric 支持但 Quick Mates
    不展示）。
  - Host 真实约束核对：`crates/cad-app/src/app_assembly.rs` 的
    `MATE LOCKROTATION` 只要求两个**整组件**（`sub_elements` 为空），不校验前一条
    mate 的 kind；子元素选择（含同轴心/相切使用的圆柱面）按
    `assembly.mate.lockrotation_origin_only` 拒绝。因此 follow-up 模型按“最后
    dispatched kind”给出真实命令，具体选择形状仍由共享 `canCommand` 与 host 拒绝
    负责（与 r96 既有 coincident/parallel 行为一致）。
- `SelectionQuickMates.tsx`：菜单项数组驱动，无需功能改动（仅同步文件头注释）；
  follow-up 按钮由 `quickMateFollowUps` 驱动，`tangent` 返回空数组时不渲染按钮。
- i18n：复用已有 `assembly.item.mate_concentric` / `assembly.item.mate_tangent`
  （两目录均已有），未新增键。
- 测试更新（精确行集与断言按新事实，不放宽）：
  - `apps/desktop-ui/test/mechanical-selection-quick-mates.test.ts`：菜单五行
    id/labelKey/command/action/icon/顺序；`ARGUMENT_COMMANDS.MATE` 解析
    CONCENTRIC/TANGENT；concentric/tangent 行与 `mate-types.ts` 的 labelKey/command
    一致；enabled 的 `canCommand` 调用顺序为四条命令；follow-up 规则新增
    concentric → `[Lock Rotation]`、tangent → `[]`；kind mapper 四条命令。
  - `apps/desktop-ui/test/mechanical-quick-mate-options.test.ts`：follow-up
    规则、菜单五行 id 列表、kind mapper 四条命令。
  - `apps/desktop-ui/test/context-toolbar-preference.test.ts`：Quick Mates 模型的
    `command:` 集合更新为四条真实命令。

## 3. 改动文件清单

- `crates/cad-app/src/assembly/mate_tangent.rs`
- `crates/cad-app/src/app_assembly.rs`
- `crates/cad-app/src/assembly/transform_is_noop.rs`（仅注释同步）
- `crates/cad-app/tests/assembly_tangent_mate.rs`
- `crates/cad-app/tests/assembly_tangent_cylinder.rs`（新增）
- `apps/desktop-ui/src/domains/mechanical/selection-quick-mates.ts`
- `apps/desktop-ui/src/domains/mechanical/selection-quick-mate-options.ts`
- `apps/desktop-ui/src/domains/mechanical/SelectionQuickMates.tsx`
- `apps/desktop-ui/test/mechanical-selection-quick-mates.test.ts`
- `apps/desktop-ui/test/mechanical-quick-mate-options.test.ts`
- `apps/desktop-ui/test/context-toolbar-preference.test.ts`
- `docs/validation-mechanical-ui-r99-mates99.md`（本文）

未改动依赖/patch；未改 `apps/desktop-ui/src/domains/mechanical/ribbon.ts` 或任何
i18n 目录；未触碰 `docs/compatibility.md`（留待主控统一）。

## 4. 主控验证命令（全部 **NOT RUN**，由主控执行并记录真实结果）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r99-mates99
cargo fmt --all -- --check
cargo test -p cad-app --test assembly_tangent_mate --locked
cargo test -p cad-app --test assembly_tangent_cylinder --locked
cargo test -p cad-app --lib assembly::mate_tangent --locked
cargo test -p cad-app --lib assembly::assembly_mate --locked
cargo clippy -p cad-app --all-targets --locked -- -D warnings
(cd apps/desktop-ui && node --test test/mechanical-selection-quick-mates.test.ts test/mechanical-quick-mate-options.test.ts test/context-toolbar-preference.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

## 5. 风险与未运行项

- **NOT RUN**：以上所有 Rust/前端/脚本验证均未在本 lane 执行；本 lane 只做了
  `rustfmt --edition 2021` 格式化与人工源码/测试审阅。编译通过性、测试通过与
  行为结果均需主控实际运行确认。
- 圆柱–圆柱相切为合成 B-Rep 夹具测试；未做真实热路径/GPU/UI 交互运行验收。
- Quick Mates 新增行的标签与命令复用既有 i18n/命令语法；未新增 i18n 键。
- `MATE LOCKROTATION` 对子元素选择仍按宿主既有
  `assembly.mate.lockrotation_origin_only` 拒绝；Quick Mates follow-up 只看最后
  dispatched kind（与 r96 既有设计一致），不读取选择形状。
