# DLSS 光线重建（RR）调查门槛

- 日期：2026-12-08（初稿）；更新：2026-12-09（NGX 路径已接线）。
- 状态：**已实现（NGX）**；菜单 / 环境变量 `dlss-rr`（`LARP_UPSCALER=4`），CreateFeature 特征号 **13**（`NVSDK_NGX_Feature_RayReconstruction`）。无 guides／相机时每帧回退到 Super Resolution；创建／评估失败后本局固定走 SR。

## 实现摘要（对齐 DelusionFix / dilih）

| 部件 | 位置 | 作用 |
|------|------|------|
| G-buffer 监视 | `gbuffer.rs` + `draw.rs` `targets_viewed` | 识别延迟 opaque 六槽 RT（RGBA8 + RG16F MV + depth） |
| Guide 解码 | `rrdecode.rs` | 八面体法线／粗糙度、sRGB 反照率、镜面编码 → RR 线性纹理 |
| NGX Create／Evaluate | `dlss.rs` | 特征 13；绑定 DiffuseAlbedo／SpecularAlbedo／GBuffer.Normals + 相机矩阵 |
| 菜单 | `larp-game` `upscaler` → `dlss-rr` | 非默认；仅主动选择 |
| 探测 | `dlssrr.rs` + `LARP_RR_PROBE` | 库存日志；`wired()` = NGX `SuperSamplingDenoising.Available` |

可选：`LARP_DLSS_RR_PRESET=default|d|e|f`。

## 原先门槛（调查阶段记录，已关闭）

此前仅有 SR 的 Color／Depth／MV，材质表与常量池只能当调查入口。对照 DelusionFix 后确认：标题延迟 G-buffer 槽 0–2 即 diffuse／normal+smoothness／specular，经 `rrdecode` 即可交给 NGX；特征号以 SDK 头文件为准为 **13**（旧脚手架曾误写 12）。

## 验收要点

1. 有 `nvngx_dlssd.dll` 的模型目录；prepare 日志出现 `Ray Reconstruction available`。
2. 选 `dlss-rr` 后，延迟场景应出现 `the title's G-buffer found`；无 G-buffer／相机时状态行说明 SR 顶替。
3. 反射、细小几何、切镜、动态分辨率；可随时切回 `dlss`。
4. Streamline `sl.dlss_d` **未**作为默认路径（仍 NGX）；`plugins_for(..., want_rr)` 仅库存。

参考：[NVIDIA RR 接入指南](https://github.com/NVIDIA-RTX/Streamline/blob/main/docs/ProgrammingGuideDLSS_RR.md)、DelusionFix `larp-src/crates/larp-gpu`（`gbuffer`／`rrdecode`／`dlss`）。
