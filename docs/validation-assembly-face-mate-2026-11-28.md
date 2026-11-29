# 装配面/边配合：精确体平面与网格边（2026-11-28）

`MATE COINCIDENT/PARALLEL` 现在接受精确体的**平面**或**线性网格边**子元素：配合保存子元素键，
求解时按当前几何重新解析，保存/重开重放；不支持的配合类型和引用组合显式拒绝/pending。

## 1. 已接线

- **选择**：两个引用要么都是模型空间 INSERT 组件（原有的原点配合），要么都是 `Body3d` 且带
  `sub_element`。混合（一个整体/一个面）、整体 body 无子元素、块引用带子元素都按
  `assembly.mate.sub_element` / `assembly.mate.reference_mix` 拒绝；面与边混配同样拒绝。
- **面引用**：`brep:face:<shell>/<face>` 解析精确 B-rep 的 `BrepSurface::Plane`（含
  `reversed` 与 `BrepPlacement`），得到面点/法向。
- **边引用**：拾取键 `mesh:edge:<bits>` 是世界端点派生的，会随组件移动失效；写入时规范化为
  **稳定边序号** `mesh:edge-index:<n>`（按当前 body 网格的唯一焊接边排序）。求解/重开按
  index 从当前网格取边，因此移动后仍可重解。
- **求解**：`COINCIDENT` 面 = 第二个面法向与第一个反向、面原点重合；`COINCIDENT` 边 =
  方向一致、边中点重合；`PARALLEL` 面/边 = 方向一致、不平移。旋转用轴角/Rodrigues 绕第二
  引用的锚点，随后平移；与原有原点配合的有界固定点循环共用 8 趟上限。
- **持久化**：`tables/mates.json` 行新增可选 `sub_elements`（两项非空键，缺省=原点配合），
  仍在 minor 37 的未发布表内；打开时按 target body 与子元素存在性过滤，再重放。
- **UI**：配合面板/树照旧显示“重合/平行”；ribbon 新增“更多配合（距离/角度）”pending 行，
  说明面/边选择后的其它配合类型未实现。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --test assembly_face_mate --locked` | PASS（**3 passed**：面重合移动 B 并保存/重开；边重合按稳定 index 移动并重开；整体/混合引用按名拒绝） |
| `cargo test -p cad-app --test assembly_roundtrip --locked` | PASS（**7 passed**，原点配合回归） |
| `cargo test -p cad-domain --locked` | PASS（**295 passed**，`sub_elements` 行校验） |
| `cargo test -p cad-app --lib --locked` | PASS（**3615 passed**） |
| `cargo test -p cad-host --lib --locked` | PASS（**511 passed**） |
| `cargo test -p cad-ui-core --locked` | PASS（**1007 passed**） |
| `cargo test -p cad-store-zip --lib --locked` / `app-web --lib` | PASS（**49 / 155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2182 passed**，更多配合 pending 行 + 既有契约） |
| `cargo fmt --all -- --check` / clippy / file-size / i18n / architecture / command-docs / fixture-manifest | PASS |
| 域 chrome 基线 | **6/6 0.000%**（软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/assembly-face-mate.png`，打开
`assembly-face-mate.ymodel`（两个精确盒体，A 的 +Z 面与 B 的 -Z 面重合）。画面显示 B 落在 A
上；FeatureManager 显示 `配合 / 重合配合 / 实体 #100 / #101`；配合面板列出“重合配合
#100 · #101”。

## 3. NOT VERIFIED / 不在范围

- 只有平面与网格边；圆柱/球面、非平面面、B-rep 精确边（当前边键来自显示三角网格）不建模。
- 面重合按“面原点 + 法向”求解，不做面内滑动自由度、配合翻转/对齐切换、距离/角度/同心/相切
  等其它类型；整体 body 选择不是配合引用。
- 边键规范化为网格唯一边序号；网格重三角化会改变序号（本构建没有重新三角化的路径）。
- 真实 GPU、真机与 Windows/macOS/Android 运行时 NOT VERIFIED；截图仅软件 Chromium 布局证据。
