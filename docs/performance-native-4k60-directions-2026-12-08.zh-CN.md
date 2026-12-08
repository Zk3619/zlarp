# 原生 4K 60：优化方向

- 日期：2026-12-08。
- 范围：在不减少像素、不减少光照的前提下，当前源码里仍可能缩短原生 4K 帧时间的路径。目标帧时间是 16.7 ms（60 FPS）。
- 约束：本文只记录方向，不改代码。不把超分、插帧、降低内部分辨率、跳过绘制或放宽资源同步当作达到这个目标的手段。源码注释已经把后三类排除在保画质的手段之外（见 [performance-hotspot-mining-2026-12-08.zh-CN.md](performance-hotspot-mining-2026-12-08.zh-CN.md) 第 5 节）。
- 和已有文档的关系：命令录制、上传、显存和卡顿见 hotspot 文档；GFX10 → DXIL 在 GPU 上多出来的屏障、目录查找和软光追见 [performance-shader-layer-2026-12-08.zh-CN.md](performance-shader-layer-2026-12-08.zh-CN.md)。本文把这两份里和原生 4K 帧时间有关的结构收成可执行的方向，并按「能不能推动这台机器上的上限」分开。
- 毫秒和字节的读法与 hotspot 文档相同：结构是 release 路径上每次都会做的工作；注释中的历史运行只说明量级，不能和另一条路线的 FPS 相减。源码没有把下面任何一条单独标成所缺的那 10～16 ms。

## 读完可以记住的两件事

1. **能推动上限的是卡上少做的工作。** 2026-12-08 在 RTX 5080 上、原生 3840×2160、关闭重建的 45 秒窗口：GPU 3D 引擎 98～99% 忙，帧时间中位数 26.6 ms，大约 38 FPS，大约 4.8 个 CPU 核。复杂场景大约 30 FPS 时，每帧约 33 ms。轻场景要拿掉约 10 ms，复杂场景要拿掉约 16 ms，像素数量和光照都不变。CPU 锁消掉之后，这台机器的帧时间上限仍由 GPU 工作决定。
2. **屏幕上最显眼的几条光追已经换成硬件查询。** `sites` 表有 7 个程序。剩下的软遍历、wave 拆开后的组屏障、每次 40 位访问的页目录、随像素放大的 per-lane 分支和 nonuniform 描述符，才是翻译层还留在满分辨率帧里的部分。它们落在历史阶段采样的「绘制约 10.1 ms + 计算约 10.6 ms」里面，源码没有拆开。

对照机是 Ryzen 7 9800X3D、32 GB DDR5-6200、RTX 5080 16 GB。那次窗口的工作集约 9.5 GiB，私有提交约 22 GiB，NVIDIA 整卡显存约 11.5 GiB。60 FPS 只是同一帧提前做完，这些副本不会因此变小。

---

## 1. 能推动帧时间上限的方向

每一节先写仍在 release 路径上的结构，再写改动落在哪，最后写画面风险和改之前要看的计数。

### 1.1 表外的软光追

硬件查询只替换 [`sites/table.rs`](../crates/larp-shader/src/emit/sites/table.rs) 里的 7 个程序：

| 程序 | 哈希 |
| --- | --- |
| IrradianceCache_ShadowTrace_WithFar | `f607780aa8e502d0` |
| CS_RaytraceShadows_Mixed | `0873f80dd84a3c5c` |
| LaserLightShadowRaytracing | `32ed072b9f845048` |
| CS_GatherAlphaVBuffer_WithFar | `36f04a4ed0ad1d9b` |
| CS_Primary_GatherVBuffer_WithFar | `3592426e3e9142d8` |
| 按 `3592426e3e9142d8` 的方式建成的另一份探针收集 | `b58eb3ca6ee46427` |
| CS_ScreenProbes_TraceRays_RayBinning_BVH_Mixed_ShaderBinning_WithFar | `f22a76fcb967ee59` |

未列入的程序，或列入但 [`plan`](../crates/larp-shader/src/emit/sites.rs) 检查不通过的程序，整段保留软走。检查失败时日志是 `translated with its walks`（[`sites.rs`](../crates/larp-shader/src/emit/sites.rs) 约 3062–3075 行；[`emit/mod.rs`](../crates/larp-shader/src/emit/mod.rs) 约 338–341 行）。

软走把 `image_bvh_intersect_ray` / `image_bvh64_intersect_ray` 展开成 DXIL 浮点，不带 fast-math，主机不能重排或合并（[`intersect.rs`](../crates/larp-shader/src/emit/intersect.rs) 开头）。节点在标题内存里：每个节点一次页目录查找，128 字盒节点两次；盒节点读 28 或 16 个 dword，三角形读 10 个。

方向：在一次原生 4K、关闭重建的捕获里，把仍打印 `translated with its walks` 的哈希按 GPU 时间排序。只给通过 `plan` 全部检查的程序加表项。检查不过的程序保持软走；强行换成 `TraceRayInline` 会改命中。

### 1.2 NVIDIA 上每个 LDS 访问前的组屏障

主机计算着色器常常是 64 路 wave。主机 wave 最多 32 路时（注释点名 NVIDIA 拒绝 `WaveSize(64)`），跨半 wave，或一组超过 32 线程且 LDS 在主机 wave 内共享，程序被拆成两个 host wave。拆开之后，每次 LDS 访问前加组屏障，除非能证明两边在基本块边界相遇（[`lower.rs`](../crates/larp-shader/src/emit/lower.rs) 约 2771–2894 行）。一次交换是两次组屏障。

按哈希收窄的名单很短：[`OWN_BARRIERS`](../crates/larp-shader/src/emit/by_hash/own_barriers.rs) 4 个程序，免掉翻译器补的屏障，只留主机自己的；[`ALIKE`](../crates/larp-shader/src/emit/by_hash/alike.rs) 3 个程序，用来找出整个主机 wave 上相同的值。其余拆开的计算着色器走通用屏障。

已经写明不能放错位置的程序：

- `CS_SortRayTiles`（`a1bf269d5b19f025`）：四个按线程自己的份数绕圈的循环如果把屏障放进循环，RTX 5090 上 tile 会从列表里丢掉。修法是循环前和循环后相遇。
- `WHOLE` 里的阴影 tile 程序：拆错会在 RTX 5070 Ti 上让局部光阴影变成 16×16 阶梯，或让 tile 上下半各自算包围盒（[`by_hash/whole.rs`](../crates/larp-shader/src/emit/by_hash/whole.rs)）。归约本身是标题的工作；拆 wave 时的屏障是翻译器加的。

方向：对 4K 阶段报告里最慢的计算哈希，把屏障收到循环外的相遇点（`SortRayTiles` 已经这样修过），或在能证明 LDS 只按主机自己的屏障就够时加入 `OWN_BARRIERS`。每个哈希单独验证画面。标量算出来的 `v_readfirstlane` 已经改成每条 lane 自己重算，不要再为这种读加两到四次屏障。

### 1.3 40 位地址：同页复用目录项

[`Lower::memory`](../crates/larp-shader/src/emit/lower.rs)（约 4372–4439 行）对每个 40 位地址做一次 `t254` 的 `rawBufferLoad`。目录有 `2^21` 项、每项 8 字节，约 16 MiB。软 BVH 的每个节点都走这里。缺副本时只有真正执行的 lane 写故障 UAV；不要改回「每次访问都写」。

目录在系统内存时，注释里的一次运行是 71 ms／帧；放到卡上是 12 ms／帧。映射成功才是 12 ms 那条。映射上卡之后，剩下的是显存里的随机加载，不是那次 PCIe 往返。

一次派发期间目录不变。方向：同一条 lane 上页号与上一次访问相同，就复用已经取出的副本编号和页内基址。节点落在同一 64 KiB 页里时，目录加载次数下降。这只减少仍走软遍历和按指针访存的程序；表内那 7 个已经不付这笔账。

### 1.4 随像素数放大的翻译税

4K 是 830 万像素。历史阶段采样里绘制命令约 10.1 ms、计算命令约 10.6 ms（计时本身会扰动重叠）。绘制侧按像素面积放大，计算侧不一定。仍留在像素 lane 上、且主机 ISA 本身没有的部分：

- **per-lane 的 `if`。** 结构化把 EXEC 变成每条 lane 自己的布尔。证明不了「到达这条指令时 EXEC 全开」的向量指令，外面套一层 per-lane 的 `if`（[`structure.rs`](../crates/larp-shader/src/structure.rs) 开头）。方向是多证明几类整 wave 到达的块，这些 `if` 消失，驱动要编的模块也变小。证明必须保持现有的可靠性；错误的「全开」会改像素。
- **nonuniform 描述符。** 着色器自己算出的堆槽标成 `NonUniformResourceIndex`（[`shader.rs`](../crates/larp-shader/src/emit/shader.rs) `heap_handle`，约 692–699 行）。翻译器已经把主机的 waterfall 循环改成每条 lane 直接加载，但 nonuniform 标记还在，驱动可能按像素再插一轮。标量推出来的下标不必标 nonuniform。动态索引着色器还会在 CPU 上走第 2.3 节的 `heap_buffers`。
- **矩形列表。** 拓扑 19 在主机上没有。翻译器在 VS 和 PS 之间插入一个不绑资源的几何着色器（[`emit/mod.rs`](../crates/larp-shader/src/emit/mod.rs) 约 92–97 行）。只影响这种拓扑的绘制。
- **顶点格式。** `tbuffer_load_format_*` 在着色器里做格式转换，不交给纹理单元。按顶点计，相对 4K 像素税更小。

早期深度已经按主机的 `DEPTH_BEFORE_SHADER` 转成 `ForceEarlyDepthStencil`（[`early_depth`](../crates/larp-shader/src/emit/lower.rs) 约 2678–2689 行）。导出深度、模板或覆盖率的程序，主机必须先跑着色器再测。不要为了 4K 强行打开早期深度。

### 1.5 深度 UAV 的全分辨率拷贝

主机深度纹理不能同时当 UAV。着色器改写一张同尺寸的颜色纹理；进入和离开 UAV 时，深度和双胞胎互相拷贝。有模板面时，模板经缓冲拷，深度面用本层自己的 pass 画回去（[`host.rs`](../crates/larp-gpu/src/host.rs) `twin_in` / `twin_out`，约 11447–11492 行；[`resource.rs`](../crates/larp-gpu/src/resource.rs) `Twin`）。

4K 下一张颜色或深度大约几十 MB。以 5080 的带宽，一帧几次这种拷贝更可能在 1 ms 以内，而不是所缺的 10 ms。diagnostics 计数是 `TWINS_IN` / `TWINS_OUT`。次数很高时，再看能否让同一次 UAV 区间少做一次全图拷贝。次数不高就不必动。

### 1.6 小于 1 MiB 的热缓冲仍经总线

大缓冲（≥ [`CARD_LEAST`](../crates/larp-gpu/src/shadow.rs) = 1 MiB，合计上限 `CARD_MOST` = 1024 MiB）放在显存里。注释中的一次运行：BVH 蒙皮列表从 50.5 ms 降到 4.5 ms；一组 32 线程的蒙皮在「全部走总线」时要 1.8 ms，时间在大约 170 次串行加载上。小于 1 MiB 的副本留在系统内存，卡通过总线读写。预算不允许时，大缓冲也不上卡（`card_for`，约 289–317 行）。

方向：把捕获里反复绑定的小缓冲放上卡，仍受 1024 MiB 上限。5080 那次窗口整卡约 11.5 GiB，还有余量。这会抬高显存。先看 `SMALL` 计数，确认这些缓冲真的在被读。

列表 scratch（提交时填的常量缓冲视图、根视图、矩形角点、重放表）已经优先放进卡上可映射缓冲（[`host.rs`](../crates/larp-gpu/src/host.rs) 约 3418–3448 行）。vkd3d-proton 的规则是：一旦做过 GPU upload heap（页目录或映射窗口），之后新建的普通 UPLOAD 落在系统内存，经这条路径的常量过总线（同文件约 3423–3433 行）。显式要 GPU upload heap 的缓冲仍在卡上。要查的是帧报告里常量视图是否还落在 UPLOAD，而不是再改 scratch 的优先路径。

`CONSTANTS_IN_HEAP`（dword 最高位）表示表内常量视图的字节在标题内存里，卡通过堆槽上的 raw view 按 16 字节偏移去读（[`lower.rs`](../crates/larp-shader/src/emit/lower.rs) `table_constants`，约 9506–9521 行）。这份内存若是小于 1 MiB 的主机副本，读的仍是总线。

---

## 2. 能降 CPU 和内存、推不动这台机器上的 60

第 1 节的前提是那次 4K 窗口 GPU 已经打满。下面这些在 release 路径上仍然每帧都做。消掉它们会降低 CPU 占用、争用或提交内存，不会把 26.6 ms 的 GPU 帧变成 16.7 ms。若某次捕获里 GPU 在等它们，它们才回到帧时间账上。

### 2.1 几乎每次绘制重建瞬态描述符表

[`draw.rs`](../crates/larp-gpu/src/draw.rs) `Built`（约 983–995 行）：瞬态表几乎每次绘制都会整表重填，其中大部分记录和上一张填在同一根槽位的表相同。未变化的堆、签名、管线不会重复下发；当前着色器不读的瞬态项可以延后，动态索引则整表准备。2026-12-07 的 CPU 采样把描述符表准备放在录制侧最前面：大约每帧 1.9 万次。那次采样没有把提交锁证成主因。

### 2.2 图形堆喂入

标题每次宣布一段已写完，调用线程在 `FEED` 锁里把字节拷进 upload，并排入 GPU 拷贝。每次主机提交也拿同一把锁，提交队列等待这些拷贝（[`heapfeed.rs`](../crates/larp-gpu/src/heapfeed.rs) 开头和 `written`，约 532–629 行）。小块写回包含每一次绘制包。锁和 memcpy 还在。

### 2.3 按索引选取的缓冲视图

SM 6.6 动态资源没有「这次绘制用了哪些槽」的子集。当前策略是每条列表扫一次、每一帧真正刷新一次（[`draw.rs`](../crates/larp-gpu/src/draw.rs) `heap_buffers`，约 3762 行起）。没有 write-watch 的副本，每次刷新仍整段拷贝。注释写这条路径「costs some 30 ms a frame」。这是 CPU。那次约 38 FPS 的 4K 窗口对不上「每帧再加 30 ms」（那样会到约 56 ms）。先看帧报告里有没有 “heap buffer views picked by index”。没有动态索引着色器的场景，这一条可以排除。

### 2.4 着色器回写的同步等待

卡上比较已经改成每 64 KiB 片 64 个线程。有差异的片要再拷回，并且 [`card_back`](../crates/larp-gpu/src/host.rs)（约 9232–9293 行）会 `SetEventOnCompletion` 然后 `wait_card`。GPU 已经 99% 忙时，这是个别帧的空档。差异片多的帧，等待变长。

并行快照（`shadow.rs` 的 `wide`）仍要在列表送上卡之前结束。源码没有给出并行之后的毫秒数。提交线程停在这里时，卡时钟里表现为卡在提交后面空闲。

### 2.5 资源副本

这些解释占用，不解释 26.6 ms 的 GPU 帧。60 FPS 不会把它们变小。

| 副本 | 当前行为 | 和帧时间的关系 |
| --- | --- | --- |
| 标题物理页 | 非别名池用 `SEC_COMMIT` 整段计入 commit；一次申请 6.1 GiB（[`xmem.rs`](../crates/larp-hle/src/modules/xmem.rs) 约 931–936 行） | 抬高私有提交。工作集可以远低于 commit |
| 着色器容器与译文 | 按完整内容哈希留在表里，注释写「None of them is ever let go」（[`pipeline.rs`](../crates/larp-gpu/src/pipeline.rs) 约 78–79 行） | 常驻内存，无字节上限。稳态帧不再翻译 |
| 别名池主机副本 | 预算 ≥ [`SHARE_UNDER`](../crates/larp-gpu/src/cardmem.rs)（10 GiB）时每份资源一块自己的副本。注释写明共享只省内存（`share_pool`，约 257–275 行）。5080 的预算高于这条线，走不共享 | 打开共享能压显存。帧时间不变 |
| 流式 mip | 每次变更一张新纹理：保留的 level 在卡上拷过来，新字节在 CPU 上 detile（[`mips.rs`](../crates/larp-gpu/src/mips.rs) 约 51–57 行） | 转向、进出区域时的 CPU 和 GPU 尖峰，不是稳定的 30～40 FPS |
| 光追位置池 | 默认 512 MiB；注释里两次运行的主机结构约 144 MB 和 229 MB | 表内程序换成硬件查询时才需要。软走不占这个池，但遍历更吃 GPU |

显存越过系统预算时，注释记录帧会变成数秒，直到设备被移除（Series S 形态、预算 7.1 GB、使用 11.8／13.6 GB）。5080 那次窗口约 11.5 GiB，低于这种「数秒一帧」的形态。四档 residency 优先级默认开着，改变谁先被换出，不提高预算。

---

## 3. 改之前要看的一次捕获

固定存档、路线、原生 3840×2160、重建关闭、插帧关闭。第一次经过和着色器缓存热了之后分开记。计时开着的毫秒不能直接当成正式版帧时间（密集 GPU 时间戳在另一次捕获里大约增加 1.6 ms／帧）。

按程序哈希看三列，就够决定第 1 节先做哪条：

1. 仍打印 `translated with its walks` 的计算着色器（第 1.1 节）。
2. 被拆成两个 host wave 的阴影和 tile 程序，含 `CS_SortRayTiles`（第 1.2 节）。
3. 带 nonuniform 句柄的像素着色器（第 1.4 节）。

旁边记下 `TWINS_IN` / `TWINS_OUT`、`SMALL`，以及帧报告里有没有 “heap buffer views picked by index”。三者的 GPU 时间都不到数毫秒时，第 1 节任何一处代码改动都补不齐到 16.7 ms 的缺口。

不要用这些旋钮当作已验证的提速：把录制线程改成 6 或 7、打开管线等待预算、加大流送暂存、关掉 Reflex、强制别名池共享、把 `LARP_SHADER_LOOP_LIMIT` 当成加速开关。循环上限是死循环保险丝；全屏打满它时帧会跑好几秒，那是故障形态，不是稳态 40 FPS 的原因。
