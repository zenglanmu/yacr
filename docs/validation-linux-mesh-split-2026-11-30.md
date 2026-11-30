# Linux 客户端：LINE 在网格面上切分源面（house.skp，2026-11-30）

范围：[ADR-0107](adr/0107-line-splits-face.md)（概念域 `LINE` 的面切分）。
真实 Linux 客户端（`app-linux`，native Wayland `native-below`）打开本地 `house.skp`，
`YACR_PROBE_CAD_SCRIPT_FILE` 在真实 WebView 里执行
`scripts/lib/linux-concept/sequence.js`；点击是 **synthetic DOM pointer events**，不是 OS 鼠标。

## 1. 运行

```bash
cargo build --release -p app-linux --bin yacr \
  --features tauri/custom-protocol --locked

WAYLAND_DISPLAY=wayland-0 XDG_RUNTIME_DIR=/run/user/1000 \
bash scripts/linux-concept-evidence.sh \
  --out /tmp/opencode/linux-split2-20261130T163206 \
  --at 15 --readback 90 --timeout 360
```

宿主日志：

```text
[probe] bridge wayland presenter ready generation=1 backend=vulkan
adapter=Quadro P620 device_type=discrete_gpu present_mode=Mailbox
```

## 2. 场景

1. 先画一个共线两段 `PLINE` 路径的 Follow Me 体（边合并证据用，见
   `validation-linux-mesh-erase-2026-11-30.md`）。
2. 画第二个 Follow Me 体：矩形轮廓 + **竖直** `LINE` 路径（`(0.47,0.50)→(0.47,0.30)`）。
   竖直路径让截面的一条轴保持水平，管壁里存在**水平**面，plan view 的平行线才能切它。
3. 在 `concept` 域画一条跨过管壁的 `LINE`：`(0.40,0.40)→(0.54,0.40)`（z=0）。顶面在
   z≈+0.05，命令按平行平面把线投影上去，切分该面。
4. 选中被切分后的网格读回 face/triangle 行；再在同一体上做面擦除与 Undo；最后与边合并体
   `UNION`。

## 3. 结果（PASS）

```json
split = {"entity":73,
         "facesBefore":6,"facesAfter":7,
         "trianglesBefore":12,"trianglesAfter":16,
         "error":null}
erase = {"entity":73,"key":"followme.wall.0.0",
         "trianglesBefore":16,"trianglesAfter":14,
         "facesBefore":7,"facesAfter":6,
         "trianglesRestored":16,"cleared":true,"error":null}
edge  = {"entity":69,"facesBefore":10,"facesAfter":9,
         "trianglesBefore":20,"trianglesAfter":20,
         "facesRestored":10,"cleared":true,"error":null}
union = {"before":74,"after":73,"error":null,"meshRows":["AcDbSubDMesh #75"]}
```

wrapper：

```text
linux-concept-evidence: PASS (house.skp -> concept -> 2x Follow Me -> LINE face split
  -> ERASE face/edge + UNDO -> Union)
```

含义：画线后网格行不变，**源面 6→7、三角形 12→16**（新边界顶点与相邻三角形一致化，网格仍
闭合）；随后擦除被切出的一个面把三角形降到 14、`UNDO` 恢复 16；边合并与 Union 仍正常。

## 4. 边界

- **synthetic DOM pointer events**，不是 OS 鼠标；真实 GPU（Quadro P620/Vulkan/Mailbox），
  没有像素/golden/性能/帧时间断言。
- 只覆盖 Linux Wayland `native-below`；Windows、macOS、Android、Web **NOT RUN**。
- 每条 `LINE` 只切**一个**面；切分是**第二个事务**（`UNDO` 先撤切分再撤线）；线实体保持
  原位、不并入网格；其它应用域、精确实体、开放壳不参与。
- 投影要求线方向与面平面**平行**；斜穿平面的线按 `mesh.split_not_parallel` 拒绝。本例的
  竖直路径是为了让水平壁存在；斜路径的 Follow Me 管壁通常是倾斜面，plan 线不平行。
- 同一轮里一个尝试的 Follow Me 体（`RECTANG start`）因为零点击工具提交被推迟而跳过；
  证据仍覆盖两次成功 Follow Me、面切分、面/边擦除与 Union。这是证据 harness 的调度现象，
  不写成产品成功或失败。
- `house.skp` 仍是本地样本（`.gitignore`，再分发许可未确认），导入是 `Partial` 预览。
