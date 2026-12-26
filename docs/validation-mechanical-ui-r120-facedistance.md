# 机械设计域能力复刻第 120 轮 lane `facedistance` 验证文档（2026-12-26）

范围：`MATE DISTANCE <value>` 支持**两平面 B-Rep 面**（2 子元素距离配合；`MATEFLIP` 翻到
第一面法向的另一侧）。第二面法向对齐到第一面法向的反向（与面–面重合相同），第二组件沿第一
面法向平移使有符号分离等于 `value` 并保持当前侧；`flipped`（`MATEFLIP` 一次性侧移）要求
另一侧。整组件 `MATE DISTANCE` 行为不变；面/边、边/边、轴/面、球心等二子元素距离组合按新
稳定码 `assembly.mate.distance_reference` 拒绝；0 距离没有侧别，`MATEFLIP` 拒绝且零写入。

分支 `solidworks/r120-facedistance`（基于 main `7da9d5e4c`，含第 119 轮全部工作）。
本 lane 是并行子智能体，禁止运行任何 `cargo`/`npm`/截图命令（仅运行过 `rustfmt --check` 对
改动文件做格式核对）；**本文件所有验证均为 NOT RUN**，由主控合并后执行（见 §10）。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/assembly/assembly_mate.rs` | `sub_element_delta` 增加 Face–Face `MateKind::Distance` 分支（仅两面、`value` 有限且 ≥0、法向对齐 −first_normal、有符号分离保持/翻转侧、沿 first_normal 平移）；`MateKind::Distance` 在后续 `target` match 的兜底臂保留（仅注释）；`sub_element_delta` 文档补面–面距离 |
| `crates/cad-app/src/assembly/transform_is_noop.rs` | `solved_mate_entities` 的 2 子元素分支：`one_shot` 增加 `mate.kind == MateKind::Distance` → 稳态用 `flipped = false`（保持当前侧），注释同步 |
| `crates/cad-app/src/assembly/mate_flip.rs` | `flipped_mate_delta` 增加 `MateKind::Distance if sub_elements.len() == 2` 臂：解析两面 ref → `sub_element_delta(..., Some(value), ..., true)`；`value` 必须 >0（0 距离无侧别）；保留 `transform_is_noop` 拒绝；文档同步 |
| `crates/cad-app/src/app_assembly.rs` | 删除 `sub_mode && Distance → distance_origin_only` 的整组件 blanket 拒绝；改为在解析两 ref 后仅当两面均为 `MateRef::Face` 才接受，否则 `assembly.mate.distance_reference`；整组件 Distance 分支与错误不变；`flip_last_mate` 文档同步（行数 977 ≤ 1000） |
| `crates/cad-app/src/assembly.rs` | 仅模块注释：距离配合也支持两平面 B-Rep 面（保持当前侧） |
| `crates/cad-domain/src/assembly.rs` | 仅注释：`MateKind::Distance` 与 `MateRow.flipped` 说明面–面距离与翻转语义；无字段/serde/行结构/`FORMAT_MINOR` 变化 |
| `crates/cad-app/tests/assembly_mate_flip_more.rs` | 仅注释与 `expect_err` 标签同步（旧的“sub-element distance 整组件专属”措辞改为“面键在 INSERT 组件上不可解析”；断言不变，行为不变） |
| `crates/cad-app/tests/assembly_distance_face.rs`（新） | 7 个集成测试（见 §8），801 行 |
| `docs/validation-mechanical-ui-r120-facedistance.md`（新） | 本文件 |

未改：依赖/`Cargo.lock`/patch；命令名/命令表/catalog/`command_payload`/语法（`MATE DISTANCE
<value>` 与 `MATEFLIP` 均已有）；前端 TS/TSX；i18n（见 §7）；hole/detail/约束/状态投影文件；
`.ymodel` 行结构/`FORMAT_MINOR`；`MateRef` 持久化键（仍是两个 `brep:face:<shell>/<face>`）。
主仓库 `/home/zenglanmu/sources/rust/yacr` 未改动。

## 2. Face–Face 距离公式（`sub_element_delta`）

记 `first = MateRef::Face { anchor: a1, normal: n1 }`、
`second = MateRef::Face { anchor: a2, normal: n2 }`（`n1`/`n2` 已是放置映射后的单位法向，
`face.reversed` 已折叠）。

1. 形状与值守卫：仅 `Face`+`Face`（`is_face` 仅看第一项；混合/边对在元组匹配或 `!is_face`
   时返回 `None`）；`value = Some(v)` 且 `v.is_finite() && v >= 0.0`，否则 `None`。
   轴/球心/边在本函数其它分支已处理或落到 `_ => return None`，距离在 `target` match 前先
   返回；兜底臂仍列 `MateKind::Distance` 以保持穷尽（不会被到这里）。
2. 朝向对齐（与 Coincident face 相同）：
   `rotation = rotation_between(n2, −n1)`（同向返回单位矩阵；反向时取确定垂直轴 180°，
   复用既有 helper）；`rotated = rotated_about(a2, &rotation)`（绕第二面锚点旋转，锚点不动）。
3. 有符号分离（旋转前测量即可，因为绕 `a2` 旋转不改锚点）：
   `signed = dot(a2 − a1, n1)`；
   `side = if signed < −1e-12 { −1.0 } else { 1.0 }`（`|signed| ≤ 1e-12` 归正侧；这是
   数值符号归一，不是额外几何容差）。
4. 目标分离：
   - `flipped=false`（当前侧）：`target_signed = side * v`；
   - `flipped=true`（另一侧，`MATEFLIP` one-shot）：`target_signed = −side * v`；
   - `v = 0` → `target_signed = 0`（两侧相同，无侧别）。
5. 平移沿第一面法向：`shift = target_signed − signed`；
   `translation = T(n1 * shift)`；最终 `delta = translation.matrix_mul(&rotated)`（与
   Coincident face 的 `T * R_about(anchor)` 合成顺序一致：先绕第二锚点对齐，再沿 `n1` 平移
   使 `dot(a2' − a1, n1) = target_signed`）。
6. 旧行为：`Distance` 与 `Lock`/`LockRotation`/`Concentric`/`Tangent`/`Symmetric` 之前都在
   `target` match 返回 `None`；现在仅两面 `Distance` 有解，其余距离组合仍 `None`（防御；
   `apply_mate` 已按新码拒绝）。

夹具（测试）：A 面在 `z=0`、法向 `+Z`；B 面在 `z=10`、法向 `+Z`。

- `MATE DISTANCE 5`：`signed=10`，`side=+1`，`target_signed=5`，`shift=−5`；
  第二面法向变 `−Z`，锚点 `z=5`，有符号分离 `+5`。
- B 面在 `z=−10`：`signed=−10`，`side=−1`，`target_signed=−5`，第二锚点 `z=−5`。
- `MATEFLIP`：从 `+5` 到 `−5`（`shift=−10`，纯平移；法向保持 `−Z`）；再翻回 `+5`。
- `MATE DISTANCE 0`：`signed=10 → target 0`，面共面反平行（`signed=0`）；`MATEFLIP` 拒绝。

## 3. `MATE DISTANCE` 合法组合与 `apply_mate`

`apply_mate` 在 `sub_mode` 时先解析 `first_ref`/`second_ref`/`third_ref`（既有代码，未改解析
方式；选中的子元素键在更早处已 `canonical_sub_element`），再校验：

- `kind == MateKind::Distance`：`first_ref` 与 `second_ref` 都必须解析为
  `crate::assembly::MateRef::Face { .. }`（`brep:face:` 平面面）。否则返回
  `assembly.mate.distance_reference: a distance mate needs two planar face references when
  applied to sub-elements`。**替换**原来无条件的 `assembly.mate.distance_origin_only`。
- 整组件（`sub_mode == false`）距离：完全不变（仍走 `solved_mate_entities` 的
  `MateKind::Distance` 整组件分支：`distance_translation`、当前方向、值 ≥0）。
- 子元素数量（expect == 2，`Symmetric` 为 3）、混选（`reference_mix`）、值缺失/负值
  （`validate` 处 `assembly.mate.invalid_value`）、其它类型既有校验（`Symmetric`/`Concentric`/
  `Tangent`/最终 `same_kind`）都保持原顺序与原码；面–面距离通过最终 `same_kind` 判定。
- 新码只在 `sub_mode` 路径出现；旧码 `assembly.mate.distance_origin_only` 不再由本命令发出
  （grep 仅剩历史文档 `docs/validation-mechanical-ui-r115-matelip.md` 的旧记录）。

## 4. 稳态求解与 one-shot 划分（`solved_mate_entities`）

2 子元素分支的 `one_shot` 现为：

```text
one_shot = (kind == Angle || kind == Perpendicular)
        || kind == Distance
        || (kind == Tangent && tangent_is_plane_cylinder(first, second))
flipped = if one_shot { false } else { mate.flipped }
```

- 面–面距离与角度/垂直、平面–圆柱/平面–球相切同一类：`flipped` 表示“当前几何的另一侧”，
  由当前几何派生、无不动点；稳态求解始终用 `false`（保持当前侧），翻侧由 `MATEFLIP` 命令层
  一次性预移完成。
- `MATEFLIP` 之后：第二组件已在另一侧（如 `signed=−5`），稳态求解在 `flipped=false` 下
  `side=−1 → target_signed=−5`，`shift=0` 且 `rotation=identity`（法向已反平行）→
  `transform_is_noop` → 不写事务/undo；重开/后续 `MATE` 不再翻回。
- 整组件距离、两圆柱/两球相切、同轴心翻转的稳态语义均未变（`sub_elements` 为空或非 2 元素 /
  非 Distance）。
- 求解只移动第二组件；重复 `MATE DISTANCE 5` 去重（`has_mate` 按 kind/value/组件集合/
  `sub_elements`）且写入 0 对象。

## 5. `MATEFLIP` 与 `flip_last_mate`

- `MATEFLIP` 白名单已含 `(MateKind::Distance, _)`（不变）；`side_flip` 对
  `Angle | Perpendicular | Distance` 调用 `flipped_mate_delta(last, first, second)` 做
  **toggle 前**预校验（既有结构，未改）。
- `flipped_mate_delta` 新增 2 子元素距离臂：
  1. `value` 必须有限且 `> 0`，否则 `None`（0 距离无侧别）；
  2. 解析两 `sub_elements` 为 `MateRef`，失败 → `None`；
  3. `sub_element_delta(MateKind::Distance, Some(value), first_ref, second_ref, true)?`；
  4. 既有 `(!transform_is_noop(&delta)).then_some(delta)` 保留（退化/不可解析 → `None`）。
- 预校验失败：`apply_mate` 的 `flip_last_mate` 返回
  `mateflip.unsupported_reference: the last distance mate has no flipped solution`，在 toggle
  与任何几何写入之前返回 → flag 不变、几何不变、无事务/undo。
- 通过后 toggle `relations[last].flipped`，把 one-shot `delta` 先应用到第二组件（`pre_moved`），
  再 `solved_mate_entities`（对新 flag 的稳态 = 当前侧）求解；一次翻转一个事务/一步 undo。
  诊断 `mateflip.applied` 消息含 `distance` 与 `flipped=true/false`（既有格式）。
- undo 恢复翻转前几何，但 session mate 的 `flipped` 保留（与既有 angle/tangent/distance
  整组件翻转语义一致；mate 元数据不进 undo 记录）。
- 整组件距离仍走 `distance_flip_delta`（`sub_elements.is_empty()` 臂），行为不变。

## 6. 持久化 / 重开

- `tables/mates.json` 行结构不变：`kind: "distance"`、`components: [idA, idB]`（两个
  Body3d）、`value: <f64≥0>`、`sub_elements: ["brep:face:0/0", "brep:face:0/0"]`、
  `flipped`（true 才写）。无新字段、无 schema 版本、`FORMAT_MINOR` 不变。
- 保存/重开：`snapshot_document` → `mates_to_table`（`MateTable::from_rows` 既有校验已允许
  `Distance` 带两个非空子元素键）；`install_snapshot` → `mates_from_table` →
  `retain_valid_mates`（两个面键重新解析为 `Face`）→ `apply_mates_to_database` →
  `solved_mate_entities`。
- 因面–面距离是 one-shot：保存的 `flipped=true` + 几何在 `−5` 侧重开时，稳态 `flipped=false`
  保持当前侧，不翻回、不移动（测试 §8 验证签名为 `−5`、锚点与保存一致）；重复
  `MATE DISTANCE` 为无操作且去重。

## 7. 前端 / i18n / 文档

- 无新命令名，命令表/catalog/`command_payload` 不变；未改任何 TS/TSX（子元素键仍是
  `brep:face:<shell>/<face>`，前端不按曲面类型过滤）。
- i18n **未改**：`draw.kind.mateflip.hint` 的距离句（zh：距离配合把第二零部件移到第一零部件
  的另一侧，距离保持不变；en 对应句）是通用表述，对整组件与两平面面距离都成立，不含
  “仅整组件”限定；`draw.kind.mate.hint` 不存在（只有 `draw.kind.mate` 标签）。故不触发
  `i18n` 成对断言与测试同步；若主控希望显式列出两面距离，可在后续轮次成对补充。
- 本文件是唯一的验证文档改动。

## 8. 新集成测试 `crates/cad-app/tests/assembly_distance_face.rs`

夹具：复用 `assembly_tangent_sphere.rs` 的最小平面 B-Rep fixture（`Body3d` +
`BrepShell`/`BrepSurface::Plane`、一个三角形显示网格以提供 mesh edge 键、`BodyExact::Exact`），
组件 100（平面 A，`z=0`，`+Z`）、101（平面 B，`z=10`，`+Z`）、102（圆柱，面 0 圆柱轴 /
面 1 平面）。helper：`select`（`SelectionRef` + `SubElementId`）、`mate`、
`mateflip`、`undo_depth`、`plane_face`（放置映射后的面锚点/法向）、`body_placement`、
`assert_same_placement`、`translate_body`（测试前直接改 drawing，不产生 undo）。

1. `a_face_distance_mate_keeps_the_current_positive_side_and_undo_restores`：
   两面选择 → `MATE DISTANCE 5` → `assembly.mate.applied`、mate 行
   `kind=distance, value=Some(5.0), flipped=false, sub_elements=[face,face]`；第二面法向
   `−Z`、有符号分离 `+5`、锚点 `z=5`、第一组件放置不变、第二组件旋转/平移变化；一事务/一步
   undo；重复 `MATE DISTANCE 5` dedupe 且 `objects.is_empty()`、undo 深度不变；undo 恢复
   第二组件原放置（含旋转）且 mate 行保留。
2. `a_face_distance_mate_keeps_the_current_negative_side`：
   第二面预先平移到 `z=−10` → `MATE DISTANCE 5` → 法向 `−Z`、有符号分离 `−5`、锚点
   `z=−5`、第一组件不变。
3. `mateflip_moves_a_face_distance_mate_to_the_other_side_and_undo_keeps_the_flag`：
   `+5` → `MATEFLIP` → 诊断 `mateflip.applied` 含 `distance` 与 `flipped=true`、flag=true、
   `signed=−5`、法向仍 `−Z`、一步 undo；再翻 → `+5`、`flipped=false`、诊断含
   `flipped=false`；第三次翻 → `−5`；undo 恢复 `+5` 而 flag 保持 true。
4. `a_zero_face_distance_mate_rejects_mateflip_without_writing`：
   `MATE DISTANCE 0` → 两面共面反平行（`signed=0`、法向 `−Z`）；`MATEFLIP` →
   `mateflip.unsupported_reference: the last distance mate has no flipped solution`；
   flag 仍 false、mate 行数不变、undo 深度不变、两组件放置逐项比对不变（零写入）。
5. `distance_refuses_non_face_sub_elements_without_writing`：
   4 组拒绝：面+边、边+边、轴+面、面+轴 → 均
   `assembly.mate.distance_reference`；mate 行空、undo 深度不变、三个实体放置不变。
6. `distance_keeps_the_three_element_and_value_rejections`：
   三面子元素 → `assembly.mate.needs_two_components`；`MATE DISTANCE −5` →
   `assembly.mate.invalid_value`；两者均零写入（mate 空、undo 不变、放置不变）。
7. `a_flipped_face_distance_mate_survives_reopen_on_the_saved_side`：
   `MATE DISTANCE 5` + `MATEFLIP` → 保存快照 `kind="distance"`、`value=5.0`、
   `flipped=true`、`sub_elements=["brep:face:0/0","brep:face:0/0"]`、
   `components=[100,101]`；重开后 session 行 `flipped=true`、有符号分离保持 `−5`、法向 `−Z`、
   锚点与保存一致；重新选择并 `MATE DISTANCE 5` 为 `objects.is_empty()` 且保持 `−5`。
8. 整组件 `MATE DISTANCE`（无子元素）行为保持：由既有
   `crates/cad-app/tests/assembly_mate_flip_more.rs`（`flipping_an_origin_distance_mate...`、
   `mateflip_refuses_degenerate_origin_angles_and_zero_distance...`）覆盖；本 lane 仅同步该
   文件一处注释/标签（断言未改）。

## 9. 边界（明确未实现 / 未承诺）

- 仅支持 **两个平面 B-Rep 面**（`MateRef::Face`）；边/边、面/边、圆柱/圆锥轴、球心、
  网格边不参与距离，按 `assembly.mate.distance_reference` 拒绝（防御路径 `sub_element_delta`
  返回 `None`）。
- 朝向固定为反平行（第二面法向 = −第一面法向）；不提供“同向距离”（Symmetric 的镜像面
  属于 Symmetric 配合，不在此处）。
- 不约束绕面内旋转（doF 只约束法向朝向与面外有符号距离；面内平移/绕法向旋转保持自由，
  与 Coincident face 的面内自由度一致）。
- 值只沿**第一面**法向施加（不取两法向的折中）；选择顺序决定第一/第二面（第二组件被移动）。
- 每次求解都从当前几何重算 `side`；远离 `|signed| ≤ 1e-12` 的稳定侧；不把 `side` 持久化。
- 0 距离仅允许创建（两面共面反平行）；没有侧别，`MATEFLIP` 按名拒绝。
- 拓扑编辑（改 B-Rep 面号）使键失效的行为沿用既有 `retain_valid_mates` / 解析失败跳过语义。
- 无 UI 按钮/选择过滤改动（命令行走既有 `MATE DISTANCE <value>` 语法）。

## 10. 主控验证命令（全部 NOT RUN）

```bash
# 新集成测试（主目标）
cargo test -p cad-app --test assembly_distance_face --locked
# 既有翻转/整组件距离与面配合回归
cargo test -p cad-app --test assembly_mate_flip_more --locked
cargo test -p cad-app --test assembly_face_mate --locked
cargo test -p cad-app --lib --locked assembly
# 格式与静态检查
cargo fmt --all -- --check
cargo clippy -p cad-app -p cad-domain --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
# 若主控决定补 i18n 文案，再运行：
python3 scripts/check-i18n.py
```

本 lane 执行记录：**NOT RUN**（只运行了 `rustfmt --edition 2021 --check` 于本轮改动文件，
结果 `ALL_FORMAT_OK`；未运行 `cargo test`/`cargo build`/`cargo check`/`npm`/截图。

## 11. 风险点

1. **未编译验证**：`sub_element_delta` 新分支与测试文件未过 `cargo check`/`clippy`；类型与
   借用按既有 helper 签名推断（`Point3` Copy、`Option<f64>::filter`、`MateRef::Face`
   模式、`assert!` 等），主控需先跑 `cargo test -p cad-app --test assembly_distance_face`。
2. **稳态与翻转的交互**：依赖 `solved_mate_entities` 的 `transform_is_noop` 跳过；若主控
   发现问题，重点看 `distance` 的 one-shot 划分与 `flip_last_mate` 的“预移 + 稳态当前侧”
   两步是否产生二次移动（本 lane 推演为 `shift=0`、rotation=identity）。
3. **数值边界**：`side` 的 `−1e-12` 阈值使 `|signed| ≤ 1e-12` 归正侧；若初始两面几乎共面，
   `MATEFLIP` 可能把第二面移到负侧（`−v`），与整组件 `distance_flip_delta` 的“方向退化取
   local X”不同，属预期（面距离用第一法向）。
4. **测试夹具期望**：rotation 由 `rotation_between(+Z, −Z)` 决定（既有 helper 对反向取
   `cross(from, (1,0,0))` 轴，即绕 Y 180°），测试只断言法向/锚点/放置变化，不断言具体矩阵
   元素（除第一组件放置保持与 undo 精确恢复）。
5. **`distance_origin_only` 旧码移除**：若有本仓库外测试/文档按旧码断言子元素距离被拒，
   需同步为新码 `assembly.mate.distance_reference`；仓库内 grep 仅历史 validation 文档命中。
6. **i18n 未改**：`draw.kind.mateflip.hint` 距离句保持通用；若主控要求用户可见面写明“两面
   距离”，需成对更新两个 i18n 文件并检查 i18n 契约测试。
