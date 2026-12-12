# VODKA ↔ zlarp GPU 热路径兼容迁移矩阵（2026-12-11）

基线：VODKA `8c65543`（v0.5.5）vs zlarp 工作树（`79fab8a` + 未提交本地改动）。  
本文件是**评估**，不是实现清单。像素影响高的路径默认 park/decline；CPU 提交侧优先。

相关： [vodka-performance-integration-assessment.zh-CN.md](vodka-performance-integration-assessment.zh-CN.md)。本轮已实现负载旋钮与部分安全 CPU 项，见 [zlarp-integration.md](zlarp-integration.md)。

## 判定含义

| 判定 | 含义 |
|---|---|
| **already-covered** | zlarp 已有等价或更强实现 |
| **migrate** | 建议按功能适配移植（非整文件） |
| **park** | 有价值，但需先解本地冲突或补 A/B |
| **keep-local** | 保留 zlarp 策略，不采用 vodka 变体 |
| **decline** | 会改画面 / 与本地架构冲突 / 超出本轮 |

## 逐文件矩阵

| 文件 | 大小对照 (vodka / zlarp) | 判定 | 像素风险 | 说明与前置条件 |
|---|---|---|---|---|
| `draw.rs` | 398 KiB / 469 KiB | keep-local + 局部 migrate | 中 | zlarp 更大，已有 bind_memo、exact prior carry、table snapshot。本轮已适配 `lasts_mask`/`dirty_mask`（按 zlarp 的 Counts/Opening/List，非 vodka 的 Buffers/Textures 拆分）。禁止整文件覆盖。后续：standing zero-copy 扩展需对照 `tablefill` 计数 A/B。 |
| `descriptor/host.rs` | 196 / 263 KiB | keep-local | 中 | zlarp 描述符主机侧更厚；vodka byte-view / span 快路径需逐符号 diff，验证 heap 退休与 view 失效后再迁。 |
| `descriptor/stage.rs` | 126 / 126 KiB | already-covered | 低 | 体量接近；差异多为局部。提交锁外清扫保留本地。 |
| `list.rs` | 124 / 134 KiB | park | 低–中 | vodka HostList dirty / 零分配 submit；zlarp 有 sendprep 与本地 list 生命周期。需对照所有权后再迁。 |
| `host.rs` | 785 / 1012 KiB | keep-local | 高 | zlarp 显著更大（窗口、Present、资源桥）。禁止整搬。仅可抽无像素影响的 helper。 |
| `heapfeed.rs` | 173 / 93 KiB | park | 低 | vodka sharded coalescer + gap 合并更大。zlarp 已有 coalesce/safecopy 且工作树在改。固定间隙门槛不可照搬；需 copy 次数与上传字节 A/B。 |
| `mips.rs` | 133 / 129 KiB | park | 低 | O(1) wave-batched send 等可逐函数评估；涉及 residency 时需长跑。 |
| `resource.rs` | 140 / 172 KiB | keep-local | 中 | zlarp 资源退休/fence 更完整；HostHeap `make_from` 类快路径仅在证明等价后 migrate。 |
| `pipeline/make.rs` | 90 / 180 KiB | already-covered + 本轮 migrate | 无 | 本轮已接入 `DONE_WAITERS`、`wait_for_commit_headroom`（含物理 RAM）。zlarp worker/burst/hold 模型保留。 |
| `passes.rs` | 32 / 29 KiB | park | 低–中 | 异步 pass / shadow 同步边界与画面相关；需 Debug Layer + 阴影场景。 |
| `safecopy.rs` | 20 / 18 KiB | park | 无 | vodka AVX2 展开可微基准后迁；不改像素。 |
| `sendprep.rs` | 无 / 21 KiB | keep-local | 无 | **zlarp 独有**。vodka 无此文件；batch stealing 若迁入须接到 sendprep，而非覆盖。 |
| `thin.rs` / `subrender.rs` / `barrier.rs` | 双方路径名不同 | park | 中 | 延迟列表 COM 钉住、subrender 工人数等单独评审；默认不改 async compute 默认值。 |

## VODKA Wave / Phase 功能点

| 功能点 | 判定 | 像素风险 | 备注 |
|---|---|---|---|
| byte view cache | park | 低 | 对照 zlarp descriptor/host；失效路径必须单测 |
| 零分配 submit / batch stealing | park | 无 | 经 `sendprep` / list 适配 |
| MRU / dirty mask（draw） | 本轮局部 migrate | 低 | 已按 zlarp Lasts 模型接入 |
| 最小 `SetRoot32BitConstants` | park | 无 | 与 bind_memo 重叠，先量命中率 |
| AVX2 safecopy | park | 无 | 微基准后迁 |
| alias-direct / async compute 默认开 | keep-local / decline | 中–高 | 默认开 async 可能改同步与阴影；保留本地门控 |
| 编译 commit headroom + DONE_WAITERS | 本轮 migrate | 无 | 已接入 |
| 帧 pacing `SPIN_MARGIN` 1.5 ms | 本轮 migrate | 无 | 已接入 |
| crowd/traffic/draw_scale | 本轮 migrate | 仅负载 | 默认 100%，不改画面 |
| `shaders/replace` / DXIL 语义变更 | decline | 高 | 明确排除 |
| 后处理/RR/热雾等默认画质旋钮 | decline | 高 | 非本轮；画面安全优先 |
| launcher / ultrawide 整树 | decline | — | 产品壳层，另案 |

## 推荐合并顺序（若继续深 GPU）

1. 已完成：负载旋钮 → DONE_WAITERS / commit headroom → SPIN_MARGIN → dirty_mask（zlarp 适配）
2. safecopy AVX2（无像素，微基准）
3. sendprep ↔ vodka batch stealing 对齐（锁等待 / P99）
4. heapfeed 分片（仅在本地 heapfeed 稳定后，带 copy 字节 A/B）
5. descriptor byte-view / MRU（带失效单测）
6. passes / async / alias（需 Debug Layer + 画面对照）— 默认 park

## A/B 门禁（后续）

每个 migrate 项单独 A/B：同机、同驱动、同缓存状态、交替多轮；报告 FPS、帧时间 P50/P99、CPU prep、锁等待、上传字节。无实机时不得宣称城市 FPS 收益。现有入口：`tools/perf-probe/Sample-1k-*`、`LARP_CPU_TIMES=1`。

## 验证边界

本评估基于源码体量与符号对照，**未**在本环境跑实机游戏。单元测试只证明接线与算法局部正确，不能替代画面与稳定性验收。
