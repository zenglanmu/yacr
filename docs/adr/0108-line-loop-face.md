# ADR-0108：闭合共面 LINE 环创建面（概念域）

- 状态：**已接受（决策，2026-11-30）**；**已实现（2026-11-30，Rust/命令契约；Linux 真机证据见文末）**
- 关联：ADR-0061（网格共享编辑层）、ADR-0106（面/边擦除）、ADR-0107（LINE 切分面）

## 背景

SketchUp 里画完闭合的最后一条边，面上就出现一个有填充的面。本仓此前只有：
`RECTANG`/`PLINE` 这类**一条**闭合多段线（不是面），以及 `FOLLOWME`/`PRESSPULL` 生成的闭合体。
用一组 `LINE` 围出三角形/四边形时，文档里只有线，没有面；既不能选中“那个面”，也不能涂刷。

## 决策

- `cad-mesh-edit::face_from_loop(points)`：
  - 至少三个互不重复的顶点；连续重复与首尾闭合点会被去掉，其它重复按
    `mesh.loop_duplicate_vertex` 拒绝；
  - 所有顶点必须共面（`mesh.loop_not_planar`），环必须简单（非自交，
    `mesh.loop_self_intersecting`）且有非零面积（`mesh.loop_degenerate`）；
  - 水平环统一朝 `+Z`（plan view 的正面），非水平环保留 Newell 方向；
  - 耳切三角化，每个三角形都带同一个稳定 key `loop:face:<hash>`；hash 是顶点 bits 排序后的
    FNV-1a，因此同一个环换起点/换方向得到同一个 key；
  - 产物是一行**开放** `Mesh`（顶点、三角形、`face_sources`；不保留法线/UV/颜色）。
- 命令层（`Application::create_face_for_line`）：
  - 只在 **concept** 应用域、`LINE` 提交之后运行；只收集模型空间的 `LINE` 行（多段线不参与）；
  - 以新线为种子，在端点图上用 BFS 找**最短**回路（至少 3 条边）；端点按 1e-6 相对容差合并；
  - `face_from_loop` 通过且该 key 在文档里尚不存在时，插入一行 `AcDbSubDMesh`；
    重复的闭合线/撤销后重画不会叠第二张面；
  - 插入是**第二个事务**（UNDO 先撤面，再撤线）；线实体保持原位；
  - 诊断 `mesh.loop_face` 报告顶点数、三角形数与 key；找不到有效回路时静默保留普通 LINE；
  - 与 ADR-0107 的切分互斥：一条线切了闭合体的面就不再建环面。
- 可选中/可涂刷：面行有 `face_sources`，点击得到 `loop:face:<hash>` 子元素；`PAINT <name>`
  按该 key 写文档材质的面赋值；Entity Info 的 `faces` 行为 1。

## 不在本 ADR 范围

- 开放面的 `PRESSPULL`/`MOVE`（仍要求闭合 2-流形，按名拒绝）；把面自动升级为闭合体。
- 多段线/圆弧/曲线围成的环；跨图层/跨块的环；多个环一次成面（内环/孔）。
- sticky geometry、边在交点自动打断、面/边推断。
- 精确实体、其它应用域、像素/性能。

## 后果

- 概念域用 `LINE` 围出闭合共面环会得到一个真实的面行：可选中、可涂刷、可在 Entity Info
  看到 1 个面；线仍然是独立的线实体。
- `.ymodel` 档位不变（`face_sources` 是既有字段），新增的是 `loop:face:*` key。
- 概念域覆盖表在 `LINE` 边界里补上“闭合环建面（开放面，不参与推拉）”；不把它写成
  SketchUp sticky geometry 或自动推拉已完成。

Linux 证据（2026-11-30，`/tmp/opencode/linux-loop-20261130T165434`）：三条 `LINE` 闭合的
三角形得到 `faces:1`/`triangles:1` 的开放面行 `#79`，点击得到
`loop:face:b4243ff6faddb586`，`PAINT Red` 后 `cad_materials` 出现 Red 行；同一轮切分/
擦除/边合并/Union 仍全部通过。命令层契约另有三角形面 key 的面赋值、正方形 2 三角形、
开放链/其它域不建面、重复闭合线不叠面的用例。
