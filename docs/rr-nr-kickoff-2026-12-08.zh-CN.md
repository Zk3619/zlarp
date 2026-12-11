# RR／NR 开工清单（2026-12-08）

**结论：内置 NR（#3157）已接线（默认关）；RR 已按 NGX 路径接线（非默认，F10／`LARP_UPSCALER=dlss-rr`）。**  
门槛记录见 [RR 门槛](dlss-rr-investigation-gate-2026-12-08.zh-CN.md)。

## 1. 已就绪

| 项 | 落点 |
|----|------|
| Streamline SR／FG／动态 MFG | `slsr`／`slfg`／`LARP_FRAME_GENERATION=dynamic` |
| Streamline 运行库随包 | `packaging/windows/runtime/bin/streamline/`（无默认加载 `sl.dlss_d`；RR 走 NGX） |
| `nvngx_dlssd.dll` 随包 | `bin/dlss/`；选 `dlss-rr` 时由 NGX 特征 13 使用 |
| **RR（NGX）** | `gbuffer`／`rrdecode`／`dlss` Create·Evaluate；F10 `dlss-rr`；无 guides／相机当帧回退 SR |
| **内置 NR（#3157）** | [`dlssnr`](../crates/larp-gpu/src/dlssnr.rs)：`LARP_DLSS_NR`／`LARP_DLSS_NR_PATH`、F10「DLSS 5」、F11、`dlss5.ini`；见 [dlss5.md](dlss5.md) |
| **NR HDR10 bridge（#3190）** | `LARP_DLSS_NR_HDR`／`hdr_bridge`（默认关）；`dlssnr/bridge.rs` + PASS 2／3 |
| RR 探测 | `dlssrr`、`LARP_RR_PROBE`（库存；不单独启用 RR） |

## 2. RR 使用

1. 确认模型目录有 `nvngx_dlssd.dll`（启动器通常设 `LARP_DLSS_PATH=bin\dlss`）。  
2. F10 → Upscaler → `dlss-rr`，或 `LARP_UPSCALER=dlss-rr`／`4`；可选 F10 **DLSS 光线重建预设**／`LARP_DLSS_RR_PRESET=default|d|e|f`（下次启动生效）。
3. 延迟场景应出现 G-buffer 找到的日志；无 guides／相机时状态行说明 SR 顶替。  
4. 可随时切回 `dlss`。Streamline `sl.dlss_d` 不是默认路径。

## 3. NR 使用

1. 自备 `nvngx_dlssnr.dll`（包内不随带）；可放模型目录或设 `LARP_DLSS_NR_PATH`。  
2. `LARP_DLSS_NR=1` 或 F10 → DLSS 5 打开；F11 热切换；Ctrl+F11 分屏对比。  
3. 失败旁路／熔断后可关再开重试。  
4. **HDR10：** `LARP_DLSS_NR_HDR=1` 或 `dlss5.ini` `hdr_bridge = on`（可选 `hdr_bridge_curve = maxrgb`）。  
5. **Apex ANR FG（#3384）：** F10／`LARP_FRAME_GENERATOR=anr`；自备 `anr\dlssg\anr_fg.dll`。XeSS／MAKO 仍延期。

## 4. 环境变量

| 变量 | 作用 |
|------|------|
| `LARP_UPSCALER=dlss-rr` | 启用 RR（非默认） |
| `LARP_DLSS_RR_PRESET` | RR 模型提示 |
| `LARP_RR_PROBE=1` | RR 库存日志；不单独启用 RR |
| `LARP_DLSS_NR` | 启用内置 NR |
| `LARP_DLSS_NR_PATH` | 显式 NR DLL／目录 |
| `LARP_DLSS_NR_HDR` | NR HDR10 bridge（叠在 NR 上，默认关） |
| `LARP_DLSS_NR_HDR_CURVE` | `channel`／`maxrgb` |

## 5. 明确不做

- 默认加载 `sl.dlss_d` 作为 RR 路径  
- 把 `dlss-rr` 设成未选择时的自动默认  
- 在无引导缓冲时仍宣称当帧在跑 RR（应回退 SR）  
