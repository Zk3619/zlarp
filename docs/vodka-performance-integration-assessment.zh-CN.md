# VODKA 性能优化与 zlarp 兼容整合评估

完整 GPU 热路径 migrate/park/keep 矩阵见 **[vodka-gpu-migration-matrix-2026-12-11.zh-CN.md](vodka-gpu-migration-matrix-2026-12-11.zh-CN.md)**（对照 VODKA `8c65543`）。本轮已实现：人群/车流/视距负载旋钮（默认 100%）、`DONE_WAITERS`、`wait_for_commit_headroom`、帧 pacing `SPIN_MARGIN`、适配 zlarp Lasts 的 draw `dirty_mask`。

## 范围与基线

本文记录 VODKA `901ec6c`（v0.5.4）和 zlarp `79fab8a` 的性能实现差异，以及在 zlarp 当前工作树上开展的整合顺序。VODKA 侧重点来自 Wave 1–3、Phase 1–4、Wave 5–8 优化提交；zlarp 的实现状态同时参考本地工作树。两者已在多个相同热点上独立演进，文件差异本身不代表功能缺失或性能优劣。

zlarp 当前工作树中 `sendprep.rs` 是新增文件，`heapfeed.rs`、`draw.rs`、`host.rs`、`descriptor/host.rs`、`descriptor/stage.rs`、`mips.rs` 等包含未提交改动。因此比较及基准必须基于实际构建的两个 zlarp 状态和同一硬件/游戏环境，不得把 `HEAD` 当成当前工作树的完整性能基线。

## 性能差异

### Draw 与 descriptor 热路径

VODKA Wave 1/3/5/6/8 持续减少每个 draw 的重复工作：span/MRU 与使用记录缓存、tagged shape 索引、dirty mask、零分配提交、SoA memo、byte view cache、最小范围 `SetRoot32BitConstants` 以及跳过未上传 VB/IB 的使用追踪。目标是降低 draw-call 密集场景中的 CPU 指令、descriptor 查询和每帧分配。

zlarp 已有 draw/descriptor 快路径和局部 memo，同时正在改动 `draw.rs` 及 descriptor staging。适配重点不是复制同名 cache，而是比较实际命中率、失效成本、锁等待、每帧分配和 CPU cycles。descriptor cache 的正确性依赖 heap 变化、资源退休和 list/frame 生命周期，任何更改都须覆盖失效路径。

### Send preparation、队列和 list 回收

VODKA Wave 2/2B/3/5/6/8 优化 HostList dirty tracking、零分配 submit、批量回收、list fast path、thin chunk 单锁循环、batch stealing 和 quick-weight 发送准备；并提升已提交 thin list 的处理优先级。目标是减少高并发下的锁竞争和提交尾延迟。

zlarp 工作树已有新的 `sendprep.rs`，且 `host.rs`、`draw.rs`、list 相关代码也有本地改动。需要核对双方队列所有权、list 状态转换、优先级公平性与回收时点。只比较平均 FPS 不够，必须观察 sendprep CPU 时间、submit P50/P99、队列等待、list 池扩容/分配及帧时间尾部。

### Heapfeed 与数据搬运

VODKA Wave 2/2B/6 将 heapfeed coalescer 分片，按写入屏障保留区间边界，合并相邻写入及小间隙，并用 AVX2 展开 safecopy。Wave 6 加入 2KB/1MB gap coalescing。其收益来自减少锁、copy 次数和调用开销，代价是可能额外传输未写入字节。

zlarp 有自己的 heapfeed/copy batching，且 `heapfeed.rs` 当前改动显著。对照应记录 coalescer 锁等待、区间数、D3D copy 次数、实际传输字节和 GPU 等待。固定间隙门槛应由 zlarp 的写入分布推导，不能直接照搬 VODKA 常量。

### 资源、MIPS 与系统调用

VODKA Phase 1–3/5–7 优化 driver cache 的虚拟地址扫描、HostHeap 创建、resource hosted 查询、runtime read、MIPS send、纹理提前调度和 O(1) wave-batched 处理，目标是减少系统调用、锁和小块数据搬运。

zlarp 有对应的资源、MIPS 和 DirectStorage 优化，但其 extracted queue、资源退休/fence、overlapped 读取策略与 VODKA 不完全相同。应优先移植可独立证明等价的 CPU 快路径；涉及资源生命周期、队列同步或 DirectStorage 句柄模型的更改，需单独评审并做长时间实机稳定性测试。

### Pipeline 编译与游戏负载

VODKA Phase 1/5/8 根据提交内存和 GPU 厂商调节编译并发/优先级，批量处理 requested PSO，目标是降低启动编译耗时、内存峰值及运行期编译卡顿。zlarp 有 DXC 构建调度与运行期 PSO 策略，应把构建期 DXC、运行期 D3D PSO 和 shader cache 冷/热状态分开测量。

VODKA Phase 4 的 translator 默认值及实时 crowd/traffic/draw-distance 属于负载调节，不等同于底层实现效率。应与相同画质/负载的引擎基准分开报告。

## 整合优先级

1. **Draw/descriptor 热路径**：逐项审计 MRU、memo、dirty mask、byte view cache、最小 root constants 和零分配路径；量化命中率、锁等待、分配量及 CPU cycles。先做不改变资源所有权的局部优化。
2. **Sendprep/list 批处理**：在 draw/descriptor 评估之后，确认现有本地实现与 VODKA 的 batch stealing、quick-weight 和优先级行为差异，再逐个小改动验证。
3. **Heapfeed coalescing**：验证分片与间隙阈值，结合 copy 次数和上传字节评估。
4. **MIPS/resource fast paths**：按独立函数拆分，禁止将资源退休、queue fence 或 DirectStorage 句柄模型整组替换。
5. **Pipeline 并发与优先级**：分别评估冷启动编译和运行时 PSO miss。
6. **负载默认值**：最后评估画质、人口和场景复杂度对结果的影响。

## A/B 验收协议

每个兼容整合改动完成后，立即运行对应 A/B，再决定保留或调整该改动；不得把多个尚未验证的优化累计后再测。A 与 B 除被测改动外须使用相同源码基线、构建配置、游戏版本、路线、硬件、GPU 驱动、分辨率、画质、帧率上限、后台程序和 shader cache 状态。交替运行 A/B，重复多轮，分别报告中位数与 P95/P99；冷 cache 与热 cache、普通渲染与 FG/DLSS 场景分组。

通用结果包含平均 FPS、帧时间 P50/P95/P99、CPU submit/prep 时间、GPU 时间、copy/dispatch 数、上传字节、锁等待、分配数、峰值 RAM/Commit/VRAM。局部基准可先验证算法等价与 CPU 微开销，但不能替代游戏实机 A/B。性能变化若落在测量噪声内、影响正确性或恶化尾延迟，不判定为成功。

仓库现有 `tools/perf-probe/Sample-1k-*` 脚本提供帧率、pacing、sendprep、Present、线程优先级等成对采样入口；`LARP_CPU_TIMES=1` 可采集 CPU phase，`tools/measure/analyze.py` 可做日志归因。使用前需确认脚本对应的二进制构建和场景设置。单元/微基准用于快速筛查；完成实机 A/B 后再将结果记录到本文件或配套报告。

## 验证边界

本评估是源码与提交层面的实现比较，不声称 VODKA 优化在 zlarp 上已复现，也不声称收益已由同机 A/B 证明。A/B 结论须附二进制/提交身份、环境信息、原始日志及分析结果。硬件实测无法在当前环境执行时，应明确标注阻塞点，不以单元测试或代码推断替代。
