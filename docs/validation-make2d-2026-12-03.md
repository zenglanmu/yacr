# 二维投影与隐藏线消除：MAKE2D（2026-12-03）

`MAKE2D` 是**跨应用域**的共享命令：读取 `cad-db` 的模型空间显示缓存，沿六个正交方向之一投影，
可按视图轴剖切并做三角剖分隐藏线消除，结果写成模型空间扁平 `AcDbPolyline`。概念建模域已有
菜单项和右侧托盘面板；机械设计与 BIM 域不需要第二套实现，后续直接复用同一 `CommandId`。

## 语义

```text
MAKE2D [TOP|BOTTOM|FRONT|BACK|RIGHT|LEFT] [CUT <coordinate>] [VISIBLE|HIDDEN|BOTH]
```

- **方向**：`TOP`/`BOTTOM`/`FRONT`/`BACK`/`RIGHT`/`LEFT`。`u`/`v` 与 `DRAWVIEW` 的纸面约定一致；
  `TOP` 的纸面坐标就是模型 XY。
- **剖切**：`CUT` 是**视图轴上的世界坐标**；保留远离观察者的一侧，丢弃观察者与剖切面之间的几何。
  `TOP` 的 `CUT` 是 Z，`FRONT/BACK` 是 Y，`RIGHT/LEFT` 是 X。省略 `CUT` 时，如果文档有**活动且与
  视图对齐**的 `SECTIONPLANE`，使用其原点坐标；不对齐则忽略并在诊断中说明。
- **可见性**：默认只写可见线；`HIDDEN`/`BOTH` 额外写隐藏线。两者的几何计算相同，只是隐藏层是否落盘。
- **输出**：可见线 `MAKE2D_VISIBLE`、隐藏线 `MAKE2D_HIDDEN`、剖切边界 `MAKE2D_SECTION`（重名时追加
  `_2`、`_3`）。结果是一个与投影面平行的平面：有 `CUT` 时落在剖切面上，否则落在模型观察侧外侧
  （`extent * 0.5%` 的间隙），避免被着色模型遮住而看起来“没有反应”。一个事务/一步撤销，随
  `.ymodel` 保存与重开。

## 算法

1. **收集**：`SemanticGeometry::Body3d` 的 `display.mesh` 三角形提供遮挡面；`display.edges` 提供候选边；
   `SemanticGeometry::Mesh` 同样处理。面内三角剖分对角线按二面角 `>20°` 判为折痕边，平滑曲面补
   silhouette 边（相邻面在视图法向上的符号相反）。普通 LINE/POLYLINE/CIRCLE/ARC/ELLIPSE/SPLINE 走
   `cad-geometry` 的共享采样器。候选边按端点精确位模式去重。
2. **剖切**：三角形按保留半空间做 Sutherland–Hodgman 裁剪并扇形三角化；边按深度插值切成多段；
   原三角形与剖切平面的交线单独成为剖面段。
3. **隐藏线**：把裁剪后的三角形正交投影到纸面，插入均匀网格；每个候选边段按
   `模型对角线 / 1024` 的步长采样，查询该纸面点最近三角形深度；边深度小于最近面深度减
   `模型对角线 × 1e-6` 时判为隐藏。连续同可见性的采样合成一条 polyline。
4. **写出**：`cad-app` 用一次 `apply_drawing_changes...` 提交图层和实体，随后 `publish_candidate`
   记录一条 undo；`ChangeScope` 带 header，保存时按分片重编码。

## 明确边界

- **不是精确 B-rep HLR**：遮挡面是存储的显示三角网，曲线是共享采样器的折线；剖切/隐藏边界精度
  受采样步长限制，平滑曲面轮廓精度受导入时三角剖分限制。`MAKE2D` 不会重新求值内核。
- **不展开 INSERT 块引用**：块定义内的几何不在本次投影中；完成后状态以 `make2d.done_insert_skipped`
  明示（而不是把不完整结果写成普通的 `make2d.done`）。
- **静态副本**：不随模型修改更新，没有关联视图、没有剖切线/箭头、没有局部剖/阶梯剖、没有剖切面
  封盖填充、没有隐藏线线型/打印样式表、没有纸张视图或 BOM/标注。
- **不处理文本/标注/光栅/点**；只投影几何曲线与显示网格/边。
- 当前只在 Linux 上运行了共享命令、前端和真实 `house.skp` 归档测试；Windows/macOS/Android/Web
  的运行时 **NOT VERIFIED**（共享 crate 编译通过不等于载体验收）。

## 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked make2d` | PASS（8 passed） |
| `cargo test -p cad-ui-core --locked make2d` | PASS（1 passed） |
| `(cd apps/desktop-ui && npm test)` | PASS（2245 passed，含 `make2d.test.ts`、菜单 action 与 concept 托盘夹具） |
| `cargo test -p app-linux --test make2d_house --locked -- --nocapture` | PASS（真实 `fixtures/skp/house.skp`；产物 `target/make2d/house.make2d.ymodel`，1,974,441 bytes，visible=1011 / hidden=199 / section=408，经真实 `ZipArchive` 读回） |
| `cargo clippy -p cad-app -p cad-ui-core --lib --locked -- -D warnings` | PASS |
| `python3 scripts/check-i18n.py` / `check-file-size.py` / `check-architecture.py` / `check-command-docs.py` | PASS |

`house.make2d.ymodel` 的 `tables/layers.json` 实测包含 `MAKE2D_VISIBLE`、`MAKE2D_HIDDEN`、`MAKE2D_SECTION`；
`document.json` 的 `application_domain` 为 `concept`，`minor` 为 13（该样本没有更高档位特性）。

## 证据边界

`house.skp` 只证明该样本在 Linux 本机上的导入 → 投影 → `.ymodel` 往返；不是 SketchUp UI、
真实 GPU、像素、性能或所有载体的验收。隐藏线是三角网可见性判定，不是解析曲面 HLR。

## 2026-12-05 补充：后台作业、进度与完成提示

### 问题

38 MB 的真实 RVT 样本（`/home/zenglanmu/下载/rmeadvancedsampleproject.rvt`，6932 个导入实体）
在同步命令路径上测到：`collect` 约 2.2 s、`classify` 约 99 s；`MAKE2D TOP VISIBLE` 整条命令
耗时约 105 s，`HIDDEN` 更高。命令在宿主 tick 上同步执行，期间界面不重绘、状态栏无进度，
完成后也没有任何用户可见提示，表现为“假死”。

### 改动

- `MAKE2D` 只做方向/参数校验与快照，随后启动一个 `cad-app` 后台作业；native 载体使用线程
  worker，`dom-canvas`（wasm）在会话线程内联执行同一作业（无中途取消，页面仍会阻塞）。
- worker 在 `collect`（扫描模型空间实体）与 `classify`（隐藏线判定）阶段通过原子量报告
  `done/total`；`cad_status.make2dProgress` 暴露 `{phase, done, total}`，UI 在 AutoCAD 状态栏和
  领域状态栏显示实时百分比，并按每 1% 合并状态事件以免每帧刷快照。
- 宿主 tick 轮询后一次性提交（一个事务/一步撤销）；结果按 `SceneIdentity` 复核，运行期间图形
  被改动则丢弃并报 `make2d.stale`。完成/失败/取消分别落到 `make2d.done`（有 INSERT 时
  `make2d.done_insert_skipped`）/`make2d.failed`/`make2d.cancelled`，UI 用成功/提示色而不是错误色显示。
- `CANCEL` 不是本次接线范围；文档替换/关闭会 abort 作业。Web/X11 的内联路径没有中途取消。

### 本轮验证（Linux 本机，dev/test profile，非 release 性能结论）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked make2d` | PASS（9 passed，含“命令先返回、进度存在、随后提交”） |
| `cargo test -p app-linux --test make2d_house --locked -- --nocapture` | PASS（visible=1011 / hidden=199 / section=408，归档读回一致） |
| `(cd apps/desktop-ui && npm test)` | PASS（2258 passed，含 `make2d-progress.test.ts`） |
| `cargo check -p app-web --target wasm32-unknown-unknown --locked` | PASS |
| `cargo test -p app-web --locked` | PASS（155 passed） |
| `cargo clippy -p cad-app -p cad-host -p cad-ui-core --all-targets --locked -- -D warnings` | PASS |
| `python3 scripts/check-i18n.py` / `check-file-size.py` / `check-architecture.py` | PASS |

真实 RVT 临时探针（测试文件已删除，不进入仓库）：

```text
OPEN ok: entities=6932 elapsed=15.27s
COMMAND returned in 58ms
PROGRESS phase=classify done=7168/2187319 elapsed=5.07s
PROGRESS phase=classify done=171008/2187319 elapsed=15.08s
...（每 5 s 一次，持续到 100 s）
PROGRESS phase=classify done=2181120/2187319 elapsed=100.22s
DONE visible=27595 hidden=1871854 section=0 elapsed=107.48s
```

命令从“阻塞约 105 s”变为“58 ms 返回并持续报告进度”；总计算时间仍是约 107 s（隐藏线输出
1.87 M 条 polyline），本轮没有优化算法或限制输出规模。

### 证据边界

- 上述数字是 Linux 本机 dev/test profile 的观测，不是 release 性能、GPU、像素或产品验收。
- Windows/macOS/Android 只做了共享 crate 编译/契约；`dom-canvas` 只做了 wasm 编译与 host 测试，
  **运行时 NOT VERIFIED**，且其内联路径没有进度重绘和中途取消。
- 本轮没有运行全量 workspace 测试或全量门禁；未运行的项按 AGENTS 记 **NOT RUN**。
