# 社区版完整复核与新一轮整合（2026-12-07）

本轮先将现有 zlarp 提交并推送到远端 main，再更新社区仓库，随后重新检查两个仓库的完整树差异，包含此前没有整合的内容。没有将“上轮延期”视为本轮无需检查的理由。

## 固定比较基线

- 已先推送的 zlarp：`8fb33c3f22261a1d858b466141053cb99423041b`。
- 社区 main：`0ef11a7f9bc6d7fec6b21563cac09da3394b3fbc`。
- 社区较上轮 `1cb294f` 新增 `0ef11a7`，主题为历史绘制 PSO 驻留及 commit 保护。
- 两仓库共同祖先：`459db1396fe1703265add4bccf81753bbd016c0c`。
- 整合前完整树差异为 **131 个路径**；包括社区独有、本地独有和双方修改的文件，而非只看新增提交。所有基线差异及 hunk 坐标均列在 [逐文件决策清单](community-main-0ef11a7-decisions.json)。相同文件由完整 tree 比较排除。

采用适配式整合，不将分叉仓库强制替换成社区快照；文件仍有差异不等于功能未移植。清单明确区分本轮补齐、已有适配、本地保留及延期项目。

## 本轮实际补齐

1. **历史绘制 PSO 驻留保护。** 将最新社区策略接入本地最多 4096 条的原子写入工作集历史。默认自动物化历史绘制的 graphics PSO；commit 余量低于 4 GiB 或采样失败后停止新增自动驻留，直到下次启动。首次使用前采样，每 64 次候选及每 30 秒复查。已驻留资源不强制驱逐，离线 preload 不启用此自动策略。显式全驻留开关独立保留；该保护不是系统内存的硬配额，也不限制其它线程同时分配。
2. **重新移植此前延期的音频 VirtualLock。** `LARP_AUDIO_LOCK=1` 显式开启，默认关闭。每块分配独占完整页面，避免释放一块时解锁其它音频块所在的页面；成功锁定的 live bytes 上限 1 GiB。working-set quota 根据当前锁定量加 64 MiB 余量计算，不按每次分配累积增长。锁定被拒绝时回退为普通可分页内存，原始 guest size 边界仍保留。开启后小块存在页取整开销。
3. **低 4 GiB 地址空间预留。** 启动早期依次尝试 512、384、256 MiB 的 `MEM_RESERVE/PAGE_NOACCESS` 预留，不提交物理内存。受约束的 32 位地址分配失败时释放预留并仅重试一次；释放失败保留所有权并记录错误。本地 write-watch 和 placeholder 路径保持。释放到重试之间仍存在其它分配者争抢地址的可能。
4. **高性能显卡选择。** 原生 Windows 按 DXGI 高性能偏好枚举硬件适配器；每个候选必须能创建 D3D12 设备并满足 enhanced-barriers 要求。跳过不合格设备后保留默认设备回退，返回真实回退错误；Wine/VKD3D 保持默认适配器选择。
5. **编译等待期线程优先级。** `LARP_PIPELINE_HOLD_PRIORITY=1` 或 `normal` 在 pipeline hold 时采用 normal 优先级，hold 结束后的后续工作恢复 below-normal。保留本地基于 RAM 的保守线程数，未捆绑引入额外 burst workers。
6. **纠正文档与注释。** 删除未实现的 `LARP_OWNERLESS_VIEWS` 开关说明，移除源码对不存在的描述符规范化函数的引用；历史工作集日志改为明确驻留取决于策略和 commit 余量。开关见 [环境变量说明](environment-variables.md)。

## 历史延期项目重新评估后的结果

- **Ownerless descriptor FIFO 与描述符规范化：仍开放。** 社区 FIFO 超限时回收旧记录，仍引用旧 generation 的槽位可能读成空视图；直接移植会引入黑块/丢失视图风险。本地没有等价的有界 ownerless 回收实现，长期运行增长风险仍然存在。`descriptor/retained.rs` 的 COM 身份去重只处理被替换宿主资源，不能作为 ownerless 软件表问题已解决的证据。下一步需要验证 union 有效字段的 canonical key、活跃槽位引用和 generation 安全后再回收。
- **等待菜单期间额外编译线程：部分整合。** 优先级已独立移植。社区 steady/burst 数量及退场逻辑与本地 Condvar 队列、BUSY/worker 计数和 Wine 栈预留不同；还需验证退场、再次启动和内存峰值，才能放宽线程数。
- **一键性能预设：仍延期。** 社区将 upscaler/texture 等设置与备份恢复绑定；环境变量只固定部分键、或用户在预设期间另行修改设置时，现有恢复可能丢失备份或覆盖用户值。需实现逐键事务及冲突检测后移植。
- **资源专用 RT UAV barrier：仍延期。** 本地保留更宽的全局排序。缩小同步范围需要覆盖别名资源、池化复用及 GPU 验证层压力测试，不能只凭编译通过断言等价。
- **5120×1440 原生输出与通用 UI pool patch：仍延期。** 保留本地已限制构建/哈希/边界的 3440×1440 处理。5120 的实际游戏输出、HUD/标题布局与补丁范围尚未验证。社区文档中的分辨率声明不是本地功能已验证的依据。

## 已有本地差异的保留依据

全量复核覆盖启动/mod/日志、音频与 DStorage、输入与设置、GPU 描述符/内存/上传/退休队列、PSO 缓存、帧生成、shader、工具、文档和治理文件。

- 保留本地 fence retirement、有界上传、安全复制及释放 handoff；不以社区整文件覆盖破坏资源拥有关系。
- 保留 DStorage 有界读取/预取/缓存与已适配的社区取消、重试及恢复修复。
- 保留 MFG provider 校验、HUDless/Streamline 接入及本地帧节奏保护，不恢复较弱的模块匹配或 patch 失败处理。
- 保留集中输入绑定、多设备和提示 UI；并行输入工作由对应会话继续维护。
- 两个 shader 差异分别保留整数 tile-list 位语义和六字静态 sampler 配套，避免用文本一致性替代格式正确性。
- 保留独立 CI/治理；社区维护者名单、镜像推送、issue/PR 自动管理不属于可直接移植的运行时功能。

## 验证与边界

以下均在包含并行输入改动的 Windows 工作区执行，设置 `CARGO_INCREMENTAL=0`，以 `--locked` 固定依赖。没有另建纯提交树执行同一套检查，因此这些结果不等同于排除并行改动后的提交树验证：

- `cargo test --workspace --lib --bins --locked`：**507 通过、0 失败、20 忽略**，11 个测试套件。
- `cargo test --workspace --lib --bins --features diagnostics --locked`：**512 通过、0 失败、20 忽略**，11 个测试套件。
- 设置 `LARP_AUDIO_LOCK=1` 后执行 `cargo test -p larp-hle modules::audio --locked`：**23 通过、0 失败**。覆盖启用路径；不能据此宣称每个 Windows 环境都允许 VirtualLock，失败回退属于设计行为。
- `cargo build --release -p larp --locked`：通过。
- release CLI 冒烟：help/version/config、空目录 shader 发现、九语言 ZIP 输出、CRC、双目录日志、大小写不敏感 play.err、UTF-16 LE/BE、UTF-8 BOM、畸形文本和用户名路径脱敏均通过。
- 本轮保存并完成冒烟的 release 可执行文件 SHA-256：`b66347b039e571a93db43e507adf48fb5fba71e910ec7b51b799ad1de9e2aff9`。副本位于证据目录的 `smoke-fixture/bin/larp.exe`；共享 `target/release/larp.exe` 可被并行构建覆盖，不能仅凭该路径认定是同一二进制。
- `git diff --check`：通过。

上述检查没有替代真实游戏长时间运行、多 GPU 切换、5120 输出、音频卡顿收益或 GPU 别名压力验证；未运行 Linux/TSAN。构建过程仍有现有 warning，未将 warning 视为测试失败。

本轮提交仅包含这里列出的整合代码、环境变量说明和本轮决策清单。另一个会话对 mouse/look、输入说明、九语言目录及历史报告的修改/删除留在原工作区，不擅自恢复或混入本轮提交。

## 本地完整证据

工作区同级目录 `community-main-0ef11a7-2026-12-07/` 保存基线完整 binary diff、逐文件 diff、131 路径 hunk 清单、完整决策、测试与 release 构建日志、冒烟脚本及最终树快照。`post-community-vs-committed.diff` 对比本轮提交树与社区；`post-community-vs-working.diff` 另外记录采样时包含并行改动的工作区树。二者不混作同一份发布内容；快照包含 refs 和 SHA-256，可检查采样期间源文件是否发生变化。
