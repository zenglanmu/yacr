# 2D 收口 II：HATCHEDIT 图纸布局、TEXTMASK SOLID、QSELECT 块成员（2026-12-06）

本批继续 2D 收口，仍遵守“支持域内没有可写明缺口才晋升，否则保留具名拒绝”。**命令计数不变**：
`HATCHEDIT` 已完整，`TEXTMASK`、`QSELECT`、`FILTER` 仍有写明边界。

## 1. 已接线

- **HATCHEDIT 图纸布局**：目标 hatch 与边界源接受 `Model` 或 `Paper(_)`；同一选择必须同空间，
  跨空间/跨布局按 `hatchedit.space_mismatch` 写前拒绝；块定义 `hatchedit.block_space`，块实例/
  子元素 `hatchedit.not_addressable`。`DRAWORDER`/`RECREATEBOUNDARY`/`SEPARATE` 的绘制次序按目标
  空间规划。走既有通用实体事务，一条事务/一步撤销，无第二套布局权威。
- **TEXTMASK SOLID**：`MASK SOLID` 用 `draw2_batch::solid_mesh` 把扩展后的文字矩形写成
  `AcDbSolid`（`SemanticGeometry::Mesh` + `type_key`），活动图层、`draw_order = 文字 − 1`，
  与 `Wipeout` 共用 `*TEXTMASK-*` 会话配对；重跑替换旧对象，`TEXTUNMASK` 按组识别 `Mask` 或
  `AcDbSolid`。`3dface` 仍按 `textmask.mask_type` 拒绝。`WIPEOUT FRAME ON|OFF|DISPLAY` 作为
  `FRAMES` 的单数拼写接受。
- **QSELECT/FILTER/GETSEL 块成员**：候选集递归展开模型/图纸空间的 `INSERT` 成员并保留
  `SelectionRef.instance`；顶层 `INSERT` 仍是候选（`TYPE=INSERT` 不变）。`LAYER` 用 INSERT
  有效层、`SPACE` 用顶层空间、`NAME` 用根块名；其余谓词读成员自身实体/属性。循环/深度超限
  `select_filter.block_expansion`，超过 `MAX_QUERY_CANDIDATES = 100_000` 按
  `select_filter.candidate_budget` 拒绝，均不改变选择/修订/撤销。成员 ref 对编辑命令仍只读
  （`not_addressable` 系列保持不变）。

## 2. 验证（Linux x86_64，本机）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app hatchedit --locked` | PASS（**27 passed**） |
| `cargo test -p cad-app hatch_edit --locked` | PASS（**54 passed**） |
| `cargo test -p cad-app textmask --locked` | PASS（**12 passed**） |
| `cargo test -p cad-app textunmask --locked` | PASS（**7 passed**） |
| `cargo test -p cad-app wipeout --locked` | PASS（**27 passed**） |
| `cargo test -p cad-app select_filter --locked` | PASS（**33 passed**） |
| `cargo test -p cad-app qselect_ --locked` | PASS（**16 passed**） |
| `cargo test -p cad-app select_similar --locked` | PASS（**11 passed**，共享 helper 回归） |
| `cargo check -p cad-app --all-targets --locked` | PASS |
| `cargo clippy -p cad-app --all-targets --locked -- -D warnings` | PASS |
| `cargo fmt --all -- --check` | PASS |
| `python3 scripts/check-file-size.py` | PASS（5289 files，limit 1000） |
| `python3 scripts/check-i18n.py` / `check-command-docs.py` | PASS（本批未改 i18n；文档对账后复跑） |

前端本批未改动；上一提交的全量前端门禁为 **2281/2281 passed**。

## 3. NOT VERIFIED / 不在范围

- 仅 Linux 本机 Rust 契约；**图纸 hatch 的渲染、TEXTMASK SOLID 的显示/出图、块成员选择的 UI
  展示**均未做像素/视觉验证；GUI/GPU/像素/真机 **NOT VERIFIED**。
- Windows/macOS/Android/Web 运行时 **NOT VERIFIED**。
- `TEXTMASK MASK 3DFACE`、`QSELECT`/`FILTER` 的分类/自定义对象特性与命名 `.nfl` 过滤器仍是显式
  缺口；`SSX`/`SELECTCOUNT` 仍只枚举顶层对象（本批只扩了 QSELECT/FILTER/GETSEL 查询引擎）。
- `ISOLATEOBJECTS` 仍只处理顶层模型对象；成员选择对编辑命令只读是声明的边界。
