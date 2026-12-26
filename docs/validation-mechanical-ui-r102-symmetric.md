# 第 102 轮机械设计域：真实 `MATE SYMMETRIC`（对称配合，两平面面 + 对称平面面）

全部验证 **NOT RUN**（本次 lane 只编辑源码、测试与文档，由主控统一运行）。

## 语义

- `MateKind::Symmetric`（token `"symmetric"`）不带标量；`MateTable` 拒绝带 `value`
  的行（`assembly.mate.value`）。`flipped` 可存储（`MateTable` 允许），但
  `MATEFLIP` 拒绝对称配合。
- 对称配合需要**恰好三个选中子元素**，且都必须解析为平面 B-Rep 面
  （`BrepSurface::Plane` → `MateRef::Face`）：
  - `ref[0]` 第一平面面 F1 = (a1, n1)（**不移动**）；
  - `ref[1]` 第二平面面 F2 = (a2, n2)（**被移动组件**）；
  - `ref[2]` 平面对称面 P = (p, n)。
- 对称平面归属：
  - `ref[2]` 属于**被移动的第二组件** → 拒绝
    `assembly.mate.symmetric_reference: the symmetry plane must not belong to
    the moved second component`；
  - `ref[2]` 属于第一组件（同一实体、另一平面面）或第三个体/组件均可。
- 持久化：对称行在 `tables/mates.json` 中保存
  `kind: "symmetric"`、三个组件 id（`components: [F1 所属实体, F2 所属实体,
  对称平面所属实体]`；对称平面属于第一组件时实现为 `[A, B, A]`）与三个键
  `sub_elements: [k0, k1, k2]`；`value` 缺省、`flipped` 缺省为 false。
  `MateTable` 对 `Symmetric` 要求 3 个 component id 且前两个必须不同、对称平面
  所属者不得是第二个（`assembly.mate.symmetric_reference`），`sub_elements`
  非空时必须恰好 3 个非空键（`assembly.mate.sub_element`）；其它配合仍要求
  2 个组件 / 2 个键。
- 求解（`crates/cad-app/src/assembly/mate_symmetric.rs::symmetric_delta`）：
  - 反射：`a1' = a1 − 2·dot(a1 − p, n)·n`，
    `n1' = normalize(n1 − 2·dot(n1, n)·n)`（`n` 单位化后使用）；
  - 第二组件绕自身 anchor `a2` 旋转，使 `n2 → n1'`（复用
    `rotation_between`；`n2` 与 `n1'` 反向时用既有的确定性 180° 轴；旋转绕
    `a2` 不改 `a2`）；
  - 平移 `a1' − a2`（旋转后再平移，合成顺序
    `Transform3::translation(a1' − a2).matrix_mul(&rotated_about(a2))`）；
  - 结果：第二面的平面与第一面关于 P 的镜像平面重合，法向 = 镜像法向。
    再次求解得到单位变换（幂等），`has_mate` 去重，配合表仍为 1 行、`objects`
    为空。
  - 自由行为：绕镜像法向的旋转不被约束（求解只看法向与 anchor）；第一面在
    其自身平面内滑动时，第二面按镜像平移跟随。注意：平移取满向量
    `a1' − a2`（面 anchor 对齐，与既有平面重合/相切配合的做法一致），因此第二面
    相对第一面的面内偏移被拉到镜像 anchor；这是本轮按任务给定公式实现的结果。
- `solved_mate_entities` 对 `Symmetric` 行（`sub_elements.len() == 3`）解析三个
  参考并调用 `symmetric_delta`；`retain_valid_mates` 支持 3 个组件/3 个键；
  `has_mate` 改为按组件多重集（排序后）比较，兼容 `[A, B, A]`。
- `MATEFLIP`：不支持对称配合 → `mateflip.unsupported_kind: symmetric`（`flipped`
  不被改动，几何不变）。

## 拒绝码

- `assembly.mate.symmetric_reference`：
  - 选中数量不是 3（例如只选 2 个子元素）；
  - 任一参考不是平面 Face：圆柱面 → `MateRef::Axis`、网格边 → `MateRef::Edge`、
    无法解析；
  - 整组件（INSERT 及其它整组件选择）、整实体（`Body3d` 无子元素）、面/整组件
    混合；
  - `ref[2]` 属于被移动的第二组件（消息含 `moved second component`）；
  - 持久化行里对称平面所属者等于第二组件。
- `assembly.mate.value`：带标量（非 Distance/Angle 的 `value`）。
- `mateflip.unsupported_kind: symmetric`。
- 查看器模式：`PermissionDenied`（由工作模式门禁拒绝）。
- 非对称配合仍只接受 2 个引用（`assembly.mate.needs_two_components`），未放宽。

## `.ymodel` minor 83

- `cad-db`：`DocumentSnapshot::has_mate_symmetric()`（mates 表存在
  `kind == "symmetric"` 行）；`mate_alignment_tier.rs` 模块文档更新到 83。
- `cad-store-zip`：`FORMAT_MINOR_MATE_SYMMETRIC = 83`；
  `document_minor` 在 `has_mate_symmetric` **最前** 判定（83，其次
  config descriptions 82）；常量断言链加入
  `FORMAT_MINOR_CONFIG_DESCRIPTIONS + 1 == FORMAT_MINOR_MATE_SYMMETRIC`；
  `minor.rs` 顶部表格加 `symmetric` 行 83；顶档断言改为
  `FORMAT_MINOR_MATE_SYMMETRIC == cad_domain::ymodel::FORMAT_MINOR` 与
  `FORMAT_MINOR_CONFIG_DESCRIPTIONS == FORMAT_MINOR_MATE_SYMMETRIC - 1`；
  读 gate（`max_entry_bytes.rs`）在 `minor < 83` 且携带 `symmetric` 行时以
  `ymodel.unsupported_minor` 拒绝。
- `cad-domain::ymodel::FORMAT_MINOR` 82 → **83**，文档说明新增 `83` 段。
- 普通 mates 行保持 minor 37，tangent 保持 79；其它行保持各自低档；symmetric 行
  （含 `flipped` 与否）写 83。
- 测试：`crates/cad-store-zip/tests/mate_symmetric_minor.rs` 覆盖
  - symmetric 行写 83 并重开保留（三个组件 id、三个面键）；
  - minor 82 带 symmetric 被 `UNSUPPORTED_MINOR` 拒绝；
  - 普通行保持 37，tangent 行保持 79；
  - minor 82 且无 symmetric 的档案仍可打开。
- 既有 pin：`crates/cad-store-zip/tests/archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs`
  的 `FORMAT_MINOR` 断言 82 → 83 并追加说明。

## 命令语法与前端

- `crates/cad-ui-core/src/session/assembly_arguments.rs`：
  `MATE SYMMETRIC`（大小写不敏感）→ `AssemblyMateSpec { kind: Symmetric,
  value: None }`；`MATE SYMMETRIC 30` 被拒绝（`assembly.mate.unsupported`）；
  拒绝文案与 `argument_table.rs` 文档列出 SYMMETRIC。
- `crates/cad-ui-core/src/session/tests/tests_mate.rs`：`MATE SYMMETRIC` /
  `MATE symmetric` 通过语法，`MATE SYMMETRIC 30` 被拒绝。
- `apps/desktop-ui/src/commands/argument-assembly-grammar.ts`：`MATE` 值-less
  列表加入 `SYMMETRIC`。
- `apps/desktop-ui/src/domains/assembly/mate-types.ts`：真实行
  `MATE SYMMETRIC`（标签 `assembly.item.mate_symmetric`，无标量）作为第 9 种
  配合；`PENDING_MATE_KINDS` 保持空。
- `apps/desktop-ui/src/domains/assembly/mate-kind.ts`：`symmetric` token 映射到
  `assembly.mate.symmetric`。
- `apps/desktop-ui/src/domains/assembly/MateList.tsx`：面板 9 行；对称按钮仅在选择
  数为 3 时可用（其它配合仍要求 2），选中数为 2 或 3 时不再显示“选两个”提示。
- `apps/desktop-ui/src/domains/mechanical/selection-quick-mates.ts`：Quick Mates
  6 行，顺序为重合、同轴心、平行、**对称**、相切、更多配合；对称行
  `id: mechanical.selection_toolbar.mate_symmetric`、`command: MATE SYMMETRIC`、
  `labelKey: assembly.item.mate_symmetric`、icon `align`。
- `apps/desktop-ui/src/domains/mechanical/selection-quick-mate-options.ts`：
  `QuickMateKind` 扩为 5 值；`quickMateFollowUps('symmetric')` 为空（无 Flip/Lock）；
  `quickMateKindOfCommand('MATE SYMMETRIC') === 'symmetric'`。
- `crates/cad-ui-core/i18n/{zh-CN,en}.json`：新增
  `assembly.item.mate_symmetric`（对称配合 / Symmetric Mate）与
  `assembly.mate.symmetric`（对称 / Symmetric）；`assembly.pending.more_mates`
  文案加入“对称”/“symmetric”。两份目录键集一致（10812 键）。
- 前端测试更新：`assembly-mates-panel.test.ts`、`assembly-domain.test.ts`、
  `mechanical-selection-quick-mates.test.ts`、
  `mechanical-quick-mate-options.test.ts`、`context-toolbar-preference.test.ts`、
  `ui-copy-clean-batch9.test.ts` 的精确行/顺序/数量/文案断言。

## cad-app 测试

`crates/cad-app/tests/assembly_symmetric_mate.rs`（真实 B-Rep 平面面夹具：
`box_body` 生成六个平面面，三体分别为第一面、第二面、对称平面）：

- 求解后 F2 的 anchor = F1 anchor 关于 P 的镜像、normal = F1 normal 的镜像；
  重复 `MATE SYMMETRIC` 幂等且去重（`objects` 为空）；
- 第一面在其面内滑动时第二面镜像跟随；第二面绕自身法向旋转不被拉回；
- 对称平面位于第一组件（`components: [100, 101, 100]`）时求解、快照与重开都保留；
- 平移第二组件后保存快照，重开 `install_snapshot` 重新求解回镜像位置；持久化行
  `kind/components/sub_elements/value/flipped` 断言；
- `MATEFLIP` 拒绝（`mateflip.unsupported_kind: symmetric`，几何与 `flipped` 不变）；
- 拒绝：2 个引用、整实体、圆柱面（`Axis`）、网格边、对称平面属于第二组件、
  2 个/3 个整组件、混合引用；带标量；查看器模式。

## 改动文件

Rust 领域/应用/存储：
- `crates/cad-domain/src/assembly.rs`：`MateKind::Symmetric`（token `symmetric`）、
  `MateTable` 校验（Symmetric 3 组件/3 键、无标量、平面归属）、单测。
- `crates/cad-app/src/assembly.rs`：注册 `mod mate_symmetric`。
- `crates/cad-app/src/assembly/mate_symmetric.rs`（新）：`symmetric_delta`、反射
  辅助与单测。
- `crates/cad-app/src/assembly/assembly_mate.rs`：`retain_valid_mates` 3 组件；
  `sub_element_delta` 的 Symmetric → `None`；文档。
- `crates/cad-app/src/assembly/transform_is_noop.rs`：3 键对称求解分支；origin
  分支加 `Symmetric => continue`；`has_mate` 按组件多重集比较。
- `crates/cad-app/src/app_assembly.rs`：`apply_mate` 的三参考校验、错误码、
  组件列表；`MATEFLIP` 文档。
- `crates/cad-app/src/command_id/ids.rs`：`MATE`/`MATEFLIP` 文档更新（行数保持
  1000）。
- `crates/cad-app/tests/assembly_symmetric_mate.rs`（新）。
- `crates/cad-db/src/snapshot/mate_alignment_tier.rs`：`has_mate_symmetric`。
- `crates/cad-store-zip/src/minor/format_minor_plain.rs`；
  `crates/cad-store-zip/src/minor.rs`；
  `crates/cad-store-zip/src/read/max_entry_bytes.rs`；
  `crates/cad-domain/src/ymodel/mod.rs`；
  `crates/cad-store-zip/tests/mate_symmetric_minor.rs`（新）；
  `crates/cad-store-zip/tests/archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs`。

命令语法/UI：
- `crates/cad-ui-core/src/session/assembly_arguments.rs`；
  `crates/cad-ui-core/src/session/commands/argument_table.rs`；
  `crates/cad-ui-core/src/session/tests/tests_mate.rs`。
- `apps/desktop-ui/src/commands/argument-assembly-grammar.ts`；
  `apps/desktop-ui/src/domains/assembly/mate-types.ts`；
  `apps/desktop-ui/src/domains/assembly/mate-kind.ts`；
  `apps/desktop-ui/src/domains/assembly/MateList.tsx`；
  `apps/desktop-ui/src/domains/mechanical/selection-quick-mates.ts`；
  `apps/desktop-ui/src/domains/mechanical/selection-quick-mate-options.ts`。
- `crates/cad-ui-core/i18n/{zh-CN,en}.json`。
- 前端测试：
  `apps/desktop-ui/test/assembly-mates-panel.test.ts`、
  `apps/desktop-ui/test/assembly-domain.test.ts`、
  `apps/desktop-ui/test/mechanical-selection-quick-mates.test.ts`、
  `apps/desktop-ui/test/mechanical-quick-mate-options.test.ts`、
  `apps/desktop-ui/test/context-toolbar-preference.test.ts`、
  `apps/desktop-ui/test/ui-copy-clean-batch9.test.ts`。

## 主控验证命令

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r102-symmetric

cargo test -p cad-domain assembly --locked
cargo test -p cad-app --test assembly_symmetric_mate --locked
cargo test -p cad-app --test assembly_face_mate --locked
cargo test -p cad-app --test assembly_tangent_mate --locked
cargo test -p cad-app --test assembly_roundtrip --locked
cargo test -p cad-ui-core session::tests::tests_mate --locked
cargo test -p cad-store-zip --test mate_symmetric_minor --locked
cargo test -p cad-store-zip --test mate_tangent_minor --locked
cargo test -p cad-store-zip --test config_description_minor --locked
cargo test -p cad-store-zip archive_two_writes_of_one_snapshot_are_byte_identical --locked
cargo test -p cad-app cjk --locked

(cd apps/desktop-ui && node --test test/assembly-mates-panel.test.ts test/assembly-domain.test.ts test/mechanical-selection-quick-mates.test.ts test/mechanical-quick-mate-options.test.ts test/context-toolbar-preference.test.ts test/ui-copy-clean-batch9.test.ts)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
cargo fmt --all -- --check
```

以上全部 **NOT RUN**（本 lane 未执行任何 cargo/npm/tsc/截图命令；仅对改动过的
Rust 文件运行了 `rustfmt --edition 2021` 做格式化，未运行 `cargo fmt --check`）。

## 风险点

1. **面内平移语义**：任务给定公式是平移 `a1' − a2`（面 anchor 对齐），因此第二面
   相对第一面的面内偏移不是独立自由度（求解会把它拉回镜像 anchor）；第一面面内
   滑动时第二面镜像跟随，绕镜像法向旋转不受约束。若主控期望“第二面单独面内滑动
   再解仍保持原位”，应把平移改为仅取法向分量
   `n1' · dot(a1' − a2, n1')`（会失去 anchor 精确镜像断言）。
2. **持久化组件 arity**：`Symmetric` 行用 3 个 component id（含对称平面所属实体，
   可与第一组件相同）；`MateTable` 校验与 `retain_valid_mates`、`has_mate` 已同步。
   如主控预设对称行只有 2 个 component id（仅存第一、第二组件），需要另设存放对称
   平面实体的位置，本轮按“三个引用各自归属”实现。
3. `MateTable` 对 `Symmetric` 要求非空 `sub_elements` 恰好 3 个；空 `sub_elements`
   仍允许（与既有 `Concentric`/`Tangent` 的领域规则一致），由 `apply_mate` 拒绝
   原点选择。
4. `MateList.tsx` 的对称按钮按 3 个选择启用、其它按钮仍按 2 个启用；面板提示语
   在 2 或 3 个选择时隐藏。若主控不希望改面板启用规则，可回退为统一 2 个（届时
   面板上的对称按钮在 3 选时会被禁用）。
5. 未运行编译器；新 i18n 键与现有键集一致（python 校验 10812 键、双目录集合相等）。
   `crates/cad-app/src/command_id/ids.rs` 保持 1000 行，`assembly_mate.rs` 988 行，
   其余改动文件均 < 1000 行。
