# 机械设计域 UI / 能力复刻第 138 轮验收（2026-12-27）

本轮 1 条 lane（`distanceaxis`，Rust assembly；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `5d18750c4` | **MATE DISTANCE 两轴线距离**（lane `distanceaxis`，6 文件）：`assembly_mate.rs::sub_element_delta` `Axis/Axis` 分支在 Parallel 前新增 Distance：`value` 有限 ≥0；`n = normalized(cross(d1,d2))`（异面轴线）或 `normalized(offset − d1·dot(offset,d1))`（平行/反平行；轴线重合/同线 → None）；`signed=dot(offset,n)`、`side = signed<−1e-12 ? −1 : +1`、`target_signed = flipped ? −side·value : side·value`、`shift = target_signed−signed`、`Transform3::translation(n·shift)`（仅平移第二组件沿 n，不旋转）；解后两轴线最短距离 = value；稳态 flipped=false → shift=0 幂等；`MATEFLIP` 经 `mate_flip.rs` 既有 `Distance if sub_elements.len()==2` → `sub_element_delta(...,true)` 另一侧；value=0 两侧重合；`app_assembly.rs`：`first_axis/second_axis/...` 定义移到 Distance 校验前；Distance 合法 = `(face&&face) || (first_axis&&second_axis)`，双轴对先试算 `sub_element_delta(...,false)`，None（退化）→ `assembly.mate.distance_reference: a distance mate needs two planar face references or two cylindrical/conical axis face references with a unique separation direction when applied to sub-elements`；Distance 分支成为校验链首个 `if`（其后 else if Symmetric 等）；面+轴/轴+球心/球心+球心仍拒；`transform_is_noop.rs`/`cad-domain/src/assembly.rs` 仅注释；无 schema/minor/命令/前端语法变化；i18n 未改；新 `assembly_distance_axis.rs` 997 行 8 项（平行轴 DISTANCE 5 锚点 x 8→5 仅平移+undo+幂等+MATEFLIP 两侧；异面轴 Z@原点 vs X@(0,4,0) DISTANCE 2 公垂线 +Y+公式断言+翻转 signed 4→2→−2；圆柱–圆锥/圆锥–圆柱/圆锥–圆锥与圆锥异面；value 0 重合/相交且 MATEFLIP 拒绝零写入；8 组拒绝（面+轴双向、轴+球心双向、球心+球心、平行同线/共线不同锚点/反平行）零写入；无值/负/NaN/∞ 与 3 元素既有码；保存重开保持行并稳态无写）。 |
| `7e77f4a3a` | 主控修复：`app_assembly.rs` `sub_element_delta(..., first_ref, second_ref, ...)` 传了 `Option<MateRef>`（编译错 E0308）→ `first_ref.zip(second_ref).is_some_and(|(f,s)| sub_element_delta(...).is_none())`；`cargo fmt` 后 `app_assembly.rs` 1002 行超限 → 压缩模块文档 6→3 行（999 行）；clippy `type_complexity`（测试 cases 数组加 allow）；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r138-distanceaxis.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 装配“距离”配合支持两个圆柱/圆锥面的轴线间距离（平行或异面轴线：沿公共垂线只平移第二组件，
  距离 = 指定值）；`MATEFLIP` 把第二轴移到第一轴另一侧；轴线重合/同线（无唯一分离方向）与
  面+轴/球心组合拒绝并说明原因。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-domain --all-targets --locked       PASS
cargo test -p cad-app --test assembly_distance_axis --locked      PASS 8 passed
cargo test -p cad-app --test assembly_distance_face --locked      PASS 7 passed
cargo test -p cad-app --lib assembly --locked                     PASS 73 passed
cargo test -p cad-app --test assembly_mate_flip_more --locked     PASS 10 passed
cargo test -p cad-app --test assembly_mateflip_index --locked     PASS 6 passed
cargo test -p cad-app --test assembly_parallel_axis --locked      PASS 7 passed
cargo test -p cad-app --test assembly_perpendicular_axis --locked PASS 5 passed
cargo test -p cad-app --test assembly_angle_axis --locked         PASS 7 passed
cargo test -p cad-app --test assembly_concentric_mate --locked    PASS 5 passed
cargo test -p cad-app --test assembly_cone_concentric --locked    PASS 6 passed
cargo test -p cad-app --test assembly_sphere_concentric --locked  PASS 8 passed
cargo test -p cad-app --test assembly_roundtrip --locked          PASS 25 passed
cargo test -p cad-app --lib --locked                              PASS 5008 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1552 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 10997 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7342 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n/命令语法变化）；
`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU /
物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的源码/合同/单元测试、clippy、fmt 与门禁；不能推广为真实 GPU、
真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 150 → **151**）；`.ymodel` minor 保持
**97**。

边界：两轴距离 = 最短距离（异面公共垂线方向 / 平行垂直分离方向），仅平移第二组件；轴线重合/同线
无唯一方向拒绝；`value=0` 两侧重合；轴+面/球心仍拒；面–面 Distance 不变；`mate_flip.rs` 注释与
`draw.kind.mateflip.hint` 未列轴对（文档写明）。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/
`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在
`yacr-ai-agent` 远端发布。
