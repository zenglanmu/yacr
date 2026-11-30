# Linux 客户端：面/边推断（house.skp，2026-11-30）

范围：[ADR-0109](adr/0109-face-edge-inference.md)（概念域 sticky on-face + 网格顶点吸附）。
真实 Linux 客户端（`app-linux`，native Wayland `native-below`）打开本地 `house.skp`；
`YACR_PROBE_CAD_SCRIPT_FILE` 执行 `scripts/lib/linux-concept/inference.js`。这是**单独**的
聚焦证据，不和面擦除/切分/Union 的长序列混在一起。点击是 **synthetic DOM pointer events**，
不是 OS 鼠标。

## 1. 运行

```bash
cargo build --release -p app-linux --bin yacr \
  --features tauri/custom-protocol --locked

WAYLAND_DISPLAY=wayland-0 XDG_RUNTIME_DIR=/run/user/1000 \
bash scripts/linux-concept-evidence.sh --sequence inference \
  --out /tmp/opencode/linux-inference-seq2-20261130T181237 \
  --at 15 --readback 60 --timeout 260
```

宿主日志：

```text
[probe] bridge wayland presenter ready generation=1 backend=vulkan
adapter=Quadro P620 device_type=discrete_gpu present_mode=Mailbox
```

## 2. 场景

1. 概念域、top view；`OSNAP` 关闭时画一个矩形轮廓 + **竖直** `LINE` 路径，`FOLLOWME` 得到
   一个有水平顶面的闭合网格体（这一步保持工作平面 z=0）。
2. 开启 `OSNAP`，启动 `LINE`；把指针移到管壁四个角附近，读 `cad_status.snapKind`。
3. 仍在同一个 `LINE` 捕获里，在管壁内部点两个点并提交；选中新线，读回 `start`/`end`
   的世界坐标。

## 3. 结果（PASS）

```json
steps = [
  {"step":"RECTANG","before":66,"after":67},
  {"step":"LINE","before":67,"after":68},
  {"step":"followme","before":68,"after":69}
]
inference = {
  "entity": 70,
  "snapKind": "endpoint",
  "start": [-0.672816, 4.10899, 0.289236],
  "end":   [-0.364297, 4.10899, 0.289236]
}
vertexSnap = true
```

wrapper：

```text
linux-concept-evidence: PASS (house.skp -> concept -> FollowMe -> face inference/vertex snap)
```

含义：

- 指针移到网格顶点附近时状态报告 **`endpoint`**（网格 `Endpoint` 候选，不是工作平面点）；
- 两个内部点击都落在管壁平面：**z = 0.289236，非零且两者相等**，不是 z=0 的工作平面；
- 线行 `#70` 是普通 `AcDbLine`，两个端点位于同一面平面（sticky on-face）。

## 4. 边界

- **synthetic DOM pointer events**，不是 OS 鼠标；真实 GPU（Quadro P620/Vulkan/Mailbox），
  没有像素/golden/性能/帧时间断言。
- 只覆盖 Linux Wayland `native-below`；Windows、macOS、Android、Web **NOT RUN**。
- 第一切片把面推断与会话 `OSNAP` 绑定，并且只对 **`LINE`** 捕获启用；`RECTANG`/`POLYGON`
  等 +Z 约束工具、测量捕获、其它应用域、精确实体保持工作平面。`OSNAP` 关 = 原始工作平面。
- 网格吸附只给真实特征边（边界边或两侧 key 不同）的中点；三角剖分对角线不吸附。无
  `face_sources` 的网格只给顶点与外边界。
- 不是 sticky 拓扑：没有边自动切分/合并、面/边推断网络或自动推拉；这些仍是后续缺口。
- 同一轮的长序列（面擦除/切分/环面/Union）是独立证据；本文件只声明本聚焦运行的结论。
- `house.skp` 仍为本地样本（`.gitignore`，再分发许可未确认），导入是 `Partial` 预览。
