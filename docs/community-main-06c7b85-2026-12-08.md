# 社区 main 兼容整合记录：06c7b85（2026-12-08）

本轮直接在唯一权威仓库 `E:/Sources/gta6/larp/zlarp` 修改，起点为 `24c709adbbb9394de1c9be84123a222f646e1fe1`。从 `https://github.com/larpcity/larp.git` 拉取 main，固定本轮社区末态为 `06c7b8573e2062678a3f8ee3e463ee9abffc2d48`；上一轮社区基线为 `0d5e92c`。本轮没有创建工作树，没有 Git 提交或推送。

同日续整合针对上一轮残留功能组，沿用这一固定快照，没有再次 fetch 或变更社区基线。下列处置和 Rust 验证结果已更新为续整合后的状态。

## 范围与覆盖口径

`0d5e92c..06c7b85` 含 195 条非 merge 提交，末态差异涉及 162 个路径，社区区间统计为新增 26,394 行、删除 2,585 行。已经建立完整区间目录与逐路径处置，本次续整合后，全部区间路径均有明确源码处置：

- `adapted`：127 个路径，按本地状态模型兼容接入；具体保留和排除行为见下文。
- `already-covered`：16 个路径，已有覆盖、末态相同或社区删除不产生新移植。
- `local-policy`：19 个路径，明确保留本地实现、治理、CI 或既有删除决定。
- `pending` / `partial`：均为 0 个源码路径；GNU 交叉编译和实机验收仍未完成。

此前原 29 个 `partial` 路径已有 25 个适配、3 个已有覆盖、1 个明确排除的处置；随后留下 16 个待适配路径和 1 个输入部分适配路径。本次针对这 17 个路径完成 16 个适配、1 个已有覆盖的复核。这里的完成指区间源码处置完成，不代表所有社区行为均原样实现，或所有历史差异和硬件路径均已验证。

[机器可读处置清单](community-main-06c7b85-decisions.json) 包含全部 162 个路径、195 条提交及每条提交涉及路径与当前处置的交叉引用。路径级 `adapted` 不代表对应提交的所有行为已在游戏内验证，重复合入和回滚按社区 tip 的末态判断。

另保留了本地起点与社区 tip 的全部 342 个差异路径目录，用于后续追溯历史未整合内容。这是完整差异清单，不是所有历史差异已经重新审查或全部移植的声明。此前延期项目仍以其实际代码和验证状态为准，不因本轮相邻模块变化自动关闭。

## 本轮接入

### 纹理、绘制与着色器

- 纹理 swizzle/detile 使用静态查表和按缓存行组织的复制；加入参考实现等价性、非法范围和体纹理 depth-slice 重叠检查，以及可单独运行的基准源码。测试通过不等于已经测得游戏性能收益。
- 绘制固定功能状态去重覆盖拓扑、视口、裁剪、混合、模板和深度边界。浮点状态按位比较，空更新仍发出，列表重置使缓存失效；范围合并原地执行，矩形索引临时数据增加溢出拒绝。
- 在宿主 wave64 上约束 wave32 像素着色器 lane 编号，接入相应编译回归。
- 替换着色器构建对缺失源文件和编译失败明确报错，调整并行 DXC 源编译；离线检查替换 DXIL 时只查询已初始化的 Host，不为了检查文件创建 D3D12 设备。
- 捕获支持 packed 16-bit BGR，处理行 pitch、填充字节及不透明 alpha；probe 在发出复制前检查格式、2D、单采样与最小尺寸。

### GPU 资源、队列与描述符

- 修正 `ResourceDesc1` 的 64 字节 ABI 与 allocation-info2 数组步长，增加资源尺寸、范围和 sparse 运算防护；保留本地资源分配与退休模型。
- 接入 readback seqlock、过期哈希和访问顺序修正、映射计数等变化，以及 copy queue 的 unmap 排序；queued wait/signal 使用 `FenceRef` 保持引用，补齐生命周期回归。
- 接入 barrier scope 校验和 RT、BVH、缓冲对象相关受检范围处理。没有据此缩小本地原有全局 RT UAV 排序范围。
- 零元素 SRV/UAV 维持空视图，诊断只记录一次，不增加拒绝计数。保留本地 descriptor canonical key、generation 和 retained 处理，错误 sampler 类型已有的本地保护继续生效。
- 显存预算未知时，显式 `LARP_KEPT_MIPS_MB` 上限仍可生效；没有预算也没有显式上限时不启用保留缓存。
- NGX 对不支持的数字 DLSS 预设回退 M 并记录诊断；保留本地 `auto=255`、`default=0` 和 NR 设置。修复 diagnostics 中后端枚举与 `view_format` 指针类型的编译问题。

### 加载、HLE、音频与启动退出

- 接入 PE、导入库、TLS、重定位、栈和 replay 的截断、布局与算术边界防护；`clwb_loop` 使用 wrapping 算术。本地 vehicle-notch 的 call-site 与更强边界检查保留。
- 接入 XMA carry/sentinel 处理、空 Opus drain、媒体边界、存档容器去重、文件路径与驱动器掩码修正、xmem placeholder 合并，以及 DirectStorage 待提交容量复用与提交基准源码。
- DSP 在启动时缓存 `LARP_DSP_REVERB`：默认开启，`0/false/no/off` 关闭混响但保留 dry gain ramp，加入回归与环境变量说明。
- ViceHook 负责自身同目录 ASI 的加载与去重，加载失败可以回退，保留本地 MFG、sm86、winmm 行为。
- NVIDIA 配置使用建立兼容别名前捕获的真实可执行文件 basename，heap 查询在入口执行一次并共享给启动检查和菜单；保留本地品牌、多语言提示、SMBIOS 溢出保护与别名恢复。
- hook 丢失返回地址时，在 abort 前写入 tracing 与 crash 日志。窗口挂钩使用进程内 WNDPROC map，处理重复安装、安装失败、ANSI 转发及销毁；保留本地 IME、光标和窗口几何逻辑。
- DLL loader lock 通过 RAII 在 unwind 时释放，保留重入计数并加入回归；watchdog 只在主任务启动前创建，在映像释放前停止、唤醒并 join，错误退出和 unwind 同样清理。
- 日志打包对 ZIP32 长度、偏移、目录和条目数进行预检，以 `create_new` 防止覆盖并重试名称竞争，脱敏真实 USERPROFILE 的完整路径组件。保留本地 UTF-16 解码、`play.err`、同名日志收集和多语言提示。

### 多语言与分析工具

- 新增意大利语目录，依据本地英文语义补齐 390 个键，修正 21 个同名异义键，再补齐 30 个 DLSS NR 名称/说明键。俄语与意大利语附加在语言菜单末尾，不改变已有语言编号。
- 为全部 11 个语言目录补齐 15 项 NR 设置的名称与说明，共 30 个键，保留已有并行翻译。续整合又补齐 5 个保存/冲突/预设结果消息键，每个目录现有 884 个翻译键；键集合和占位符（含数字参数及重复次数）检查无缺失、额外键或不匹配。
- 接入 frame-report 的 GPU peak、带点文件名、UTF-16 日志与 hitch FPS 回退；Windows 子 Python 显式使用 UTF-8。measure 分析器兼容 BOM，保留本地统计扩展。

## 同日续整合：已接入的残留功能组

### PSO 缓存、预热及工作线程

- 接入 warm manifest，按 title key 查询已生成的磁盘 blob 名称；构建、翻译设置、驱动/运行库、环境、静态 sampler 及替换着色器共同决定身份。每次略过纯预热创建前仍检查磁盘 blob，实际绘制继续创建原生 PSO。动态 sampler 布局不写入持久 manifest，支持 `off` 和 `verify`。
- 替换着色器身份同时覆盖目录与本次已加载的字节、接口、绑定和 heap/wide/od 参数，避免加载后磁盘内容改变造成错误预热命中；补充代码/接口变化及等效改名的身份回归。
- seeded catalog 共用一次读取并借用 root/shader 字节，首次追加前检查文件指纹，发现外部修改时重新读取。保留本地有界 draw history、失败重试、半行恢复和换行边界回归，未重复追加本地已有的三项 quad 测试。
- 根签名按宿主设备缓存，复用 Device2 并借用着色器描述。缺少持久目录时，RAM blob 副本默认最多 1024 MiB，可通过 `LARP_PIPELINE_BLOBS_MEMORY_MB=0` 关闭，超限淘汰最旧副本；不将待写磁盘队列或原生 PSO 常驻混算为这一上限。
- 适配 maker 编号、CAS 清除、持锁 boost、防优先级反转和 worker HANDLE 的 RAII 释放。保留本地 Condvar、BUSY/worker 计数、burst 退场、RAM/commit 限制及 Wine 栈策略，没有直接采用社区线程数量策略。

### GPU 小缓冲共享堆和命令列表快路

- owned copy 优先复用本地 alias pool，其余不超过 1 MiB 的小缓冲在 16 MiB 零化共享堆内按 64 KiB 对齐。范围只分配一次，保持首次使用的零值；大缓冲、增长限制或宿主拒绝放置时退回 committed buffer。
- live/kept 控制被小对象钉住的整堆增长；heap 引用和记账通过资源私有 COM lease 随实际 D3D12 资源释放，而不随 `Shadow` 包装提前释放。保留本地描述符与在途提交持有关系，新增长期 churn、失败回退、非复用范围及 COM 生命周期回归。
- 对未触碰的 title 空列表尝试省略提交（`LARP_OPT_SKIP_UNTOUCHED_LISTS`，默认开启，`0`/`off` 可关）。barrier、query/open query、named 对象、own list、deferred work 和 PIX 均阻止省略；保留本地 fence/重入提交协议，并在跳过时清理 timestamp zones。
- 帧等待在一次时钟锁内取得 tick、wait 和 interval，诊断使用相同快照；未以这项改动替代其他帧率处理。

### 音频回退、游戏钩子与设置编码

- 音频 flowgraph 缺失 shape 的警告去重并随释放清除。XMA 解码线程创建失败保存 `None`，不误用当前线程；只有实际解码线程存在时才发布 DIRTY。保留本地 carry/post 状态模型。
- 新增 spatial COM fallback：按游戏 hash 和 prologue 安装，默认端点成功时直接返回，失败才枚举/排序候选端点并检查格式与对象数，最后尝试 stereo。按各 COM API 所有权释放返回对象；force 字节在失败或 unwind 时恢复，只有初始化成功才保留。
- range allocator 钩子使用游戏自身锁，入口与 free-head 指令分别校验。LOD 复用本地 `object_detail_distance` 稳定键，在设置载入及本地 live 回调中更新，不引入游离的轮询线程。
- 设置读取支持 UTF-8/BOM 和带 BOM 的 UTF-16 LE/BE；菜单、预设及导入写入前严格解码，损坏编码拒绝保存。保留逐键冲突检测和本地多文件事务，回滚仍保存原始字节；落盘前再次比较目标文本。普通文件 rename 不是跨进程 CAS，任意外部编辑器仍需协调最后的替换窗口。
- 补齐全部 11 语言的保存失败、外部冲突及预设结果提示，并更新 UTF-16 导入说明；语言运行时编号与菜单选择逐一核对。未用社区设置键布局覆盖本地备份和稳定映射。

## 29 项部分适配路径复核

- **Streamline**：补齐有限/无限 LH 投影、逆矩阵、近远裁面、FOV、输入/MV/抖动和尺寸检查；关闭时也消费提交输入，缺失输入或尺寸变化清理标签并重置历史。按实际宿主设备 LUID 检查适配器一致性，保留本地归一化运动矢量、NR/ANR/MFG/XeFG 行为。
- **提交与退休**：接入 registering/stamped-prefix、pre-STARTED 和 idle 门槛、连续完成及 unwind 清理，保持本地 extracted queue 和 `take_ready`。`execute_own`/present 快路补齐队列 Touch、在途纹理持有、工作/提交计数及 terminal barrier；清扫复用正常 cadence，不增加每五秒强制排空 GPU 的行为。相关并发与生命周期回归通过。
- **宿主与窗口**：接入必要 barycentric、mesh 和 SM6.6 能力检查，缺失必要能力退出 78，未知探测结果记录警告；补齐适配器身份回退、DRED 48 位地址符号扩展及 tile unmap 多队列排序。presenter 消息桥接本地 HWND 生命周期，Raw Input 系统注册和目标记录使用同一锁，失败保留旧目标、允许重试；保留本地前台所有权和 IME 逻辑。
- **输入依赖**：接入稳定输入别名、DS/DS4 USB/BT 电容报告、地图单指拖动/双指缩放、划动方向脉冲、分区物理点击及 SDL 的 VIEW 点击映射。菜单/地图切换和断连清理手势，抬指后重新启用。保留本地集中路由与三种控制布局，社区二布局 reset 不覆盖本地编号。该轮遗留的备用移动键、flight-claimed 和 controls 差异已在下面的 17 路径续整合中复核。
- **分配器与诊断**：应用入口采用唯一全局 MiMalloc；GPU 库导出的泛型 Counting 包装实际分配器。realloc 在底层调用前移除旧记录，失败恢复，覆盖地址复用与失败回归；没有用未实际调用的分配器统计代替真实占用。
- **多语言与设置**：11 个目录保持本地 884 个消息键，社区旧键通过稳定映射处理，不复制异义布局。修正德、西、法、波、葡、俄、土七种语言的四项 FG 状态英文副本，以及西语 DittoSR/原生比例/锐化帮助；扩展“不复制英文”回归。保留本地导入事务、备份及 passthrough FG 语义。

`larp-game/settings.rs`、`larp-gpu/list.rs`、`larp-hle/vehicle.rs` 的区间 hunk 已有覆盖，三方预览没有新增变化；原记录把其他文件的未完成内容归到这些路径，本次已纠正。`apps/larp/hooks.rs` 剩余的永久 500ms LOD 写入线程明确不采用：本地保留实时设置回调，未提供或声称等价于社区 hook 失败后的轮询回退。源码适配结果仍需与实际游戏验收区分。

## 保留的本地兼容边界

本地设置导入、逐键冲突检测、备份和多文件事务、集中输入路由、飞机/解谜处理、实时窗口尺寸、IME、光标及手柄反馈继续保留。GPU 方面继续使用本地 extracted queue、fence/退休处理、ANR、XeFG、Streamline、MFG 能力门槛和 Condvar PSO 调度。复杂帧率面板的 RAM 与 Commit 仍分别保留；本轮没有替换面板内存指标。

没有重新引入社区已回滚的 HOST_FLOAT 路线。MiMalloc 作为本轮独立分配器适配接入，应用入口、依赖锁和诊断计数一并验证。

## 本次续整合：16 个待适配路径及 1 个输入路径

### 输入与设置（3 个路径）

- `gameinput/mouse.rs`：候选配置路径去重并补充 settings 同级 `controls.ini`，已存在的空文件不误报缺失；空标量不覆盖前面的有效值，显式空动作仍可解除绑定。保存保留 UTF-8 BOM，稳定别名与本地 profile/事务沿用。备用移动复用本地两槽绑定，飞机驾驶时过滤已被飞行按钮、扳机或移动占用的通用镜头键，实际输出与按键提示共用规则；菜单上下左右等共享导航键不因此禁止镜头。
- 捕获返回实际获取结果，失败首击不被吞掉，失败恢复不清除菜单/地图重试标志，未捕获时不锁存鼠标按钮；销毁窗口与失焦都释放。保留本地前台 HWND 所有权与集中光标管理，不移植社区线程 `ShowCursor` 计数/跨线程转移模型，也不声明二者生命周期等价。
- 本地已有 `Taps` 按设备保存短按，100ms 后过期，读取消费、失焦/阻塞清除；对应过期、后台释放及混合输入测试本次通过。它与旧键重命名不再误记为“尚未移植”。本地三布局编号、独立语义动作、两绑定槽与已修改默认值保留；社区任意长度绑定、旧 Classic 默认键自动迁移不采用。
- `settings/extra.rs`：controls 菜单复用本地 LiveStore 有效值与保存事务；补齐默认 512 MiB / 已配置 heap 提示及 PowerShell `./larp.exe`（Windows 写法 `.\larp.exe`）调用说明和回归。
- `settings/file.rs`：区间新增的 `renamed_key` 读取/保存规范化及旧键往返测试，本地已经覆盖，未重复改写。

### Windows GNU ABI（2 个路径）

`d3d12ma/shim.cpp` 两处 allocation-info 调用共用 helper，区分 MSVC 聚合返回和 Windows GNU DirectX-Headers 的显式返回缓冲形式。新增 `tests/check-d3d12ma-gnu.sh`，分别检查 LLVM-MinGW 自带头文件和指定 DirectX-Headers，并断言成员函数签名。MSVC 已随本次工作区编译验证；当前环境缺少所需 bash/clang，**GNU 脚本未执行**，不宣称跨平台编译已通过。

### PR 维护工具（4 个路径）

新增 `tools/pr-groups/` 的脚本、18 项回归及说明，配套 `docs/backlog-maintenance.md`。按共享提交、显式引用、非 hub 源文件分组，处理多层分页、离线规范 JSON、Windows UTF-8 和 Markdown 转义；移除自动评论、`--post` 和治理写入。工具只辅助评估，分组不证明功能覆盖；本轮当时没有刷新开放 PR 数量（后续 959 开放快照见 [pr-open-queue-2026-12-09.md](pr-open-queue-2026-12-09.md)），也没有恢复社区自动化工作流。

### 用户文档（8 个路径）

更新 README、controls 指南和示例、FAQ、发布说明、安装指南、故障排查，并新增 DirectStorage submit 微基准说明。按本地实际行为描述十一语言、配置目录、源码原位运行与同构建 DXIL/运行库、ViceHook 加载委托、缓存身份和 warm manifest 定向排查。区分 device hung/removed 与 DRED 的证据限制；灰色空闲画面按 Start 仅适用于首次编译完成后的相应状态，NVIDIA 阴影及 Wine sparse 保持可选排障建议。

触摸板说明明确：原生 Host/HID 支持电容手势，SDL 启动后选择 SDL 后端，仅有其物理按压映射，二者不会同时启用。DirectStorage 文档所述是提交微基准，本轮没有运行基准，不将其解释为 I/O 或游戏 FPS 收益。

### 尚需验收及明确排除

本区间 19 个 `local-policy` 决定继续保留，包括 LOD 永久轮询回退不采用。上面的布局默认值、两槽绑定与光标模型也是明确的本地行为边界，不能理解为原样实现了所有社区行为。全部 342 个历史差异路径仍只有完整目录，未因本次关闭 17 个区间路径就升级为历史全量覆盖。

实际游戏、D3D12 压力、控制器 USB/BT、混合 DPI/焦点及控制器/键鼠共存、音频端点和性能收益验收仍未完成；源码处置和单元测试不替代这些验证。

## 验证

以下均在本地主库及原 Cargo target 位置执行，依赖使用 `--locked`。本次进程设置 `CARGO_PROFILE_DEV_DEBUG=0`、`CARGO_PROFILE_DEV_INCREMENTAL=false`，没有更换 target 目录或 Cargo 配置。

- `cargo test --workspace --locked -j 2`：包含集成和文档测试的 25 组结果，**1,368 通过、0 失败、63 忽略**（当前树包含保留的并行工作，不把测试数量增量全部归于本轮）。
- `cargo check --workspace --all-targets --features diagnostics --locked -j 2`：通过；仍有非阻塞的未使用代码警告。
- 上一轮 `cargo test -p larp-gpu --lib --features diagnostics --locked -j 2`：**589 通过、0 失败、40 忽略**。这是与默认测试有重叠的 diagnostics 配置验证，不将两者相加为独立测试数。
- `cargo test -p larp-hle --lib --locked -j 2`：**378 通过、0 失败、9 忽略**。
- `python -X utf8 -m unittest discover -s tools/pr-groups`：**18 项通过**，含拒绝远端写入参数的回归。
- 上一轮 `python -X utf8 -m unittest discover -s tools/frame-report -p test_frame_report.py`：8 项通过；续整合未改这些工具。
- 上一轮 `python -X utf8 -m unittest discover -s tools/measure/tests -p test_analyze.py`：运行 60 项，59 通过、1 项因可选 `jsonschema` 依赖缺失而跳过，无失败；续整合未改这些工具。
- 11 个语言目录递归键及命名占位符一致性检查通过；`git diff --check` 通过。
- `cargo fmt --all -- --check` 未通过：260 个文件与 rustfmt 的排版不同，包括未修改文件；抽查 `HEAD:apps/larp/build.rs` 同样存在格式差异。本轮沿用原有排版，没有进行全仓格式化；详情见 `fmt-final.log`。

此前测试期间修正了 diagnostics 的类型/后端适配、DirectStorage 测试构造、Windows Python 子进程编码和生命周期测试需要的 `w!` 宏作用域。首次构建遇到空间不足后，核实本仓库实际 target，再仅清理该目录的 dev 构建产物，释放约 7.4 GiB；没有迁移缓存、删除源码或清理其他项目。本次补齐 Raw Input 注册失败/重试及并发目标一致性测试；完整测试曾因编译嵌入的着色器源码与并行 DelusionFix 修改后的磁盘文件不同而失败，重新编译后源清单校验和完整工作区测试均通过，没有削弱断言或覆盖并行源码。

本次另修正 presenter 消息桥中 Windows `WPARAM` 已为 `usize` 时的 `.0` 访问，保留并行窗口工作。

此前日志在主库同级的 `community-06c7b85-2026-12-08/` 和 `community-06c7b85-continuation-2026-12-08/`。本次 29 项复核备份和日志位于 `community-06c7b85-partials-2026-12-08/`，包括 `starting-ledger.json`、`starting.patch`、逐文件备份、`final-workspace-tests.log`、`final-diagnostics-check.log`、`final-gpu-tests.log`、`final-hle-tests.log` 和 `final-core-tests.log`，保留失败时的 `workspace-source-snapshot-mismatch.log`。硬件依赖的忽略项未执行，没有完成实际游戏、D3D12 压力、音频端点、GNU ABI 或性能收益验收。

本次 17 路径备份及日志位于主库同级 `community-06c7b85-remaining17-2026-12-08/`，包括起始清单/补丁、17 路径的本地/社区/基线副本和区间 diff、`workspace-tests.log`、`diagnostics-check.log`、`hle-tests.log`、`pr-groups-tests.log`。GNU 源码和脚本已接入，但所需交叉工具链未安装，未执行其检查。

本轮当时没有刷新社区开放 PR 数量；PR 状态、源码适配和实机验收继续分别记录。后续 Search 快照见 [2026-12-09 队列](pr-open-queue-2026-12-09.md)（开放 **959**）与 [评估清单](pr-evaluation-2026-12-07.md)。本次代码与清单留在本地工作区，供后续审阅和实机验收。
