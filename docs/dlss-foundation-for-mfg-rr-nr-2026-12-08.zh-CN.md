# 动态 MFG／RR／神经渲染实施前地基（2026-12-08）

本文件规定在开始实现 **动态 MFG、光线重建（RR）、神经渲染（NR）** 之前，SR／FG 路径应已具备的挂钩与诚实度。**动态 MFG 已接线**；**RR／NR 可开工调查与原型**（正式开关仍过门槛）。开工顺序见 [RR／NR 开工清单](rr-nr-kickoff-2026-12-08.zh-CN.md)。

相关：[authenticity](dlss-authenticity-and-defects-2026-12-08.zh-CN.md)、[MFG 评估](dlss-mfg-feature-assessment-2026-12-07.zh-CN.md)、[RR 门槛](dlss-rr-investigation-gate-2026-12-08.zh-CN.md)、[PR 对照](dlss-pr-compat-2026-12-08.zh-CN.md)。

## 1. 已具备（可直接复用）

| 能力 | 落点 |
|------|------|
| SR ⊥ FG 四轴正交 | `LARP_UPSCALER`／`LARP_SR_BACKEND`／`LARP_FRAME_GENERATION`／`LARP_FG_BACKEND` |
| 单一 depth／MV 采集 | `dlssfg::dispatched` → NGX FG 与 `slfg::for_streamline` |
| Present 互斥 | `slfg::live()` 时跳过 `dlssfg::present` |
| Streamline 视口隔离 | SR=`VIEWPORT_SR=1`，FG=`0` |
| HUD-less（NGX + Streamline） | `hudless` + NGX `DLSSG.HUDLess` + SL `BUFFER_HUDLESS_COLOR` |
| Reactive／bias（有则绑） | FFX `0xD8` → NGX `Bias.Current.Color`／SL `BUFFER_BIAS_CURRENT_COLOR_HINT` |
| SL SR 失败 → NGX + 连续失败优先 NGX | `dlss::dispatch`／`slsr::prefer_ngx_this_frame` |
| NGX 失败可选填色 | `LARP_DLSS_FAIL_FILL`（默认 on） |
| Streamline FG stuck rearm | `needs_rearm`（present_error／非零 status／switch 失败） |
| Reflex InputSample + sleep↔buffer | `Kind::InputSample`；`LARP_REFLEX_SLEEP=0` → 默认 `LARP_SL_BUFFERS=3` |
| 插件矩阵雏形 | `slfg::plugins_for(want_fg, want_sr)` |
| 状态模式 | `dlss::status`／`slfg::status`／`slsr::status_note`／`unavailable_reason` |
| MFG Unlocker 启用确认 | F10 新外观／经典菜单：`ask_mfg` 对话框（#2686）；十语言 |
| 动态 MFG（#3241） | `LARP_FRAME_GENERATION=dynamic`／F10「动态」；`DlssgOptions.mode=eDynamic` + `dynamic_target_frame_rate`（`LARP_DYNAMIC_MFG_FPS`，0=刷新率）；读 `is_dynamic_mfg_supported`；不支持则固定倍率回退；非 Streamline 后端状态说明 |
| Streamline 运行库随包 | `packaging/windows/runtime/bin/streamline/`（`sl.*`）；`nvngx_dlssg` 仅 `bin/dlss` |

## 2. 动态 MFG（#3241）接线清单

勿改解耦原则。建议顺序（**已完成**）：

1. ~~读 `DlssgState.is_dynamic_mfg_supported` → 状态「检查中／不支持原因」。~~
2. ~~扩展 `DlssgOptions`：`mode = eDynamic`、`dynamic_target_frame_rate`（0=跟随刷新率）。~~
3. ~~F10／env：固定倍率 vs 动态；与 `LARP_REFLEX_SLEEP`／VSync／游戏限帧的冲突说明写入菜单 about。~~
4. ~~`switch` 内禁止在动态模式下因倍率波动高频重建；倍率变化仍走现有 `needs_rearm`／step-down。~~
5. 验收（硬件）：刷新率切换、窗口化、切场景、与 MFG Unlocker 上限。

## 3. RR 接线清单（开关前必须过门槛）

见 [RR 门槛](dlss-rr-investigation-gate-2026-12-08.zh-CN.md) 与 [开工清单](rr-nr-kickoff-2026-12-08.zh-CN.md)。地基侧已预留：

- 插件槽：`plugins_for(..., want_rr)` → `sl.dlss_d.dll`，**默认不加载**；`nvngx_dlssd` 已随 `bin/dlss`。
- ABI：`FEATURE_DLSS_RR`、albedo／specular／normals／roughness／normal_roughness buffer 常量。
- 模块：`dlssrr`（探测／缺失引导清单／`LARP_RR_PROBE`）；无 Evaluate。
- 输入：当前仅 Color／Depth／MV／Exposure／Bias；albedo／normal／roughness **未绑**。

## 4. 神经渲染（NR）接线清单

- 包内无 `nvngx_dlssnr`；`dlssnr` 模块探测 + `LARP_NR_PROBE`；原型应 opt-in、能力检查失败则旁路。
- 接入点候选：SR evaluate 前或后的独立阶段；勿与 FG present 抢同一 swap-chain 节奏。
- 复用：NGX 动态加载、失败填色模式；feature id **18** 须与活动提供者复核。

## 5. 刻意不做（留给 RR／NR 或产品决策）

| 项 | 原因 |
|----|------|
| UI／UIAlpha 独立平面 tag | 标题无稳定 UI 源；HUD-less 已覆盖主鬼影路径 |
| `LARP_MIP_BIAS` 新 env | 已有游戏侧 texture／manual mip bias；避免双通道 |
| Turing／Ampere 默认 preset E | 产品决策：本地保持默认 M |

## 6. 完成判据（SR／FG 收口）

在开始动态 MFG／RR／NR 编码前：

- [x] 解耦原则文档化且代码一致  
- [x] Streamline HUD-less + bias + rearm + 失败计数  
- [x] NGX 失败诚实状态 + 可选填色  
- [x] Reflex InputSample + sleep／buffer 联动文档化  
- [x] 本地基文档与 PR 对照表更新  
- [x] MFG Unlocker 确认对话框 + 动态 MFG 接线  
- [x] RR／NR 开工脚手架（ABI／plugins_for／dlssrr／dlssnr／探测 env／开工文档）  
