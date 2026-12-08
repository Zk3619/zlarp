# RR／NR 开工清单（2026-12-08）

**结论：内置 NR（#3157）已接线（默认关）；RR 仍为调查门槛。**  
正式 RR 菜单开关仍须过 [RR 门槛](dlss-rr-investigation-gate-2026-12-08.zh-CN.md)。

## 1. 已就绪

| 项 | 落点 |
|----|------|
| Streamline SR／FG／动态 MFG | `slsr`／`slfg`／`LARP_FRAME_GENERATION=dynamic` |
| Streamline 运行库随包 | `packaging/windows/runtime/bin/streamline/`（无 `sl.dlss_d`，RR 时再加） |
| `nvngx_dlssd.dll` 随包 | `bin/dlss/`；**未接线** |
| **内置 NR（#3157）** | [`dlssnr`](../crates/larp-gpu/src/dlssnr.rs)：`LARP_DLSS_NR`／`LARP_DLSS_NR_PATH`、F10「DLSS 5」、F11、`dlss5.ini`；见 [dlss5.md](dlss5.md) |
| **NR HDR10 bridge（#3190）** | `LARP_DLSS_NR_HDR`／`hdr_bridge`（默认关）；`dlssnr/bridge.rs` + PASS 2／3 |
| RR ABI／探测 | `FEATURE_DLSS_RR`、`dlssrr`、`LARP_RR_PROBE`（路径／引导缓冲名单已增强；仍无 Evaluate） |

## 2. RR 建议开工顺序（仍无菜单开关）

1. `LARP_RR_PROBE=1` + diagnostics／PIX／材质表调查引导缓冲。  
2. 语义验证后接线原型（失败旁路）；再开 F10。

## 3. NR 使用

1. 自备 `nvngx_dlssnr.dll`（包内不随带）；可放模型目录或设 `LARP_DLSS_NR_PATH`。  
2. `LARP_DLSS_NR=1` 或 F10 → DLSS 5 打开；F11 热切换；Ctrl+F11 分屏对比。  
3. 失败旁路／熔断后可关再开重试。  
4. **HDR10：** `LARP_DLSS_NR_HDR=1` 或 `dlss5.ini` `hdr_bridge = on`（可选 `hdr_bridge_curve = maxrgb`）。  
5. **Apex ANR FG（#3384）：** F10／`LARP_FRAME_GENERATOR=anr`；自备 `anr\dlssg\anr_fg.dll`。XeSS／MAKO 仍延期。

## 4. 环境变量

| 变量 | 作用 |
|------|------|
| `LARP_RR_PROBE=1` | RR 库存日志；不启用 RR |
| `LARP_DLSS_NR` | 启用内置 NR |
| `LARP_DLSS_NR_PATH` | 显式 NR DLL／目录 |
| `LARP_DLSS_NR_HDR` | NR HDR10 bridge（叠在 NR 上，默认关） |
| `LARP_DLSS_NR_HDR_CURVE` | `channel`／`maxrgb` |

## 5. 明确不做（直到门槛过）

- F10「光线重建」开关  
- 默认加载 `sl.dlss_d`  
- 在无引导缓冲时宣称 RR 可用  
