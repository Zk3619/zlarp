# VODKA 绘制、Shader 与上传优化的未移植差异

日期：2026-12-12
对照对象：VODKA `8c65543`（v0.5.5）与当前 zlarp 工作树。
范围：只分析绘制命令、Shader 编译/优化和 GPU 上传数据路径，不修改实现，也不包含游戏场景 A/B 结果。

## 结论

目前能从代码结构确认的移植缺口有两项：

1. **绘制侧 per-list `byte_views` 缓存**：VODKA 对重复的堆内 Buffer SRV/UAV descriptor 复用已创建的 host view 和 descriptor slot；zlarp 的对应 `view_entry` 路径没有这层缓存。
2. **上传侧小写入分片、跨分片合并与安全 gap bridging**：VODKA 用 8 个生产者分片收集小写入，再按写入顺序合并成较少的连续上传/拷贝；zlarp 当前只合并源 staging 和目标地址都严格相邻的 copy，不会跨空洞合并。

其余项目不能直接归类为“zlarp 没有”：zlarp 已有 root constants 最小范围更新、绘制状态去重、VB/IB 使用跟踪优化和 CFG/跨块 Shader 优化。VODKA 的具体算法与 zlarp 实现不同，或没有完成逐项语义映射的，本文标成候选差异。对浮点精度、f16、shader 替换或拓扑变化，不建议作为“画质不变”的性能移植直接引入。

## 对照表

| 子系统 | VODKA 优化 | zlarp 现状 | 判定 | 画质/正确性风险 |
|---|---|---|---|---|
| Draw descriptor | `byte_views` 按 `(heap_key, descriptor words, resource kind)` 缓存每 list 创建的 view/slot | 对 table byte entry 仍调用 `view_entry`、`readable` 并生成 view；有其他 root/table memo，但没有该缓存键 | **确认未移植** | 不改 shader 结果；必须保证 descriptor 内容、资源存活和 list 重用期间缓存键不失效 |
| Draw root constants | 只提交首尾变化 word 之间的最小 span | `constant_span` 找首尾变化位置，`Set*Root32BitConstants` 只传该区间 | **已有等价能力** | 低；回归覆盖 root 参数重置和未更新 word 保留 |
| Draw state | 跳过重复 root view/table、topology 等 host state 调用 | zlarp 已有 bind memo、topology cache 等本地状态去重 | **已有覆盖，策略不同** | 低；不能复制 VODKA 的缓存生命周期而破坏 zlarp list 状态 |
| VB/IB 跟踪 | VODKA Wave 8 跳过未上传 VB/IB 的 `used_by` 记录 | zlarp 有 standing-input `used_by` stamp/pass（`LARP_OPT_PREPARE_IO`） | **已有相近优化** | 中；改变记录时机可能影响资源驻留/同步，不需照搬 |
| Shader guarded-select | VODKA 根据 lane guard 追踪 select 使用条件，删除可证明无用的 select，并在 retype 后再次 dominator reuse | zlarp 有 `simplify_cfg`、通用 merge/reuse 和 float-phi retype；未找到 VODKA 同一 guard-demand pass | **候选差异，需逐规则比较** | 中；涉及 SIMD lane 条件。错误会改变像素、分支或资源访问 |
| Shader 简化 CFG | VODKA `fold_simple_diamonds` 合并特定简单控制流菱形 | zlarp `simplify_cfg` 已覆盖死 diamond、跳板和 phi 合并等场景 | **大概率已有部分覆盖；不作为确认缺口** | 中；需比对适用条件和循环/phi 行为 |
| Shader signature 行序 | VODKA 对 packed signature rows 按 semantic-name offset 排序，同时保持 metadata name 顺序；有针对性回归测试 | zlarp 当前未发现同等排序步骤/该回归测试 | **候选移植**：首先确认现有签名编码在实际 packed semantic 上的输出 | 中高；涉及 DXIL signature 与语义映射，虽然不应改数学结果，错序会破坏 shader 输入输出 |
| Shader 浮点/f16 | VODKA 多个提交增加 FAST_FP、native f16、FMax/FMad、舍入及 peephole 规则 | zlarp 已有自有 selective fast-fp、f16 和数值语义保护；未对齐每条规则 | **未确认是否存在性能差距** | 高；NaN、舍入、收缩和插值差异可能造成画面变化 |
| Upload 小写入 | 4 KiB 以下写入进入 shard scratch；8 个 producer shard；flush 时按 sequence 处理，默认最多跨 2 KiB gap、限制 span 和总 gap | zlarp 的 `Feed::push_queued` 只合并 upload arena 与目标地址同时连续的项；`heapfeed.rs` 未发现同类 small-write shard/coalescer | **确认算法差异/未移植** | 不直接改变 shader 算法，但 gap 字节、并发写覆盖顺序和资源 barrier 必须严格正确 |
| Shader 替换/拓扑 | VODKA 还含特定 HLSL replacement、零 GS topology fast path 等 | zlarp 有自己的矩形/拓扑处理与 shader 集合 | **排除出画质保持型通用移植** | 高；可能改变几何、插值、coverage 或特定场景输出 |

## 差异说明

### 1. `byte_views`：低风险、明确收益候选

VODKA 在 `draw.rs` 的 list 状态持有 `byte_views: FastMap<(usize, [u64; 4], u8), u32>`。`view_entry` 先用 heap identity、descriptor words 和资源类型查表，命中时直接返回之前的 slot；未命中才解析 descriptor、持有资源、调用 `readable` 并创建 slot。缓存随 host list reset 清理或复用。VODKA 注释称该缓存可避免每帧约 2,500 次重复 `CreateShaderResourceView` 和 slot 分配；这是 VODKA 自己的观测，不代表 zlarp 的实测收益。

zlarp 对应入口也会为 byte view 调用 `readable`，但没有 `byte_views` map。现有 root table cache 不能自动替代它，因为 cache 的对象、key 和 descriptor 建立位置不同。兼容移植时应保留 zlarp 的 descriptor 生命周期与 held-resource 规则，并确认 reset、heap 重建、null view 和 descriptor 原地更新不会误命中旧值。这个改动本身不改变 shader 输入字节，属于首选的无画质变化候选。

### 2. 小写入 coalescer：VODKA 做 gap bridging，zlarp 只做连续 copy 合并

VODKA `heapfeed.rs` 把不超过 4 KiB 的小写入 snapshot 到 producer shard 的 scratch；默认做 8 路 producer 分片。submit 时跨分片整理写入，并用全局 sequence 保持 overlap 的 last-writer-wins 次序。合并受以下边界控制：默认 `COALESCE_GAP = 2048` 字节、单 span 上限 256 KiB、每次 flush 总 bridged gap 上限 1 MiB；写入范围碰到 `cards_own` 的区域时不能随意跨越。bridge gap 时生成连续快照和 copy，减少 copy 数量与队列等待。

zlarp `heapfeed.rs` 的 `can_coalesce_span` 更保守：仅当同一 upload arena 的 source offset 连续、目标地址也连续时合并，明确不写入中间 gap。它另外有上传区间统计、批次组织和 safecopy 路径，但这些不能证明已具有 VODKA 的跨 producer shard 小写入聚合能力。若引入，应先移植**冲突 epoch 划分、sequence 顺序、所有权区间排除、gap 内容 snapshot**这些正确性条件，再独立调 gap/span 阈值。不能仅把 `2048`、`256 KiB`、`1 MiB` 常量复制过来。

预期收益是减少小 copy 和 copy queue 等待；收益高度依赖游戏场景和写入分布。它不应改变最终 heap 字节，但一个 stale gap snapshot 或重叠写顺序错误可能改变 GPU 读到的数据，因此属于中等正确性风险。

### 3. Shader 优化：优先验证静态等价规则

VODKA 的 Wave 8 guarded-select 优化根据某个 select 的 guard 反向传播 lane demand。只有当值在对应 lane 条件下才被消费时，才删除 select；VODKA 还在 retype/widen 之后再次执行 reuse。zlarp 已有 CFG 简化、跨块 load/reuse、descriptor fixed-load 提升和 float phi retype，但当前代码未发现该 guard-demand 规则。两边有相邻能力，不等于语义覆盖相同。

较稳妥的下一步是从 VODKA 的 `remove_guarded_selects`/`narrow_guarded_selects` 规则做 feature-level 比较：为共享表达式、多重 use、loop phi、wave/quad intrinsic 和 side-effecting load 分别建立最小 IR case；要求优化前后 validator 通过，并比较受影响 shader 的 DXIL。只有输出值和 lane mask 保持一致的规则才可移植。

`program_signature` 的 row 重排属于不同类别：它不是浮点近似，而是让 packed semantic rows 按 validator 需要的语义位置排序。若 zlarp 实际输入存在同一 register 内 packed semantics，缺少这项可能带来编译/绑定错误，而非稳定的画质变化。先加针对性测试并检查生成的 signature/DXIL，再考虑是否移植。

VODKA 的 FAST_FP、f16/native lowering、NaN/Inf、FMax/FMad、rounding、quad derivative 等规则不能按“编译器优化”整体迁入。zlarp 已有自己的一部分规则，剩余部分需要按 IEEE 边界、shader stage 和 GPU 指令精度逐条证明；若缺少画面回归证据，则保持现状。

### 4. 不列为本轮兼容目标的 draw/shader 改动

VODKA 还改了 deferred/async list 调度、barrier、特定 topology 的 zero-GS 路径和多个 HLSL replacements。它们可能带来 CPU/GPU 提速，但会改变 command ordering、资源可见性、几何输出或着色结果；需要各自的兼容性证据，不能从 CPU 命令数下降推断为画质不变。本文只记录为后续差异调查项，不建议并入这轮性能兼容范围。

## 建议移植顺序与验收门槛

1. **先做 `byte_views`**：保持 cache 局限于 list/heap 生命周期，覆盖重复同 descriptor、同 slot 不同 type、descriptor 内容变化、heap reset 和资源持有；重点观察每帧 `CreateShaderResourceView`/view slot 数与 CPU draw-thread 时间。
2. **再做 sharded small-write coalescer**：分阶段实现 snapshot、sequence/冲突 epoch、gap ownership 判断和 copy 合并。单元测试需覆盖跨 shard 同地址重叠、反序提交、被 `cards_own` 穿过、gap 上限/span 上限和 fallback。
3. **独立评估 Shader 规则**：先 guarded-select 与 signature ordering。每条规则使用最小 IR 测试、DXIL validator、受影响 Shader corpus 和差异化 GPU capture；输出差异未解释前不合入。
4. **本次文档没有运行游戏或 A/B**。以后性能收益需要用相同游戏场景和相同设置测量；画质保持则需对照关键渲染输出/像素差异，性能指标本身不能替代画质检查。

## 定位索引

- VODKA draw：`crates/larp-gpu/src/draw.rs`：`byte_views` 字段约 499 行；list reuse/reset 约 1027、2842 行；创建/查询路径约 7189–7217 行。
- zlarp draw：[`draw.rs`](../crates/larp-gpu/src/draw.rs)：root state `set` 约 2533 行，`constant_span` 与 constants 更新约 2575–2643 行，byte view 入口约 7815 行。
- VODKA upload：`crates/larp-gpu/src/heapfeed.rs`：coalescer 配置约 226–245 行；8 shards 约 1018 行；sharded flush/coalesce 约 1170–1189 行。
- zlarp upload：[`heapfeed.rs`](../crates/larp-gpu/src/heapfeed.rs)：严格连续合并 `can_coalesce_span` 约 361–380 行；gap 分布统计约 1804 行以后。
- VODKA shader：`crates/larp-shader/src/emit/bitcode/opt.rs` 的 guarded-select pass；`crates/larp-shader/src/emit/shader.rs` 的 `program_signature` 与 packed signature 回归测试。代表提交：`c89b114`、`6d08b4d`、`9ac7af7`。
- zlarp shader：[`opt.rs`](../crates/larp-shader/src/emit/bitcode/opt.rs) 已有 `simplify_cfg`、跨块复用、loop invariant buffer-load 与 phi retype 测试；这些是相邻功能，不自动等价于 VODKA 的每条 pass。
