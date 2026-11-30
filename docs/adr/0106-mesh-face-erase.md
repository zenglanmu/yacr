# ADR-0106：网格面擦除（ERASE 的 Eraser 面语义）

- 状态：**已接受（决策，2026-11-30）**；**已实现（2026-11-30，Linux 客户端真实运行证据；无像素/性能结论）**
- 关联：ADR-0061（网格内核/共享编辑层）、`cad-mesh-edit`、P-MESH-2 的 `face_sources`

## 背景

概念域的 Eraser 一直只有 `ERASE` 的**整实体删除**：选中一个 `AcDbSubDMesh` 按 `ERASE`，
整行消失。SketchUp 的橡皮擦作用在**面/边**上：擦掉一个面，物体其余部分与实体身份保留。
P-MESH-2 已经让拾取产生带 `face_sources` key 的面选择，`MOVE`/`PRESSPULL` 也按该 key
编辑面区域，但 `ERASE` 仍把面选择降级成整实体删除（`drawing.erase.sub_element` 诊断）。

## 决策

- `cad-mesh-edit` 新增 `erase_faces(mesh, keys)`：按持久化的 `Mesh.face_sources` key 删除
  **整组**三角形（一个 quad 面可能是两个三角形），返回剩余网格与
  `faces_removed`/`triangles_removed`/`triangles_remaining`。顶点与逐顶点通道
  （颜色/UV/纹理/PBR）保留：这里只移除整三角形，逐顶点数据仍然对应真实顶点。
- `ERASE` 遇到网格面子元素选择时走这条路径，而不是整实体删除：
  - 一次事务、一步撤销；网格行的 entity id 不变，`type_key` 写成 `MESH_TYPE_KEY`
    （与 `MOVE`/`PRESSPULL` 的产物一致）；
  - 诊断 `mesh.erase_faces` 报告擦掉的面数/三角形数/剩余数；
  - 提交后清空会话选择：被擦的 face key 已不存在，保留它会产生悬挂选择；
  - **不**写 `OOPS` 快照（`OOPS` 恢复的是整实体删除，面擦除只由 `UNDO` 恢复）。
- 具名拒绝（全部在写入前）：
  - `mesh.erase_face_unknown`：选中的 key 没有三角形承载；
  - `mesh.erase_last_face`：擦完会没有面（本层没有独立边几何，空网格行是隐形对象）；
  - `mesh.erase_edges_not_implemented`：选中 `mesh:edge:` key（边擦除/合并是另一条路径）；
  - `mesh.face_identity_unavailable`：网格没有逐三角形面身份；
  - `mesh.erase_mixed_selection`：面选择与整实体选择混在一次 ERASE 中。
- `Entity Info` 为带 `face_sources` 的网格新增只读 `faces` 行（distinct source key 数）；
  没有面身份的网格**不显示**该行，而不是显示 `0`。

## 不在本 ADR 范围

- 边擦除与共面面合并（heal），以及 SketchUp 的“擦边自动补面”。
- 由闭合边环自动创建面、sticky geometry、面/边推断。
- 擦除后重算法线/UV；面擦除本身不产生新几何，因此不改写这些通道。
- 像素/golden、真实 OS 鼠标、其它载体运行时。

## 后果

- Eraser 从 `full`（整实体）改为 `partial`：整实体 + 网格面已实现，边未实现；
  50% 线仍满足（53/69）。
- `.ymodel` 档位不变：`face_sources` 已是既有字段，面擦除只是减少三角形。
- Linux 证据：`scripts/linux-concept-evidence.sh` 在真实 `app-linux`（Wayland `native-below`，
  Quadro P620/Vulkan）里点击一个 Follow Me 网格面，`ERASE` 后三角形数减 2，`UNDO` 恢复；
  输入是 synthetic DOM pointer events，不是 OS 鼠标。

## 2026-11-30 追加：边擦除与共面合并

`ERASE` 的 Eraser 语义补上边的三种结果，仍是同一事务/一步撤销、同一 `face_sources` 身份：

- **边界边**（恰好 1 个相邻三角形）：删除该三角形所属的**整个源面**（与面擦除共用
  `erase_faces`），因此擦掉最后一个面仍按 `mesh.erase_last_face` 拒绝。
- **共面共享边**（2 个相邻三角形、两个不同源 key）：把两个面合并成一个 key，**所有三角形保留**；
  保留较大区域（三角形数多）的 key，平局取字典序较小者，这样合并后的面继承主导面的涂刷身份。
  两个面的法向必须同向且平面偏移在容差内，否则按 `mesh.erase_edge_not_coplanar` 拒绝。
- **同 key 两侧**：是面内部的三角剖分对角线，不是 SketchUp 边，按
  `mesh.erase_edge_face_interior` 拒绝；**超过 2 个相邻三角形**按
  `mesh.erase_edge_non_manifold` 拒绝；找不到几何派生 key 按 `mesh.erase_edge_unknown` 拒绝。

命令层：一次 `ERASE` 只处理一条边（`mesh.erase_edge_one_at_a_time`），边与面混选按
`mesh.erase_mixed_sub_elements` 拒绝；成功诊断是 `mesh.erase_edge_merged`（合并，报告保留/消失的
key）或 `mesh.erase_edge_face`（边界边带走一个面）。不做“擦边自动补面”、sticky geometry 或
边推断；非共面共享边不合并，也不假装是平面。

Linux 证据（2026-11-30，`/tmp/opencode/linux-edge12-20261130T155915`）：第三体用共线两段
`PLINE` 路径生成，点击交汇边 `ERASE` 后面 `10→9`、三角形仍 `20`，`UNDO` 恢复 `10`；
同一运行的网格面擦除是三角形 `12→10`、面 `6→5`，两网格 `UNION` `73→72`。Rust 契约覆盖
边界边、非共面、面内部对角线、非流形与未知 key；Linux 运行只构造了共面交汇边。
