# Linux 客户端：网格面擦除与共面边合并（house.skp，2026-11-30）

范围：[ADR-0106](adr/0106-mesh-face-erase.md)（`ERASE` 的 Eraser 面/边语义）。
本轮在真实 Linux 客户端（`app-linux`，native Wayland `native-below`）里打开本地
`house.skp`，通过 `YACR_PROBE_CAD_SCRIPT_FILE` 在真实 WebView 中执行
`scripts/lib/linux-concept/sequence.js`，用 **synthetic DOM pointer events** 点击
Follow Me 网格的一个面并执行 `ERASE`；不是 OS 鼠标，也不是像素/性能验收。

## 1. 运行

```bash
cargo build --release -p app-linux --bin yacr \
  --features tauri/custom-protocol --locked

WAYLAND_DISPLAY=wayland-0 XDG_RUNTIME_DIR=/run/user/1000 \
bash scripts/linux-concept-evidence.sh \
  --out /tmp/opencode/linux-erase-final-20261130T144544 \
  --at 15 --readback 60 --timeout 200
```

宿主日志确认真实适配器与 presentation：

```text
[probe] bridge wayland presenter ready generation=1 backend=vulkan
adapter=Quadro P620 device_type=discrete_gpu present_mode=Mailbox
```

## 2. 结果（PASS）

脚本读回（`window.__yacr_cad_script`）：

```json
steps = [
  {"step":"RECTANG","before":66,"after":67,"picks":2},
  {"step":"LINE","before":67,"after":68,"picks":2},
  {"step":"followme","profile":"AcDbPolyline #67","path":"AcDbLine #68","before":68,"after":69},
  {"step":"RECTANG","before":69,"after":70,"picks":2},
  {"step":"LINE","before":70,"after":71,"picks":2},
  {"step":"followme","profile":"AcDbPolyline #70","path":"AcDbLine #71","before":71,"after":72}
]
erase = {
  "entity": 72,
  "key": "followme.wall.0.3",
  "trianglesBefore": 12,
  "trianglesAfter": 10,
  "facesBefore": 6,
  "facesAfter": 5,
  "trianglesRestored": 12,
  "cleared": true,
  "error": null
}
union = {"before":72,"after":71,"error":null,"meshRows":["AcDbSubDMesh #73"]}
```

wrapper 结论：

```text
linux-concept-evidence: PASS (house.skp -> concept -> 2x Follow Me -> ERASE face + UNDO -> Union)
```

含义：

1. 点击命中的是 `followme.wall.0.3`（一个真实的面 key，不是 `mesh:edge:`）；
2. `ERASE` 后网格行仍是 entity 72，三角形 `12→10`、面 `6→5`，其余面与顶点保留；
3. 提交后会话选择为空（被擦的面 key 不残留）；
4. `UNDO` 把三角形恢复到 `12`；
5. 随后两个 Follow Me 网格仍能 `UNION` 成一个结果体（`72→71`）。

## 3. 证据边界

- **synthetic DOM pointer events**，不是 OS 鼠标；没有 evdev/XInput 路径。
- 真实 GPU（Quadro P620/Vulkan/Mailbox），但没有像素、golden、性能或帧时间断言。
- 只覆盖 Linux Wayland `native-below`；Windows、macOS、Android、Web **NOT RUN**。
- `house.skp` 仍是本地样本（`.gitignore`，再分发许可未确认），导入是 `Partial` 预览。
- 只验证**面**擦除；边擦除/共面合并按 `mesh.erase_edges_not_implemented` 明确拒绝，
  没有“擦边自动补面”、sticky geometry 或面/边推断。
- 脚本里的零点击工具（`FOLLOWME`)在一个 tick 内重复提交时可能被推迟；证据脚本会重发同一
  选择器（幂等）后再等工具出现。这是证据 harness 的确定性处理，宿主调度本身未在本轮修改。
- 第一次点击落在三角形边附近会命中 `mesh:edge:`，脚本会换一个面内部点重试；这不是
  产品行为，而是证据脚本避免把边当成面。

## 4. 边擦除与共面合并（同日追加）

同一 Linux 客户端、同一 `house.skp`，在同一脚本里再画一个第三体：`RECTANG` 轮廓 +
**共线两段 `PLINE` 路径**（3 个点，方向沿世界 Y），`FOLLOWME` 后点击路径中点。两个相邻
墙面在这个共享边上共面且 key 不同，`ERASE` 合并它们。脚本按 **几何派生 key 的坐标** 选取
恒定 y 的三条边中的中间一条（起点端盖边、交汇边、终点端盖边），避免把端盖边界边当成交汇边。

运行（`--out /tmp/opencode/linux-edge12-20261130T155915`）：

```text
[probe] bridge wayland presenter ready generation=1 backend=vulkan
adapter=Quadro P620 device_type=discrete_gpu present_mode=Mailbox
```

读回：

```json
erase = {"entity":73,"key":"followme.wall.0.3",
         "trianglesBefore":12,"trianglesAfter":10,
         "facesBefore":6,"facesAfter":5,"trianglesRestored":12,
         "cleared":true,"error":null}
edge = {"entity":69,
        "key":"mesh:edge:3febd537…:4000d4b0…",
        "candidates":2,
        "facesBefore":10,"facesAfter":9,
        "trianglesBefore":20,"trianglesAfter":20,
        "facesRestored":10,"cleared":true,"error":null}
union = {"before":73,"after":72,"error":null,"meshRows":["AcDbSubDMesh #74"]}
```

含义：交汇边合并后**面数 10→9、三角形数仍 20**（没有删几何），`UNDO` 恢复 10 个面；
随后两个网格仍能 `UNION` 成一个结果体。wrapper 结论：

```text
linux-concept-evidence: PASS (house.skp -> concept -> 2x Follow Me -> ERASE face/edge + UNDO -> Union)
```

### 边界

- 第三体在脚本里用 `PLINE` + `FOLLOWME` 生成；脚本会先在交汇点附近的小网格上点击，读取
  `mesh:edge:` key 的端点坐标，再选恒定 y 的中间一条。**不是**“擦任意边”的通用证据。
- 非共面共享边、面内部对角线、非流形边只由 Rust 契约测试覆盖（`cad-mesh-edit` 12 个
  erase 用例 + `cad-app` 14 个 mesh_edit 用例），本 Linux 运行没有构造这些输入。
- 同一轮里有一个尝试的 Follow Me 体因为零点击工具的提交被推迟而跳过（脚本记录
  `RECTANG start` 超时）。证据仍覆盖两次成功 Follow Me（边体 + 面体）、面擦除、边合并与
  Union；不把这个超时写成产品失败或产品成功。
- 其余边界同第 3 节（synthetic DOM 输入、真实 P620/Vulkan、无像素/性能结论、仅 Linux
  Wayland `native-below`）。
