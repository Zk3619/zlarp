# 着色器层：帧率、卡顿与资源

- 日期：2026-12-08。
- 范围：`crates/larp-shader` 把 Xbox Series 的 GFX10 机器码译成主机 DXIL（SM 6.6）的路径，以及这份 DXIL 在 GPU 上每次绘制／派发都要付的代价。
- 和上一份的关系：[performance-hotspot-mining-2026-12-08.zh-CN.md](performance-hotspot-mining-2026-12-08.zh-CN.md) 写的是命令录制、上传、显存预算和 PSO 等待。那些是「调用着色器之前」的账。本文是着色器自己的账。
- 约束：不改代码。毫秒数只有源码注释里写明的历史运行；没有的地方只写结构，不估时间。

翻译发生在管线第一次创建时，结果进着色器缓存。稳态帧率不再跑 `translate`。平均帧率看译出来的 DXIL 在卡上做了多少额外访存和屏障；尖峰看这次翻译加上随后的驱动编译；资源看译码要的目录、描述符表，以及容器永不释放。

## 读完可以记住的三件事

1. **NVIDIA 上的计算着色器经常把主机的 64 路 wave 拆成两个 32 路 wave。** 跨半 wave 的读，以及主机编译器省略了的 LDS 屏障，都要靠翻译器补上组屏障。一次交换是两次组屏障。标量算出来的 `v_readfirstlane` 被改成每条 lane 自己重算，就是为了躲这两到四次屏障。
2. **按 40 位地址访存的着色器，每次访问先查一张页目录，再读主机副本。** 没有被替换成硬件光追的结构遍历，每个 BVH 节点都要做这件事；128 字节点做两次。`sites` 表里只有 7 个程序改成了 `TraceRayInline`，其余遍历仍是软实现。
3. **驱动编译 DXIL 仍是多秒卡顿的来源，翻译器自己是这段等待里的 CPU 部分。** 图形管线驱动侧最长约 2.1 秒、计算管线最长约 14 秒，数字在管线模块的注释里，不是着色器基准。翻译器把每条机器指令展开成 DXIL，默认再跑一轮精确清理；`LARP_SHADER_OPT=0` 会把更大的模块交给驱动。

---

## 1. 翻译在什么时候花钱

`emit::translate` 的顺序（[`emit/mod.rs`](../crates/larp-shader/src/emit/mod.rs) 约 331–345、502–509 行）：

1. 解析 DXBC，取出 zlib 压缩的 GFX10。
2. `spill::build`：建 IR。计算着色器若把根参数放在内存表里（光追结构构建器全部 118 次这类加载都落在声明过的参数上），把 `s_load` 改写成寄存器参数，后面就不再为这张表做一次内存加载。
3. 若程序在 `sites` 表里且检查通过，用合成指令换成主机光追查询；换完译不出来就退回原来的软遍历。
4. 结构化控制流、追踪每个描述符的来源、按指令 lowering、写成 DXIL。
5. 失败时还会再试：像素着色器的 whole-quad 退回「kill 即离开」；只被当成数据量过的描述符再按 2D 图像试一次。

这些都在创建 PSO 的线程上，和驱动的 `Create*PipelineState` 串在一起。缓存命中之后不再翻译。所以着色器层对平均帧率的贡献是第 2 节的 GPU 代码，对卡顿的贡献是第 4 节的首次编译。

结构化（[`structure.rs`](../crates/larp-shader/src/structure.rs) 开头）把 EXEC 变成每条 lane 自己的布尔。证明不了「到达这条指令时 EXEC 全开」的向量指令，外面套一层 per-lane 的 `if`。主机编译器看到的是更多分支，不是主机那条紧凑的标量 ALU。这是稳态 GPU 成本的来源之一，也是驱动编译更慢的来源之一。

默认的 bitcode 清理（[`emit/bitcode/opt.rs`](../crates/larp-shader/src/emit/bitcode/opt.rs)）在交给驱动之前删掉死代码、折叠整数恒等、合并重复的描述符句柄和重复的只读加载。`LARP_SHADER_OPT` 未设置时全部打开，并且是着色器缓存的键。`0` 表示原样交出 lowering 的结果。这些 pass 是精确的，注释写明开关是为了区分翻译器故障和清理故障，以及衡量清理值多少。源码没有给出清理前后的帧时间。

---

## 2. 平均帧率：译出来的代码多做的 GPU 工作

历史阶段采样里，计算命令大约 10 ms／帧、绘制大约 10 ms／帧，分散在数百个程序上。单个最慢程序大约 0.4～1.1 ms，解释不了整段。下面是翻译器加进去、主机 ISA 本身没有的部分。它们落在这 10 ms 里面，源码没有把它们拆成单独的毫秒。

### 2.1 64 路 wave 拆成两个 32 路 wave

主机 wave 最多 32 路时（注释点名 NVIDIA 拒绝 `WaveSize(64)`），计算着色器按下面的顺序选（[`lower.rs`](../crates/larp-shader/src/emit/lower.rs) 约 2771–2894 行）：

- 跨 lane 操作只留在 32 路的半 wave 里（DPP 行、`ds_swizzle`、`v_permlane16`、半 wave 内的 `ds_bpermute`），并且 LDS 不被整个 64 路 wave 共享：直接用 32 路 wave。线程编号让每个 host wave 对应主机 wave 的一半。这条路径不加组屏障。
- 要跨半 wave（`v_mbcnt`、`v_readlane`、`v_writelane`、`ds_permute`、把 lane mask 当数字），或者一组超过 32 线程且 LDS 在主机 wave 内共享、主机编译器又没插屏障：拆成两个 host wave。
- 拆开之后，每次 LDS 访问前加组屏障，除非能证明两边会在基本块边界相遇，并且屏障不会因为「有的 lane 已经离开循环」而卡住。注释写 `CS_SortRayTiles`（`a1bf269d5b19f025`）在 RTX 5090 上，四个按线程自己的份数绕圈的循环如果屏障放进循环里，tile 会从列表里丢掉。修法是循环前和循环后相遇，循环内部能保住顺序才不再加。
- 需要交换的值走程序 LDS 末尾多出来的 dword：每个主机 wave 两个，`lds_dwords += 2 * ceil(group / 64)`。按 hash 批量 lane 读时，再按块内 `v_readlane` 的最多条数加。两次组屏障换一个值（[`with_console_branches`](../crates/larp-shader/src/emit/lower.rs) 约 2314–2317 行）。

标量推出来的 `v_readfirstlane` 不走交换。注释写两个 host wave 不必为这种读互相交换（两到四次组屏障）：每条 lane 用标量自己算一遍，不管 EXEC（[`scalar_made`](../crates/larp-shader/src/emit/lower.rs) 约 1334–1339 行）。`LARP_SHADER_OPT` 的 bit 32 还会跳过「哪一半有人在 EXEC」的那一轮，条件是每条 lane 都有这个值。

`by_hash` 只对点名的程序改策略，其余程序保持通用拆分：

- `ALIKE`：找出整个主机 wave 上相同的值，以及 wave 一起走的分支，减少不必要的交换。
- `OWN_BARRIERS`：每个 host wave 只保留主机自己的屏障，不再为 LDS 补屏障。注释写这只在该程序的 LDS 用法允许时打开。
- `WHOLE` 里的阴影 tile 程序：拆错了会在 RTX 5070 Ti 上让局部光阴影变成 16×16 的阶梯块（issue #391），或者让 tile 的上下半各自算包围盒。那是正确性，但选对形式意味着这些高频阴影计算必须做完整 64 路归约（min／max、popcount、first-lane 原子加）。归约本身是标题的工作；拆 wave 时的屏障是翻译器加的。

像素着色器不走这套拆分。它们的跨 lane 是 quad 内的导数和 helper lane。

### 2.2 40 位地址：每次访问一次目录查找

主机代码用原始 40 位地址读写（光追结构构建器，以及遍历这些结构的程序）。主机 GPU 读的是副本，不是标题内存。每次这种访问（[`Lower::memory`](../crates/larp-shader/src/emit/lower.rs) 约 4366–4436 行）：

- 用地址高位算出 64 KiB 页号；
- 从根 SRV `t254` 读目录项（副本编号 + 页内字节偏移），目录有 `2^21` 项、每项两个 dword，覆盖 128 GiB 以下的标题地址，大约 16 MiB；
- 副本编号为 0 时走空视图（读 0、写丢掉），并且只有真正执行的 lane 才把页号写进故障 UAV。注释写明：若每次访问都写 sink，结构遍历的每个节点都会在总线上多一次写；
- 再用 `createHandleFromHeap` 拿到该副本的 raw view，然后做真正的加载。

未命中的页要等主机下一帧把副本补上。第一次扫到新几何时，着色器读到的是 0，同时 CPU 侧要建副本并刷新。这既是 GPU 上的额外加载，也是上一份文档里「按地址走结构的着色器」那 71 ms／12 ms 页目录的着色器半边：目录在系统内存时，这里的 `rawBufferLoad` 就是那次 PCIe 往返。

### 2.3 软光追节点测试，以及少数程序换成硬件查询

主机没有「一条射线对标题自己格式的一个节点」的指令。通用 lowering（[`intersect.rs`](../crates/larp-shader/src/emit/intersect.rs)）把 `image_bvh_intersect_ray` 展开成 DXIL 浮点运算，不带 fast-math，主机不能重排或合并。节点在标题内存里：每个节点一次目录查找，128 字的盒节点两次。盒节点读 28 或 16 个 dword，三角形读 10 个，然后做 slab 测试或 watertight 三角形测试。一条射线一层遍历是「节点数 ×（目录加载 + 节点加载 + ALU）」。

[`sites`](../crates/larp-shader/src/emit/sites.rs) 只替换表里的程序。表在 [`sites/table.rs`](../crates/larp-shader/src/emit/sites/table.rs)，有 7 个条目（辐照度缓存阴影、以及其他点名的 trace）。替换后是 `AllocateRayQuery` / `TraceRayInline` / `Proceed`，并带上 `RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES`，让驱动走只有三角形的硬件路径（[`rayquery.rs`](../crates/larp-shader/src/emit/rayquery.rs) 约 35–38 行）。检查不通过就保持软遍历。带候选体的查询是每条 lane 一个 `Proceed` 循环，循环体仍是标题自己的代码。

因此：表内程序的光追成本变成硬件 RT 核加上候选体；表外程序，包括材质解析里内联的遍历，仍是 2.2 加 2.3 的软走。上一份文档里「每帧约 3000 次计算派发、800～900 个程序」里，软遍历的那几个会比硬件查询重一个数量级，但源码没有给出现在的毫秒。

### 2.4 描述符：多一次表加载，动态索引再标成 nonuniform

主机描述符 32 字，从堆地址用 `s_load` 取出。译码后（[`emit/mod.rs`](../crates/larp-shader/src/emit/mod.rs) 开头）：

- 根常量或表的 dword 在 `b0`。表的 dword 是 `t252` 那张槽位列表里的字节偏移。着色器再读这张列表，得到堆槽，然后 `createHandleFromHeap`。
- 每个可能不对齐的 raw view 还要加 `t253` 里的 0／4／8／12 字节偏移（D3D12 要求 raw view 16 字节对齐，主机描述符可以落在任意 dword）。这个偏移加在每一次字节地址上。
- 常量视图可以不单独建描述符：dword 的高位表示「在图形堆的 raw view 里按 16 字节偏移去读」。标量 `s_buffer_load` 变成对那块内存的 raw load。这是上一份文档里「常量走总线」在着色器里的那一端。
- 顶点属性的 `tbuffer_load_format_*` 不交给纹理单元做格式转换。格式在指令里，翻译器读原始字节再自己转成 unorm／snorm／10_10_10_2 等。

动态索引（SM 6.6，着色器自己算堆槽）标成 `NonUniformResourceIndex`（[`shader.rs`](../crates/larp-shader/src/emit/shader.rs) `heap_handle`，约 692–699 行）。这种着色器还要求整张堆的缓冲视图在派发前准备好，对应上一份文档里大约 30 ms 的 `heap_buffers` pass，以及那张 `2^21` dword（8 MiB）的 stride 表 `t255`。

主机编译器用 waterfall 处理「每条 lane 一个描述符」：读 first lane，和每条 lane 比较，匹配的一起访问。翻译器认出这种循环后，让每条 lane 直接加载自己的项，并仍把句柄标成 nonuniform（[`resource.rs`](../crates/larp-shader/src/resource.rs) `Waterfall`，约 178–185 行；[`lower.rs`](../crates/larp-shader/src/emit/lower.rs) 约 9182–9187 行）。注释说比较在每条 lane 上都成立，所以主机上的循环一遍就结束。DXIL 里的 nonuniform 标记还在。驱动会不会因此再插一轮 waterfall，源码没有写。

### 2.5 其他每次绘制都会碰到的展开

- **像素 quad。** helper lane 算进活的。导数和 quad 读要读到被 kill 的 lane 在 whole-quad 模式下仍算出的值。译不出来时退回「kill 即离开」，导数会错，但少跑那些 lane。四边形遮罩变体是第二次翻译：入口按 `USER_QUAD_MASK` kill，深度改到着色器之后。变体没编好时先画 base，多覆盖本应被遮罩丢掉的像素（管线模块的注释）。这是额外 PSO，也是变体就绪前的额外像素。
- **矩形列表。** 拓扑 19 在主机上没有。翻译器在 VS 和 PS 之间插入一个不绑资源的几何着色器，绘制改成三角形列表（[`emit/mod.rs`](../crates/larp-shader/src/emit/mod.rs) 约 92–97 行）。多一个着色器阶段。
- **循环上限。** 默认 `2^20` 次，每条 lane、每次进入循环（[`lower.rs`](../crates/larp-shader/src/emit/lower.rs) `LOOP_LIMIT`）。注释写全屏 pass 若每条 lane 都打满，4K 大约是 10^13 次迭代，帧会跑好几秒。这是防止死循环的保险丝，不是性能优化。diagnostics 的 `LARP_SHADER_LOOP_LIMIT` 可以把它降下来，用来判断慢帧是不是这种循环；改它会换着色器缓存键。
- **网格着色器。** 线程组大小保持主机的。主机只在 x 上编号，超过 65535 组时绘制路径拆成多次 `DispatchMesh`，根常量里带组号基址。拆开是 CPU 录制侧的多次派发，着色器本身要加这个基址。

---

## 3. 资源

这些缓冲是翻译约定的，主机在运行时分配。它们不随着色器个数线性涨，但每个用到该功能的绘制都要绑着。

| 对象 | 大小 | 谁读 |
| --- | --- | --- |
| 页目录 `t254` | `2^21` 项 × 8 字节 ≈ 16 MiB | 每次 40 位地址访问，包括软 BVH 的每个节点 |
| 故障 UAV | 4096 dword | 缺副本的页；只有执行中的 lane 写 |
| stride 表 `t255` | `2^21` dword = 8 MiB | 按计算出的索引取缓冲视图的着色器 |
| shift 表 `t253` | 同样 8 MiB | 每个可能不对齐的 raw view |
| 槽位列表 `t252` | 随该阶段的描述符表 | 每次从表取视图 |
| 交换用 LDS | 每主机 wave 2 个 dword，再加大块 lane 读 | 拆开的 wave64 计算着色器 |
| 译好的 DXIL | 无上限 | [`pipeline.rs`](../crates/larp-gpu/src/pipeline.rs) 注释：「None of them is ever let go」。PSO 释放后容器和译文还在 |

光追位置池和主机加速结构在 `larp-gpu` 的 `rt`，不在翻译器里。翻译器只决定走软节点测试还是硬件查询。软路径不额外占那 512 MiB 池，但每次遍历更吃 GPU 时间和目录带宽。

AMD `amdxc64` 在「尺寸查询和加载共用一个 uniform 堆句柄」时会空指针崩溃。尺寸查询因此单独拿一个 nonuniform 句柄（[`lower.rs`](../crates/larp-shader/src/emit/lower.rs) 约 9146–9163 行）。这是为了能编过，可能让尺寸查询走更慢的 nonuniform 路径。注释没有毫秒数。

---

## 4. 卡顿：第一次编译，不是稳态派发

着色器层的卡顿是「这帧第一次用到这条管线」。顺序是：上面的 `translate`，然后驱动把 DXIL 编成 GPU ISA。管线模块注释里的量级（图形驱动侧最长约 2.1 秒、90% 在 0.45 秒内；计算最长约 14 秒、90% 在 2.6 秒内）是驱动创建，不是 `translate` 单独的计时。翻译器展开得越宽（per-lane 守卫、目录查找、软 BVH、屏障），驱动要编的模块越大。默认的 bitcode 清理是在缩小这个模块。

已知会让编译或首次绘制变长的点：

- 像素着色器的遮罩变体是第二次翻译、第二次驱动编译。默认不等它，先画 base。
- 矩形列表多一个几何着色器，多一次创建。
- `LARP_SHADER_OPT`、`LARP_SHADER_LOOP_LIMIT`、diagnostics 对带候选体的光追站点的计数，都会换缓存键，热缓存失效后整批重译。
- 替换着色器（`shaders/replace` 的 DXIL）跳过 GFX10 翻译，仍然要驱动编译。注释写 NVIDIA Blackwell 616–620 驱动上，`191ecaed66eea3b1` 用 `-Od` 变体是为了避开编译器 OOM。那是编译期内存，不是帧时间。

稳态下同一条着色器不再翻译。平均 40 FPS 不是「每帧在译着色器」。

---

## 5. 已经避开、不要再当成现状

- 标量 `v_readfirstlane` 在能证明来自标量时，不再为两个 host wave 做两到四次组屏障。
- 缺页故障不再对每次节点访问写总线；只有真正缺副本的 lane 写。
- 光追构建器的溢出用户数据表改回根参数，不再每次派发 `s_load` 那张表。
- 控制流能证明 EXEC 全开的指令不再套 per-lane `if`。
- 半 wave 内就能做完的跨 lane 操作保持 32 路 wave，不加屏障。
- 主机的 `s_waitcnt` 在 IR 里丢掉，等待交给 DXIL 的内存序和驱动。这不是少做了同步，是不再把主机的等待计数原样搬过去。
- 上一份文档里否决的「原始标量加载向量化」是在试着把 2.4 的 raw load 合并。独立着色器基准更慢，没有留在翻译器里。源码现在的标量缓冲加载仍是按 dword 计数展开（1／2／4／8／16）。

---

## 6. 和上一份文档怎么对上

| 上一份里的现象 | 着色器层的对应物 |
| --- | --- |
| 计算命令约 10 ms／帧，没有单个程序解释全部 | 拆 wave 的组屏障、目录查找、软 BVH、nonuniform 描述符，分散在几百个程序里 |
| 页目录 71 ms（系统内存）或 12 ms（卡上） | 每次 40 位访问和每个 BVH 节点的 `rawBufferLoad` |
| `heap_buffers` 约 30 ms 的 CPU | 动态索引着色器声明了 `t255`，主机必须让整张堆的缓冲视图就绪 |
| 常量走 PCIe | `CONSTANTS_IN_HEAP` 的标量加载变成对图形堆 raw view 的字节读取 |
| 首次 PSO 数秒 | 驱动编译这份 DXIL；翻译器的展开决定模块有多大 |
| 着色器容器永不释放 | 译文 DXIL 和主机容器留在 `SHADERS` 表里 |

下一轮若要确认着色器层是不是那 10 ms 计算时间的主要部分，需要的是同场景的 GPU 区间，按程序哈希看：拆 wave 的计算着色器（阴影 tile、`CS_SortRayTiles`）、仍走软节点测试的 trace、以及动态索引的材质解析。源码能指出这三类，给不出它们在当前路线上各占多少毫秒。按「能不能推动原生 4K 60」把这些方向排过序的文档是 [performance-native-4k60-directions-2026-12-08.zh-CN.md](performance-native-4k60-directions-2026-12-08.zh-CN.md)。
