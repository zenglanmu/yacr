# 验证记录：机械设计域第 168 轮 — 真实 solidcore 内核盲切 `EXTRUDECUT <depth>` 几何（`extrudecutrealkernel`）

分支：`solidworks/r168-extrudecutrealkernel`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r168-extrudecutrealkernel`，基于 main
`3156a3799`，含第 167 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、`npx tsc`、截图与门禁脚本全部 NOT RUN**：只编辑了测试与本文档，所有验证由主控
统一运行。运行事实全部 **NOT VERIFIED**。本 lane 未修改任何 `crates/*/src`、未改依赖/patch、
未改 schema/minor/命令/i18n/前端。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-cli-tools/tests/solid_extrude_cut_blind.rs`（新增，523 行） | 真实 `SolidCoreModeler`/`SolidCoreTessellator` 注入的盲切体积/几何/历史契约测试（7 个 `#[test]`） |
| `docs/validation-mechanical-ui-r168-extrudecutrealkernel.md`（新增） | 本记录 |

既有 `crates/cad-cli-tools/tests/solid_extrude_cut.rs`（全部贯通回归）与
`crates/cad-app/tests/extrude_cut_depth.rs`（fake modeler 的命令层语义）**未改动**；integration
tests 自动发现新文件，无 mod 注册。

## 2. 测试 fixture 与期望（真实内核）

fixture：`HostController::with_blank_document([800,600])`；注入 `Arc<dyn SolidModeler>` =
`SolidCoreModeler::new()` 与 `SolidCoreTessellator::new()`；`BOX`（`ExtendedCommandId::Box`，
`CommandPayload::Points([(0,0,0),(80,60,40)])`）生成真实精确体，体积基线 80·60·40 = **192000**；
`CreateCircle`（`CommandPayload::Points([(40,30,z),(55,30,z)])`）生成半径 **15** 的圆轮廓（中心
(40,30,z)，XY 平行，法向 +Z）。测量方式与 `solid_revolve.rs` 相同：
`cad_kernel_adapter::execute_solid(&SolidCoreModeler::new(), SolidRequest { operation:
MassProperties { brep, density: 1.0 } }, &|| false)` → `outcome.mass()`。体积容差
**相对 1e-6**（与内核 `mass.rs` 请求的 `RELATIVE_ACCURACY = 1e-6` 一致，与 `solid_revolve.rs`
同量级）；质心 z 容差 **绝对 1e-3**。

| 测试 | 场景 | 断言 |
|---|---|---|
| `bare_extrudecut_removes_the_full_cylinder_volume_through_the_real_box` | 轮廓 z=0；裸 `EXTRUDECUT`（全部贯通） | 体积 ≈ `192000 − π·15²·40` = **163725.66611769187**；bbox 保持 0..80/0..60/0..40（网格顶点，1e-6）；面数增加；`extrudecut.applied`；历史行 `BooleanSubtract`、`value == None`、`symmetric == false`、`target == body`、`inputs == [profile]` |
| `blind_depth_ten_cuts_ten_deep_from_a_bottom_profile` | 轮廓 z=0；`EXTRUDECUT 10` | 体积 ≈ `192000 − π·15²·10` = **184931.41652942298**；bbox 不变；精确 B-rep 改变、面数增加；`extrudecut.applied`；revision +1、undo +1；质心 z ≈ **20.5733409393**（>20，切底部）；历史行 `value == Some(10.0)`、`symmetric == false`；一步 `UNDO` 精确恢复原 B-rep 且体积回到 192000 |
| `blind_depths_reaching_or_passing_the_thickness_match_the_through_all_hole` | 轮廓 z=0；`EXTRUDECUT 40` 与 `EXTRUDECUT 50`，与同 fixture 裸 `EXTRUDECUT` 对比 | 两者体积均 ≈ **163725.66611769187**，且与裸全部贯通结果一致（相对 1e-6）；bbox 不变；历史行 `value == Some(40.0)` / `Some(50.0)`、`symmetric == false` |
| `blind_cut_from_a_top_profile_extends_downward_into_the_box` | 轮廓 z=40（顶面）；`EXTRUDECUT 10` | 方向按目标中心 z=20 < 40 → −Z；体积 ≈ `192000 − 2250π` = **184931.41652942298**；质心 z ≈ **19.4266590607**（<20，切顶部）；bbox 不变；历史行 `value == Some(10.0)`、`symmetric == false` |
| `a_profile_outside_the_box_cuts_only_the_overlap_depth` | 轮廓 z=−5（盒下）与 z=45（盒上）；`EXTRUDECUT 10` | 两方向均只切重叠 5 深：体积 ≈ `192000 − 1125π` = **188465.7082647115**；质心 z 分别 ≈ **20.3281769715**（>20，+Z）与 **19.6718230285**（<20，−Z）；bbox 不变；历史行 `value == Some(10.0)`、`symmetric == false` |
| `a_blind_cut_keeps_its_volume_and_depth_history_through_a_snapshot` | 轮廓 z=0；`EXTRUDECUT 10` 后 `snapshot_document` → 新 `HostController` `install_snapshot` | 重开后历史 len=1、`BooleanSubtract`、`target == body`、`inputs == [profile]`、`value == Some(10.0)`、`symmetric == false`；重开体积 ≈ **184931.41652942298**（相对 1e-6）；bbox 不变（真实内核快照路径） |
| `invalid_blind_depths_are_refused_before_any_kernel_write` | 轮廓 z=0；深度 0.0 / −1.0 / −0.001 / NaN / +∞ / 1_000_000.1 | 全部错误文本以 `extrudecut.depth_invalid:` 开头；revision、undo、`feature_history.len()`、精确 B-rep 全部不变（真实内核实例下零写入） |

测试函数共 7 个（上表 7 行）。辅助函数复制自 `solid_extrude_cut.rs`（`p`/`command`/
`modeler_controller`/`execute`/`stored_brep`/`face_count`/`revision_of`），其余为
`cut_fixture`/`select_for_cut`/`extrude_cut`/`measure`/`display_bounds`/`assert_near`/
`assert_box_bounds`/`cylinder_volume`/`applied_history`/`assert_blind_history`/`refusal`。

## 3. 语义依据（只读源码核对）

- `crates/cad-app/src/app_extrude/extrude_cut_scope.rs`：`requested = Some(depth)` 且
  `symmetric = false` 时 `direction_z = +1` 当且仅当 `center_z − profile_z >= −1e-12`，否则 −1；
  cutter 起点在轮廓平面，长度即 `depth`。
- `crates/cad-app/src/app_extrude/extrude_cut_selected.rs`：`ExtrudeCutDepth` 先经
  `validate_extrude_cut_depth`（有限、>0、≤ `MAX_EXTRUDE_DISTANCE` = 1e6）→ 同管线
  `SolidOperation::ExtrudeProfile` + `Boolean Subtract`；历史行 `value = Some(depth)`、
  `symmetric = false`；裸 `EXTRUDECUT` 记录 `value = None`。
- `crates/cad-app/src/app_extrude/body_display_bounds.rs`：目标中心取显示网格顶点包围盒，
  `profile_plane_z` 取圆轮廓 `center.z`。
- `crates/cad-app/src/app_drawing/ucs_creation.rs`：空白文档默认世界 XY 工作平面
  （`uses_ucs_plane == false`），`CreateCircle` 不投影保留输入点 z，故 z=0/40/−5/45 的圆轮廓
  均原样落在指定平面。
- `crates/cad-kernel-solidcore/src/ops/mass.rs`：质量属性以 `RELATIVE_ACCURACY = 1e-6` 请求积分，
  `MassAccuracy::Requested`（不是解析保证）。

## 4. 主控验证命令（本 lane 全部 NOT RUN）

```bash
cargo test -p cad-cli-tools --test solid_extrude_cut_blind --locked
cargo test -p cad-cli-tools --test solid_extrude_cut --locked
cargo check -p cad-cli-tools --all-targets --locked
cargo clippy -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

## 5. 风险点（如实记录）

1. **共面布尔未验证**：`EXTRUDECUT 40` 的 cutter 顶面与盒顶面 z=40 完全共面（`EXTRUDECUT 10`
   的 cutter 底面与盒底面 z=0 共面、顶面 z=40 轮廓与盒顶面共面同理）；若真实 solidcore 布尔对
   共面/恰好贯穿处理产生非期望体积或直接失败，测试会按闭式体积如实失败，**未放宽或改期望**。
2. **体积容差**：所有体积断言按相对 1e-6（质量属性请求精度）。若布尔结果 B-Rep 的积分精度
   不及该阈值，主控需记录实际偏差后决定是否放宽（本轮未迁就）。
3. **质心断言**：用被切除圆柱的质心与体积加权反推盒体新质心 z，用于证明切除发生在一侧
   （方向 +Z/−Z），绝对容差 1e-3；若真实内核质量积分器质心误差估计不足，可能需确认。
4. **面数**：只断言「盲切后面数 > before」，不断言稳定精确面数（与既有 `solid_extrude_cut.rs`
   风格一致）。
5. **快照重开**：依赖既有 `.ymodel` 快照能往返带曲面的布尔结果（`solid_revolve.rs` 已验证圆柱
   往返）；未验证跨进程/文件归档（`install_snapshot` 同进程模式）。
6. 本 lane 未修改任何内核/命令源码；若上述失败属实为内核缺陷，建议由主控另派最小修正。
