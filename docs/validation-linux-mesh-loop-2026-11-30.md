# Linux 客户端：闭合 LINE 环建面 + 涂刷（house.skp，2026-11-30）

范围：[ADR-0108](adr/0108-line-loop-face.md)（概念域闭合共面 LINE 环创建开放面）。
真实 Linux 客户端（`app-linux`，native Wayland `native-below`）打开本地 `house.skp`，
`YACR_PROBE_CAD_SCRIPT_FILE` 执行 `scripts/lib/linux-concept/sequence.js`；点击是
**synthetic DOM pointer events**，不是 OS 鼠标。

## 1. 运行

```bash
cargo build --release -p app-linux --bin yacr \
  --features tauri/custom-protocol --locked

WAYLAND_DISPLAY=wayland-0 XDG_RUNTIME_DIR=/run/user/1000 \
bash scripts/linux-concept-evidence.sh \
  --out /tmp/opencode/linux-loop-20261130T165434 \
  --at 15 --readback 100 --timeout 420
```

宿主日志：

```text
[probe] bridge wayland presenter ready generation=1 backend=vulkan
adapter=Quadro P620 device_type=discrete_gpu present_mode=Mailbox
```

## 2. 场景

在同一 `concept` 文档里先完成 Follow Me/切分/擦除/边合并/Union 证据，然后在空白区域用三条
`LINE` 围一个三角形：

```text
(0.14,0.58) -> (0.20,0.58)
(0.20,0.58) -> (0.20,0.64)
(0.20,0.64) -> (0.14,0.58)   # closing line
```

第三条线提交时命令层找到闭合环并插入一行开放 `AcDbSubDMesh` 面。随后从 Outliner 选中该行
读回 `faces`/`triangles`，再点击面内部取 `loop:face:<hash>` 子元素并 `PAINT Red`，读回
`cad_materials` 的 Red 行。

## 3. 结果（PASS）

```json
loop  = {"entity":79,"faces":1,"triangles":1,"entityRows":4}
paint = {"entity":79,"faceKey":"loop:face:b4243ff6faddb586","material":"Red"}
split = {"entity":73,"facesBefore":6,"facesAfter":7,
         "trianglesBefore":12,"trianglesAfter":16}
erase = {"entity":73,"trianglesBefore":16,"trianglesAfter":14,
         "facesBefore":7,"facesAfter":6,"trianglesRestored":16}
edge  = {"entity":69,"facesBefore":10,"facesAfter":9,
         "trianglesBefore":20,"trianglesAfter":20,"facesRestored":10}
union = {"before":74,"after":73,"error":null,"meshRows":["AcDbSubDMesh #75"]}
```

wrapper：

```text
linux-concept-evidence: PASS (house.skp -> concept -> 2x Follow Me -> LINE split/loop
  face+paint -> ERASE face/edge + UNDO -> Union)
```

含义：

- 第三条线使实体数从 75 跳到 77（线 + 面各一个事务），共 4 个新行（3 线 + 1 面）；
- 面行 `#79` 是可寻址的开放 `Mesh`：`faces:1`、`triangles:1`；
- 点击面得到真实 `loop:face:b4243ff6faddb586` 子元素 key；
- `PAINT Red` 成功，`cad_materials` 出现 Red 行（面 key 赋值同时被 Rust 契约
  `three_concept_lines_closing_a_triangle_create_one_paintable_face` 钉住）。

## 4. 边界

- **synthetic DOM pointer events**，不是 OS 鼠标；真实 GPU（Quadro P620/Vulkan/Mailbox），
  没有像素/golden/性能/帧时间断言。
- 只覆盖 Linux Wayland `native-below`；Windows、macOS、Android、Web **NOT RUN**。
- 只处理概念域、模型空间、`LINE` 行；多段线/圆弧、其它域、精确实体不参与。每个环只建
  一个面（重复闭合线/撤销重画不叠面），插入是**第二个事务**（UNDO 先撤面再撤线）。
- 生成的是**开放面**：`PRESSPULL`/`MOVE` 仍要求闭合 2-流形并按名拒绝；没有把它升级成体。
- 同一轮里一个尝试的 Follow Me 体（`RECTANG start`）被零点击工具的提交延迟跳过；证据仍
  覆盖两次成功 Follow Me、切分、环面、面/边擦除与 Union。这是证据 harness 的调度现象。
- `house.skp` 仍为本地样本（`.gitignore`，再分发许可未确认），导入是 `Partial` 预览。
