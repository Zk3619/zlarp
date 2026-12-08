# DLSS 光线重建（RR）调查门槛

- 日期：2026-12-08。
- 状态：**未实现功能**；本文件只规定正式接入前必须完成的调查，并记录目前已有线索，**不添加菜单开关**。代码侧脚手架与探测见 [开工清单](rr-nr-kickoff-2026-12-08.zh-CN.md)、`larp_gpu::dlssrr`。

## 为什么本批次不做

RR 需要漫反射／镜面反照率、法线、粗糙度等材质与光照相关输入，并满足深度、运动矢量、坐标与时序约定。当前超分路径只有颜色、深度、运动矢量、曝光等 FidelityFX 输入；打包中的 `nvngx_dlssd.dll` **不等于**已接入 RR。

强行加开关会在缺少正确输入时给出看似可用、实际错误的画面，违反「不破坏画质」约束。

## 仓库内已有线索（初筛，非验收）

| 线索 | 位置 | 含义 |
|------|------|------|
| 材质表／槽位诊断 | [`crates/larp-gpu/src/tableslots.rs`](../crates/larp-gpu/src/tableslots.rs) | 标题通过材质表命名纹理视图（注释指向 `gbuf_material_bind_instances_q` 与光追 hit record）；可能含 RR 所需通道，但未证明语义 |
| 材质常量池事件 | [`crates/larp-gpu/src/heapfeed.rs`](../crates/larp-gpu/src/heapfeed.rs) `Event::Material` | 有材质常量上传路径（日志文案 “the material constants”），需对照绑定布局 |
| GBuffer 相关 PIX 名 | [`crates/larp-gpu/src/host.rs`](../crates/larp-gpu/src/host.rs) 测试中的 `pix_begin_event("GBuffer")` | 仅命名线索，不能当作已暴露的 RR 输入 API |
| 当前 SR 绑定 | [`crates/larp-gpu/src/dlss.rs`](../crates/larp-gpu/src/dlss.rs) / [`slsr.rs`](../crates/larp-gpu/src/slsr.rs) `dispatch` | Color／Depth／MotionVectors／Exposure／Output —— **无** albedo／normal／roughness |
| Streamline RR 文档 | NVIDIA Programming Guide DLSS_RR | 需要 `sl.dlss_d`／对应 NGX feature；本仓库未做 `FEATURE` 创建／评估 |

结论：存在继续挖材质／GBuffer 的入口，但**尚未定位到可安全绑给 NGX／Streamline RR 的资源**。

## 建议的下一调查步骤（仍不实现开关）

1. 在 diagnostics／PIX 构建下抓一帧：记录 `GBuffer` 事件前后绑定的 RT／SRV 格式与尺寸，对照是否像 albedo／normal／roughness。
2. 对 `heapfeed::Event::Material` 上传内容做布局对照（常量偏移 vs 着色器反射），确认是否含通道选择信息而非纹理本身。
3. 在 `tableslots` 诊断输出（`LARP_*` 材质表日志）中筛选名称含 `gbuffer`／`albedo`／`normal`／`rough` 的槽位，建立「候选资源 → 生命周期」表；优先对照注释中的 `gbuf_material_bind_instances_q`。
4. 明确 RR 接入点候选：替换现有 FidelityFX→NGX／Streamline SR evaluate，或在其前插入；评估与现有 NIS 锐化、FG 输入采集的冲突。
5. 若走 Streamline：确认 `sl.dlss_d.dll` 发现／校验策略（与现有 `sl.dlss`／`sl.dlss_g` 插件矩阵并列），仍默认关闭。

## 正式实施前必须完成

1. **资源调查**：定位游戏对应通道（反照率、法线、粗糙度、命中距离／光照相关，视集成模式而定），记录格式、分辨率、坐标空间、动态分辨率与生命周期。
2. **语义验证**：用调试输出或抓帧确认通道含义，而不是从最终画面猜测。
3. **管线衔接**：明确 NGX 或 Streamline RR 的接入点，以及原有降噪／合成阶段如何旁路或替换。
4. **验收计划**：反射、细小几何、透明、遮挡变化、镜头切换、动态分辨率；可对比画面与 GPU 耗时；可回退到现有 SR 路径。

参考：[NVIDIA RR 接入指南](https://github.com/NVIDIA-RTX/Streamline/blob/main/docs/ProgrammingGuideDLSS_RR.md)、[功能差异评估 §5](dlss-mfg-feature-assessment-2026-12-07.zh-CN.md)。

## 本轮兼容进展（仍无开关）

| 项 | 状态 |
|----|------|
| `LARP_RR_PROBE=1` 库存日志 | 已增强：模型目录／`nvngx_dlssd.dll` 路径、缺失引导缓冲名单、调查钩子提示 |
| `tableslots` 材质表候选 | `LARP_RR_PROBE=1` 时对纹理槽≥4 的 bind 表打 `dlssrr` info（最多 32 条） |
| Streamline `plugins_for(..., want_rr)` | 仅测试／库存；默认 FG／SR 插件集**不含** `sl.dlss_d` |
| CreateFeature／Evaluate／F10 | **未做** |

## 当前产品表述

- `packaging/windows/RUNTIME-NOTICE.md`：标明 `nvngx_dlssd.dll` 随包、功能未接线。
- 设置与状态：不提供 RR 开关。
- 开放 PR 中凡触及 dlssd／RR／Wine 优先链接 DLSS-D 的条目，一律标 **延期·RR**；见 [dlss-pr-compat](dlss-pr-compat-2026-12-08.zh-CN.md)。

## 本轮调查结果（2026-12-08）

### 已找到的证据（仍不足以绑定 RR）

| 类别 | 结论 |
|------|------|
| **SR 已有输入** | `dlss::dispatch`／`slsr::evaluate` 仅接 FFX 的 Color、Depth、MV、Output；Exposure／Bias 为可选。与 `slfg::abi` 中 `BUFFER_SCALING_*`、`BUFFER_DEPTH`、`BUFFER_MOTION_VECTORS` 一致，**无** albedo／normal／roughness tag。 |
| **材质纹理表** | `gbuf_material_bind_instances_q`（`apps/larp/src/heap_events.rs` → `tableslots::table`）在 diagnostics 下枚举每 draw 的材质 **texture-index 表**：槽位指向 view heap，纹理槽≥4 时在 `LARP_RR_PROBE=1` 打候选日志。本轮 probe 可附带前 12 个纹理槽的 `entry:slot:fmt#…`（需 **diagnostics** 特性才有格式字）。 |
| **材质常量池** | `heapfeed::Event::Material` 在材质 instance 定稿时上传 **常量池字节**（块大小由 `block_written`／`table_written` 驱动），不是 GUIDE 用的 2D SRV。`LARP_RR_PROBE=1` 时对首次 Material 上传打 **一次性** `dlssrr` 说明日志。 |
| **RT／hit record** | 同源材质表也在光追 hit record 构建时出现（`hit_record_built` → `tableslots::HIT`）。仓库内 **无** 名为 albedo／normal／roughness／hit distance 的稳定字符串或专用绑定 API。 |
| **PIX／Pass 命名** | 标题 PIX 经 `list.rs`／`pix::wire` 转发（测试与线协议中有 `GBuffer`／`GBufferResolve` 等 **命名线索**）；`host.rs` 单测里的 `GBuffer` 仅为 API 测试，**不能**当作已拦截的 GBuffer RT。 |
| **ABI／运行库** | `FEATURE_DLSS_RR`、`BUFFER_ALBEDO|SPECULAR_ALBEDO|NORMALS|ROUGHNESS|NORMAL_ROUGHNESS` 已在 `slfg/abi.rs`；`nvngx_dlssd.dll` 随包；`plugins_for(..., want_rr)` 可加载 `sl.dlss_d.dll`。均无 CreateFeature／Evaluate。 |
| **noisy color** | 未定位独立于最终 upscale 输入的「降噪前噪声颜色」纹理；FFX dispatch 的 color 是 **超分输入**，是否满足 RR 的 noisy-color 语义 **未验证**。 |

### 仍缺失（门槛未过）

1. **可绑定的 guide SRV／UAV**：漫反射／镜面反照率、法线、粗糙度（或 packed normal+roughness）对应的 **具体 GPU 资源**、格式、分辨率（是否等于 render resolution）、坐标空间与时序生命周期。
2. **语义验证**：材质表中的多纹理槽 **不能** 在未对照着色器／抓帧的情况下映射到 RR 通道。
3. **noisy color 来源**：与现有 SR color 是否为同一资源、是否需更早管线阶段采集。
4. **可选通道**：specular MV、hit distance——仓库内无专门采集点。
5. **Evaluate 路径**：NGX feature 12 或 Streamline `FEATURE_DLSS_RR` 的创建／评估与失败回退均未实现。

### 探测工具（本轮加强，仍 probe-only）

- `dlssrr::probe_log`：`RR_REQUIRED_GEOMETRY`／`RR_OPTIONAL_OR_SR` 与当前 `SR_BOUND_BUFFER_TAGS` 对照，并列出 `PROTOTYPE_ACCESS_POINTS`。
- `tableslots`：`LARP_RR_PROBE=1` 时 bind 表日志含 `texture_slots`（diagnostics 下有 DXGI 格式十六进制）。
- `heapfeed::written(Event::Material)`：首次上传触发 `dlssrr::probe_material_upload`。

### 下一步（可执行、仍不加菜单开关）

1. **Diagnostics 实机**：`LARP_RR_PROBE=1` + diagnostics 构建，游玩 1 分钟，从 `play.log` 收集 `dlssrr` 的 bind 表行（material／table／texture_slots），与 **同帧 PIX pass 名**（若启用 PIX）对齐。
2. **对照材质系统**：读 `crates/larp-game/src/hooks.rs` 中 `gbuf_material_*` 注释与游戏侧材质参数布局，将 table 槽索引与 shader 反射（若已有工具）或手动 disasm 对齐。
3. **抓帧／PIX**：在 `GBufferResolve` 或等价 pass 前后 dump 绑定的 RT 格式与尺寸，验证是否像 normal／albedo（门槛文档 §「语义验证」）。
4. **原型设计草稿**（代码默认仍关）：在 `dlss::dispatch` 分叉 vs `slsr::evaluate` 旁路插入 `FEATURE_DLSS_RR` 二选一；列出需从 `tableslots` 或 **新** host 钩子解析的句柄 → `sl::ResourceTag` 映射表。
5. **验收前置**：确认 `noisy color` 与 depth／MV／jitter 约定与 NVIDIA Programming Guide DLSS_RR 一致后再触碰 CreateFeature。

**本轮裁决**：**尚不能接线 RR**。原因：仅有材质表与常量池 **调查入口**，未证实任何 RR guide 纹理的语义与生命周期；SR 路径也不提供材质 guide；Evaluate 未实现。
