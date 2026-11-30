# Linux 客户端：材质行纹理赋值（house.skp，2026-11-30）

范围：[ADR-0112](adr/0112-material-texture-assignment.md)（`Material.texture` + `MATERIAL ... TEXTURE`
+ `cad_materials` 赋值投影 + 渲染期平面 UV）。真实 Linux 客户端（`app-linux`，native Wayland
`native-below`）打开本地 `house.skp`；`YACR_PROBE_CAD_SCRIPT_FILE` 执行
`scripts/lib/linux-concept/materials.js`。本轮是**命令/读取**证据，没有点击；渲染采样由
`cad-representation` 的 fragment 契约测试守住，不是像素验收。

## 1. 运行

```bash
cargo build --release --locked -p app-linux --bin yacr --features tauri/custom-protocol

WAYLAND_DISPLAY=wayland-0 XDG_RUNTIME_DIR=/run/user/1000 \
bash scripts/linux-concept-evidence.sh --sequence materials \
  --out /tmp/opencode/linux-materials-texture-20261130T210410 \
  --at 15 --readback 60 --timeout 240
```

宿主日志（同一轮）：

```text
[probe] bridge wayland presenter ready generation=1 backend=vulkan adapter=Quadro P620 \
  device_type=discrete_gpu present_mode=Mailbox
[probe] status backend=Some("vulkan") adapter=Some("Quadro P620") size=1012x689 \
  frames=9 ticks=34 present_mode=Some("Mailbox") ... error=None
```

## 2. 结果（PASS）

```json
base = {"label": ".../fixtures/skp/house.skp", "count": 66, "domain": "concept"}
textures = {"textures": [
  {"key": "11344278721752b123ad00365222cbd6.jpg", "bytes": 17984},
  {"key": "37add82e84d86941cc56e94dd456772b.jpg", "bytes": 16975},
  {"key": "52c1a2319ceb6e9e1252c3ed80352939.jpg", "bytes": 50990},
  {"key": "57e94ab7f6dc45651402088c10230e7f.jpg", "bytes": 1820445}
], "total": 4, "truncated": false}
target = {"id": 64, "label": "SkpPreviewMesh #64"}
paint = {"entity": 64, "material": "Red", "entities": [64], "faceAssignments": [],
         "entityCountBefore": 66, "entityCountAfter": 66, "error": null}
textureSet = {"key": "11344278721752b123ad00365222cbd6.jpg",
              "texture": "11344278721752b123ad00365222cbd6.jpg",
              "entities": [64], "total": 1}
textureClear = {"texture": null, "entities": [64]}
textureRestored = {"texture": "11344278721752b123ad00365222cbd6.jpg", "entities": [64]}
```

含义：

- `PAINT Red` 在真实 SKP 网格行（`SkpPreviewMesh #64`）上创建文档材质行并写下整实体赋值；
  实体数 66 → 66（涂刷只写材质表，不产生实体）。
- `MATERIAL "Red" TEXTURE <key>` 把行指向文档纹理库里的真实 key，`cad_materials` 同时读回
  `texture` 和 `entities: [64]`，即**赋值与纹理引用来自同一份文档状态**。
- `TEXTURE NONE` 清空引用（读回 `null`）后再次设置同一个 key 成功，说明命令可逆且不是空成功。

## 3. 同一轮的回归（聚焦序列）

| 序列 | 结果 | 关键读回 |
|---|---|---|
| `inference`（`/tmp/opencode/linux-inference-reg-20261130T210814`） | PASS | `snapKind=endpoint`，两端 `z=0.289236`，`vertexSnap=true` |
| `sticky`（`/tmp/opencode/linux-sticky-reg-20261130T211216`） | PASS | 3 条 `LINE`，共享端点 `(3.800704, 4.108990, 0)` |

## 4. 验证的其它部分（Rust/前端契约，非真机）

- `cad-domain` 295、`cad-db` 529、`cad-store-zip` 全绿：`texture` 行只在 `Some` 时写入、
  minor 55 写读门禁、crafted minor-54 带 `texture` 被 `unsupported_minor` 拒绝、
  纹理 key 不在文档时 `material.texture_unknown`。
- `cad-representation` 389（含 `material_paint` 11）：整实体纹理给无 UV 网格生成有限平面 UV、
  逐面材质只给该面纹理、无纹理材质不发明 UV、importer UV 原样保留、文本 glyph 不取材质纹理。
- `cad-host` 532 / `cad-ui-core` 1012：`cad_materials` 的 `texture`/`entities`/`faces` 投影与
  wire JSON。
- `cad-app` materials 20 + `mesh_jobs` 18：`TEXTURE` 一步撤销、`NONE`、同值 `no_change`、
  未知 key 拒绝不写；Union 只替换两个操作数、第三个 mesh 行原样保留。
- 前端 `npm test` 2209 passed（`tsc --noEmit` + node 测试，含纹理输入/命令发射/解析）。

## 5. 边界

- 本轮真机证据是**命令 + 文档读取**：没有像素/golden/性能断言，也没有验证纹理在窗口里的视觉
  结果；平面 UV 的**视觉**方向/比例同样 NOT VERIFIED（契约只钉住 key、UV 数量与有限性）。
- 未验证 `.ymodel` 在真机上的保存→重开纹理往返（store 层有 minor 55 写读与拒绝测试）。
- 没有独立纹理文件导入、UV 编辑器/投影/平铺比例、非网格实体纹理；这些按 ADR-0112 仍是
  具名边界。
- `house.skp` 仍为本地样本（`.gitignore`，再分发许可未确认）；Windows/macOS/Android/Web 的
  同一能力未运行（Linux 之外只有编译/契约边界）。
